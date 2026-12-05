//! Arbeitsstand über App-Neustarts: die eingelesene Quelle plus Undo-/Redo-Verlauf. Beim Wiederherstellen wird die
//! Quelle neu gelesen und der Verlauf vorwärts angewendet – so stimmen Ausschnitte im Verlauf und Undo geht weiter.
//! Die App legt fest, wann der Stand nicht mehr passt (Datei auf der Platte inzwischen geändert).

use super::edit::History;
use super::{Blueprint, BlueprintError};
use std::path::{Path, PathBuf};

/// Stempel einer Datei (Größe, Änderungszeit in ns) – erkennt, ob sie außerhalb geändert wurde
pub fn disk_stamp(path: &Path) -> Option<(u64, u64)> {
    let m = std::fs::metadata(path).ok()?;
    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos() as u64;
    Some((m.len(), t))
}

impl Blueprint {
    /// Quelle, auf die sich der Verlauf bezieht
    pub fn source_bytes(&self) -> Vec<u8> {
        self.doc.source_bytes()
    }

    /// Blaupause aus Quelle und Verlauf wiederherstellen (Stand nach allen Undo-Schritten).
    pub fn restore(src: &[u8], path: Option<PathBuf>, history: History) -> Result<Self, BlueprintError> {
        let mut bp = Self::parse(src)?;
        bp.path = path;
        for e in &history.undo {
            for op in &e.ops {
                bp.apply_op(op, true);
            }
        }
        bp.history = history;
        // abgeleitete Felder aus dem bearbeiteten Baum (der Baum selbst behält seine Quelle)
        let fresh = Self::parse(&bp.doc.to_bytes())?;
        bp.name = fresh.name;
        bp.author = fresh.author;
        bp.dlcs = fresh.dlcs;
        bp.grids = fresh.grids;
        Ok(bp)
    }
}

/// Prüfsumme (FNV-1a, über Versionen gleich) – erkennt, ob die Wiederherstellung genau den gemerkten Stand ergibt
pub fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
