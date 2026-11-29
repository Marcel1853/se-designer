//! Bauanleitung mit echten Spieldaten und Blaupausen: Ebenen, Baureihenfolge, Stückliste.

mod common;

use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use se_core::defs::DefId;
use se_core::guide::{self, BomInput};
use std::path::PathBuf;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn private(name: &str) -> Option<Blueprint> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints").join(name).join("bp.sbc");
    Blueprint::load(&p).ok()
}

/// Drei Panzerblöcke in einer Reihe, ein vierter ohne Verbindung (Insel).
const BP: &str = r#"<?xml version="1.0"?>
<Definitions xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <ShipBlueprints><ShipBlueprint xsi:type="MyObjectBuilder_ShipBlueprintDefinition">
    <Id Type="MyObjectBuilder_ShipBlueprintDefinition" Subtype="Test" />
    <CubeGrids><CubeGrid>
      <GridSizeEnum>Large</GridSizeEnum>
      <CubeBlocks>
        <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_CubeBlock"><SubtypeName>LargeBlockArmorBlock</SubtypeName><Min x="0" y="0" z="0" /></MyObjectBuilder_CubeBlock>
        <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_CubeBlock"><SubtypeName>LargeBlockArmorBlock</SubtypeName><Min x="1" y="0" z="0" /></MyObjectBuilder_CubeBlock>
        <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_CubeBlock"><SubtypeName>LargeBlockArmorBlock</SubtypeName><Min x="2" y="0" z="0" /></MyObjectBuilder_CubeBlock>
        <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_CubeBlock"><SubtypeName>LargeBlockArmorBlock</SubtypeName><Min x="0" y="5" z="0" /></MyObjectBuilder_CubeBlock>
      </CubeBlocks>
    </CubeGrid></CubeGrids>
  </ShipBlueprint></ShipBlueprints>
</Definitions>"#;

#[test]
fn reihe_und_insel() {
    let Some(cat) = catalog() else { return };
    let bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let g = &bp.grids[0];
    let steps = guide::build_order(g, cat);
    assert_eq!(steps.len(), 4);
    // Kern = Block nächst der Mitte; die Reihe ist Insel 0, der einzelne Block Insel 1
    assert_eq!(steps.iter().filter(|s| s.island == 1).count(), 1);
    assert_eq!(steps.iter().find(|s| s.island == 1).unwrap().block, 3);
    let layers = guide::layers(g, cat, 1, false);
    assert_eq!(layers.iter().map(|l| l.coord).collect::<Vec<_>>(), vec![0, 5]);
    assert_eq!(layers[0].blocks.len(), 3);
    let top_down = guide::layers(g, cat, 1, true);
    assert_eq!(top_down[0].coord, 5);
}

#[test]
fn stueckliste_panzerblock() {
    let Some(cat) = catalog() else { return };
    let bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let (armor, _) = &cat.blocks[&DefId::new("CubeBlock", "LargeBlockArmorBlock")];
    let plates: f64 = armor.components.iter().filter(|c| c.subtype == "SteelPlate").map(|c| f64::from(c.count)).sum();
    let (recipe, _) = cat.recipes.values().find(|(r, _)| r.outputs.len() == 1 && r.outputs[0].subtype_id == "SteelPlate" && r.outputs[0].type_id == "Component").unwrap();
    let iron_per_plate = recipe.inputs.iter().find(|i| i.subtype_id == "Iron").unwrap().amount / recipe.outputs[0].amount;

    let r = guide::bill(&bp.grids[0].blocks, cat, &BomInput::default());
    let plate_line = r.components.iter().find(|l| l.id == "Component/SteelPlate").unwrap();
    assert_eq!(plate_line.amount, 4.0 * plates);
    let iron = r.ingots.iter().find(|l| l.id == "Ingot/Iron").unwrap();
    assert!((iron.amount - 4.0 * plates * iron_per_plate / 3.0).abs() < 1e-9, "{}", iron.amount);
    // Erz: Barren / (Ergebnis je Erz · MaterialEfficiency der großen Raffinerie)
    let (ore_recipe, _) = cat.recipes.values().find(|(r, _)| r.outputs.len() == 1 && r.outputs[0].type_id == "Ingot" && r.outputs[0].subtype_id == "Iron" && r.inputs.len() == 1 && r.inputs[0].subtype_id == "Iron").unwrap();
    let eff: f64 = cat.blocks[&DefId::new("Refinery", "LargeRefinery")].0.fields["MaterialEfficiency"].parse().unwrap();
    assert_eq!(r.refinery.as_deref(), Some("LargeRefinery"));
    let want_ore = iron.amount * ore_recipe.inputs[0].amount / ore_recipe.outputs[0].amount / eff;
    let ore = r.ores.iter().find(|l| l.id == "Ore/Iron").unwrap();
    assert!((ore.amount - want_ore).abs() < 1e-9);
    assert!(r.no_recipe.is_empty(), "{:?}", r.no_recipe);
    // 4 Ausbeute-Module: Faktor = Modifier^4
    let with = guide::bill(&bp.grids[0].blocks, cat, &BomInput { yield_modules: 4, ..Default::default() });
    let module = cat.blocks[&DefId::new("UpgradeModule", "LargeEffectivenessModule")].0.upgrades[0].1;
    assert!((with.refinery_yield - eff * module.powi(4)).abs() < 1e-12);
}

