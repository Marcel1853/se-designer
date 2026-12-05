//! Art einer Blaupause (0.23): Station = Hauptgrid statisch (`<IsStatic>true</IsStatic>` in `<CubeGrid>`, wie das Spiel
//! feste Basen speichert). Raumschiff und Fahrzeug unterscheidet die Blaupause nicht; das ergibt sich aus den Blöcken
//! (Radaufhängungen) bzw. aus der Wahl beim Anlegen.

use super::history::Edit;
use super::EditError;
use crate::blueprint::Blueprint;

impl Blueprint {
    /// Grid fest (Station) bzw. beweglich machen – ein Undo-Schritt
    pub fn set_static(&mut self, grid: usize, on: bool) -> Result<(), EditError> {
        if self.grids.get(grid).ok_or(EditError::NoSuchGrid)?.is_static == on {
            return Ok(());
        }
        let xml = format!("<IsStatic>{on}</IsStatic>");
        if let Some(op) = self.field_op(grid, "IsStatic", Some(&xml)) {
            self.commit(Edit { label: "static", ops: vec![op] });
        }
        Ok(())
    }

    /// Neue Blaupause als Station anlegen: Hauptgrid statisch, ohne Undo-Schritt und ohne „geändert“
    pub fn init_station(&mut self) {
        let _ = self.set_static(0, true);
        self.history.undo.clear();
        self.history.redo.clear();
        self.history.dirty = false;
    }
}
