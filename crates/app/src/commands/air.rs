//! Luftdichtheit (Phase 8): Räume, Belüfter, Lecks der offenen Blaupause.

use super::{err, AppState, CmdResult};
use se_core::air::{self, AirReport};

#[tauri::command]
pub fn air_check(state: tauri::State<AppState>, doors_open: bool) -> CmdResult<AirReport> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    Ok(air::analyze(bp, &cat, doors_open))
}
