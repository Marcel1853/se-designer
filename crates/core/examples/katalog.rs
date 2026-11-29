//! Prüfwerkzeug: lädt Spiel (+ optional Mods) und gibt eine Übersicht aus.
//! Aufruf: `cargo run -p se-core --release --example katalog -- [--alle-mods] [--mod ID ...] [--suche TEXT]`

use se_core::{catalog, mods, paths};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let detected = paths::detect();
    let game = std::env::var_os("SE_GAME_DIR").map(Into::into).or(detected.game_data.clone());
    let Some(game) = game else {
        eprintln!("Spielordner nicht gefunden (SE_GAME_DIR setzen)");
        std::process::exit(2);
    };
    let installed: Vec<_> = detected.workshop.iter().flat_map(|w| mods::list_mods(w)).collect();
    let mut chosen = Vec::new();
    let mut search = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--alle-mods" => chosen = installed.clone(),
            "--mod" => {
                let id = it.next().expect("--mod braucht eine ID");
                chosen.extend(installed.iter().filter(|m| &m.workshop_id == id).cloned());
            }
            "--suche" => search = it.next().cloned(),
            other => eprintln!("unbekannt: {other}"),
        }
    }
    println!("Spiel: {}", game.display());
    println!("Installierte Mods: {} (davon {} mit C#-Skripten), geladen: {}",
        installed.len(), installed.iter().filter(|m| m.has_scripts).count(), chosen.len());
    let cat = catalog::load(&game, &chosen);
    let r = &cat.report;
    println!("Blöcke {} · Komponenten {} · Rezepte {} · Planeten {} · Dateien {} · {} ms",
        cat.blocks.len(), cat.components.len(), cat.recipes.len(), cat.planets.len(), r.files_read, r.millis);
    println!("Überschreibungen: {} · Fehler: {}", r.overrides.len(), r.errors.len());
    for e in r.errors.iter().take(20) {
        println!("  FEHLER {e}");
    }
    let entries = cat.block_entries();
    let no_mass = entries.iter().filter(|e| e.mass_kg.is_none()).count();
    let by = |src| entries.iter().filter(|e| e.name.source == src).count();
    use se_core::catalog::NameSource::*;
    println!("Blöcke ohne Masse: {no_mass} · Namen: {} übersetzt, {} direkt aus dem Mod, {} nur SubtypeId",
        by(Localized), by(Raw), by(Subtype));
    let mut planets: Vec<_> = cat.planets.keys().collect();
    planets.sort();
    println!("Planeten: {planets:?}");
    if let Some(s) = search {
        let s = s.to_lowercase();
        for e in entries.iter().filter(|e| e.name.de.to_lowercase().contains(&s) || e.subtype_id.to_lowercase().contains(&s)).take(30) {
            println!("  {:<45} {:<6} {:>10} kg  {}", e.name.de, format!("{:?}", e.grid_size.unwrap_or(se_core::defs::GridSize::Large)),
                e.mass_kg.map(|m| format!("{m:.1}")).unwrap_or("?".into()), e.mod_id.as_deref().unwrap_or("Spiel"));
        }
    }
}
