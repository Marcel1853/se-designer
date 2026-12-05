//! Physik: Planeten- und Gegenstandsliste für die Eingaben, Flugauswertung der offenen Blaupause.

use super::{err, AppState, CmdResult};
use se_core::catalog::LocalizedName;
use se_core::defs::Source;
use se_core::physics::{self, diameters, FlightInput, FlightReport};
use serde::Serialize;

/// Durchmesser, wenn keine mitgelieferte Welt den Planeten enthält (Mod-Planeten) – Annahme, im UI gekennzeichnet.
const FALLBACK_DIAMETER_M: f64 = 120_000.0;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanetOption {
    pub id: String,
    pub name: LocalizedName,
    pub mod_id: Option<String>,
    pub diameter_m: f64,
    /// „scenario“ (aus den Welten des Spiels), „tie“ (Gleichstand) oder „assumed“
    pub diameter_source: &'static str,
    pub surface_g: Option<f64>,
    pub has_atmosphere: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemOption {
    /// „TypeId/SubtypeId“
    pub id: String,
    pub name: LocalizedName,
    pub kg_per_l: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhysicsOptions {
    pub planets: Vec<PlanetOption>,
    pub items: Vec<ItemOption>,
}

#[tauri::command]
pub async fn physics_options(state: tauri::State<'_, AppState>) -> CmdResult<PhysicsOptions> {
    let cat = state.catalog().ok_or("Katalog nicht geladen")?;
    let defaults = cat.game_data.parent().map(diameters::scan).unwrap_or_default();
    let mut planets: Vec<PlanetOption> = cat
        .planets
        .values()
        .map(|(p, origin)| {
            let id = p.id.subtype_id.clone();
            let (diameter_m, diameter_source) = match defaults.get(&id.to_lowercase()) {
                Some(d) => (d.diameter_m, if d.tie { "tie" } else { "scenario" }),
                None => (FALLBACK_DIAMETER_M, "assumed"),
            };
            PlanetOption {
                name: cat.localized_name(p.display_name.as_deref(), &id),
                mod_id: match &origin.source {
                    Source::Mod { workshop_id } => Some(workshop_id.clone()),
                    Source::Vanilla => None,
                },
                id,
                diameter_m,
                diameter_source,
                surface_g: p.surface_gravity_g,
                has_atmosphere: p.has_atmosphere.unwrap_or(false),
            }
        })
        .collect();
    planets.sort_by(|a, b| (a.mod_id.is_some(), &a.name.en).cmp(&(b.mod_id.is_some(), &b.name.en)));
    let mut items: Vec<ItemOption> = cat
        .items
        .iter()
        .filter(|i| matches!(i.id.type_id.as_str(), "Ore" | "Ingot"))
        .filter_map(|i| {
            let (m, v) = (i.mass_kg?, i.volume_l?);
            (v > 0.0).then(|| ItemOption {
                id: format!("{}/{}", i.id.type_id, i.id.subtype_id),
                name: cat.localized_name(i.display_name.as_deref(), &i.id.subtype_id),
                kg_per_l: m / v,
            })
        })
        .collect();
    items.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(PhysicsOptions { planets, items })
}

#[tauri::command]
pub fn analyze_flight(state: tauri::State<AppState>, input: FlightInput) -> CmdResult<FlightReport> {
    let cat = state.catalog().ok_or("Katalog nicht geladen")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let orig = guard.as_ref().ok_or("keine Blaupause offen")?;
    Ok(physics::report::full(orig, &cat, input))
}

/// Gelenke und angedockte Grids der offenen Blaupause (Phase 31)
#[tauri::command]
pub fn physics_links(state: tauri::State<AppState>) -> CmdResult<physics::joints::Links> {
    let cat = state.catalog().ok_or("Katalog nicht geladen")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("keine Blaupause offen")?;
    Ok(physics::joints::links(bp, &cat))
}
