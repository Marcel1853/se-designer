//! Einstellungen und Spieldaten wie in der App: dieselbe `settings.json` (Spielordner, Mods, Blaupausenordner,
//! „Meine DLCs“, freies Platzieren). Testmodus (`SE_TEST_DIR`): Einstellungen, Blaupausen und Sicherungen nur im
//! Testordner – dann wird nie in den echten Blaupausenordner geschrieben.

use se_core::blueprint::edit::EditRules;
use se_core::catalog::{self, Catalog};
use se_core::mods::list_mods;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// App-Kennung (wie `crates/app/src/appdirs.rs`)
const ID: &str = "de.marcel.sedesigner";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Settings {
    game_data_dir: Option<PathBuf>,
    workshop_dirs: Option<Vec<PathBuf>>,
    blueprint_dirs: Option<Vec<PathBuf>>,
    mod_order: Vec<String>,
    owned_dlcs: Option<Vec<String>>,
    free_placement: bool,
}

/// Regeln und Ordner für die Werkzeuge. Die App füllt das aus ihren Einstellungen, `--mcp` liest `settings.json`.
#[derive(Debug, Clone, Default)]
pub struct Config {
    pub owned_dlcs: Option<Vec<String>>,
    pub check_mounts: bool,
    pub game_data: Option<PathBuf>,
    pub workshop: Vec<PathBuf>,
    /// Aktive Mods in Ladereihenfolge (nur für das Laden des Katalogs ohne App)
    pub mod_order: Vec<String>,
    /// Blaupausenordner (mit `local/`)
    pub blueprints: Vec<PathBuf>,
    /// Weitere beschreibbare Ordner (App: Bausteine)
    pub extra_writable: Vec<PathBuf>,
    pub backups: PathBuf,
    /// Baustein-Ordner (wie die Baustein-Leiste der App)
    pub modules_dir: Option<PathBuf>,
}

fn test_dir() -> Option<PathBuf> {
    std::env::var_os("SE_TEST_DIR").map(PathBuf::from).filter(|p| p.is_dir())
}

impl Config {
    pub fn load() -> Self {
        let test = test_dir();
        let file = match &test {
            Some(t) => Some(t.join("settings.json")),
            None => dirs::config_dir().map(|d| d.join(ID).join("settings.json")),
        };
        let settings: Settings = file.and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let detected = se_core::paths::detect();
        let mut blueprints = settings.blueprint_dirs.clone().unwrap_or(detected.blueprints);
        if let Some(t) = &test {
            // im Testmodus nie in den echten Blaupausenordner
            if settings.blueprint_dirs.is_none() {
                blueprints = vec![t.join("blueprints")];
            }
        }
        let modules_dir = match &test {
            Some(t) => Some(t.join("bausteine")),
            None => dirs::data_dir().map(|d| d.join(ID).join("bausteine")),
        };
        let backups = match &test {
            Some(t) => t.join("backups"),
            None => dirs::data_dir().unwrap_or_else(std::env::temp_dir).join(ID).join("backups"),
        };
        Self {
            game_data: settings.game_data_dir.clone().or(detected.game_data),
            workshop: settings.workshop_dirs.clone().unwrap_or(detected.workshop),
            mod_order: settings.mod_order,
            owned_dlcs: settings.owned_dlcs,
            check_mounts: !settings.free_placement,
            blueprints,
            extra_writable: modules_dir.iter().cloned().collect(),
            modules_dir,
            backups,
        }
    }

    /// Spieldaten und aktive Mods (Reihenfolge wie in der App)
    pub fn load_catalog(&self) -> Result<Arc<Catalog>, String> {
        let game = self.game_data.as_ref().ok_or("Space Engineers game data not found (set the game folder in SE Designer settings)")?;
        let installed: Vec<_> = self.workshop.iter().flat_map(|w| list_mods(w)).collect();
        let active: Vec<_> = self.mod_order.iter().filter_map(|id| installed.iter().find(|m| &m.workshop_id == id).cloned()).collect();
        Ok(Arc::new(catalog::load(game, &active)))
    }

    pub fn rules(&self) -> EditRules {
        EditRules { owned_dlcs: self.owned_dlcs.clone(), check_mounts: self.check_mounts }
    }

    /// Nur Blaupausen unter `<Blaupausen>/local` werden überschrieben (Workshop-Ordner überschreibt Steam)
    pub fn is_local(&self, path: &Path) -> bool {
        self.blueprints.iter().any(|b| path.starts_with(b.join("local"))) || self.extra_writable.iter().any(|d| path.starts_with(d))
    }

    pub fn local_dir(&self) -> Option<PathBuf> {
        self.blueprints.first().map(|b| b.join("local"))
    }
}
