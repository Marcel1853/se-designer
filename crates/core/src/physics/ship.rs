//! Was die Physik von einer Blaupause braucht: Masse, Triebwerke mit Schubrichtung, Stromerzeuger, Tanks, Fracht.
//! Alle Richtungen im Bezugssystem von Grid 0 (Achsen wie im Spiel: vorn −Z, oben +Y, rechts +X).

use super::{vec, Note, V3};
use crate::blueprint::{Blueprint, Pose};
use crate::catalog::Catalog;
use crate::defs::{BlockDef, Source, ThrustDef};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Thruster {
    /// Kraftrichtung (Einheitsvektor) im Bezugssystem von Grid 0 = −Forward des Blocks (`MyThrust`)
    pub dir: V3,
    pub def: ThrustDef,
    /// „Ion“, „Atmospheric“, „Hydrogen“ oder Mod-Typ
    pub kind: String,
    /// Blockmitte im Bezugssystem von Grid 0 (m) – Angriffspunkt für das Drehmoment
    pub pos: V3,
    /// (Grid, Block) für die Anzeige
    pub block: (usize, usize),
}

#[derive(Debug, Clone, Default)]
pub struct Ship {
    pub mass_kg: f64,
    pub blocks: usize,
    /// Blöcke ohne bekannte Masse (Definition oder Komponente fehlt)
    pub unknown_mass: usize,
    /// Namen dieser Blöcke (TypeId/SubtypeId, ohne Doppelte)
    pub unknown_names: std::collections::BTreeSet<String>,
    pub thrusters: Vec<Thruster>,
    /// Stromerzeugung je TypeId: (Anzahl, MW) aus `MaxPowerOutput`
    pub generators: BTreeMap<String, (usize, f64)>,
    /// Batterien: gespeicherte Energie (MWh, `MaxStoredPower`)
    pub battery_mwh: f64,
    /// Tanks je Gas: Liter (`Capacity`)
    pub tanks_l: BTreeMap<String, f64>,
    /// Frachtcontainer: Volumen in Litern ohne Inventar-Multiplikator
    pub cargo_l: f64,
    /// Bezug: vorn, oben (Grid 0) – vom Hauptcockpit, sonst Grid-Achsen
    pub forward: V3,
    pub up: V3,
    pub reference_cockpit: Option<String>,
    /// Mods mit Skripten, deren Blöcke vorkommen
    pub script_mods: Vec<String>,
    /// Weitere Stromverbraucher je Block-Typ (Phase 19), Angaben laut Definition
    pub consumers: BTreeMap<crate::defs::DefId, Consumer>,
    /// PCU aller Blöcke (Phase 23): `<PCU>` der Definition, Standard 1 (`MyObjectBuilder_CubeBlockDefinition..ctor`)
    pub pcu: u64,
    /// Landefüße und Magnetplatten (Typ `LandingGear`)
    pub landing_gear: usize,
}

/// Stromverbraucher laut Definition: Höchst- und Ruhebedarf (MW) und aus welchen Feldern sie stammen
#[derive(Debug, Clone, Default)]
pub struct Consumer {
    pub count: usize,
    pub max_mw: f64,
    pub idle_mw: f64,
    pub max_field: &'static str,
    pub idle_field: Option<&'static str>,
}

/// Felder in MW, die einen Bedarf im Betrieb bzw. in Ruhe angeben (erstes vorhandenes zählt)
const MAX_FIELDS: [&str; 5] = ["OperationalPowerConsumption", "MaxPowerConsumption", "PowerConsumptionMoving", "RequiredPowerInput", "PowerInput"];
const IDLE_FIELDS: [&str; 5] = ["StandbyPowerConsumption", "MinPowerConsumption", "PowerConsumptionIdle", "RequiredIdlePowerInput", "IdlePowerConsumption"];
/// Schon eigens gerechnet (Triebwerke, Gyros, Radaufhängungen) bzw. Erzeuger/Speicher
const NOT_CONSUMERS: [&str; 6] = ["Thrust", "Gyro", "MotorSuspension", "BatteryBlock", "Reactor", "HydrogenEngine"];

/// Grid-Achsen in Welt: (rechts, oben, vorn)
fn basis(p: &Pose) -> [V3; 3] {
    let f = vec::norm(p.forward);
    let u = vec::norm(p.up);
    [vec::cross(f, u), u, f]
}

/// Lokaler Vektor (x rechts, y oben, −z vorn) → Welt
fn to_world(b: &[V3; 3], v: V3) -> V3 {
    vec::add(vec::add(vec::scale(b[0], v[0]), vec::scale(b[1], v[1])), vec::scale(b[2], -v[2]))
}

fn to_local(b: &[V3; 3], w: V3) -> V3 {
    [vec::dot(w, b[0]), vec::dot(w, b[1]), -vec::dot(w, b[2])]
}

fn field(def: &BlockDef, name: &str) -> Option<f64> {
    def.fields.get(name).and_then(|v| v.trim().parse().ok())
}

