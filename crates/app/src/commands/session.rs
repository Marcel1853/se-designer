//! Arbeitsstand über Neustarts (Einstellung „Beim Start“): `off` = nichts, `open` = zuletzt offene Blaupause neu
//! öffnen, `full` (Standard) = zusätzlich Undo-/Redo-Verlauf und ungespeicherte Änderungen.
//! Ablage: `<Datenordner>/sitzung/` (Testmodus: `$SE_TEST_DIR/sitzung/`) mit `quelle.sbc` (eingelesene Datei, auf
//! die sich der Verlauf bezieht) und `sitzung.json` (Pfad, Stempel der Datei, Verlauf, Prüfsumme des Stands).
//! Geschrieben nach jedem Öffnen, jeder Änderung und jedem Speichern (die App wird auch hart beendet).
//! Wurde die Datei inzwischen außerhalb geändert, wird der Arbeitsstand verworfen und die Datei neu geöffnet.

use super::blueprint::{opened, OpenedBlueprint};
use super::{err, AppState, CmdResult};
use se_core::blueprint::edit::History;
use se_core::blueprint::session::{checksum, disk_stamp};
use se_core::blueprint::Blueprint;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Was in diesem Lauf schon geschrieben ist
#[derive(Default)]
pub struct Track {
    /// `quelle.sbc` passt zur offenen Blaupause
    pub source_written: bool,
    /// Stempel der Datei beim Öffnen bzw. nach dem letzten eigenen Speichern
    pub stamp: Option<(u64, u64)>,
}

#[derive(Serialize, Deserialize)]
struct SessionFile {
    path: Option<PathBuf>,
    stamp: Option<(u64, u64)>,
    history: Option<History>,
    checksum: Option<u64>,
}

fn dir() -> Option<PathBuf> {
    let base = std::env::var_os("SE_TEST_DIR").map(PathBuf::from).filter(|p| p.is_dir()).or_else(crate::appdirs::data_dir)?;
    Some(base.join("sitzung"))
}

fn mode(state: &AppState) -> String {
    state.settings().restore_session.unwrap_or_else(|| "full".into())
}

fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)
}

/// Neue Blaupause offen (Öffnen, Neu, Wiederherstellen): Quelle neu schreiben, Stempel merken
pub fn reset(state: &AppState, path: Option<&std::path::Path>) {
    *state.session.lock().unwrap() = Track { source_written: false, stamp: path.and_then(disk_stamp) };
}

/// Nach dem eigenen Speichern: neuer Stempel
pub fn saved(state: &AppState, bp: &Blueprint) {
    state.session.lock().unwrap().stamp = bp.path.as_deref().and_then(disk_stamp);
    write(state, bp);
}

/// Stand schreiben (Fehler werden nur protokolliert – der Arbeitsstand ist eine Hilfe, kein Muss)
pub fn write(state: &AppState, bp: &Blueprint) {
    if let Err(e) = try_write(state, bp) {
        eprintln!("Sitzung nicht geschrieben: {e}");
    }
}

fn try_write(state: &AppState, bp: &Blueprint) -> std::io::Result<()> {
    let Some(dir) = dir() else { return Ok(()) };
    let mode = mode(state);
    if mode == "off" {
        let _ = std::fs::remove_dir_all(&dir);
        return Ok(());
    }
    std::fs::create_dir_all(&dir)?;
    let mut track = state.session.lock().unwrap();
    let full = mode == "full";
    if full && !track.source_written {
        write_atomic(&dir.join("quelle.sbc"), &bp.source_bytes())?;
        track.source_written = true;
    }
    let file = SessionFile {
        path: bp.path.clone(),
        stamp: track.stamp,
        history: full.then(|| bp.history.clone()),
        checksum: full.then(|| checksum(&bp.doc.to_bytes())),
    };
    write_atomic(&dir.join("sitzung.json"), &serde_json::to_vec(&file).map_err(std::io::Error::other)?)
}

/// Ergebnis des Wiederherstellens
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Restored {
    pub blueprint: OpenedBlueprint,
    /// `full` = mit Verlauf, `open` = nur neu geöffnet, `changed` = Datei war geändert (Arbeitsstand verworfen),
    /// `broken` = Verlauf passte nicht (Datei neu geöffnet)
    pub kind: String,
    /// Anzahl der wiederhergestellten Undo-Schritte
    pub steps: usize,
}

/// Beim Start: letzten Stand wiederherstellen (None = nichts da oder abgeschaltet)
#[tauri::command]
pub async fn restore_session(state: tauri::State<'_, AppState>) -> CmdResult<Option<Restored>> {
    let mode = mode(&state);
    let Some(dir) = dir().filter(|_| mode != "off") else { return Ok(None) };
    let Ok(text) = std::fs::read(dir.join("sitzung.json")) else { return Ok(None) };
    let Ok(file) = serde_json::from_slice::<SessionFile>(&text) else { return Ok(None) };
    let src = std::fs::read(dir.join("quelle.sbc")).ok();
    let (bp, kind) = tauri::async_runtime::spawn_blocking(move || load(file, src, mode == "full")).await.map_err(err)?;
    let Some(mut bp) = bp else { return Ok(None) };
    if kind != "full" {
        // wie beim normalen Öffnen
        if let Some(cat) = state.catalog() {
            bp.add_missing_wheels(&cat);
        }
    }
    let steps = bp.history.undo.len();
    *state.pending_thumb.lock().unwrap() = None;
    reset(&state, bp.path.as_deref());
    if kind == "full" {
        // Stempel der Sitzung gilt weiter (er wurde eben geprüft); Quelle ist dieselbe
        state.session.lock().unwrap().source_written = true;
    }
    let blueprint = opened(&state, &bp)?;
    *state.blueprint.lock().unwrap() = Some(bp);
    Ok(Some(Restored { blueprint, kind: kind.into(), steps }))
}

fn load(file: SessionFile, src: Option<Vec<u8>>, full: bool) -> (Option<Blueprint>, &'static str) {
    let from_disk = |kind| (file.path.as_deref().filter(|p| p.is_file()).and_then(|p| Blueprint::load(p).ok()), kind);
    let (Some(history), Some(src), true) = (file.history.clone(), src, full) else { return from_disk("open") };
    // Datei außerhalb geändert (oder gelöscht)? Dann gilt sie, nicht der alte Arbeitsstand
    if let Some(p) = &file.path {
        if disk_stamp(p) != file.stamp {
            return from_disk("changed");
        }
    }
    match Blueprint::restore(&src, file.path.clone(), history) {
        Ok(bp) if Some(checksum(&bp.doc.to_bytes())) == file.checksum => (Some(bp), "full"),
        _ => from_disk("broken"),
    }
}
