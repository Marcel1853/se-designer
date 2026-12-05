//! Mod-Namen aus dem Steam-Workshop (Phase 28): nur auf Knopfdruck; gesendet werden nur die Workshop-IDs.

use super::CmdResult;
use se_core::mods::workshop;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Zwischenspeicher im Datenordner (im Testmodus im Testordner)
fn cache_path() -> PathBuf {
    let base = std::env::var_os("SE_TEST_DIR").map(PathBuf::from).filter(|p| p.is_dir())
        .or_else(crate::appdirs::data_dir)
        .unwrap_or_else(|| std::env::temp_dir().join(crate::appdirs::ID));
    base.join("workshop-namen.json")
}

/// Gespeicherte Namen aus früheren Abfragen
pub fn cached_names() -> BTreeMap<String, String> {
    workshop::load_cache(&cache_path())
}

/// Namen der IDs bei Steam abfragen (in Paketen zu 100) und zum Zwischenspeicher hinzufügen; Ergebnis: alle Namen
#[tauri::command]
pub async fn fetch_mod_names(ids: Vec<String>) -> CmdResult<BTreeMap<String, String>> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut names = cached_names();
        let ids: Vec<String> = ids.into_iter().filter(|i| !i.is_empty() && i.chars().all(|c| c.is_ascii_digit())).collect();
        for chunk in ids.chunks(100) {
            let form = workshop::request_form(chunk);
            let pairs: Vec<(&str, &str)> = form.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            let json: serde_json::Value = ureq::post(workshop::DETAILS_URL)
                .set("User-Agent", "se-designer")
                .send_form(&pairs)
                .map_err(|e| e.to_string())?
                .into_json()
                .map_err(|e| e.to_string())?;
            names.extend(workshop::parse_details(&json));
        }
        workshop::save_cache(&cache_path(), &names).map_err(|e| e.to_string())?;
        Ok(names)
    })
    .await
    .map_err(|e| e.to_string())?
}
