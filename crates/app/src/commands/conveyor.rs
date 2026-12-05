//! Förder-Netz (Phase 27): Netze und Lücken je Grid der offenen Blaupause.

use super::{err, AppState, CmdResult};
use se_core::conveyor::GridNet;

#[tauri::command]
pub fn conveyor_net(state: tauri::State<AppState>) -> CmdResult<Vec<GridNet>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    Ok((0..bp.grids.len()).filter_map(|g| bp.conveyor_net(&cat, g)).collect())
}

/// Förderweg zwischen zwei Blöcken eines Grids legen (Phase 34)
#[tauri::command]
pub fn conveyor_route(state: tauri::State<AppState>, grid: usize, a: usize, b: usize) -> CmdResult<super::edit::EditResponse> {
    super::edit::with_bp(&state, |bp, cat, rules| bp.conveyor_route(cat, rules, grid, a, b))
}
