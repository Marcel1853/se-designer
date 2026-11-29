//! Flugauswertung: Schub je Richtung, TWR, Schweben über der Höhe, Strom und Wasserstoff.

use super::planet::{PlanetModel, G};
use super::ship::Ship;
use super::{thrust, vec, Note, V3};
use crate::catalog::Catalog;
use crate::defs::DefId;
use serde::{Deserialize, Serialize};

/// Reihenfolge der Richtungen im Ergebnis (bezogen auf das Cockpit bzw. Grid 0)
pub const DIRECTIONS: [&str; 6] = ["forward", "backward", "up", "down", "left", "right"];

/// Ampel: grün ab 1,5 und gelb ab 1,0 TWR in Richtung „oben“ (eigene Festlegung, im UI als Annahme).
const GREEN_TWR: f64 = 1.5;
const YELLOW_TWR: f64 = 1.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Cargo {
    None,
    Mass { kg: f64 },
    /// Füllstand 0–1 aller Frachtcontainer mit einem Gegenstand
    Fill { fraction: f64, item: String },
    /// Inhalt der Inventare laut Blaupause (Phase 15; die App setzt die Masse ein)
    Blueprint,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlightInput {
    /// SubtypeId des Planeten; None = Weltraum
    pub planet: Option<String>,
    pub diameter_m: f64,
    /// Höhe über dem Meeresspiegel (R)
    pub altitude_m: f64,
    pub cargo: Cargo,
    /// Block-Inventargröße der Welt (`BlocksInventorySizeMultiplier`, Standard 1)
    pub inventory_multiplier: f64,
    /// Richtung, die vom Planeten weg zeigt (eine aus [`DIRECTIONS`])
    pub up: String,
    /// Reibung des Bodenmaterials für Rover (Standard 1; Sand 0,85, Schnee 0,75, Eis 0,65 … 0,15)
    #[serde(default = "one")]
    pub ground_friction: f64,
    /// Gyros: Wunsch-Zeit für eine Drehung um 180° (s)
    #[serde(default = "ten")]
    pub target_180_s: f64,
}

fn ten() -> f64 {
    10.0
}

fn one() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirResult {
    pub dir: &'static str,
    pub thrust_n: f64,
    pub accel_ms2: f64,
    /// Schub / Gewicht; None ohne Gravitation
    pub twr: Option<f64>,
    /// Schub je Triebwerkstyp
    pub by_kind: Vec<(String, f64)>,
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Traffic {
    Green,
    Yellow,
    Red,
    /// keine Gravitation
    None,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HoverResult {
    /// Drossel der Hub-Triebwerke auf der gewählten Höhe (None = schwebt nicht)
    pub throttle: Option<f64>,
    /// Bereiche [von, bis] in m über R, in denen der Schub nach oben das Gewicht trägt
    pub ranges: Vec<[f64; 2]>,
    /// höchste Höhe, bis zu der es vom Boden aus durchgehend schwebt (None = nicht einmal am Boden)
    pub max_altitude_m: Option<f64>,
    /// schwebt bis zur Gravitationsgrenze
    pub everywhere: bool,
    /// Höhenverlauf fürs Diagramm: [Höhe m, Schub nach oben N, Gewicht N], 0 … obere Grenze
    pub profile: Vec<[f64; 3]>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerResult {
    /// Erzeuger je TypeId: (Anzahl, MW)
    pub generators: Vec<(String, usize, f64)>,
    pub generation_mw: f64,
    pub battery_mwh: f64,
    /// elektrische Triebwerke: alle aus (nur Mindestbedarf), beim Schweben, alle auf Volllast
    pub idle_mw: f64,
    pub hover_mw: Option<f64>,
    pub full_mw: f64,
    /// Wasserstoff in L/s beim Schweben / bei Volllast und Tankinhalt
    pub h2_hover_lps: Option<f64>,
    pub h2_full_lps: f64,
    pub h2_tank_l: f64,
    /// weitere Verbraucher laut Definition (Phase 19), je Block-Typ; Summe Höchst-/Ruhebedarf
    pub consumers: Vec<ConsumerRow>,
    pub consumers_max_mw: f64,
    pub consumers_idle_mw: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsumerRow {
    pub name: crate::catalog::LocalizedName,
    pub count: usize,
    pub max_mw: f64,
    pub idle_mw: f64,
    pub max_field: &'static str,
    pub idle_field: Option<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlightReport {
    pub empty_kg: f64,
    pub cargo_kg: f64,
    pub mass_kg: f64,
    pub blocks: usize,
    pub unknown_mass: usize,
    /// Frachtvolumen in Litern (mit Multiplikator)
    pub cargo_l: f64,
    pub planet: Option<PlanetModel>,
    pub altitude_m: f64,
    pub gravity_g: f64,
    pub air_density: f64,
    pub directions: Vec<DirResult>,
    pub up: String,
    pub traffic: Traffic,
    pub hover: HoverResult,
    pub power: PowerResult,
    pub thrusters: usize,
    pub reference_cockpit: Option<String>,
    pub script_mods: Vec<String>,
    pub notes: Vec<Note>,
    /// Triebwerksflammen, die eigene Blöcke treffen (wird von der App ergänzt)
    pub flame_hits: Vec<super::flames::FlameHit>,
    /// Fahrzeug mit Radaufhängungen (Phase 11)
    pub rover: Option<super::rover::RoverReport>,
    /// Schwerpunkt (Grid 0, m) mit Ladung – Phase 12
    pub center_of_mass: V3,
    /// Mitte des Umrisses (Grid 0, m)
    pub center: V3,
    /// Schwerpunkt minus Mitte in Bezugsachsen: rechts, oben, vorn (m)
    pub com_offset: V3,
    /// Gyroskope und Drehzeiten (Phase 12)
    pub gyro: Option<super::gyro::GyroReport>,
    /// Drehmoment durch schiefen Schub je Richtung (Phase 12)
    pub balance: Vec<super::balance::ThrustBalance>,
}

/// Alle Bezugsrichtungen als Vektoren in Grid 0
pub fn dir_vectors(ship: &Ship) -> Vec<(&'static str, V3)> {
    DIRECTIONS.iter().map(|&d| (d, dir_vector(ship, d))).collect()
}

/// Bezugsrichtung als Vektor in Grid 0
fn dir_vector(ship: &Ship, d: &str) -> V3 {
    let right = vec::cross(ship.forward, ship.up);
    match d {
        "forward" => ship.forward,
        "backward" => vec::scale(ship.forward, -1.0),
        "up" => ship.up,
        "down" => vec::scale(ship.up, -1.0),
        "right" => right,
        _ => vec::scale(right, -1.0),
    }
}

/// Umgebung auf einer Höhe: (Luftdichte, Atmosphäre?, Gravitations-Multiplikator, g)
fn env(p: Option<&PlanetModel>, h: f64) -> (f64, bool, f64, f64) {
    match p {
        Some(p) => (p.air_density(h), p.has_atmosphere, p.gravity_multiplier(h), p.gravity_g(h)),
        None => (0.0, false, 0.0, 0.0),
    }
}

/// Schub in Richtung `d` auf Höhe `h` (nur Triebwerke, die einen positiven Anteil liefern)
fn thrust_along(ship: &Ship, d: V3, p: Option<&PlanetModel>, h: f64) -> f64 {
    let (rho, atm, _, _) = env(p, h);
    ship.thrusters
        .iter()
        .map(|t| vec::dot(t.dir, d).max(0.0) * t.def.force_magnitude_n.unwrap_or(0.0) * thrust::force_multiplier(&t.def, rho, atm))
        .sum()
}

fn cargo_kg(input: &FlightInput, cargo_l: f64, cat: &Catalog, notes: &mut Vec<Note>) -> f64 {
    match &input.cargo {
        // Blaupausen-Inhalt setzt die App vorher als Masse ein
        Cargo::None | Cargo::Blueprint => 0.0,
        Cargo::Mass { kg } => kg.max(0.0),
        Cargo::Fill { fraction, item } => {
            // „TypeId/SubtypeId“, z. B. „Ore/Stone“
            let found = item.split_once('/').and_then(|(t, s)| {
                let id = DefId::new(t, s);
                cat.items.iter().find(|i| i.id == id)
            });
            match found.and_then(|i| Some((i.mass_kg?, i.volume_l?))) {
                Some((m, v)) if v > 0.0 => fraction.clamp(0.0, 1.0) * cargo_l * m / v,
                _ => {
                    notes.push(Note::assumed("itemUnknown", item.clone()));
                    0.0
                }
            }
        }
    }
}

/// Höhenbereiche, in denen `ok(h)` gilt; Grenzen per Bisektion verfeinert.
fn ranges(top: f64, ok: impl Fn(f64) -> bool) -> Vec<[f64; 2]> {
    const STEPS: usize = 400;
    let refine = |mut a: f64, mut b: f64| {
        // ok(a) != ok(b)
        let start = ok(a);
        for _ in 0..40 {
            let m = (a + b) / 2.0;
            if ok(m) == start { a = m } else { b = m }
        }
        (a + b) / 2.0
    };
    let mut out = Vec::new();
    let mut prev_h = 0.0;
    let mut prev = ok(0.0);
    let mut from = prev.then_some(0.0);
    for i in 1..=STEPS {
        let h = top * i as f64 / STEPS as f64;
        let cur = ok(h);
        if cur != prev {
            let edge = refine(prev_h, h);
            if cur { from = Some(edge) } else if let Some(f) = from.take() { out.push([f, edge]) }
        }
        prev = cur;
        prev_h = h;
    }
    if let Some(f) = from {
        out.push([f, top]);
    }
    out
}

pub fn analyze(ship: &Ship, cat: &Catalog, input: &FlightInput, mut notes: Vec<Note>) -> FlightReport {
    let planet = input.planet.as_ref().and_then(|id| {
        let found = cat.planets.get(id).map(|(d, _)| d).or_else(|| cat.planets.values().map(|(d, _)| d).find(|d| d.id.subtype_id.eq_ignore_ascii_case(id)));
        if found.is_none() {
            notes.push(Note::assumed("planetUnknown", id.clone()));
        }
        found.map(|d| PlanetModel::new(d, input.diameter_m.max(1.0)))
    });
    let p = planet.as_ref();
    let h = input.altitude_m.max(0.0);
    let cargo_l = ship.cargo_l * input.inventory_multiplier.max(0.0);
    let cargo = cargo_kg(input, cargo_l, cat, &mut notes);
    let mass = ship.mass_kg + cargo;
    let (rho, atm, gmult, g) = env(p, h);
    let weight = mass * g * G;

    let directions: Vec<DirResult> = DIRECTIONS
        .iter()
        .map(|&d| {
            let v = dir_vector(ship, d);
            let mut by_kind: Vec<(String, f64)> = Vec::new();
            let mut count = 0;
            for t in &ship.thrusters {
                let share = vec::dot(t.dir, v);
                if share <= 1e-9 {
                    continue;
                }
                count += 1;
                let f = share * t.def.force_magnitude_n.unwrap_or(0.0) * thrust::force_multiplier(&t.def, rho, atm);
                match by_kind.iter_mut().find(|(k, _)| *k == t.kind) {
                    Some(e) => e.1 += f,
                    None => by_kind.push((t.kind.clone(), f)),
                }
            }
            let thrust_n: f64 = by_kind.iter().map(|(_, f)| f).sum();
            DirResult {
                dir: d,
                thrust_n,
                accel_ms2: if mass > 0.0 { thrust_n / mass } else { 0.0 },
                twr: (weight > 0.0).then(|| thrust_n / weight),
                by_kind,
                count,
            }
        })
        .collect();

    let up_name = if DIRECTIONS.contains(&input.up.as_str()) { input.up.clone() } else { "up".into() };
    let up = dir_vector(ship, &up_name);
    let up_twr = directions.iter().find(|d| d.dir == up_name).and_then(|d| d.twr);
    let traffic = match up_twr {
        None => Traffic::None,
        Some(t) if t >= GREEN_TWR => Traffic::Green,
        Some(t) if t >= YELLOW_TWR => Traffic::Yellow,
        Some(_) => Traffic::Red,
    };

    let hover = match p {
        Some(pl) if mass > 0.0 => {
            let ok = |h: f64| thrust_along(ship, up, p, h) >= mass * pl.gravity_g(h) * G;
            let top = pl.gravity_limit_altitude_m.max(pl.atmosphere_altitude_m).max(1.0);
            let r = ranges(top, ok);
            let max_altitude_m = r.first().filter(|r| r[0] == 0.0).map(|r| r[1]);
            let everywhere = r.len() == 1 && r[0][0] == 0.0 && r[0][1] >= top;
            let up_thrust = thrust_along(ship, up, p, h);
            const SAMPLES: usize = 80;
            let profile = (0..=SAMPLES)
                .map(|i| {
                    let a = top * i as f64 / SAMPLES as f64;
                    [a, thrust_along(ship, up, p, a), mass * pl.gravity_g(a) * G]
                })
                .collect();
            HoverResult {
                throttle: (weight > 0.0 && up_thrust >= weight).then(|| weight / up_thrust),
                ranges: r,
                max_altitude_m,
                everywhere,
                profile,
            }
        }
        _ => HoverResult { throttle: None, ranges: Vec::new(), max_altitude_m: None, everywhere: false, profile: Vec::new() },
    };

    // Strom und Wasserstoff: Hub-Triebwerke mit der Schwebe-Drossel, alle übrigen im Leerlauf
    let mut power = PowerResult {
        generators: ship.generators.iter().map(|(k, (n, mw))| (k.clone(), *n, *mw)).collect(),
        generation_mw: ship.generators.values().map(|(_, mw)| mw).sum(),
        battery_mwh: ship.battery_mwh,
        idle_mw: 0.0,
        hover_mw: hover.throttle.map(|_| 0.0),
        full_mw: 0.0,
        h2_hover_lps: hover.throttle.map(|_| 0.0),
        h2_full_lps: 0.0,
        h2_tank_l: 0.0,
        consumers: Vec::new(),
        consumers_max_mw: ship.consumers.values().map(|c| c.max_mw).sum(),
        consumers_idle_mw: ship.consumers.values().map(|c| c.idle_mw).sum(),
    };
    power.consumers = ship
        .consumers
        .iter()
        .map(|(id, c)| ConsumerRow {
            name: cat.blocks.get(id).map_or_else(|| cat.localized_name(None, &id.subtype_id), |(d, _)| cat.localized_name(d.display_name.as_deref(), &id.subtype_id)),
            count: c.count,
            max_mw: c.max_mw,
            idle_mw: c.idle_mw,
            max_field: c.max_field,
            idle_field: c.idle_field,
        })
        .collect();
    power.consumers.sort_by(|a, b| b.max_mw.total_cmp(&a.max_mw));
    for t in &ship.thrusters {
        let fm = thrust::force_multiplier(&t.def, rho, atm);
        let cm = thrust::consumption_multiplier(&t.def, gmult);
        let lifts = vec::dot(t.dir, up) > 1e-9;
        let hover_throttle = if lifts { hover.throttle } else { Some(0.0) };
        let (idle, full) = (thrust::power_mw(&t.def, fm, cm, 0.0), thrust::power_mw(&t.def, fm, cm, 1.0));
        let at_hover = hover_throttle.map(|x| thrust::power_mw(&t.def, fm, cm, x));
        let fuel = t.def.fuel.as_ref().and_then(|f| {
            let gas = f.fuel_id.as_ref()?.subtype_id.clone();
            Some((gas.clone(), f.efficiency.unwrap_or(1.0), cat.gas_energy.get(&gas).copied()))
        });
        match fuel {
            None => {
                power.idle_mw += idle;
                power.full_mw += full;
                if let (Some(s), Some(x)) = (power.hover_mw.as_mut(), at_hover) { *s += x }
            }
            Some((gas, eff, Some(ed))) if gas.eq_ignore_ascii_case("Hydrogen") => {
                power.h2_full_lps += thrust::fuel_lps(full, eff, ed);
                if let (Some(s), Some(x)) = (power.h2_hover_lps.as_mut(), at_hover) { *s += thrust::fuel_lps(x, eff, ed) }
            }
            Some((gas, _, _)) => notes.push(Note::assumed("fuelUnknown", gas)),
        }
    }
    power.h2_tank_l = ship.tanks_l.iter().filter(|(k, _)| k.eq_ignore_ascii_case("Hydrogen")).map(|(_, l)| l).sum();

    if ship.unknown_mass > 0 {
        let names: Vec<&str> = ship.unknown_names.iter().map(String::as_str).collect();
        notes.push(Note::assumed("massUnknown", format!("{} ({})", ship.unknown_mass, names.join(", "))));
    }
    if !ship.script_mods.is_empty() {
        notes.push(Note::info("scriptMods", ship.script_mods.join(", ")));
    }
    notes.push(Note::assumed("traffic", format!("{GREEN_TWR} / {YELLOW_TWR}")));
    notes.push(Note::assumed("otherConsumers", String::new()));
    if ship.reference_cockpit.is_none() && !notes.iter().any(|n| n.key == "noCockpit") {
        notes.push(Note::assumed("noCockpit", String::new()));
    }
    notes.dedup();
    let mut seen = std::collections::HashSet::new();
    notes.retain(|n| seen.insert((n.key.clone(), n.value.clone())));

    FlightReport {
        empty_kg: ship.mass_kg,
        cargo_kg: cargo,
        mass_kg: mass,
        blocks: ship.blocks,
        unknown_mass: ship.unknown_mass,
        cargo_l,
        altitude_m: h,
        gravity_g: g,
        air_density: rho,
        planet,
        directions,
        up: up_name,
        traffic,
        hover,
        power,
        thrusters: ship.thrusters.len(),
        reference_cockpit: ship.reference_cockpit.clone(),
        script_mods: ship.script_mods.clone(),
        notes,
        flame_hits: Vec::new(),
        rover: None,
        center_of_mass: [0.0; 3],
        center: [0.0; 3],
        com_offset: [0.0; 3],
        gyro: None,
        balance: Vec::new(),
    }
}
