//! Blöcke ersetzen (Phase 44): Paare, Bereich, Maske (Farben, geschützte Blöcke, Grids), andere Größe überspringen,
//! Lage/Drehung/Farbe bleiben, ein Undo-Schritt byte-genau.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock, ReplaceMask, ReplacePair, ReplaceRequest, ReplaceScope};
use se_core::blueprint::orient::Orientation;
use se_core::blueprint::Blueprint;
use se_core::catalog;
use se_core::defs::GridSize;

const BLUE: [f32; 3] = [0.6, 0.2, 0.55];
const RED: [f32; 3] = [0.0, 0.5, 0.5];

fn nb(t: &str, s: &str, min: [i32; 3], color: [f32; 3]) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: color }
}

fn pair(from: &str, to: &str) -> ReplacePair {
    ReplacePair { from: from.into(), to: to.into() }
}

fn subtypes(bp: &Blueprint) -> Vec<String> {
    bp.grids[0].blocks.iter().map(|b| b.subtype.clone()).collect()
}

/// Reihe: 3 leichte Würfel (blau, blau, rot), eine Schräge, ein Förderblock
fn sample() -> (Blueprint, catalog::Catalog) {
    let dir = common::game_data().expect("Spieldaten");
    let cat = catalog::load(&dir, &[]);
    let mut bp = Blueprint::new_empty("Ersetzen", GridSize::Large, None, None);
    let rules = EditRules::default();
    bp.place(&cat, &rules, 0, &[
        nb("CubeBlock", "LargeBlockArmorBlock", [0, 0, 0], BLUE),
        nb("CubeBlock", "LargeBlockArmorBlock", [1, 0, 0], BLUE),
        nb("CubeBlock", "LargeBlockArmorBlock", [2, 0, 0], RED),
        nb("CubeBlock", "LargeBlockArmorSlope", [3, 0, 0], BLUE),
        nb("Conveyor", "LargeBlockConveyor", [4, 0, 0], BLUE),
    ]).unwrap();
    (bp, cat)
}

#[test]
fn leicht_zu_schwer_mit_farbmaske() {
    if common::game_data().is_none() { return; }
    let (mut bp, cat) = sample();
    let before = String::from_utf8(bp.doc.to_bytes()).unwrap();
    let req = ReplaceRequest {
        pairs: vec![pair("CubeBlock/LargeBlockArmorBlock", "CubeBlock/LargeHeavyBlockArmorBlock"), pair("CubeBlock/LargeBlockArmorSlope", "CubeBlock/LargeHeavyBlockArmorSlope")],
        scope: ReplaceScope::All,
        mask: ReplaceMask { colors: vec![RED], ..Default::default() },
    };
    let pre = bp.replace_preview(&cat, &EditRules::default(), &req);
    assert_eq!((pre.replaced, pre.masked), (3, 1));
    assert_eq!(pre.hits, vec![(0, vec![0, 1, 3])]);
    let r = bp.replace_blocks(&cat, &EditRules::default(), &req).unwrap();
    assert_eq!(r.replaced, 3);
    assert_eq!(subtypes(&bp), ["LargeHeavyBlockArmorBlock", "LargeHeavyBlockArmorBlock", "LargeBlockArmorBlock", "LargeHeavyBlockArmorSlope", "LargeBlockConveyor"]);
    // Lage und Farbe bleiben
    assert_eq!(bp.grids[0].blocks[3].min, [3, 0, 0]);
    assert_eq!(bp.grids[0].blocks[1].color_mask, BLUE);
    bp.undo();
    assert_eq!(String::from_utf8(bp.doc.to_bytes()).unwrap(), before);
}

