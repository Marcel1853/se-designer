//! Spiegelmodus wie im Spiel (Phase 13). Fundstellen: `docs/analyse/spiegelmodus-quellen.md`.
//!
//! - Ebenen je Grid wie `MyObjectBuilder_CubeGrid`: `XMirroxPlane`/`YMirroxPlane`/`ZMirroxPlane` (eine Zelle, es
//!   zählt die Koordinate der Achse) und `XMirroxOdd` … (Ebene zwischen zwei Zellen). Odd steht nur da, wenn es
//!   gesetzt ist (so speichert das Spiel).
//! - `MyCubeBuilderGizmo.MirrorBlockByPlane`: gespiegelt = 2 · Ebene − Position (− 1 bei Odd), also
//!   `plane2 = 2 · Ebene − Odd` in der doppelten Koordinate von [`super::ops::mirror_box`].
//! - Bauen: erst das Original, dann Achse für Achse X, Y, Z gespiegelte Kopien der bisherigen Menge (so entstehen
//!   auch XY, XZ, YZ, XYZ). Variante/Ausrichtung wie „Auswahl spiegeln“ (`MirroringBlock`, `MirroringX/Y/Z`).
//!   Kopien auf derselben Stelle entfallen, belegte Ziele werden übersprungen; alles ein Undo-Schritt.

use super::history::{Edit, Op, Target};
use super::ops::{box_of, mirror_box, mirror_rules, EditResult};
use super::{EditError, EditRules};
use crate::blueprint::mirror::mirror_orientation;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::DefId;
use crate::xml::lossless::{element_from_snippet, LNode};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const PLANE: [&str; 3] = ["XMirroxPlane", "YMirroxPlane", "ZMirroxPlane"];
const ODD: [&str; 3] = ["XMirroxOdd", "YMirroxOdd", "ZMirroxOdd"];
/// Reihenfolge der Felder in `<CubeGrid>` (`MyObjectBuilder_CubeGrid`) bis zu den Ebenen
const BEFORE: &[&str] = &[
    "SubtypeName", "EntityId", "PersistentFlags", "Name", "PositionAndOrientation", "LocalPositionAndOrientation", "GridSizeEnum",
    "CubeBlocks", "IsStatic", "IsUnsupportedStation", "Skeleton", "LinearVelocity", "AngularVelocity",
    "XMirroxPlane", "YMirroxPlane", "ZMirroxPlane", "XMirroxOdd", "YMirroxOdd", "ZMirroxOdd",
];

/// Eine Spiegelebene: Zelle auf der Achse und „zwischen zwei Zellen“
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymPlane {
    pub cell: i32,
    pub odd: bool,
}

impl SymPlane {
    pub fn plane2(self) -> i32 {
        2 * self.cell - i32::from(self.odd)
    }
}

impl Blueprint {
    /// Spiegelebenen eines Grids (X, Y, Z)
    pub fn symmetry(&self, grid: usize) -> [Option<SymPlane>; 3] {
        let Some(g) = self.target(Target::Grid(grid)) else { return [None; 3] };
        std::array::from_fn(|k| {
            let p = g.child(PLANE[k])?;
            let cell = p.attr(["x", "y", "z"][k])?.trim().parse::<f64>().ok()? as i32;
            let odd = self.doc.child_text(g, ODD[k]).is_some_and(|t| t.trim().eq_ignore_ascii_case("true"));
            Some(SymPlane { cell, odd })
        })
    }

