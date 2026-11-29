//! Blockeinstellungen und Gruppen (Phase 6): ändern, zurücknehmen, speichern und wieder lesen.

mod common;

use se_core::blueprint::edit::SettingsChange;
use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use std::path::PathBuf;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

/// Programmierblock ohne ComponentContainer, Name und Skript
const BP: &str = r#"<?xml version="1.0"?>
<Definitions xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <ShipBlueprints>
    <ShipBlueprint xsi:type="MyObjectBuilder_ShipBlueprintDefinition">
      <Id Type="MyObjectBuilder_ShipBlueprintDefinition" Subtype="Test" />
      <CubeGrids>
        <CubeGrid>
          <GridSizeEnum>Large</GridSizeEnum>
          <CubeBlocks>
            <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_MyProgrammableBlock">
              <SubtypeName>LargeProgrammableBlock</SubtypeName>
              <Min x="0" y="0" z="0" />
              <ShareMode>Faction</ShareMode>
              <ShowInTerminal>true</ShowInTerminal>
              <Enabled>true</Enabled>
              <Storage />
            </MyObjectBuilder_CubeBlock>
            <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_CubeBlock">
              <SubtypeName>LargeBlockArmorBlock</SubtypeName>
              <Min x="1" y="0" z="0" />
            </MyObjectBuilder_CubeBlock>
          </CubeBlocks>
        </CubeGrid>
      </CubeGrids>
    </ShipBlueprint>
  </ShipBlueprints>
</Definitions>"#;

const SCRIPT: &str = "// Größe < 10 && \"Test\"\nvoid Main(string a) { Echo(a); }\n";

#[test]
fn einstellungen_neu_anlegen_und_zuruecknehmen() {
    let mut bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let original = bp.doc.to_bytes();
    let s = bp.block_settings(0, 0).unwrap();
    assert!(s.programmable && s.custom_name.is_none() && s.custom_data.is_none() && s.program.is_none());

    let change = SettingsChange {
        custom_name: Some("Haupt-PB <1>".into()),
        custom_data: Some("[Konfig]\nÜberall=ja & nein".into()),
        program: Some(SCRIPT.into()),
        default_argument: Some("setup".into()),
        clear_storage: false,
    };
    bp.set_block_settings(0, 0, &change).unwrap();
    // gespeichert und neu gelesen: alles wieder da
    let bytes = bp.doc.to_bytes();
    let again = Blueprint::parse(&bytes).unwrap();
    let s = again.block_settings(0, 0).unwrap();
    assert_eq!(s.custom_name.as_deref(), Some("Haupt-PB <1>"));
    assert_eq!(s.custom_data.as_deref(), Some("[Konfig]\nÜberall=ja & nein"));
    assert_eq!(s.program.as_deref(), Some(SCRIPT));
    assert_eq!(s.default_argument.as_deref(), Some("setup"));
    let text = String::from_utf8(bytes).unwrap();
    // Spielreihenfolge: ComponentContainer nach ShareMode, CustomName danach, Program vor Storage
    let at = |n: &str| text.find(n).unwrap();
    assert!(at("<ShareMode>") < at("<ComponentContainer>") && at("<ComponentContainer>") < at("<CustomName>"));
    assert!(at("<Enabled>") < at("<Program>") && at("<Program>") < at("<Storage />") && at("<Storage />") < at("<DefaultRunArgument>"));
    assert!(text.contains("<TypeId>MyModStorageComponent</TypeId>"));
    assert!(text.contains("<Key>74de02b3-27f9-4960-b1c4-27351f2b06d1</Key>"));
    println!("{}", &text[at("<MyObjectBuilder_CubeBlock")..at("</MyObjectBuilder_CubeBlock>")]);

    // Custom Data ändern und entfernen, dann alles zurück
    bp.set_block_settings(0, 0, &SettingsChange { custom_data: Some("neu".into()), ..Default::default() }).unwrap();
    assert_eq!(bp.block_settings(0, 0).unwrap().custom_data.as_deref(), Some("neu"));
    bp.set_block_settings(0, 0, &SettingsChange { custom_data: Some(String::new()), custom_name: Some(String::new()), ..Default::default() }).unwrap();
    let s = bp.block_settings(0, 0).unwrap();
    assert!(s.custom_data.is_none() && s.custom_name.is_none());
    while bp.undo().is_some() {}
    assert_eq!(bp.doc.to_bytes(), original, "Undo ergibt das Original");
    // Panzerblock ist kein Programmierblock: Skript wird ignoriert
    bp.set_block_settings(0, 1, &SettingsChange { program: Some("x".into()), ..Default::default() }).unwrap();
    assert_eq!(bp.doc.to_bytes(), original);
}

