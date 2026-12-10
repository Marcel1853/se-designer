//! Kopien von Blöcken: Kopieren/Einfügen und gespiegelte Kopien. Kopiert wird das ganze XML des
//! Blocks (Namen, Einstellungen, Inventar …); neu vergeben werden nur Lage, Ausrichtung und EntityId.

use super::history::{Edit, Op, Target};
use super::ops::{box_of, rotate_box, Clipboard, ClipItem, EditResult};
use super::xmlgen::{block_insert_point, new_entity_id, update_block, used_entity_ids};
use super::{EditError, EditRules};
use crate::blueprint::orient::{Mat3, Orientation};
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::DefId;
use crate::xml::lossless::{LElement, LNode};
use std::collections::{HashMap, HashSet};

/// Einzufügendes Element: XML, neue Ecke, Ausrichtung, neuer Subtype (falls anders), Definition.
type NewElement = (LElement, [i32; 3], Orientation, Option<String>, DefId);

/// Eingefügter Block: Eintrag der Zwischenablage, Min im Grid, Ausrichtung
pub(super) type Placed<'c> = (&'c ClipItem, [i32; 3], Orientation);

impl Blueprint {
    /// Kopien von Blöcken dieses Grids einfügen: (Index, neue Ecke, Ausrichtung, neuer Subtype).
    pub(super) fn insert_copies(
        &mut self,
        cat: &Catalog,
        grid: usize,
        items: &[(usize, [i32; 3], Orientation, Option<String>)],
        label: &'static str,
    ) -> Result<EditResult, EditError> {
        let pos = self.block_positions(grid);
        let cb = self.target(Target::Blocks(grid)).ok_or(EditError::NoSuchGrid)?;
        let elements: Vec<NewElement> = items
            .iter()
            .map(|(i, m, o, s)| {
                let b = &self.grids[grid].blocks[*i];
                let def = DefId::new(b.def_id().type_id, s.clone().unwrap_or(b.subtype.clone()));
                let el = cb.children[pos[*i]].as_element().cloned().expect("Blockelement");
                (el, *m, *o, s.clone(), def)
            })
            .collect();
        self.insert_elements(cat, grid, elements, label)
    }

    fn insert_elements(
        &mut self,
        cat: &Catalog,
        grid: usize,
        elements: Vec<NewElement>,
        label: &'static str,
    ) -> Result<EditResult, EditError> {
        let boxes: Vec<_> = elements.iter().map(|(_, m, o, _, d)| box_of(*m, o.rotated_size(self.def_size(cat, d)))).collect();
        Self::check_free(&self.occupancy(cat, grid, &HashSet::new()), &boxes)?;
        let mut ids = used_entity_ids(&self.doc);
        let cb = self.target(Target::Blocks(grid)).ok_or(EditError::NoSuchGrid)?;
        let (at, ws) = block_insert_point(&self.doc, cb);
        let mut nodes = Vec::new();
        for (mut el, m, o, sub, _) in elements {
            let id = el.child("EntityId").map(|_| new_entity_id(&mut ids));
            update_block(&self.doc, &mut el, m, o, sub.as_deref(), id);
            nodes.push(LNode::raw_text(ws.clone()));
            nodes.push(LNode::Element(el));
        }
        let first = self.grids[grid].blocks.len();
        let n = nodes.len() / 2;
        self.commit(Edit { label, ops: vec![Op::Insert { t: Target::Blocks(grid), at, nodes }] });
        self.sync_wheels(cat);
        Ok(EditResult { blocks: (first..first + n).collect(), ..Default::default() })
    }

    /// Auswahl eines Grids in die Zwischenablage (unabhängig von dieser Datei).
    /// Ausschneiden (Phase 46): kopieren und entfernen, ein Undo-Schritt (Räder der Aufhängungen gehen mit).
    pub fn cut_blocks(&mut self, cat: &Catalog, grid: usize, idx: &[usize]) -> Result<Clipboard, EditError> {
        let clip = self.copy_blocks(cat, grid, idx)?;
        self.remove_blocks(cat, &[(grid, idx.to_vec())])?;
        Ok(clip)
    }

    pub fn copy_blocks(&self, cat: &Catalog, grid: usize, idx: &[usize]) -> Result<Clipboard, EditError> {
        if idx.is_empty() {
            return Err(EditError::Empty);
        }
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        let pos = self.block_positions(grid);
        let cb = self.target(Target::Blocks(grid)).ok_or(EditError::NoSuchGrid)?;
        let mut lo = [i32::MAX; 3];
        let mut hi = [i32::MIN; 3];
        let mut items = Vec::new();
        for &i in idx {
            let b = g.blocks.get(i).ok_or(EditError::NoSuchBlock)?;
            let size = b.orientation.rotated_size(self.def_size(cat, &b.def_id()));
            let (blo, bhi) = box_of(b.min, size);
            for k in 0..3 {
                lo[k] = lo[k].min(blo[k]);
                hi[k] = hi[k].max(bhi[k]);
            }
            let el = self.doc.to_owned_element(cb.children[pos[i]].as_element().ok_or(EditError::NoSuchBlock)?);
            items.push(ClipItem { element: el, def: b.def_id(), min: b.min, orientation: b.orientation, size });
        }
        for it in &mut items {
            it.min = [it.min[0] - lo[0], it.min[1] - lo[1], it.min[2] - lo[2]];
        }
        Ok(Clipboard { grid_size: g.grid_size, items, size: [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1, hi[2] - lo[2] + 1] })
    }

