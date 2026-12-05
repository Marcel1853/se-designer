//! Förder-Netz (Phase 27): Anschlüsse aus den Modell-Dummies, Netze und Lücken.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::Orientation;
use se_core::blueprint::Blueprint;
use se_core::catalog;
use se_core::conveyor::{ports::block_ports, NO_PORTS};
use se_core::defs::{DefId, GridSize};

fn nb(t: &str, s: &str, min: [i32; 3]) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }
}

#[test]
fn netz_und_luecken() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    // Förderblock: Anschlüsse in alle sechs Richtungen
    let ports = block_ports(&cat, &DefId::new("Conveyor", "LargeBlockConveyor"), 2.5).expect("Modell");
    let mut dirs: Vec<[i32; 3]> = ports.iter().map(|p| p.dir).collect();
    dirs.sort();
    assert_eq!(dirs.len(), 6, "{ports:?}");
    let mut bp = Blueprint::new_empty("Netz", GridSize::Large, None, None);
    let rules = EditRules::default();
    bp.place(&cat, &rules, 0, &[
        nb("Conveyor", "LargeBlockConveyor", [0, 0, 0]),
        nb("Conveyor", "LargeBlockConveyor", [1, 0, 0]),
        nb("CubeBlock", "LargeBlockArmorBlock", [0, 1, 0]),
        nb("ConveyorConnector", "ConveyorTube", [0, 0, 1]),
        nb("Conveyor", "LargeBlockConveyor", [5, 0, 0]),
    ]).expect("platzieren");
    let n = bp.conveyor_net(&cat, 0).unwrap();
    // zwei Förderblöcke nebeneinander: ein Netz; der einzelne weiter weg: eigenes Netz
    assert_eq!(n.net[0], n.net[1]);
    assert_ne!(n.net[0], n.net[3]);
    assert_eq!(n.nets[0], 2);
    assert_eq!(n.net[2], NO_PORTS);
    // Anschluss nach oben zeigt auf den Panzerblock: frei, keine Lücke
    assert!(!n.gaps.iter().any(|g| g.other == 2), "{:?}", n.gaps);
    // Rohr (Anschlüsse oben/unten) seitlich am Förderblock: dessen Anschluss nach hinten findet kein Gegenstück
    assert!(n.gaps.iter().any(|g| g.block == 0 && g.other == 3 && g.reason == "blocked" && g.dir == [0, 0, 1]), "{:?}", n.gaps);
}

/// Testkopie aus private/ (fehlt sie, wird übersprungen): Netze je Grid lassen sich berechnen
#[test]
fn testkopie() {
    let Some(dir) = common::game_data() else { return };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints/workshop-2923012732 Theta Outpost/bp.sbc");
    if !path.is_file() {
        return;
    }
    let cat = catalog::load(&dir, &[]);
    let bp = Blueprint::load(&path).expect("laden");
    for gi in 0..bp.grids.len() {
        let n = bp.conveyor_net(&cat, gi).unwrap();
        let unknown = n.net.iter().filter(|v| **v == se_core::conveyor::UNKNOWN).count();
        for g in n.gaps.iter().take(4) {
            let name = |b: usize| bp.grids[gi].blocks[b].def_id().subtype_id;
            eprintln!("  Lücke {} → {} ({})", name(g.block), name(g.other), g.reason);
        }
        eprintln!("Grid {gi}: {} Blöcke, Netze {:?}, Lücken {} ({:?}), frei {}, unbekannt {unknown}", n.net.len(), &n.nets[..n.nets.len().min(6)], n.gaps.len(),
            n.gaps.iter().take(3).map(|g| (g.block, g.other, g.reason)).collect::<Vec<_>>(), n.open);
        assert_eq!(n.nets.iter().sum::<usize>(), n.net.iter().filter(|v| **v >= 0).count());
    }
}

/// Phase 34: Förderweg zwischen zwei Blöcken legen – danach ein Netz, Rohre gerade und als Kurve
#[test]
fn foerderweg_legen() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let all = se_core::conveyor::tubes::pieces(&cat, &EditRules::default(), GridSize::Large);
    let (straight, curve) = se_core::conveyor::tubes::pair(&all, false, (None, None), false).expect("Rohre");
    println!("gerade {:?}, Kurve {:?}", straight.id, curve.id);
    let mut bp = Blueprint::new_empty("Weg", GridSize::Large, None, None);
    let rules = EditRules::default();
    bp.place(&cat, &rules, 0, &[nb("Conveyor", "LargeBlockConveyor", [0, 0, 0]), nb("Conveyor", "LargeBlockConveyor", [4, 2, 0])]).expect("platzieren");
    let n = bp.conveyor_net(&cat, 0).unwrap();
    assert_ne!(n.net[0], n.net[1]);
    let r = bp.conveyor_route(&cat, &rules, 0, 0, 1).expect("Weg");
    // je nach gewähltem Anschluss 5 oder 6 Rohre
    assert!(r.blocks.len() >= 5 && r.blocks.len() <= 6, "{}", r.blocks.len());
    let n = bp.conveyor_net(&cat, 0).unwrap();
    assert_eq!(n.net[0], n.net[1], "verbunden");
    assert!(n.gaps.is_empty(), "{:?}", n.gaps);
    let kinds: std::collections::HashSet<String> = bp.grids[0].blocks.iter().map(|b| b.subtype.clone()).collect();
    assert!(kinds.contains(&straight.id.subtype_id) && kinds.contains(&curve.id.subtype_id), "{kinds:?}");
    // ein Undo-Schritt
    bp.undo();
    assert_eq!(bp.grids[0].blocks.len(), 2);
}
