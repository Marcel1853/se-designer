//! Installierte Workshop-Mods finden.
//!
//! Im Workshop-Ordner liegen Mods, Blaupausen und Welten gemischt. Ein Mod hat einen `Data/`-Ordner
//! mit `.sbc`-Dateien. Mods mit `Data/Scripts/` enthalten C#-Code, der Werte zur Laufzeit ändern
//! kann. Den simuliert das Programm nicht, solche Mods werden nur gekennzeichnet.

pub mod workshop;

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModInfo {
    pub workshop_id: String,
    pub path: PathBuf,
    /// Hat C#-Skripte (`Data/Scripts`)
    pub has_scripts: bool,
    /// Anzahl `.sbc`-Dateien in `Data/` (alle Unterordner)
    pub sbc_files: usize,
    /// Einige Dateinamen (ohne Endung) als Hinweis, was der Mod enthält
    pub sample_files: Vec<String>,
}

impl ModInfo {
    pub fn data_dir(&self) -> PathBuf {
        self.path.join("Data")
    }
}

/// Listet die Mods in einem Workshop-Ordner, sortiert nach ID.
pub fn list_mods(workshop_dir: &Path) -> Vec<ModInfo> {
    let Ok(entries) = std::fs::read_dir(workshop_dir) else { return Vec::new() };
    let mut mods: Vec<ModInfo> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let path = e.path();
            let data = path.join("Data");
            if !data.is_dir() {
                return None;
            }
            let files = sbc_files(&data);
            if files.is_empty() && !data.join("Scripts").is_dir() {
                return None;
            }
            let sample_files = files
                .iter()
                .filter_map(|f| f.file_stem().map(|s| s.to_string_lossy().into_owned()))
                .take(4)
                .collect();
            Some(ModInfo {
                workshop_id: e.file_name().to_string_lossy().into_owned(),
                has_scripts: data.join("Scripts").is_dir(),
                sbc_files: files.len(),
                sample_files,
                path,
            })
        })
        .collect();
    mods.sort_by(|a, b| natural_id(&a.workshop_id).cmp(&natural_id(&b.workshop_id)));
    mods
}

fn natural_id(s: &str) -> (u64, &str) {
    (s.parse().unwrap_or(u64::MAX), s)
}

/// Alle `.sbc` unter `dir` in allen Unterordnern, sortiert. So sucht auch das Spiel
/// (`MyDefinitionManager.GetDefinitionBuilders`: `*.sbc` mit `MySearchOption.AllDirectories`).
pub fn sbc_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(dir, &mut out);
    out.sort();
    out
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.filter_map(|e| e.ok()) {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("sbc")) {
            out.push(p);
        }
    }
}
