//! Ausschneiden und Überschreiben beim Verschieben/Einfügen (Phase 46): ein Undo-Schritt, Undo stellt alles
//! byte-genau wieder her, Räder ersetzter Aufhängungen verschwinden mit.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::{Dir6, Mat3, Orientation};
use se_core::blueprint::Blueprint;
use se_core::catalog;
use se_core::defs::GridSize;

fn nb(t: &str, s: &str, min: [i32; 3], orientation: Orientation) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation, color_mask: [0.0, -0.8, 0.55] }
}

fn armor(min: [i32; 3]) -> NewBlock {
    nb("CubeBlock", "LargeBlockArmorBlock", min, Orientation::default())
}

fn subtypes(bp: &Blueprint, grid: usize) -> Vec<String> {
    bp.grids[grid].blocks.iter().map(|b| b.subtype.clone()).collect()
}

#[test]
fn verschieben_ueberschreibt_und_undo() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Überschreiben", GridSize::Large, None, None);
    bp.place(&cat, &rules, 0, &[armor([0, 0, 0]), armor([1, 0, 0]), armor([2, 0, 0])]).unwrap();
    let before = bp.doc.to_bytes();
    // normales Verschieben scheitert an der belegten Zelle
    assert!(bp.move_blocks(&cat, 0, &[2], [-1, 0, 0]).is_err());
    let (g, r) = bp.move_blocks_over(&cat, 0, &[2], [-1, 0, 0]).unwrap();
    assert_eq!((g, r.overwritten), (0, 1));
    assert_eq!(bp.grids[0].blocks.len(), 2);
    assert_eq!(r.blocks, vec![1], "der bewegte Block rückt um den entfernten nach vorn");
    assert_eq!(bp.grids[0].blocks[1].min, [1, 0, 0]);
    // ein Undo-Schritt
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
    // ohne Hindernis wie move_blocks
    let (_, r) = bp.move_blocks_over(&cat, 0, &[2], [1, 0, 0]).unwrap();
    assert_eq!(r.overwritten, 0);
}

#[test]
fn einfuegen_ueberschreibt_aufhaengung_samt_rad() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Überschreiben", GridSize::Large, None, None);
    let list: Vec<_> = (0..3).map(|z| armor([0, 0, z])).collect();
    bp.place(&cat, &rules, 0, &list).unwrap();
    let up = Orientation { forward: Dir6::Up, up: Dir6::Right };
    let down = Orientation { forward: Dir6::Down, up: Dir6::Right };
    bp.place(&cat, &rules, 0, &[nb("MotorSuspension", "Suspension3x3", [1, 0, 0], up)]).unwrap();
    bp.place(&cat, &rules, 0, &[nb("MotorSuspension", "Suspension3x3", [1, 0, 2], down)]).unwrap();
    assert_eq!(bp.grids.len(), 3, "zwei Räder");
    let before = bp.doc.to_bytes();
    // die richtig herum sitzende Aufhängung kopieren und über die verkehrte legen
    let clip = bp.copy_blocks(&cat, 0, &[3]).unwrap();
    let min2 = bp.grids[0].blocks[4].min;
    let (g, r) = bp.paste_over(&cat, &rules, 0, &clip, min2, Mat3::IDENTITY, false).unwrap();
    assert_eq!((g, r.overwritten), (0, 1));
    assert_eq!(bp.grids.len(), 3, "altes Rad weg, neues dran");
    let o: Vec<_> = bp.grids[0].blocks.iter().filter(|b| b.subtype == "Suspension3x3").map(|b| b.orientation.forward).collect();
    assert_eq!(o, vec![Dir6::Up, Dir6::Up]);
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
}

#[test]
fn ausschneiden_ein_schritt() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Ausschneiden", GridSize::Large, None, None);
    bp.place(&cat, &rules, 0, &[armor([0, 0, 0]), armor([1, 0, 0])]).unwrap();
    bp.place(&cat, &rules, 0, &[nb("MotorSuspension", "Suspension3x3", [2, 0, 0], Orientation { forward: Dir6::Up, up: Dir6::Right })]).unwrap();
    let before = bp.doc.to_bytes();
    let clip = bp.cut_blocks(&cat, 0, &[1, 2]).unwrap();
    assert_eq!(clip.items.len(), 2);
    assert_eq!(subtypes(&bp, 0), ["LargeBlockArmorBlock"]);
    assert_eq!(bp.grids.len(), 1, "Rad ging mit");
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
    // wieder einfügen: Rad entsteht neu
    bp.cut_blocks(&cat, 0, &[1, 2]).unwrap();
    bp.paste(&cat, &rules, 0, &clip, [1, 0, 0], Mat3::IDENTITY).unwrap();
    assert_eq!(bp.grids.len(), 2);
}

#[test]
fn frei_eingefuegt_und_lose_teile() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let strict = EditRules { check_mounts: true, ..EditRules::default() };
    let mut bp = Blueprint::new_empty("Lose", GridSize::Large, None, None);
    bp.place(&cat, &strict, 0, &[armor([0, 0, 0]), armor([1, 0, 0])]).unwrap();
    assert_eq!(bp.loose_parts(&cat), 0);
    let clip = bp.copy_blocks(&cat, 0, &[0]).unwrap();
    let id = Mat3([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    // mit Montagepunkt-Prüfung: Einfügen ins Leere wird abgelehnt
    assert!(bp.paste(&cat, &strict, 0, &clip, [5, 0, 0], id).is_err());
    // frei (Prüfung aus): geht, ergibt ein loses Teil
    bp.paste(&cat, &EditRules::default(), 0, &clip, [5, 0, 0], id).unwrap();
    assert_eq!(bp.parts_of(&cat, 0), 2);
    assert_eq!(bp.loose_parts(&cat), 1);
    // angesetzt: wieder ein Stück
    bp.place(&cat, &strict, 0, &[armor([2, 0, 0]), armor([3, 0, 0]), armor([4, 0, 0])]).unwrap();
    assert_eq!(bp.loose_parts(&cat), 0);
}
