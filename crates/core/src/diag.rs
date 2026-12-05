//! Protokolle und Fehlerberichte (Phase 38): Zeilen an eine Datei hängen (mit Wechsel auf `.1` ab einer Größe), neue
//! Teile einer Datei lesen, persönliche Pfade unkenntlich machen, Absturz- und Fehlerbericht als Text.

use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Größe, ab der eine Protokolldatei nach `<name>.1` wandert
pub const MAX_LOG_BYTES: u64 = 1024 * 1024;

/// Eine Protokollzeile: `2026-12-05 11:22:33.123 INFO  [ziel] Meldung` (Zeilenumbrüche der Meldung eingerückt)
pub fn format_line(time: &str, level: &str, target: &str, msg: &str) -> String {
    format!("{time} {level:<5} [{target}] {}\n", msg.replace('\n', "\n    "))
}

/// Text anhängen; wird die Datei größer als `max`, wird sie vorher zu `<name>.1` (ältere `.1` fällt weg)
pub fn append_rotating(path: &Path, text: &str, max: u64) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size > 0 && size + text.len() as u64 > max {
        std::fs::rename(path, rotated(path))?;
    }
    std::fs::OpenOptions::new().create(true).append(true).open(path)?.write_all(text.as_bytes())
}

/// `<name>.1`
pub fn rotated(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".1");
    PathBuf::from(s)
}

/// Neuer Teil einer Datei ab `offset` (höchstens `max` Bytes vom Ende, ab einem Zeilenanfang). Ist die Datei kleiner als
/// `offset` (gewechselt), wird von vorn gelesen. Gibt Text und neuen Offset zurück.
pub fn read_from(path: &Path, offset: u64, max: u64) -> io::Result<(String, u64)> {
    let mut f = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((String::new(), 0)),
        Err(e) => return Err(e),
    };
    let size = f.metadata()?.len();
    let mut start = if offset > size { 0 } else { offset };
    let cut = size.saturating_sub(max) > start;
    if cut {
        start = size - max;
    }
    f.seek(SeekFrom::Start(start))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    let mut text = String::from_utf8_lossy(&buf).into_owned();
    if cut {
        // angeschnittene erste Zeile weglassen
        text = text.split_once('\n').map(|(_, rest)| rest.to_string()).unwrap_or_default();
    }
    Ok((text, size))
}

/// Persönliches unkenntlich machen: das Benutzerverzeichnis wird zu `~` (auch mit `\` und in URL-Form), der
/// Benutzername allein zu `<user>`.
pub fn redact(text: &str, home: Option<&Path>, user: Option<&str>) -> String {
    let mut out = text.to_string();
    if let Some(h) = home.map(|h| h.to_string_lossy().trim_end_matches(['/', '\\']).to_string()).filter(|h| h.len() > 1) {
        for v in [h.clone(), h.replace('\\', "/"), h.replace('/', "\\"), h.replace('\\', "\\\\")] {
            out = out.replace(&v, "~");
        }
    }
    if let Some(u) = user.filter(|u| u.len() >= 3) {
        out = out.replace(u, "<user>");
    }
    out
}

/// Text eines Absturzberichts
pub fn crash_text(time: &str, version: &str, system: &str, message: &str, location: &str, backtrace: &str) -> String {
    format!(
        "SE Designer – Absturzbericht / crash report\nZeit: {time}\nVersion: {version}\nSystem: {system}\n\nFehler: {message}\nStelle: {location}\n\nBacktrace:\n{backtrace}\n"
    )
}

/// Fehlerbericht: Kopf und Abschnitte (Überschrift, Inhalt), danach alles anonymisiert
pub fn report(time: &str, version: &str, system: &str, sections: &[(&str, String)], home: Option<&Path>, user: Option<&str>) -> String {
    let mut s = format!(
        "SE Designer – Fehlerbericht / bug report\nZeit: {time}\nVersion: {version}\nSystem: {system}\n\
         (Pfade gekürzt: Benutzerordner = ~ · paths shortened: home folder = ~)\n"
    );
    for (title, body) in sections {
        s.push_str(&format!("\n===== {title} =====\n{}\n", if body.trim().is_empty() { "(leer / empty)" } else { body.trim_end() }));
    }
    redact(&s, home, user)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("se-diag-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn anhaengen_wechseln_lesen() {
        let d = tmp("log");
        let p = d.join("a.log");
        append_rotating(&p, &format_line("t", "INFO", "x", "eins"), 60).unwrap();
        append_rotating(&p, &format_line("t", "WARN", "x", "zwei\ndrei"), 60).unwrap();
        let (text, off) = read_from(&p, 0, 1000).unwrap();
        assert_eq!(text, "t INFO  [x] eins\nt WARN  [x] zwei\n    drei\n");
        // nur Neues ab dem Offset
        append_rotating(&p, "neu\n", 1000).unwrap();
        assert_eq!(read_from(&p, off, 1000).unwrap().0, "neu\n");
        // zu groß → .1, neue Datei beginnt leer
        append_rotating(&p, &"x".repeat(100), 60).unwrap();
        assert!(rotated(&p).exists());
        assert_eq!(std::fs::read_to_string(&p).unwrap().len(), 100);
        // gewechselte Datei (kleiner als Offset) → von vorn
        assert_eq!(read_from(&p, 5000, 1000).unwrap().0.len(), 100);
        // nur das Ende, ab Zeilenanfang
        std::fs::write(&p, "aaaa\nbbbb\ncccc\n").unwrap();
        assert_eq!(read_from(&p, 0, 7).unwrap().0, "cccc\n");
        assert_eq!(read_from(&d.join("fehlt.log"), 0, 10).unwrap(), (String::new(), 0));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn anonymisieren() {
        let home = Path::new("/home/marcel");
        let t = "Datei /home/marcel/x/bp.sbc, C:\\Users\\marcel\\y, Nutzer marcel";
        let r = redact(t, Some(home), Some("marcel"));
        assert_eq!(r, "Datei ~/x/bp.sbc, C:\\Users\\<user>\\y, Nutzer <user>");
        let w = redact("C:\\Users\\Max\\a", Some(Path::new("C:\\Users\\Max")), Some("Max"));
        assert_eq!(w, "~\\a");
        let rep = report("t", "1.0", "Linux", &[("Log", "in /home/marcel/z".into()), ("Leer", String::new())], Some(home), None);
        assert!(rep.contains("in ~/z") && rep.contains("(leer / empty)") && !rep.contains("/home/marcel"));
    }
}
