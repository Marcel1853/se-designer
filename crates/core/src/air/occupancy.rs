//! Belegung eines Grids für die Luftprüfung: welche Zelle gehört zu welchem Block, und ist eine Zellseite dicht?
//! Aus mod.rs ausgelagert (Phase 42), damit auch der Förderweg „draußen“ und „Raum“ unterscheiden kann.

use super::seal::{Seal, SealMap, DIRS};
use crate::blueprint::Grid;
use crate::catalog::Catalog;
use crate::defs::DefId;
use std::collections::{HashMap, HashSet, VecDeque};

/// Belegung: Zelle → (Blockindex, Zelle im Block)
pub(super) struct Occupancy {
    pub(super) cells: HashMap<[i32; 3], (usize, [i32; 3])>,
    seals: Vec<Option<std::rc::Rc<SealMap>>>,
    /// je Block: Drehmatrix-Spalten (Bild von lokal +X, +Y, +Z)
    basis: Vec<[[i32; 3]; 3]>,
    pub(super) doors: Vec<DoorKind>,
}

/// Türart nach Spielklasse (`MyGridGasSystem.IsDoorAirtight`)
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DoorKind {
    None,
    /// `MyDoor`, `MyAdvancedDoor`: dicht auf Seiten ohne Montagepunkt
    WithoutMountPoint,
    /// `MyAirtightSlideDoor`: nur Vorderseite
    Slide,
    /// `MyAirtightDoorGeneric` (Hangartore): Vorder- und Rückseite
    Hangar,
}

pub(super) fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn rotate(b: &[[i32; 3]; 3], v: [i32; 3]) -> [i32; 3] {
    [0, 1, 2].map(|k| v[0] * b[0][k] + v[1] * b[1][k] + v[2] * b[2][k])
}

/// Grid-Richtung → Richtungsindex in Blockachsen (Transponierte der Drehung)
fn local_dir(b: &[[i32; 3]; 3], d: [i32; 3]) -> usize {
    let l = [0, 1, 2].map(|k| b[k][0] * d[0] + b[k][1] * d[1] + b[k][2] * d[2]);
    DIRS.iter().position(|x| *x == l).unwrap_or(0)
}

fn door_kind(def_id: &DefId) -> DoorKind {
    match def_id.type_id.as_str() {
        "Door" | "AdvancedDoor" => DoorKind::WithoutMountPoint,
        "AirtightSlideDoor" => DoorKind::Slide,
        "AirtightHangarDoor" => DoorKind::Hangar,
        _ => DoorKind::None,
    }
}

impl Occupancy {
    pub(super) fn new(grid: &Grid, cat: &Catalog, unknown: &mut usize) -> Self {
        let mut cache: HashMap<DefId, std::rc::Rc<SealMap>> = HashMap::new();
        let mut occ = Occupancy { cells: HashMap::new(), seals: Vec::new(), basis: Vec::new(), doors: Vec::new() };
        for (bi, b) in grid.blocks.iter().enumerate() {
            let id = b.def_id();
            let def = cat.blocks.get(&id).map(|(d, _)| d);
            if def.is_none() {
                *unknown += 1;
            }
            let seal = def.map(|d| cache.entry(id.clone()).or_insert_with(|| std::rc::Rc::new(SealMap::new(d))).clone());
            let size = def.and_then(|d| d.size).unwrap_or([1, 1, 1]);
            let basis = b.orientation.basis();
            // lokale Zellen → Grid-Zellen: min + R·l − kleinste Ecke von R·Box
            let mut rel = Vec::new();
            for x in 0..size[0] {
                for y in 0..size[1] {
                    for z in 0..size[2] {
                        rel.push(([x, y, z], rotate(&basis, [x, y, z])));
                    }
                }
            }
            let m0 = [0, 1, 2].map(|k| rel.iter().map(|(_, g)| g[k]).min().unwrap_or(0));
            for (l, g) in rel {
                let cell = [b.min[0] + g[0] - m0[0], b.min[1] + g[1] - m0[1], b.min[2] + g[2] - m0[2]];
                occ.cells.entry(cell).or_insert((bi, l));
            }
            occ.seals.push(seal);
            occ.basis.push(basis);
            occ.doors.push(door_kind(&id));
        }
        occ
    }

    /// Ist die Seite der Zelle `c` in Grid-Richtung `d` dicht?
    fn sealed(&self, c: [i32; 3], d: [i32; 3], doors_open: bool) -> bool {
        let Some(&(bi, local)) = self.cells.get(&c) else { return false };
        let Some(seal) = &self.seals[bi] else { return false };
        let li = local_dir(&self.basis[bi], d);
        let door = self.doors[bi];
        match seal.get(local, li) {
            Seal::Always => true,
            Seal::WhenClosed => door != DoorKind::None && !doors_open,
            // geschlossene Tür ohne Markierung: `IsDoorAirtight`
            Seal::Open if door != DoorKind::None && !doors_open => {
                let n = DIRS[li];
                match door {
                    DoorKind::WithoutMountPoint => !seal.mount_normals.contains(&n),
                    DoorKind::Slide => n == [0, 0, -1],
                    DoorKind::Hangar => n == [0, 0, -1] || n == [0, 0, 1],
                    DoorKind::None => false,
                }
            }
            Seal::Open => false,
        }
    }

    pub(super) fn passable(&self, a: [i32; 3], d: [i32; 3], doors_open: bool) -> bool {
        let b = add(a, d);
        !(self.sealed(a, d, doors_open) || self.sealed(b, d.map(|x| -x), doors_open))
    }
}


/// Zellen, die von außen erreichbar sind (Türen geschlossen), im Quader des Grids plus eine Zelle Rand. Freie Zellen,
/// die nicht dazu gehören, liegen in Räumen.
pub fn outside_cells(grid: &Grid, cat: &Catalog) -> HashSet<[i32; 3]> {
    let mut unknown = 0;
    let occ = Occupancy::new(grid, cat, &mut unknown);
    let mut out = HashSet::new();
    if occ.cells.is_empty() {
        return out;
    }
    let lo = [0, 1, 2].map(|k| occ.cells.keys().map(|c| c[k]).min().unwrap_or(0) - 1);
    let hi = [0, 1, 2].map(|k| occ.cells.keys().map(|c| c[k]).max().unwrap_or(0) + 1);
    let inside = |c: [i32; 3]| (0..3).all(|k| c[k] >= lo[k] && c[k] <= hi[k]);
    let mut q = VecDeque::new();
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                let c = [x, y, z];
                if (0..3).any(|k| c[k] == lo[k] || c[k] == hi[k]) && out.insert(c) {
                    q.push_back(c);
                }
            }
        }
    }
    while let Some(c) = q.pop_front() {
        for d in DIRS {
            let n = add(c, d);
            if inside(n) && !out.contains(&n) && occ.passable(c, d, false) {
                out.insert(n);
                q.push_back(n);
            }
        }
    }
    out
}
