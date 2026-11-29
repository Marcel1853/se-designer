//! Spielstände: Mod-Namen und Mod-Listen aus `Saves/<SteamID>/<Welt>/Sandbox.sbc`.
//!
//! Workshop-Mods tragen ihren Namen nicht selbst. Das Spiel speichert ihn aber in jeder Welt als
//! `<ModItem FriendlyName="…"><PublishedFileId>…</PublishedFileId></ModItem>`. Die Reihenfolge dort ist
//! die Ladereihenfolge: Das Spiel lädt erst sich selbst, dann die Mods in dieser Reihenfolge, spätere
//! überschreiben frühere (Spielcode: `MyDefinitionManager.LoadData` → `MergeDefinitions` → `OverrideBy`).

use crate::xml::{self, read_text_file};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorldMod {
    pub workshop_id: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldInfo {
    pub name: String,
    pub path: PathBuf,
    /// Sekunden seit 1970 (letzte Änderung von Sandbox.sbc), zum Sortieren
    pub modified: u64,
    /// Mods in Ladereihenfolge
    pub mods: Vec<WorldMod>,
}

/// `…/SpaceEngineers/Blueprints` → `…/SpaceEngineers/Saves`
pub fn saves_dir_for_blueprints(blueprints: &Path) -> Option<PathBuf> {
    let saves = blueprints.parent()?.join("Saves");
    saves.is_dir().then_some(saves)
}

/// Alle Welten unter einem Saves-Ordner, neueste zuerst.
pub fn list_worlds(saves_dir: &Path) -> Vec<WorldInfo> {
    let mut worlds = Vec::new();
    for profile in read_dirs(saves_dir) {
        for world in read_dirs(&profile) {
            let file = world.join("Sandbox.sbc");
            if !file.is_file() {
                continue;
            }
            let Ok(text) = read_text_file(&file) else { continue };
            let folder = world.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            worlds.push(WorldInfo {
                name: session_name(&text).unwrap_or(folder),
                modified: modified_secs(&file),
                mods: parse_mods(&text),
                path: world,
            });
        }
    }
    worlds.sort_by_key(|w| std::cmp::Reverse(w.modified));
    worlds
}

/// Workshop-ID → Name, gesammelt aus allen Welten (neuere Welten haben Vorrang).
pub fn mod_names(worlds: &[WorldInfo]) -> BTreeMap<String, String> {
    let mut names = BTreeMap::new();
    for w in worlds.iter().rev() {
        for m in &w.mods {
            if let Some(n) = &m.name {
                names.insert(m.workshop_id.clone(), n.clone());
            }
        }
    }
    names
}

fn read_dirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    v.sort();
    v
}

fn modified_secs(p: &Path) -> u64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let s = text.find(start)?;
    let e = text[s..].find(end)? + s + end.len();
    Some(&text[s..e])
}

fn session_name(text: &str) -> Option<String> {
    let part = between(text, "<SessionName>", "</SessionName>")?;
    let el = xml::parse(part).ok()?;
    Some(el.text()).filter(|s| !s.is_empty())
}

/// Liest nur den `<Mods>`-Abschnitt (Sandbox.sbc kann groß sein).
pub fn parse_mods(text: &str) -> Vec<WorldMod> {
    let Some(part) = between(text, "<Mods>", "</Mods>") else { return Vec::new() };
    let Ok(root) = xml::parse(part) else { return Vec::new() };
    root.children_named("ModItem")
        .filter_map(|m| {
            let id = m.child_text("PublishedFileId").filter(|id| id != "0").or_else(|| {
                m.child_text("Name").map(|n| n.trim_end_matches(".sbm").to_string())
            })?;
            Some(WorldMod {
                workshop_id: id,
                name: m.attr("FriendlyName").map(str::to_string).filter(|n| !n.is_empty()),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mods_und_name_aus_sandbox() {
        let text = r#"<MyObjectBuilder_Checkpoint><SessionName>Sternsystem</SessionName>
          <Mods>
            <ModItem FriendlyName="Autofill Bottles"><Name>2308085590.sbm</Name><PublishedFileId>2308085590</PublishedFileId></ModItem>
            <ModItem FriendlyName="Lokal"><Name>MeinMod</Name><PublishedFileId>0</PublishedFileId></ModItem>
          </Mods></MyObjectBuilder_Checkpoint>"#;
        assert_eq!(session_name(text).as_deref(), Some("Sternsystem"));
        let mods = parse_mods(text);
        assert_eq!(mods[0], WorldMod { workshop_id: "2308085590".into(), name: Some("Autofill Bottles".into()) });
        assert_eq!(mods[1].workshop_id, "MeinMod");
    }
}
