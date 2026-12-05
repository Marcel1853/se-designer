//! Förderweg erweitert (Phase 42): Rohrart, Abzweigungen (T-Stück/Weiche), mehrere Ziele, durch Wände.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::Orientation;
use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use se_core::conveyor::route::{OpenSide, RouteOptions};
use se_core::conveyor::tubes::pieces;
use se_core::defs::GridSize;

fn nb(t: &str, s: &str, min: [i32; 3]) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }
}

fn junction(min: [i32; 3]) -> NewBlock {
    nb("Conveyor", "LargeBlockConveyor", min)
}

/// Alle Förderblöcke in einem Netz, keine Lücken
fn connected(bp: &Blueprint, cat: &Catalog) {
    let n = bp.conveyor_net(cat, 0).unwrap();
    let nets: std::collections::HashSet<i32> = n.net.iter().copied().filter(|v| *v >= 0).collect();
    assert_eq!(nets.len(), 1, "Netze {:?}", n.nets);
    assert!(n.gaps.is_empty(), "{:?}", n.gaps);
}

fn subtypes(bp: &Blueprint) -> Vec<String> {
    bp.grids[0].blocks.iter().map(|b| b.subtype.clone()).collect()
}

#[test]
fn stuecke_aus_den_spieldaten() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let all = pieces(&cat, &EditRules::default(), GridSize::Large);
    let get = |s: &str| all.iter().find(|p| p.id.subtype_id == s).unwrap_or_else(|| panic!("{s} fehlt"));
    let tube = get("ConveyorTube");
    assert!(tube.is_straight() && !tube.reinforced, "{tube:?}");
    let duct = get("ConveyorTubeDuct");
    assert!(duct.is_straight() && duct.reinforced, "{duct:?}");
    // verstärkte Förderleitung: genau eine offene Seite (Rückseite, laut Montagepunkten)
    assert_eq!(duct.open, vec![[0, 0, 1]], "{duct:?}");
    assert!(get("ConveyorTubeDuctCurved").is_curve());
    assert_eq!(get("ConveyorTubeT").ports.len(), 3);
    assert_eq!(get("LargeBlockConveyor").ports.len(), 6);
}

#[test]
fn rohrart_waehlen() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Art", GridSize::Large, None, None);
    bp.place(&cat, &rules, 0, &[junction([0, 0, 0]), junction([4, 2, 0])]).unwrap();
    let opts = RouteOptions { straight: Some("ConveyorTubeDuct".into()), curve: Some("ConveyorTubeDuctCurved".into()), open_side: OpenSide::Up, ..Default::default() };
    let r = bp.conveyor_route_multi(&cat, &rules, 0, &[0, 1], &opts).expect("Weg");
    assert!(r.tubes >= 5);
    let s = subtypes(&bp);
    assert!(s[2..].iter().all(|x| x.starts_with("ConveyorTubeDuct")), "{s:?}");
    connected(&bp, &cat);
    // offene Seite oben: bei waagerechten geraden Stücken zeigt die offene Seite nach +Y
    let all = pieces(&cat, &rules, GridSize::Large);
    let duct = all.iter().find(|p| p.id.subtype_id == "ConveyorTubeDuct").unwrap();
    let mut checked = 0;
    for b in bp.grids[0].blocks.iter().filter(|b| b.subtype == "ConveyorTubeDuct") {
        if duct.ports.iter().all(|&d| b.orientation.rotate(d)[1] == 0) {
            assert_eq!(b.orientation.rotate(duct.open[0]), [0, 1, 0], "{b:?}");
            checked += 1;
        }
    }
    assert!(checked > 0);
}

