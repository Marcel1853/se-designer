//! SE Designer vollständig entfernen (0.21): eigene Ordner anzeigen und nach dem Beenden löschen. Ein kleiner
//! Hilfsprozess wartet, bis SE Designer beendet ist (die Webansicht hält sonst Dateien offen), und löscht dann.
//! Windows ist ungetestet.

use super::CmdResult;
use crate::appdirs::{self, AppDir};

#[tauri::command]
pub fn app_data_dirs() -> Vec<AppDir> {
    appdirs::listing()
}

#[tauri::command]
pub fn remove_app_data(app: tauri::AppHandle) -> CmdResult<()> {
    let dirs: Vec<std::path::PathBuf> = appdirs::all().into_iter().filter(|p| appdirs::is_ours(p)).collect();
    if !dirs.is_empty() {
        spawn_deleter(&dirs).map_err(|e| e.to_string())?;
    }
    app.exit(0);
    Ok(())
}

#[cfg(not(windows))]
fn spawn_deleter(dirs: &[std::path::PathBuf]) -> std::io::Result<()> {
    let pid = std::process::id().to_string();
    std::process::Command::new("sh")
        .arg("-c")
        .arg(r#"pid="$1"; shift; while kill -0 "$pid" 2>/dev/null; do sleep 0.3; done; rm -rf -- "$@""#)
        .arg("sh")
        .arg(pid)
        .args(dirs)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
}

#[cfg(windows)]
fn spawn_deleter(dirs: &[std::path::PathBuf]) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let pid = std::process::id();
    let list = dirs.iter().map(|d| format!("'{}'", d.display().to_string().replace('\'', "''"))).collect::<Vec<_>>().join(",");
    let script = format!("Wait-Process -Id {pid} -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 500; foreach ($d in @({list})) {{ Remove-Item -LiteralPath $d -Recurse -Force -ErrorAction SilentlyContinue }}");
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn()
        .map(|_| ())
}