pub fn collect(bp: &Blueprint, cat: &Catalog, notes: &mut Vec<Note>) -> Ship {
    let mut ship = Ship { forward: [0.0, 0.0, -1.0], up: [0.0, 1.0, 0.0], ..Default::default() };
    let Some(g0) = bp.grids.first() else { return ship };
    let base0 = basis(&g0.pose);
    // Bezugs-Cockpit: Hauptcockpit vor Cockpit auf Grid 1 vor anderen (Rang 2 / 1 / 0, erstes gewinnt)
    let mut cockpit: Option<(u8, V3, V3, String)> = None;
    let mut script_mods = std::collections::BTreeSet::new();
    if g0.is_static {
        notes.push(Note::info("staticGrid", String::new()));
    }
    // Rad-Grids (nur ein Radblock) gehören zum Fahrzeug und zählen nicht als weitere Grids; leere (ausgeklammerte) auch nicht
    let grids = bp.grids.iter().filter(|g| !g.blocks.is_empty() && !(g.blocks.len() == 1 && g.blocks[0].xsi_type.ends_with("_Wheel"))).count();
    if grids > 1 {
        notes.push(Note::assumed("multiGrid", grids.to_string()));
    }
    for (gi, g) in bp.grids.iter().enumerate() {
        let bg = basis(&g.pose);
        let into0 = |v: [i32; 3]| vec::norm(to_local(&base0, to_world(&bg, v.map(f64::from))));
        for (bi, b) in g.blocks.iter().enumerate() {
            ship.blocks += 1;
            let id = b.def_id();
            let Some((def, origin)) = cat.blocks.get(&id) else {
                ship.unknown_mass += 1;
                ship.unknown_names.insert(format!("{}/{}", id.type_id, id.subtype_id));
                continue;
            };
            if let Source::Mod { workshop_id } = &origin.source {
                if cat.mods_with_scripts.contains(workshop_id) {
                    script_mods.insert(workshop_id.clone());
                }
            }
            match cat.block_mass_kg(def) {
                Some(m) => ship.mass_kg += m,
                None => {
                    ship.unknown_mass += 1;
                    ship.unknown_names.insert(format!("{}/{}", id.type_id, id.subtype_id));
                }
            }
            let fwd = b.orientation.forward.vector();
            if let Some(t) = &def.thrust {
                let dir = into0(fwd.map(|c| -c));
                let pos = super::inertia::grid_to0(bp, gi, super::inertia::block_center(b, def.size.unwrap_or([1, 1, 1]), g.grid_size.cell_size_m()));
                ship.thrusters.push(Thruster { dir, def: t.clone(), kind: t.thruster_type.clone().unwrap_or_else(|| "?".into()), pos, block: (gi, bi) });
            }
            if let Some(mw) = field(def, "MaxPowerOutput") {
                let e = ship.generators.entry(id.type_id.clone()).or_default();
                e.0 += 1;
                e.1 += mw;
            }
            if let Some(mwh) = field(def, "MaxStoredPower") {
                ship.battery_mwh += mwh;
            }
            if let (Some(cap), Some(gas)) = (field(def, "Capacity"), def.stored_gas.as_ref()) {
                *ship.tanks_l.entry(gas.clone()).or_default() += cap;
            }
            ship.pcu += field(def, "PCU").map_or(1, |v| v.max(0.0) as u64);
            if id.type_id == "LandingGear" {
                ship.landing_gear += 1;
            }
            if !NOT_CONSUMERS.contains(&id.type_id.as_str()) && field(def, "MaxPowerOutput").is_none() {
                if let Some((mf, mw)) = MAX_FIELDS.iter().find_map(|f| field(def, f).map(|v| (*f, v))) {
                    let idle = IDLE_FIELDS.iter().find_map(|f| field(def, f).map(|v| (*f, v)));
                    let c = ship.consumers.entry(id.clone()).or_default();
                    c.count += 1;
                    c.max_mw += mw;
                    c.idle_mw += idle.map_or(0.0, |x| x.1);
                    c.max_field = mf;
                    c.idle_field = idle.map(|x| x.0);
                }
            }
            if is_cargo_holder(&id.type_id) {
                match cargo_volume_m3(cat, &id) {
                    Some(m3) => ship.cargo_l += m3 * 1000.0,
                    None => notes.push(Note::assumed("cargoUnknown", format!("{}/{}", id.type_id, id.subtype_id))),
                }
            }
            let is_cockpit = matches!(id.type_id.as_str(), "Cockpit" | "RemoteControl");
            let rank = if b.main_cockpit { 2 } else { u8::from(gi == 0) };
            if is_cockpit && cockpit.as_ref().is_none_or(|c| rank > c.0) {
                let up = b.orientation.up.vector();
                let name = b.custom_name.clone().unwrap_or_else(|| id.subtype_id.clone());
                cockpit = Some((rank, into0(fwd), into0(up), name));
            }
        }
    }
    if let Some((_, f, u, name)) = cockpit {
        ship.forward = f;
        ship.up = u;
        ship.reference_cockpit = Some(name);
    } else {
        notes.push(Note::assumed("noCockpit", String::new()));
    }
    ship.script_mods = script_mods.into_iter().collect();
    ship
}

/// Blöcke, deren Inventar als Fracht zählt (Phase 19): Frachtcontainer, Cockpits, Verbinder, Bohrer
pub(crate) fn is_cargo_holder(type_id: &str) -> bool {
    matches!(type_id, "CargoContainer" | "Cockpit" | "ShipConnector" | "Drill")
}

/// Inventarvolumen (m³) wie beim Befüllen (Phase 15, `inventory::slots_for`): Inventar-Komponente bzw.
/// `InventoryMaxVolume`/`InventorySize` der Definition
pub(crate) fn cargo_volume_m3(cat: &Catalog, id: &crate::defs::DefId) -> Option<f64> {
    let v: f64 = crate::inventory::slots_for(cat, id).iter().filter_map(|s| s.volume_m3).sum();
    (v > 0.0).then_some(v)
}
