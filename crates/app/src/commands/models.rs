//! Echte Blockmodelle (Phase 7): Modell und Texturen als Binärdaten für die 3D-Ansicht, zwischengespeichert.
//!
//! `block_model` (Schlüssel „Typ/Subtyp“, mit „#1“ die erste LOD-Stufe) liefert: u32 Länge des JSON-Kopfs, JSON (auf 4 Bytes aufgefüllt), f32 Positionen, f32 UV,
//! u32 Indizes. `model_texture` liefert: u32 Breite, u32 Höhe, RGBA (A = Lackmaske).

use super::{AppState, CmdResult};
use se_core::defs::DefId;
use se_core::models::texture;
use serde::Serialize;
use std::sync::Arc;
use tauri::ipc::Response;

/// Kantenlänge der Texturen in der Ansicht
const TEXTURE_SIDE: usize = 256;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PartHead {
    /// Materialname (für Skins: `Location`)
    material: String,
    start: usize,
    count: usize,
    /// Textur-Kennung für `model_texture` (Farbe + Zusatz als Pfade), None = ohne Textur
    texture: Option<String>,
    /// Normal-Map (Pfad) für `model_normal`
    normal: Option<String>,
    technique: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModelHead {
    vertex_count: usize,
    index_count: usize,
    parts: Vec<PartHead>,
    /// `<ModelOffset>` in Metern
    offset: Option<[f64; 3]>,
    /// Triebwerksflammen (Modellkoordinaten) und Skalen aus der Definition
    flames: Vec<se_core::models::Flame>,
    flame_length_scale: Option<f64>,
    flame_damage_length_scale: Option<f64>,
}

fn field(cat: &se_core::catalog::Catalog, id: &DefId, name: &str) -> Option<f64> {
    cat.blocks.get(id)?.0.fields.get(name)?.trim().parse().ok()
}

fn build(state: &AppState, key: &str) -> Result<Vec<u8>, String> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    // „Typ/Subtyp#1“ = LOD-Stufe 1 (Phase 29)
    let (key, lod) = key.split_once('#').map_or((key, 0), |(k, l)| (k, l.parse().unwrap_or(0)));
    let (t, s) = key.split_once('/').ok_or("ungültiger Block")?;
    let id = DefId::new(t, s);
    let origin = cat.blocks.get(&id).map(|(_, o)| o.clone()).ok_or("unbekannter Block")?;
    let m = cat.block_model_lod(&id, lod).ok_or("kein Modell")?.map_err(|e| e.to_string())?;
    let mut indices: Vec<u32> = Vec::new();
    let mut parts = Vec::new();
    for p in &m.parts {
        let (cm, add) = texture::part_textures(p);
        let cm = cm.and_then(|c| cat.resolve_asset(c, &origin));
        let add = add.and_then(|a| cat.resolve_asset(a, &origin));
        let texture = cm.map(|c| format!("{}\n{}", c.display(), add.map(|a| a.display().to_string()).unwrap_or_default()));
        let normal = texture::part_normal(p).and_then(|n| cat.resolve_asset(n, &origin)).map(|n| n.display().to_string());
        parts.push(PartHead { material: p.material.clone(), start: indices.len(), count: p.indices.len(), texture, normal, technique: p.technique.clone() });
        indices.extend_from_slice(&p.indices);
    }
    let head = ModelHead {
        vertex_count: m.positions.len() / 3,
        index_count: indices.len(),
        parts,
        offset: cat.blocks.get(&id).and_then(|(d, _)| d.model_offset),
        flames: cat.block_model_path(&id).and_then(|(p, _)| se_core::models::thrust_flames(&p).ok()).unwrap_or_default(),
        flame_length_scale: field(&cat, &id, "FlameLengthScale"),
        flame_damage_length_scale: field(&cat, &id, "FlameDamageLengthScale"),
    };
    let mut json = serde_json::to_vec(&head).map_err(|e| e.to_string())?;
    while json.len() % 4 != 0 {
        json.push(b' ');
    }
    let mut out = Vec::with_capacity(4 + json.len() + (m.positions.len() + m.uvs.len() + indices.len()) * 4);
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&json);
    for v in m.positions.iter().chain(m.uvs.iter()) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for i in &indices {
        out.extend_from_slice(&i.to_le_bytes());
    }
    Ok(out)
}

#[tauri::command]
pub async fn block_model(state: tauri::State<'_, AppState>, key: String) -> CmdResult<Response> {
    if let Some(b) = state.models.lock().unwrap().get(&key) {
        return Ok(Response::new(b.as_ref().clone()));
    }
    let bytes = Arc::new(build(&state, &key)?);
    state.models.lock().unwrap().insert(key, bytes.clone());
    Ok(Response::new(bytes.as_ref().clone()))
}

