//! Blockeinstellungen (Phase 6): Name, Custom Data, Skript, Gruppen; Textdateien für Skript-Import/-Export.

use super::edit::{with_bp, EditResponse};
use super::{err, AppState, CmdResult};
use se_core::blueprint::edit::{BlockSettings, EditResult, GroupView, SettingsChange};
use serde::Serialize;

/// Einstellungen eines Blocks samt Angaben aus der Definition (für die Eingabefelder).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockInfo {
    #[serde(flatten)]
    pub settings: BlockSettings,
    pub type_id: String,
    /// Grenzen (`<LightRadius Min Max Default>` usw.)
    pub ranges: std::collections::BTreeMap<String, (f64, f64, f64)>,
    /// Triebwerk: `ForceMagnitude` in N (ThrustOverride wird in N gespeichert, `MyThrust.Init`)
    pub force_magnitude: Option<f64>,
    /// Radaufhängung: Grenzen für Höhe und Lenkwinkel
    pub suspension: Option<se_core::blueprint::edit::SuspensionLimits>,
    /// Alle Terminal-Einstellungen laut Tabelle (Phase 17)
    pub terminal: Vec<se_core::blueprint::edit::TermSetting>,
    /// Wirkbereich (Sensor, Safe Zone) für die Anzeige
    pub area: Option<se_core::blueprint::edit::BlockArea>,
}

#[tauri::command]
pub fn block_settings(state: tauri::State<AppState>, grid: usize, block: usize) -> CmdResult<BlockInfo> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    let settings = bp.block_settings(grid, block).ok_or("Block gibt es nicht")?;
    let id = bp.grids[grid].blocks[block].def_id();
    let def = cat.blocks.get(&id).map(|(d, _)| d);
    Ok(BlockInfo {
        settings,
        type_id: id.type_id.clone(),
        ranges: def.map(|d| d.ranges.clone()).unwrap_or_default(),
        force_magnitude: def.and_then(|d| d.thrust.as_ref()?.force_magnitude_n),
        suspension: def.filter(|_| id.type_id == "MotorSuspension").map(se_core::blueprint::edit::suspension_limits),
        terminal: bp.terminal_settings(&cat, grid, block),
        area: bp.block_area(&cat, grid, block),
    })
}

/// Terminal-Felder für mehrere Blöcke setzen (leerer Wert = Feld entfernen).
#[tauri::command]
pub fn set_block_fields(state: tauri::State<AppState>, selection: Vec<(usize, Vec<usize>)>, changes: Vec<(String, String)>) -> CmdResult<EditResponse> {
    let first: Vec<usize> = selection.first().map(|(_, b)| b.clone()).unwrap_or_default();
    with_bp(&state, |bp, cat, _| {
        bp.set_fields(&selection, &changes)?;
        bp.sync_wheels(cat); // Höhe verschiebt das Rad
        Ok(EditResult { blocks: first.clone(), ..Default::default() })
    })
}

/// Namen in Serie: (Grid, Block, Name)
#[tauri::command]
pub fn set_block_names(state: tauri::State<AppState>, items: Vec<(usize, usize, String)>) -> CmdResult<EditResponse> {
    let blocks: Vec<usize> = items.iter().map(|(_, b, _)| *b).collect();
    with_bp(&state, |bp, _, _| bp.set_names(&items).map(|_| EditResult { blocks: blocks.clone(), ..Default::default() }))
}

#[tauri::command]
pub fn set_block_settings(state: tauri::State<AppState>, grid: usize, block: usize, change: SettingsChange) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| bp.set_block_settings(grid, block, &change).map(|_| EditResult { blocks: vec![block], ..Default::default() }))
}

#[tauri::command]
pub fn grid_groups(state: tauri::State<AppState>, grid: usize) -> CmdResult<Vec<GroupView>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    Ok(bp.groups(&cat, grid))
}

