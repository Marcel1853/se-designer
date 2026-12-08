//! Zwischenablage spiegeln (Phase 45): Kopierte Blöcke oder ein Baustein werden vor dem Einfügen gespiegelt – mit
//! denselben Regeln wie „Auswahl spiegeln“ (`MirroringX/Y/Z`, `MirroringBlock` tauscht linke/rechte Varianten).

use super::ops::{mirror_box, mirror_rules, Clipboard, ClipItem};
use super::xmlgen::update_block;
use crate::blueprint::mirror::mirror_orientation;
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::DefId;

impl Blueprint {
    /// Zwischenablage an der Mitte ihres Quaders senkrecht zur Achse `axis` (0 = X, 1 = Y, 2 = Z) spiegeln.
    pub fn mirror_clipboard(&self, cat: &Catalog, clip: &Clipboard, axis: usize) -> Clipboard {
        let plane2 = clip.size[axis.min(2)] - 1; // Ebene durch die Mitte des Quaders (doppelte Zellkoordinate)
        let mut items: Vec<ClipItem> = clip
            .items
            .iter()
            .map(|it| {
                let rules = mirror_rules(cat, &it.def);
                let (o, _) = mirror_orientation(it.orientation, axis.min(2), &rules);
                let def = DefId::new(it.def.type_id.clone(), rules.mirroring_block.clone().unwrap_or(it.def.subtype_id.clone()));
                let size = o.rotated_size(self.def_size(cat, &def));
                let min = mirror_box(it.min, it.size, axis.min(2), plane2, size);
                let mut element = it.element.clone();
                update_block(&self.doc, &mut element, min, o, rules.mirroring_block.as_deref(), None);
                ClipItem { element, def, min, orientation: o, size }
            })
            .collect();
        // wieder bei 0 beginnen (andere Variante kann anders groß sein)
        let lo: [i32; 3] = std::array::from_fn(|k| items.iter().map(|i| i.min[k]).min().unwrap_or(0));
        let mut hi = [0; 3];
        for it in &mut items {
            for k in 0..3 {
                it.min[k] -= lo[k];
                hi[k] = hi[k].max(it.min[k] + it.size[k]);
            }
        }
        Clipboard { grid_size: clip.grid_size, items, size: hi }
    }
}
