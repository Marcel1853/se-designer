//! Bausteine (Phase 24): selbst entworfene Teile aus einer Auswahl. Ein Baustein ist eine normale SE-Blaupause
//! (`<Ordner>/bp.sbc`, im Spiel ladbar) plus Zusatzdatei `baustein.json` mit Art und Andockpunkten. Eingesetzt wird
//! er über die Zwischenablage (wie Einfügen), angedockt an einem seiner Andockpunkte.

pub mod docks;

pub use docks::Dock;

use crate::blueprint::edit::{Clipboard, EditRules};
use crate::blueprint::orient::Mat3;
use crate::blueprint::save::{safe_name, save};
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::GridSize;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const META_FILE: &str = "baustein.json";

/// Inhalt von `baustein.json`
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleMeta {
    /// Art (eigene Einteilung der Baustein-Leiste, kein Spielwert): cockpit, drive, hull, cargo, power, other
    pub kind: String,
    /// Andockpunkte in Grid-Koordinaten der Baustein-Blaupause (Grid 1)
    #[serde(default)]
    pub docks: Vec<Dock>,
    /// Anzeigename je Sprache (mitgelieferte Beispiele); ohne = Name der Blaupause
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<ModuleNames>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModuleNames {
    pub de: String,
    pub en: String,
}

/// Eintrag der Baustein-Leiste
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleEntry {
    /// Ordnername (eindeutig)
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub kind: String,
    /// Anzeigename je Sprache, falls im Baustein hinterlegt
    pub names: Option<ModuleNames>,
    pub grid_size: GridSize,
    pub blocks: usize,
    /// Größe in Zellen
    pub size: [i32; 3],
    pub docks: usize,
    /// Leermasse (kg, aus den Blockdefinitionen; unbekannte Blöcke zählen 0)
    pub mass_kg: f64,
    /// PCU (Feld `PCU` der Definition, Standard 1)
    pub pcu: u64,
    /// Komponenten zum Bauen (wie in der Bauanleitung)
    pub components: Vec<crate::guide::BomLine>,
}

#[derive(Debug, thiserror::Error)]
pub enum ModuleError {
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Json(#[from] serde_json::Error),
    #[error("Baustein „{0}“ gibt es schon")]
    Exists(String),
    #[error("ungültiger Name: {0}")]
    BadName(String),
    #[error("{0}")]
    Blueprint(String),
}

pub const KINDS: [&str; 6] = ["cockpit", "drive", "hull", "cargo", "power", "other"];

pub fn read_meta(folder: &Path) -> Option<ModuleMeta> {
    serde_json::from_slice(&std::fs::read(folder.join(META_FILE)).ok()?).ok()
}

fn write_meta(folder: &Path, meta: &ModuleMeta) -> Result<(), ModuleError> {
    std::fs::write(folder.join(META_FILE), serde_json::to_vec_pretty(meta)?)?;
    Ok(())
}

/// Alle Blöcke von Grid 1 als Zwischenablage, dazu die Ecke des Quaders in Grid-Koordinaten
fn whole_clip(bp: &Blueprint, cat: &Catalog) -> Result<(Clipboard, [i32; 3]), ModuleError> {
    let g = bp.grids.first().ok_or_else(|| ModuleError::Blueprint("leer".into()))?;
    let idx: Vec<usize> = (0..g.blocks.len()).collect();
    let clip = bp.copy_blocks(cat, 0, &idx).map_err(|e| ModuleError::Blueprint(e.to_string()))?;
    let lo = std::array::from_fn(|k| g.blocks[0].min[k] - clip.items[0].min[k]);
    Ok((clip, lo))
}

/// Auswahl als neuen Baustein `<dir>/<Name>/` speichern; Andockpunkte werden erkannt.
#[allow(clippy::too_many_arguments)]
pub fn save_module(src: &Blueprint, cat: &Catalog, grid: usize, idx: &[usize], dir: &Path, name: &str, kind: &str, identity: (Option<&str>, Option<&str>), backup_root: &Path) -> Result<ModuleEntry, ModuleError> {
    let name = name.trim();
    if name.is_empty() || name != safe_name(name) {
        return Err(ModuleError::BadName(name.to_string()));
    }
    let folder = dir.join(name);
    if folder.exists() {
        return Err(ModuleError::Exists(name.to_string()));
    }
    let clip = src.copy_blocks(cat, grid, idx).map_err(|e| ModuleError::Blueprint(e.to_string()))?;
    let mut bp = Blueprint::new_empty(name, clip.grid_size, identity.0, identity.1);
    let rules = EditRules { owned_dlcs: None, check_mounts: false };
    bp.paste(cat, &rules, 0, &clip, [0, 0, 0], Mat3::IDENTITY).map_err(|e| ModuleError::Blueprint(e.to_string()))?;
    let target = folder.join("bp.sbc");
    save(&mut bp, &target, backup_root).map_err(|e| ModuleError::Blueprint(e.to_string()))?;
    // eingefügt bei Ecke 0 → Zellen der Zwischenablage sind Grid-Koordinaten
    let meta = ModuleMeta { kind: kind.to_string(), docks: docks::detect(&clip), names: None };
    write_meta(&folder, &meta)?;
    Ok(entry(name, &target, &meta, &clip, &bp, cat))
}

fn entry(id: &str, path: &Path, meta: &ModuleMeta, clip: &Clipboard, bp: &Blueprint, cat: &Catalog) -> ModuleEntry {
    let blocks = bp.grids.first().map(|g| g.blocks.as_slice()).unwrap_or_default();
    let (mut mass_kg, mut pcu) = (0.0, 0);
    for b in blocks {
        match cat.blocks.get(&b.def_id()) {
            Some((def, _)) => {
                mass_kg += cat.block_mass_kg(def).unwrap_or(0.0);
                pcu += def.fields.get("PCU").and_then(|v| v.trim().parse::<f64>().ok()).map_or(1, |v| v.max(0.0) as u64);
            }
            None => pcu += 1,
        }
    }
    let components = crate::guide::bill(blocks, cat, &crate::guide::BomInput::default()).components;
    ModuleEntry {
        id: id.to_string(), name: id.to_string(), path: path.to_path_buf(), kind: meta.kind.clone(), names: meta.names.clone(), grid_size: clip.grid_size,
        blocks: clip.items.len(), size: clip.size, docks: meta.docks.len(), mass_kg, pcu, components,
    }
}

/// Alle Bausteine im Ordner (unlesbare werden übersprungen), nach Name sortiert
pub fn list(dir: &Path, cat: &Catalog) -> Vec<ModuleEntry> {
    let mut out: Vec<ModuleEntry> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let folder = e.path();
            let meta = read_meta(&folder)?;
            let path = folder.join("bp.sbc");
            let bp = Blueprint::load(&path).ok()?;
            let (clip, _) = whole_clip(&bp, cat).ok()?;
            let id = folder.file_name()?.to_string_lossy().into_owned();
            let mut en = entry(&id, &path, &meta, &clip, &bp, cat);
            en.name = bp.name.clone();
            Some(en)
        })
        .collect();
    out.sort_by_key(|e| e.name.to_lowercase());
    out
}