#[tauri::command]
pub async fn model_texture(state: tauri::State<'_, AppState>, id: String) -> CmdResult<Response> {
    if let Some(b) = state.textures.lock().unwrap().get(&id) {
        return Ok(Response::new(b.as_ref().clone()));
    }
    let (cm, add) = id.split_once('\n').unwrap_or((id.as_str(), ""));
    let is_dds = |p: &str| p.to_lowercase().ends_with(".dds");
    if !is_dds(cm) || (!add.is_empty() && !is_dds(add)) {
        return Err("keine Textur".into());
    }
    let add = (!add.is_empty()).then(|| std::path::Path::new(add));
    let (w, h, px) = texture::combine(std::path::Path::new(cm), add, TEXTURE_SIDE).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(8 + px.len());
    out.extend_from_slice(&(w as u32).to_le_bytes());
    out.extend_from_slice(&(h as u32).to_le_bytes());
    out.extend_from_slice(&px);
    let out = Arc::new(out);
    state.textures.lock().unwrap().insert(id, out.clone());
    Ok(Response::new(out.as_ref().clone()))
}

/// Normal-Map als u32 Breite, u32 Höhe, RGBA (Phase 19). Nur `.dds`-Dateien.
#[tauri::command]
pub async fn model_normal(state: tauri::State<'_, AppState>, path: String) -> CmdResult<Response> {
    let key = format!("n:{path}");
    if let Some(b) = state.textures.lock().unwrap().get(&key) {
        return Ok(Response::new(b.as_ref().clone()));
    }
    if !path.to_lowercase().ends_with(".dds") {
        return Err("keine Textur".into());
    }
    let (w, h, px) = texture::normal_map(std::path::Path::new(&path), TEXTURE_SIDE).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(8 + px.len());
    out.extend_from_slice(&(w as u32).to_le_bytes());
    out.extend_from_slice(&(h as u32).to_le_bytes());
    out.extend_from_slice(&px);
    let out = Arc::new(out);
    state.textures.lock().unwrap().insert(key, out.clone());
    Ok(Response::new(out.as_ref().clone()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinRow {
    pub id: String,
    /// lesbarer Name aus der Kennung (das Spiel holt die Namen von Steam)
    pub name: String,
    pub dlcs: Vec<String>,
}

/// Skins für Panzer (mit Texturen für die Panzerplatten).
#[tauri::command]
pub fn skins(state: tauri::State<AppState>) -> CmdResult<Vec<SkinRow>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let mut v: Vec<SkinRow> = cat
        .skins
        .iter()
        .filter(|(s, _)| s.textures.iter().any(|(loc, _, _)| loc.contains("SquarePlate")))
        .map(|(s, _)| SkinRow { id: s.subtype.clone(), name: s.subtype.replace('_', " "), dlcs: s.dlcs.clone() })
        .collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(v)
}

/// Texturen eines Skins je Materialname: Location → Textur-Kennung für `model_texture` (Farbe + Zusatz).
#[tauri::command]
pub fn skin_textures(state: tauri::State<AppState>, id: String) -> CmdResult<std::collections::HashMap<String, String>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let (skin, origin) = cat.skins.iter().find(|(s, _)| s.subtype == id).ok_or("unbekannter Skin")?;
    let mut cm: std::collections::HashMap<&str, String> = std::collections::HashMap::new();
    let mut add: std::collections::HashMap<&str, String> = std::collections::HashMap::new();
    for (loc, ty, path) in &skin.textures {
        let Some(p) = cat.resolve_asset(path, origin) else { continue };
        match ty.as_str() {
            "ColorMetal" => { cm.insert(loc, p.display().to_string()); }
            "Extensions" => { add.insert(loc, p.display().to_string()); }
            _ => {}
        }
    }
    Ok(cm.into_iter().map(|(loc, c)| (loc.to_string(), format!("{c}\n{}", add.get(loc).cloned().unwrap_or_default()))).collect())
}

/// Platzier-Vorschau einer Radaufhängung: Modell-Schlüssel des Rads und Mitte des Radblocks (Grid-Koordinaten in m,
/// relativ zur Zelle 0 der Aufhängung). Das Rad hat dieselbe Ausrichtung wie die Aufhängung.
#[derive(serde::Serialize)]
pub struct WheelPreview {
    pub key: String,
    pub center: [f64; 3],
}

#[tauri::command]
pub fn wheel_preview(state: tauri::State<AppState>, type_id: String, subtype_id: String, orientation: se_core::blueprint::orient::Orientation) -> CmdResult<Option<WheelPreview>> {
    let cat = state.catalog().ok_or("catalog-not-loaded")?;
    let id = se_core::defs::DefId::new(type_id, subtype_id);
    Ok(se_core::blueprint::edit::wheel_preview(&cat, &id, orientation).map(|(w, center)| WheelPreview { key: format!("{}/{}", w.type_id, w.subtype_id), center }))
}
