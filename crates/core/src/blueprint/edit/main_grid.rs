//! Hauptgrid festlegen (Phase 41): ein Grid an die erste Stelle in `<CubeGrids>` setzen. Das erste Grid ist das
//! Hauptgrid der Blaupause (danach richten sich z. B. „Station“ und die Größe in der Liste). Die anderen Grids rücken
//! nach, ihre Reihenfolge bleibt. Verbindungen (Rotoren, Verbinder) laufen über EntityIds und bleiben erhalten.

use super::history::{Edit, Op, Target};
use super::EditError;
use crate::blueprint::Blueprint;
use crate::xml::lossless::LNode;

impl Blueprint {
    /// Grid `grid` wird Grid 0, die davor rücken eins nach hinten. Ein Undo-Schritt; Leerraum bleibt, wie er ist.
    pub fn set_main_grid(&mut self, grid: usize) -> Result<(), EditError> {
        let list = self.target(Target::Grids).ok_or(EditError::NoSuchGrid)?;
        let pos: Vec<usize> = list.children.iter().enumerate()
            .filter(|(_, n)| n.as_element().is_some_and(|e| e.name == "CubeGrid"))
            .map(|(p, _)| p)
            .collect();
        if grid >= pos.len() {
            return Err(EditError::NoSuchGrid);
        }
        if grid == 0 {
            return Ok(());
        }
        let nodes: Vec<LNode> = pos.iter().map(|&p| list.children[p].clone()).collect();
        // Stelle i (0..=grid) bekommt das Grid, das vorher eins davor stand; Stelle 0 das neue Hauptgrid
        let ops = (0..=grid)
            .map(|i| {
                let from = if i == 0 { grid } else { i - 1 };
                Op::Replace { t: Target::Grids, pos: pos[i], old: Box::new(nodes[i].clone()), new: Box::new(nodes[from].clone()) }
            })
            .collect();
        self.commit(Edit { label: "mainGrid", ops });
        Ok(())
    }
}
