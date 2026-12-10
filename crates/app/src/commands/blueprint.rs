//! Blaupausen: auflisten, öffnen (3D-Daten), speichern.

use super::{err, AppState, CmdResult};
use base64::Engine;
use serde::Serialize;
use se_core::blueprint::list::{self, BlueprintEntry};
use se_core::blueprint::save::{self, SaveReport};
use se_core::blueprint::view::{build_view, BlueprintView};
use se_core::blueprint::Blueprint;
use std::path::{Path, PathBuf};

/// Lokale Blaupausen und Workshop-Blaupausen aller erkannten Ordner.
#[tauri::command]
pub fn list_blueprints(state: tauri::State<AppState>) -> Vec<BlueprintEntry> {
    let paths = state.settings().effective_paths();
    let mut v: Vec<BlueprintEntry> = paths.blueprints.iter().flat_map(|b| list::list_local(b)).collect();
    v.extend(paths.workshop.iter().flat_map(|w| list::list_workshop(w)));
    v
}

/// Kurzübersicht einer Blaupause (Phase 19, für Filter der Liste); im Hintergrund, zwischengespeichert.
#[tauri::command]
pub async fn blueprint_summary(state: tauri::State<'_, AppState>, path: String, modified: u64) -> CmdResult<se_core::blueprint::summary::BpSummary> {
    let key = (path.clone(), modified);
    if let Some(s) = state.summaries.lock().map_err(err)?.get(&key) {
        return Ok(s.clone());
    }
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let s = tauri::async_runtime::spawn_blocking(move || -> Result<_, String> {
        let bp = Blueprint::load(Path::new(&path)).map_err(err)?;
        Ok(se_core::blueprint::summary::summarize(&bp, &cat))
    })
    .await
    .map_err(err)??;
    state.summaries.lock().map_err(err)?.insert(key, s.clone());
    Ok(s)
}

/// Vorschaubild als Data-URL. Nur Dateien namens `thumb.png` werden gelesen.
#[tauri::command]
pub fn blueprint_thumb(path: String) -> CmdResult<String> {
    let p = PathBuf::from(&path);
    if p.file_name().and_then(|n| n.to_str()) != Some("thumb.png") {
        return Err("not-a-thumbnail".into());
    }
    let bytes = std::fs::read(&p).map_err(err)?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedBlueprint {
    #[serde(flatten)]
    pub view: BlueprintView,
    /// Darf überschrieben werden (lokale Blaupause); Workshop-Blaupausen nur „Speichern unter“
    pub writable: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    /// Ungespeicherte Änderungen
    pub dirty: bool,
    /// Grids ohne Blöcke (so lässt sich nicht speichern)
    pub empty_grids: Vec<usize>,
    /// Beim Öffnen ergänzte Räder
    pub wheels_added: usize,
    /// Beschreibung (`<Description>`)
    pub description: Option<String>,
    /// vorhandenes `thumb.png` neben der Datei
    pub thumb: Option<String>,
    /// neues Vorschaubild gemerkt, noch nicht gespeichert
    pub thumb_pending: bool,
    /// Bezug „vorne“ (Phase 39/40): Cockpits, gewähltes, mehrdeutig – für Pfeil, Hinweis und Ausrichtung der Ansicht
    pub reference: se_core::physics::reference::Reference,
}

pub fn opened(state: &AppState, bp: &Blueprint) -> CmdResult<OpenedBlueprint> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let writable = bp.path.as_deref().is_some_and(|p| is_local(state, p));
    super::session::write(state, bp);
    Ok(OpenedBlueprint {
        view: build_view(bp, &cat),
        writable,
        can_undo: bp.can_undo(),
        can_redo: bp.can_redo(),
        dirty: bp.history.dirty,
        empty_grids: bp.empty_grids(),
        wheels_added: 0,
        description: bp.description(),
        thumb: bp.path.as_ref().and_then(|p| p.parent()).map(|d| d.join("thumb.png")).filter(|t| t.is_file()).map(|t| t.display().to_string()),
        thumb_pending: state.pending_thumb.lock().unwrap().is_some(),
        reference: se_core::physics::reference::reference(bp, Some(&cat)),
    })
}

