//! Förderweg legen (Phase 34, erweitert in Phase 42): vom zweiten (dritten, …) ausgewählten Block zum ersten bzw. zur
//! schon gelegten Leitung, dann Rohre setzen – alles ein Undo-Schritt.
//! - Enden: freie Anschlüsse (Zelle davor begehbar) und Abzweigungen: Ein ausgewähltes oder gerade gelegtes Förderstück
//!   ohne passenden freien Anschluss wird gegen ein T-Stück bzw. eine Weiche getauscht (tubes.rs).
//! - Begehbar: freie Zellen; mit „durch Wände“ auch Panzerblöcke 1×1×1 (Typ `CubeBlock`, alle Seiten dicht), die
//!   durch verstärkte Rohre ersetzt werden. Fenster, Schrägen und Funktionsblöcke nie. Suche: search.rs, im Quader des
//!   Grids plus 3 Zellen Rand.
//! - Offene Seite verstärkter Stücke: zum Raum (Nachbarzelle frei, nicht draußen), nach außen, oben oder unten.
//! - Danach Luft vorher/nachher: mehr undichte Belüfter oder weniger Räume → Hinweis.

use super::ports::block_ports;
use super::search::{search, End, WALL_COST};
use super::tubes::{branch_piece, orient, pair, pieces, Piece, C};
use crate::air::seal::{Seal, SealMap, DIRS};
use crate::blueprint::edit::{EditError, EditResult, EditRules, NewBlock};
use crate::blueprint::view::block_cells;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

