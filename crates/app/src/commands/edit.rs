//! Editor-Befehle: neue Blaupause, Platzieren, Löschen, Drehen, Spiegeln, Kopieren/Einfügen, Undo/Redo.
//! Jede Bearbeitung gibt die neu berechnete Ansicht zurück.

use super::blueprint::{opened, OpenedBlueprint};
use super::{err, AppState, CmdResult};
use serde::Serialize;
use se_core::blueprint::edit::{EditError, EditResult, EditRules, NewBlock};
use se_core::blueprint::orient::Mat3;
use se_core::blueprint::Blueprint;
use se_core::defs::GridSize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditResponse {
    pub blueprint: OpenedBlueprint,
    pub result: EditResult,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipInfo {
    pub count: usize,
    pub grid_size: GridSize,
    pub size: [i32; 3],
    /// je Block: Ecke und gedrehte Größe relativ zur Ecke der Gruppe
    pub boxes: Vec<[i32; 6]>,
    /// je Block (gleiche Reihenfolge): Typ und Ausrichtung für die Modelle im Einfüge-Geist (Phase 46)
    pub blocks: Vec<ClipBlock>,
}

#[derive(Serialize)]
pub struct ClipBlock {
    pub key: String,
    pub orientation: se_core::blueprint::orient::Orientation,
}

/// Fehler als JSON (`{"code": "overlap", "detail": …}`), damit die Oberfläche sie übersetzen kann.
fn edit_err(e: EditError) -> String {
    serde_json::to_string(&e).unwrap_or_else(|_| e.to_string())
}

/// Hinweis nach Verschieben/Drehen: wie viele der bewegten Blöcke an keinem Nachbarn mehr halten
fn with_unattached(bp: &Blueprint, cat: &se_core::catalog::Catalog, rules: &EditRules, grid: usize, mut r: EditResult) -> EditResult {
    if rules.check_mounts {
        let loose = bp.unattached_blocks(cat, grid);
        r.unattached = r.blocks.iter().filter(|b| loose.contains(b)).count();
    }
    r
}

pub(super) fn rules(state: &AppState) -> EditRules {
    let s = state.settings();
    EditRules { owned_dlcs: s.owned_dlcs, check_mounts: !s.free_placement }
}

/// Führt eine Bearbeitung an der offenen Blaupause aus und baut die Ansicht neu.
pub(super) fn with_bp(
    state: &AppState,
    f: impl FnOnce(&mut Blueprint, &se_core::catalog::Catalog, &EditRules) -> Result<EditResult, EditError>,
) -> CmdResult<EditResponse> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let rules = rules(state);
    let mut guard = state.blueprint.lock().unwrap();
    let bp = guard.as_mut().ok_or("no-blueprint")?;
    let result = f(bp, &cat, &rules).map_err(edit_err)?;
    let blueprint = opened(state, bp)?;
    Ok(EditResponse { blueprint, result })
}

/// Erste eigene lokale Blaupause: Autor (`<DisplayName>`) und `<OwnerSteamId>` für neue Blaupausen.
pub(super) fn own_identity(state: &AppState) -> (Option<String>, Option<String>) {
    let paths = state.settings().effective_paths();
    for dir in &paths.blueprints {
        for e in se_core::blueprint::list::list_local(dir) {
            if let Ok(text) = std::fs::read_to_string(&e.path) {
                let head = text.split("<CubeGrids>").next().unwrap_or("");
                let tail = text.rsplit("</CubeGrids>").next().unwrap_or("");
                let get = |s: &str, tag: &str| {
                    let a = s.find(&format!("<{tag}>"))? + tag.len() + 2;
                    let b = s[a..].find(&format!("</{tag}>"))? + a;
                    Some(quick_xml_unescape(&s[a..b]))
                };
                let author = get(head, "DisplayName");
                let owner = get(tail, "OwnerSteamId");
                if author.is_some() || owner.is_some() {
                    return (author, owner);
                }
            }
        }
    }
    (None, None)
}

fn quick_xml_unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

#[tauri::command]
pub fn new_blueprint(state: tauri::State<AppState>, name: String, grid_size: GridSize, kind: Option<String>, description: Option<String>) -> CmdResult<OpenedBlueprint> {
    let name = name.trim();
    if name.is_empty() {
        return Err("bad-name".into());
    }
    let (author, owner) = own_identity(&state);
    let mut bp = Blueprint::new_empty(name, grid_size, author.as_deref(), owner.as_deref());
    // Station: Hauptgrid fest (0.23); Raumschiff und Fahrzeug unterscheiden sich in der Blaupause nicht
    if kind.as_deref() == Some("station") {
        bp.init_station();
    }
    if let Some(d) = description.as_deref().filter(|d| !d.trim().is_empty()) {
        bp.set_description(d);
        bp.history.undo.clear();
        bp.history.dirty = false;
    }
    // Quelle = Stand nach dem Anlegen (Station, Beschreibung stehen nicht im Verlauf) – für den Arbeitsstand
    let bp = Blueprint::parse(&bp.doc.to_bytes()).map_err(err)?;
    *state.pending_thumb.lock().unwrap() = None;
    super::session::reset(&state, None);
    let result = opened(&state, &bp)?;
    *state.blueprint.lock().unwrap() = Some(bp);
    Ok(result)
}

