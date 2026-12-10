//! Speichern: vorher ein Backup, danach die Cache-Datei des Spiels löschen.
//!
//! Neben `bp.sbc` legt das Spiel eine schnell ladbare Kopie an (bei Marcel `bp.sbcB5`, laut Prompt auch
//! `bp.sbcPB`). Bliebe sie liegen, könnte das Spiel den alten Stand laden.

use super::model::Blueprint;
use serde::Serialize;
use std::path::{Path, PathBuf};

pub const CACHE_FILES: [&str; 2] = ["bp.sbcB5", "bp.sbcPB"];

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SaveReport {
    pub path: PathBuf,
    pub backup: Option<PathBuf>,
    pub deleted_caches: Vec<PathBuf>,
    pub bytes: usize,
    /// lose Teile ohne Montagepunkt-Verbindung (füllt die App nach dem Speichern, Phase 46)
    pub loose_parts: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("Schreiben fehlgeschlagen: {0}")]
    Io(#[from] std::io::Error),
    #[error("Blaupause „{0}“ gibt es schon")]
    Exists(String),
    #[error("ungültiger Name: {0}")]
    BadName(String),
}

/// Schreibt die Blaupause nach `target` (eine `bp.sbc`). Gibt es die Datei schon, wird sie zuerst nach
/// `backup_root/<Ordnername>/<Zeitstempel>/` kopiert.
pub fn save(bp: &mut Blueprint, target: &Path, backup_root: &Path) -> Result<SaveReport, SaveError> {
    let bytes = bp.doc.to_bytes();
    let mut report = SaveReport { path: target.to_path_buf(), bytes: bytes.len(), ..Default::default() };
    let folder = target.parent().ok_or_else(|| SaveError::BadName(target.display().to_string()))?;
    if target.exists() {
        let name = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "blaupause".into());
        let dir = backup_root.join(safe_name(&name)).join(timestamp());
        std::fs::create_dir_all(&dir)?;
        let backup = dir.join("bp.sbc");
        std::fs::copy(target, &backup)?;
        report.backup = Some(backup);
    }
    std::fs::create_dir_all(folder)?;
    // Erst in eine Nachbardatei schreiben, dann umbenennen: Die alte Datei bleibt bei Fehlern heil
    let tmp = folder.join(".bp.sbc.se-designer.tmp");
    std::fs::write(&tmp, &bytes)?;
    std::fs::rename(&tmp, target)?;
    for cache in CACHE_FILES {
        let p = folder.join(cache);
        if p.exists() {
            std::fs::remove_file(&p)?;
            report.deleted_caches.push(p);
        }
    }
    bp.history.dirty = false;
    Ok(report)
}

/// Speichert als neue lokale Blaupause `<local_dir>/<name>/bp.sbc` und passt `<Id Subtype>` an.
/// Ein vorhandenes `thumb.png` wird mitkopiert.
pub fn save_as(bp: &mut Blueprint, local_dir: &Path, name: &str, backup_root: &Path) -> Result<SaveReport, SaveError> {
    let name = name.trim();
    if name.is_empty() || name != safe_name(name) {
        return Err(SaveError::BadName(name.to_string()));
    }
    let folder = local_dir.join(name);
    if folder.exists() {
        return Err(SaveError::Exists(name.to_string()));
    }
    if let Some(id) = bp.ship_mut().and_then(|s| s.child_mut("Id")) {
        id.set_attr("Subtype", name);
    }
    bp.name = name.to_string();
    let target = folder.join("bp.sbc");
    let old_thumb = bp.path.as_ref().and_then(|p| p.parent()).map(|d| d.join("thumb.png"));
    let report = save(bp, &target, backup_root)?;
    if let Some(thumb) = old_thumb.filter(|t| t.is_file()) {
        std::fs::copy(thumb, folder.join("thumb.png"))?;
    }
    bp.path = Some(target);
    Ok(report)
}

/// Zeichen, die in Ordnernamen unter Windows oder Linux Ärger machen, durch `_` ersetzen.
pub fn safe_name(name: &str) -> String {
    name.chars()
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '_' } else { c })
        .collect::<String>()
        .trim_end_matches(['.', ' '])
        .to_string()
}

/// `JJJJ-MM-TT_HH-MM-SS` (UTC) ohne Zusatz-Crate.
pub fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as i64;
    format_utc(secs)
}

fn format_utc(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Tage seit 1970 → Datum (Algorithmus von Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}_{:02}-{:02}-{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeitstempel() {
        assert_eq!(format_utc(0), "1970-01-01_00-00-00");
        assert_eq!(format_utc(1_795_766_096), "2026-11-27_07-54-56");
    }

    #[test]
    fn sichere_namen() {
        assert_eq!(safe_name("Mein Schiff: Mk2?"), "Mein Schiff_ Mk2_");
        assert_eq!(safe_name("ok."), "ok");
    }
}
