//! Förderweg legen (Phase 34): kürzester Weg durch freie Zellen von einem freien Anschluss des Blocks A zu einem
//! freien Anschluss des Blocks B, dann Förderrohre bzw. -kurven setzen (ein Undo-Schritt).
//! - Freier Anschluss: die Zelle davor ist leer (Anschlüsse aus den Modell-Dummies, ports.rs).
//! - Beide Anschlüsse müssen dieselbe Leitungsart haben (klein/groß), die Rohre ebenso.
//! - Rohre: Blöcke vom Typ `ConveyorConnector` der Rastergröße, 1×1×1, ohne DLC, mit genau zwei Anschlüssen der
//!   Leitungsart – gerade (Anschlüsse gegenüber) bzw. Kurve (rechtwinklig); gibt es mehrere, der alphabetisch
//!   erste Subtype (eigene Festlegung). Die Ausrichtung ergibt sich aus den Anschlüssen des Rohrmodells.
//! - Suche: Breitensuche über Zellen im umschließenden Quader des Grids plus 3 Zellen Rand.

use super::ports::block_ports;
use crate::blueprint::edit::{EditError, EditResult, EditRules, NewBlock};
use crate::blueprint::orient::{Dir6, Orientation};
use crate::blueprint::view::block_cells;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::{DefId, GridSize};
use std::collections::{HashMap, HashSet, VecDeque};

type C = [i32; 3];

fn add(a: C, b: C) -> C {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn neg(a: C) -> C {
    a.map(|v| -v)
}

/// Gerades Rohr und Kurve: (Definition, Anschlussrichtungen im Block)
type Tube = (DefId, [C; 2]);

/// Rohre der Rastergröße und Leitungsart
pub fn tubes(cat: &Catalog, gs: GridSize, small: bool) -> Option<(Tube, Tube)> {
    let mut straight: Vec<Tube> = Vec::new();
    let mut curve: Vec<Tube> = Vec::new();
    for (id, (d, _)) in &cat.blocks {
        if id.type_id != "ConveyorConnector" || d.grid_size != Some(gs) || d.size.unwrap_or([1, 1, 1]) != [1, 1, 1] || !d.dlcs.is_empty() || d.public == Some(false) {
            continue;
        }
        let Some(ps) = block_ports(cat, id, gs.cell_size_m()) else { continue };
        if ps.len() != 2 || ps.iter().any(|p| p.small != small) {
            continue;
        }
        let dirs = [ps[0].dir, ps[1].dir];
        let dot: i32 = (0..3).map(|k| dirs[0][k] * dirs[1][k]).sum();
        match dot {
            -1 => straight.push((id.clone(), dirs)),
            0 => curve.push((id.clone(), dirs)),
            _ => {}
        }
    }
    let first = |v: &mut Vec<Tube>| {
        v.sort_by(|a, b| a.0.subtype_id.cmp(&b.0.subtype_id));
        v.first().cloned()
    };
    Some((first(&mut straight)?, first(&mut curve)?))
}

/// Ausrichtung, mit der die Anschlüsse `ports` (Block) genau in die Richtungen `want` (Grid) zeigen
fn orient_for(ports: [C; 2], want: [C; 2]) -> Option<Orientation> {
    Dir6::ALL.iter().flat_map(|&f| Dir6::ALL.iter().map(move |&u| Orientation { forward: f, up: u })).filter(Orientation::is_valid).find(|o| {
        let r = ports.map(|p| o.rotate(p));
        (r[0] == want[0] && r[1] == want[1]) || (r[0] == want[1] && r[1] == want[0])
    })
}

/// Freie Anschlüsse eines Blocks: (Zelle davor, Richtung nach außen, klein)
fn free_ports(bp: &Blueprint, cat: &Catalog, grid: usize, block: usize, occupied: &HashSet<C>) -> Vec<(C, C, bool)> {
    let g = &bp.grids[grid];
    let b = &g.blocks[block];
    let id = b.def_id();
    let size = cat.blocks.get(&id).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]).map(|s| s.max(1));
    block_ports(cat, &id, g.grid_size.cell_size_m())
        .unwrap_or_default()
        .into_iter()
        .map(|p| (add(b.orientation.position_in_grid(b.min, size, Some(p.cell)), b.orientation.rotate(p.dir)), b.orientation.rotate(p.dir), p.small))
        .filter(|(front, _, _)| !occupied.contains(front))
        .collect()
}

