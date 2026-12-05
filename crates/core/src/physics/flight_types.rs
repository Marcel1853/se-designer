//! Ein- und Ausgabetypen der Flugauswertung (Teil von flight.rs).

use crate::physics::{Note, PlanetModel, V3};
use serde::{Deserialize, Serialize};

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
    /// Art laut Nutzer (0.23): „ship“, „rover“, „station“; None = aus den Blöcken ableiten
    #[serde(default)]
    pub kind: Option<String>,
    /// Grids ohne Gelenk-Verbindung zu Grid 0 (angedockte Schiffe) nicht mitrechnen (Phase 31)
    #[serde(default)]
    pub exclude_separate: bool,
    /// Gelenke verstellen (Phase 31)
    #[serde(default)]
    pub joints: Vec<crate::physics::joints::JointSetting>,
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
    pub flame_hits: Vec<crate::physics::flames::FlameHit>,
    /// Fahrzeug mit Radaufhängungen (Phase 11)
    pub rover: Option<crate::physics::rover::RoverReport>,
    /// Schwerpunkt (Grid 0, m) mit Ladung – Phase 12
    pub center_of_mass: V3,
    /// Mitte des Umrisses (Grid 0, m)
    pub center: V3,
    /// Schwerpunkt minus Mitte in Bezugsachsen: rechts, oben, vorn (m)
    pub com_offset: V3,
    /// Gyroskope und Drehzeiten (Phase 12)
    pub gyro: Option<crate::physics::gyro::GyroReport>,
    /// Drehmoment durch schiefen Schub je Richtung (Phase 12)
    pub balance: Vec<crate::physics::balance::ThrustBalance>,
    /// PCU der Blaupause
    pub pcu: u64,
    /// Abheben (Phase 23): höchste Schwerkraft in g, in der der Schub nach oben das Gewicht trägt – ohne Luft
    /// (Mond, luftlose Welt) und in Luft (Dichte 1 wie am Boden eines Erdplaneten); None = kein Schub nach oben
    pub liftoff_vacuum_g: Option<f64>,
    pub liftoff_air_g: Option<f64>,
    /// gefundene Probleme (Phase 23), setzt `issues::find` nach dem Zusammenbau
    pub issues: Vec<crate::physics::issues::Issue>,
    /// Art („ship“, „rover“, „station“), setzt die App mit `issues::kind_of`
    pub kind: String,
}
