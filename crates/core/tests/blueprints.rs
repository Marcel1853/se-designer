//! Blaupausen-Tests mit echten Dateien. Originale werden nie beschrieben: Round-Trip nur im Speicher,
//! Speichern nur in Wegwerf-Ordnern.

mod common;

use se_core::blueprint::{list, save, view, Blueprint};
use se_core::catalog;
use se_core::mods::list_mods;
use se_core::paths;
use std::path::PathBuf;

/// Testkopien in `private/blueprints` (gitignored) und alle Workshop-/lokalen Blaupausen.
fn all_blueprints() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    let private = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints");
    if let Ok(rd) = std::fs::read_dir(&private) {
        v.extend(rd.filter_map(|e| e.ok()).map(|e| e.path().join("bp.sbc")).filter(|p| p.is_file()));
    }
    let d = paths::detect();
    for w in &d.workshop {
        v.extend(list::list_workshop(w).into_iter().map(|e| e.path));
    }
    for b in &d.blueprints {
        v.extend(list::list_local(b).into_iter().map(|e| e.path));
    }
    v.sort();
    v
}

fn private_bp(name: &str) -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints").join(name).join("bp.sbc");
    if p.is_file() {
        Some(p)
    } else {
        eprintln!("{} fehlt – übersprungen", p.display());
        None
    }
}

#[test]
fn round_trip_byte_gleich() {
    let files = all_blueprints();
    if files.is_empty() {
        eprintln!("keine Blaupausen gefunden – übersprungen");
        return;
    }
    let mut blocks = 0;
    for f in &files {
        let bytes = std::fs::read(f).unwrap();
        let bp = Blueprint::parse(&bytes).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        assert!(bp.doc.to_bytes() == bytes, "Round-Trip verändert {}", f.display());
        blocks += bp.block_count();
    }
    println!("{} Blaupausen, {} Blöcke: alle byte-gleich", files.len(), blocks);
}

#[test]
fn small_grid_2874() {
    let Some(p) = private_bp("Small Grid 2874") else { return };
    let bp = Blueprint::load(&p).unwrap();
    assert_eq!(bp.name, "Small Grid 2874");
    assert_eq!(bp.grids.len(), 12);
    assert!(bp.block_count() > 3000);
    assert!(bp.dlcs.contains(&"Contact".to_string()));
}

#[test]
fn keine_ueberlappungen_mit_allen_mods() {
    let Some(game) = common::game_data() else { return };
    let mods: Vec<_> = paths::detect().workshop.iter().flat_map(|w| list_mods(w)).collect();
    let cat = catalog::load(&game, &mods);
    let mut total = 0;
    for f in all_blueprints() {
        let bp = Blueprint::load(&f).unwrap();
        let v = view::build_view(&bp, &cat);
        println!(
            "{:<55} Grids {:>3} · Blöcke {:>6} · unbekannt {:>3} · überlappende Zellen {:>4} · {:>9.0} kg",
            bp.name.chars().take(55).collect::<String>(), v.grids.len(), v.block_count, v.unknown.len(),
            v.overlapping_cells, v.mass_kg
        );
        total += v.overlapping_cells;
        assert!(v.size_missing.is_empty(), "{}: Größe fehlt bei {:?}", bp.name, v.size_missing);
    }
    // Stimmt die Umrechnung der Ausrichtung, überlappt sich in echten Blaupausen nichts
    assert_eq!(total, 0, "überlappende Zellen gefunden");
}

#[test]
fn speichern_mit_backup_und_cache_loeschen() {
    let Some(src) = private_bp("Statische Blockkonstruktion 8549") else { return };
    let tmp = common::temp_dir("save");
    let local = tmp.join("local");
    let folder = local.join("Test");
    std::fs::create_dir_all(&folder).unwrap();
    let target = folder.join("bp.sbc");
    std::fs::copy(&src, &target).unwrap();
    std::fs::write(folder.join("bp.sbcB5"), b"cache").unwrap();
    std::fs::copy(src.with_file_name("thumb.png"), folder.join("thumb.png")).unwrap();
    let backups = tmp.join("backups");

    // Unverändert speichern: Backup angelegt, Cache weg, Inhalt gleich
    let bp = Blueprint::load(&target).unwrap();
    let mut bp = bp;
    let r = save::save(&mut bp, &target, &backups).unwrap();
    assert!(r.backup.as_ref().unwrap().is_file());
    assert_eq!(r.deleted_caches.len(), 1);
    assert!(!folder.join("bp.sbcB5").exists());
    assert_eq!(std::fs::read(&target).unwrap(), std::fs::read(&src).unwrap());

    // Speichern unter: neuer Ordner, Name angepasst, Vorschaubild mitkopiert, Rest gleich
    let mut bp = Blueprint::load(&target).unwrap();
    let old_name = bp.name.clone();
    let r = save::save_as(&mut bp, &local, "Kopie Test", &backups).unwrap();
    assert!(r.backup.is_none());
    assert!(local.join("Kopie Test/thumb.png").is_file());
    let copy = Blueprint::load(&r.path).unwrap();
    assert_eq!(copy.name, "Kopie Test");
    assert_eq!(copy.block_count(), bp.block_count());
    let a = String::from_utf8(std::fs::read(&src).unwrap()).unwrap();
    let b = String::from_utf8(std::fs::read(&r.path).unwrap()).unwrap();
    assert_eq!(a.replace(&format!("Subtype=\"{old_name}\""), "Subtype=\"Kopie Test\""), b);

    // Name, den es schon gibt → Fehler
    let mut again = Blueprint::load(&target).unwrap();
    assert!(save::save_as(&mut again, &local, "Kopie Test", &backups).is_err());
    std::fs::remove_dir_all(&tmp).ok();
}
