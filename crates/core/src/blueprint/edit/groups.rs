//! Gruppen (Phase 6): CubeGrid/BlockGroups/MyObjectBuilder_BlockGroup mit Name und Blocks/Vector3I (Spiel-Position)
//! lesen und mit Undo ändern.

use super::history::{remove_positions, Edit, Op, Target};
use super::settings_xml::*;
use super::EditError;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::xml::lossless::{element_from_snippet, LNode};
use quick_xml::escape::escape;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GroupView {
    pub name: String,
    /// Blöcke (Index im Grid)
    pub blocks: Vec<usize>,
    /// Verweise ohne passenden Block
    pub missing: usize,
}

impl Blueprint {
    /// Spiel-Position → Blockindex für ein Grid.
    fn position_index(&self, cat: &Catalog, grid: usize) -> HashMap<[i32; 3], usize> {
        self.grids[grid]
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| (self.position_of(cat, &b.def_id(), b.min, b.orientation), i))
            .collect()
    }

    /// Gruppen eines Grids.
    pub fn groups(&self, cat: &Catalog, grid: usize) -> Vec<GroupView> {
        let Some(g) = self.target(Target::Grid(grid)) else { return Vec::new() };
        let Some(groups) = g.child("BlockGroups") else { return Vec::new() };
        let index = self.position_index(cat, grid);
        let doc = &self.doc;
        groups
            .children_named("MyObjectBuilder_BlockGroup")
            .map(|gr| {
                let mut blocks = Vec::new();
                let mut missing = 0;
                for v in gr.child("Blocks").into_iter().flat_map(|b| b.children_named("Vector3I")) {
                    let p = (|| Some([doc.child_text(v, "X")?.parse().ok()?, doc.child_text(v, "Y")?.parse().ok()?, doc.child_text(v, "Z")?.parse().ok()?]))();
                    match p.and_then(|p| index.get(&p)) {
                        Some(&i) => blocks.push(i),
                        None => missing += 1,
                    }
                }
                GroupView { name: doc.child_text(gr, "Name").unwrap_or_default(), blocks, missing }
            })
            .collect()
    }

    /// Gruppe anlegen, ändern oder löschen (ein Undo-Schritt).
    /// `name`: bestehende Gruppe (None = neu); `new_name`: neuer Name (None = löschen); `blocks`: neue Mitglieder
    /// (None = unverändert lassen).
    pub fn set_group(&mut self, cat: &Catalog, grid: usize, name: Option<&str>, new_name: Option<&str>, blocks: Option<&[usize]>) -> Result<(), EditError> {
        let g = self.target(Target::Grid(grid)).ok_or(EditError::NoSuchGrid)?;
        let doc = &self.doc;
        let nl = doc.line_ending();
        let grid_ws = child_ws(doc, g, &format!("{nl}          "));
        let ind = |lvl: usize| format!("{grid_ws}{}", "  ".repeat(lvl));
        let positions: Option<Vec<[i32; 3]>> = blocks.map(|list| {
            list.iter()
                .filter_map(|&i| self.grids[grid].blocks.get(i))
                .map(|b| self.position_of(cat, &b.def_id(), b.min, b.orientation))
                .collect()
        });
        let vectors = |ps: &[[i32; 3]], lvl: usize| -> String {
            ps.iter()
                .map(|p| format!("{}<Vector3I>{}<X>{}</X>{}<Y>{}</Y>{}<Z>{}</Z>{}</Vector3I>", ind(lvl), ind(lvl + 1), p[0], ind(lvl + 1), p[1], ind(lvl + 1), p[2], ind(lvl)))
                .collect()
        };
        let existing = g.child_index("BlockGroups");
        let old_groups = existing.map(|i| g.children[i].clone());
        let mut groups = match &old_groups {
            Some(n) => n.as_element().cloned().ok_or(EditError::NoSuchGrid)?,
            None => element_from_snippet(&format!("<BlockGroups>{}</BlockGroups>", ind(0))).expect("gültig"),
        };
        let found = name.and_then(|n| {
            groups.children.iter().position(|c| c.as_element().is_some_and(|e| e.name == "MyObjectBuilder_BlockGroup" && doc.child_text(e, "Name").as_deref() == Some(n)))
        });
        match (found, new_name) {
            (Some(i), None) => {
                let mut pos = vec![i];
                if i > 0 && matches!(&groups.children[i - 1], LNode::Text(_)) {
                    pos.insert(0, i - 1);
                }
                remove_positions(&mut groups, &pos);
            }
            (Some(i), Some(nn)) => {
                let gr = groups.children[i].as_element_mut().ok_or(EditError::NoSuchGrid)?;
                if let Some(n) = gr.child_mut("Name") {
                    n.set_text(nn);
                }
                if let Some(ps) = &positions {
                    let snippet = format!("<Blocks>{}{}</Blocks>", vectors(ps, 3), ind(2));
                    let node = element_from_snippet(&snippet).expect("gültig");
                    match gr.child_index("Blocks") {
                        Some(bi) => gr.children[bi] = LNode::Element(node),
                        None => insert_child(gr, &ind(2), node, &["Name"]),
                    }
                }
            }
            (None, Some(nn)) => {
                let ps = positions.unwrap_or_default();
                let snippet = format!(
                    "<MyObjectBuilder_BlockGroup>{}<Name>{}</Name>{}<Blocks>{}{}</Blocks>{}</MyObjectBuilder_BlockGroup>",
                    ind(2),
                    escape(nn),
                    ind(2),
                    vectors(&ps, 3),
                    ind(2),
                    ind(1)
                );
                let node = element_from_snippet(&snippet).expect("gültig");
                insert_child(&mut groups, &ind(1), node, &["MyObjectBuilder_BlockGroup"]);
            }
            (None, None) => return Ok(()),
        }
        let op = match (existing, old_groups) {
            (Some(i), Some(old)) => Op::Replace { t: Target::Grid(grid), pos: i, old: Box::new(old), new: Box::new(LNode::Element(groups)) },
            _ => {
                // neu: nach ConveyorLines bzw. CubeBlocks einfügen (Spielreihenfolge)
                let at = ["ConveyorLines", "CubeBlocks"].iter().filter_map(|n| g.child_index(n)).max().map_or(g.children.len(), |p| p + 1);
                Op::Insert { t: Target::Grid(grid), at, nodes: vec![LNode::raw_text(grid_ws.clone()), LNode::Element(groups)] }
            }
        };
        self.commit(Edit { label: "group", ops: vec![op] });
        Ok(())
    }
}
