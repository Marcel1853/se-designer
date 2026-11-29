//! Blaupausen auflisten: lokale (`Blueprints/local/<Name>/bp.sbc`) und abonnierte Workshop-Blaupausen
//! (`workshop/content/244850/<ID>/bp.sbc` – liegen zwischen Mods und Welten und werden am `bp.sbc` erkannt).

use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum BlueprintSource {
    Local,
    Workshop { workshop_id: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlueprintEntry {
    pub name: String,
    /// Pfad der `bp.sbc`
    pub path: PathBuf,
    pub source: BlueprintSource,
    pub modified: u64,
    pub size_bytes: u64,
    pub thumb: Option<PathBuf>,
}

/// Lokale Blaupausen unter `<Blueprints>/local`.
pub fn list_local(blueprints_dir: &Path) -> Vec<BlueprintEntry> {
    entries_in(&blueprints_dir.join("local"), |_| BlueprintSource::Local)
}

/// Workshop-Blaupausen in einem Workshop-Ordner.
pub fn list_workshop(workshop_dir: &Path) -> Vec<BlueprintEntry> {
    entries_in(workshop_dir, |folder| BlueprintSource::Workshop { workshop_id: folder.to_string() })
}

fn entries_in(dir: &Path, source: impl Fn(&str) -> BlueprintSource) -> Vec<BlueprintEntry> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<BlueprintEntry> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let folder = e.path();
            let bp = folder.join("bp.sbc");
            let meta = std::fs::metadata(&bp).ok()?;
            let folder_name = e.file_name().to_string_lossy().into_owned();
            let thumb = folder.join("thumb.png");
            Some(BlueprintEntry {
                name: read_name(&bp).unwrap_or_else(|| folder_name.clone()),
                source: source(&folder_name),
                modified: meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_secs()),
                size_bytes: meta.len(),
                thumb: thumb.is_file().then_some(thumb),
                path: bp,
            })
        })
        .collect();
    out.sort_by_key(|e| e.name.to_lowercase());
    out
}

/// Name aus `<Id … Subtype="…">` in den ersten Kilobytes, ohne die ganze Datei zu lesen.
fn read_name(bp: &Path) -> Option<String> {
    let mut buf = vec![0u8; 8192];
    let n = std::fs::File::open(bp).ok()?.read(&mut buf).ok()?;
    let head = crate::xml::text_decode(&buf[..n]);
    let id = head.find("<Id ")?;
    let rest = &head[id..];
    let s = rest.find("Subtype=\"")? + "Subtype=\"".len();
    let e = rest[s..].find('"')? + s;
    let raw = &rest[s..e];
    let name = quick_xml::escape::unescape(raw).map(|c| c.into_owned()).unwrap_or_else(|_| raw.to_string());
    (!name.is_empty()).then_some(name)
}