#[test]
fn echte_blaupausen_reihenfolge() {
    let Some(cat) = catalog() else { return };
    for name in ["Small Grid 2874", "Statische Blockkonstruktion 8549", "workshop-2923012732 Theta Outpost"] {
        let Some(bp) = private(name) else { continue };
        for (gi, g) in bp.grids.iter().enumerate() {
            let steps = guide::build_order(g, cat);
            assert_eq!(steps.len(), g.blocks.len(), "{name} Grid {gi}");
            let mut built = vec![false; g.blocks.len()];
            for s in &steps {
                assert!(!built[s.block], "{name}: Block {} doppelt", s.block);
                if let Some(p) = s.parent {
                    assert!(built[p], "{name}: Block {} hängt an ungebautem {p}", s.block);
                }
                built[s.block] = true;
            }
            let islands = steps.iter().map(|s| s.island).max().unwrap_or(0) + 1;
            let layers = guide::layers(g, cat, 1, false);
            assert_eq!(layers.iter().map(|l| l.blocks.len()).sum::<usize>(), g.blocks.len());
            println!("{name} Grid {gi}: {} Blöcke, {islands} Inseln, {} Ebenen", g.blocks.len(), layers.len());
        }
        let r = guide::bill(bp.grids.iter().flat_map(|g| &g.blocks), cat, &BomInput::default());
        println!("  {} Komponentenarten, {} Barren, {} Erze, ohne Rezept {:?}, unbekannt {}", r.components.len(), r.ingots.len(), r.ores.len(), r.no_recipe, r.unknown_blocks.len());
    }
}

/// Optionen der Reihenfolge (Phase 19): vom Boden aus; über Montagepunkte. Der Schrägblock hat oben keine
/// Montagefläche (`LargeBlockArmorSlope`: Front, Bottom, Seiten) – der Würfel darüber hängt im Spiel nicht an ihm.
#[test]
fn reihenfolge_boden_und_montagepunkte() {
    let Some(cat) = catalog() else { return };
    let bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let low = guide::build_order_with(&bp.grids[0], cat, guide::OrderOptions { from_bottom: true, mounts: false });
    assert_eq!(low[0].block, 1, "Start unten, nächst der Mitte");
    assert_eq!(low.last().unwrap().block, 3, "oberer Einzelblock zuletzt");

    let stack = BP.replace(
        r#"<SubtypeName>LargeBlockArmorBlock</SubtypeName><Min x="1" y="0" z="0" />"#,
        r#"<SubtypeName>LargeBlockArmorSlope</SubtypeName><Min x="0" y="1" z="0" />"#,
    ).replace(r#"<Min x="2" y="0" z="0" />"#, r#"<Min x="0" y="2" z="0" />"#).replace(r#"<Min x="0" y="5" z="0" />"#, r#"<Min x="9" y="9" z="9" />"#);
    let bp = Blueprint::parse(stack.as_bytes()).unwrap();
    let g = &bp.grids[0];
    let faces = guide::build_order_with(g, cat, guide::OrderOptions { from_bottom: true, mounts: false });
    let mounts = guide::build_order_with(g, cat, guide::OrderOptions { from_bottom: true, mounts: true });
    let island = |v: &[guide::Step], b: usize| v.iter().find(|s| s.block == b).unwrap().island;
    assert_eq!(island(&faces, 2), 0, "über Flächen hängt der obere Würfel am Schrägblock");
    assert_ne!(island(&mounts, 2), 0, "über Montagepunkte nicht");
    assert_eq!(island(&mounts, 1), 0, "Schrägblock hängt unten am Würfel");
}

/// Kurzübersicht für die Blaupausen-Liste (Phase 19)
#[test]
fn kurzuebersicht() {
    let Some(cat) = catalog() else { return };
    let bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let s = se_core::blueprint::summary::summarize(&bp, cat);
    assert_eq!((s.grids, s.blocks, s.large, s.small, s.is_static, s.unknown_blocks), (1, 4, true, false, false, 0));
    assert!(s.dlcs.is_empty());
}
