//! Blaupause (`bp.sbc`): Grids und Blöcke als Sicht auf den verlustfreien XML-Baum.
//!
//! Aufbau (aus echten Dateien): `<Definitions><ShipBlueprints><ShipBlueprint>` → `<Id Subtype>`,
//! `<DisplayName>` (Autor), `<DLC>`…, `<CubeGrids><CubeGrid>` → `<GridSizeEnum>`, `<IsStatic>`,
//! `<PositionAndOrientation>`, `<CubeBlocks><MyObjectBuilder_CubeBlock xsi:type="…">`.
//! Der XML-Baum bleibt die Wahrheit; die Felder hier sind nur gelesen.

use super::color::DEFAULT_COLOR_MASK;
use super::orient::{Dir6, Orientation};
use crate::defs::{strip_ob, DefId, GridSize};
use crate::xml::lossless::{LDoc, LElement};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Pose {
    pub position: [f64; 3],
    pub forward: [f64; 3],
    pub up: [f64; 3],
}

impl Default for Pose {
    fn default() -> Self {
        Self { position: [0.0; 3], forward: [0.0, 0.0, -1.0], up: [0.0, 1.0, 0.0] }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Block {
    /// `MyObjectBuilder_Thrust` usw.
    pub xsi_type: String,
    pub subtype: String,
    pub min: [i32; 3],
    pub orientation: Orientation,
    pub color_mask: [f32; 3],
    pub skin: Option<String>,
    pub custom_name: Option<String>,
    /// `<IsMainCockpit>true` (Hauptcockpit, bestimmt vorn/oben für den Schub)
    pub main_cockpit: bool,
}

impl Block {
    /// Schlüssel der Definition: TypeId ohne `MyObjectBuilder_`, SubtypeName.
    pub fn def_id(&self) -> DefId {
        DefId::new(strip_ob(&self.xsi_type), self.subtype.clone())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    pub display_name: Option<String>,
    pub grid_size: GridSize,
    pub is_static: bool,
    pub pose: Pose,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone)]
pub struct Blueprint {
    /// Pfad der geladenen `bp.sbc`
    pub path: Option<PathBuf>,
    pub doc: LDoc,
    pub name: String,
    pub author: Option<String>,
    pub dlcs: Vec<String>,
    pub grids: Vec<Grid>,
    /// Undo/Redo und ungespeicherte Änderungen
    pub history: super::edit::History,
}

#[derive(Debug, thiserror::Error)]
pub enum BlueprintError {
    #[error("Datei nicht lesbar: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Xml(#[from] crate::xml::lossless::LosslessError),
    #[error("keine Blaupause: {0} fehlt")]
    Missing(&'static str),
}

impl Blueprint {
    pub fn load(path: &Path) -> Result<Self, BlueprintError> {
        let bytes = std::fs::read(path)?;
        let mut bp = Self::parse(&bytes)?;
        bp.path = Some(path.to_path_buf());
        Ok(bp)
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, BlueprintError> {
        let doc = LDoc::parse_bytes(bytes)?;
        let (name, author, dlcs, grids) = {
            let ship = ship_element(&doc).ok_or(BlueprintError::Missing("ShipBlueprint"))?;
            let name = ship.child("Id").and_then(|i| i.attr("Subtype")).unwrap_or_default().to_string();
            let author = doc.child_text(ship, "DisplayName");
            let dlcs = ship.children_named("DLC").map(|d| doc.text(d)).filter(|d| !d.is_empty()).collect();
            let grids = ship
                .child("CubeGrids")
                .map(|g| g.children_named("CubeGrid").map(|g| parse_grid(&doc, g)).collect())
                .unwrap_or_default();
            (name, author, dlcs, grids)
        };
        Ok(Self { path: None, doc, name, author, dlcs, grids, history: Default::default() })
    }

    /// Grids nach einer Änderung neu aus dem XML lesen.
    pub(crate) fn reparse_grids(&mut self, which: &[usize]) {
        let Some(list) = ship_element(&self.doc).and_then(|s| s.child("CubeGrids")) else { return };
        let fresh: Vec<(usize, Grid)> = list
            .children_named("CubeGrid")
            .enumerate()
            .filter(|(i, _)| which.contains(i))
            .map(|(i, g)| (i, parse_grid(&self.doc, g)))
            .collect();
        for (i, g) in fresh {
            if let Some(slot) = self.grids.get_mut(i) {
                *slot = g;
            }
        }
    }

    /// Alle Grids neu aus dem XML lesen (nach Einfügen/Entfernen ganzer Grids).
    pub(crate) fn reparse_all_grids(&mut self) {
        let Some(list) = ship_element(&self.doc).and_then(|s| s.child("CubeGrids")) else { return };
        self.grids = list.children_named("CubeGrid").map(|g| parse_grid(&self.doc, g)).collect();
    }

    pub fn block_count(&self) -> usize {
        self.grids.iter().map(|g| g.blocks.len()).sum()
    }

    /// Das `<ShipBlueprint>`-Element zum Ändern.
    pub fn ship_mut(&mut self) -> Option<&mut LElement> {
        self.doc.root_mut()?.child_mut("ShipBlueprints")?.child_mut("ShipBlueprint")
    }
}

fn ship_element(doc: &LDoc) -> Option<&LElement> {
    doc.root()?.path(&["ShipBlueprints", "ShipBlueprint"])
}

fn vec3_attr(el: Option<&LElement>, names: [&str; 3]) -> Option<[f64; 3]> {
    let el = el?;
    let get = |n: &str| el.attr(n).and_then(|v| v.trim().parse::<f64>().ok());
    Some([get(names[0])?, get(names[1])?, get(names[2])?])
}

fn parse_grid(doc: &LDoc, g: &LElement) -> Grid {
    let pose = g
        .child("PositionAndOrientation")
        .map(|p| Pose {
            position: vec3_attr(p.child("Position"), ["x", "y", "z"]).unwrap_or([0.0; 3]),
            forward: vec3_attr(p.child("Forward"), ["x", "y", "z"]).unwrap_or([0.0, 0.0, -1.0]),
            up: vec3_attr(p.child("Up"), ["x", "y", "z"]).unwrap_or([0.0, 1.0, 0.0]),
        })
        .unwrap_or_default();
    let blocks = g
        .child("CubeBlocks")
        .map(|c| c.children_named("MyObjectBuilder_CubeBlock").map(|b| parse_block(doc, b)).collect())
        .unwrap_or_default();
    Grid {
        display_name: doc.child_text(g, "DisplayName"),
        grid_size: doc.child_text(g, "GridSizeEnum").and_then(|s| GridSize::parse(&s)).unwrap_or(GridSize::Large),
        is_static: doc.child_text(g, "IsStatic").is_some_and(|s| s.eq_ignore_ascii_case("true")),
        pose,
        blocks,
    }
}

fn parse_block(doc: &LDoc, b: &LElement) -> Block {
    let min = vec3_attr(b.child("Min"), ["x", "y", "z"]).map(|v| v.map(|c| c as i32)).unwrap_or([0; 3]);
    let orientation = b
        .child("BlockOrientation")
        .and_then(|o| Some(Orientation { forward: Dir6::parse(o.attr("Forward")?)?, up: Dir6::parse(o.attr("Up")?)? }))
        .unwrap_or_default();
    let color_mask = vec3_attr(b.child("ColorMaskHSV"), ["x", "y", "z"])
        .map(|v| v.map(|c| c as f32))
        .unwrap_or(DEFAULT_COLOR_MASK);
    Block {
        xsi_type: b.xsi_type().unwrap_or("MyObjectBuilder_CubeBlock").to_string(),
        subtype: doc.child_text(b, "SubtypeName").unwrap_or_default(),
        min,
        orientation,
        color_mask,
        skin: doc.child_text(b, "SkinSubtypeId"),
        custom_name: doc.child_text(b, "CustomName"),
        main_cockpit: doc.child_text(b, "IsMainCockpit").is_some_and(|s| s.eq_ignore_ascii_case("true")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BP: &str = r#"<?xml version="1.0"?>
<Definitions xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <ShipBlueprints>
    <ShipBlueprint xsi:type="MyObjectBuilder_ShipBlueprintDefinition">
      <Id Type="MyObjectBuilder_ShipBlueprintDefinition" Subtype="Test" />
      <DisplayName>marcel</DisplayName>
      <DLC>Contact</DLC>
      <CubeGrids>
        <CubeGrid>
          <GridSizeEnum>Small</GridSizeEnum>
          <CubeBlocks>
            <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_Thrust">
              <SubtypeName>SmallBlockSmallThrust</SubtypeName>
              <Min x="-1" y="2" z="0" />
              <BlockOrientation Forward="Down" Up="Forward" />
              <ColorMaskHSV x="0.5" y="0" z="0" />
            </MyObjectBuilder_CubeBlock>
            <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_CubeBlock">
              <SubtypeName>SmallBlockArmorBlock</SubtypeName>
            </MyObjectBuilder_CubeBlock>
          </CubeBlocks>
        </CubeGrid>
      </CubeGrids>
    </ShipBlueprint>
  </ShipBlueprints>
</Definitions>"#;

    #[test]
    fn liest_grids_und_bloecke_mit_standardwerten() {
        let bp = Blueprint::parse(BP.as_bytes()).unwrap();
        assert_eq!(bp.name, "Test");
        assert_eq!(bp.author.as_deref(), Some("marcel"));
        assert_eq!(bp.dlcs, ["Contact"]);
        let g = &bp.grids[0];
        assert_eq!(g.grid_size, GridSize::Small);
        let t = &g.blocks[0];
        assert_eq!(t.def_id(), DefId::new("Thrust", "SmallBlockSmallThrust"));
        assert_eq!(t.min, [-1, 2, 0]);
        assert_eq!(t.orientation, Orientation { forward: Dir6::Down, up: Dir6::Forward });
        let a = &g.blocks[1];
        assert_eq!(a.def_id(), DefId::new("CubeBlock", "SmallBlockArmorBlock"));
        assert_eq!(a.min, [0, 0, 0]);
        assert_eq!(a.orientation, Orientation::default());
        assert_eq!(a.color_mask, DEFAULT_COLOR_MASK);
        assert_eq!(bp.doc.to_bytes(), BP.as_bytes());
    }
}
