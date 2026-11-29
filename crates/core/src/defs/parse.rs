//! Liest Block-, Komponenten-, Rezept- und Planetendefinitionen aus einer .sbc-Datei.
//!
//! Erkannte Formen (aus den echten Spiel- und Mod-Dateien):
//! - `<Definitions><CubeBlocks><Definition xsi:type="…">`
//! - `<Definitions><Components><Component>`
//! - `<Definitions><Blueprints><Blueprint>`
//! - `<Definitions><Definition xsi:type="PlanetGeneratorDefinition">` (Vanilla und Mods)
//! - `<Definitions><PlanetGeneratorDefinitions><PlanetGeneratorDefinition>` (ältere Form)

use super::types::*;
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

fn parse_id(el: &Element) -> Option<DefId> {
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

fn parse_block(d: &Element) -> Option<BlockDef> {
    let id = parse_id(d)?;
    let size = d.child("Size").and_then(vec3i);
    let center = d.child("Center").and_then(vec3i);
    let components = d
        .child("Components")
        .map(|c| c.children_named("Component").filter_map(component_amount).collect())
        .unwrap_or_default();
    let critical_component = d.child("CriticalComponent").and_then(component_amount_critical);

    let xsi_type = d.xsi_type().map(str::to_string);
    // Nur Triebwerke: Gyroskope haben auch `<ForceMagnitude>` (Drehmoment), sind aber keine.
    let is_thrust = xsi_type.as_deref().is_some_and(|t| t.contains("ThrustDefinition"))
        || (id.type_id == "Thrust" && d.child("ForceMagnitude").is_some());

    let fields = d
        .elements()
        .filter(|e| e.is_leaf() && e.attrs.is_empty())
        .filter_map(|e| {
            let t = e.text();
            (!t.is_empty()).then(|| (e.name.clone(), t))
        })
        .chain(
            // Attribute einfacher Elemente als „Name.Attribut“ (z. B. `MinFieldSize.x`, `ColorMinimalPower.Hex`)
            d.elements().filter(|e| e.is_leaf() && !e.attrs.is_empty()).flat_map(|e| {
                e.attrs.iter().map(|(k, v)| (format!("{}.{}", e.name, k), v.clone())).collect::<Vec<_>>()
            }),
        )
        .collect();

    Some(BlockDef {
        xsi_type,
        display_name: d.child_text("DisplayName"),
        grid_size: d.child_text("CubeSize").and_then(|s| GridSize::parse(&s)),
        size,
        center,
        components,
        critical_component,
        pair_name: d.child_text("BlockPairName"),
        public: d.child_bool("Public"),
        gui_visible: d.child_bool("GuiVisible"),
        icon: d.child_text("Icon"),
        model: d.child_text("Model"),
        ranges: d
            .elements()
            .filter_map(|e| Some((e.name.clone(), (e.attr_f64("Min")?, e.attr_f64("Max")?, e.attr_f64("Default")?))))
            .collect(),
        is_airtight: d.child_bool("IsAirTight"),
        mount_points: d
            .child("MountPoints")
            .map(|m| {
                m.children_named("MountPoint")
                    .filter(|p| p.attr("Enabled").and_then(parse_bool) != Some(false))
                    .filter_map(|p| {
                        let side = match p.attr("Side")? {
                            "Right" => 0,
                            "Top" => 1,
                            "Front" => 2,
                            "Left" => 3,
                            "Bottom" => 4,
                            "Back" => 5,
                            _ => return None,
                        };
                        let f = |n: &str| p.attr_f64(n).unwrap_or(0.0) as f32;
                        Some(MountPoint {
                            side,
                            start: [f("StartX"), f("StartY")],
                            end: [f("EndX"), f("EndY")],
                            // Standard true (`MyObjectBuilder_CubeBlockDefinition.MountPoint..ctor`)
                            pressurized_when_open: p.attr("PressurizedWhenOpen").and_then(parse_bool).unwrap_or(true),
                            pressurized_when_closed: p.attr("PressurizedWhenClosed").and_then(parse_bool).unwrap_or(true),
                            exclusion_mask: p.attr("ExclusionMask").and_then(|v| v.trim().parse().ok()).unwrap_or(0),
                            properties_mask: p.attr("PropertiesMask").and_then(|v| v.trim().parse().ok()).unwrap_or(0),
                            coupling_tag: p.attr("CouplingTag").map(str::to_string).filter(|s| !s.is_empty()),
                            allow_coupling_with_itself: p.attr("AllowCouplingWithItself").and_then(parse_bool).unwrap_or(false),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
        mount_points_defined: d.child("MountPoints").is_some(),
        cube: d.child("CubeDefinition").and_then(|c| {
            Some(CubeDef {
                topology: c.child_text("CubeTopology")?,
                sides: c.child("Sides")?.children_named("Side").filter_map(|s| s.attr("Model").map(str::to_string)).collect(),
            })
        }),
        model_offset: d.child("ModelOffset").and_then(|o| Some([o.attr_f64("x")?, o.attr_f64("y")?, o.attr_f64("z")?])),
        stored_gas: d.path(&["StoredGasId", "SubtypeId"]).map(|e| e.text()).filter(|t| !t.is_empty()),
        inventory: BlockInventoryDef {
            blueprint_classes: d.child("BlueprintClasses").map(|b| b.children_named("Class").map(|c| c.text()).filter(|t| !t.is_empty()).collect()).unwrap_or_default(),
            fuels: d
                .child("FuelInfos")
                .map(|f| f.children_named("FuelInfo").filter_map(parse_id).map(|i| DefId::new(strip_ob(&i.type_id).to_string(), i.subtype_id)).collect())
                .unwrap_or_default(),
            weapon: d.child("WeaponDefinitionId").and_then(|w| w.attr("Subtype").map(str::to_string)),
            max_volume_m3: d.child_f64("InventoryMaxVolume").or_else(|| {
                let s = d.child("InventorySize")?;
                Some(s.child_f64("X")? * s.child_f64("Y")? * s.child_f64("Z")?)
            }),
        },
        dlcs: d.children_named("DLC").map(|e| e.text()).filter(|t| !t.is_empty()).collect(),
        thrust: is_thrust.then(|| parse_thrust(d)),
        upgrades: d
            .child("Upgrades")
            .map(|u| {
                u.children_named("MyUpgradeModuleInfo")
                    .filter_map(|m| Some((m.child_text("UpgradeType")?, m.child_f64("Modifier")?, m.child_text("ModifierType").unwrap_or_default())))
                    .collect()
            })
            .unwrap_or_default(),
        fields,
        id,
    })
}

/// Ganzzahliger Vektor in beiden Formen des Spiels: `<Size x="1" y="1" z="2" />` oder
/// `<Size><X>1</X><Y>1</Y><Z>2</Z></Size>` (z. B. die Leitern in CubeBlocks_Interiors.sbc).
fn vec3i(s: &Element) -> Option<[i32; 3]> {
    let get = |lower: &str, upper: &str| -> Option<i32> {
        let v = s.attr(lower).map(str::to_string).or_else(|| s.child_text(upper))?;
        v.trim().parse().ok()
    };
    Some([get("x", "X")?, get("y", "Y")?, get("z", "Z")?])
}

fn component_amount(c: &Element) -> Option<ComponentAmount> {
    Some(ComponentAmount {
        subtype: c.attr("Subtype")?.trim().to_string(),
        count: c.attr("Count")?.trim().parse().ok()?,
    })
}

fn component_amount_critical(c: &Element) -> Option<ComponentAmount> {
    Some(ComponentAmount {
        subtype: c.attr("Subtype")?.trim().to_string(),
        count: c.attr("Index").and_then(|i| i.trim().parse().ok()).unwrap_or(0),
    })
}

fn parse_thrust(d: &Element) -> ThrustDef {
    let fuel = d.child("FuelConverter").map(|f| FuelConverter {
        fuel_id: f.child("FuelId").and_then(|id| {
            Some(DefId {
                type_id: strip_ob(&id.child_text("TypeId")?),
                subtype_id: id.child_text("SubtypeId")?,
            })
        }),
        efficiency: f.child_f64("Efficiency"),
    });
    ThrustDef {
        thruster_type: d.child_text("ThrusterType"),
        force_magnitude_n: d.child_f64("ForceMagnitude"),
        max_power_mw: d.child_f64("MaxPowerConsumption"),
        min_power_mw: d.child_f64("MinPowerConsumption"),
        min_planetary_influence: d.child_f64("MinPlanetaryInfluence"),
        max_planetary_influence: d.child_f64("MaxPlanetaryInfluence"),
        effectiveness_at_min_influence: d.child_f64("EffectivenessAtMinInfluence"),
        effectiveness_at_max_influence: d.child_f64("EffectivenessAtMaxInfluence"),
        needs_atmosphere_for_influence: d.child_bool("NeedsAtmosphereForInfluence"),
        consumption_factor_per_g: d.child_f64("ConsumptionFactorPerG"),
        fuel,
    }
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
mod tests {
    use super::*;
    use crate::xml::parse;

    #[test]
    fn block_mit_doppelten_komponenten() {
        let root = parse(
            r#"<Definitions><CubeBlocks>
              <Definition xsi:type="MyObjectBuilder_ThrustDefinition">
                <Id><TypeId>Thrust</TypeId><SubtypeId>T</SubtypeId></Id>
                <CubeSize>Small</CubeSize><Size x="1" y="1" z="2" />
                <Components>
                  <Component Subtype="SteelPlate" Count="1" />
                  <Component Subtype="Thrust" Count="1" />
                  <Component Subtype="SteelPlate" Count="2" />
                </Components>
                <ForceMagnitude>14400</ForceMagnitude>
              </Definition>
            </CubeBlocks></Definitions>"#,
        )
        .unwrap();
        let f = parse_definitions(&root);
        let b = &f.blocks[0];
        assert_eq!(b.size, Some([1, 1, 2]));
        assert_eq!(b.grid_size, Some(GridSize::Small));
        let t = b.component_totals();
        assert_eq!(t[0], ComponentAmount { subtype: "SteelPlate".into(), count: 3 });
        assert_eq!(b.thrust.as_ref().unwrap().force_magnitude_n, Some(14400.0));
        assert_eq!(b.thrust.as_ref().unwrap().min_planetary_influence, None);
    }

    #[test]
    fn groesse_in_beiden_formen() {
        let root = parse(r#"<Definitions><CubeBlocks>
            <Definition><Id><TypeId>Ladder2</TypeId><SubtypeId /></Id><Size><X>1</X><Y>2</Y><Z>3</Z></Size></Definition>
            <Definition><Id><TypeId>A</TypeId><SubtypeId>B</SubtypeId></Id><Size x="3" y="2" z="1"/></Definition>
            </CubeBlocks></Definitions>"#).unwrap();
        let f = parse_definitions(&root);
        assert_eq!(f.blocks[0].id.subtype_id, "");
        assert_eq!(f.blocks[0].size, Some([1, 2, 3]));
        assert_eq!(f.blocks[1].size, Some([3, 2, 1]));
    }

    #[test]
    fn planet_in_beiden_formen() {
        let a = parse(r#"<Definitions><Definition xsi:type="PlanetGeneratorDefinition"><Id><TypeId>PlanetGeneratorDefinition</TypeId><SubtypeId>A</SubtypeId></Id><SurfaceGravity>1.0</SurfaceGravity></Definition></Definitions>"#).unwrap();
        let b = parse(r#"<Definitions><PlanetGeneratorDefinitions><PlanetGeneratorDefinition><Id><TypeId>PlanetGeneratorDefinition</TypeId><SubtypeId>B</SubtypeId></Id></PlanetGeneratorDefinition></PlanetGeneratorDefinitions></Definitions>"#).unwrap();
        assert_eq!(parse_definitions(&a).planets[0].surface_gravity_g, Some(1.0));
        assert_eq!(parse_definitions(&b).planets[0].id.subtype_id, "B");
    }

    #[test]
    fn rezept_alt_und_neu() {
        let root = parse(r#"<Definitions><Blueprints>
            <Blueprint><Id><TypeId>BlueprintDefinition</TypeId><SubtypeId>R</SubtypeId></Id>
              <Prerequisites><Item Amount="1000" TypeId="Ore" SubtypeId="Stone" /></Prerequisites>
              <Results><Item Amount="2.4" TypeId="Ingot" SubtypeId="Nickel" /></Results></Blueprint>
            <Blueprint><Id><TypeId>BlueprintDefinition</TypeId><SubtypeId>S</SubtypeId></Id>
              <Result Amount="1" TypeId="MyObjectBuilder_Component" SubtypeId="Construction" /></Blueprint>
            </Blueprints></Definitions>"#).unwrap();
        let f = parse_definitions(&root);
        assert_eq!(f.recipes[0].outputs[0].amount, 2.4);
        assert_eq!(f.recipes[1].outputs[0].type_id, "Component");
    }
}
