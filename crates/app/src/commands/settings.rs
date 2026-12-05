//! Einstellungen, Pfade, Mods und Welten.

use super::{err, AppState, CmdResult};
use crate::settings::{EffectivePaths, Settings};
use serde::Serialize;
use se_core::mods::{list_mods, ModInfo};
use se_core::saves::{self, WorldInfo};

#[tauri::command]
pub fn get_settings(state: tauri::State<AppState>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn save_settings(app: tauri::AppHandle, state: tauri::State<AppState>, settings: Settings) -> CmdResult<()> {
    settings.save().map_err(err)?;
    *state.settings.lock().unwrap() = settings;
    super::mcp_live::apply(&app);
    Ok(())
}

#[tauri::command]
pub fn get_paths(state: tauri::State<AppState>) -> EffectivePaths {
    state.settings().effective_paths()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModRow {
    #[serde(flatten)]
    pub info: ModInfo,
    pub enabled: bool,
    /// Name aus einem Spielstand (Workshop-Mods tragen ihren Namen nicht selbst)
    pub name: Option<String>,
}

pub fn all_worlds(settings: &Settings) -> Vec<WorldInfo> {
    let mut worlds: Vec<WorldInfo> = settings
        .effective_paths()
        .blueprints
        .iter()
        .filter_map(|b| saves::saves_dir_for_blueprints(b))
        .flat_map(|s| saves::list_worlds(&s))
        .collect();
    worlds.sort_by_key(|w| std::cmp::Reverse(w.modified));
    worlds
}

/// Alle Spielstände mit ihren Mod-Listen, neueste zuerst.
#[tauri::command]
pub fn get_worlds(state: tauri::State<AppState>) -> Vec<WorldInfo> {
    all_worlds(&state.settings())
}

/// Alle installierten Mods: aktive in Ladereihenfolge zuerst, danach die übrigen.
#[tauri::command]
pub fn get_mods(state: tauri::State<AppState>) -> Vec<ModRow> {
    let settings = state.settings();
    let installed: Vec<ModInfo> =
        settings.effective_paths().workshop.iter().flat_map(|w| list_mods(w)).collect();
    // Namen aus den Welten, sonst aus dem Workshop-Zwischenspeicher (Phase 28)
    let mut names = super::workshop::cached_names();
    names.extend(saves::mod_names(&all_worlds(&settings)));
    let row = |m: &ModInfo, enabled: bool| ModRow {
        name: names.get(&m.workshop_id).cloned(),
        info: m.clone(),
        enabled,
    };
    let mut rows: Vec<ModRow> = settings
        .mod_order
        .iter()
        .filter_map(|id| installed.iter().find(|m| &m.workshop_id == id))
        .map(|m| row(m, true))
        .collect();
    rows.extend(installed.iter().filter(|m| !settings.mod_order.contains(&m.workshop_id)).map(|m| row(m, false)));
    rows
}
