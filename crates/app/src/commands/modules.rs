//! Bausteine (Phase 24): Liste, Speichern aus der Auswahl, Einsetzen über die Zwischenablage, Andockpunkte.
//! Ordner: `<Datenordner>/bausteine` (im Testmodus `$SE_TEST_DIR/bausteine`).

use super::edit::{own_identity, ClipInfo};
use super::{AppState, CmdResult};
use se_core::blueprint::edit::Clipboard;
use se_core::modules::{self, Dock, ModuleEntry, ModuleError};
use serde::Serialize;
use std::path::{Path, PathBuf};

pub fn modules_dir() -> PathBuf {
    let base = std::env::var_os("SE_TEST_DIR").map(PathBuf::from).filter(|p| p.is_dir())
        .or_else(crate::appdirs::data_dir)
        .unwrap_or_else(|| std::env::temp_dir().join(crate::appdirs::ID));
    base.join("bausteine")
}

fn module_err(e: ModuleError) -> String {
    match e {
        ModuleError::Exists(_) => "module-exists".into(),
        ModuleError::BadName(_) => "bad-name".into(),
        e => e.to_string(),
    }
}

pub(super) fn clip_info(clip: &Clipboard) -> ClipInfo {
    ClipInfo {
        count: clip.items.len(),
        grid_size: clip.grid_size,
        size: clip.size,
        boxes: clip.items.iter().map(|i| [i.min[0], i.min[1], i.min[2], i.size[0], i.size[1], i.size[2]]).collect(),
        blocks: clip
            .items
            .iter()
            .map(|i| super::edit::ClipBlock { key: format!("{}/{}", i.def.type_id, i.def.subtype_id), orientation: i.orientation })
            .collect(),
    }
}

/// Baustein-Ordner einer geöffneten Blaupause (nur wenn er im Baustein-Ordner liegt und `baustein.json` hat)
fn folder_of(path: &str) -> CmdResult<PathBuf> {
    let folder = Path::new(path).parent().ok_or("bad-path")?.to_path_buf();
    let dir = modules_dir();
    if folder.parent() != Some(dir.as_path()) || !folder.join(modules::META_FILE).is_file() {
        return Err("not-a-module".into());
    }
    Ok(folder)
}

#[tauri::command]
pub fn module_list(state: tauri::State<AppState>) -> CmdResult<Vec<ModuleEntry>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    Ok(modules::list(&modules_dir(), &cat))
}

#[tauri::command]
pub fn module_save(state: tauri::State<AppState>, grid: usize, blocks: Vec<usize>, name: String, kind: String) -> CmdResult<ModuleEntry> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let (author, owner) = own_identity(&state);
    let guard = state.blueprint.lock().unwrap();
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    let dir = modules_dir();
    std::fs::create_dir_all(&dir).map_err(super::err)?;
    modules::save_module(bp, &cat, grid, &blocks, &dir, &name, &kind, (author.as_deref(), owner.as_deref()), &crate::appdirs::backup_root()).map_err(module_err)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleClip {
    pub clip: ClipInfo,
    /// relativ zur Ecke der Zwischenablage
    pub docks: Vec<Dock>,
}

/// Baustein in die Zwischenablage laden (danach einsetzen wie beim Einfügen)
#[tauri::command]
pub fn module_pick(state: tauri::State<AppState>, id: String) -> CmdResult<ModuleClip> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    if id.contains(['/', '\\']) || id.contains("..") {
        return Err("bad-name".into());
    }
    let (clip, docks) = modules::load(&modules_dir().join(&id), &cat).map_err(module_err)?;
    let info = clip_info(&clip);
    *state.clipboard.lock().unwrap() = Some(clip);
    Ok(ModuleClip { clip: info, docks })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleInfo {
    pub id: String,
    pub kind: String,
    /// Grid-Koordinaten der Baustein-Blaupause
    pub docks: Vec<Dock>,
}

/// Ist die Blaupause unter `path` ein Baustein? Dann Art und Andockpunkte
#[tauri::command]
pub fn module_info(path: String) -> Option<ModuleInfo> {
    let folder = folder_of(&path).ok()?;
    let meta = modules::read_meta(&folder)?;
    Some(ModuleInfo { id: folder.file_name()?.to_string_lossy().into_owned(), kind: meta.kind, docks: meta.docks })
}

#[tauri::command]
pub fn module_toggle_dock(path: String, cell: [i32; 3], dir: [i32; 3]) -> CmdResult<Vec<Dock>> {
    modules::toggle_dock(&folder_of(&path)?, Dock { cell, dir }).map_err(module_err)
}

#[tauri::command]
pub fn module_redetect(state: tauri::State<AppState>, path: String) -> CmdResult<Vec<Dock>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    modules::redetect(&folder_of(&path)?, &cat).map_err(module_err)
}

#[tauri::command]
pub fn module_set_kind(id: String, kind: String) -> CmdResult<()> {
    if id.contains(['/', '\\']) || id.contains("..") {
        return Err("bad-name".into());
    }
    modules::set_kind(&modules_dir().join(id), &kind).map_err(module_err)
}

#[tauri::command]
pub fn module_delete(id: String) -> CmdResult<()> {
    modules::delete(&modules_dir(), &id).map_err(module_err)
}
