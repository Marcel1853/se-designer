//! Gemeinsame Hilfen: Spielordner finden. Ohne Installation werden die Tests übersprungen.

use std::path::PathBuf;

pub fn game_data() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("SE_GAME_DIR") {
        return Some(PathBuf::from(p));
    }
    let found = se_core::paths::detect().game_data;
    if found.is_none() {
        eprintln!("Space Engineers nicht gefunden (SE_GAME_DIR setzen) – Test übersprungen");
    }
    found
}

/// Wegwerf-Ordner für nachgebaute Mods.
#[allow(dead_code)] // nicht jede Testdatei braucht ihn
pub fn temp_dir(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("se-designer-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}
