//! Blöcke ersetzen (Phase 44): Vorschau, Ausführen und passende Zielblöcke für das Fenster.

use super::{err, AppState, CmdResult};
use se_core::blueprint::edit::{replace_targets as targets, EditResult, ReplaceReport, ReplaceRequest, ReplaceTarget};

/// Antwort auf „Ersetzen“: Blaupause wie bei jeder Bearbeitung, dazu die Zahlen
#[derive(serde::Serialize)]
pub struct ReplaceResponse {
    #[serde(flatten)]
    edit: super::edit::EditResponse,
    report: ReplaceReport,
}

/// Was ersetzt würde (ändert nichts)
#[tauri::command]
pub fn replace_preview(state: tauri::State<AppState>, req: ReplaceRequest) -> CmdResult<ReplaceReport> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let rules = super::edit::rules(&state);
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    Ok(bp.replace_preview(&cat, &rules, &req))
}

/// Ersetzen, ein Undo-Schritt
#[tauri::command]
pub fn replace_blocks(state: tauri::State<AppState>, req: ReplaceRequest) -> CmdResult<ReplaceResponse> {
    let mut report = None;
    let edit = super::edit::with_bp(&state, |bp, cat, rules| {
        bp.replace_blocks(cat, rules, &req).map(|r| {
            report = Some(r);
            EditResult::default()
        })
    })?;
    Ok(ReplaceResponse { edit, report: report.unwrap_or_default() })
}

/// Zielblöcke, die für einen Quellblock passen (gleiche Größe und Grid-Größe, DLC nach „Meine DLCs“)
#[tauri::command]
pub fn replace_targets(state: tauri::State<AppState>, from: String) -> CmdResult<Vec<ReplaceTarget>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    Ok(targets(&cat, &super::edit::rules(&state), &from))
}
