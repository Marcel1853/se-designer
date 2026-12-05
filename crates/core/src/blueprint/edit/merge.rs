//! Grids verbinden und trennen (Phase 32, Idee aus dem SE2-Prototyp „C.A.B.L.E“):
//! - Verbinden: alle Blöcke eines Grids in ein anderes übernehmen (anschweißen). Geht nur bei gleicher Rastergröße,
//!   wenn die Achsen beider Grids in 90°-Schritten zueinander stehen und die Zellen aufeinander liegen. Das XML der
//!   Blöcke bleibt erhalten (Einstellungen, Inventar, EntityId); neu sind nur Lage und Ausrichtung. Gruppen des
//!   übernommenen Grids (`<BlockGroups>`) gehen dabei verloren.
//! - Trennen: ausgewählte Blöcke als eigenes Grid in gleicher Lage (Kopie der Grid-Daten, neue EntityId).

use super::history::{Edit, Op, Target};
use super::ops::box_of;
use super::xmlgen::{block_insert_point, new_entity_id, update_block, used_entity_ids};
use super::{EditError, EditResult};
use crate::blueprint::orient::{Mat3, Orientation};
use crate::blueprint::{Blueprint, Pose};
use crate::catalog::Catalog;
use crate::xml::lossless::LNode;
use std::collections::{HashMap, HashSet};

type V = [f64; 3];

/// Spalten rechts, oben, hinten eines Grids (Welt)
fn cols(p: &Pose) -> [V; 3] {
    let f = crate::physics::vec::norm(p.forward);
    let u = crate::physics::vec::norm(p.up);
    [crate::physics::vec::cross(f, u), u, f.map(|v| -v)]
}

/// Abbildung Zelle in `src` → Zelle in `dst`: (Drehung, Verschiebung), wenn die Raster passen
pub fn cell_map(src: &Pose, dst: &Pose, cs: f64) -> Option<(Mat3, [i32; 3])> {
    let (a, b) = (cols(src), cols(dst));
    let dot = |x: V, y: V| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    // Spalte j = Bild von src-Achse j in dst-Achsen
    let mut m = [[0i32; 3]; 3];
    for (j, col) in m.iter_mut().enumerate() {
        for (i, v) in col.iter_mut().enumerate() {
            let d = dot(a[j], b[i]);
            if (d.abs() - 1.0).abs() < 1e-3 {
                *v = d.signum() as i32;
            } else if d.abs() > 1e-3 {
                return None;
            }
        }
    }
    let rot = Mat3(m);
    if !rot.is_rotation() {
        return None;
    }
    let d = [0, 1, 2].map(|k| src.position[k] - dst.position[k]);
    let t = [0, 1, 2].map(|i| dot(d, b[i]) / cs);
    let ti = t.map(|v| v.round() as i32);
    (0..3).all(|k| (t[k] - f64::from(ti[k])).abs() < 0.05).then_some((rot, ti))
}

impl Blueprint {
    /// Alle Blöcke von Grid `src` in Grid `dst` übernehmen; `src` verschwindet. Ergebnis: neue Blöcke in `dst`
    /// (Indizes nach dem Entfernen von `src`).
    pub fn merge_grids(&mut self, cat: &Catalog, src: usize, dst: usize) -> Result<EditResult, EditError> {
        if src == dst {
            return Err(EditError::Empty);
        }
        let (s, d) = (self.grids.get(src).ok_or(EditError::NoSuchGrid)?, self.grids.get(dst).ok_or(EditError::NoSuchGrid)?);
        if s.grid_size != d.grid_size {
            return Err(EditError::GridSize);
        }
        if s.blocks.is_empty() {
            return Err(EditError::Empty);
        }
        let (rot, t) = cell_map(&s.pose, &d.pose, s.grid_size.cell_size_m()).ok_or(EditError::NotAligned)?;
        let pos = self.block_positions(src);
        let cb = self.target(Target::Blocks(src)).ok_or(EditError::NoSuchGrid)?;
        let mut moved = Vec::new();
        let mut boxes = Vec::new();
        for (i, b) in s.blocks.iter().enumerate() {
            let size = b.orientation.rotated_size(self.def_size(cat, &b.def_id()));
            let hi = [0, 1, 2].map(|k| b.min[k] + size[k] - 1);
            let (p, q) = (rot.apply(b.min), rot.apply(hi));
            let min = [0, 1, 2].map(|k| p[k].min(q[k]) + t[k]);
            let o = Orientation::from_matrix(&rot.mul(&b.orientation.matrix())).ok_or(EditError::InvalidOrientation)?;
            let new_size = o.rotated_size(self.def_size(cat, &b.def_id()));
            boxes.push(box_of(min, new_size));
            let el = cb.children[pos[i]].as_element().cloned().ok_or(EditError::NoSuchBlock)?;
            moved.push((el, min, o));
        }
        Self::check_free(&self.occupancy(cat, dst, &HashSet::new()), &boxes)?;
        let dcb = self.target(Target::Blocks(dst)).ok_or(EditError::NoSuchGrid)?;
        let (at, ws) = block_insert_point(&self.doc, dcb);
        let mut nodes = Vec::new();
        for (mut el, min, o) in moved {
            update_block(&self.doc, &mut el, min, o, None, None);
            nodes.push(LNode::raw_text(ws.clone()));
            nodes.push(LNode::Element(el));
        }
        let first = self.grids[dst].blocks.len();
        let n = nodes.len() / 2;
        let remove = self.grid_remove_items(src);
        // erst einfügen, dann das Grid entfernen (die Indizes beziehen sich auf den Stand davor)
        self.commit(Edit { label: "mergeGrids", ops: vec![Op::Insert { t: Target::Blocks(dst), at, nodes }, Op::Remove { t: Target::Grids, items: remove }] });
        self.sync_wheels(cat);
        Ok(EditResult { blocks: (first..first + n).collect(), ..Default::default() })
    }

