//! Luftdichtheit und Belüfter (Phase 8): Räume finden, Lecks zeigen, Füll- und Abpumpzeiten.
//!
//! Wie im Spiel (`MyGridGasSystem`): Luft geht von Zelle a zur Nachbarzelle b, außer die Seite von a in Richtung
//! b oder die Seite von b in Richtung a ist dicht (`IsAirtightBetweenPositions`). Jedes Grid ist ein eigenes
//! System. Räume = Zellen, die von außerhalb des Grids nicht erreichbar sind. Raumvolumen in Einheiten =
//! Zellen · Rastergröße³ (`MyOxygenRoom.MaxOxygen`); ein Belüfter schafft höchstens
//! `VentilationCapacityPerSecond` Einheiten je Sekunde (`MyAirVent.Sink_ComputeRequiredGas`). Sein Raum ist die
//! Zelle am Dummy `vent_001` (`MyAirVent.GetOxygenBlock`). Fundstellen: docs/analyse/luftdicht-quellen.md.

mod occupancy;
pub mod seal;

pub use occupancy::outside_cells;

/// Leck: Zelle und Richtung nach draußen
pub type Leak = ([i32; 3], [i32; 3]);

/// Größte Schleuse in Zellen (eigene Festlegung, im UI als Annahme)
pub const AIRLOCK_MAX_CELLS: usize = 12;

