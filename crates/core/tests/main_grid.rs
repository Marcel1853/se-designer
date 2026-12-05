//! Hauptgrid festlegen (Phase 41): Reihenfolge, Undo byte-genau, nichts geht verloren.

use se_core::blueprint::Blueprint;
use std::path::PathBuf;

fn grid(name: &str, statik: bool) -> String {
    format!("      <CubeGrid>\n        <GridSizeEnum>Large</GridSizeEnum>\n        <IsStatic>{statik}</IsStatic>\n        <CubeBlocks>\n          <MyObjectBuilder_CubeBlock xsi:type=\"MyObjectBuilder_CubeBlock\">\n            <SubtypeName>LargeBlockArmorBlock</SubtypeName>\n          </MyObjectBuilder_CubeBlock>\n        </CubeBlocks>\n        <DisplayName>{name}</DisplayName>\n      </CubeGrid>\n")
}

fn names(bp: &Blueprint) -> Vec<String> {
    bp.grids.iter().map(|g| g.display_name.clone().unwrap_or_default()).collect()
}

#[test]
fn grid_an_erste_stelle() {
    let xml = format!(
        "<?xml version=\"1.0\"?>\n<Definitions xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n  <ShipBlueprints>\n    <ShipBlueprint>\n      <CubeGrids>\n{}{}{}      </CubeGrids>\n    </ShipBlueprint>\n  </ShipBlueprints>\n</Definitions>\n",
        grid("Miner", false), grid("Schiff", false), grid("Station", true)
    );
    let mut bp = Blueprint::parse(xml.as_bytes()).unwrap();
    let before = bp.doc.to_bytes();
    bp.set_main_grid(2).unwrap();
    assert_eq!(names(&bp), ["Station", "Miner", "Schiff"]);
    assert!(bp.grids[0].is_static, "Grids neu gelesen");
    assert_eq!(bp.doc.to_bytes().len(), before.len(), "nichts verloren, Leerraum gleich");
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
    bp.set_main_grid(0).unwrap();
    assert!(!bp.can_undo(), "Grid 0 ändert nichts");
    assert!(bp.set_main_grid(3).is_err());
}

/// Echte Blaupause (Testkopie): „Crazy Station“ nach vorn, alle Blöcke und EntityIds bleiben
#[test]
fn station_aus_testkopie() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints/Small Grid 2874/bp.sbc");
    let Ok(bytes) = std::fs::read(&p) else { return };
    let mut bp = Blueprint::parse(&bytes).unwrap();
    let idx = (0..bp.grids.len()).find(|&g| names(&bp)[g] == "Crazy Station").expect("Crazy Station");
    let ids = |b: &Blueprint| {
        let s = String::from_utf8(b.doc.to_bytes()).unwrap();
        let mut v: Vec<String> = s.match_indices("<EntityId>").map(|(i, _)| s[i..].split('<').nth(1).unwrap().to_string()).collect();
        v.sort();
        v
    };
    let (count, before_ids) = (bp.block_count(), ids(&bp));
    bp.set_main_grid(idx).unwrap();
    assert_eq!(names(&bp)[0], "Crazy Station");
    assert_eq!((bp.block_count(), ids(&bp)), (count, before_ids));
    assert!(bp.grids[0].is_static);
}
