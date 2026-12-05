//! Mod-Namen aus dem Steam-Workshop (Phase 28): Antwort von `ISteamRemoteStorage/GetPublishedFileDetails/v1`
//! auswerten und im Datenordner zwischenspeichern. Die Anfrage selbst stellt die App (nur auf Knopfdruck).

use std::collections::BTreeMap;
use std::path::Path;

/// Adresse der Steam-Web-API (ohne Schlüssel nutzbar)
pub const DETAILS_URL: &str = "https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/";

/// Formularfelder der Anfrage: `itemcount`, `publishedfileids[i]`
pub fn request_form(ids: &[String]) -> Vec<(String, String)> {
    let mut f = vec![("itemcount".to_string(), ids.len().to_string())];
    f.extend(ids.iter().enumerate().map(|(i, id)| (format!("publishedfileids[{i}]"), id.clone())));
    f
}

/// Workshop-ID → Titel aus der Antwort (Einträge ohne Erfolg oder ohne Titel fehlen)
pub fn parse_details(json: &serde_json::Value) -> BTreeMap<String, String> {
    let list = json.pointer("/response/publishedfiledetails").and_then(|v| v.as_array());
    list.into_iter()
        .flatten()
        .filter(|d| d.get("result").and_then(|r| r.as_i64()) == Some(1))
        .filter_map(|d| {
            let id = d.get("publishedfileid")?.as_str()?.to_string();
            let title = d.get("title")?.as_str()?.trim().to_string();
            (!title.is_empty()).then_some((id, title))
        })
        .collect()
}

pub fn load_cache(path: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn save_cache(path: &Path, names: &BTreeMap<String, String>) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(names).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn antwort_lesen() {
        let j: serde_json::Value = serde_json::from_str(r#"{"response":{"result":1,"resultcount":2,"publishedfiledetails":[
            {"publishedfileid":"111","result":1,"title":" Mein Mod "},{"publishedfileid":"222","result":9}]}}"#).unwrap();
        let m = parse_details(&j);
        assert_eq!(m.get("111").map(String::as_str), Some("Mein Mod"));
        assert!(!m.contains_key("222"));
        assert_eq!(request_form(&["5".into()])[1], ("publishedfileids[0]".to_string(), "5".to_string()));
    }
}
