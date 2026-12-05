//! Andockpunkte eines Bausteins: Zelle am Rand und Richtung nach außen. Automatisch erkannt wird je Seite des
//! umschließenden Quaders ein Punkt – bevorzugt auf einem Förder-, Verbinder- oder Mergeblock (dort docken Teile auch
//! im Spiel an), sonst die Randzelle nächst der Flächenmitte.

use crate::blueprint::edit::Clipboard;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dock {
    /// Zelle im Baustein (Grid-Koordinaten der Baustein-Blaupause bzw. relativ zur Zwischenablage)
    pub cell: [i32; 3],
    /// Richtung nach außen (Einheitsvektor entlang einer Achse)
    pub dir: [i32; 3],
}

/// Blocktypen, an denen bevorzugt angedockt wird (TypeId aus den CubeBlocks-Definitionen)
const PREFERRED: [&str; 5] = ["Conveyor", "ConveyorConnector", "ConveyorSorter", "MergeBlock", "ShipConnector"];

const DIRS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

fn dot(a: [i32; 3], b: [i32; 3]) -> i32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Je Seite ein Andockpunkt (Zellen relativ zur Ecke der Zwischenablage)
pub fn detect(clip: &Clipboard) -> Vec<Dock> {
    // alle belegten Zellen mit Vorzug
    let mut cells: Vec<([i32; 3], bool)> = Vec::new();
    for it in &clip.items {
        let ty = it.def.type_id.trim_start_matches("MyObjectBuilder_");
        let pref = PREFERRED.contains(&ty);
        for x in 0..it.size[0] {
            for y in 0..it.size[1] {
                for z in 0..it.size[2] {
                    cells.push(([it.min[0] + x, it.min[1] + y, it.min[2] + z], pref));
                }
            }
        }
    }
    if cells.is_empty() {
        return Vec::new();
    }
    // Mitte des Quaders in doppelten Zellkoordinaten (ganzzahlig)
    let center2 = [clip.size[0] - 1, clip.size[1] - 1, clip.size[2] - 1];
    let mut out = Vec::new();
    for d in DIRS {
        let outer = cells.iter().map(|(c, _)| dot(*c, d)).max().unwrap_or(0);
        let layer = cells.iter().filter(|(c, _)| dot(*c, d) == outer);
        let any_pref = cells.iter().any(|(c, p)| *p && dot(*c, d) == outer);
        let best = layer
            .filter(|(_, p)| *p || !any_pref)
            .min_by_key(|(c, _)| {
                // Abstand zur Flächenmitte (quer zur Richtung), dann feste Reihenfolge
                let dist: i32 = (0..3).filter(|&k| d[k] == 0).map(|k| (2 * c[k] - center2[k]).abs()).sum();
                (dist, *c)
            })
            .map(|(c, _)| *c);
        if let Some(cell) = best {
            out.push(Dock { cell, dir: d });
        }
    }
    out
}

/// Andockpunkt setzen bzw. wieder entfernen (gleiche Zelle und Richtung)
pub fn toggle(docks: &mut Vec<Dock>, dock: Dock) -> bool {
    if let Some(i) = docks.iter().position(|d| *d == dock) {
        docks.remove(i);
        false
    } else {
        docks.push(dock);
        true
    }
}

pub fn is_axis_unit(v: [i32; 3]) -> bool {
    v.iter().map(|c| c.abs()).sum::<i32>() == 1
}
