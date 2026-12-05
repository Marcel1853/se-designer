//! Subgrids (Phase 32): Oberteile an Rotoren, Scharnieren, Kolben anlegen/lösen; Grids trennen und verbinden.

use super::edit::with_bp;
use super::{AppState, CmdResult};
use se_core::blueprint::edit::EditResult;
use super::edit::EditResponse;

#[tauri::command]
pub fn attach_top(state: tauri::State<AppState>, grid: usize, block: usize) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, _| bp.attach_top(cat, grid, block))
}

#[tauri::command]
pub fn detach_top(state: tauri::State<AppState>, grid: usize, block: usize) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| bp.detach_top(grid, block))
}

/// Auswahl als eigenes Grid abtrennen; Ergebnis: Blöcke des neuen Grids (Index = Grid + 1)
#[tauri::command]
pub fn split_blocks(state: tauri::State<AppState>, grid: usize, blocks: Vec<usize>) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, _| bp.split_blocks(cat, grid, &blocks).map(|g| EditResult { blocks: (0..bp.grids[g].blocks.len()).collect(), ..Default::default() }))
}

/// Grid `src` an Grid `dst` anschweißen
#[tauri::command]
pub fn merge_grids(state: tauri::State<AppState>, src: usize, dst: usize) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, _| bp.merge_grids(cat, src, dst))
}
