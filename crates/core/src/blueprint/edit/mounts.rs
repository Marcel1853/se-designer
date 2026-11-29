//! Montagepunkte beim Platzieren (Phase 14): Ein Block hält nur, wenn ein Montagepunkt einen passenden
//! Montagepunkt eines Nachbarn berührt. Fundstellen: `docs/analyse/montagepunkte-quellen.md`.
//!
//! - `MyCubeBlockDefinition.SetMountPoints`: Wand-Koordinaten (Start/End) → Blockzellen über
//!   `TransformMountPointPosition`, Ecken um 0,001 eingerückt, ±0,0004 dick um die Wand.
//! - Ohne `<MountPoints>` (`InitMountPoints`): volle Flächen auf allen sechs Seiten (ebenfalls eingerückt).
//! - `MyCubeGrid.TransformMountPoints`: mit der Blockausrichtung ins Grid.
//! - `MyCubeGrid.CheckNeighborMountPoints`/`CheckMountPointsForSide`: Normalen entgegengesetzt, beide `Enabled`,
//!   `CheckMountsExclusionMask` (ExclusionMask & PropertiesMask in beide Richtungen 0), `CheckCouplingTags`,
//!   Quader schneiden sich (`BoundingBox.Intersects`).

use super::ops::box_of;
use crate::air::seal::{wall_normal, WALL_OFFSET, WALL_T};
use crate::blueprint::orient::Orientation;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::{BlockDef, DefId};
use serde::Serialize;
use std::collections::HashSet;

/// Montagefläche im Grid: Zelle i reicht von i bis i + 1
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GridMount {
    pub normal: [i32; 3],
    pub lo: [f32; 3],
    pub hi: [f32; 3],
    #[serde(skip)]
    pub exclusion: u8,
    #[serde(skip)]
    pub properties: u8,
    #[serde(skip)]
    pub tag: Option<String>,
    #[serde(skip)]
    pub with_itself: bool,
}

/// `TransformMountPointPosition`: Wand-Koordinaten (Zeilenvektor · Wandmatrix) + Versatz · Größe
fn wall_to_block(w: [f32; 3], side: usize, size: [i32; 3]) -> [f32; 3] {
    let m = WALL_T[side];
    let o = WALL_OFFSET[side];
    [0, 1, 2].map(|j| w[0] * m[0][j] + w[1] * m[1][j] + w[2] * m[2][j] + o[j] * size[j] as f32)
}

/// Montageflächen eines Blocks in Blockzellen (0 … Größe): (Normale, lo, hi, Maske, Eigenschaften, Tag, mit sich selbst)
fn block_mounts(def: &BlockDef) -> Vec<GridMount> {
    let size = def.size.unwrap_or([1, 1, 1]).map(|s| s.max(1));
    if !def.mount_points_defined {
        // volle Flächen auf allen Seiten
        return (0..6)
            .map(|d| {
                let axis = d / 2;
                let plus = d % 2 == 0;
                let mut normal = [0; 3];
                normal[axis] = if plus { 1 } else { -1 };
                let mut lo = [0.001f32; 3];
                let mut hi = size.map(|s| s as f32 - 0.001);
                let at = if plus { size[axis] as f32 } else { 0.0 };
                lo[axis] = at - 0.0004;
                hi[axis] = at + 0.0004;
                GridMount { normal, lo, hi, exclusion: 0, properties: 0, tag: None, with_itself: false }
            })
            .collect();
    }
    def.mount_points
        .iter()
        .map(|mp| {
            let side = mp.side as usize;
            let a = [mp.start[0].min(mp.end[0]) + 0.001, mp.start[1].min(mp.end[1]) + 0.001, 0.0004];
            let b = [mp.start[0].max(mp.end[0]) - 0.001, mp.start[1].max(mp.end[1]) - 0.001, -0.0004];
            let (p, q) = (wall_to_block(a, side, size), wall_to_block(b, side, size));
            GridMount {
                normal: wall_normal(side),
                lo: [0, 1, 2].map(|k| p[k].min(q[k])),
                hi: [0, 1, 2].map(|k| p[k].max(q[k])),
                exclusion: mp.exclusion_mask,
                properties: mp.properties_mask,
                tag: mp.coupling_tag.clone(),
                with_itself: mp.allow_coupling_with_itself,
            }
        })
        .collect()
}

/// Montageflächen eines Blocks im Grid (Ecke `min`, Ausrichtung `o`)
pub fn grid_mounts(def: &BlockDef, min: [i32; 3], o: Orientation) -> Vec<GridMount> {
    let size = def.size.unwrap_or([1, 1, 1]).map(|s| s.max(1));
    let b = o.basis(); // Spalten: rechts, oben, hinten des Blocks in Grid-Achsen
    let rot = |p: [f32; 3]| [0, 1, 2].map(|k| b[0][k] as f32 * p[0] + b[1][k] as f32 * p[1] + b[2][k] as f32 * p[2]);
    // Verschiebung: gedrehter Quader [0, Größe] soll bei `min` beginnen
    let corner = rot(size.map(|s| s as f32));
    let shift = [0, 1, 2].map(|k| min[k] as f32 - corner[k].min(0.0));
    block_mounts(def)
        .into_iter()
        .map(|m| {
            let (p, q) = (rot(m.lo), rot(m.hi));
            let n = m.normal;
            GridMount {
                normal: [0, 1, 2].map(|k| b[0][k] * n[0] + b[1][k] * n[1] + b[2][k] * n[2]),
                lo: [0, 1, 2].map(|k| p[k].min(q[k]) + shift[k]),
                hi: [0, 1, 2].map(|k| p[k].max(q[k]) + shift[k]),
                ..m
            }
        })
        .collect()
}