impl Blueprint {
    /// Förderweg von Block `a` zu Block `b` (gleiches Grid) legen.
    pub fn conveyor_route(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, a: usize, b: usize) -> Result<EditResult, EditError> {
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        if a == b || a >= g.blocks.len() || b >= g.blocks.len() {
            return Err(EditError::NoSuchBlock);
        }
        let mut occupied = HashSet::new();
        let (mut lo, mut hi) = ([i32::MAX; 3], [i32::MIN; 3]);
        for blk in &g.blocks {
            let size = cat.blocks.get(&blk.def_id()).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]).map(|s| s.max(1));
            let (l, h) = block_cells(blk, size);
            for x in l[0]..=h[0] {
                for y in l[1]..=h[1] {
                    for z in l[2]..=h[2] {
                        occupied.insert([x, y, z]);
                    }
                }
            }
            for k in 0..3 {
                lo[k] = lo[k].min(l[k] - 3);
                hi[k] = hi[k].max(h[k] + 3);
            }
        }
        let (pa, pb) = (free_ports(self, cat, grid, a, &occupied), free_ports(self, cat, grid, b, &occupied));
        let mut best: Option<(Vec<C>, C, C, bool)> = None;
        for small in [false, true] {
            let starts: Vec<(C, C)> = pa.iter().filter(|p| p.2 == small).map(|p| (p.0, p.1)).collect();
            let goals: HashMap<C, C> = pb.iter().filter(|p| p.2 == small).map(|p| (p.0, p.1)).collect();
            if starts.is_empty() || goals.is_empty() {
                continue;
            }
            // Breitensuche, Vorgänger je Zelle; Startzellen merken ihren Anschluss
            let mut prev: HashMap<C, Option<C>> = HashMap::new();
            let mut origin: HashMap<C, C> = HashMap::new();
            let mut queue = VecDeque::new();
            for (c, d) in &starts {
                if prev.insert(*c, None).is_none() {
                    origin.insert(*c, *d);
                    queue.push_back(*c);
                }
            }
            let mut found = None;
            while let Some(c) = queue.pop_front() {
                if let Some(&gd) = goals.get(&c) {
                    found = Some((c, gd));
                    break;
                }
                for d in Dir6::ALL.map(Dir6::vector) {
                    let n = add(c, d);
                    if (0..3).any(|k| n[k] < lo[k] || n[k] > hi[k]) || occupied.contains(&n) || prev.contains_key(&n) {
                        continue;
                    }
                    prev.insert(n, Some(c));
                    queue.push_back(n);
                }
            }
            let Some((end, gd)) = found else { continue };
            let mut path = vec![end];
            while let Some(Some(p)) = prev.get(path.last().unwrap()) {
                path.push(*p);
            }
            path.reverse();
            let sd = origin[&path[0]];
            if best.as_ref().is_none_or(|b| path.len() < b.0.len()) {
                best = Some((path, sd, gd, small));
            }
        }
        let (path, sd, gd, small) = best.ok_or(EditError::NoRoute)?;
        let ((straight, sp), (curve, cp)) = tubes(cat, g.grid_size, small).ok_or(EditError::NoTube)?;
        let color = g.blocks[a].color_mask;
        let mut blocks = Vec::new();
        for (i, &c) in path.iter().enumerate() {
            // zum Vorgänger (bzw. Anschluss von A) und zum Nachfolger (bzw. Anschluss von B)
            let back = if i == 0 { neg(sd) } else { [0, 1, 2].map(|k| path[i - 1][k] - c[k]) };
            let fwd = if i + 1 == path.len() { neg(gd) } else { [0, 1, 2].map(|k| path[i + 1][k] - c[k]) };
            let dot: i32 = (0..3).map(|k| back[k] * fwd[k]).sum();
            let (id, ports) = match dot {
                -1 => (&straight, sp),
                0 => (&curve, cp),
                _ => return Err(EditError::NoRoute),
            };
            let orientation = orient_for(ports, [back, fwd]).ok_or(EditError::NoRoute)?;
            blocks.push(NewBlock { type_id: id.type_id.clone(), subtype_id: id.subtype_id.clone(), min: c, orientation, color_mask: color });
        }
        self.place(cat, rules, grid, &blocks)
    }
}
