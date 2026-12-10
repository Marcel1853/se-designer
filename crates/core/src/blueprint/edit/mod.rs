//! Editor: Blöcke platzieren, löschen, drehen, spiegeln, kopieren/einfügen – mit Undo/Redo.
//! Dazu: neue leere Blaupause, DLC-Liste vor dem Speichern abgleichen.

mod copies;
mod history;
mod ops;
mod settings;
mod settings_xml;
mod groups;
mod area;
mod kind;
mod meta;
mod safezone;
mod inventory;
mod mounts;
mod symmetry;
mod terminal;
mod wheels;
mod tops;
mod merge;
mod main_grid;
mod grid_meta;
mod replace;
mod clip_mirror;
mod overwrite;
mod loose;
mod xmlgen;

pub use history::History;
pub(crate) use history::Target;
pub use ops::{mirror_rules, Clipboard, EditResult, NewBlock};
pub use inventory::{InvItemView, InvSlotView};
pub use area::BlockArea;
pub use safezone::SafeZoneChange;
pub use mounts::{grid_mounts, Candidate, GridMount};
pub(crate) use mounts::blocks_connect;
pub use symmetry::SymPlane;
pub use terminal::{TermItem, TermSetting};
pub use wheels::{suspension_limits, wheel_def, wheel_preview, SuspensionLimits, WheelCheck};
pub use groups::GroupView;
pub use replace::{replace_targets, ReplaceMask, ReplacePair, ReplaceReport, ReplaceRequest, ReplaceScope, ReplaceTarget};
pub use tops::{is_mechanical_base, top_def};
pub use merge::cell_map;
pub use settings::{BlockSettings, SettingsChange, CUSTOM_DATA_KEY};

use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::GridSize;
use crate::xml::lossless::{element_from_snippet, LNode};
use quick_xml::escape::escape;
use serde::Serialize;

/// Regeln für neue Blöcke.
#[derive(Debug, Clone, Default)]
pub struct EditRules {
    /// `Some` = nur Blöcke dieser DLCs (und ohne DLC) erlaubt
    pub owned_dlcs: Option<Vec<String>>,
    /// Montagepunkte prüfen: neue Blöcke müssen an einem Nachbarn halten (Phase 14, wie im Spiel)
    pub check_mounts: bool,
}

#[derive(Debug, Clone, thiserror::Error, Serialize)]
#[serde(tag = "code", content = "detail", rename_all = "kebab-case")]
pub enum EditError {
    #[error("Zellen schon belegt: {0:?}")]
    Overlap(Vec<[i32; 3]>),
    #[error("Block passt nicht zur Grid-Größe")]
    GridSize,
    #[error("DLC fehlt: {0:?}")]
    DlcMissing(Vec<String>),
    #[error("Block unbekannt: {0}")]
    UnknownBlock(String),
    #[error("ungültige Ausrichtung")]
    InvalidOrientation,
    #[error("Grid gibt es nicht")]
    NoSuchGrid,
    /// Phase 32: kein Rotor, Scharnier oder Kolben
    #[error("kein Rotor, Scharnier oder Kolben")]
    NotMechanical,
    /// Phase 32: Oberteil schon angehängt
    #[error("Oberteil schon vorhanden")]
    TopExists,
    /// Phase 32: Grids liegen nicht im gleichen Raster
    #[error("Grids liegen nicht im gleichen Raster")]
    NotAligned,
    /// Phase 32: Trennen der ganzen Blöcke eines Grids ergibt nichts Neues
    #[error("Auswahl ist das ganze Grid")]
    WholeGrid,
    /// Phase 34: kein freier Weg zwischen zwei freien Anschlüssen gleicher Leitungsart
    #[error("kein freier Förderweg")]
    NoRoute,
    /// Phase 34: kein passendes Förderrohr im Katalog
    #[error("kein passendes Förderrohr")]
    NoTube,
    #[error("Block gibt es nicht")]
    NoSuchBlock,
    #[error("nichts ausgewählt")]
    Empty,
    #[error("Feld nicht änderbar: {0}")]
    FieldNotEditable(String),
    #[error("keine Verbindung über Montagepunkte: {0:?}")]
    NotAttached(Vec<String>),
    #[error("Gegenstand passt nicht in dieses Inventar: {0}")]
    ItemNotAllowed(String),
    #[error("Inventar voll: {0}")]
    InventoryFull(String),
    /// Phase 43: das letzte Grid lässt sich nicht löschen
    #[error("letztes Grid")]
    LastGrid,
    /// Phase 43: leerer Name
    #[error("Name ist leer")]
    EmptyName,
}