/// Vor dem Speichern: keine leeren Grids, DLC-Liste passend zu den Blöcken.
fn prepare_save(state: &AppState, bp: &mut Blueprint) -> CmdResult<()> {
    if !bp.empty_grids().is_empty() {
        return Err("empty-grid".into());
    }
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    bp.sync_dlcs(&cat);
    Ok(())
}

/// Liegt die Datei in `<Blueprints>/local`? Workshop-Ordner überschreibt Steam beim nächsten Update.
fn is_local(state: &AppState, bp: &Path) -> bool {
    let paths = state.settings().effective_paths();
    // Bausteine (Phase 24) liegen im eigenen Ordner und sind ebenfalls beschreibbar
    paths.blueprints.iter().any(|b| bp.starts_with(b.join("local"))) || bp.starts_with(super::modules::modules_dir())
}

#[tauri::command]
pub async fn open_blueprint(state: tauri::State<'_, AppState>, path: String) -> CmdResult<OpenedBlueprint> {
    let p = PathBuf::from(path);
    let mut bp = tauri::async_runtime::spawn_blocking(move || Blueprint::load(&p)).await.map_err(err)?.map_err(err)?;
    // Aufhängungen ohne Rad (z. B. vor Phase 11 gebaut) bekommen ihr Rad – rückgängig machbar
    let wheels_added = state.catalog().map_or(0, |cat| bp.add_missing_wheels(&cat));
    *state.pending_thumb.lock().unwrap() = None;
    super::session::reset(&state, bp.path.as_deref());
    let mut result = opened(&state, &bp)?;
    result.wheels_added = wheels_added;
    *state.blueprint.lock().unwrap() = Some(bp);
    Ok(result)
}

/// Ansicht der offenen Blaupause neu berechnen (z. B. nach dem Neuladen des Katalogs).
#[tauri::command]
pub fn current_blueprint(state: tauri::State<AppState>) -> CmdResult<Option<OpenedBlueprint>> {
    let guard = state.blueprint.lock().unwrap();
    guard.as_ref().map(|bp| opened(&state, bp)).transpose()
}

fn backup_root() -> PathBuf {
    crate::appdirs::backup_root()
}

/// Überschreibt die offene lokale Blaupause (mit Backup, Cache-Datei wird gelöscht).
#[tauri::command]
pub fn save_blueprint(state: tauri::State<AppState>) -> CmdResult<SaveReport> {
    let mut guard = state.blueprint.lock().unwrap();
    let bp = guard.as_mut().ok_or("no-blueprint")?;
    let path = bp.path.clone().ok_or("no-path")?;
    if !is_local(&state, &path) {
        return Err("workshop-read-only".into());
    }
    prepare_save(&state, bp)?;
    let mut r = save::save(bp, &path, &backup_root()).map_err(err)?;
    r.loose_parts = state.catalog().map(|c| bp.loose_parts(&c)).unwrap_or(0);
    super::thumb::write_pending(&state, &r.path, r.backup.as_deref())?;
    super::session::saved(&state, bp);
    Ok(r)
}

/// Speichert als neue lokale Blaupause im ersten Blaupausenordner.
#[tauri::command]
pub fn save_blueprint_as(state: tauri::State<AppState>, name: String) -> CmdResult<SaveReport> {
    let local = state
        .settings()
        .effective_paths()
        .blueprints
        .first()
        .map(|b| b.join("local"))
        .ok_or("no-blueprint-dir")?;
    let mut guard = state.blueprint.lock().unwrap();
    let bp = guard.as_mut().ok_or("no-blueprint")?;
    prepare_save(&state, bp)?;
    let mut r = save::save_as(bp, &local, &name, &backup_root()).map_err(err)?;
    r.loose_parts = state.catalog().map(|c| bp.loose_parts(&c)).unwrap_or(0);
    super::thumb::write_pending(&state, &r.path, r.backup.as_deref())?;
    super::session::saved(&state, bp);
    Ok(r)
}
