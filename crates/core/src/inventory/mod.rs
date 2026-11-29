//! Inventare (Phase 15): welche Gegenstände ein Block annimmt, Volumen und Masse der Gegenstände.
//! Fundstellen: `docs/analyse/inventar-quellen.md`.
//!
//! Regeln wie im Spiel (`MyInventoryConstraint`):
//! - Waffen/Geschütze: Munition der Waffendefinition (`MyGunBase.CreateAmmoInventoryConstraints`).
//! - Reaktor u. a.: `<FuelInfos>` (`MyReactorDefinition.Init`).
//! - Blöcke mit `<BlueprintClasses>` (Raffinerie, Assembler, Gas-Generator, Gastank …): Eingang = Zutaten,
//!   Ausgang = Ergebnisse der Baupläne dieser Klassen (`MyProductionBlockDefinition.PrepareConstraint`).
//! - Bohrer: nur Erz (`MyShipDrill.Init`).
//! - Sonst `<InputConstraint>` der Inventar-Komponente aus `EntityContainers` (`MyInventoryComponentDefinition`);
//!   ohne Regel nimmt das Inventar alles an (Frachtcontainer, Verbinder, Cockpit …).

use crate::catalog::{Catalog, LocalizedName};
use crate::defs::{DefId, ItemFilter};
use serde::Serialize;

/// Was ein Inventar annimmt
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Allowed {
    Any,
    Filter { filter: ItemFilter, source: String },
}

impl Allowed {
    pub fn allows(&self, id: &DefId) -> bool {
        match self {
            Allowed::Any => true,
            Allowed::Filter { filter, .. } => filter.allows(id),
        }
    }
}

/// Ein Inventar eines Blocks laut Definition: Rolle („main“, „input“, „output“), Regel, Volumen (m³)
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotSpec {
    pub role: &'static str,
    pub allowed: Allowed,
    pub volume_m3: Option<f64>,
}

fn whitelist(items: Vec<DefId>, source: &str) -> Allowed {
    Allowed::Filter { filter: ItemFilter { whitelist: true, types: Vec::new(), items }, source: source.into() }
}

/// Inventar-Komponente eines Blocks aus `EntityContainers` (erst genauer Subtyp, dann „alle Subtypen“)
fn component<'a>(cat: &'a Catalog, id: &DefId) -> Option<&'a String> {
    cat.block_inventory.get(id).or_else(|| cat.block_inventory.get(&DefId::new(id.type_id.clone(), String::new())))
}

/// Typen mit zwei Inventaren (Eingang/Ausgang, `MyObjectBuilder_InventoryAggregate`)
pub fn has_two_inventories(type_id: &str) -> bool {
    matches!(type_id, "Assembler" | "Refinery" | "SurvivalKit")
}

/// Inventare eines Blocks laut Definition (leer = kein Inventar)
pub fn slots_for(cat: &Catalog, id: &DefId) -> Vec<SlotSpec> {
    let Some((def, _)) = cat.blocks.get(id) else { return Vec::new() };
    let inv = &def.inventory;
    let comp = component(cat, id);
    let comp_volume = comp.and_then(|c| cat.inventories.get(c)).copied().or_else(|| cat.inventories.get(&id.subtype_id).copied());
    let volume = comp_volume.or(inv.max_volume_m3).or_else(|| code_volume_m3(def, &id.type_id));
    if let Some(w) = &inv.weapon {
        let ammo = cat.weapon_ammo.get(w).cloned().unwrap_or_default();
        return vec![SlotSpec { role: "main", allowed: whitelist(ammo, "weapon"), volume_m3: volume }];
    }
    if !inv.fuels.is_empty() {
        return vec![SlotSpec { role: "main", allowed: whitelist(inv.fuels.clone(), "fuel"), volume_m3: volume }];
    }
    if !inv.blueprint_classes.is_empty() {
        let (mut ins, mut outs) = (Vec::new(), Vec::new());
        for class in &inv.blueprint_classes {
            for bp in cat.blueprint_classes.get(class).into_iter().flatten() {
                if let Some((r, _)) = cat.recipes.get(bp) {
                    for i in &r.inputs {
                        let d = DefId::new(i.type_id.clone(), i.subtype_id.clone());
                        if !ins.contains(&d) {
                            ins.push(d);
                        }
                    }
                    for o in &r.outputs {
                        let d = DefId::new(o.type_id.clone(), o.subtype_id.clone());
                        if !outs.contains(&d) {
                            outs.push(d);
                        }
                    }
                }
            }
        }
        if has_two_inventories(&id.type_id) {
            return vec![
                SlotSpec { role: "input", allowed: whitelist(ins, "blueprints"), volume_m3: volume },
                SlotSpec { role: "output", allowed: whitelist(outs, "blueprints"), volume_m3: volume },
            ];
        }
        return vec![SlotSpec { role: "main", allowed: whitelist(ins, "blueprints"), volume_m3: volume }];
    }
    if id.type_id == "Drill" {
        let filter = ItemFilter { whitelist: true, types: vec!["Ore".into()], items: Vec::new() };
        return vec![SlotSpec { role: "main", allowed: Allowed::Filter { filter, source: "drill".into() }, volume_m3: volume }];
    }
    if let Some(c) = comp {
        let allowed = match cat.inventory_filters.get(c) {
            Some(f) => Allowed::Filter { filter: f.clone(), source: "component".into() },
            None => Allowed::Any,
        };
        return vec![SlotSpec { role: "main", allowed, volume_m3: volume }];
    }
    if let Some(v) = volume {
        return vec![SlotSpec { role: "main", allowed: Allowed::Any, volume_m3: Some(v) }];
    }
    Vec::new()
}

