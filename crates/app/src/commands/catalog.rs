//! Katalog laden (Spiel + aktive Mods) und DLC-Vorschlag.

use super::settings::all_worlds;
use super::{err, AppState, CmdResult};
use crate::settings::Settings;
use serde::Serialize;
use se_core::catalog::{self, BlockEntry, Catalog, LoadReport, LocalizedName};
use se_core::defs::Source;
use se_core::dlc;
use se_core::mods::{list_mods, ModInfo};
use se_core::saves;
use std::sync::Arc;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanetRow {
    pub subtype_id: String,
    pub surface_gravity_g: Option<f64>,
    pub has_atmosphere: Option<bool>,
    pub mod_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DlcRow {
    pub id: String,
    pub name: LocalizedName,
    pub app_id: Option<u64>,
    /// Anzahl Blöcke, die dieses DLC brauchen
    pub block_count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryRow {
    pub name: String,
    pub display_name: LocalizedName,
    /// „TypeId/SubtypeId“
    pub items: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupRow {
    pub id: String,
    pub name: LocalizedName,
    /// „TypeId/SubtypeId“ in Spielreihenfolge
    pub blocks: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogView {
    pub blocks: Vec<BlockEntry>,
    pub planets: Vec<PlanetRow>,
    pub dlcs: Vec<DlcRow>,
    /// Kategorien des Baumenüs (ohne Werkzeug-Kategorien), sortiert wie im Spiel
    pub categories: Vec<CategoryRow>,
    pub groups: Vec<GroupRow>,
    /// Funktionsgruppen für „Ansicht nach Funktion“ (Phase 25)
    pub functions: Vec<se_core::catalog::function::FunctionRow>,
    pub component_count: usize,
    pub recipe_count: usize,
    pub report: LoadReport,
    /// Aktive Mods, die nicht (mehr) installiert sind
    pub missing_mods: Vec<String>,
    /// Workshop-ID → Name (aus den Spielständen)
    pub mod_names: std::collections::BTreeMap<String, String>,
}

/// Lädt Spiel + aktive Mods. Läuft im Hintergrund, die Oberfläche bleibt bedienbar.
/// Der Katalog bleibt für Blaupausen im Speicher.
#[tauri::command]
pub async fn load_catalog(state: tauri::State<'_, AppState>) -> CmdResult<CatalogView> {
    let settings = state.settings();
    let (cat, view) = tauri::async_runtime::spawn_blocking(move || build_catalog(&settings)).await.map_err(err)??;
    *state.catalog.lock().unwrap() = Some(cat);
    state.icons.lock().unwrap().clear();
    Ok(view)
}

fn build_catalog(settings: &Settings) -> CmdResult<(Arc<Catalog>, CatalogView)> {
    let paths = settings.effective_paths();
    let game = paths.game_data.ok_or("game-data-missing")?;
    let installed: Vec<ModInfo> = paths.workshop.iter().flat_map(|w| list_mods(w)).collect();
    let mut active = Vec::new();
    let mut missing_mods = Vec::new();
    for id in &settings.mod_order {
        match installed.iter().find(|m| &m.workshop_id == id) {
            Some(m) => active.push(m.clone()),
            None => missing_mods.push(id.clone()),
        }
    }
    let cat = catalog::load(&game, &active);
    let mut planets: Vec<PlanetRow> = cat
        .planets
        .values()
        .map(|(p, o)| PlanetRow {
            subtype_id: p.id.subtype_id.clone(),
            surface_gravity_g: p.surface_gravity_g,
            has_atmosphere: p.has_atmosphere,
            mod_id: match &o.source {
                Source::Vanilla => None,
                Source::Mod { workshop_id } => Some(workshop_id.clone()),
            },
        })
        .collect();
    planets.sort_by(|a, b| a.subtype_id.cmp(&b.subtype_id));
    let dlcs = cat
        .dlcs
        .iter()
        .map(|d| DlcRow {
            id: d.id.clone(),
            name: cat.localized_name(d.display_name.as_deref(), &d.id),
            app_id: d.app_id,
            block_count: cat.blocks.values().filter(|(b, _)| b.dlcs.contains(&d.id)).count(),
        })
        .collect();
    let mut categories: Vec<CategoryRow> = cat
        .categories
        .iter()
        .filter(|c| !c.is_tool && !c.items.is_empty())
        .map(|c| CategoryRow {
            name: c.name.clone(),
            display_name: cat.localized_name(c.display_name.as_deref(), &c.name),
            items: c.items.iter().map(|i| normalize_key(i)).collect(),
        })
        .collect();
    categories.sort_by(|a, b| a.name.cmp(&b.name));
    let groups = cat
        .variant_groups
        .iter()
        .map(|(g, _)| GroupRow {
            id: g.id.clone(),
            name: cat.localized_name(g.display_name.as_deref(), &g.id),
            blocks: g.blocks.iter().map(|b| format!("{}/{}", b.type_id, b.subtype_id)).collect(),
        })
        .collect();
    let view = CatalogView {
        blocks: cat.block_entries(),
        planets,
        dlcs,
        categories,
        groups,
        functions: cat.function_rows(),
        component_count: cat.components.len(),
        recipe_count: cat.recipes.len(),
        report: cat.report.clone(),
        missing_mods,
        mod_names: {
            let mut n = super::workshop::cached_names();
            n.extend(saves::mod_names(&all_worlds(settings)));
            n
        },
    };
    Ok((Arc::new(cat), view))
}

/// „MyObjectBuilder_Thrust/X“ → „Thrust/X“
fn normalize_key(k: &str) -> String {
    match k.split_once('/') {
        Some((t, s)) => format!("{}/{}", se_core::defs::strip_ob(t), s),
        None => se_core::defs::strip_ob(k),
    }
}

/// Bild eines Blocks („TypeId/SubtypeId“) oder einer Variantengruppe („group:ID“) als PNG-Data-URL.
/// Einmal dekodierte Bilder bleiben im Speicher.
#[tauri::command]
pub async fn block_icon(state: tauri::State<'_, AppState>, key: String) -> CmdResult<String> {
    if let Some(url) = state.icons.lock().unwrap().get(&key) {
        return Ok(url.clone());
    }
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let k = key.clone();
    let url = tauri::async_runtime::spawn_blocking(move || -> CmdResult<String> {
        let path = match k.strip_prefix("group:") {
            Some(g) => cat.group_icon_path(g),
            None if k.starts_with("skin:") => {
                let id = &k[5..];
                cat.skins.iter().find(|(s, _)| s.subtype == id).and_then(|(s, o)| cat.resolve_asset(s.icon.as_deref()?, o))
            }
            None => {
                let (t, s) = k.split_once('/').ok_or("bad-key")?;
                cat.block_icon_path(&se_core::defs::DefId::new(t, s))
            }
        }
        .ok_or("no-icon")?;
        let img = se_core::icons::decode_dds(&std::fs::read(&path).map_err(err)?).map_err(err)?;
        use base64::Engine;
        Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(se_core::icons::to_png(&img))))
    })
    .await
    .map_err(err)??;
    state.icons.lock().unwrap().insert(key, url.clone());
    Ok(url)
}

/// Vorschlag für „Meine DLCs“ mit Belegen (Steam-Manifest, eigene Blaupausen).
#[tauri::command]
pub fn suggest_dlcs(state: tauri::State<AppState>) -> CmdResult<dlc::Suggestion> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let paths = state.settings().effective_paths();
    Ok(dlc::suggest(&cat.dlcs, &paths.detected.libraries, &paths.blueprints))
}
