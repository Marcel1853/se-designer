//! Grids in der Grid-Liste bearbeiten (Phase 43): ganzes Grid löschen und umbenennen.
//!
//! Der Grid-Name ist `<DisplayName>` im `<CubeGrid>` – unabhängig vom Namen der Blaupause (`<Id Subtype>` bzw.
//! Ordnername). Im Spiel erscheint er z. B. im Terminal und auf dem Info-Bildschirm. Fehlt das Feld, kommt es
//! wie in den vom Spiel geschriebenen Grids hinter `<CubeBlocks>` (siehe `wheels_xml.rs`).

use super::history::{Edit, Op, Target};
use super::EditError;
use crate::blueprint::Blueprint;
use crate::xml::lossless::{element_from_snippet, LNode};
use quick_xml::escape::escape;

impl Blueprint {
    /// Ein ganzes Grid samt Blöcken löschen; ein Undo-Schritt. Das letzte Grid bleibt (eine Blaupause braucht eins).
    pub fn delete_grid(&mut self, grid: usize) -> Result<(), EditError> {
        if grid >= self.grids.len() {
            return Err(EditError::NoSuchGrid);
        }
        if self.grids.len() == 1 {
            return Err(EditError::LastGrid);
        }
        let op = self.remove_grids_op(&[grid]).ok_or(EditError::NoSuchGrid)?;
        self.commit(Edit { label: "deleteGrid", ops: vec![op] });
        Ok(())
    }

    /// Grid umbenennen (`<DisplayName>`); ein Undo-Schritt. Leerer Name wird abgelehnt, gleicher Name tut nichts.
    pub fn rename_grid(&mut self, grid: usize, name: &str) -> Result<(), EditError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(EditError::EmptyName);
        }
        let el = self.target(Target::Grid(grid)).ok_or(EditError::NoSuchGrid)?;
        if self.doc.child_text(el, "DisplayName").as_deref() == Some(name) {
            return Ok(());
        }
        let new = LNode::Element(element_from_snippet(&format!("<DisplayName>{}</DisplayName>", escape(name))).expect("gültig"));
        let t = Target::Grid(grid);
        let op = match el.child_index("DisplayName") {
            Some(p) => Op::Replace { t, pos: p, old: Box::new(el.children[p].clone()), new: Box::new(new) },
            None => {
                let at = el.child_index("CubeBlocks").map_or(el.children.len(), |p| p + 1);
                // Einrückung wie vor dem ersten Kind-Element
                let ws = el.children.iter().position(|n| n.as_element().is_some()).and_then(|p| p.checked_sub(1))
                    .and_then(|p| self.doc.raw_text(&el.children[p])).filter(|s| s.trim().is_empty())
                    .unwrap_or("\n        ").to_string();
                Op::Insert { t, at, nodes: vec![LNode::raw_text(ws), new] }
            }
        };
        self.commit(Edit { label: "renameGrid", ops: vec![op] });
        Ok(())
    }
}
