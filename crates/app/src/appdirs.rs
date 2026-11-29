//! Ordner, die SE Designer selbst anlegt (0.21) – alle unter der App-Kennung, damit sie sich vollständig entfernen
//! lassen: Einstellungen (`config_dir`), Sicherungen und Daten der Oberfläche (`data_dir`, unter Linux legt WebKitGTK
//! dort auch localStorage ab), Zwischenspeicher (`cache_dir`), unter Windows zusätzlich `%LOCALAPPDATA%` (WebView2).
//! Der Windows-Deinstaller (NSIS, Häkchen „App-Daten löschen“) entfernt `%APPDATA%\<Kennung>` und
//! `%LOCALAPPDATA%\<Kennung>`; unter Linux gibt es dafür „SE Designer vollständig entfernen“ in den Einstellungen.
//! Blaupausen des Nutzers liegen nie in diesen Ordnern und werden nicht angefasst.

use serde::Serialize;
use std::path::{Path, PathBuf};

/// App-Kennung aus `tauri.conf.json`
pub const ID: &str = "de.marcel.sedesigner";
/// Ordnername bis 0.20 (wird beim Start übernommen)
const OLD: &str = "se-designer";

pub fn config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join(ID))
}

pub fn data_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join(ID))
}

pub fn backup_root() -> PathBuf {
    data_dir().unwrap_or_else(|| std::env::temp_dir().join(ID)).join("backups")
}

/// Alte Ordner (`…/se-designer`) in die neuen verschieben, falls diese noch fehlen
pub fn migrate() {
    for (base, sub) in [(dirs::config_dir(), "settings.json"), (dirs::data_dir(), "backups")] {
        let Some(base) = base else { continue };
        let (old, new) = (base.join(OLD).join(sub), base.join(ID).join(sub));
        if old.exists() && !new.exists() {
            let _ = std::fs::create_dir_all(base.join(ID));
            if std::fs::rename(&old, &new).is_ok() {
                let _ = std::fs::remove_dir(base.join(OLD)); // nur wenn leer
            }
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDir {
    pub path: String,
    pub bytes: u64,
}

/// Alle vorhandenen Ordner von SE Designer (neue und alte Namen)
pub fn all() -> Vec<PathBuf> {
    let bases = [dirs::config_dir(), dirs::data_dir(), dirs::cache_dir(), dirs::data_local_dir()];
    let mut out: Vec<PathBuf> = Vec::new();
    for b in bases.into_iter().flatten() {
        for name in [ID, OLD] {
            let p = b.join(name);
            if p.is_dir() && !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

fn size(p: &Path) -> u64 {
    std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| match e.file_type() {
        Ok(t) if t.is_dir() => size(&e.path()),
        _ => e.metadata().map(|m| m.len()).unwrap_or(0),
    }).sum()
}

pub fn listing() -> Vec<AppDir> {
    all().into_iter().map(|p| AppDir { bytes: size(&p), path: p.display().to_string() }).collect()
}

/// Nur Ordner mit unserem Namen direkt unter einem der Basisordner (Sicherung gegen falsches Löschen)
pub fn is_ours(p: &Path) -> bool {
    p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n == ID || n == OLD)
        && p.parent().is_some_and(|parent| [dirs::config_dir(), dirs::data_dir(), dirs::cache_dir(), dirs::data_local_dir()].into_iter().flatten().any(|b| b == parent))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gelöscht werden darf nur ein Ordner mit unserem Namen direkt unter einem Basisordner
    #[test]
    fn nur_eigene_ordner() {
        let Some(cfg) = dirs::config_dir() else { return };
        assert!(is_ours(&cfg.join(ID)));
        assert!(is_ours(&cfg.join(OLD)));
        assert!(!is_ours(&cfg));
        assert!(!is_ours(&cfg.join("anderes-programm")));
        assert!(!is_ours(&cfg.join(ID).join("backups")));
        assert!(!is_ours(Path::new("/tmp").join(ID).as_path()));
        if let Some(home) = dirs::home_dir() {
            assert!(!is_ours(&home));
        }
    }
}
