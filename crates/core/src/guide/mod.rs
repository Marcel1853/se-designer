//! Bauanleitung ohne Projektor (Phase 5): Ebenen, Baureihenfolge, Stückliste.

pub mod bom;
pub mod layers;
pub mod order;

pub use bom::{bill, BomInput, BomLine, BomReport};
pub use layers::{layers, Layer};
pub use order::{build_order, build_order_with, OrderOptions, Step};

use crate::blueprint::view::block_cells;
use crate::blueprint::Block;
use crate::catalog::Catalog;

/// Belegte Zellen (Min, Max, beide eingeschlossen); unbekannte Blöcke als 1×1×1 wie in der 3D-Ansicht.
pub(crate) fn cells(block: &Block, cat: &Catalog) -> ([i32; 3], [i32; 3]) {
    let size = cat.blocks.get(&block.def_id()).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]);
    block_cells(block, size)
}
