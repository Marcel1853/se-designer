//! Funktionsgruppen (Phase 25) aus den Kategorien des Baumenüs.

mod common;

use se_core::blueprint::view::build_view;
use se_core::blueprint::Blueprint;
use se_core::catalog;
use se_core::defs::GridSize;

#[test]
fn gruppen_aus_spielkategorien() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let map = cat.function_map();
    assert_eq!(map.get("CubeBlock/LargeBlockArmorBlock"), Some(&"armor"));
    assert_eq!(map.get("Reactor/LargeBlockLargeGenerator"), Some(&"power"));
    assert_eq!(map.get("BatteryBlock/LargeBlockBatteryBlock"), Some(&"power"));
    assert_eq!(map.get("Thrust/LargeBlockLargeThrust"), Some(&"propulsion"));
    assert_eq!(map.get("Conveyor/LargeBlockConveyor"), Some(&"logistics"));
    assert_eq!(map.get("InteriorTurret/LargeInteriorTurret"), Some(&"weapons"));
    assert_eq!(map.get("Cockpit/LargeBlockCockpit"), Some(&"control"));
    // Namen kommen aus der Spiel-Lokalisierung
    let rows = cat.function_rows();
    assert!(rows.iter().all(|r| r.name.as_ref().is_some_and(|n| !n.de.is_empty() && !n.en.is_empty())), "{rows:?}");

    // in der Ansicht je Definition
    let mut bp = Blueprint::new_empty("F", GridSize::Large, None, None);
    let rules = se_core::blueprint::edit::EditRules::default();
    let nb = |t: &str, s: &str, x: i32| se_core::blueprint::edit::NewBlock {
        type_id: t.into(), subtype_id: s.into(), min: [x, 0, 0], orientation: Default::default(), color_mask: [0.0, -0.8, 0.55],
    };
    bp.place(&cat, &rules, 0, &[nb("CubeBlock", "LargeBlockArmorBlock", 0), nb("Reactor", "LargeBlockSmallGenerator", 1)]).expect("platzieren");
    let v = build_view(&bp, &cat);
    let f: Vec<&str> = v.defs.iter().map(|d| d.function).collect();
    assert!(f.contains(&"armor") && f.contains(&"power"), "{f:?}");
}
