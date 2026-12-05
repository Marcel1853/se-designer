//! Subgrids (Phase 32): Oberteile anlegen/lösen, Grids trennen und verbinden.

mod common;

use se_core::blueprint::edit::{EditError, EditRules, NewBlock};
use se_core::blueprint::orient::Orientation;
use se_core::blueprint::{Blueprint, Pose};
use se_core::catalog;
use se_core::defs::GridSize;

fn nb(t: &str, s: &str, min: [i32; 3]) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }
}

fn reparse(bp: &Blueprint) -> Blueprint {
    Blueprint::parse(&bp.doc.to_bytes()).expect("wieder lesbar")
}

#[test]
fn oberteile() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Gelenke", GridSize::Large, None, None);
    bp.place(&cat, &rules, 0, &[nb("MotorStator", "LargeStator", [0, 0, 0]), nb("ExtendedPistonBase", "LargePistonBase", [4, 0, 0])]).expect("platzieren");
    assert!(!bp.has_top(0, 0));

    // Rotor: Kopf-Grid am Dummy electric_motor (1×2×1, ModelOffset −1,25 → 0,42 m über dem Grid-Ursprung)
    bp.attach_top(&cat, 0, 0).expect("Rotorkopf");
    assert_eq!(bp.grids.len(), 2);
    assert!(bp.has_top(0, 0));
    let p = bp.grids[1].pose.position;
    assert!(p[0].abs() < 1e-3 && (p[1] - 0.42).abs() < 0.01 && p[2].abs() < 1e-3, "{p:?}");
    assert_eq!(bp.grids[1].blocks[0].def_id().type_id, "MotorRotor");
    assert!(matches!(bp.attach_top(&cat, 0, 0), Err(EditError::TopExists)));

    // Kolben: Kopf am Dummy TopBlock der Unterteile (1×3×1, ModelOffset −1,25, TopBlock 1,41 m)
    bp.attach_top(&cat, 0, 1).expect("Kolbenkopf");
    let p = bp.grids[2].pose.position;
    assert!((p[0] - 10.0).abs() < 1e-3 && (p[1] - 2.66).abs() < 0.01, "{p:?}");
    assert_eq!(bp.grids[2].blocks[0].def_id().type_id, "PistonTop");

    // Physik sieht beide Gelenke; nach erneutem Lesen bleibt alles erhalten
    let again = reparse(&bp);
    let links = se_core::physics::joints::links(&again, &cat);
    assert_eq!(links.joints.len(), 2, "{links:?}");
    assert!(links.separate.is_empty());

    // Lösen: Verbindung weg, Grid bleibt; Undo stellt sie wieder her
    bp.detach_top(0, 0).expect("lösen");
    assert!(!bp.has_top(0, 0));
    assert_eq!(bp.grids.len(), 3);
    bp.undo();
    assert!(bp.has_top(0, 0));
    // Undo des Anlegens entfernt das Grid
    bp.undo();
    assert_eq!(bp.grids.len(), 2);
    assert!(matches!(bp.attach_top(&cat, 0, 5), Err(EditError::NoSuchBlock)));

    // Scharniere und erweiterte Rotoren finden ihr Oberteil ebenso
    for (t, s) in [("MotorAdvancedStator", "LargeHinge"), ("MotorAdvancedStator", "LargeAdvancedStator"), ("MotorStator", "SmallStator")] {
        let def = &cat.blocks.get(&se_core::defs::DefId::new(t, s)).expect(s).0;
        assert!(se_core::blueprint::edit::top_def(&cat, def).is_some(), "{s}");
    }
}

#[test]
fn trennen_und_verbinden() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Grids", GridSize::Large, None, None);
    bp.place(&cat, &rules, 0, &[nb("CubeBlock", "LargeBlockArmorBlock", [0, 0, 0]), nb("CubeBlock", "LargeBlockArmorBlock", [1, 0, 0]), nb("CubeBlock", "LargeBlockArmorBlock", [2, 0, 0])]).expect("platzieren");
    assert!(matches!(bp.split_blocks(&cat, 0, &[0, 1, 2]), Err(EditError::WholeGrid)));
    let g = bp.split_blocks(&cat, 0, &[2]).expect("trennen");
    assert_eq!((g, bp.grids.len()), (1, 2));
    assert_eq!((bp.grids[0].blocks.len(), bp.grids[1].blocks.len()), (2, 1));
    assert_eq!(bp.grids[1].blocks[0].min, [2, 0, 0]);
    assert_eq!(reparse(&bp).grids.len(), 2);

    // zurück verbinden: gleiche Zelle
    let r = bp.merge_grids(&cat, 1, 0).expect("verbinden");
    assert_eq!(bp.grids.len(), 1);
    assert_eq!(r.blocks, vec![2]);
    assert_eq!(bp.grids[0].blocks[2].min, [2, 0, 0]);
    bp.undo();
    assert_eq!(bp.grids.len(), 2);
}

#[test]
fn raster_abbildung() {
    use se_core::blueprint::edit::cell_map;
    let a = Pose::default();
    // um 90° um Y gedreht, 2 Zellen in x verschoben
    let b = Pose { position: [5.0, 0.0, 0.0], forward: [-1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0] };
    let (rot, t) = cell_map(&b, &a, 2.5).expect("passt");
    assert_eq!(t, [2, 0, 0]);
    // b-Vorwärts (−Z lokal) zeigt in a nach −X
    assert_eq!(rot.apply([0, 0, -1]), [-1, 0, 0]);
    // halbe Zelle daneben oder schräg: passt nicht
    assert!(cell_map(&Pose { position: [1.25, 0.0, 0.0], ..Pose::default() }, &a, 2.5).is_none());
    let h = std::f64::consts::FRAC_1_SQRT_2;
    assert!(cell_map(&Pose { forward: [0.0, -h, -h], up: [0.0, h, -h], ..Pose::default() }, &a, 2.5).is_none());
}
