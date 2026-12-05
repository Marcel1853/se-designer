//! Protokolle in der Oberfläche (Phase 38): neue Zeilen lesen, Absturzberichte, Fehler der Oberfläche protokollieren,
//! Fehlerbericht erstellen (anonymisiert, siehe `se_core::diag::report`).

use super::{AppState, CmdResult};
use crate::logging::{self, APP_LOG, CRASH_PREFIX, MCP_LOG};
use se_core::diag;
use serde::Serialize;

const SEEN: &str = "abstürze-gesehen.txt";
/// Höchstens so viel auf einmal in die Anzeige (vom Ende der Datei)
const VIEW_BYTES: u64 = 256 * 1024;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Serialize)]
pub struct LogChunk {
    pub text: String,
    pub offset: u64,
}

/// Neuer Teil von Programm- (`app`) oder MCP-Log (`mcp`) ab `offset`
#[tauri::command]
pub fn log_read(kind: String, offset: u64) -> CmdResult<LogChunk> {
    let file = logging::logs_dir().join(if kind == "mcp" { MCP_LOG } else { APP_LOG });
    let (text, offset) = diag::read_from(&file, offset, VIEW_BYTES).map_err(err)?;
    Ok(LogChunk { text, offset })
}

#[derive(Serialize)]
pub struct Crash {
    pub name: String,
    pub text: String,
    pub seen: bool,
}

fn crashes() -> Vec<Crash> {
    let dir = logging::logs_dir();
    let seen: Vec<String> = std::fs::read_to_string(dir.join(SEEN)).unwrap_or_default().lines().map(String::from).collect();
    let mut out: Vec<Crash> = std::fs::read_dir(&dir).into_iter().flatten().flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            (name.starts_with(CRASH_PREFIX) && name.ends_with(".log")).then(|| Crash {
                text: std::fs::read_to_string(e.path()).unwrap_or_default(),
                seen: seen.contains(&name),
                name,
            })
        })
        .collect();
    out.sort_by(|a, b| b.name.cmp(&a.name));
    out
}

/// Absturzberichte, neueste zuerst
#[tauri::command]
pub fn log_crashes() -> Vec<Crash> {
    crashes()
}

/// Alle Absturzberichte als gesehen merken (kein Hinweis mehr beim Start)
#[tauri::command]
pub fn log_crashes_seen() -> CmdResult<()> {
    let names: Vec<String> = crashes().into_iter().map(|c| c.name).collect();
    let dir = logging::logs_dir();
    std::fs::create_dir_all(&dir).map_err(err)?;
    std::fs::write(dir.join(SEEN), names.join("\n")).map_err(err)
}

/// Meldung der Oberfläche ins Programm-Log (`error`, `warn`, sonst `info`)
#[tauri::command]
pub fn log_ui(level: String, message: String) {
    let msg: String = message.chars().take(4000).collect();
    match level.as_str() {
        "error" => log::error!(target: "ui", "{msg}"),
        "warn" => log::warn!(target: "ui", "{msg}"),
        _ => log::info!(target: "ui", "{msg}"),
    }
}

#[tauri::command]
pub fn log_dir() -> String {
    let d = logging::logs_dir();
    let _ = std::fs::create_dir_all(&d);
    d.display().to_string()
}

#[derive(Serialize)]
pub struct Report {
    pub path: String,
    pub text: String,
}

/// Fehlerbericht erstellen und als `logs/fehlerbericht-<Zeit>.txt` speichern
#[tauri::command]
pub fn log_report(state: tauri::State<AppState>) -> CmdResult<Report> {
    let dir = logging::logs_dir();
    let tail = |name: &str, max: u64| diag::read_from(&dir.join(name), 0, max).map(|r| r.0).unwrap_or_default();
    let s = state.settings();
    let auto = || "automatisch".to_string();
    let settings = [
        format!("Sprache: {}", s.language.clone().unwrap_or_else(|| "wie das System".into())),
        format!("Spieldaten: {}", s.game_data_dir.as_ref().map_or_else(auto, |p| p.display().to_string())),
        format!("Workshop-Ordner: {}", s.workshop_dirs.as_ref().map_or_else(auto, |w| w.len().to_string())),
        format!("Mods in der Reihenfolge: {}", s.mod_order.len()),
        format!("Meine DLCs: {}", s.owned_dlcs.as_ref().map_or_else(|| "nicht festgelegt".into(), |d| d.join(", "))),
        format!("MCP live: {} (Port {})", if s.mcp_enabled { "an" } else { "aus" }, s.mcp_port.unwrap_or(super::mcp_live::DEFAULT_PORT)),
        format!("Beim Start: {}", s.restore_session.clone().unwrap_or_else(|| "full".into())),
        format!("Montagepunkte prüfen: {}", if s.free_placement { "nein" } else { "ja" }),
    ].join("\n");
    drop(s);
    let crash_list = crashes();
    let crash_text = crash_list.iter().take(3).map(|c| format!("--- {} ---\n{}", c.name, c.text)).collect::<Vec<_>>().join("\n");
    let sections = [
        ("Einstellungen / settings", settings),
        (&*format!("Abstürze / crashes ({})", crash_list.len()), crash_text),
        ("Programm-Log / app log", tail(APP_LOG, 120 * 1024)),
        ("MCP-Log", tail(MCP_LOG, 30 * 1024)),
    ];
    let home = dirs::home_dir();
    let user = std::env::var("USER").or_else(|_| std::env::var("USERNAME")).ok();
    let text = diag::report(&logging::now(), env!("CARGO_PKG_VERSION"), &logging::system(), &sections, home.as_deref(), user.as_deref());
    std::fs::create_dir_all(&dir).map_err(err)?;
    let path = dir.join(format!("fehlerbericht-{}.txt", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S")));
    std::fs::write(&path, &text).map_err(err)?;
    log::info!("Fehlerbericht erstellt: {}", path.display());
    Ok(Report { path: path.display().to_string(), text })
}

/// Nur Seiten des eigenen GitHub-Projekts (Meldung, Idee)
const ALLOWED_URL: &str = "https://github.com/Marcel1853/se-designer/";

/// Seite des GitHub-Projekts im Browser öffnen. Unter Windows nicht über `cmd /C start` – `cmd` liest `&` in der
/// Adresse als Befehlstrenner –, sondern über `rundll32 url.dll,FileProtocolHandler` (ungetestet, kein Windows-Rechner).
#[tauri::command]
pub fn open_url(url: String) -> CmdResult<()> {
    if !url.starts_with(ALLOWED_URL) || url.chars().any(|c| c.is_whitespace() || c == '"') {
        return Err("url-not-allowed".into());
    }
    #[cfg(windows)]
    let r = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(err)
}
