//! Montagepunkte (Phase 14): Verbindung wie im Spiel.

mod common;

use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use std::path::PathBuf;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn private_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints")
}

/// Gegenprobe: in vom Spiel gebauten Blaupausen hängt praktisch jeder Block an einem Nachbarn
/// (Stand 29.11.2026: 1 von über 10.000 Blöcken, ein Gyroskop in „Small Grid 2874“).
#[test]
fn gegenprobe_echte_blaupausen() {
    let Some(cat) = catalog() else { return };
    let Ok(dirs) = std::fs::read_dir(private_dir()) else { return };
    for d in dirs.flatten() {
        let p = d.path().join("bp.sbc");
        let Ok(bp) = Blueprint::load(&p) else { continue };
        let mut total = 0;
        let mut bad: Vec<String> = Vec::new();
        for g in 0..bp.grids.len() {
            total += bp.grids[g].blocks.len();
            for i in bp.unattached_blocks(cat, g) {
                let b = &bp.grids[g].blocks[i];
                bad.push(format!("{}/{}", b.def_id().type_id, b.subtype));
            }
        }
        bad.sort();
        let mut uniq = bad.clone();
        uniq.dedup();
        eprintln!("{}: {} von {} ohne Verbindung {:?}", d.file_name().to_string_lossy(), bad.len(), total, uniq.iter().take(8).collect::<Vec<_>>());
        assert!(bad.len() * 1000 <= total.max(1000), "{}: zu viele Blöcke ohne Verbindung – Regel stimmt nicht", d.file_name().to_string_lossy());
    }
}


use se_core::blueprint::edit::{EditError, EditRules, NewBlock, SymPlane};
use se_core::blueprint::orient::Orientation;
use se_core::defs::GridSize;

fn nb(t: &str, s: &str, min: [i32; 3]) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }
}

fn rules() -> EditRules {
    EditRules { check_mounts: true, ..Default::default() }
}

fn armor_bp(cat: &Catalog) -> Blueprint {
    let mut bp = Blueprint::new_empty("Mounts", GridSize::Large, None, None);
    // erster Block geht immer
    bp.place(cat, &rules(), 0, &[nb("CubeBlock", "LargeBlockArmorBlock", [0, 0, 0])]).unwrap();
    bp
}

/// Triebwerk (1×1×2, Montagefläche hinten, an der Düse vorn keine)
#[test]
fn triebwerk_nur_mit_der_rueckseite() {
    let Some(cat) = catalog() else { return };
    let mut bp = armor_bp(cat);
    // Düse (vorn, −Z) zum Panzer: hält nicht
    let r = bp.place(cat, &rules(), 0, &[nb("Thrust", "LargeBlockSmallThrust", [0, 0, 1])]);
    assert!(matches!(r, Err(EditError::NotAttached(_))), "Düse am Panzer darf nicht halten: {r:?}");
    // Rückseite (+Z) zum Panzer: hält
    bp.place(cat, &rules(), 0, &[nb("Thrust", "LargeBlockSmallThrust", [0, 0, -2])]).unwrap();
    // Ohne Prüfung geht alles (freies Entwerfen)
    bp.place(cat, &EditRules::default(), 0, &[nb("Thrust", "LargeBlockSmallThrust", [0, 0, 1])]).unwrap();
    assert_eq!(bp.unattached_blocks(cat, 0).len(), 1, "das frei gesetzte Triebwerk hängt nicht");
}

/// Schräge: vorn und unten volle Flächen, hinten keine
#[test]
fn schraege_vorn_ja_hinten_nein() {
    let Some(cat) = catalog() else { return };
    let mut bp = armor_bp(cat);
    // Rückseite (+Z) der Schräge am Panzer: keine Montagefläche
    assert!(matches!(bp.place(cat, &rules(), 0, &[nb("CubeBlock", "LargeBlockArmorSlope", [0, 0, -1])]), Err(EditError::NotAttached(_))));
    // Vorderseite (−Z) am Panzer
    bp.place(cat, &rules(), 0, &[nb("CubeBlock", "LargeBlockArmorSlope", [0, 0, 1])]).unwrap();
    // Unterseite auf dem Panzer
    bp.place(cat, &rules(), 0, &[nb("CubeBlock", "LargeBlockArmorSlope", [0, 1, 0])]).unwrap();
    // nur über eine Kante: kein Nachbar
    assert!(matches!(bp.place(cat, &rules(), 0, &[nb("CubeBlock", "LargeBlockArmorBlock", [2, 2, 2])]), Err(EditError::NotAttached(_))));
}

/// Spiegelmodus: Kopien, die nicht halten, werden übersprungen
#[test]
fn spiegelkopie_muss_halten() {
    let Some(cat) = catalog() else { return };
    let mut bp = armor_bp(cat);
    bp.place(cat, &rules(), 0, &[nb("CubeBlock", "LargeBlockArmorBlock", [0, 0, -1])]).unwrap();
    // Ebene Z bei 0: Original z = 1 (hängt vorn am Panzer) → Kopie z = −1 belegt; Original z = −2 → Kopie z = 2 frei,
    // hängt aber an nichts → übersprungen
    bp.set_symmetry(0, 2, Some(SymPlane { cell: 0, odd: false })).unwrap();
    let r = bp.place_symmetric(cat, &rules(), 0, &[nb("CubeBlock", "LargeBlockArmorBlock", [0, 0, -2])]).unwrap();
    assert_eq!(r.symmetry_skipped, 1);
    assert_eq!(bp.grids[0].blocks.len(), 3);
}