/// `name` = bestehende Gruppe (None = neu), `newName` = None löscht, `blocks` = None lässt Mitglieder unverändert.
#[tauri::command]
pub fn set_group(state: tauri::State<AppState>, grid: usize, name: Option<String>, new_name: Option<String>, blocks: Option<Vec<usize>>) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, _| {
        bp.set_group(cat, grid, name.as_deref(), new_name.as_deref(), blocks.as_deref()).map(|_| EditResult::default())
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgrammableRow {
    pub grid: usize,
    pub block: usize,
    pub chars: usize,
}

#[tauri::command]
pub fn programmable_blocks(state: tauri::State<AppState>) -> CmdResult<Vec<ProgrammableRow>> {
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    Ok(bp.programmable_blocks().into_iter().map(|(grid, block, chars)| ProgrammableRow { grid, block, chars }).collect())
}

/// Textdatei lesen (Skript einfügen), höchstens 2 MB.
#[tauri::command]
pub fn read_text_file(path: String) -> CmdResult<String> {
    let meta = std::fs::metadata(&path).map_err(err)?;
    if meta.len() > 2 * 1024 * 1024 {
        return Err("Datei zu groß (über 2 MB)".into());
    }
    let bytes = std::fs::read(&path).map_err(err)?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
}

/// Blöcke anmalen: Farbe (ColorMaskHSV) und/oder Skin (`skin` = Kennung, leer = entfernen; `None` = unverändert).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn paint_blocks(state: tauri::State<AppState>, selection: Vec<(usize, Vec<usize>)>, color: Option<[f32; 3]>, skin: Option<String>, owned_dlcs: Option<Vec<String>>, symmetric: Option<bool>) -> CmdResult<EditResponse> {
    if let (Some(sk), Some(owned)) = (skin.as_deref().filter(|s| !s.is_empty()), owned_dlcs.as_ref()) {
        let cat = state.catalog().ok_or("catalog-not-loaded")?;
        if let Some((def, _)) = cat.skins.iter().find(|(s, _)| s.subtype == sk) {
            let missing: Vec<String> = def.dlcs.iter().filter(|d| !owned.contains(d)).cloned().collect();
            if !missing.is_empty() {
                return Err(serde_json::json!({ "code": "dlc-missing", "detail": missing }).to_string());
            }
        }
    }
    let blocks: Vec<usize> = selection.first().map(|(_, b)| b.clone()).unwrap_or_default();
    with_bp(&state, |bp, cat, _| {
        let sel = if symmetric.unwrap_or(false) { bp.symmetry_selection(cat, &selection) } else { selection.clone() };
        bp.paint_blocks(&sel, color, skin.as_ref().map(|s| (!s.is_empty()).then_some(s.as_str())))
            .map(|_| EditResult { blocks: blocks.clone(), ..Default::default() })
    })
}

/// Inventar eines Blocks (Phase 15): Inhalt je Inventar und die Gegenstände, die hinein dürfen.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryInfo {
    pub slots: Vec<se_core::blueprint::edit::InvSlotView>,
    /// je Inventar: erlaubte Gegenstände (nur solche, die SE Designer neu anlegen kann)
    pub choices: Vec<Vec<se_core::inventory::ItemInfo>>,
}

#[tauri::command]
pub fn block_inventory(state: tauri::State<AppState>, grid: usize, block: usize) -> CmdResult<InventoryInfo> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let guard = state.blueprint.lock().map_err(err)?;
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    let slots = bp.block_inventory(&cat, grid, block);
    let choices = slots.iter().map(|s| se_core::inventory::allowed_items(&cat, &s.allowed)).collect();
    Ok(InventoryInfo { slots, choices })
}

/// Menge eines Gegenstands setzen (0 = entfernen) für alle Blöcke der Auswahl (gleicher Typ)
#[tauri::command]
pub fn set_inventory_amount(state: tauri::State<AppState>, selection: Vec<(usize, usize)>, slot: usize, type_id: String, subtype_id: String, amount: f64) -> CmdResult<EditResponse> {
    let blocks: Vec<usize> = selection.iter().map(|(_, b)| *b).collect();
    let id = se_core::defs::DefId::new(type_id, subtype_id);
    with_bp(&state, |bp, cat, _| bp.set_inventory_amount(cat, &selection, slot, &id, amount).map(|_| EditResult { blocks: blocks.clone(), ..Default::default() }))
}

/// Safe Zone: Radius, Form, Größe setzen (0.21.1)
#[tauri::command]
pub fn set_safe_zone(state: tauri::State<AppState>, selection: Vec<(usize, Vec<usize>)>, change: se_core::blueprint::edit::SafeZoneChange) -> CmdResult<EditResponse> {
    let first: Vec<usize> = selection.first().map(|(_, b)| b.clone()).unwrap_or_default();
    with_bp(&state, |bp, cat, _| bp.set_safe_zone(cat, &selection, &change).map(|_| EditResult { blocks: first.clone(), ..Default::default() }))
}

/// Terminal-Einstellung mit Umrechnung bzw. als Vektor-Bestandteil setzen (Phase 17); `value` wie im Terminal
#[tauri::command]
pub fn set_terminal_value(state: tauri::State<AppState>, selection: Vec<(usize, Vec<usize>)>, field: String, component: Option<String>, value: String) -> CmdResult<EditResponse> {
    let first: Vec<usize> = selection.first().map(|(_, b)| b.clone()).unwrap_or_default();
    with_bp(&state, |bp, cat, _| bp.set_terminal_value(cat, &selection, &field, component.as_deref(), &value).map(|_| EditResult { blocks: first.clone(), ..Default::default() }))
}

/// Hauptcockpit festlegen, bei den anderen den Haken entfernen (Phase 39)
#[tauri::command]
pub fn set_main_cockpit(state: tauri::State<AppState>, grid: usize, block: usize) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| bp.set_main_cockpit(grid, block).map(|_| EditResult { blocks: vec![block], ..Default::default() }))
}
