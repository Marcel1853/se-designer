//! Förder-Netz (Phase 27): Welche Blöcke eines Grids sind über Förderanschlüsse verbunden, und wo liegen Lücken?
//!
//! Zwei Anschlüsse verbinden sich, wenn sie sich an derselben Zellgrenze gegenüberstehen und dieselbe Leitungsart
//! haben (klein/groß; Spielcode `ConveyorLinePosition.GetConnectingPosition`, `MyConveyorSegment.CanConnectTo`
//! vergleicht die Art). Ein Block verbindet alle seine Anschlüsse untereinander (vereinfacht: Sortierer, Ein-/
//! Ausgänge und abgeschaltete Blöcke werden nicht unterschieden). Nur innerhalb eines Grids – Verbinder,
//! Rotoren und Kolben zu anderen Grids zählen nicht. Fundstellen: docs/analyse/foerder-quellen.md.

pub mod ports;
pub mod route;
pub mod search;
pub mod tubes;

use crate::blueprint::view::block_cells;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::DefId;
use serde::Serialize;
use std::collections::HashMap;

/// Kein Anschluss bzw. Anschlüsse unbekannt (Modell fehlt) in [`GridNet::net`]
pub const NO_PORTS: i32 = -1;
pub const UNKNOWN: i32 = -2;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gap {
    pub block: usize,
    /// Zelle des Anschlusses im Grid und Richtung nach außen
    pub cell: [i32; 3],
    pub dir: [i32; 3],
    /// Block, der davor sitzt
    pub other: usize,
    /// „size“ = Gegenstück hat die andere Leitungsart (klein/groß), „blocked“ = der Block davor hat Förderanschlüsse,
    /// aber keinen an dieser Stelle (meist falsch gedreht)
    pub reason: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GridNet {
    /// je Block: Netz-Nummer (0 = größtes Netz) oder [`NO_PORTS`] / [`UNKNOWN`]
    pub net: Vec<i32>,
    /// Blöcke je Netz
    pub nets: Vec<usize>,
    pub gaps: Vec<Gap>,
    /// freie Anschlüsse (vor leerer Zelle oder einem Block ohne Förderanschluss)
    pub open: usize,
}

/// (Zelle, Richtung) eines Anschlusses im Grid
type PortKey = ([i32; 3], [i32; 3]);

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

impl Blueprint {
    pub fn conveyor_net(&self, cat: &Catalog, grid: usize) -> Option<GridNet> {
        let g = self.grids.get(grid)?;
        let cs = g.grid_size.cell_size_m();
        let n = g.blocks.len();
        let mut cache: HashMap<DefId, Option<Vec<ports::Port>>> = HashMap::new();
        let mut occupied: HashMap<[i32; 3], usize> = HashMap::new();
        // Anschlüsse im Grid: (Zelle, Richtung) → (Block, klein)
        let mut at: HashMap<PortKey, Vec<(usize, bool)>> = HashMap::new();
        let mut net = vec![NO_PORTS; n];
        let mut list: Vec<(usize, [i32; 3], [i32; 3], bool)> = Vec::new();
        for (bi, b) in g.blocks.iter().enumerate() {
            let id = b.def_id();
            let size = cat.blocks.get(&id).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]).map(|s| s.max(1));
            let (lo, hi) = block_cells(b, size);
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    for z in lo[2]..=hi[2] {
                        occupied.insert([x, y, z], bi);
                    }
                }
            }
            let ports = cache.entry(id.clone()).or_insert_with(|| ports::block_ports(cat, &id, cs));
            match ports {
                None => net[bi] = UNKNOWN,
                Some(ps) if !ps.is_empty() => {
                    net[bi] = 0;
                    for p in ps.iter() {
                        let cell = b.orientation.position_in_grid(b.min, size, Some(p.cell));
                        let dir = b.orientation.rotate(p.dir);
                        at.entry((cell, dir)).or_default().push((bi, p.small));
                        list.push((bi, cell, dir, p.small));
                    }
                }
                Some(_) => {}
            }
        }
        let mut parent: Vec<usize> = (0..n).collect();
        let mut gaps = Vec::new();
        let mut open = 0;
        for &(bi, cell, dir, small) in &list {
            let next = add(cell, dir);
            let back = dir.map(|v| -v);
            let partners = at.get(&(next, back)).map(Vec::as_slice).unwrap_or(&[]);
            if let Some(&(o, _)) = partners.iter().find(|(o, s)| *o != bi && *s == small) {
                let (ra, rb) = (find(&mut parent, bi), find(&mut parent, o));
                parent[ra] = rb;
                continue;
            }
            match occupied.get(&next) {
                // Nachbar mit eigenen Förderanschlüssen, aber keiner passt: Lücke
                Some(&o) if o != bi && net[o] >= 0 => {
                    let reason = if partners.iter().any(|(p, _)| *p == o) { "size" } else { "blocked" };
                    gaps.push(Gap { block: bi, cell, dir, other: o, reason });
                }
                Some(&o) if o == bi => {}
                // leere Zelle oder Block ohne Anschlüsse (Panzerung …): Anschluss bleibt frei
                _ => open += 1,
            }
        }
        // Netze nach Größe nummerieren (0 = größtes)
        let mut sizes: HashMap<usize, usize> = HashMap::new();
        for bi in (0..n).filter(|&b| net[b] >= 0) {
            *sizes.entry(find(&mut parent, bi)).or_default() += 1;
        }
        let mut roots: Vec<(usize, usize)> = sizes.into_iter().collect();
        roots.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let index: HashMap<usize, i32> = roots.iter().enumerate().map(|(i, (r, _))| (*r, i as i32)).collect();
        for bi in 0..n {
            if net[bi] >= 0 {
                net[bi] = index[&find(&mut parent, bi)];
            }
        }
        Some(GridNet { net, nets: roots.into_iter().map(|(_, s)| s).collect(), gaps, open })
    }
}
