//! SE Designer als MCP-Server (Model Context Protocol) für KI-Programme wie Claude Code: Blaupausen öffnen oder neu
//! anlegen, Blöcke suchen, setzen, füllen, löschen, anmalen, Physik prüfen, speichern. Dieselbe Logik wie der Editor
//! (`se-core`), dieselben Einstellungen und Regeln (Montagepunkte, „Meine DLCs“, Backup vor dem Überschreiben).
//!
//! Zwei Wege, beide in der App (`crates/app`):
//! - live: die laufende App beantwortet MCP über HTTP (nur 127.0.0.1) und bearbeitet die offene Blaupause,
//! - `se-designer --mcp`: ohne Fenster, JSON-RPC über stdin/stdout ([`run_stdio`], [`Standalone`]).

mod blocks;
mod config;
mod edit;
mod inspect;
mod modules;
mod server;
mod tools;

pub use config::Config;
pub use server::{call, Change, Ctx, Standalone, ToolResult};

use serde_json::{json, Value};
use std::io::{BufRead, Write};

/// Unterstützte Protokollversionen, neueste zuerst
const PROTOCOLS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

/// Werkzeuge ausführen – die App (live) und [`Standalone`] setzen das um
pub trait Tools {
    fn call_tool(&mut self, name: &str, args: &Value) -> ToolResult;
}

/// `se-designer --mcp`: Nachrichten zeilenweise von stdin, Antworten auf stdout
pub fn run_stdio() {
    let mut server = Standalone::new();
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&mut server, &msg),
            Err(e) => Some(error(Value::Null, -32700, &format!("parse error: {e}"))),
        };
        if let Some(r) = reply {
            let _ = writeln!(out, "{r}");
            let _ = out.flush();
        }
    }
}

/// Text für das Protokoll kürzen (an Zeichengrenzen)
fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    format!("{}…", s.chars().take(max).collect::<String>())
}

pub fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// Eine Nachricht beantworten; Benachrichtigungen (ohne `id`) bekommen keine Antwort.
pub fn handle(server: &mut impl Tools, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOLS[0]);
            let client = params.get("clientInfo");
            let cname = client.and_then(|c| c.get("name")).and_then(Value::as_str).unwrap_or("?");
            let cver = client.and_then(|c| c.get("version")).and_then(Value::as_str).unwrap_or("");
            log::info!(target: "mcp", "Verbindung: {cname} {cver} (Protokoll {asked})");
            let version = PROTOCOLS.iter().find(|v| **v == asked).copied().unwrap_or(PROTOCOLS[0]);
            json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "se-designer", "title": "SE Designer", "version": env!("CARGO_PKG_VERSION") },
                "instructions": tools::INSTRUCTIONS,
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools::list() }),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            let started = std::time::Instant::now();
            let r = server.call_tool(name, &args);
            let ms = started.elapsed().as_millis();
            match r {
                Ok(v) => {
                    log::info!(target: "mcp", "{name} {} → ok ({ms} ms)", short(&args.to_string(), 300));
                    json!({ "content": [{ "type": "text", "text": v.to_string() }], "isError": false })
                }
                Err(e) => {
                    log::warn!(target: "mcp", "{name} {} → Fehler ({ms} ms): {}", short(&args.to_string(), 300), short(&e, 500));
                    json!({ "content": [{ "type": "text", "text": e }], "isError": true })
                }
            }
        }
        _ => {
            log::warn!(target: "mcp", "unbekannte Methode: {method}");
            return Some(error(id, -32601, &format!("method not found: {method}")));
        }
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}
