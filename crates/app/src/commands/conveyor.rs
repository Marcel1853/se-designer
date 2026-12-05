//! Förder-Netz (Phase 27): Netze und Lücken je Grid der offenen Blaupause; Förderweg legen (Phase 34/42).

use super::{err, AppState, CmdResult};
use se_core::conveyor::route::{RouteOptions, RouteOutcome};
use se_core::conveyor::tubes::{tube_lists, TubeLists};
use se_core::conveyor::GridNet;

#[tauri::command]
pub fn conveyor_net(state: tauri::State<AppState>) -> CmdResult<Vec<GridNet>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    Ok((0..bp.grids.len()).filter_map(|g| bp.conveyor_net(&cat, g)).collect())
}

/// Antwort auf „Förderweg legen“: Blaupause und Ergebnis wie bei jeder Bearbeitung, dazu Zahlen und Lufthinweis
#[derive(serde::Serialize)]
pub struct RouteResponse {
    #[serde(flatten)]
    edit: super::edit::EditResponse,
    route: RouteOutcome,
}

/// Förderweg vom ersten Block zu allen weiteren (Phase 34, erweitert in Phase 42)
#[tauri::command]
pub fn conveyor_route(state: tauri::State<AppState>, grid: usize, blocks: Vec<usize>, opts: Option<RouteOptions>) -> CmdResult<RouteResponse> {
    let opts = opts.unwrap_or_default();
    let mut info = None;
    let edit = super::edit::with_bp(&state, |bp, cat, rules| {
        bp.conveyor_route_multi(cat, rules, grid, &blocks, &opts).map(|o| {
            let r = o.result.clone();
            info = Some(o);
            r
        })
    })?;
    Ok(RouteResponse { edit, route: info.unwrap_or_default() })
}

/// Rohre für die Auswahl im Fenster „Förderweg legen“ (Rastergröße des Grids, DLC nach „Meine DLCs“)
#[tauri::command]
pub fn conveyor_tubes(state: tauri::State<AppState>, grid: usize) -> CmdResult<TubeLists> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let rules = super::edit::rules(&state);
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    let g = bp.grids.get(grid).ok_or("no-grid")?;
    Ok(tube_lists(&cat, &rules, g.grid_size))
}
