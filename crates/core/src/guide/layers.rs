//! Ebenen: Blöcke eines Grids Schicht für Schicht entlang einer Achse. Ein Block, der mehrere Schichten belegt,
//! gehört zu der Schicht, in der man ihn zuerst erreicht (unterste in Baurichtung).

use super::cells;
use crate::blueprint::Grid;
use crate::catalog::Catalog;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    /// Zellkoordinate der Schicht auf der Achse
    pub coord: i32,
    /// Indizes der Blöcke im Grid
    pub blocks: Vec<usize>,
}

/// `axis` 0/1/2 = X/Y/Z; `negative` = von der positiven Seite her bauen (z. B. von oben nach unten).
pub fn layers(grid: &Grid, cat: &Catalog, axis: usize, negative: bool) -> Vec<Layer> {
    let axis = axis.min(2);
    let mut map: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (i, b) in grid.blocks.iter().enumerate() {
        let (lo, hi) = cells(b, cat);
        map.entry(if negative { hi[axis] } else { lo[axis] }).or_default().push(i);
    }
    let mut out: Vec<Layer> = map.into_iter().map(|(coord, blocks)| Layer { coord, blocks }).collect();
    if negative {
        out.reverse();
    }
    out
}
