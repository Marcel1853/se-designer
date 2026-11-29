//! Findet Spiel-, Workshop- und Blaupausenordner.
//!
//! Linux: Steam unter `~/.local/share/Steam`, `~/.steam/steam` oder Flatpak, weitere Bibliotheken aus
//! `steamapps/libraryfolders.vdf`. Blaupausen liegen im Proton-Präfix (compatdata/244850).
//! Windows: Steam unter `Program Files (x86)`, Blaupausen unter `%AppData%\SpaceEngineers\Blueprints`.
//! Windows ist eingebaut, aber ungetestet.

use serde::Serialize;
use std::path::{Path, PathBuf};

pub const APP_ID: &str = "244850";

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DetectedPaths {
    /// `…/SpaceEngineers/Content/Data`
    pub game_data: Option<PathBuf>,
    /// `…/steamapps/workshop/content/244850` (eine pro Bibliothek)
    pub workshop: Vec<PathBuf>,
    /// Blaupausenordner (enthält `local/`)
    pub blueprints: Vec<PathBuf>,
    /// Gefundene Steam-Bibliotheken
    pub libraries: Vec<PathBuf>,
}

/// Mögliche Steam-Hauptordner auf diesem System.
pub fn steam_roots() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(home) = dirs::home_dir() {
        v.push(home.join(".local/share/Steam"));
        v.push(home.join(".steam/steam"));
        v.push(home.join(".steam/root"));
        v.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
    }
    if cfg!(windows) {
        for var in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Ok(p) = std::env::var(var) {
                v.push(PathBuf::from(p).join("Steam"));
            }
        }
    }
    v
}

/// Liest die `"path"`-Einträge aus `libraryfolders.vdf`.
pub fn parse_library_folders(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|line| {
            let mut parts = line.split('"').filter(|s| !s.trim().is_empty());
            let key = parts.next()?;
            if !key.eq_ignore_ascii_case("path") {
                return None;
            }
            let value = parts.next()?;
            Some(PathBuf::from(value.replace("\\\\", "\\")))
        })
        .collect()
}

/// Alle Steam-Bibliotheken (Hauptordner + libraryfolders.vdf), ohne Doppelte.
pub fn steam_libraries(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut libs: Vec<PathBuf> = Vec::new();
    let mut add = |p: PathBuf| {
        if p.join("steamapps").is_dir() {
            let canon = p.canonicalize().unwrap_or(p);
            if !libs.contains(&canon) {
                libs.push(canon);
            }
        }
    };
    for root in roots {
        add(root.clone());
        let vdf = root.join("steamapps/libraryfolders.vdf");
        if let Ok(text) = std::fs::read_to_string(&vdf) {
            for p in parse_library_folders(&text) {
                add(p);
            }
        }
    }
    libs
}

pub fn game_data_in(library: &Path) -> PathBuf {
    library.join("steamapps/common/SpaceEngineers/Content/Data")
}

pub fn workshop_in(library: &Path) -> PathBuf {
    library.join("steamapps/workshop/content").join(APP_ID)
}

/// Blaupausen im Proton-Präfix (Linux).
pub fn proton_blueprints_in(library: &Path) -> PathBuf {
    library
        .join("steamapps/compatdata")
        .join(APP_ID)
        .join("pfx/drive_c/users/steamuser/AppData/Roaming/SpaceEngineers/Blueprints")
}

/// Blaupausen unter Windows (`%AppData%`).
pub fn windows_blueprints(appdata: &Path) -> PathBuf {
    appdata.join("SpaceEngineers").join("Blueprints")
}

/// Sucht alles automatisch.
pub fn detect() -> DetectedPaths {
    detect_in(&steam_libraries(&steam_roots()), windows_appdata().as_deref())
}

fn windows_appdata() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        None
    }
}

/// Wie [`detect`], aber mit vorgegebenen Bibliotheken (für Tests).
pub fn detect_in(libraries: &[PathBuf], appdata: Option<&Path>) -> DetectedPaths {
    let mut d = DetectedPaths { libraries: libraries.to_vec(), ..Default::default() };
    for lib in libraries {
        let game = game_data_in(lib);
        if d.game_data.is_none() && game.join("CubeBlocks").is_dir() {
            d.game_data = Some(game);
        }
        let ws = workshop_in(lib);
        if ws.is_dir() {
            d.workshop.push(ws);
        }
        let bp = proton_blueprints_in(lib);
        if bp.is_dir() {
            d.blueprints.push(bp);
        }
    }
    if let Some(appdata) = appdata {
        let bp = windows_blueprints(appdata);
        if bp.is_dir() {
            d.blueprints.push(bp);
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libraryfolders_lesen() {
        let vdf = r#""libraryfolders"
{
	"0"
	{
		"path"		"/home/x/.local/share/Steam"
		"label"		""
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
	}
}"#;
        let p = parse_library_folders(vdf);
        assert_eq!(p, vec![PathBuf::from("/home/x/.local/share/Steam"), PathBuf::from("D:\\SteamLibrary")]);
    }

    #[test]
    fn pfade_zusammensetzen() {
        let lib = Path::new("/lib");
        assert_eq!(game_data_in(lib), PathBuf::from("/lib/steamapps/common/SpaceEngineers/Content/Data"));
        assert_eq!(workshop_in(lib), PathBuf::from("/lib/steamapps/workshop/content/244850"));
        assert!(proton_blueprints_in(lib)
            .ends_with("compatdata/244850/pfx/drive_c/users/steamuser/AppData/Roaming/SpaceEngineers/Blueprints"));
        assert!(windows_blueprints(Path::new("C:/Users/x/AppData/Roaming"))
            .ends_with("SpaceEngineers/Blueprints"));
    }

    #[test]
    fn erkennung_in_nachgebauter_bibliothek() {
        let tmp = std::env::temp_dir().join(format!("se-paths-{}", std::process::id()));
        let lib = tmp.join("lib");
        std::fs::create_dir_all(game_data_in(&lib).join("CubeBlocks")).unwrap();
        std::fs::create_dir_all(workshop_in(&lib)).unwrap();
        std::fs::create_dir_all(proton_blueprints_in(&lib).join("local")).unwrap();
        let appdata = tmp.join("appdata");
        std::fs::create_dir_all(windows_blueprints(&appdata)).unwrap();
        let d = detect_in(std::slice::from_ref(&lib), Some(&appdata));
        assert_eq!(d.game_data, Some(game_data_in(&lib)));
        assert_eq!(d.workshop.len(), 1);
        assert_eq!(d.blueprints.len(), 2);
        std::fs::remove_dir_all(&tmp).ok();
    }
}