use crate::blueprint::{Block, Blueprint, Grid};
use crate::catalog::Catalog;
use crate::defs::DefId;
use occupancy::{add, DoorKind, Occupancy};
use seal::DIRS;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VentInfo {
    /// Index des Blocks im Grid
    pub block: usize,
    /// Einheiten je Sekunde
    pub capacity: f64,
    /// Zelle, die der Belüfter versorgt
    pub cell: [i32; 3],
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    pub cells: Vec<[i32; 3]>,
    pub volume_m3: f64,
    /// Sauerstoff für eine Füllung (Einheiten wie Tankinhalt)
    pub oxygen: f64,
    pub vents: Vec<VentInfo>,
    /// Sekunden (None = kein Belüfter)
    pub fill_s: Option<f64>,
    pub drain_s: Option<f64>,
    /// angrenzende Türen (Blockindex)
    pub doors: Vec<usize>,
    /// Schleuse (eigene Festlegung): höchstens `AIRLOCK_MAX_CELLS` Zellen, mindestens zwei Türen, eine nach draußen
    pub airlock: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenVent {
    pub vent: VentInfo,
    /// Weg vom Belüfter nach draußen (Zellen)
    pub path: Vec<[i32; 3]>,
    /// Leck: letzte Zelle am Schiff und Richtung nach draußen
    pub leak: Option<Leak>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GridAir {
    pub grid: usize,
    pub cell_m: f64,
    pub rooms: Vec<Room>,
    /// Belüfter, deren Zelle mit draußen verbunden ist (undicht)
    pub open_vents: Vec<OpenVent>,
    /// Sauerstofftanks im Grid (Phase 19): Name, Anzahl, Inhalt je Tank in L (`Capacity`). Raum-Einheiten = Liter
    /// Tankinhalt: `MyGasTank.Init` gibt bis 5 % der `Capacity` je Sekunde ab, `MyAirVent.Transfer` bucht dieselbe
    /// Menge in den Raum (docs/analyse/luftdicht-quellen.md).
    pub oxygen_tanks: Vec<OxygenTanks>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OxygenTanks {
    pub name: crate::catalog::LocalizedName,
    pub count: usize,
    pub capacity_l: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AirReport {
    pub grids: Vec<GridAir>,
    /// Blöcke ohne Definition (zählen als undicht)
    pub unknown_blocks: usize,
}

/// Zelle am Dummy `vent_001` des Belüfter-Modells (sonst die Blockmitte).
fn vent_cell(b: &Block, grid: &Grid, cat: &Catalog, occ_min: [i32; 3], size: [i32; 3]) -> [i32; 3] {
    let basis = b.orientation.basis();
    let r = b.orientation.rotated_size(size);
    let cell_m = grid.grid_size.cell_size_m() as f32;
    // Blockmitte in Zellkoordinaten (Zellmitten liegen auf ganzen Zahlen)
    let center = [0, 1, 2].map(|k| occ_min[k] as f32 + (r[k] - 1) as f32 / 2.0);
    let id = b.def_id();
    let offset = cat.blocks.get(&id).and_then(|(d, _)| d.model_offset).unwrap_or([0.0; 3]);
    let dummy = cat
        .block_model_path(&id)
        .and_then(|(p, _)| crate::models::dummies(&p).ok())
        .and_then(|ds| ds.into_iter().find(|(n, _)| n.eq_ignore_ascii_case("vent_001")))
        .map(|(_, m)| [m[12], m[13], m[14]]);
    let Some(t) = dummy else { return center.map(|c| c.round() as i32) };
    let local = [t[0] + offset[0] as f32, t[1] + offset[1] as f32, t[2] + offset[2] as f32];
    let g = [0, 1, 2].map(|k| local[0] * basis[0][k] as f32 + local[1] * basis[1][k] as f32 + local[2] * basis[2][k] as f32);
    [0, 1, 2].map(|k| (center[k] + g[k] / cell_m).round() as i32)
}

fn analyze_grid(gi: usize, grid: &Grid, cat: &Catalog, doors_open: bool, unknown: &mut usize) -> GridAir {
    let cell_m = grid.grid_size.cell_size_m();
    let occ = Occupancy::new(grid, cat, unknown);
    let mut out = GridAir { grid: gi, cell_m, rooms: Vec::new(), open_vents: Vec::new(), oxygen_tanks: oxygen_tanks(grid, cat) };
    if occ.cells.is_empty() {
        return out;
    }
    let lo = [0, 1, 2].map(|k| occ.cells.keys().map(|c| c[k]).min().unwrap_or(0) - 1);
    let hi = [0, 1, 2].map(|k| occ.cells.keys().map(|c| c[k]).max().unwrap_or(0) + 1);
    let inside = |c: [i32; 3]| (0..3).all(|k| c[k] >= lo[k] && c[k] <= hi[k]);
    let on_border = |c: [i32; 3]| (0..3).any(|k| c[k] == lo[k] || c[k] == hi[k]);
    // Bereiche: 0 = draußen, 1… = Räume
    let mut region: HashMap<[i32; 3], usize> = HashMap::new();
    let flood = |start: [i32; 3], id: usize, region: &mut HashMap<[i32; 3], usize>| -> Vec<[i32; 3]> {
        let mut cells = vec![start];
        let mut q = VecDeque::from([start]);
        region.insert(start, id);
        while let Some(c) = q.pop_front() {
            for d in DIRS {
                let n = add(c, d);
                if inside(n) && !region.contains_key(&n) && occ.passable(c, d, doors_open) {
                    region.insert(n, id);
                    cells.push(n);
                    q.push_back(n);
                }
            }
        }
        cells
    };
    // draußen: vom Rand des erweiterten Quaders
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                let c = [x, y, z];
                if on_border(c) && !region.contains_key(&c) {
                    flood(c, 0, &mut region);
                }
            }
        }
    }
    // Räume: übrige Bereiche mit mindestens einer freien Zelle (sonst nur das Innere eines Blocks)
    let mut rooms: Vec<Vec<[i32; 3]>> = Vec::new();
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                let c = [x, y, z];
                if region.contains_key(&c) {
                    continue;
                }
                let id = rooms.len() + 1;
                let cells = flood(c, id, &mut region);
                if cells.iter().any(|c| !occ.cells.contains_key(c)) {
                    rooms.push(cells);
                } else {
                    for c in &cells {
                        region.insert(*c, usize::MAX);
                    }
                    rooms.push(Vec::new());
                }
            }
        }
    }
    let unit = cell_m.powi(3);
    let mut room_list: Vec<Room> = rooms
        .iter()
        .map(|cells| Room {
            cells: cells.clone(),
            volume_m3: cells.len() as f64 * unit,
            oxygen: cells.len() as f64 * unit,
            vents: Vec::new(),
            fill_s: None,
            drain_s: None,
            doors: Vec::new(),
            airlock: false,
        })
        .collect();
    // Belüfter
    for (bi, b) in grid.blocks.iter().enumerate() {
        let id = b.def_id();
        let Some((def, _)) = cat.blocks.get(&id) else { continue };
        let Some(cap) = def.fields.get("VentilationCapacityPerSecond").and_then(|v| v.trim().parse::<f64>().ok()) else { continue };
        let size = def.size.unwrap_or([1, 1, 1]);
        let cell = vent_cell(b, grid, cat, b.min, size);
        let info = VentInfo { block: bi, capacity: cap, cell };
        match region.get(&cell).copied() {
            Some(r) if r != 0 && r != usize::MAX && r <= room_list.len() => room_list[r - 1].vents.push(info),
            _ => {
                let (path, leak) = leak_path(&occ, cell, doors_open, &inside, &on_border);
                out.open_vents.push(OpenVent { vent: info, path, leak });
            }
        }
    }
    // Türen: Bereiche an den Türzellen
    for (bi, kind) in occ.doors.iter().enumerate() {
        if *kind == DoorKind::None {
            continue;
        }
        let mut touches = std::collections::BTreeSet::new();
        for (c, &(b, _)) in &occ.cells {
            if b != bi {
                continue;
            }
            for d in DIRS.iter().chain(std::iter::once(&[0, 0, 0])) {
                if let Some(&r) = region.get(&add(*c, *d)) {
                    touches.insert(r);
                }
            }
        }
        for &r in &touches {
            if r != 0 && r != usize::MAX && r <= room_list.len() {
                room_list[r - 1].doors.push(bi);
                if touches.contains(&0) {
                    room_list[r - 1].airlock = true; // vorläufig: Tür nach draußen
                }
            }
        }
    }
    for room in &mut room_list {
        room.airlock = room.airlock && room.doors.len() >= 2 && room.cells.len() <= AIRLOCK_MAX_CELLS;
        let cap: f64 = room.vents.iter().map(|v| v.capacity).sum();
        if cap > 0.0 {
            room.fill_s = Some(room.oxygen / cap);
            room.drain_s = Some(room.oxygen / cap);
        }
    }
    out.rooms = room_list.into_iter().filter(|r| !r.cells.is_empty()).collect();
    out
}

