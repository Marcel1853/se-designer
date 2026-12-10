//! Version und Updates (0.21): neueste Version aus den GitHub-Releases von Marcel1853/se-designer abfragen
//! (einzige Internetverbindung des Programms, nur auf Wunsch bzw. beim Start, ohne persönliche Daten) und das passende
//! Paket installieren:
//! - AppImage (`$APPIMAGE` gesetzt): neue Datei laden, die laufende ersetzen, neu starten.
//! - .deb/.rpm: Paket in den Download-Ordner laden und mit der Softwareverwaltung öffnen (Passwort dort).
//! - Windows: Installer (`…-setup.exe`) laden und mit `/P /R /UPDATE` starten (ohne Assistent, danach Neustart),
//!   SE Designer beendet sich (ungetestet).

use super::CmdResult;
use serde::{Deserialize, Serialize};

const API: &str = "https://api.github.com/repos/Marcel1853/se-designer/releases/latest";

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    html_url: String,
    assets: Vec<GhAsset>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub newer: bool,
    pub page: String,
    /// passende Datei für dieses System (None = keine gefunden)
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    /// „appimage“, „deb“, „rpm“, „windows“
    pub kind: String,
}

fn version_tuple(v: &str) -> Vec<u64> {
    v.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

/// Paketart dieses Systems
fn kind() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if std::env::var_os("APPIMAGE").is_some() {
        "appimage"
    } else if std::path::Path::new("/etc/debian_version").exists() {
        "deb"
    } else {
        "rpm"
    }
}

#[tauri::command]
pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub async fn check_update() -> CmdResult<UpdateInfo> {
    tauri::async_runtime::spawn_blocking(|| {
        let r: GhRelease = ureq::get(API)
            .set("User-Agent", "se-designer-update-check")
            .set("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| e.to_string())?
            .into_json()
            .map_err(|e| e.to_string())?;
        let current = env!("CARGO_PKG_VERSION").to_string();
        let latest = r.tag_name.trim_start_matches('v').to_string();
        let k = kind();
        let suffix = match k {
            "windows" => "-setup.exe",
            "appimage" => ".AppImage",
            "deb" => ".deb",
            _ => ".rpm",
        };
        let asset = r.assets.iter().find(|a| a.name.ends_with(suffix));
        Ok(UpdateInfo {
            newer: version_tuple(&latest) > version_tuple(&current),
            current,
            latest,
            page: r.html_url,
            asset_name: asset.map(|a| a.name.clone()),
            asset_url: asset.map(|a| a.browser_download_url.clone()),
            kind: k.to_string(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

fn download(url: &str, to: &std::path::Path) -> Result<(), String> {
    if !url.starts_with("https://github.com/Marcel1853/se-designer/releases/download/") {
        return Err("unerwartete Download-Adresse".into());
    }
    let resp = ureq::get(url).set("User-Agent", "se-designer-update-check").call().map_err(|e| e.to_string())?;
    let mut file = std::fs::File::create(to).map_err(|e| e.to_string())?;
    std::io::copy(&mut resp.into_reader(), &mut file).map_err(|e| e.to_string())?;
    Ok(())
}

/// deb/rpm mit pkexec installieren (zeigt die Passwortabfrage des Systems); true = installiert
#[cfg(not(windows))]
fn install_package(kind: &str, file: &std::path::Path) -> bool {
    let pkexec = std::path::Path::new("/usr/bin/pkexec");
    if !pkexec.exists() {
        return false;
    }
    let file = file.to_string_lossy().to_string();
    let tries: Vec<Vec<&str>> = if kind == "deb" {
        vec![vec!["/usr/bin/apt-get", "install", "-y", &file], vec!["/usr/bin/dpkg", "-i", &file]]
    } else {
        vec![vec!["/usr/bin/dnf", "install", "-y", &file], vec!["/usr/bin/rpm", "-U", "--force", &file]]
    };
    for args in tries {
        if !std::path::Path::new(args[0]).exists() {
            continue;
        }
        match std::process::Command::new(pkexec).args(&args).status() {
            Ok(s) if s.success() => return true,
            // 126/127: Passwortabfrage abgebrochen bzw. nicht erlaubt – nicht noch einmal fragen
            Ok(s) if matches!(s.code(), Some(126) | Some(127)) => return false,
            _ => {}
        }
    }
    false
}

/// Programm nach dem Update: das installierte (die laufende Datei ist durch das Paket ersetzt worden)
#[cfg(not(windows))]
fn installed_binary() -> std::path::PathBuf {
    let usr = std::path::PathBuf::from("/usr/bin/se-designer");
    if usr.exists() {
        return usr;
    }
    let exe = std::env::current_exe().unwrap_or_default();
    std::path::PathBuf::from(exe.to_string_lossy().trim_end_matches(" (deleted)"))
}

/// Update installieren; Ergebnis: Hinweis für die Anzeige
#[tauri::command]
pub async fn install_update(app: tauri::AppHandle, url: String, name: String) -> CmdResult<String> {
    let name = std::path::Path::new(&name).file_name().and_then(|n| n.to_str()).ok_or("ungültiger Dateiname")?.to_string();
    let k = kind();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        match k {
            "appimage" => {
                let current = std::path::PathBuf::from(std::env::var_os("APPIMAGE").ok_or("kein AppImage")?);
                let tmp = current.with_extension("new");
                download(&url, &tmp)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
                }
                std::fs::rename(&tmp, &current).map_err(|e| e.to_string())?;
                std::process::Command::new(&current).spawn().map_err(|e| e.to_string())?;
                Ok("restart".into())
            }
            _ => {
                let dir = dirs::download_dir().unwrap_or_else(std::env::temp_dir);
                let target = dir.join(&name);
                download(&url, &target)?;
                // Linux-Paket selbst installieren (Passwortabfrage des Systems über pkexec) und danach neu starten;
                // abgebrochen oder ohne pkexec: wie bisher die Softwareverwaltung öffnen (Marcel, 09.12.2026)
                #[cfg(not(windows))]
                if install_package(k, &target) {
                    std::process::Command::new(installed_binary()).spawn().map_err(|e| e.to_string())?;
                    return Ok("restart".into());
                }
                // Windows: Installer ohne Assistent (/P, nur Fortschrittsbalken) als Update (/UPDATE: Verknüpfungen und
                // App-Daten bleiben), /R startet SE Designer danach neu (Schalter der Tauri-NSIS-Vorlage; ungetestet)
                #[cfg(windows)]
                std::process::Command::new(&target).args(["/P", "/R", "/UPDATE"]).spawn().map_err(|e| e.to_string())?;
                #[cfg(not(windows))]
                std::process::Command::new("xdg-open").arg(&target).spawn().map_err(|e| e.to_string())?;
                Ok(if cfg!(windows) { "restart".into() } else { target.display().to_string() })
            }
        }
    })
    .await
    .map_err(|e| e.to_string())??;
    if result == "restart" {
        app.exit(0);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::version_tuple;

    #[test]
    fn versionen_vergleichen() {
        assert!(version_tuple("v0.22.0") > version_tuple("0.21.0"));
        assert!(version_tuple("0.21.10") > version_tuple("0.21.9"));
        assert!(version_tuple("1.0.0") > version_tuple("0.99.99"));
        assert!(version_tuple("v0.21.0") == version_tuple("0.21.0"));
    }
}
