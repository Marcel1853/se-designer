//! Überschreiben beim Verschieben und Einfügen (Phase 46): Vorhandene Blöcke, die im Weg sind, werden entfernt
//! (samt Rädern ersetzter Aufhängungen), danach wird verschoben bzw. eingefügt – zusammen ein Undo-Schritt.
//! Typischer Fall: eine Seite falsch gebaut, die gespiegelte Kopie der anderen Seite drüberlegen.

use super::ops::{box_of, for_cells, Clipboard, EditResult};
use super::{EditError, EditRules};
use crate::blueprint::orient::Mat3;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use std::collections::{BTreeSet, HashSet};

impl Blueprint {
    /// Blöcke in `grid`, die eine Zelle der Quader (lo, hi) belegen, ohne die in `skip` (aufsteigend).
    fn blocks_in_boxes(&self, cat: &Catalog, grid: usize, boxes: &[([i32; 3], [i32; 3])], skip: &HashSet<usize>) -> Vec<usize> {
        let cells = self.occupancy(cat, grid, skip);
        let mut hit = BTreeSet::new();
        for &(lo, hi) in boxes {
            for_cells(lo, hi, |c| {
                if let Some(&i) = cells.get(&c) {
                    hit.insert(i);
                }
            });
        }
        hit.into_iter().collect()
    }

    /// Blöcke entfernen, die überschrieben werden; gibt den neuen Index von `grid` zurück (entfernte Rad-Grids
    /// davor verschieben ihn).
    fn clear_for_overwrite(&mut self, cat: &Catalog, grid: usize, hit: &[usize]) -> Result<usize, EditError> {
        let sel = vec![(grid, hit.to_vec())];
        let before = self.wheel_grids_of(&sel).into_iter().filter(|&g| g < grid).count();
        self.remove_blocks_keep_grids(cat, &sel)?;
        Ok(grid - before)
    }

    /// Wie [`Self::move_blocks`], belegte Zellen werden aber überschrieben (Grid-Index kann sich durch entfernte
    /// Räder verschieben, siehe `EditResult::blocks` für die neuen Indizes der bewegten Blöcke).
    pub fn move_blocks_over(&mut self, cat: &Catalog, grid: usize, idx: &[usize], offset: [i32; 3]) -> Result<(usize, EditResult), EditError> {
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        let mut boxes = Vec::new();
        for &i in idx {
            let b = g.blocks.get(i).ok_or(EditError::NoSuchBlock)?;
            let (lo, hi) = box_of(b.min, b.orientation.rotated_size(self.def_size(cat, &b.def_id())));
            boxes.push(([lo[0] + offset[0], lo[1] + offset[1], lo[2] + offset[2]], [hi[0] + offset[0], hi[1] + offset[1], hi[2] + offset[2]]));
        }
        let skip: HashSet<usize> = idx.iter().copied().collect();
        let hit = self.blocks_in_boxes(cat, grid, &boxes, &skip);
        if hit.is_empty() {
            return self.move_blocks(cat, grid, idx, offset).map(|r| (grid, r));
        }
        let start = self.history.undo.len();
        let new_grid = self.clear_for_overwrite(cat, grid, &hit)?;
        // Indizes der bewegten Blöcke rücken um die davor entfernten Blöcke nach vorn
        let moved: Vec<usize> = idx.iter().map(|&i| i - hit.iter().filter(|&&h| h < i).count()).collect();
        match self.move_blocks(cat, new_grid, &moved, offset) {
            Ok(mut r) => {
                self.merge_undo_since(start, "move");
                r.overwritten = hit.len();
                r.grid = Some(new_grid);
                Ok((new_grid, r))
            }
            Err(e) => {
                self.merge_undo_since(start, "move");
                self.undo();
                Err(e)
            }
        }
    }

    /// Wie [`Self::paste`] bzw. [`Self::paste_symmetric`], belegte Zellen werden aber überschrieben. Gibt den
    /// (eventuell verschobenen) Grid-Index mit zurück.
    #[allow(clippy::too_many_arguments)]
    pub fn paste_over(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, clip: &Clipboard, target_min: [i32; 3], rot: Mat3, symmetric: bool) -> Result<(usize, EditResult), EditError> {
        if self.grids.get(grid).ok_or(EditError::NoSuchGrid)?.grid_size != clip.grid_size {
            return Err(EditError::GridSize);
        }
        let boxes: Vec<_> = self
            .paste_layout(cat, clip, target_min, rot)?
            .into_iter()
            .map(|(it, m, o)| box_of(m, o.rotated_size(self.def_size(cat, &it.def))))
            .collect();
        let hit = self.blocks_in_boxes(cat, grid, &boxes, &HashSet::new());
        let paste = |bp: &mut Blueprint, g: usize| if symmetric { bp.paste_symmetric(cat, rules, g, clip, target_min, rot) } else { bp.paste(cat, rules, g, clip, target_min, rot) };
        if hit.is_empty() {
            return paste(self, grid).map(|r| (grid, r));
        }
        let start = self.history.undo.len();
        let new_grid = self.clear_for_overwrite(cat, grid, &hit)?;
        match paste(self, new_grid) {
            Ok(mut r) => {
                self.merge_undo_since(start, "paste");
                r.overwritten = hit.len();
                r.grid = Some(new_grid);
                Ok((new_grid, r))
            }
            Err(e) => {
                self.merge_undo_since(start, "paste");
                self.undo();
                Err(e)
            }
        }
    }
}