#[test]
fn abzweig_macht_t_stueck() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("T", GridSize::Large, None, None);
    bp.place(&cat, &rules, 0, &[junction([0, 0, 0]), junction([6, 0, 0])]).unwrap();
    bp.conveyor_route(&cat, &rules, 0, 0, 1).expect("Weg");
    // gerades Rohr in der Mitte der Leitung, neues Ziel seitlich
    let mid = bp.grids[0].blocks.iter().position(|b| b.min == [3, 0, 0]).expect("Rohr bei x = 3");
    assert_eq!(bp.grids[0].blocks[mid].subtype, "ConveyorTube");
    bp.place(&cat, &rules, 0, &[junction([3, 0, 4])]).unwrap();
    let c = bp.grids[0].blocks.len() - 1;
    let undo_before = bp.history.undo.len();
    let r = bp.conveyor_route_multi(&cat, &rules, 0, &[mid, c], &RouteOptions::default()).expect("Abzweig");
    assert_eq!(r.branches, 1);
    let at = bp.grids[0].blocks.iter().find(|b| b.min == [3, 0, 0]).unwrap();
    assert_eq!(at.subtype, "ConveyorTubeT", "aus dem geraden Rohr wird ein T-Stück");
    connected(&bp, &cat);
    // ein Undo-Schritt: altes Rohr wieder da
    assert_eq!(bp.history.undo.len(), undo_before + 1);
    bp.undo();
    assert_eq!(bp.grids[0].blocks.iter().find(|b| b.min == [3, 0, 0]).unwrap().subtype, "ConveyorTube");
}

#[test]
fn mehrere_ziele_von_norden() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Kreuz", GridSize::Large, None, None);
    // Norden, Westen, Osten, Süden
    bp.place(&cat, &rules, 0, &[junction([0, 0, -6]), junction([-6, 0, 0]), junction([6, 0, 0]), junction([0, 0, 6])]).unwrap();
    let n = bp.grids[0].blocks.len();
    let r = bp.conveyor_route_multi(&cat, &rules, 0, &[0, 1, 2, 3], &RouteOptions::default()).expect("Verteilen");
    println!("Rohre {}, Abzweige {}", r.tubes, r.branches);
    assert!(r.branches >= 1, "mindestens eine Abzweigung");
    connected(&bp, &cat);
    bp.undo();
    assert_eq!(bp.grids[0].blocks.len(), n, "ein Undo-Schritt");
}

/// Hohler Panzerwürfel (außen 7 × 5 × 7), ein Förderblock innen, einer außen
fn box_with_inside(cat: &Catalog, rules: &EditRules) -> Blueprint {
    let mut bp = Blueprint::new_empty("Raum", GridSize::Large, None, None);
    let mut blocks = Vec::new();
    for x in 0..7 {
        for y in 0..5 {
            for z in 0..7 {
                if x == 0 || x == 6 || y == 0 || y == 4 || z == 0 || z == 6 {
                    blocks.push(nb("CubeBlock", "LargeBlockArmorBlock", [x, y, z]));
                }
            }
        }
    }
    blocks.push(junction([3, 1, 3]));
    blocks.push(junction([10, 1, 3]));
    bp.place(cat, rules, 0, &blocks).unwrap();
    bp
}

#[test]
fn durch_die_wand_nur_eingeschaltet() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let rules = EditRules::default();
    let mut bp = box_with_inside(&cat, &rules);
    let n = bp.grids[0].blocks.len();
    let (inside, outside) = (n - 2, n - 1);
    let rooms = se_core::air::analyze(&bp, &cat, false).grids[0].rooms.len();
    assert_eq!(rooms, 1);
    // aus: der Raum ist rundum zu → kein Weg, nichts geändert
    assert!(bp.conveyor_route_multi(&cat, &rules, 0, &[inside, outside], &RouteOptions::default()).is_err());
    assert_eq!(bp.grids[0].blocks.len(), n);
    // an: Wandblock wird zur verstärkten Förderleitung, offene Seite zum Raum
    let opts = RouteOptions { through_walls: true, ..Default::default() };
    let r = bp.conveyor_route_multi(&cat, &rules, 0, &[inside, outside], &opts).expect("durch die Wand");
    assert_eq!(r.walls_replaced, 1, "{r:?}");
    let wall = bp.grids[0].blocks.iter().find(|b| b.min == [6, 1, 3]).expect("Zelle in der Wand");
    assert_eq!(wall.subtype, "ConveyorTubeDuct");
    connected(&bp, &cat);
    // Leitung von innen nach draußen: Rohr-Anschlüsse sind nicht dicht → Hinweis
    assert!(r.air_worse);
}
