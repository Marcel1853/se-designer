//! Mods: Überschreiben, Ladereihenfolge, Mod-Lokalisierung. Die Mods werden im Wegwerf-Ordner nachgebaut.

mod common;

use se_core::catalog::{self, NameSource};
use se_core::defs::{DefId, Source};
use se_core::mods::{list_mods, ModInfo};
use std::fs;
use std::path::Path;

fn write_mod(ws: &Path, id: &str, force: &str, display: &str, scripts: bool) {
    let data = ws.join(id).join("Data");
    fs::create_dir_all(data.join("Localization")).unwrap();
    fs::write(
        data.join("Thrusters.sbc"),
        format!(
            r#"<?xml version="1.0"?>
<Definitions xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <CubeBlocks>
    <Definition xsi:type="MyObjectBuilder_ThrustDefinition">
      <Id><TypeId>Thrust</TypeId><SubtypeId>SmallBlockSmallThrust</SubtypeId></Id>
      <DisplayName>{display}</DisplayName>
      <CubeSize>Small</CubeSize><Size x="1" y="1" z="2" />
      <Components><Component Subtype="SteelPlate" Count="1" /></Components>
      <ForceMagnitude>{force}</ForceMagnitude>
    </Definition>
    <Definition xsi:type="MyObjectBuilder_CubeBlockDefinition">
      <Id><TypeId>CubeBlock</TypeId><SubtypeId>TestMod_{id}</SubtypeId></Id>
      <DisplayName>Roher Mod-Name</DisplayName>
      <CubeSize>Large</CubeSize><Size x="1" y="1" z="1" />
      <Components><Component Subtype="SteelPlate" Count="5" /></Components>
    </Definition>
  </CubeBlocks>
</Definitions>"#
        ),
    )
    .unwrap();
    fs::write(
        data.join("Localization/MyTexts.de.resx"),
        r#"<root><data name="TestMod_Thrust"><value>Mod-Triebwerk</value></data></root>"#,
    )
    .unwrap();
    fs::write(
        data.join("Localization/MyTexts.resx"),
        r#"<root><data name="TestMod_Thrust"><value>Mod thruster</value></data></root>"#,
    )
    .unwrap();
    if scripts {
        fs::create_dir_all(data.join("Scripts")).unwrap();
        fs::write(data.join("Scripts/x.cs"), "// C#").unwrap();
    }
}

#[test]
fn mods_ueberschreiben_in_reihenfolge() {
    let Some(game) = common::game_data() else { return };
    let ws = common::temp_dir("mods");
    write_mod(&ws, "111", "1000", "TestMod_Thrust", false);
    write_mod(&ws, "222", "2000", "TestMod_Thrust", true);
    let mods = list_mods(&ws);
    assert_eq!(mods.iter().map(|m| m.workshop_id.as_str()).collect::<Vec<_>>(), ["111", "222"]);
    assert!(mods[1].has_scripts);

    let id = DefId::new("Thrust", "SmallBlockSmallThrust");
    // 111 dann 222 → 222 gewinnt
    let cat = catalog::load(&game, &mods);
    let (b, origin) = &cat.blocks[&id];
    assert_eq!(b.thrust.as_ref().unwrap().force_magnitude_n, Some(2000.0));
    assert_eq!(origin.source, Source::Mod { workshop_id: "222".into() });
    let ov: Vec<_> = cat.report.overrides.iter().filter(|o| o.id == "Thrust/SmallBlockSmallThrust").collect();
    assert_eq!(ov.len(), 2, "Vanilla→111 und 111→222");

    // umgekehrte Reihenfolge → 111 gewinnt
    let rev: Vec<ModInfo> = mods.iter().rev().cloned().collect();
    let cat2 = catalog::load(&game, &rev);
    assert_eq!(cat2.blocks[&id].0.thrust.as_ref().unwrap().force_magnitude_n, Some(1000.0));

    // Namen: Mod-Lokalisierung, roher Name, Skript-Kennzeichen
    let entries = cat.block_entries();
    let t = entries.iter().find(|e| e.subtype_id == "SmallBlockSmallThrust").unwrap();
    assert_eq!(t.name.de, "Mod-Triebwerk");
    assert_eq!(t.name.en, "Mod thruster");
    assert!(t.mod_has_scripts);
    let raw = entries.iter().find(|e| e.subtype_id == "TestMod_111").unwrap();
    assert_eq!(raw.name.de, "Roher Mod-Name");
    assert_eq!(raw.name.source, NameSource::Raw);
    assert!(!raw.mod_has_scripts);

    fs::remove_dir_all(&ws).ok();
}