/// Beschreibung der Blaupause setzen (leer = entfernen), ein Undo-Schritt
#[tauri::command]
pub fn set_description(state: tauri::State<AppState>, text: String) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| {
        bp.set_description(&text);
        Ok(EditResult::default())
    })
}

/// Grid fest (Station) bzw. beweglich machen (0.23), ein Undo-Schritt
#[tauri::command]
pub fn set_grid_static(state: tauri::State<AppState>, grid: usize, on: bool) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| bp.set_static(grid, on).map(|_| EditResult::default()))
}

/// Grid an die erste Stelle setzen: Hauptgrid der Blaupause (Phase 41), ein Undo-Schritt
#[tauri::command]
pub fn set_main_grid(state: tauri::State<AppState>, grid: usize) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| bp.set_main_grid(grid).map(|_| EditResult::default()))
}

/// Ganzes Grid löschen (Phase 43), ein Undo-Schritt; das letzte Grid bleibt
#[tauri::command]
pub fn delete_grid(state: tauri::State<AppState>, grid: usize) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| bp.delete_grid(grid).map(|_| EditResult::default()))
}

/// Grid umbenennen (`<DisplayName>`, Phase 43), ein Undo-Schritt
#[tauri::command]
pub fn rename_grid(state: tauri::State<AppState>, grid: usize, name: String) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| bp.rename_grid(grid, &name).map(|_| EditResult::default()))
}

/// Antwort auf „Leere Grids entfernen“
#[derive(Serialize)]
pub struct RemovedGrids {
    blueprint: OpenedBlueprint,
    removed: usize,
}

/// Leere Grids entfernen (Phase 43), ein Undo-Schritt; das einzige Grid bleibt
#[tauri::command]
pub fn remove_empty_grids(state: tauri::State<AppState>) -> CmdResult<RemovedGrids> {
    let mut removed = 0;
    let r = with_bp(&state, |bp, _, _| {
        removed = bp.remove_empty_grids();
        Ok(EditResult::default())
    })?;
    Ok(RemovedGrids { blueprint: r.blueprint, removed })
}

#[tauri::command]
pub fn edit_place(state: tauri::State<AppState>, grid: usize, blocks: Vec<NewBlock>, symmetric: Option<bool>) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, rules| {
        if symmetric.unwrap_or(false) { bp.place_symmetric(cat, rules, grid, &blocks) } else { bp.place(cat, rules, grid, &blocks) }
    })
}

#[tauri::command]
pub fn edit_remove(state: tauri::State<AppState>, selection: Vec<(usize, Vec<usize>)>, symmetric: Option<bool>) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, _| {
        let sel = if symmetric.unwrap_or(false) { bp.symmetry_selection(cat, &selection) } else { selection.clone() };
        bp.remove_blocks(cat, &sel).map(|_| EditResult::default())
    })
}

/// Spiegelebene eines Grids setzen (`plane` = None entfernt sie).
#[tauri::command]
pub fn edit_symmetry(state: tauri::State<AppState>, grid: usize, axis: usize, plane: Option<se_core::blueprint::edit::SymPlane>) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| bp.set_symmetry(grid, axis, plane).map(|_| EditResult::default()))
}

#[tauri::command]
pub fn edit_rotate(state: tauri::State<AppState>, grid: usize, blocks: Vec<usize>, rot: Mat3) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, rules| bp.rotate_blocks(cat, grid, &blocks, rot).map(|r| with_unattached(bp, cat, rules, grid, r)))
}

#[tauri::command]
pub fn edit_move(state: tauri::State<AppState>, grid: usize, blocks: Vec<usize>, offset: [i32; 3], overwrite: Option<bool>) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, rules| {
        if overwrite.unwrap_or(false) {
            // belegte Zellen überschreiben (Phase 46)
            bp.move_blocks_over(cat, grid, &blocks, offset).map(|(g, r)| with_unattached(bp, cat, rules, g, r))
        } else {
            bp.move_blocks(cat, grid, &blocks, offset).map(|r| with_unattached(bp, cat, rules, grid, r))
        }
    })
}

#[tauri::command]
pub fn edit_mirror(
    state: tauri::State<AppState>,
    grid: usize,
    blocks: Vec<usize>,
    axis: usize,
    plane2: i32,
    copy: bool,
) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, cat, rules| bp.mirror_blocks(cat, rules, grid, &blocks, axis, plane2, copy))
}

