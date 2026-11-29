//! Lokalisierung aus den `.resx`-Dateien des Spiels und der Mods.
//!
//! Spiel: `Data/Localization/MyTexts.resx` (Englisch), `MyTexts.de.resx` usw., dazu
//! `Localization/CoreTexts/MyCoreTexts*.resx`. Mods: `Data/Localization/*.resx`.
//! Dateiname `<Name>.resx` = Standardsprache (Englisch), `<Name>.<sprache>.resx` = Übersetzung.

use crate::xml::{self, read_text_file};
use std::collections::HashMap;
use std::path::Path;

/// Texte einer Quelle (Spiel oder ein Mod), aufgeteilt nach Sprache.
/// Schlüssel `""` = Standardsprache (Dateien ohne Sprachkürzel).
#[derive(Debug, Default, Clone)]
pub struct LocTable {
    pub by_lang: HashMap<String, HashMap<String, String>>,
}

impl LocTable {
    /// Liest alle `.resx` eines Ordners (nicht rekursiv).
    pub fn load_dir(dir: &Path, errors: &mut Vec<String>) -> Self {
        let mut table = Self::default();
        let Ok(entries) = std::fs::read_dir(dir) else { return table };
        let mut files: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        files.sort();
        for path in files {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
            let Some(lang) = lang_of_file(name) else { continue };
            match read_text_file(&path).map_err(|e| e.to_string()).and_then(|s| {
                parse_resx(&s).map_err(|e| e.to_string())
            }) {
                Ok(map) => table.by_lang.entry(lang).or_default().extend(map),
                Err(e) => errors.push(format!("{}: {e}", path.display())),
            }
        }
        table
    }