fn add(a: C, b: C) -> C {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn neg(a: C) -> C {
    a.map(|v| -v)
}

/// Wohin zeigt die offene Seite verstärkter Rohre?
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OpenSide {
    #[default]
    Room,
    Outside,
    Up,
    Down,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RouteOptions {
    /// Subtype des geraden Stücks bzw. der Kurve (None = Standard)
    pub straight: Option<String>,
    pub curve: Option<String>,
    pub open_side: OpenSide,
    pub through_walls: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteOutcome {
    pub result: EditResult,
    pub tubes: usize,
    pub walls_replaced: usize,
    pub branches: usize,
    /// Luft danach schlechter (mehr undichte Belüfter oder weniger dichte Räume)
    pub air_worse: bool,
}

/// Belegung: Zelle → Blockindex, dazu Suchquader und Wandzellen
struct Cells {
    map: HashMap<C, usize>,
    lo: C,
    hi: C,
    walls: HashSet<C>,
}

fn is_wall(cat: &Catalog, id: &crate::defs::DefId) -> bool {
    id.type_id == "CubeBlock"
        && cat.blocks.get(id).is_some_and(|(d, _)| {
            let s = SealMap::new(d);
            d.size.unwrap_or([1, 1, 1]) == [1, 1, 1] && (0..6).all(|i| s.get([0, 0, 0], i) == Seal::Always)
        })
}

fn air_state(bp: &Blueprint, cat: &Catalog, grid: usize) -> (usize, usize) {
    crate::air::analyze(bp, cat, false).grids.get(grid).map_or((0, 0), |g| (g.open_vents.len(), g.rooms.len()))
}

impl Blueprint {
    fn route_cells(&self, cat: &Catalog, grid: usize) -> Cells {
        let g = &self.grids[grid];
        let mut c = Cells { map: HashMap::new(), lo: [i32::MAX; 3], hi: [i32::MIN; 3], walls: HashSet::new() };
        let mut wall_defs: HashMap<crate::defs::DefId, bool> = HashMap::new();
        for (bi, blk) in g.blocks.iter().enumerate() {
            let id = blk.def_id();
            let size = cat.blocks.get(&id).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]).map(|s| s.max(1));
            let (l, h) = block_cells(blk, size);
            let wall = *wall_defs.entry(id.clone()).or_insert_with(|| is_wall(cat, &id));
            for x in l[0]..=h[0] {
                for y in l[1]..=h[1] {
                    for z in l[2]..=h[2] {
                        c.map.insert([x, y, z], bi);
                        if wall {
                            c.walls.insert([x, y, z]);
                        }
                    }
                }
            }
            for k in 0..3 {
                c.lo[k] = c.lo[k].min(l[k] - 3);
                c.hi[k] = c.hi[k].max(h[k] + 3);
            }
        }
        c
    }

    /// Anschlüsse eines Blocks im Grid: (Zelle, Richtung nach außen, klein)
    fn world_ports(&self, cat: &Catalog, grid: usize, bi: usize) -> Vec<(C, C, bool)> {
        let g = &self.grids[grid];
        let b = &g.blocks[bi];
        let id = b.def_id();
        let size = cat.blocks.get(&id).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]).map(|s| s.max(1));
        block_ports(cat, &id, g.grid_size.cell_size_m())
            .unwrap_or_default()
            .into_iter()
            .map(|p| (b.orientation.position_in_grid(b.min, size, Some(p.cell)), b.orientation.rotate(p.dir), p.small))
            .collect()
    }

    /// Enden an einem Block: freie Anschlüsse und (bei Förderstücken) Abzweigungen
    fn route_ends(&self, cat: &Catalog, grid: usize, bi: usize, pass: &dyn Fn(C) -> bool, all: &[Piece]) -> Vec<End> {
        let ports = self.world_ports(cat, grid, bi);
        let mut out: Vec<End> = ports.iter().filter(|p| pass(add(p.0, p.1))).map(|p| End { cell: add(p.0, p.1), dir: neg(p.1), small: p.2, tap: None }).collect();
        let b = &self.grids[grid].blocks[bi];
        let Some(piece) = all.iter().find(|p| p.id == b.def_id()) else { return out };
        let have: Vec<C> = ports.iter().map(|p| p.1).collect();
        for d in DIRS {
            let n = add(b.min, d);
            if have.contains(&d) || !pass(n) {
                continue;
            }
            let mut need = have.clone();
            need.push(d);
            if branch_piece(all, piece.small, &need, piece.reinforced).is_some() {
                out.push(End { cell: n, dir: neg(d), small: piece.small, tap: Some(bi) });
            }
        }
        out
    }

    /// Förderweg von Block `a` zu Block `b` (gleiches Grid) mit Standard-Einstellungen.
    pub fn conveyor_route(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, a: usize, b: usize) -> Result<EditResult, EditError> {
        self.conveyor_route_multi(cat, rules, grid, &[a, b], &RouteOptions::default()).map(|o| o.result)
    }

    /// Förderweg vom ersten Block zu allen weiteren (nacheinander, jeweils an die nächste Stelle der Leitung).
    pub fn conveyor_route_multi(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, blocks: &[usize], opts: &RouteOptions) -> Result<RouteOutcome, EditError> {
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        let unique: HashSet<usize> = blocks.iter().copied().collect();
        if blocks.len() < 2 || unique.len() != blocks.len() || blocks.iter().any(|&b| b >= g.blocks.len()) {
            return Err(EditError::NoSuchBlock);
        }
        let mins: Vec<C> = blocks.iter().map(|&b| g.blocks[b].min).collect();
        let all = pieces(cat, rules, g.grid_size);
        let before = air_state(self, cat, grid);
        let start = self.history.undo.len();
        let mut out = RouteOutcome::default();
        let mut laid: Vec<C> = Vec::new();
        for &target in &mins[1..] {
            if let Err(e) = self.route_one(cat, rules, grid, (mins[0], target), &mut laid, &all, opts, &mut out) {
                while self.history.undo.len() > start {
                    self.undo();
                    self.history.redo.pop();
                }
                return Err(e);
            }
        }
        self.merge_undo_since(start, "place");
        let after = air_state(self, cat, grid);
        out.air_worse = after.0 > before.0 || after.1 < before.1;
        let cells = self.route_cells(cat, grid);
        let mut idx: Vec<usize> = laid.iter().filter_map(|c| cells.map.get(c).copied()).collect();
        idx.sort_unstable();
        idx.dedup();
        out.result.blocks = idx;
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn route_one(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, (from, to): (C, C), laid: &mut Vec<C>, all: &[Piece], opts: &RouteOptions, out: &mut RouteOutcome) -> Result<(), EditError> {
        let cells = self.route_cells(cat, grid);
        let cost = |c: C| -> Option<u32> {
            if (0..3).any(|k| c[k] < cells.lo[k] || c[k] > cells.hi[k]) {
                return None;
            }
            match cells.map.get(&c) {
                None => Some(1),
                Some(_) if opts.through_walls && cells.walls.contains(&c) => Some(WALL_COST),
                Some(_) => None,
            }
        };
        let pass = |c: C| cost(c).is_some();
        let s = *cells.map.get(&from).ok_or(EditError::NoSuchBlock)?;
        let t = *cells.map.get(&to).ok_or(EditError::NoSuchBlock)?;
        let starts = self.route_ends(cat, grid, t, &pass, all);
        let mut anchors: Vec<usize> = vec![s];
        anchors.extend(laid.iter().filter_map(|c| cells.map.get(c).copied()).filter(|&b| b != t));
        anchors.sort_unstable();
        anchors.dedup();
        let goals: Vec<End> = anchors.iter().flat_map(|&b| self.route_ends(cat, grid, b, &pass, all)).collect();
        let (path, se, ge) = search(&starts, &goals, cost).ok_or(EditError::NoRoute)?;
        let outside = match opts.open_side {
            OpenSide::Room | OpenSide::Outside => crate::air::outside_cells(&self.grids[grid], cat),
            _ => HashSet::new(),
        };
        let prefer = |c: C, used: &[C]| -> Vec<C> {
            match opts.open_side {
                OpenSide::Up => vec![[0, 1, 0]],
                OpenSide::Down => vec![[0, -1, 0]],
                side => DIRS
                    .into_iter()
                    .filter(|d| !used.contains(d))
                    .filter(|d| {
                        let n = add(c, *d);
                        let free = !cells.map.contains_key(&n) || path.contains(&n);
                        if side == OpenSide::Room { free && !outside.contains(&n) } else { outside.contains(&n) }
                    })
                    .collect(),
            }
        };
        let blocks = &self.grids[grid].blocks;
        let color = blocks[s].color_mask;
        let mut remove: Vec<usize> = Vec::new();
        let mut new: Vec<NewBlock> = Vec::new();
        let mut put = |p: &Piece, min: C, orientation, color_mask| new.push(NewBlock { type_id: p.id.type_id.clone(), subtype_id: p.id.subtype_id.clone(), min, orientation, color_mask });
        for (i, &c) in path.iter().enumerate() {
            let back = if i == 0 { se.dir } else { [0, 1, 2].map(|k| path[i - 1][k] - c[k]) };
            let fwd = if i + 1 == path.len() { ge.dir } else { [0, 1, 2].map(|k| path[i + 1][k] - c[k]) };
            let wall = cells.map.get(&c).copied();
            let (st, cu) = pair(all, se.small, (opts.straight.as_deref(), opts.curve.as_deref()), wall.is_some()).ok_or(EditError::NoTube)?;
            let piece = match (0..3).map(|k| back[k] * fwd[k]).sum::<i32>() {
                -1 => st,
                0 => cu,
                _ => return Err(EditError::NoRoute),
            };
            let o = orient(piece, &[back, fwd], true, &prefer(c, &[back, fwd])).ok_or(EditError::NoRoute)?;
            put(piece, c, o, wall.map_or(color, |w| blocks[w].color_mask));
            if let Some(w) = wall {
                remove.push(w);
                out.walls_replaced += 1;
            }
            out.tubes += 1;
        }
        let mut taps = Vec::new();
        for e in [se, ge] {
            let Some(bi) = e.tap else { continue };
            let b = &blocks[bi];
            let mut need: Vec<C> = self.world_ports(cat, grid, bi).iter().map(|p| p.1).collect();
            need.push(neg(e.dir));
            let reinforced = all.iter().find(|p| p.id == b.def_id()).is_some_and(|p| p.reinforced);
            let piece = branch_piece(all, e.small, &need, reinforced).ok_or(EditError::NoTube)?;
            let o = orient(piece, &need, false, &prefer(b.min, &need)).ok_or(EditError::NoTube)?;
            put(piece, b.min, o, b.color_mask);
            remove.push(bi);
            taps.push(b.min);
            out.branches += 1;
        }
        if !remove.is_empty() {
            self.remove_blocks(cat, &[(grid, remove)])?;
        }
        self.place(cat, rules, grid, &new)?;
        laid.extend(path);
        laid.extend(taps);
        Ok(())
    }
}
