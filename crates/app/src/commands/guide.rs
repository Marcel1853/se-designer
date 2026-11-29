//! Bauanleitung: Ebenen und Baureihenfolge eines Grids, Stückliste, Export-Datei schreiben und öffnen.

use super::{err, AppState, CmdResult};
use se_core::catalog::LocalizedName;
use se_core::guide::{self, BomInput, BomReport, Layer, Step};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuidePlan {
    pub layers: Vec<Layer>,
    pub steps: Vec<Step>,
}

#[tauri::command]
pub fn guide_plan(state: tauri::State<AppState>, grid: usize, axis: usize, negative: bool, order: Option<guide::OrderOptions>) -> CmdResult<GuidePlan> {
    let cat = state.catalog().ok_or("Katalog nicht geladen")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("keine Blaupause offen")?;
    let g = bp.grids.get(grid).ok_or("Grid gibt es nicht")?;
    Ok(GuidePlan { layers: guide::layers(g, &cat, axis, negative), steps: guide::build_order_with(g, &cat, order.unwrap_or_default()) })
}

/// Welche Blöcke: alle Grids, ein Grid oder bestimmte Blöcke eines Grids.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BomScope {
    pub grid: Option<usize>,
    pub blocks: Option<Vec<usize>>,
}

#[tauri::command]
pub fn guide_bom(state: tauri::State<AppState>, scope: BomScope, input: BomInput) -> CmdResult<BomReport> {
    let cat = state.catalog().ok_or("Katalog nicht geladen")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("keine Blaupause offen")?;
    Ok(match (scope.grid, scope.blocks) {
        (Some(g), Some(list)) => {
            let grid = bp.grids.get(g).ok_or("Grid gibt es nicht")?;
            guide::bill(list.iter().filter_map(|&i| grid.blocks.get(i)), &cat, &input)
        }
        (Some(g), None) => guide::bill(&bp.grids.get(g).ok_or("Grid gibt es nicht")?.blocks, &cat, &input),
        _ => guide::bill(bp.grids.iter().flat_map(|g| &g.blocks), &cat, &input),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefineryOption {
    pub id: String,
    pub name: LocalizedName,
    pub material_efficiency: f64,
}

/// Raffinerien mit `MaterialEfficiency` aus dem Katalog (Spiel und aktive Mods).
#[tauri::command]
pub fn guide_refineries(state: tauri::State<AppState>) -> CmdResult<Vec<RefineryOption>> {
    let cat = state.catalog().ok_or("Katalog nicht geladen")?;
    let mut v: Vec<RefineryOption> = cat
        .blocks
        .iter()
        .filter(|(id, _)| id.type_id == "Refinery")
        .filter_map(|(id, (d, _))| {
            Some(RefineryOption {
                id: id.subtype_id.clone(),
                name: cat.localized_name(d.display_name.as_deref(), &id.subtype_id),
                material_efficiency: d.fields.get("MaterialEfficiency")?.trim().parse().ok()?,
            })
        })
        .collect();
    v.sort_by(|a, b| b.material_efficiency.total_cmp(&a.material_efficiency).then(a.id.cmp(&b.id)));
    Ok(v)
}

/// Export (HTML) schreiben.
#[tauri::command]
pub fn write_export(path: String, content: String) -> CmdResult<()> {
    std::fs::write(&path, content).map_err(err)
}

/// Datei mit dem Standardprogramm öffnen (Browser für HTML). Windows ungetestet.
#[tauri::command]
pub fn open_path(path: String) -> CmdResult<()> {
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("cmd").args(["/C", "start", "", &path]).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(&path).spawn();
    r.map(|_| ()).map_err(err)
}