    /// Text in genau dieser Sprache (`"de"` passt auch auf `"de-DE"`).
    pub fn get_lang(&self, key: &str, lang: &str) -> Option<&str> {
        if lang.is_empty() {
            return self.by_lang.get("").and_then(|m| m.get(key)).map(String::as_str);
        }
        let base = lang.split('-').next().unwrap_or(lang).to_ascii_lowercase();
        self.by_lang
            .iter()
            .filter(|(l, _)| !l.is_empty())
            .filter(|(l, _)| {
                l.eq_ignore_ascii_case(lang) || l.split('-').next().unwrap_or(l).eq_ignore_ascii_case(&base)
            })
            .find_map(|(_, m)| m.get(key))
            .map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.by_lang.values().map(HashMap::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// `MyTexts.resx` → `""`, `MyTexts.de.resx` → `"de"`, `MyTexts.pt-BR.resx` → `"pt-BR"`.
pub fn lang_of_file(name: &str) -> Option<String> {
    let stem = name.strip_suffix(".resx").or_else(|| name.strip_suffix(".RESX"))?;
    match stem.rsplit_once('.') {
        Some((_, lang)) if looks_like_lang(lang) => Some(lang.to_string()),
        _ => Some(String::new()),
    }
}

fn looks_like_lang(s: &str) -> bool {
    let mut parts = s.split('-');
    let first = parts.next().unwrap_or("");
    (2..=3).contains(&first.len())
        && first.chars().all(|c| c.is_ascii_alphabetic())
        && parts.all(|p| (2..=4).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// `<data name="Key"><value>Text</value></data>` → Map.
pub fn parse_resx(source: &str) -> Result<HashMap<String, String>, xml::XmlError> {
    let root = xml::parse(source)?;
    Ok(root
        .children_named("data")
        .filter_map(|d| {
            let key = d.attr("name")?.to_string();
            let value = d.child("value").map(|v| v.text()).unwrap_or_default();
            Some((key, value))
        })
        .collect())
}

/// Alle geladenen Tabellen in Ladereihenfolge: zuerst das Spiel, dann die Mods.
#[derive(Debug, Default, Clone)]
pub struct Localization {
    pub tables: Vec<LocTable>,
}

impl Localization {
    /// Löst eine Text-ID auf. Spätere Tabellen (Mods) haben Vorrang.
    /// Reihenfolge: gewünschte Sprache → Englisch-Übersetzung → Standarddateien.
    pub fn lookup(&self, key: &str, lang: &str) -> Option<&str> {
        let rev = || self.tables.iter().rev();
        rev()
            .find_map(|t| t.get_lang(key, lang))
            .or_else(|| rev().find_map(|t| t.get_lang(key, "en")))
            .or_else(|| rev().find_map(|t| t.get_lang(key, "")))
    }

    /// Anzeigename: Text-ID auflösen; sonst `{LOC:…}`-Verweise ersetzen; sonst den Rohtext nehmen;
    /// ohne `DisplayName` den Ersatz (SubtypeId).
    pub fn display(&self, display_name: Option<&str>, fallback: &str, lang: &str) -> String {
        self.resolve(display_name, lang).map(|(t, _)| t).unwrap_or_else(|| fallback.to_string())
    }

    /// Wie [`display`](Self::display), dazu ob übersetzt wurde. `None` = kein `DisplayName`.
    pub fn resolve(&self, display_name: Option<&str>, lang: &str) -> Option<(String, bool)> {
        let dn = display_name?;
        if let Some(t) = self.lookup(dn, lang) {
            return Some((t.to_string(), true));
        }
        match self.substitute(dn, lang) {
            Some(t) => Some((t, true)),
            None => Some((dn.to_string(), false)),
        }
    }

    /// Ersetzt `{LOC:Schlüssel}` und `{LOCG:Schlüssel}` (so löst das Spiel Mod-Namen auf:
    /// `MyTexts.GetString` → `UniversalEvaluate` → `MyTexts.Get`). `None`, wenn kein Verweis darin
    /// steht oder einer nicht aufgelöst werden kann.
    pub fn substitute(&self, text: &str, lang: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = text;
        let mut found = false;
        while let Some(start) = rest.find('{') {
            let after = &rest[start + 1..];
            let tag_end = after.find(':');
            let close = after.find('}');
            match (tag_end, close) {
                (Some(c), Some(e)) if c < e && matches!(&after[..c], "LOC" | "LOCG") => {
                    let key = &after[c + 1..e];
                    out.push_str(&rest[..start]);
                    out.push_str(self.lookup(key, lang)?);
                    rest = &after[e + 1..];
                    found = true;
                }
                _ => {
                    out.push_str(&rest[..=start]);
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        found.then_some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprachkuerzel_aus_dateinamen() {
        assert_eq!(lang_of_file("MyTexts.resx").as_deref(), Some(""));
        assert_eq!(lang_of_file("MyTexts.de.resx").as_deref(), Some("de"));
        assert_eq!(lang_of_file("MyTexts.pt-BR.resx").as_deref(), Some("pt-BR"));
        assert_eq!(lang_of_file("MyTexts.es-419.resx").as_deref(), Some("es-419"));
        assert_eq!(lang_of_file("Some.Thing.resx").as_deref(), Some(""));
        assert_eq!(lang_of_file("x.txt"), None);
    }

    #[test]
    fn nachschlagen_mit_vorrang_und_rueckfall() {
        let mut game = LocTable::default();
        game.by_lang.entry("".into()).or_default().insert("K".into(), "Thruster".into());
        game.by_lang.entry("de".into()).or_default().insert("K".into(), "Triebwerk".into());
        game.by_lang.entry("".into()).or_default().insert("Nur".into(), "Only EN".into());
        let mut m = LocTable::default();
        m.by_lang.entry("de-DE".into()).or_default().insert("K".into(), "Mod-Triebwerk".into());
        let loc = Localization { tables: vec![game, m] };
        assert_eq!(loc.lookup("K", "de"), Some("Mod-Triebwerk"));
        assert_eq!(loc.lookup("K", "en"), Some("Thruster"));
        assert_eq!(loc.lookup("Nur", "de"), Some("Only EN"));
        assert_eq!(loc.display(Some("Roher Name"), "Sub", "de"), "Roher Name");
        assert_eq!(loc.display(None, "Sub", "de"), "Sub");
        assert_eq!(loc.display(Some("{LOC:K}"), "Sub", "de"), "Mod-Triebwerk");
        assert_eq!(loc.display(Some("X {LOCG:K} Y"), "Sub", "en"), "X Thruster Y");
        assert_eq!(loc.resolve(Some("{LOC:Fehlt}"), "de"), Some(("{LOC:Fehlt}".to_string(), false)));
        assert_eq!(loc.substitute("ohne {Klammer", "de"), None);
    }

    #[test]
    fn resx_lesen() {
        let m = parse_resx(r#"<root><data name="A" xml:space="preserve"><value>Ionen-Triebwerk (klein)</value></data></root>"#).unwrap();
        assert_eq!(m["A"], "Ionen-Triebwerk (klein)");
    }
}