    /// Ausgewählte Blöcke als eigenes Grid abtrennen (gleiche Lage). Ergebnis: Index des neuen Grids.
    pub fn split_blocks(&mut self, cat: &Catalog, grid: usize, idx: &[usize]) -> Result<usize, EditError> {
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        if idx.is_empty() {
            return Err(EditError::Empty);
        }
        if idx.len() >= g.blocks.len() {
            return Err(EditError::WholeGrid);
        }
        let pos = self.block_positions(grid);
        let list = self.target(Target::Grids).ok_or(EditError::NoSuchGrid)?;
        let (grid_pos, grid_el) = list
            .children
            .iter()
            .enumerate()
            .filter(|(_, n)| n.as_element().is_some_and(|e| e.name == "CubeGrid"))
            .nth(grid)
            .and_then(|(p, n)| Some((p, n.as_element()?.clone())))
            .ok_or(EditError::NoSuchGrid)?;
        let cb = self.target(Target::Blocks(grid)).ok_or(EditError::NoSuchGrid)?;
        let mut sel: Vec<usize> = idx.to_vec();
        sel.sort_unstable();
        sel.dedup();
        // neues Grid: Kopie mit nur den ausgewählten Blöcken, ohne Gruppen, neue EntityId
        let mut new_grid = grid_el.clone();
        let (at, ws) = block_insert_point(&self.doc, cb);
        let closing = cb.children.get(at).cloned();
        let mut remove = Vec::new();
        let mut mapping = HashMap::new();
        let mut kids = Vec::new();
        for &i in &sel {
            let p = *pos.get(i).ok_or(EditError::NoSuchBlock)?;
            if p > 0 && self.doc.raw_text(&cb.children[p - 1]).is_some_and(|t| t.trim().is_empty()) {
                remove.push(p - 1);
            }
            remove.push(p);
            kids.push(LNode::raw_text(ws.clone()));
            kids.push(cb.children[p].clone());
            let b = &g.blocks[i];
            mapping.insert(self.position_of(cat, &b.def_id(), b.min, b.orientation), None);
        }
        kids.extend(closing);
        if let Some(c) = new_grid.child_mut("CubeBlocks") {
            c.children = kids;
        }
        if let Some(i) = new_grid.child_index("BlockGroups") {
            new_grid.children.remove(i);
        }
        let mut used = used_entity_ids(&self.doc);
        let id = new_entity_id(&mut used);
        for name in ["EntityId", "Name"] {
            if let Some(c) = new_grid.child_mut(name) {
                c.set_text(&id.to_string());
            }
        }
        remove.sort_unstable();
        remove.dedup();
        let items = remove.iter().map(|&p| (p, cb.children[p].clone())).collect();
        let ind = grid_pos.checked_sub(1).and_then(|p| self.doc.raw_text(&list.children[p])).filter(|t| t.trim().is_empty()).unwrap_or("\n        ").to_string();
        let mut ops = vec![Op::Remove { t: Target::Blocks(grid), items }];
        ops.extend(self.group_update(grid, &mapping));
        ops.push(Op::Insert { t: Target::Grids, at: grid_pos + 1, nodes: vec![LNode::raw_text(ind), LNode::Element(new_grid)] });
        self.commit(Edit { label: "splitBlocks", ops });
        self.sync_wheels(cat);
        Ok(grid + 1)
    }

    /// Knoten zum Entfernen eines ganzen Grids (samt Leerraum davor)
    fn grid_remove_items(&self, grid: usize) -> Vec<(usize, LNode)> {
        let Some(list) = self.target(Target::Grids) else { return Vec::new() };
        let mut items = Vec::new();
        if let Some((pos, n)) = list.children.iter().enumerate().filter(|(_, n)| n.as_element().is_some_and(|e| e.name == "CubeGrid")).nth(grid) {
            if pos > 0 && self.doc.raw_text(&list.children[pos - 1]).is_some_and(|t| t.trim().is_empty()) {
                items.push((pos - 1, list.children[pos - 1].clone()));
            }
            items.push((pos, n.clone()));
        }
        items
    }
}
