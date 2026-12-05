//! Gelenke für die Physik (Phase 31): Rotor verstellen, angedockte Grids ausklammern.

mod common;

use se_core::blueprint::Blueprint;
use se_core::catalog;
use se_core::physics::joints::{links, prepare, JointSetting};

fn grid(pos: [f64; 3], blocks: &str) -> String {
    format!(
        r#"<CubeGrid><EntityId>1</EntityId><PositionAndOrientation><Position x="{}" y="{}" z="{}" /><Forward x="0" y="0" z="-1" /><Up x="0" y="1" z="0" /></PositionAndOrientation>
<GridSizeEnum>Large</GridSizeEnum><CubeBlocks>{blocks}</CubeBlocks><IsStatic>false</IsStatic></CubeGrid>"#,
        pos[0], pos[1], pos[2]
    )
}

fn block(xsi: &str, sub: &str, id: u64, min: [i32; 3], extra: &str) -> String {
    format!(
        r#"<MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_{xsi}"><SubtypeName>{sub}</SubtypeName><EntityId>{id}</EntityId><Min x="{}" y="{}" z="{}" />{extra}</MyObjectBuilder_CubeBlock>"#,
        min[0], min[1], min[2]
    )
}

/// Grid 0: Rotor-Fuß (Oben = +Y) und Verbinder; Grid 1: Rotorkopf + Panzer, 3 m seitlich; Grid 2: angedockt
fn sample() -> Blueprint {
    let g0 = format!(
        "{}{}",
        block("MotorStator", "LargeStator", 100, [0, 0, 0], "<TopBlockId>200</TopBlockId><CurrentAngle>0</CurrentAngle><LimitsActive>false</LimitsActive>"),
        block("ShipConnector", "Connector", 101, [0, 0, 4], "<ConnectedEntityId>300</ConnectedEntityId>")
    );
    let g1 = format!("{}{}", block("MotorRotor", "LargeRotor", 200, [0, 0, 0], ""), block("CubeBlock", "LargeBlockArmorBlock", 201, [1, 0, 0], ""));
    let g2 = block("ShipConnector", "Connector", 300, [0, 0, 0], "<ConnectedEntityId>101</ConnectedEntityId>");
    let xml = format!(
        r#"<?xml version="1.0"?>
<Definitions xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><ShipBlueprints><ShipBlueprint xsi:type="MyObjectBuilder_ShipBlueprintDefinition">
<Id Type="MyObjectBuilder_ShipBlueprintDefinition" Subtype="Gelenk" /><CubeGrids>{}{}{}</CubeGrids></ShipBlueprint></ShipBlueprints></Definitions>"#,
        grid([0.0; 3], &g0),
        grid([3.0, 2.5, 0.0], &g1),
        grid([0.0, 0.0, 15.0], &g2)
    );
    Blueprint::parse(xml.as_bytes()).expect("parsen")
}

#[test]
fn rotor_und_angedockt() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let bp = sample();
    let l = links(&bp, &cat);
    assert_eq!(l.joints.len(), 1, "{l:?}");
    let j = &l.joints[0];
    assert_eq!((j.grid, j.block, j.top_grid, j.kind), (0, 0, 1, "rotate"));
    assert_eq!(l.separate, vec![2]);
    assert_eq!(l.docked, vec![2]);

    // ohne Änderung: Blaupause unverändert geliehen
    let mut notes = Vec::new();
    assert!(matches!(prepare(&bp, &cat, false, &[], &mut notes), std::borrow::Cow::Borrowed(_)));

    // 180°: Ober-Grid liegt auf der anderen Seite der Drehachse (senkrecht durch den Fuß)
    let p = prepare(&bp, &cat, true, &[JointSetting { grid: 0, block: 0, value: 180.0 }], &mut notes);
    let pos = p.grids[1].pose.position;
    assert!((pos[0] + 3.0).abs() < 0.05 && (pos[1] - 2.5).abs() < 1e-6 && pos[2].abs() < 0.05, "{pos:?}");
    assert!((p.grids[1].pose.forward[2] - 1.0).abs() < 1e-9);
    // angedocktes Grid ohne Blöcke, Indizes bleiben
    assert_eq!(p.grids.len(), 3);
    assert!(p.grids[2].blocks.is_empty());
    assert!(!p.grids[1].blocks.is_empty());

    // 90° laut Spiel (CurrentAngle wächst gegen rechtshändig um +Y): +X → +Z
    let p = prepare(&bp, &cat, false, &[JointSetting { grid: 0, block: 0, value: 90.0 }], &mut notes);
    let pos = p.grids[1].pose.position;
    assert!(pos[0].abs() < 0.05 && (pos[2] - 3.0).abs() < 0.05, "{pos:?}");
}