/// Sauerstofftanks eines Grids: `StoredGasId` = Oxygen, Inhalt `Capacity` (L)
fn oxygen_tanks(grid: &Grid, cat: &Catalog) -> Vec<OxygenTanks> {
    let mut by: std::collections::BTreeMap<DefId, (usize, f64)> = Default::default();
    for b in &grid.blocks {
        let id = b.def_id();
        let Some((d, _)) = cat.blocks.get(&id) else { continue };
        if !d.stored_gas.as_deref().is_some_and(|g| g.eq_ignore_ascii_case("Oxygen")) {
            continue;
        }
        let Some(cap) = d.fields.get("Capacity").and_then(|v| v.trim().parse::<f64>().ok()) else { continue };
        let e = by.entry(id).or_insert((0, cap));
        e.0 += 1;
    }
    by.into_iter()
        .map(|(id, (count, capacity_l))| OxygenTanks {
            name: cat.blocks.get(&id).map_or_else(|| cat.localized_name(None, &id.subtype_id), |(d, _)| cat.localized_name(d.display_name.as_deref(), &id.subtype_id)),
            count,
            capacity_l,
        })
        .collect()
}

/// Kürzester Weg vom Belüfter nach draußen; Leck = letzte Zelle mit Nachbarblock auf diesem Weg.
fn leak_path(
    occ: &Occupancy,
    start: [i32; 3],
    doors_open: bool,
    inside: &dyn Fn([i32; 3]) -> bool,
    on_border: &dyn Fn([i32; 3]) -> bool,
) -> (Vec<[i32; 3]>, Option<Leak>) {
    let mut prev: HashMap<[i32; 3], [i32; 3]> = HashMap::new();
    let mut q = VecDeque::from([start]);
    prev.insert(start, start);
    let mut end = None;
    while let Some(c) = q.pop_front() {
        if on_border(c) {
            end = Some(c);
            break;
        }
        for d in DIRS {
            let n = add(c, d);
            if inside(n) && !prev.contains_key(&n) && occ.passable(c, d, doors_open) {
                prev.insert(n, c);
                q.push_back(n);
            }
        }
    }
    let Some(mut c) = end else { return (Vec::new(), None) };
    let mut path = vec![c];
    while c != start {
        c = prev[&c];
        path.push(c);
    }
    path.reverse();
    let near_block = |c: [i32; 3]| occ.cells.contains_key(&c) || DIRS.iter().any(|d| occ.cells.contains_key(&add(c, *d)));
    let leak = (0..path.len().saturating_sub(1)).rev().find(|&i| near_block(path[i])).map(|i| {
        let d = [0, 1, 2].map(|k| path[i + 1][k] - path[i][k]);
        (path[i], d)
    });
    (path, leak)
}

/// Luftdichtheit aller Grids. `doors_open`: Türen als offen annehmen (sonst geschlossen).
pub fn analyze(bp: &Blueprint, cat: &Catalog, doors_open: bool) -> AirReport {
    let mut unknown = 0;
    let grids = bp.grids.iter().enumerate().map(|(gi, g)| analyze_grid(gi, g, cat, doors_open, &mut unknown)).collect();
    AirReport { grids, unknown_blocks: unknown }
}
