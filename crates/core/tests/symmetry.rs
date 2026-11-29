//! Spiegelmodus (Phase 13): Ebenen lesen/schreiben wie das Spiel, gespiegelt bauen, löschen, Undo.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock, SymPlane};
use se_core::blueprint::orient::{Dir6, Orientation};
use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use se_core::defs::GridSize;
use std::path::PathBuf;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn private_bp(name: &str) -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints").join(name).join("bp.sbc");
    p.exists().then_some(p)
}

fn armor(min: [i32; 3]) -> NewBlock {
    NewBlock { type_id: "CubeBlock".into(), subtype_id: "LargeBlockArmorBlock".into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }
}

fn mins(bp: &Blueprint) -> Vec<[i32; 3]> {
    let mut v: Vec<[i32; 3]> = bp.grids[0].blocks.iter().map(|b| b.min).collect();
    v.sort();
    v
}

/// Ebenen aus einer vom Spiel gespeicherten Blaupause (`<XMirroxPlane x="0" y="9" z="0" />`)
#[test]
fn ebenen_aus_dem_spiel() {
    let Some(p) = private_bp("Statische Blockkonstruktion 8549") else { return };
    let bp = Blueprint::load(&p).unwrap();
    let g = (0..bp.grids.len()).find(|&g| bp.symmetry(g)[0].is_some()).expect("Grid mit X-Ebene");
    assert_eq!(bp.symmetry(g)[0], Some(SymPlane { cell: 0, odd: false }));
}

#[test]
fn ebenen_setzen_wie_das_spiel() {
    let mut bp = Blueprint::new_empty("Sym", GridSize::Large, None, None);
    let original = bp.doc.to_bytes();
    bp.set_symmetry(0, 0, Some(SymPlane { cell: 3, odd: true })).unwrap();
    bp.set_symmetry(0, 2, Some(SymPlane { cell: -1, odd: false })).unwrap();
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert!(text.contains(r#"<XMirroxPlane x="3" y="0" z="0" />"#));
    assert!(text.contains("<XMirroxOdd>true</XMirroxOdd>"));
    assert!(text.contains(r#"<ZMirroxPlane x="0" y="0" z="-1" />"#));
    assert!(!text.contains("ZMirroxOdd"), "Odd nur, wenn gesetzt");
    // Reihenfolge wie MyObjectBuilder_CubeGrid: … CubeBlocks, IsStatic, XMirroxPlane, ZMirroxPlane, XMirroxOdd …, DisplayName
    let at = |s: &str| text.find(s).unwrap();
    assert!(at("<IsStatic>") < at("<XMirroxPlane") && at("<XMirroxPlane") < at("<ZMirroxPlane") && at("<ZMirroxPlane") < at("<XMirroxOdd>") && at("<XMirroxOdd>") < at("<DisplayName>"));
    // Wieder einlesen
    let re = Blueprint::parse(text.as_bytes()).unwrap();
    assert_eq!(re.symmetry(0), [Some(SymPlane { cell: 3, odd: true }), None, Some(SymPlane { cell: -1, odd: false })]);
    // Je Änderung ein Undo-Schritt; zurück zur Originaldatei
    bp.undo();
    bp.undo();
    assert!(bp.doc.to_bytes() == original, "Undo nicht byte-genau");
    // Ebene entfernen
    bp.redo();
    bp.set_symmetry(0, 0, None).unwrap();
    assert!(bp.doc.to_bytes() == original);
}

#[test]
fn gespiegelt_bauen() {
    let Some(cat) = catalog() else { return };
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Sym", GridSize::Large, None, None);
    bp.set_symmetry(0, 0, Some(SymPlane { cell: 0, odd: false })).unwrap();
    let before = bp.doc.to_bytes();
    // x = 2 → Kopie bei 2·0 − 2 = −2
    let r = bp.place_symmetric(cat, &rules, 0, &[armor([2, 0, 0])]).unwrap();
    assert_eq!(r.blocks.len(), 2);
    assert_eq!(mins(&bp), [[-2, 0, 0], [2, 0, 0]]);
    // Block auf der Ebene → keine Kopie
    bp.place_symmetric(cat, &rules, 0, &[armor([0, 0, 0])]).unwrap();
    assert_eq!(bp.grids[0].blocks.len(), 3);
    // Ein Undo-Schritt je Platzieren
    bp.undo();
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
    // „zwischen Zellen“: x = 2 → 2·0 − 2 − 1 = −3
    bp.set_symmetry(0, 0, Some(SymPlane { cell: 0, odd: true })).unwrap();
    bp.place_symmetric(cat, &rules, 0, &[armor([2, 0, 0])]).unwrap();
    assert_eq!(mins(&bp), [[-3, 0, 0], [2, 0, 0]]);
}

#[test]
fn drei_ebenen_acht_bloecke() {
    let Some(cat) = catalog() else { return };
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Sym", GridSize::Large, None, None);
    for axis in 0..3 {
        bp.set_symmetry(0, axis, Some(SymPlane { cell: 0, odd: false })).unwrap();
    }
    let r = bp.place_symmetric(cat, &rules, 0, &[armor([1, 2, 3])]).unwrap();
    assert_eq!(r.blocks.len(), 8);
    let m = mins(&bp);
    for x in [-1, 1] {
        for y in [-2, 2] {
            for z in [-3, 3] {
                assert!(m.contains(&[x, y, z]), "fehlt {:?}", [x, y, z]);
            }
        }
    }
    // Gespiegelt löschen: ein Block gewählt → alle acht weg
    let first = bp.grids[0].blocks.iter().position(|b| b.min == [1, 2, 3]).unwrap();
    let sel = bp.symmetry_selection(cat, &[(0, vec![first])]);
    assert_eq!(sel[0].1.len(), 8);
    bp.remove_blocks(cat, &sel).unwrap();
    assert!(bp.grids[0].blocks.is_empty());
}

#[test]
fn belegt_wird_uebersprungen_und_varianten() {
    let Some(cat) = catalog() else { return };
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Sym", GridSize::Large, None, None);
    bp.place(cat, &rules, 0, &[armor([-2, 0, 0])]).unwrap();
    bp.set_symmetry(0, 0, Some(SymPlane { cell: 0, odd: false })).unwrap();
    let r = bp.place_symmetric(cat, &rules, 0, &[armor([2, 0, 0])]).unwrap();
    assert_eq!(r.symmetry_skipped, 1);
    assert_eq!(bp.grids[0].blocks.len(), 2);
    // Radaufhängung: gespiegelte Variante samt eigenem Rad
    let o = Orientation { forward: Dir6::Down, up: Dir6::Right };
    let s = NewBlock { type_id: "MotorSuspension".into(), subtype_id: "OffroadSuspension3x3".into(), min: [4, 0, 4], orientation: o, color_mask: [0.0, -0.8, 0.55] };
    bp.place_symmetric(cat, &rules, 0, &[s]).unwrap();
    let mut subs: Vec<String> = bp.grids[0].blocks.iter().filter(|b| b.xsi_type.ends_with("_MotorSuspension")).map(|b| b.subtype.clone()).collect();
    subs.sort();
    assert_eq!(subs.len(), 2);
    assert_ne!(subs[0], subs[1], "gespiegelte Variante");
    assert_eq!(bp.wheel_report(cat).len(), 2, "jede Aufhängung hat ihr Rad");
}
