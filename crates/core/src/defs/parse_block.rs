//! Blockdefinition aus `<CubeBlocks><Definition>` lesen: Größe, Masse, Komponenten, Felder, Triebwerkswerte.
//! Formen siehe parse.rs.

use super::parse::{parse_id, strip_ob};
use super::types::*;
use crate::xml::{parse_bool, Element};

pub(super) fn parse_block(d: &Element) -> Option<BlockDef> {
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
