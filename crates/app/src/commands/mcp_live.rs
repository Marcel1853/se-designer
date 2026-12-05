//! MCP-Server live in der App (Einstellung „MCP-Server für KI-Programme“): HTTP nur auf 127.0.0.1, Pfad `/mcp`
//! (MCP „Streamable HTTP“, Antworten als JSON, ohne Ereignisstrom). Die Werkzeuge bearbeiten die Blaupause, die im
//! Editor offen ist; danach meldet die App der Oberfläche `mcp-change`, die die Ansicht neu holt.
//! Ohne Fenster gibt es denselben Server mit `se-designer --mcp` (stdio, `se_mcp::run_stdio`).

use super::{AppState, CmdResult};
use serde::Serialize;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};

/// Standard-Port (eigene Festlegung; in den Einstellungen änderbar)
pub const DEFAULT_PORT: u16 = 47863;

#[derive(Default)]
pub struct Live {
    server: Option<(u16, Arc<tiny_http::Server>)>,
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatus {
    pub running: bool,
    pub port: u16,
    pub url: String,
    pub error: Option<String>,
    /// Pfad dieses Programms (für `… --mcp`)
    pub exe: Option<String>,
}

fn port_of(state: &AppState) -> u16 {
    state.settings().mcp_port.unwrap_or(DEFAULT_PORT)
}

/// Nach dem Start und jeder Einstellungsänderung: Server starten, umziehen oder beenden
pub fn apply(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (on, port) = (state.settings().mcp_enabled, port_of(&state));
    let mut live = state.mcp.lock().unwrap();
    if live.server.as_ref().is_some_and(|(p, _)| on && *p == port) {
        return;
    }
    if let Some((p, s)) = live.server.take() {
        s.unblock();
        log::info!(target: "mcp", "Live-Server auf Port {p} beendet");
    }
    live.error = None;
    if !on {
        return;
    }
    match tiny_http::Server::http(("127.0.0.1", port)) {
        Ok(s) => {
            let s = Arc::new(s);
            live.server = Some((port, s.clone()));
            let app = app.clone();
            std::thread::spawn(move || serve(&app, &s));
            log::info!(target: "mcp", "Live-Server läuft auf http://127.0.0.1:{port}/mcp");
        }
        Err(e) => {
            log::warn!(target: "mcp", "Live-Server auf Port {port} nicht gestartet: {e}");
            live.error = Some(e.to_string());
        }
    }
}

fn serve(app: &AppHandle, server: &tiny_http::Server) {
    for mut req in server.incoming_requests() {
        let reply = respond(app, &mut req);
        let _ = req.respond(reply);
    }
}

type Reply = tiny_http::Response<std::io::Cursor<Vec<u8>>>;

fn text(code: u16, body: &str) -> Reply {
    tiny_http::Response::from_string(body).with_status_code(code)
}

fn respond(app: &AppHandle, req: &mut tiny_http::Request) -> Reply {
    let path = req.url().split('?').next().unwrap_or("");
    if path != "/mcp" && path != "/" {
        return text(404, "not found");
    }
    // Schutz gegen DNS-Rebinding: Aufrufe aus Webseiten (Origin) nur von localhost
    let origin = req.headers().iter().find(|h| h.field.equiv("Origin")).map(|h| h.value.as_str().to_string());
    if origin.as_ref().is_some_and(|o| !(o.starts_with("http://127.0.0.1") || o.starts_with("http://localhost"))) {
        log::warn!(target: "mcp", "Aufruf mit fremder Herkunft abgewiesen: {}", origin.as_deref().unwrap_or(""));
        return text(403, "forbidden origin");
    }
    if *req.method() != tiny_http::Method::Post {
        return text(405, "only POST");
    }
    let mut body = String::new();
    if req.as_reader().read_to_string(&mut body).is_err() {
        return text(400, "bad body");
    }
    let Ok(msg) = serde_json::from_str::<Value>(&body) else {
        return json(&se_mcp::error(Value::Null, -32700, "parse error"));
    };
    let mut tools = LiveTools { app };
    let answer = match &msg {
        Value::Array(list) => {
            let out: Vec<Value> = list.iter().filter_map(|m| se_mcp::handle(&mut tools, m)).collect();
            (!out.is_empty()).then_some(Value::Array(out))
        }
        m => se_mcp::handle(&mut tools, m),
    };
    match answer {
        Some(v) => json(&v),
        None => text(202, ""),
    }
}

fn json(v: &Value) -> Reply {
    let h = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
    tiny_http::Response::from_string(v.to_string()).with_header(h)
}


/// Werkzeuge gegen den Zustand der App
struct LiveTools<'a> {
    app: &'a AppHandle,
}

impl se_mcp::Tools for LiveTools<'_> {
    fn call_tool(&mut self, name: &str, args: &Value) -> se_mcp::ToolResult {
        let state = self.app.state::<AppState>();
        let cat = state.catalog().ok_or("SE Designer is still loading the game data – try again in a moment")?;
        let cfg = config(&state);
        let change = {
            let mut guard = state.blueprint.lock().unwrap();
            let mut ctx = se_mcp::Ctx { cat, bp: &mut guard, cfg: &cfg, change: se_mcp::Change::None };
            let r = se_mcp::call(&mut ctx, name, args);
            let change = ctx.change;
            if change == se_mcp::Change::Opened {
                *state.pending_thumb.lock().unwrap() = None;
                super::session::reset(&state, guard.as_ref().and_then(|b| b.path.as_deref()));
            }
            (r, change)
        };
        let (r, change) = change;
        match change {
            se_mcp::Change::None => {}
            se_mcp::Change::Edit => { let _ = self.app.emit("mcp-change", "edit"); }
            se_mcp::Change::Opened => { let _ = self.app.emit("mcp-change", "opened"); }
            se_mcp::Change::Modules => { let _ = self.app.emit("mcp-change", "modules"); }
        }
        r
    }
}

/// Regeln und Ordner aus den Einstellungen der App
pub fn config(state: &AppState) -> se_mcp::Config {
    let s = state.settings();
    let paths = s.effective_paths();
    se_mcp::Config {
        owned_dlcs: s.owned_dlcs.clone(),
        check_mounts: !s.free_placement,
        game_data: paths.game_data,
        workshop: paths.workshop,
        mod_order: s.mod_order.clone(),
        blueprints: paths.blueprints,
        extra_writable: vec![super::modules::modules_dir()],
        backups: crate::appdirs::backup_root(),
        modules_dir: Some(super::modules::modules_dir()),
    }
}

#[tauri::command]
pub fn mcp_status(state: tauri::State<AppState>) -> CmdResult<McpStatus> {
    let port = port_of(&state);
    let live = state.mcp.lock().unwrap();
    Ok(McpStatus {
        running: live.server.is_some(),
        port,
        url: format!("http://127.0.0.1:{port}/mcp"),
        error: live.error.clone(),
        exe: std::env::current_exe().ok().map(|p| p.display().to_string()),
    })
}

pub type Shared = Mutex<Live>;