/// Inventare, deren Größe nicht in der Definition steht, sondern im Spielcode berechnet wird (Phase 19,
/// Fundstellen in `docs/analyse/inventar-quellen.md`):
/// - `MyCockpit.Init`: 1 m³ (`Vector3.One · 1`), nur wenn `HasInventory` (Standard true)
/// - `MyShipConnector.Init`: Volumen von Größe · Rastergröße · 0,8
/// - `MyShipDrill.Init`: Größe x·y·z · Rastergröße³ · 0,5
fn code_volume_m3(def: &crate::defs::BlockDef, type_id: &str) -> Option<f64> {
    let size = def.size.unwrap_or([1, 1, 1]).map(f64::from);
    let gs = def.grid_size?.cell_size_m();
    match type_id {
        "Cockpit" => (def.fields.get("HasInventory").map(|v| v.trim()) != Some("false")).then_some(1.0),
        "ShipConnector" => Some(size.iter().map(|s| s * gs * 0.8).product()),
        "Drill" => Some(size.iter().product::<f64>() * gs.powi(3) * 0.5),
        _ => None,
    }
}

/// Angaben zu einem Gegenstand: Name, Masse (kg), Volumen (L)
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemInfo {
    pub type_id: String,
    pub subtype_id: String,
    pub name: LocalizedName,
    pub mass_kg: Option<f64>,
    pub volume_l: Option<f64>,
}

pub fn item_info(cat: &Catalog, id: &DefId) -> Option<ItemInfo> {
    let (name, mass, vol) = if id.type_id == "Component" {
        let (c, _) = cat.components.get(&id.subtype_id)?;
        (c.display_name.clone(), c.mass_kg, c.volume_l)
    } else {
        let it = cat.items.iter().find(|i| i.id == *id)?;
        (it.display_name.clone(), it.mass_kg, it.volume_l)
    };
    Some(ItemInfo {
        type_id: id.type_id.clone(),
        subtype_id: id.subtype_id.clone(),
        name: cat.localized_name(name.as_deref(), &id.subtype_id),
        mass_kg: mass,
        volume_l: vol,
    })
}

/// Gegenstandsarten, die SE Designer neu anlegen kann (nur Subtyp, ohne Zusatzdaten wie Werkzeug-Entitäten)
pub fn is_simple(type_id: &str) -> bool {
    matches!(type_id, "Ore" | "Ingot" | "Component" | "AmmoMagazine" | "ConsumableItem" | "PhysicalObject" | "SeedItem" | "GasContainerObject" | "OxygenContainerObject")
}

/// Alle Gegenstände, die in ein Inventar mit dieser Regel dürfen und neu angelegt werden können
pub fn allowed_items(cat: &Catalog, allowed: &Allowed) -> Vec<ItemInfo> {
    let mut ids: Vec<DefId> = cat.items.iter().map(|i| i.id.clone()).collect();
    ids.extend(cat.components.values().map(|(c, _)| c.id.clone()));
    ids.retain(|id| is_simple(&id.type_id) && allowed.allows(id));
    ids.sort_by(|a, b| (&a.type_id, &a.subtype_id).cmp(&(&b.type_id, &b.subtype_id)));
    ids.dedup();
    ids.iter().filter_map(|id| item_info(cat, id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_typ_und_subtyp() {
        let f = ItemFilter { whitelist: true, types: vec!["Ore".into()], items: vec![DefId::new("Ingot", "Uranium")] };
        assert!(f.allows(&DefId::new("Ore", "Ice")));
        assert!(f.allows(&DefId::new("Ingot", "Uranium")));
        assert!(!f.allows(&DefId::new("Ingot", "Iron")));
    }
}
