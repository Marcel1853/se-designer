//! Arbeitsstand über Neustarts: Quelle + Verlauf als JSON → wiederhergestellt gleicher Baum, Undo/Redo gehen weiter.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::Orientation;
use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use std::path::PathBuf;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn text(bp: &Blueprint) -> String {
    String::from_utf8_lossy(&bp.doc.to_bytes()).into_owned()
}

fn roundtrip(mut bp: Blueprint, cat: &Catalog) {
    let rules = EditRules::default();
    let g = 0;
    let gs = bp.grids[g].grid_size;
    let armor = if gs == se_core::defs::GridSize::Large { "LargeBlockArmorBlock" } else { "SmallBlockArmorBlock" };
    // freie Zelle oberhalb aller Blöcke
    let top = bp.grids[g].blocks.iter().map(|b| b.min[1]).max().unwrap_or(0) + 5;
    let nb = |x: i32| NewBlock { type_id: "CubeBlock".into(), subtype_id: armor.into(), min: [x, top, 0], orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] };
    bp.place(cat, &rules, g, &[nb(0), nb(1)]).unwrap();
    let n = bp.grids[g].blocks.len();
    bp.remove_blocks(cat, &[(g, vec![0])]).unwrap();
    bp.paint_blocks(&[(g, vec![n - 3])], Some([0.5, 0.0, 0.0]), None).unwrap();
    bp.undo().unwrap(); // ein Schritt im Redo-Stapel
    let src = bp.source_bytes();
    let json = serde_json::to_string(&bp.history).unwrap();

    let mut back = Blueprint::restore(&src, None, serde_json::from_str(&json).unwrap()).unwrap();
    assert!(text(&back) == text(&bp), "Baum weicht ab");
    assert_eq!(back.grids[g].blocks.len(), bp.grids[g].blocks.len());
    assert_eq!(back.name, bp.name);
    // Redo, dann alles zurück bis zur Quelle
    back.redo().unwrap();
    bp.redo().unwrap();
    assert!(text(&back) == text(&bp), "Baum weicht ab");
    while back.undo().is_some() {}
    assert!(text(&back) == text(&Blueprint::parse(&src).unwrap()), "Undo bis zur Quelle weicht ab");
}

#[test]
fn arbeitsstand_wiederherstellen() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::new_empty("Test", se_core::defs::GridSize::Large, Some("tester"), None);
    bp.place(cat, &EditRules::default(), 0, &[NewBlock { type_id: "CubeBlock".into(), subtype_id: "LargeBlockArmorBlock".into(), min: [0, 0, 0], orientation: Orientation::default(), color_mask: [0.0, 0.0, 0.0] }]).unwrap();
    roundtrip(Blueprint::parse(&bp.doc.to_bytes()).unwrap(), cat);
    // echte Blaupause (Ausschnitte im Verlauf zeigen in die Quelle)
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints/Small Grid 2874/bp.sbc");
    if p.is_file() {
        roundtrip(Blueprint::load(&p).unwrap(), cat);
    }
}
