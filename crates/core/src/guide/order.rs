//! Baureihenfolge: vom Kern nach außen, jeder Block hängt flächig an einem schon gebauten.
//! Optionen (Phase 19): „vom Boden aus“ (Start = unterster Block, tiefere Blöcke zuerst – für Stationen) und
//! „über Montagepunkte“ (Nachbar nur, wenn sich passende Montageflächen berühren, wie beim Platzieren im Spiel;
//! `MyCubeGrid.CheckNeighborMountPoints`, siehe `docs/analyse/montagepunkte-quellen.md`).
//!
//! Kern = Hauptcockpit (`IsMainCockpit`) dieses Grids, sonst der Block nächst der Mitte. Breitensuche über
//! Blöcke, deren Zellen sich mit einer Fläche berühren. Innerhalb gleicher Tiefe: Panzerblöcke (TypeId
//! `CubeBlock`) zuerst, dann nach Abstand zum Kern. Nicht erreichte Teile werden als neue Insel mit eigenem
//! Start (nächster Block zum Kern) angehängt.

use super::cells;
use crate::blueprint::Grid;
use crate::catalog::Catalog;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    /// Index des Blocks im Grid
    pub block: usize,
    /// Block, an dem er hängt (None = Start einer Insel)
    pub parent: Option<usize>,
    /// 0 = Hauptteil, 1… = nicht verbundene Teile
    pub island: usize,
    /// Abstand vom Start der Insel in Nachbarschritten
    pub depth: usize,
}

/// Wie die Reihenfolge gebildet wird
#[derive(Debug, Clone, Copy, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OrderOptions {
    pub from_bottom: bool,
    pub mounts: bool,
}

const DIRS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

fn center(lo: [i32; 3], hi: [i32; 3]) -> [f64; 3] {
    [0, 1, 2].map(|k| f64::from(lo[k] + hi[k]) / 2.0)
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
}

pub fn build_order(grid: &Grid, cat: &Catalog) -> Vec<Step> {
    build_order_with(grid, cat, OrderOptions::default())
}

pub fn build_order_with(grid: &Grid, cat: &Catalog, opt: OrderOptions) -> Vec<Step> {
    let n = grid.blocks.len();
    if n == 0 {
        return Vec::new();
    }
    let boxes: Vec<([i32; 3], [i32; 3])> = grid.blocks.iter().map(|b| cells(b, cat)).collect();
    let centers: Vec<[f64; 3]> = boxes.iter().map(|&(l, h)| center(l, h)).collect();
    // Zelle → Block
    let mut owner: HashMap<[i32; 3], usize> = HashMap::new();
    for (i, &(lo, hi)) in boxes.iter().enumerate() {
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    owner.entry([x, y, z]).or_insert(i);
                }
            }
        }
    }
    // Nachbarn über die Außenflächen
    let neighbors = |i: usize| -> Vec<usize> {
        let (lo, hi) = boxes[i];
        let mut out = HashSet::new();
        for (axis, d) in DIRS.iter().enumerate().map(|(k, d)| (k / 2, d)) {
            let face = if d[axis] > 0 { hi[axis] + 1 } else { lo[axis] - 1 };
            let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
            for u in lo[a]..=hi[a] {
                for v in lo[b]..=hi[b] {
                    let mut c = [0; 3];
                    c[axis] = face;
                    c[a] = u;
                    c[b] = v;
                    if let Some(&j) = owner.get(&c) {
                        if j != i {
                            out.insert(j);
                        }
                    }
                }
            }
        }
        let mut v: Vec<usize> = out
            .into_iter()
            .filter(|&j| !opt.mounts || crate::blueprint::edit::blocks_connect(cat, &grid.blocks[i], &grid.blocks[j]))
            .collect();
        v.sort_unstable();
        v
    };
    let mid = {
        let s = centers.iter().fold([0.0; 3], |a, c| [a[0] + c[0], a[1] + c[1], a[2] + c[2]]);
        s.map(|v| v / n as f64)
    };
    let armor = |i: usize| grid.blocks[i].def_id().type_id == "CubeBlock";
    // Start: unterster Block (bei Gleichstand nächst der Mitte) bzw. Hauptcockpit/Mitte
    let low = |i: usize| boxes[i].0[1];
    let core = if opt.from_bottom {
        (0..n).min_by(|&a, &b| low(a).cmp(&low(b)).then(dist2(centers[a], mid).total_cmp(&dist2(centers[b], mid)))).unwrap_or(0)
    } else {
        grid.blocks.iter().position(|b| b.main_cockpit).unwrap_or_else(|| {
            (0..n).min_by(|&a, &b| dist2(centers[a], mid).total_cmp(&dist2(centers[b], mid))).unwrap_or(0)
        })
    };

    let mut built = vec![false; n];
    let mut steps = Vec::with_capacity(n);
    let mut island = 0;
    let mut start = Some(core);
    while let Some(s) = start {
        built[s] = true;
        steps.push(Step { block: s, parent: None, island, depth: 0 });
        let origin = centers[s];
        let mut frontier = vec![s];
        let mut depth = 0;
        while !frontier.is_empty() {
            depth += 1;
            let mut next: Vec<(usize, usize)> = Vec::new(); // (Block, Eltern)
            for &p in &frontier {
                for j in neighbors(p) {
                    if !built[j] {
                        built[j] = true;
                        next.push((j, p));
                    }
                }
            }
            next.sort_by(|a, b| {
                let by_height = if opt.from_bottom { low(a.0).cmp(&low(b.0)) } else { std::cmp::Ordering::Equal };
                by_height
                    .then(armor(b.0).cmp(&armor(a.0)))
                    .then(dist2(centers[a.0], origin).total_cmp(&dist2(centers[b.0], origin)))
                    .then(a.0.cmp(&b.0))
            });
            for &(j, p) in &next {
                steps.push(Step { block: j, parent: Some(p), island, depth });
            }
            frontier = next.into_iter().map(|(j, _)| j).collect();
        }
        island += 1;
        start = (0..n).filter(|&i| !built[i]).min_by(|&a, &b| {
            let h = if opt.from_bottom { low(a).cmp(&low(b)) } else { std::cmp::Ordering::Equal };
            h.then(dist2(centers[a], centers[core]).total_cmp(&dist2(centers[b], centers[core])))
        });
    }
    steps
}