#[tauri::command]
pub fn edit_copy(state: tauri::State<AppState>, grid: usize, blocks: Vec<usize>) -> CmdResult<ClipInfo> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let guard = state.blueprint.lock().unwrap();
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    let clip = bp.copy_blocks(&cat, grid, &blocks).map_err(edit_err)?;
    let info = super::modules::clip_info(&clip);
    *state.clipboard.lock().unwrap() = Some(clip);
    Ok(info)
}

/// Zwischenablage (Kopie oder Baustein) vor dem Einfügen spiegeln (Phase 45); Achse im Quader der Kopie
#[tauri::command]
pub fn edit_clip_mirror(state: tauri::State<AppState>, axis: usize) -> CmdResult<ClipInfo> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let guard = state.blueprint.lock().unwrap();
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    let mut clip = state.clipboard.lock().unwrap();
    let c = clip.as_ref().ok_or("clipboard-empty")?;
    let m = bp.mirror_clipboard(&cat, c, axis);
    let info = super::modules::clip_info(&m);
    *clip = Some(m);
    Ok(info)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn edit_paste(
    state: tauri::State<AppState>,
    grid: usize,
    target_min: [i32; 3],
    rot: Mat3,
    symmetric: Option<bool>,
    overwrite: Option<bool>,
    loose: Option<bool>,
) -> CmdResult<EditResponse> {
    let clip = state.clipboard.lock().unwrap().clone().ok_or("clipboard-empty")?;
    with_bp(&state, |bp, cat, rules| {
        let sym = symmetric.unwrap_or(false);
        // frei ins Leere gesetzt (Phase 46): ohne Halt an einem Montagepunkt, danach z. B. mit den Pfeilen ansetzen
        let free = EditRules { check_mounts: false, ..rules.clone() };
        let rules = if loose.unwrap_or(false) { &free } else { rules };
        if overwrite.unwrap_or(false) {
            bp.paste_over(cat, rules, grid, &clip, target_min, rot, sym).map(|(_, r)| r)
        } else if sym {
            bp.paste_symmetric(cat, rules, grid, &clip, target_min, rot)
        } else {
            bp.paste(cat, rules, grid, &clip, target_min, rot)
        }
    })
}

/// Antwort auf „Ausschneiden“: Blaupause wie bei jeder Bearbeitung, dazu die neue Zwischenablage
#[derive(Serialize)]
pub struct CutResponse {
    #[serde(flatten)]
    edit: EditResponse,
    clip: ClipInfo,
}

/// Ausschneiden (Phase 46): Auswahl in die Zwischenablage und entfernen, ein Undo-Schritt.
#[tauri::command]
pub fn edit_cut(state: tauri::State<AppState>, grid: usize, blocks: Vec<usize>) -> CmdResult<CutResponse> {
    let mut clip = None;
    let edit = with_bp(&state, |bp, cat, _| {
        clip = Some(bp.cut_blocks(cat, grid, &blocks)?);
        Ok(EditResult::default())
    })?;
    let clip = clip.ok_or("clipboard-empty")?;
    let info = super::modules::clip_info(&clip);
    *state.clipboard.lock().unwrap() = Some(clip);
    Ok(CutResponse { edit, clip: info })
}

#[tauri::command]
pub fn edit_undo(state: tauri::State<AppState>) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| {
        bp.undo();
        Ok(EditResult::default())
    })
}

#[tauri::command]
pub fn edit_redo(state: tauri::State<AppState>) -> CmdResult<EditResponse> {
    with_bp(&state, |bp, _, _| {
        bp.redo();
        Ok(EditResult::default())
    })
}

/// Platzier-Vorschau (Phase 14): Hält der Block an einem Nachbarn? Dazu seine Montageflächen im Grid
/// (Zelle i reicht von i bis i + 1).
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MountCheck {
    pub attached: bool,
    pub mounts: Vec<se_core::blueprint::edit::GridMount>,
}

#[tauri::command]
pub fn placement_check(state: tauri::State<AppState>, grid: usize, block: NewBlock) -> CmdResult<MountCheck> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let rules = rules(&state);
    let guard = state.blueprint.lock().unwrap();
    let bp = guard.as_ref().ok_or("no-blueprint")?;
    let id = se_core::defs::DefId::new(block.type_id.clone(), block.subtype_id.clone());
    let def = cat.blocks.get(&id).map(|(d, _)| d).ok_or("unknown-block")?;
    let c = se_core::blueprint::edit::Candidate { def_id: &id, min: block.min, orientation: block.orientation };
    let attached = !rules.check_mounts || bp.is_attached(&cat, grid, &c, &std::collections::HashSet::new(), &[]);
    Ok(MountCheck { attached, mounts: se_core::blueprint::edit::grid_mounts(def, block.min, block.orientation) })
}