#[test]
fn bereich_schutz_und_groesse() {
    if common::game_data().is_none() { return; }
    let (mut bp, cat) = sample();
    let rules = EditRules::default();
    // nur Auswahl 0..2, Block 1 geschützt
    let req = ReplaceRequest {
        pairs: vec![pair("CubeBlock/LargeBlockArmorBlock", "CubeBlock/LargeHeavyBlockArmorBlock")],
        scope: ReplaceScope::Selection { blocks: vec![(0, vec![0, 1])] },
        mask: ReplaceMask { protect: vec![(0, vec![1])], ..Default::default() },
    };
    let r = bp.replace_blocks(&cat, &rules, &req).unwrap();
    assert_eq!((r.replaced, r.masked), (1, 1));
    assert_eq!(subtypes(&bp)[..3], ["LargeHeavyBlockArmorBlock", "LargeBlockArmorBlock", "LargeBlockArmorBlock"]);
    // anderes Format (großer Frachtcontainer 3×3×3) und kleines Grid werden übersprungen
    let big = ReplaceRequest { pairs: vec![pair("Conveyor/LargeBlockConveyor", "CargoContainer/LargeBlockLargeContainer")], scope: ReplaceScope::All, mask: ReplaceMask::default() };
    let r = bp.replace_preview(&cat, &rules, &big);
    assert_eq!((r.replaced, r.skipped_size), (0, 1));
    let small = ReplaceRequest { pairs: vec![pair("CubeBlock/LargeBlockArmorBlock", "CubeBlock/SmallBlockArmorBlock")], scope: ReplaceScope::All, mask: ReplaceMask::default() };
    assert_eq!(bp.replace_preview(&cat, &rules, &small).skipped_grid_size, 2);
    // Grid ausgeklammert: nichts zu tun
    let masked = ReplaceRequest { pairs: small.pairs.clone(), scope: ReplaceScope::All, mask: ReplaceMask { grids: vec![0], ..Default::default() } };
    assert!(bp.replace_blocks(&cat, &rules, &masked).is_err());
}

#[test]
fn andere_art_behaelt_entity_id() {
    if common::game_data().is_none() { return; }
    let (mut bp, cat) = sample();
    let id_of = |bp: &Blueprint| {
        let s = String::from_utf8(bp.doc.to_bytes()).unwrap();
        let i = s.find("LargeBlockConveyor").or_else(|| s.find("ConveyorTube")).unwrap();
        let rest = &s[i..];
        rest[rest.find("<EntityId>").unwrap() + 10..rest.find("</EntityId>").unwrap()].to_string()
    };
    let old = id_of(&bp);
    // Förderblock → Förderrohr (andere TypeId), Würfel → Förderblock (bekommt eine neue EntityId)
    let req = ReplaceRequest {
        pairs: vec![pair("Conveyor/LargeBlockConveyor", "ConveyorConnector/ConveyorTube"), pair("CubeBlock/LargeBlockArmorSlope", "Conveyor/LargeBlockConveyor")],
        scope: ReplaceScope::All,
        mask: ReplaceMask::default(),
    };
    bp.replace_blocks(&cat, &EditRules::default(), &req).unwrap();
    let s = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert!(s.contains("xsi:type=\"MyObjectBuilder_ConveyorConnector\""), "{s}");
    assert_eq!(bp.grids[0].blocks[4].subtype, "ConveyorTube");
    assert_eq!(bp.grids[0].blocks[3].subtype, "LargeBlockConveyor");
    let tube = &s[s.find("<SubtypeName>ConveyorTube").unwrap()..];
    assert!(tube[..tube.find("</MyObjectBuilder_CubeBlock>").unwrap()].contains(&format!("<EntityId>{old}</EntityId>")));
    assert_eq!(s.matches("<EntityId>").count() - 1, 2, "Grid-Id + zwei Förderblöcke");
}

#[test]
fn passende_ziele() {
    let Some(dir) = common::game_data() else { return };
    let cat = catalog::load(&dir, &[]);
    let list = se_core::blueprint::edit::replace_targets(&cat, &EditRules::default(), "CubeBlock/LargeBlockArmorSlope");
    let heavy = list.iter().find(|t| t.key == "CubeBlock/LargeHeavyBlockArmorSlope").expect("schwere Schräge fehlt");
    assert!(list.len() > 20, "{}", list.len());
    // ähnliche (schwere Rampe) steht ganz oben, große Blöcke (3×3×3) gar nicht
    assert!(list[0].similar, "{:?}", &list[..3]);
    assert!(heavy.similar);
    assert!(!list.iter().any(|t| t.key.ends_with("LargeBlockLargeContainer")));
    let _ = heavy;
}