/// `CheckMountsExclusionMask` (true = schließen sich aus) und `CheckCouplingTags`
fn compatible(a: &GridMount, b: &GridMount, same_def: bool) -> bool {
    if a.exclusion & b.properties != 0 || b.exclusion & a.properties != 0 {
        return false;
    }
    match (&a.tag, &b.tag) {
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
        (Some(x), Some(y)) => {
            if same_def && !(a.with_itself && b.with_itself) {
                return false;
            }
            x.contains(y.as_str()) || y.contains(x.as_str())
        }
    }
}

fn touches(a: &GridMount, b: &GridMount) -> bool {
    a.normal == b.normal.map(|v| -v) && (0..3).all(|k| a.lo[k] <= b.hi[k] && b.lo[k] <= a.hi[k])
}

/// Ein neuer oder gedachter Block
pub struct Candidate<'a> {
    pub def_id: &'a DefId,
    pub min: [i32; 3],
    pub orientation: Orientation,
}

impl Blueprint {
    /// Hält der Block `c` im Grid? Nachbarn sind die vorhandenen Blöcke (ohne `skip`) und `extra`.
    /// In einem leeren Grid (ohne Nachbarn überhaupt) gilt jeder Block als verbunden.
    pub fn is_attached(&self, cat: &Catalog, grid: usize, c: &Candidate, skip: &HashSet<usize>, extra: &[Candidate]) -> bool {
        let Some((def, _)) = cat.blocks.get(c.def_id) else { return true };
        let Some(g) = self.grids.get(grid) else { return true };
        let others = g.blocks.iter().enumerate().filter(|(i, _)| !skip.contains(i)).count() + extra.len();
        if others == 0 {
            return true;
        }
        let mine = grid_mounts(def, c.min, c.orientation);
        let (lo, hi) = box_of(c.min, c.orientation.rotated_size(def.size.unwrap_or([1, 1, 1])));
        // Nachbarn: Blöcke, deren Quader den eigenen (um eine Zelle erweitert) berühren
        let near = |min: [i32; 3], size: [i32; 3]| {
            let (a, b) = box_of(min, size);
            (0..3).all(|k| a[k] <= hi[k] + 1 && b[k] >= lo[k] - 1)
        };
        let check = |id: &DefId, min: [i32; 3], o: Orientation| -> bool {
            let Some((d, _)) = cat.blocks.get(id) else { return false };
            if !near(min, o.rotated_size(d.size.unwrap_or([1, 1, 1]))) {
                return false;
            }
            let theirs = grid_mounts(d, min, o);
            let same = id == c.def_id;
            mine.iter().any(|a| theirs.iter().any(|b| touches(a, b) && compatible(a, b, same)))
        };
        g.blocks.iter().enumerate().any(|(i, b)| !skip.contains(&i) && check(&b.def_id(), b.min, b.orientation))
            || extra.iter().any(|e| check(e.def_id, e.min, e.orientation))
    }

    /// Blöcke eines Grids ohne Verbindung zu einem Nachbarn (Prüfung, z. B. nach dem Verschieben)
    pub fn unattached_blocks(&self, cat: &Catalog, grid: usize) -> Vec<usize> {
        let Some(g) = self.grids.get(grid) else { return Vec::new() };
        if g.blocks.len() < 2 {
            return Vec::new();
        }
        (0..g.blocks.len())
            .filter(|&i| {
                let b = &g.blocks[i];
                let id = b.def_id();
                let skip: HashSet<usize> = [i].into();
                !self.is_attached(cat, grid, &Candidate { def_id: &id, min: b.min, orientation: b.orientation }, &skip, &[])
            })
            .collect()
    }
}

/// Hängen zwei Blöcke über Montagepunkte zusammen (für die Bauanleitung)? Unbekannte Definitionen gelten als
/// verbunden, damit die Reihenfolge dann wie bisher über Flächen läuft.
pub(crate) fn blocks_connect(cat: &Catalog, a: &crate::blueprint::Block, b: &crate::blueprint::Block) -> bool {
    let (ia, ib) = (a.def_id(), b.def_id());
    let (Some((da, _)), Some((db, _))) = (cat.blocks.get(&ia), cat.blocks.get(&ib)) else { return true };
    let ma = grid_mounts(da, a.min, a.orientation);
    let mb = grid_mounts(db, b.min, b.orientation);
    let same = ia == ib;
    ma.iter().any(|x| mb.iter().any(|y| touches(x, y) && compatible(x, y, same)))
}
