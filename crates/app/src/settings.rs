//! Einstellungen: Sprache, Pfade (automatisch erkannt, manuell überschreibbar), Mod-Reihenfolge.
//! Gespeichert als JSON unter `~/.config/se-designer/settings.json` (Windows: `%AppData%`).

use serde::{Deserialize, Serialize};
use se_core::paths::{self, DetectedPaths};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// `"de"`, `"en"` oder `None` = Systemsprache
    pub language: Option<String>,
    /// Überschreibt den erkannten Spielordner (`…/Content/Data`)
    pub game_data_dir: Option<PathBuf>,
    /// Überschreibt die erkannten Workshop-Ordner
    pub workshop_dirs: Option<Vec<PathBuf>>,
    /// Überschreibt die erkannten Blaupausenordner
    pub blueprint_dirs: Option<Vec<PathBuf>>,
    /// Aktive Mods in Ladereihenfolge (Workshop-IDs). Spätere überschreiben frühere.
    pub mod_order: Vec<String>,
    /// DLCs, die der Spieler besitzt (Namen wie in `<DLC>`). `None` = noch nicht festgelegt.
    /// Steam-Lizenzen lassen sich offline nicht sicher lesen, daher legt der Spieler das fest.
    pub owned_dlcs: Option<Vec<String>>,
    /// Schnellleiste im Editor: 9 Plätze mit „TypeId/SubtypeId“ (leer = frei)
    pub hotbar: Vec<String>,
    /// Zuletzt platzierte Blöcke, neueste zuerst
    pub recent_blocks: Vec<String>,
    /// Montagepunkte nicht prüfen (freies Entwerfen); Standard aus = prüfen wie im Spiel
    pub free_placement: bool,
    /// Eigene Ordnung der Blockauswahl (Phase 16): Reiter, ausgeblendete, Blockreihenfolge, eigene Kategorien
    pub palette_layout: Option<serde_json::Value>,
    /// Tastenbelegung (Phase 36): eigene Belegungen und Maus, Format bestimmt die Oberfläche
    pub keymap: Option<serde_json::Value>,
    /// Beim Start nach Updates suchen (None = noch nicht festgelegt, gilt als ja)
    pub check_updates: Option<bool>,
    /// Beim Start: `off`, `open` (letzte Blaupause öffnen), `full` (mit Verlauf und ungespeicherten Änderungen);
    /// None = `full`
    pub restore_session: Option<String>,
    /// MCP-Server für KI-Programme live in der App (HTTP auf 127.0.0.1), Standard aus
    pub mcp_enabled: bool,
    /// Port dafür (None = 47863)
    pub mcp_port: Option<u16>,
}

/// Erkannte und tatsächlich benutzte Pfade.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectivePaths {
    pub detected: DetectedPaths,
    pub game_data: Option<PathBuf>,
    pub workshop: Vec<PathBuf>,
    pub blueprints: Vec<PathBuf>,
}

impl Settings {
    fn file() -> Option<PathBuf> {
        crate::appdirs::config_dir().map(|d| d.join("settings.json"))
    }

    /// Testmodus (`SE_TEST_DIR`): eigene Einstellungsdatei im Testordner, damit Testläufe Marcels Einstellungen
    /// (Schnellleiste, Zuletzt, Blockauswahl …) nicht verändern. Beim ersten Laden dient seine Datei als Vorlage.
    fn test_file() -> Option<PathBuf> {
        std::env::var_os("SE_TEST_DIR").map(PathBuf::from).filter(|p| p.is_dir()).map(|d| d.join("settings.json"))
    }

    pub fn load() -> Self {
        crate::appdirs::migrate();
        let test = Self::test_file();
        let Some(f) = test.clone().filter(|t| t.exists()).or_else(Self::file) else { return Self::default() };
        match std::fs::read_to_string(&f) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_else(|e| {
                log::warn!("Einstellungen unlesbar ({}): {e}", f.display());
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let f = Self::test_file().or_else(Self::file).ok_or_else(|| anyhow::anyhow!("kein Konfigurationsordner"))?;
        if let Some(dir) = f.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&f, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn effective_paths(&self) -> EffectivePaths {
        let detected = paths::detect();
        EffectivePaths {
            game_data: self.game_data_dir.clone().or_else(|| detected.game_data.clone()),
            workshop: self.workshop_dirs.clone().unwrap_or_else(|| detected.workshop.clone()),
            blueprints: self.blueprint_dirs.clone().unwrap_or_else(|| detected.blueprints.clone()),
            detected,
        }
    }
}
