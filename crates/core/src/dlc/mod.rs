//! DLCs: welche es gibt und welche der Spieler vermutlich besitzt.
//!
//! Den Besitz kennt nur Steam (Lizenzen liegen verschlüsselt vor). Es gibt keinen sicheren Weg, ihn
//! offline zu lesen. Daher legt der Spieler „Meine DLCs“ in den Einstellungen fest. Als Vorschlag dienen:
//! - `steamapps/appmanifest_244850.acf` → `InstalledDepots` mit `dlcappid` (nur DLCs mit eigenem Download,
//!   bei Marcel Deluxe, Frostbite, Signal),
//! - `<DLC>`-Einträge in den eigenen lokalen Blaupausen (wer sie gebaut hat, besitzt die DLCs).

use crate::defs::DlcDef;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Woher ein vorgeschlagenes DLC stammt.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Evidence {
    /// Eigener Download laut Steam-Manifest
    SteamDepot,
    /// In einer eigenen Blaupause benutzt
    Blueprint { name: String },
}

/// DLC-Name → Belege.
pub type Suggestion = BTreeMap<String, Vec<Evidence>>;

/// AppIds aus `InstalledDepots` → `dlcappid` im Steam-Manifest.
pub fn installed_dlc_app_ids(manifest: &str) -> Vec<u64> {
    manifest
        .lines()
        .filter_map(|l| {
            let mut parts = l.split('"').filter(|s| !s.trim().is_empty());
            if parts.next()? != "dlcappid" {
                return None;
            }
            parts.next()?.parse().ok()
        })
        .collect()
}

/// Vorschlag aus Steam-Manifesten (je Bibliothek) und lokalen Blaupausen.
pub fn suggest(dlcs: &[DlcDef], libraries: &[PathBuf], blueprint_dirs: &[PathBuf]) -> Suggestion {
    let mut out: Suggestion = BTreeMap::new();
    for lib in libraries {
        let Ok(text) = std::fs::read_to_string(lib.join("steamapps/appmanifest_244850.acf")) else { continue };
        for app in installed_dlc_app_ids(&text) {
            if let Some(d) = dlcs.iter().find(|d| d.app_id == Some(app)) {
                out.entry(d.id.clone()).or_default().push(Evidence::SteamDepot);
            }
        }
    }
    for dir in blueprint_dirs {
        for e in crate::blueprint::list::list_local(dir) {
            for dlc in dlcs_in_blueprint_head(&e.path) {
                if dlcs.iter().any(|d| d.id == dlc) {
                    out.entry(dlc).or_default().push(Evidence::Blueprint { name: e.name.clone() });
                }
            }
        }
    }
    out
}

/// `<DLC>`-Einträge aus dem Kopf einer `bp.sbc` (stehen vor den Grids).
fn dlcs_in_blueprint_head(bp: &Path) -> Vec<String> {
    let mut buf = vec![0u8; 16 * 1024];
    let Ok(n) = std::fs::File::open(bp).and_then(|mut f| f.read(&mut buf)) else { return Vec::new() };
    let head = crate::xml::text_decode(&buf[..n]);
    let head = head.split("<CubeGrids>").next().unwrap_or("");
    head.split("<DLC>")
        .skip(1)
        .filter_map(|s| s.split("</DLC>").next())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_dlcappid() {
        let acf = "\"InstalledDepots\"\n{\n\t\"244851\"\n\t{\n\t\t\"manifest\"\t\t\"1\"\n\t}\n\t\"573160\"\n\t{\n\t\t\"dlcappid\"\t\t\"573160\"\n\t}\n}";
        assert_eq!(installed_dlc_app_ids(acf), [573160]);
    }
}
