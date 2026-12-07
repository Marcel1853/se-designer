//! Tauri-Befehle für die Oberfläche, nach Bereichen aufgeteilt.

pub mod air;
pub mod conveyor;
pub mod workshop;
pub mod blocks;
pub mod blueprint;
pub mod catalog;
pub mod edit;
pub mod guide;
pub mod logs;
pub mod mcp_live;
pub mod models;
pub mod modules;
pub mod physics;
pub mod replace;
pub mod session;
pub mod settings;
pub mod subgrids;
pub mod testing;
pub mod thumb;
pub mod uninstall;
pub mod update;

use crate::settings::Settings;
use se_core::blueprint::edit::Clipboard;
use se_core::blueprint::Blueprint;
use se_core::catalog::Catalog;
use std::sync::{Arc, Mutex};

pub struct AppState {
    pub settings: Mutex<Settings>,
    /// Zuletzt geladener Katalog (Spiel + aktive Mods)
    pub catalog: Mutex<Option<Arc<Catalog>>>,
    /// Offene Blaupause
    pub blueprint: Mutex<Option<Blueprint>>,
    /// Zwischenablage (Kopieren/Einfügen, auch zwischen Blaupausen)
    pub clipboard: Mutex<Option<Clipboard>>,
    /// Neues Vorschaubild der offenen Blaupause (PNG), wird beim Speichern geschrieben
    pub pending_thumb: Mutex<Option<Vec<u8>>>,
    /// Dekodierte Blockbilder (Schlüssel → PNG-Data-URL)
    pub icons: Mutex<std::collections::HashMap<String, String>>,
    /// Blockmodelle (Binärdaten für die Ansicht) je Block-Schlüssel
    pub models: Mutex<std::collections::HashMap<String, Arc<Vec<u8>>>>,
    /// Modelltexturen (RGBA) je Textur-Kennung
    pub textures: Mutex<std::collections::HashMap<String, Arc<Vec<u8>>>>,
    /// Kurzübersichten der Blaupausen-Liste je (Pfad, Änderungszeit)
    pub summaries: Mutex<std::collections::HashMap<(String, u64), se_core::blueprint::summary::BpSummary>>,
    /// Arbeitsstand über Neustarts (session.rs)
    pub session: Mutex<session::Track>,
    /// MCP-Server live (mcp_live.rs)
    pub mcp: mcp_live::Shared,
}

impl AppState {
    pub fn new(settings: Settings) -> Self {
        Self { settings: Mutex::new(settings), catalog: Mutex::new(None), blueprint: Mutex::new(None), clipboard: Mutex::new(None), pending_thumb: Mutex::new(None), icons: Mutex::new(Default::default()), models: Mutex::new(Default::default()), textures: Mutex::new(Default::default()), summaries: Mutex::new(Default::default()), session: Mutex::new(Default::default()), mcp: Mutex::new(Default::default()) }
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn catalog(&self) -> Option<Arc<Catalog>> {
        self.catalog.lock().unwrap().clone()
    }
}

pub type CmdResult<T> = Result<T, String>;

pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
