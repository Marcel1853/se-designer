//! Vorschaubild der Blaupause (0.23): `thumb.png` neben `bp.sbc`, wie das Spiel es anlegt. Die Oberfläche liefert
//! ein fertiges PNG (aus einer Bilddatei oder der 3D-Ansicht umgerechnet); es wird beim nächsten Speichern geschrieben.
//! Ein vorhandenes Bild kommt vorher in den Sicherungsordner des Speicherns.

use super::{err, AppState, CmdResult};
use base64::Engine;
use std::path::Path;

const PNG_SIG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
/// Größte Bilddatei, die die Oberfläche zum Umrechnen lesen darf
const MAX_IMAGE: u64 = 25 * 1024 * 1024;

/// Neues Vorschaubild merken (PNG-Bytes); `None` verwirft ein gemerktes
#[tauri::command]
pub fn set_thumbnail(state: tauri::State<AppState>, png: Option<Vec<u8>>) -> CmdResult<()> {
    if let Some(p) = &png {
        if !p.starts_with(&PNG_SIG) || p.len() > 8 * 1024 * 1024 {
            return Err("bad-image".into());
        }
    }
    let changed = png.is_some();
    *state.pending_thumb.lock().unwrap() = png;
    // als ungespeicherte Änderung zählen (Nachfrage beim Verwerfen)
    if changed {
        if let Some(bp) = state.blueprint.lock().unwrap().as_mut() {
            bp.history.dirty = true;
        }
    }
    Ok(())
}

/// Bilddatei als Data-URL (nur übliche Bildformate), damit die Oberfläche sie umrechnen kann
#[tauri::command]
pub fn read_image(path: String) -> CmdResult<String> {
    let p = Path::new(&path);
    let ext = p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "gif" => "image/gif",
        _ => return Err("bad-image".into()),
    };
    if std::fs::metadata(p).map_err(err)?.len() > MAX_IMAGE {
        return Err("bad-image".into());
    }
    let bytes = std::fs::read(p).map_err(err)?;
    Ok(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// Nach dem Speichern: gemerktes Bild als `thumb.png` in den Ordner der Blaupause schreiben
pub fn write_pending(state: &AppState, bp_path: &Path, backup: Option<&Path>) -> CmdResult<()> {
    let Some(png) = state.pending_thumb.lock().unwrap().take() else { return Ok(()) };
    let folder = bp_path.parent().ok_or("no-path")?;
    let target = folder.join("thumb.png");
    if target.is_file() {
        if let Some(dir) = backup.and_then(|b| b.parent()) {
            std::fs::copy(&target, dir.join("thumb.png")).map_err(err)?;
        }
    }
    std::fs::write(&target, png).map_err(err)
}
