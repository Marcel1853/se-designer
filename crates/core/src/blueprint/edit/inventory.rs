//! Inventar einer Blaupause lesen und füllen (Phase 15). Fundstellen: `docs/analyse/inventar-quellen.md`.
//!
//! Aufbau wie vom Spiel gespeichert: `<ComponentContainer><Components><ComponentData><TypeId>MyInventoryBase</TypeId>
//! <Component xsi:type="MyObjectBuilder_Inventory">` (bzw. `MyObjectBuilder_InventoryAggregate` mit zwei Inventaren
//! unter `<Inventories>`: Eingang, Ausgang) mit `<Items>`, `<nextItemId>`, `<Volume>` (m³) …
//! Vorhandene Gegenstände bleiben Zeichen für Zeichen erhalten; neue werden wie beim Spiel geschrieben.
//! Beim Einfügen einer Blaupause entfernt das Spiel den Inhalt nicht (`MyObjectBuilder_CubeGrid.SetupForGridPaste`).

use super::EditError;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::DefId;
use crate::inventory::{has_two_inventories, is_simple, item_info, slots_for, Allowed};
use crate::xml::lossless::{element_from_snippet, LDoc, LElement, LNode};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvItemView {
    pub type_id: String,
    pub subtype_id: String,
    pub amount: f64,
    pub name: Option<crate::catalog::LocalizedName>,
    pub mass_kg: Option<f64>,
    pub volume_l: Option<f64>,
    /// von SE Designer änderbar (einfache Gegenstände ohne Zusatzdaten)
    pub editable: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvSlotView {
    pub role: &'static str,
    /// Fassungsvermögen (m³): aus der Blaupause, sonst aus der Definition
    pub volume_m3: Option<f64>,
    pub from_file: bool,
    pub allowed: Allowed,
    pub items: Vec<InvItemView>,
    pub used_l: f64,
    pub mass_kg: f64,
    /// Gegenstände ohne bekannte Masse/Volumen
    pub unknown: usize,
}

/// Inventar-Elemente eines Blocks in Reihenfolge (einfach: eins; Aggregat: Eingang, Ausgang)
fn inventories(el: &LElement) -> Vec<&LElement> {
    let Some(comps) = el.path(&["ComponentContainer", "Components"]) else { return Vec::new() };
    for cd in comps.children_named("ComponentData") {
        let Some(c) = cd.child("Component") else { continue };
        match c.xsi_type() {
            Some(t) if t.ends_with("_InventoryAggregate") => {
                return c.child("Inventories").map(|i| i.elements().collect()).unwrap_or_default();
            }
            Some(t) if t.ends_with("_Inventory") => return vec![c],
            _ => {}
        }
    }
    Vec::new()
}

fn inventory_mut(el: &mut LElement, slot: usize) -> Option<&mut LElement> {
    let comps = el.child_mut("ComponentContainer")?.child_mut("Components")?;
    let idx = comps.children.iter().position(|n| {
        n.as_element().and_then(|cd| cd.child("Component")).and_then(|c| c.xsi_type()).is_some_and(|t| t.ends_with("_Inventory") || t.ends_with("_InventoryAggregate"))
    })?;
    let c = comps.children[idx].as_element_mut()?.child_mut("Component")?;
    if c.xsi_type().is_some_and(|t| t.ends_with("_InventoryAggregate")) {
        let invs = c.child_mut("Inventories")?;
        let pos: Vec<usize> = invs.children.iter().enumerate().filter(|(_, n)| n.as_element().is_some()).map(|(i, _)| i).collect();
        invs.children.get_mut(*pos.get(slot)?)?.as_element_mut()
    } else if slot == 0 {
        Some(c)
    } else {
        None
    }
}

/// (Typ, Subtyp, Menge) eines Eintrags
fn item_of(doc: &LDoc, it: &LElement) -> Option<(String, String, f64)> {
    let pc = it.child("PhysicalContent")?;
    let ty = pc.xsi_type()?.trim_start_matches("MyObjectBuilder_").to_string();
    let sub = doc.child_text(pc, "SubtypeName").unwrap_or_default();
    let amount = doc.child_text(it, "Amount")?.trim().parse().ok()?;
    Some((ty, sub, amount))
}

/// Menge wie das Spiel (`MyFixedPoint`, 6 Nachkommastellen) bzw. ganzzahlig bei Stückgut
fn fmt_amount(type_id: &str, v: f64) -> String {
    if matches!(type_id, "Ore" | "Ingot") {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        format!("{}", v.round() as i64)
    }
}

pub(super) fn indent_of(doc: &LDoc, parent: &LElement, idx: usize) -> String {
    idx.checked_sub(1)
        .and_then(|p| doc.raw_text(&parent.children[p]))
        .filter(|t| t.trim().is_empty())
        .unwrap_or("\n")
        .to_string()
}

pub(super) fn wrap_parse(xml: &str) -> Option<LElement> {
    let w = element_from_snippet(&format!("<w xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">{xml}</w>")).ok()?;
    w.children.into_iter().find_map(|n| match n {
        LNode::Element(e) => Some(e),
        _ => None,
    })
}

fn new_item_xml(ind: &str, id: &DefId, amount: &str, item_id: u64) -> String {
    let i = |n: usize| format!("{ind}{}", "  ".repeat(n));
    let extra = match id.type_id.as_str() {
        "AmmoMagazine" => format!("{}<ProjectilesCount>0</ProjectilesCount>", i(2)),
        "GasContainerObject" => format!("{}<GasLevel>1</GasLevel>", i(2)),
        "OxygenContainerObject" => format!("{}<GasLevel>1</GasLevel>", i(2)),
        _ => String::new(),
    };
    format!(
        "<MyObjectBuilder_InventoryItem>{}<Amount>{amount}</Amount>{}<PhysicalContent xsi:type=\"MyObjectBuilder_{}\">{}<SubtypeName>{}</SubtypeName>{extra}{}</PhysicalContent>{}<ItemId>{item_id}</ItemId>{}</MyObjectBuilder_InventoryItem>",
        i(1), i(1), id.type_id, i(2), id.subtype_id, i(1), i(1), i(0)
    )
}

/// Leeres Inventar wie vom Spiel gespeichert (Werte aus echten Blaupausen)
fn empty_inventory_xml(ind: &str, tag: &str, volume_m3: f64, flags: &str) -> String {
    let i = |n: usize| format!("{ind}{}", "  ".repeat(n));
    format!(
        "<{tag} xsi:type=\"MyObjectBuilder_Inventory\">{}<CanPutItems>true</CanPutItems>{}<Items />{}<nextItemId>0</nextItemId>{}<Volume>{volume_m3}</Volume>{}<Mass>9223372036854.775807</Mass>{}<MaxItemCount>2147483647</MaxItemCount>{}<Size xsi:nil=\"true\" />{}<InventoryFlags>{flags}</InventoryFlags>{}<RemoveEntityOnEmpty>false</RemoveEntityOnEmpty>{}</{tag}>",
        i(1), i(1), i(1), i(1), i(1), i(1), i(1), i(1), i(1), i(0)
    )
}

/// `<ComponentContainer>` mit einem bzw. zwei leeren Inventaren anlegen
fn add_container(doc: &LDoc, el: &mut LElement, type_id: &str, volume_m3: f64) {
    let ind = el.children.iter().position(|n| n.as_element().is_some()).map(|p| indent_of(doc, el, p)).unwrap_or_else(|| "\n".into());
    let i = |n: usize| format!("{ind}{}", "  ".repeat(n));
    let component = if has_two_inventories(type_id) {
        format!(
            "<Component xsi:type=\"MyObjectBuilder_InventoryAggregate\">{}<InventoryId>Inventory</InventoryId>{}<CanPutItems>true</CanPutItems>{}<Inventories>{}{}{}{}{}</Inventories>{}</Component>",
            i(4), i(4), i(4),
            i(5), empty_inventory_xml(&i(5), "MyObjectBuilder_InventoryBase", volume_m3, "CanReceive"),
            i(5), empty_inventory_xml(&i(5), "MyObjectBuilder_InventoryBase", volume_m3, "CanSend"),
            i(4), i(3)
        )
    } else {
        empty_inventory_xml(&i(3), "Component", volume_m3, "CanReceive")
    };
    let xml = format!(
        "<ComponentContainer>{}<Components>{}<ComponentData>{}<TypeId>MyInventoryBase</TypeId>{}{component}{}</ComponentData>{}</Components>{}</ComponentContainer>",
        i(1), i(2), i(3), i(3), i(2), i(1), i(0)
    );
    let Some(node) = wrap_parse(&xml) else { return };
    // Lage wie MyObjectBuilder_CubeBlock: nach ShareMode
    let after = ["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode"];
    let pos = after.iter().filter_map(|a| el.child_index(a)).max().map_or(el.children.len(), |p| p + 1);
    el.children.splice(pos..pos, [LNode::raw_text(ind.clone()), LNode::Element(node)]);
}

impl Blueprint {
    /// Inventare eines Blocks mit Inhalt, Regel und Füllstand
    pub fn block_inventory(&self, cat: &Catalog, grid: usize, block: usize) -> Vec<InvSlotView> {
        let Some(b) = self.grids.get(grid).and_then(|g| g.blocks.get(block)) else { return Vec::new() };
        let specs = slots_for(cat, &b.def_id());
        let Some((_, el)) = self.block_element(grid, block) else { return Vec::new() };
        let invs = inventories(el);
        let n = specs.len().max(invs.len());
        (0..n)
            .map(|k| {
                let spec = specs.get(k);
                let inv = invs.get(k);
                let file_volume = inv.and_then(|i| self.doc.child_text(i, "Volume")).and_then(|t| t.trim().parse::<f64>().ok());
                let mut view = InvSlotView {
                    role: spec.map_or(if k == 0 { "main" } else { "output" }, |s| s.role),
                    volume_m3: file_volume.or(spec.and_then(|s| s.volume_m3)),
                    from_file: file_volume.is_some(),
                    allowed: spec.map_or(Allowed::Any, |s| s.allowed.clone()),
                    items: Vec::new(),
                    used_l: 0.0,
                    mass_kg: 0.0,
                    unknown: 0,
                };
                for it in inv.and_then(|i| i.child("Items")).into_iter().flat_map(|i| i.children_named("MyObjectBuilder_InventoryItem")) {
                    let Some((ty, sub, amount)) = item_of(&self.doc, it) else { continue };
                    let info = item_info(cat, &DefId::new(ty.clone(), sub.clone()));
                    match info.as_ref().and_then(|i| Some((i.mass_kg?, i.volume_l?))) {
                        Some((m, v)) => {
                            view.mass_kg += m * amount;
                            view.used_l += v * amount;
                        }
                        None => view.unknown += 1,
                    }
                    view.items.push(InvItemView {
                        editable: is_simple(&ty),
                        name: info.as_ref().map(|i| i.name.clone()),
                        mass_kg: info.as_ref().and_then(|i| i.mass_kg),
                        volume_l: info.as_ref().and_then(|i| i.volume_l),
                        type_id: ty,
                        subtype_id: sub,
                        amount,
                    });
                }
                view
            })
            .collect()
    }

    /// Menge eines Gegenstands in Inventar `slot` setzen (0 = entfernen), für alle gewählten Blöcke; ein Undo-Schritt.
    /// `multiplier`: Inventar-Multiplikator der Welt für Blöcke ohne gespeichertes Volumen.
    pub fn set_inventory_amount(&mut self, cat: &Catalog, selection: &[(usize, usize)], slot: usize, item: &DefId, amount: f64) -> Result<usize, EditError> {
        if !is_simple(&item.type_id) {
            return Err(EditError::ItemNotAllowed(format!("{}/{}", item.type_id, item.subtype_id)));
        }
        let info = item_info(cat, item).ok_or_else(|| EditError::UnknownBlock(format!("{}/{}", item.type_id, item.subtype_id)))?;
        let amount = amount.max(0.0);
        // Prüfen: Regel und Platz je Block
        for &(g, b) in selection {
            let views = self.block_inventory(cat, g, b);
            let v = views.get(slot).ok_or(EditError::ItemNotAllowed("kein Inventar".into()))?;
            if amount > 0.0 && !v.allowed.allows(item) {
                return Err(EditError::ItemNotAllowed(format!("{}/{}", item.type_id, item.subtype_id)));
            }
            let current = v.items.iter().filter(|i| i.type_id == item.type_id && i.subtype_id == item.subtype_id).map(|i| i.amount).sum::<f64>();
            if let (Some(cap), Some(vol)) = (v.volume_m3, info.volume_l) {
                let after = v.used_l + (amount - current) * vol;
                if after > cap * 1000.0 + 1e-6 {
                    return Err(EditError::InventoryFull(format!("{:.1} / {:.1} L", after, cap * 1000.0)));
                }
            }
        }
        let specs: Vec<(String, f64)> = selection
            .iter()
            .map(|&(g, b)| {
                let id = self.grids[g].blocks[b].def_id();
                let vol = slots_for(cat, &id).first().and_then(|s| s.volume_m3).unwrap_or(0.0);
                (id.type_id, vol)
            })
            .collect();
        let item = item.clone();
        let index: std::collections::HashMap<(usize, usize), usize> = selection.iter().enumerate().map(|(i, k)| (*k, i)).collect();
        self.edit_blocks(selection.to_vec(), "inventory", |doc, el, key| {
            let (type_id, vol) = &specs[index[&key]];
            if inventories(el).is_empty() {
                if amount <= 0.0 {
                    return;
                }
                add_container(doc, el, type_id, *vol);
            }
            let Some(inv) = inventory_mut(el, slot) else { return };
            set_amount(doc, inv, &item, amount);
        })
    }

    /// Masse aller Inventarinhalte (kg) – für die Physik („Inhalt der Blaupause“)
    pub fn inventory_mass_kg(&self, cat: &Catalog) -> f64 {
        let mut m = 0.0;
        for (g, grid) in self.grids.iter().enumerate() {
            for b in 0..grid.blocks.len() {
                let Some((_, el)) = self.block_element(g, b) else { continue };
                for inv in inventories(el) {
                    for it in inv.child("Items").into_iter().flat_map(|i| i.children_named("MyObjectBuilder_InventoryItem")) {
                        if let Some((ty, sub, amount)) = item_of(&self.doc, it) {
                            m += item_info(cat, &DefId::new(ty, sub)).and_then(|i| i.mass_kg).unwrap_or(0.0) * amount;
                        }
                    }
                }
            }
        }
        m
    }
}

/// Menge in einem Inventar-Element setzen: vorhandener Eintrag ändern/entfernen oder neuen anhängen
fn set_amount(doc: &LDoc, inv: &mut LElement, item: &DefId, amount: f64) {
    let Some(items_pos) = inv.child_index("Items") else { return };
    let ind_items = indent_of(doc, inv, items_pos);
    let child_ind = format!("{ind_items}  ");
    let old = inv.children[items_pos].as_element().cloned().unwrap_or_else(|| element_from_snippet("<Items />").expect("gültig"));
    let mut parts: Vec<String> = Vec::new();
    let mut found = false;
    for it in old.children_named("MyObjectBuilder_InventoryItem") {
        let same = item_of(doc, it).is_some_and(|(t, s, _)| t == item.type_id && s == item.subtype_id) && !found;
        if same {
            found = true;
            if amount <= 0.0 {
                continue;
            }
            let mut e = it.clone();
            if let Some(a) = e.child_mut("Amount") {
                a.set_text(&fmt_amount(&item.type_id, amount));
            }
            parts.push(doc.element_string(&e));
        } else {
            parts.push(doc.element_string(it));
        }
    }
    if !found && amount > 0.0 {
        let next: u64 = doc.child_text(inv, "nextItemId").and_then(|t| t.trim().parse().ok()).unwrap_or(0);
        parts.push(new_item_xml(&child_ind, item, &fmt_amount(&item.type_id, amount), next));
        if let Some(n) = inv.child_mut("nextItemId") {
            n.set_text(&(next + 1).to_string());
        }
    }
    let xml = if parts.is_empty() {
        "<Items />".to_string()
    } else {
        format!("<Items>{}{ind_items}</Items>", parts.iter().map(|p| format!("{child_ind}{p}")).collect::<String>())
    };
    if let Some(e) = wrap_parse(&xml) {
        inv.children[items_pos] = LNode::Element(e);
    }
}
