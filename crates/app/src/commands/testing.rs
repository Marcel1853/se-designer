//! Testmodus (nur wenn die Umgebungsvariable `SE_TEST_DIR` gesetzt ist): Die Oberfläche holt Befehle aus
//! `$SE_TEST_DIR/cmd.txt` und schreibt Ergebnisse (Textauszug, Fortschritt) in diesen Ordner.
//! Gesteuert von `tools/ui-test.py`. Ohne die Variable tun die Befehle nichts.

use super::{err, CmdResult};
use std::path::PathBuf;

fn dir() -> Option<PathBuf> {
    std::env::var_os("SE_TEST_DIR").map(PathBuf::from).filter(|p| p.is_dir())
}

#[tauri::command]
pub fn test_enabled() -> bool {
    dir().is_some()
}

/// Neue Befehlszeilen holen (Datei wird danach geleert).
#[tauri::command]
pub fn test_take_commands() -> CmdResult<Vec<String>> {
    let Some(d) = dir() else { return Ok(Vec::new()) };
    let path = d.join("cmd.txt");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    std::fs::write(&path, "").map_err(err)?;
    Ok(text.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
}

/// Pfad einer Datei im Testordner (z. B. Ziel eines Exports ohne Dialog); gleiche Namensregeln wie `test_write`.
#[tauri::command]
pub fn test_path(name: String) -> CmdResult<String> {
    let Some(d) = dir() else { return Err("kein Testmodus".into()) };
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '_' || c == '-') {
        return Err("ungültiger Name".into());
    }
    Ok(d.join(name).display().to_string())
}

/// Ergebnisdatei schreiben; nur einfache Dateinamen im Testordner (Buchstaben inkl. Umlaute, Ziffern, . _ -).
#[tauri::command]
pub fn test_write(name: String, content: String) -> CmdResult<()> {
    let Some(d) = dir() else { return Ok(()) };
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '_' || c == '-') {
        return Err("ungültiger Name".into());
    }
    std::fs::write(d.join(name), content).map_err(err)
}