impl Blueprint {
    /// Neue, leere Blaupause mit einem Grid. Aufbau nach echten Blaupausen (siehe docs/analyse).
    /// `author` und `owner_steam_id` stammen aus einer eigenen Blaupause, sonst bleiben sie leer.
    pub fn new_empty(name: &str, grid_size: GridSize, author: Option<&str>, owner_steam_id: Option<&str>) -> Self {
        let mut ids = std::collections::HashSet::new();
        let grid_id = xmlgen::new_entity_id(&mut ids);
        let size = match grid_size {
            GridSize::Large => "Large",
            GridSize::Small => "Small",
        };
        let name_x = escape(name);
        let author_line = author.map(|a| format!("\n      <DisplayName>{}</DisplayName>", escape(a))).unwrap_or_default();
        let owner_line = owner_steam_id.map(|o| format!("\n      <OwnerSteamId>{}</OwnerSteamId>", escape(o))).unwrap_or_default();
        let xml = format!(
            r#"<?xml version="1.0"?>
<Definitions xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <ShipBlueprints>
    <ShipBlueprint xsi:type="MyObjectBuilder_ShipBlueprintDefinition">
      <Id Type="MyObjectBuilder_ShipBlueprintDefinition" Subtype="{name_x}" />{author_line}
      <CubeGrids>
        <CubeGrid>
          <SubtypeName />
          <EntityId>{grid_id}</EntityId>
          <PersistentFlags>CastShadows InScene</PersistentFlags>
          <PositionAndOrientation>
            <Position x="0" y="0" z="0" />
            <Forward x="0" y="0" z="-1" />
            <Up x="0" y="1" z="0" />
            <Orientation>
              <X>0</X>
              <Y>0</Y>
              <Z>0</Z>
              <W>1</W>
            </Orientation>
          </PositionAndOrientation>
          <LocalPositionAndOrientation xsi:nil="true" />
          <GridSizeEnum>{size}</GridSizeEnum>
          <CubeBlocks>
          </CubeBlocks>
          <IsStatic>false</IsStatic>
          <DisplayName>{name_x}</DisplayName>
          <DestructibleBlocks>true</DestructibleBlocks>
          <IsRespawnGrid>false</IsRespawnGrid>
          <LocalCoordSys>0</LocalCoordSys>
          <TargetingTargets />
        </CubeGrid>
      </CubeGrids>
      <EnvironmentType>None</EnvironmentType>
      <WorkshopId>0</WorkshopId>{owner_line}
      <Points>0</Points>
    </ShipBlueprint>
  </ShipBlueprints>
</Definitions>"#
        );
        let mut bp = Self::parse(xml.as_bytes()).expect("Vorlage ist gültig");
        bp.history.dirty = true;
        bp
    }

    /// Grids ohne Blöcke (so speichert das Spiel keine Blaupausen).
    pub fn empty_grids(&self) -> Vec<usize> {
        self.grids.iter().enumerate().filter(|(_, g)| g.blocks.is_empty()).map(|(i, _)| i).collect()
    }

    /// Leere Grids, die weg dürfen: alle leeren, außer es wären alle Grids (dann bleibt das erste stehen)
    fn removable_empty_grids(&self) -> Vec<usize> {
        let mut e = self.empty_grids();
        if e.len() == self.grids.len() {
            e.remove(0);
        }
        e
    }

    /// Nach dem Löschen: Grids, die dadurch leer sind, gleich mit entfernen – im selben Undo-Schritt (Phase 43; im
    /// Spiel verschwindet ein Grid mit dem letzten Block, und leere Grids speichert es nicht).
    pub(crate) fn drop_empty_grids(&mut self) {
        let e = self.removable_empty_grids();
        self.remove_grids(&e);
    }

    /// Leere Grids als eigener Undo-Schritt entfernen (z. B. aus einem älteren Arbeitsstand). Gibt die Zahl zurück.
    pub fn remove_empty_grids(&mut self) -> usize {
        let e = self.removable_empty_grids();
        match self.remove_grids_op(&e) {
            Some(op) => {
                self.commit(history::Edit { label: "remove", ops: vec![op] });
                e.len()
            }
            None => 0,
        }
    }

    /// Benötigte DLCs aus den Blöcken bestimmen und die `<DLC>`-Einträge anpassen (vor dem Speichern).
    /// Gibt zurück, ob sich etwas geändert hat.
    pub fn sync_dlcs(&mut self, cat: &Catalog) -> bool {
        let mut needed: Vec<String> = Vec::new();
        for g in &self.grids {
            for b in &g.blocks {
                if let Some((d, _)) = cat.blocks.get(&b.def_id()) {
                    for x in &d.dlcs {
                        if !needed.contains(x) {
                            needed.push(x.clone());
                        }
                    }
                }
            }
        }
        // Unbekannte Blöcke: vorhandene Einträge behalten (Mod evtl. nicht geladen)
        let unknown = self.grids.iter().flat_map(|g| &g.blocks).any(|b| !cat.blocks.contains_key(&b.def_id()));
        if unknown {
            for d in &self.dlcs {
                if !needed.contains(d) {
                    needed.push(d.clone());
                }
            }
        }
        let mut current = self.dlcs.clone();
        let mut sorted_needed = needed.clone();
        current.sort();
        sorted_needed.sort();
        if current == sorted_needed {
            return false;
        }
        let nl = self.doc.line_ending().to_string();
        let Some(ship) = self.ship_mut() else { return false };
        // alte Einträge samt Leerraum davor entfernen
        let mut i = 0;
        while i < ship.children.len() {
            if ship.children[i].as_element().is_some_and(|e| e.name == "DLC") {
                ship.children.remove(i);
                if i > 0 && matches!(ship.children.get(i - 1), Some(LNode::Text(_))) {
                    ship.children.remove(i - 1);
                    i -= 1;
                }
            } else {
                i += 1;
            }
        }
        // `<DLC>` folgt auf `<Description>` bzw. `<DisplayName>` (Reihenfolge der Felder in MyObjectBuilder_DefinitionBase)
        let after = ship.child_index("Description").or_else(|| ship.child_index("DisplayName")).or_else(|| ship.child_index("Id")).map_or(0, |p| p + 1);
        let mut nodes = Vec::new();
        for d in &needed {
            nodes.push(LNode::raw_text(format!("{nl}      ")));
            nodes.push(LNode::Element(element_from_snippet(&format!("<DLC>{}</DLC>", escape(d.as_str()))).expect("gültig")));
        }
        ship.children.splice(after..after, nodes);
        self.dlcs = needed;
        true
    }
}
