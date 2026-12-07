//! Leere Grids (Phase 43): Wer alle Blöcke eines Grids löscht, entfernt das Grid gleich mit (im selben Undo-Schritt),
//! sonst ließe sich die Blaupause nicht speichern. Das letzte Grid bleibt immer stehen.

use se_core::blueprint::Blueprint;
use se_core::catalog::Catalog;

fn grid(name: &str, blocks: usize) -> String {
    let b = "          <MyObjectBuilder_CubeBlock xsi:type=\"MyObjectBuilder_CubeBlock\">\n            <SubtypeName>LargeBlockArmorBlock</SubtypeName>\n          </MyObjectBuilder_CubeBlock>\n";
    format!("      <CubeGrid>\n        <GridSizeEnum>Large</GridSizeEnum>\n        <CubeBlocks>\n{}        </CubeBlocks>\n        <DisplayName>{name}</DisplayName>\n      </CubeGrid>\n", b.repeat(blocks))
}

fn bp(grids: &[(&str, usize)]) -> (Blueprint, String) {
    let xml = format!(
        "<?xml version=\"1.0\"?>\n<Definitions xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n  <ShipBlueprints>\n    <ShipBlueprint>\n      <CubeGrids>\n{}      </CubeGrids>\n    </ShipBlueprint>\n  </ShipBlueprints>\n</Definitions>\n",
        grids.iter().map(|(n, b)| grid(n, *b)).collect::<String>()
    );
    (Blueprint::parse(xml.as_bytes()).unwrap(), xml)
}

fn names(bp: &Blueprint) -> Vec<String> {
    bp.grids.iter().map(|g| g.display_name.clone().unwrap_or_default()).collect()
}

#[test]
fn geleertes_grid_verschwindet() {
    let cat = Catalog::default();
    let (mut b, xml) = bp(&[("Station", 1), ("Schiff", 2), ("Miner", 1)]);
    // Station und Miner ganz löschen: übrig bleibt nur das Schiff, und es lässt sich speichern
    b.remove_blocks(&cat, &[(0, vec![0]), (2, vec![0])]).unwrap();
    assert_eq!(names(&b), ["Schiff"]);
    assert!(b.empty_grids().is_empty());
    // ein Undo-Schritt stellt alles byte-genau wieder her
    b.undo();
    assert_eq!(names(&b), ["Station", "Schiff", "Miner"]);
    assert_eq!(String::from_utf8(b.doc.to_bytes()).unwrap(), xml);
}

#[test]
fn letztes_grid_bleibt() {
    let cat = Catalog::default();
    let (mut b, _) = bp(&[("Schiff", 1)]);
    b.remove_blocks(&cat, &[(0, vec![0])]).unwrap();
    assert_eq!(b.grids.len(), 1);
    assert_eq!(b.empty_grids(), [0]);
    assert_eq!(b.remove_empty_grids(), 0);
}

#[test]
fn leere_grids_nachtraeglich_entfernen() {
    let (mut b, _) = bp(&[("Schiff", 1), ("Leer", 0), ("Auch leer", 0)]);
    assert_eq!(b.empty_grids(), [1, 2]);
    assert_eq!(b.remove_empty_grids(), 2);
    assert_eq!(names(&b), ["Schiff"]);
    b.undo();
    assert_eq!(b.grids.len(), 3);
}

#[test]
fn grid_loeschen_und_undo() {
    let (mut b, xml) = bp(&[("Station", 1), ("Schiff", 2), ("Miner", 1)]);
    b.delete_grid(1).unwrap();
    assert_eq!(names(&b), ["Station", "Miner"]);
    b.undo();
    assert_eq!(String::from_utf8(b.doc.to_bytes()).unwrap(), xml);
    // das letzte Grid bleibt
    let (mut one, _) = bp(&[("Allein", 1)]);
    assert!(one.delete_grid(0).is_err());
    assert!(b.delete_grid(9).is_err());
}

#[test]
fn grid_umbenennen() {
    let (mut b, xml) = bp(&[("Static Grid 7451", 1), ("Schiff", 1)]);
    b.rename_grid(0, "  Crazy <Schiff> & Co ").unwrap();
    assert_eq!(names(&b)[0], "Crazy <Schiff> & Co");
    let out = String::from_utf8(b.doc.to_bytes()).unwrap();
    assert!(out.contains("<DisplayName>Crazy &lt;Schiff&gt; &amp; Co</DisplayName>"));
    // Ein Undo-Schritt, byte-genau zurück; leerer Name wird abgelehnt
    assert!(b.rename_grid(0, "   ").is_err());
    b.undo();
    assert_eq!(String::from_utf8(b.doc.to_bytes()).unwrap(), xml);
}

#[test]
fn grid_ohne_namen_bekommt_einen() {
    let xml = "<?xml version=\"1.0\"?>\n<Definitions>\n  <ShipBlueprints>\n    <ShipBlueprint>\n      <CubeGrids>\n      <CubeGrid>\n        <GridSizeEnum>Large</GridSizeEnum>\n        <CubeBlocks>\n          <MyObjectBuilder_CubeBlock>\n            <SubtypeName>LargeBlockArmorBlock</SubtypeName>\n          </MyObjectBuilder_CubeBlock>\n        </CubeBlocks>\n        <IsStatic>true</IsStatic>\n      </CubeGrid>\n      </CubeGrids>\n    </ShipBlueprint>\n  </ShipBlueprints>\n</Definitions>\n";
    let mut b = Blueprint::parse(xml.as_bytes()).unwrap();
    b.rename_grid(0, "Neu").unwrap();
    let out = String::from_utf8(b.doc.to_bytes()).unwrap();
    assert!(out.contains("</CubeBlocks>\n        <DisplayName>Neu</DisplayName>\n        <IsStatic>"), "{out}");
    assert_eq!(names(&b), ["Neu"]);
}