#[test]
fn echte_blaupausen_skripte_und_gruppen() {
    let Some(cat) = catalog() else { return };
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints");
    let mut checked = 0;
    for name in ["Small Grid 2874", "Statische Blockkonstruktion 8549", "workshop-2923012732 Theta Outpost"] {
        let Ok(mut bp) = Blueprint::load(&dir.join(name).join("bp.sbc")) else { continue };
        let original = bp.doc.to_bytes();
        let pbs = bp.programmable_blocks();
        assert!(!pbs.is_empty(), "{name}: keine Programmierblöcke");
        let (g, b, _) = pbs[0];
        bp.set_block_settings(g, b, &SettingsChange { program: Some(SCRIPT.into()), custom_data: Some("a=1".into()), ..Default::default() }).unwrap();
        let reread = Blueprint::parse(&bp.doc.to_bytes()).unwrap();
        assert_eq!(reread.block_settings(g, b).unwrap().program.as_deref(), Some(SCRIPT));
        assert_eq!(reread.block_settings(g, b).unwrap().custom_data.as_deref(), Some("a=1"));

        // Gruppen: jede Gruppe findet ihre Blöcke
        let mut total = 0;
        for gi in 0..bp.grids.len() {
            for gr in bp.groups(cat, gi) {
                assert_eq!(gr.missing, 0, "{name}: Gruppe {} mit verwaisten Verweisen", gr.name);
                total += 1;
            }
        }
        // neue Gruppe, umbenennen, Mitglieder ändern, löschen
        let g0 = (0..bp.grids.len()).max_by_key(|&i| bp.grids[i].blocks.len()).unwrap();
        bp.set_group(cat, g0, None, Some("Test & Co"), Some(&[0, 1, 2])).unwrap();
        let find = |bp: &Blueprint, n: &str| bp.groups(cat, g0).into_iter().find(|x| x.name == n);
        assert_eq!(find(&bp, "Test & Co").unwrap().blocks, vec![0, 1, 2]);
        bp.set_group(cat, g0, Some("Test & Co"), Some("Neu"), Some(&[3])).unwrap();
        assert_eq!(find(&bp, "Neu").unwrap().blocks, vec![3]);
        assert!(find(&bp, "Test & Co").is_none());
        bp.set_group(cat, g0, Some("Neu"), None, None).unwrap();
        assert!(find(&bp, "Neu").is_none());
        while bp.undo().is_some() {}
        assert_eq!(bp.doc.to_bytes(), original, "{name}: Undo ergibt das Original");
        println!("{name}: {} Programmierblöcke, {total} Gruppen", pbs.len());
        checked += 1;
    }
    assert!(checked > 0 || !dir.exists());
}

#[test]
fn anmalen_farbe_und_skin() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let original = bp.doc.to_bytes();
    // Panzerblock (Index 1) hat weder ColorMaskHSV noch Skin
    let n = bp.paint_blocks(&[(0, vec![0, 1])], Some([0.575, 0.0, 0.0]), Some(Some("Battered_Armor"))).unwrap();
    assert_eq!(n, 2);
    let again = Blueprint::parse(&bp.doc.to_bytes()).unwrap();
    for b in &again.grids[0].blocks {
        assert_eq!(b.color_mask, [0.575, 0.0, 0.0]);
        assert_eq!(b.skin.as_deref(), Some("Battered_Armor"));
    }
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert!(text.contains("<ColorMaskHSV x=\"0.575\" y=\"0\" z=\"0\" />"));
    let i = text.find("LargeBlockArmorBlock").unwrap();
    assert!(text[i..].find("<ColorMaskHSV").unwrap() < text[i..].find("<SkinSubtypeId>").unwrap());
    // Skin entfernen, Farbe ändern
    bp.paint_blocks(&[(0, vec![1])], Some([0.0, -0.95, 0.4]), Some(None)).unwrap();
    assert!(bp.grids[0].blocks[1].skin.is_none());
    while bp.undo().is_some() {}
    assert_eq!(bp.doc.to_bytes(), original, "Undo ergibt das Original");
    // Skins aus dem Spiel geladen
    assert!(cat.skins.iter().any(|(s, _)| s.subtype == "Battered_Armor" && !s.textures.is_empty()));
}

#[test]
fn terminal_felder_und_namen() {
    let mut bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let original = bp.doc.to_bytes();
    // Namen in Serie
    bp.set_names(&[(0, 0, "Block 1".into()), (0, 1, "Block 2".into())]).unwrap();
    assert_eq!(bp.grids[0].blocks[1].custom_name.as_deref(), Some("Block 2"));
    // Felder: Enabled vorhanden (ändern), Intensity neu, ThrustOverride neu
    bp.set_fields(&[(0, vec![0, 1])], &[("Enabled".into(), "false".into()), ("Intensity".into(), "4.5".into())]).unwrap();
    let again = Blueprint::parse(&bp.doc.to_bytes()).unwrap();
    let s = again.block_settings(0, 1).unwrap();
    assert_eq!(s.values.get("Enabled").map(String::as_str), Some("false"));
    assert_eq!(s.values.get("Intensity").map(String::as_str), Some("4.5"));
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    let i = text.find("LargeProgrammableBlock").unwrap();
    assert!(text[i..].find("<Enabled>").unwrap() < text[i..].find("<Intensity>").unwrap());
    // nicht erlaubtes Feld
    assert!(bp.set_fields(&[(0, vec![0])], &[("EntityId".into(), "1".into())]).is_err());
    // Feld entfernen
    bp.set_fields(&[(0, vec![1])], &[("Intensity".into(), String::new())]).unwrap();
    assert!(!bp.block_settings(0, 1).unwrap().values.contains_key("Intensity"));
    while bp.undo().is_some() {}
    assert_eq!(bp.doc.to_bytes(), original);
}