    /// Zwischenablage einfügen: gedreht um `rot` (um die Mitte), linke untere Ecke bei `target_min`.
    pub fn paste(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, clip: &Clipboard, target_min: [i32; 3], rot: Mat3) -> Result<EditResult, EditError> {
        if !rot.is_rotation() {
            return Err(EditError::InvalidOrientation);
        }
        if self.grids.get(grid).ok_or(EditError::NoSuchGrid)?.grid_size != clip.grid_size {
            return Err(EditError::GridSize);
        }
        for it in &clip.items {
            self.check_new(cat, rules, grid, &it.def)?;
        }
        let placed = self.paste_layout(cat, clip, target_min, rot)?;
        // Einfügen hält, wenn ein eingefügter Block an einem vorhandenen hängt (`CheckMergeConnectivity`)
        if rules.check_mounts {
            let ok = placed.iter().any(|(it, m, o)| self.is_attached(cat, grid, &super::Candidate { def_id: &it.def, min: *m, orientation: *o }, &HashSet::new(), &[]));
            if !ok {
                return Err(EditError::NotAttached(vec![format!("{} Blöcke", placed.len())]));
            }
        }
        let elements = placed.into_iter().map(|(it, m, o)| (it.element.clone(), m, o, None, it.def.clone())).collect();
        self.insert_elements(cat, grid, elements, "paste")
    }

    /// Lage der eingefügten Blöcke: gedreht, Ecke der Gruppe bei `target_min` (Min und Ausrichtung je Eintrag).
    pub(super) fn paste_layout<'c>(&self, cat: &Catalog, clip: &'c Clipboard, target_min: [i32; 3], rot: Mat3) -> Result<Vec<Placed<'c>>, EditError> {
        let hi = [clip.size[0] - 1, clip.size[1] - 1, clip.size[2] - 1];
        let mut placed = Vec::new();
        for it in &clip.items {
            let base = self.def_size(cat, &it.def);
            let o = Orientation::from_matrix(&rot.mul(&it.orientation.matrix())).ok_or(EditError::InvalidOrientation)?;
            let m = rotate_box(it.min, it.size, rot, [0; 3], hi, o.rotated_size(base));
            placed.push((it, m, o));
        }
        let mut lo = [i32::MAX; 3];
        for (_, m, _) in &placed {
            for k in 0..3 {
                lo[k] = lo[k].min(m[k]);
            }
        }
        Ok(placed.into_iter().map(|(it, m, o)| (it, [m[0] - lo[0] + target_min[0], m[1] - lo[1] + target_min[1], m[2] - lo[2] + target_min[2]], o)).collect())
    }

    /// Gruppen nachführen: Verweis auf Position `alt` → `neu` (oder entfernen bei `None`).
    pub(super) fn group_update(&self, grid: usize, mapping: &HashMap<[i32; 3], Option<[i32; 3]>>) -> Vec<Op> {
        let Some(g) = self.target(Target::Grid(grid)) else { return Vec::new() };
        let Some(pos) = g.child_index("BlockGroups") else { return Vec::new() };
        let old = g.children[pos].clone();
        let Some(groups) = old.as_element() else { return Vec::new() };
        let doc = &self.doc;
        let read = |v: &LElement| -> Option<[i32; 3]> {
            Some([doc.child_text(v, "X")?.parse().ok()?, doc.child_text(v, "Y")?.parse().ok()?, doc.child_text(v, "Z")?.parse().ok()?])
        };
        let mut new_groups = groups.clone();
        let mut changed = false;
        let mut empty_groups = Vec::new();
        for (gi, group) in new_groups.children.iter_mut().enumerate() {
            let Some(group) = group.as_element_mut() else { continue };
            let Some(blocks) = group.child_mut("Blocks") else { continue };
            let mut remove = Vec::new();
            for (vi, v) in blocks.children.iter_mut().enumerate() {
                let Some(ve) = v.as_element_mut() else { continue };
                let Some(p) = read(ve) else { continue };
                match mapping.get(&p) {
                    Some(Some(n)) => {
                        for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
                            if let Some(c) = ve.child_mut(name) {
                                c.set_text(&n[k].to_string());
                            }
                        }
                        changed = true;
                    }
                    Some(None) => remove.push(vi),
                    None => {}
                }
            }
            if !remove.is_empty() {
                changed = true;
                let with_ws = with_preceding_ws(doc, &blocks.children, &remove);
                super::history::remove_positions(blocks, &with_ws);
                if blocks.elements().next().is_none() {
                    empty_groups.push(gi);
                }
            }
        }
        if !empty_groups.is_empty() {
            let with_ws = with_preceding_ws(doc, &new_groups.children, &empty_groups);
            super::history::remove_positions(&mut new_groups, &with_ws);
        }
        if !changed {
            return Vec::new();
        }
        vec![Op::Replace { t: Target::Grid(grid), pos, old: Box::new(old), new: Box::new(LNode::Element(new_groups)) }]
    }
}

/// Positionen plus jeweils den Leerraum direkt davor (aufsteigend, ohne Doppelte).
fn with_preceding_ws(doc: &crate::xml::lossless::LDoc, children: &[LNode], positions: &[usize]) -> Vec<usize> {
    let mut out = Vec::new();
    for &p in positions {
        if p > 0 && doc.raw_text(&children[p - 1]).is_some_and(|t| t.trim().is_empty()) {
            out.push(p - 1);
        }
        out.push(p);
    }
    out.sort_unstable();
    out.dedup();
    out
}
