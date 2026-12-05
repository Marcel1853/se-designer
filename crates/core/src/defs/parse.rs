//! Liest Block-, Komponenten-, Rezept- und Planetendefinitionen aus einer .sbc-Datei.
//!
//! Erkannte Formen (aus den echten Spiel- und Mod-Dateien):
//! - `<Definitions><CubeBlocks><Definition xsi:type="…">`
//! - `<Definitions><Components><Component>`
//! - `<Definitions><Blueprints><Blueprint>`
//! - `<Definitions><Definition xsi:type="PlanetGeneratorDefinition">` (Vanilla und Mods)
//! - `<Definitions><PlanetGeneratorDefinitions><PlanetGeneratorDefinition>` (ältere Form)

use super::types::*;
use super::parse_block::parse_block;
use crate::xml::{parse_bool, Element};

pub fn parse_definitions(root: &Element) -> DefsFile {
    let mut out = DefsFile::default();
    for section in root.elements() {
        match section.name.as_str() {
            "CubeBlocks" => {
                for d in section.children_named("Definition") {
                    if let Some(b) = parse_block(d) {
                        out.blocks.push(b);
                    }
                }
            }
            "Components" => {
                for c in section.children_named("Component") {
                    if let Some(c) = parse_component(c) {
                        out.components.push(c);
                    }
                }
            }
            "Blueprints" => {
                for b in section.children_named("Blueprint") {
                    if let Some(r) = parse_recipe(b) {
                        out.recipes.push(r);
                    }
                }
            }
            "PlanetGeneratorDefinitions" => {
                for p in section.children_named("PlanetGeneratorDefinition") {
                    if let Some(p) = parse_planet(p) {
                        out.planets.push(p);
                    }
                }
            }
            "CategoryClasses" => {
                for c in section.children_named("Category") {
                    let Some(name) = c.child_text("Name") else { continue };
                    out.categories.push(CategoryDef {
                        name,
                        display_name: c.child_text("DisplayName"),
                        is_tool: c.child_bool("IsToolCategory").unwrap_or(false),
                        items: c
                            .child("ItemIds")
                            .map(|i| i.children_named("string").map(|s| s.text()).filter(|s| !s.is_empty()).collect())
                            .unwrap_or_default(),
                    });
                }
            }
            "BlockVariantGroups" => {
                for g in section.children_named("BlockVariantGroup") {
                    let Some(id) = g.child("Id").and_then(|i| i.attr("Subtype")).map(str::to_string) else { continue };
                    let blocks = g
                        .child("Blocks")
                        .map(|b| {
                            b.children_named("Block")
                                .filter_map(|x| Some(DefId::new(strip_ob(x.attr("Type")?), x.attr("Subtype").unwrap_or("").to_string())))
                                .collect()
                        })
                        .unwrap_or_default();
                    out.variant_groups.push(VariantGroupDef {
                        id,
                        display_name: g.child_text("DisplayName"),
                        icon: g.child_text("Icon"),
                        blocks,
                    });
                }
            }
            "EntityComponents" => {
                for c in section.children_named("EntityComponent") {
                    if !c.xsi_type().is_some_and(|t| t.contains("InventoryComponentDefinition")) {
                        continue;
                    }
                    let Some(subtype) = c.path(&["Id", "SubtypeId"]).map(|e| e.text()).filter(|t| !t.is_empty()) else { continue };
                    let volume = c.child_f64("Volume").or_else(|| {
                        let s = c.child("Size")?;
                        Some(s.attr_f64("x")? * s.attr_f64("y")? * s.attr_f64("z")?)
                    });
                    let constraint = c.child("InputConstraint").map(|ic| {
                        let mut f = ItemFilter { whitelist: ic.attr("Whitelist").and_then(parse_bool).unwrap_or(true), ..Default::default() };
                        for e in ic.children_named("Entry") {
                            let ty = e.child_text("TypeId").or_else(|| e.attr("Type").map(str::to_string)).map(|t| strip_ob(&t).to_string());
                            let sub = e.child_text("SubtypeId").or_else(|| e.attr("Subtype").map(str::to_string)).filter(|s| !s.is_empty());
                            match (ty, sub) {
                                (Some(t), Some(s)) => f.items.push(DefId::new(t, s)),
                                (Some(t), None) => f.types.push(t),
                                _ => {}
                            }
                        }
                        f
                    });
                    if let Some(volume_m3) = volume {
                        out.inventories.push(InventoryDef { subtype, volume_m3, constraint });
                    } else if constraint.is_some() {
                        out.inventories.push(InventoryDef { subtype, volume_m3: 0.0, constraint });
                    }
                }
            }
            "PhysicalItems" => {
                for i in section.children_named("PhysicalItem") {
                    if let Some(id) = parse_id(i) {
                        out.items.push(ItemDef {
                            id,
                            display_name: i.child_text("DisplayName"),
                            mass_kg: i.child_f64("Mass"),
                            volume_l: i.child_f64("Volume"),
                        });
                    }
                }
            }
            "AmmoMagazines" => {
                for i in section.children_named("AmmoMagazine") {
                    if let Some(id) = parse_id(i) {
                        out.items.push(ItemDef { id, display_name: i.child_text("DisplayName"), mass_kg: i.child_f64("Mass"), volume_l: i.child_f64("Volume") });
                    }
                }
            }
            "BlueprintClassEntries" => {
                for e in section.children_named("Entry") {
                    if let (Some(c), Some(b)) = (e.attr("Class"), e.attr("BlueprintSubtypeId")) {
                        out.blueprint_classes.push((c.to_string(), b.to_string()));
                    }
                }
            }
            "Weapons" => {
                for w in section.children_named("Weapon") {
                    let Some(id) = parse_id(w) else { continue };
                    let ammo = w
                        .child("AmmoMagazines")
                        .map(|a| a.children_named("AmmoMagazine").filter_map(|m| m.attr("Subtype").map(|s| DefId::new("AmmoMagazine".to_string(), s.to_string()))).collect())
                        .unwrap_or_default();
                    out.weapons.push((id.subtype_id, ammo));
                }
            }
            "EntityContainers" => {
                for c in section.children_named("Container") {
                    let Some(id) = parse_id(c) else { continue };
                    let inv = c.child("DefaultComponents").and_then(|d| {
                        d.children_named("Component").find(|x| x.attr("BuilderType").is_some_and(|b| b.ends_with("_Inventory") || b.ends_with("_InventoryAggregate")))
                    });
                    if let Some(x) = inv {
                        out.containers.push((DefId::new(strip_ob(&id.type_id).to_string(), id.subtype_id), x.attr("SubtypeId").unwrap_or("").to_string()));
                    }
                }
            }
            "GasProperties" => {
                for g in section.children_named("Gas") {
                    if let Some(id) = parse_id(g) {
                        out.gases.push(GasDef { subtype: id.subtype_id, energy_density: g.child_f64("EnergyDensity") });
                    }
                }
            }
            "AssetModifiers" => {
                for a in section.children_named("AssetModifier") {
                    let Some(subtype) = a.child("Id").and_then(|i| i.attr("Subtype")).map(str::to_string).filter(|s| !s.is_empty()) else { continue };
                    out.skins.push(SkinDef {
                        subtype,
                        icon: a.child_text("Icon"),
                        dlcs: a.children_named("DLC").map(|e| e.text()).filter(|t| !t.is_empty()).collect(),
                        textures: a
                            .child("Textures")
                            .map(|t| {
                                t.children_named("Texture")
                                    .filter_map(|x| Some((x.attr("Location")?.to_string(), x.attr("Type")?.to_string(), x.attr("Filepath")?.to_string())))
                                    .collect()
                            })
                            .unwrap_or_default(),
                    });
                }
            }
            "DLCs" => {
                for d in section.children_named("DLC") {
                    if let Some(id) = d.path(&["Id", "SubtypeId"]).map(|e| e.text()).filter(|t| !t.is_empty()) {
                        out.dlcs.push(DlcDef {
                            id,
                            app_id: d.child_text("AppId").and_then(|a| a.parse().ok()),
                            display_name: d.child_text("DisplayNameStringId"),
                        });
                    }
                }
            }
            "Definition" => {
                let t = section.xsi_type().unwrap_or("");
                if t.contains("PlanetGeneratorDefinition") {
                    if let Some(p) = parse_planet(section) {
                        out.planets.push(p);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

pub(super) fn parse_id(el: &Element) -> Option<DefId> {
    let id = el.child("Id")?;
    // Form 1: <Id><TypeId/><SubtypeId/></Id>; Form 2: <Id Type="…" Subtype="…"/>
    let type_id = id
        .child_text("TypeId")
        .or_else(|| id.attr("Type").map(str::to_string))
        .unwrap_or_default();
    let subtype_id = id
        .child_text("SubtypeId")
        .or_else(|| id.attr("Subtype").map(str::to_string))
        .unwrap_or_default();
    if type_id.is_empty() && subtype_id.is_empty() {
        return None;
    }
    Some(DefId { type_id: strip_ob(&type_id), subtype_id })
}

/// `MyObjectBuilder_Thrust` → `Thrust` (TypeIds kommen in beiden Schreibweisen vor).
pub fn strip_ob(s: &str) -> String {
    s.trim().strip_prefix("MyObjectBuilder_").unwrap_or(s.trim()).to_string()
}

fn parse_component(c: &Element) -> Option<ComponentDef> {
    Some(ComponentDef {
        id: parse_id(c)?,
        display_name: c.child_text("DisplayName"),
        mass_kg: c.child_f64("Mass"),
        volume_l: c.child_f64("Volume"),
    })
}

fn item_amount(i: &Element) -> Option<ItemAmount> {
    Some(ItemAmount {
        type_id: strip_ob(i.attr("TypeId")?),
        subtype_id: i.attr("SubtypeId")?.trim().to_string(),
        amount: i.attr_f64("Amount")?,
    })
}

fn parse_recipe(b: &Element) -> Option<RecipeDef> {
    let inputs = b
        .child("Prerequisites")
        .map(|p| p.children_named("Item").filter_map(item_amount).collect())
        .unwrap_or_default();
    let mut outputs: Vec<ItemAmount> = b
        .child("Results")
        .map(|r| r.children_named("Item").filter_map(item_amount).collect())
        .unwrap_or_default();
    // Ältere Form: ein einzelnes <Result Amount TypeId SubtypeId/>
    if let Some(r) = b.child("Result").and_then(item_amount) {
        outputs.push(r);
    }
    Some(RecipeDef {
        id: parse_id(b)?,
        display_name: b.child_text("DisplayName"),
        inputs,
        outputs,
        time_s: b.child_f64("BaseProductionTimeInSeconds"),
        ignore_efficiency: b.child_bool("IgnoreEfficiencyMultiplier").unwrap_or(false),
    })
}

fn parse_planet(p: &Element) -> Option<PlanetDef> {
    let atmosphere = p.child("Atmosphere").map(|a| Atmosphere {
        breathable: a.child_text("Breathable").and_then(|t| parse_bool(&t)),
        oxygen_density: a.child_f64("OxygenDensity"),
        density: a.child_f64("Density"),
        limit_altitude: a.child_f64("LimitAltitude"),
        max_wind_speed: a.child_f64("MaxWindSpeed"),
    });
    let hill_params = p
        .child("HillParams")
        .and_then(|h| Some((h.attr_f64("Min")?, h.attr_f64("Max")?)));
    Some(PlanetDef {
        id: parse_id(p)?,
        display_name: p.child_text("DisplayName"),
        surface_gravity_g: p.child_f64("SurfaceGravity"),
        gravity_falloff_power: p.child_f64("GravityFalloffPower"),
        has_atmosphere: p.child_bool("HasAtmosphere"),
        atmosphere,
        hill_params,
    })
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
