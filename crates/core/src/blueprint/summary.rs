//! Kurzübersicht einer Blaupause für die Blaupausen-Liste (Phase 19): Gridgrößen, Station oder Schiff, Blockzahl
//! und welche DLCs die Blöcke brauchen (`<DLC>` der Blockdefinitionen).

use super::Blueprint;
use crate::defs::GridSize;
use crate::catalog::Catalog;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BpSummary {
    pub grids: usize,
    pub large: bool,
    pub small: bool,
    /// Größe des Hauptgrids (des ersten), danach richtet sich der Größenfilter (Phase 41)
    pub main_size: Option<GridSize>,
    /// Hauptgrid (das erste) ist statisch (Station)
    pub is_static: bool,
    pub blocks: usize,
    /// DLC-Kennungen, die mindestens ein Block braucht
    pub dlcs: Vec<String>,
    /// Blöcke ohne Definition im Katalog (fehlende Mods)
    pub unknown_blocks: usize,
}

pub fn summarize(bp: &Blueprint, cat: &Catalog) -> BpSummary {
    let mut dlcs = BTreeSet::new();
    let mut unknown = 0;
    let mut blocks = 0;
    for g in &bp.grids {
        for b in &g.blocks {
            blocks += 1;
            match cat.blocks.get(&b.def_id()) {
                Some((d, _)) => dlcs.extend(d.dlcs.iter().cloned()),
                None => unknown += 1,
            }
        }
    }
    BpSummary {
        grids: bp.grids.len(),
        large: bp.grids.iter().any(|g| g.grid_size == GridSize::Large),
        small: bp.grids.iter().any(|g| g.grid_size == GridSize::Small),
        main_size: bp.grids.first().map(|g| g.grid_size),
        is_static: bp.grids.first().is_some_and(|g| g.is_static),
        blocks,
        dlcs: dlcs.into_iter().collect(),
        unknown_blocks: unknown,
    }
}