/// Baustein als Zwischenablage laden; Andockpunkte relativ zur Ecke der Zwischenablage
pub fn load(folder: &Path, cat: &Catalog) -> Result<(Clipboard, Vec<Dock>), ModuleError> {
    let meta = read_meta(folder).ok_or_else(|| ModuleError::Blueprint(META_FILE.into()))?;
    let bp = Blueprint::load(&folder.join("bp.sbc")).map_err(|e| ModuleError::Blueprint(e.to_string()))?;
    let (clip, lo) = whole_clip(&bp, cat)?;
    let docks = meta.docks.iter().map(|d| Dock { cell: std::array::from_fn(|k| d.cell[k] - lo[k]), dir: d.dir }).collect();
    Ok((clip, docks))
}

/// Andockpunkt eines Bausteins setzen/entfernen; gibt die neue Liste zurück
pub fn toggle_dock(folder: &Path, dock: Dock) -> Result<Vec<Dock>, ModuleError> {
    if !docks::is_axis_unit(dock.dir) {
        return Err(ModuleError::Blueprint("Richtung".into()));
    }
    let mut meta = read_meta(folder).ok_or_else(|| ModuleError::Blueprint(META_FILE.into()))?;
    docks::toggle(&mut meta.docks, dock);
    write_meta(folder, &meta)?;
    Ok(meta.docks)
}

/// Andockpunkte neu erkennen (nach Änderungen am Baustein)
pub fn redetect(folder: &Path, cat: &Catalog) -> Result<Vec<Dock>, ModuleError> {
    let mut meta = read_meta(folder).ok_or_else(|| ModuleError::Blueprint(META_FILE.into()))?;
    let bp = Blueprint::load(&folder.join("bp.sbc")).map_err(|e| ModuleError::Blueprint(e.to_string()))?;
    let (clip, lo) = whole_clip(&bp, cat)?;
    meta.docks = docks::detect(&clip).into_iter().map(|d| Dock { cell: std::array::from_fn(|k| d.cell[k] + lo[k]), dir: d.dir }).collect();
    write_meta(folder, &meta)?;
    Ok(meta.docks)
}

/// Anzeigenamen je Sprache setzen (None = entfernen)
pub fn set_names(folder: &Path, names: Option<ModuleNames>) -> Result<(), ModuleError> {
    let mut meta = read_meta(folder).ok_or_else(|| ModuleError::Blueprint(META_FILE.into()))?;
    meta.names = names;
    write_meta(folder, &meta)
}

/// Art ändern
pub fn set_kind(folder: &Path, kind: &str) -> Result<(), ModuleError> {
    let mut meta = read_meta(folder).ok_or_else(|| ModuleError::Blueprint(META_FILE.into()))?;
    meta.kind = kind.to_string();
    write_meta(folder, &meta)
}

/// Baustein löschen (nur ein Ordner mit `baustein.json` direkt im Baustein-Ordner)
pub fn delete(dir: &Path, id: &str) -> Result<(), ModuleError> {
    let folder = dir.join(id);
    if id.is_empty() || id != safe_name(id) || id.contains("..") || folder.parent() != Some(dir) || !folder.join(META_FILE).is_file() {
        return Err(ModuleError::BadName(id.to_string()));
    }
    std::fs::remove_dir_all(folder)?;
    Ok(())
}