    /// Spiegelebene setzen oder entfernen (ein Undo-Schritt).
    pub fn set_symmetry(&mut self, grid: usize, axis: usize, plane: Option<SymPlane>) -> Result<(), EditError> {
        if axis > 2 {
            return Err(EditError::InvalidOrientation);
        }
        if self.symmetry(grid)[axis] == plane {
            return Ok(());
        }
        let g = self.target(Target::Grid(grid)).ok_or(EditError::NoSuchGrid)?;
        // Ebene: vorhandene Zelle behalten, nur die Achse ändern (das Spiel speichert die angeklickte Zelle)
        let plane_xml = plane.map(|p| {
            let mut v = g
                .child(PLANE[axis])
                .map(|e| ["x", "y", "z"].map(|a| e.attr(a).and_then(|t| t.trim().parse::<f64>().ok()).unwrap_or(0.0) as i32))
                .unwrap_or([0; 3]);
            v[axis] = p.cell;
            format!(r#"<{} x="{}" y="{}" z="{}" />"#, PLANE[axis], v[0], v[1], v[2])
        });
        let odd_xml = plane.filter(|p| p.odd).map(|_| format!("<{}>true</{}>", ODD[axis], ODD[axis]));
        let before = self.history.undo.len();
        for (name, xml) in [(PLANE[axis], plane_xml), (ODD[axis], odd_xml)] {
            if let Some(op) = self.field_op(grid, name, xml.as_deref()) {
                self.commit(Edit { label: "symmetry", ops: vec![op] });
            }
        }
        self.merge_undo_since(before, "symmetry");
        Ok(())
    }

    /// Eine Operation, die das Feld `name` in `<CubeGrid>` setzt (`Some`) oder entfernt (`None`).
    pub(super) fn field_op(&self, grid: usize, name: &str, xml: Option<&str>) -> Option<Op> {
        let g = self.target(Target::Grid(grid))?;
        let t = Target::Grid(grid);
        let pos = g.child_index(name);
        match (pos, xml) {
            (None, None) => None,
            (Some(p), None) => {
                let mut items = Vec::new();
                if p > 0 && self.doc.raw_text(&g.children[p - 1]).is_some_and(|s| s.trim().is_empty()) {
                    items.push((p - 1, g.children[p - 1].clone()));
                }
                items.push((p, g.children[p].clone()));
                Some(Op::Remove { t, items })
            }
            (Some(p), Some(x)) => {
                let new = element_from_snippet(x).ok()?;
                Some(Op::Replace { t, pos: p, old: Box::new(g.children[p].clone()), new: Box::new(LNode::Element(new)) })
            }
            (None, Some(x)) => {
                let new = element_from_snippet(x).ok()?;
                let i = BEFORE.iter().position(|f| *f == name).unwrap_or(BEFORE.len());
                let at = BEFORE[..i].iter().filter_map(|f| g.child_index(f)).max().map_or(g.children.len(), |p| p + 1);
                // Einrückung wie beim ersten Kind-Element
                let ws = g
                    .children
                    .iter()
                    .position(|n| n.as_element().is_some())
                    .and_then(|p| p.checked_sub(1))
                    .and_then(|p| self.doc.raw_text(&g.children[p]))
                    .filter(|s| s.trim().is_empty())
                    .unwrap_or("\n          ")
                    .to_string();
                Some(Op::Insert { t, at, nodes: vec![LNode::raw_text(ws), LNode::Element(new)] })
            }
        }
    }

    /// Ziel eines gespiegelten Blocks: (Ecke, Kantenlängen, Definition)
    fn mirror_target(&self, cat: &Catalog, grid: usize, i: usize, axis: usize, plane2: i32) -> Option<([i32; 3], [i32; 3], DefId)> {
        let b = self.grids.get(grid)?.blocks.get(i)?;
        let def = b.def_id();
        let rules = mirror_rules(cat, &def);
        let (o, _) = mirror_orientation(b.orientation, axis, &rules);
        let new_def = DefId::new(def.type_id.clone(), rules.mirroring_block.clone().unwrap_or(def.subtype_id.clone()));
        let old_size = b.orientation.rotated_size(self.def_size(cat, &def));
        let new_size = o.rotated_size(self.def_size(cat, &new_def));
        Some((mirror_box(b.min, old_size, axis, plane2, new_size), new_size, new_def))
    }

    /// Gespiegelte Kopien der Blöcke `idx` an allen Ebenen anlegen. Gibt (alle Blöcke, übersprungen) zurück.
    /// Die Schritte hängen am letzten Undo-Schritt (siehe [`Self::merge_undo_since`]).
    fn symmetry_expand(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, idx: &[usize]) -> (Vec<usize>, usize) {
        let planes = self.symmetry(grid);
        let mut set: Vec<usize> = idx.to_vec();
        let mut skipped = 0;
        for (axis, plane) in planes.iter().enumerate() {
            let Some(p) = plane else { continue };
            let plane2 = p.plane2();
            let cells = self.occupancy(cat, grid, &HashSet::new());
            let mut taken: HashSet<[i32; 3]> = HashSet::new();
            let mut todo = Vec::new();
            // alle Ziele dieser Ebene (für die Montagepunkt-Prüfung: Kopien halten auch aneinander)
            let targets: Vec<(DefId, [i32; 3], crate::blueprint::orient::Orientation)> = set
                .iter()
                .filter_map(|&i| {
                    let (m, _, d) = self.mirror_target(cat, grid, i, axis, plane2)?;
                    let o = mirror_orientation(self.grids[grid].blocks[i].orientation, axis, &mirror_rules(cat, &self.grids[grid].blocks[i].def_id())).0;
                    Some((d, m, o))
                })
                .collect();
            for &i in &set {
                let Some((min, size, def)) = self.mirror_target(cat, grid, i, axis, plane2) else { continue };
                let b = &self.grids[grid].blocks[i];
                let own = box_of(b.min, b.orientation.rotated_size(self.def_size(cat, &b.def_id())));
                let (lo, hi) = box_of(min, size);
                if (lo, hi) == own {
                    continue; // liegt auf der Ebene
                }
                let mut free = self.check_new(cat, rules, grid, &def).is_ok();
                let mut mine = Vec::new();
                super::ops::for_cells(lo, hi, |c| {
                    if cells.contains_key(&c) || taken.contains(&c) {
                        free = false;
                    }
                    mine.push(c);
                });
                if free && rules.check_mounts {
                    // Spiegelkopie muss halten (an Vorhandenem oder an einer anderen Kopie dieser Ebene)
                    let others: Vec<super::Candidate> = targets.iter().map(|(d, m, o)| super::Candidate { def_id: d, min: *m, orientation: *o }).collect();
                    let o = mirror_orientation(self.grids[grid].blocks[i].orientation, axis, &mirror_rules(cat, &self.grids[grid].blocks[i].def_id())).0;
                    free = self.is_attached(cat, grid, &super::Candidate { def_id: &def, min, orientation: o }, &HashSet::new(), &others);
                }
                if free {
                    taken.extend(mine);
                    todo.push(i);
                } else {
                    skipped += 1;
                }
            }
            if todo.is_empty() {
                continue;
            }
            if let Ok(r) = self.mirror_blocks(cat, rules, grid, &todo, axis, plane2, true) {
                set.extend(r.blocks);
            }
        }
        (set, skipped)
    }

    /// Blöcke platzieren, mit Spiegelkopien an den Ebenen des Grids (ein Undo-Schritt).
    pub fn place_symmetric(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, blocks: &[super::NewBlock]) -> Result<EditResult, EditError> {
        let before = self.history.undo.len();
        let r = self.place(cat, rules, grid, blocks)?;
        let (all, skipped) = self.symmetry_expand(cat, rules, grid, &r.blocks);
        self.merge_undo_since(before, "place");
        Ok(EditResult { blocks: all, symmetry_skipped: skipped, ..r })
    }

    /// Einfügen mit Spiegelkopien (ein Undo-Schritt).
    pub fn paste_symmetric(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, clip: &super::Clipboard, target_min: [i32; 3], rot: crate::blueprint::orient::Mat3) -> Result<EditResult, EditError> {
        let before = self.history.undo.len();
        let r = self.paste(cat, rules, grid, clip, target_min, rot)?;
        let (all, skipped) = self.symmetry_expand(cat, rules, grid, &r.blocks);
        self.merge_undo_since(before, "paste");
        Ok(EditResult { blocks: all, symmetry_skipped: skipped, ..r })
    }

    /// Auswahl um die gespiegelten Blöcke erweitern (für Löschen und Anmalen): je Ebene der Block, der die Mitte
    /// des gespiegelten Ziels belegt.
    pub fn symmetry_selection(&self, cat: &Catalog, selection: &[(usize, Vec<usize>)]) -> Vec<(usize, Vec<usize>)> {
        selection
            .iter()
            .map(|(grid, idx)| {
                let mut set: Vec<usize> = idx.clone();
                for (axis, plane) in self.symmetry(*grid).iter().enumerate() {
                    let Some(p) = plane else { continue };
                    let cells = self.occupancy(cat, *grid, &HashSet::new());
                    let mut add = Vec::new();
                    for &i in &set {
                        let Some((min, size, _)) = self.mirror_target(cat, *grid, i, axis, p.plane2()) else { continue };
                        let center = std::array::from_fn(|k| min[k] + (size[k] - 1) / 2);
                        if let Some(&j) = cells.get(&center) {
                            add.push(j);
                        }
                    }
                    for j in add {
                        if !set.contains(&j) {
                            set.push(j);
                        }
                    }
                }
                (*grid, set)
            })
            .collect()
    }
}
