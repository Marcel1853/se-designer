//! Kontext eines Werkzeugaufrufs (Katalog, offene Blaupause, Regeln) und Verteilung der Werkzeuge.
//! Die App baut den Kontext aus ihrem Zustand (live), [`Standalone`] hält ihn selbst (`--mcp`).

use crate::config::Config;
use se_core::blueprint::Blueprint;
use se_core::catalog::Catalog;
use serde_json::Value;
use std::sync::Arc;

pub type ToolResult = Result<Value, String>;

/// Was ein Werkzeug verändert hat – die App zeigt es danach an
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Change {
    #[default]
    None,
    /// Blöcke o. Ä. geändert, Datei gespeichert
    Edit,
    /// andere Blaupause geöffnet oder neu angelegt
    Opened,
    /// Baustein gespeichert (Baustein-Leiste neu laden)
    Modules,
}

pub struct Ctx<'a> {
    pub cat: Arc<Catalog>,
    pub bp: &'a mut Option<Blueprint>,
    pub cfg: &'a Config,
    pub change: Change,
}

impl Ctx<'_> {
    pub fn catalog(&self) -> Result<Arc<Catalog>, String> {
        Ok(self.cat.clone())
    }

    pub fn bp(&mut self) -> Result<&mut Blueprint, String> {
        self.bp.as_mut().ok_or_else(|| "no blueprint open – use open_blueprint or new_blueprint first".into())
    }
}

/// Werkzeug ausführen
pub fn call(s: &mut Ctx, name: &str, a: &Value) -> ToolResult {
    let edit = |s: &mut Ctx, r: ToolResult| {
        if r.is_ok() && s.change == Change::None {
            s.change = Change::Edit;
        }
        r
    };
    match name {
        "list_blueprints" => crate::inspect::list_blueprints(s, a),
        "open_blueprint" => crate::edit::open(s, a),
        "new_blueprint" => crate::edit::new(s, a),
        "blueprint_info" => crate::inspect::info(s),
        "list_blocks" => crate::inspect::list_blocks(s, a),
        "search_blocks" => crate::blocks::search(s, a),
        "block_info" => crate::blocks::info(s, a),
        "place_blocks" => { let r = crate::edit::place(s, a); edit(s, r) }
        "fill_box" => { let r = crate::edit::fill_box(s, a); edit(s, r) }
        "remove_blocks" => { let r = crate::edit::remove(s, a); edit(s, r) }
        "paint_blocks" => { let r = crate::edit::paint(s, a); edit(s, r) }
        "undo" => { let r = crate::edit::undo(s, true); edit(s, r) }
        "redo" => { let r = crate::edit::undo(s, false); edit(s, r) }
        "list_modules" => crate::modules::list(s),
        "save_module" => crate::modules::save(s, a),
        "place_module" => crate::modules::place(s, a),
        "list_planets" => crate::inspect::planets(s),
        "analyze_physics" => crate::inspect::physics(s, a),
        "save_blueprint" => { let r = crate::edit::save(s); edit(s, r) }
        "save_blueprint_as" => { let r = crate::edit::save_as(s, a); edit(s, r) }
        _ => Err(format!("unknown tool: {name}")),
    }
}

/// Ohne App-Fenster (`se-designer --mcp`): eigene Blaupause, Katalog beim ersten Bedarf
pub struct Standalone {
    pub cfg: Config,
    cat: Option<Arc<Catalog>>,
    pub bp: Option<Blueprint>,
}

impl Standalone {
    pub fn new() -> Self {
        Self::with_config(Config::load())
    }

    pub fn with_config(cfg: Config) -> Self {
        Self { cfg, cat: None, bp: None }
    }
}

impl Default for Standalone {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::Tools for Standalone {
    fn call_tool(&mut self, name: &str, args: &Value) -> ToolResult {
        if self.cat.is_none() {
            self.cat = Some(self.cfg.load_catalog()?);
        }
        let mut ctx = Ctx { cat: self.cat.clone().unwrap(), bp: &mut self.bp, cfg: &self.cfg, change: Change::None };
        call(&mut ctx, name, args)
    }
}

// --- Hilfen für Argumente ---

pub fn arg_str<'a>(a: &'a Value, key: &str) -> Result<&'a str, String> {
    a.get(key).and_then(Value::as_str).ok_or_else(|| format!("missing string argument '{key}'"))
}

pub fn arg_usize(a: &Value, key: &str, default: usize) -> usize {
    a.get(key).and_then(Value::as_u64).map_or(default, |v| v as usize)
}

pub fn arg_cell(a: &Value, key: &str) -> Result<Option<[i32; 3]>, String> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => {
            let arr = v.as_array().filter(|x| x.len() == 3).ok_or_else(|| format!("'{key}' must be [x, y, z]"))?;
            let n = |i: usize| arr[i].as_i64().map(|x| x as i32).ok_or_else(|| format!("'{key}' must contain integers"));
            Ok(Some([n(0)?, n(1)?, n(2)?]))
        }
    }
}
