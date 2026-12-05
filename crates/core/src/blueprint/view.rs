//! Aufbereitete Daten für die 3D-Ansicht: je Block ein Quader in Grid-Koordinaten (Meter).
//!
//! Zellen: Block belegt `min ..= min + gedrehte Größe − 1`. Zellmitte von Zelle (i, j, k) liegt bei
//! (i, j, k) · Zellgröße (Large 2,5 m, Small 0,5 m). Unbekannte Blöcke (Mod nicht geladen) werden als
//! 1×1×1 gezeigt und gemeldet.

use super::color::mask_to_rgb;
use super::model::{Block, Blueprint, Pose};
use crate::catalog::{Catalog, LocalizedName, NameSource};
use crate::defs::{DefId, GridSize, Source};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

/// Belegte Zellen eines Blocks (beide Ecken eingeschlossen).
pub fn block_cells(block: &Block, size: [i32; 3]) -> ([i32; 3], [i32; 3]) {
    let r = block.orientation.rotated_size(size);
    let min = block.min;
    (min, [min[0] + r[0] - 1, min[1] + r[1] - 1, min[2] + r[2] - 1])
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefView {
    pub type_id: String,
    pub subtype_id: String,
    pub name: LocalizedName,
    pub known: bool,
    pub mod_id: Option<String>,
    pub dlcs: Vec<String>,
    pub mass_kg: Option<f64>,
    /// Funktionsgruppe (Phase 25, `catalog::function`), "" = Sonstiges
    pub function: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GridView {
    pub display_name: Option<String>,
    pub grid_size: GridSize,
    pub cell_m: f64,
    pub is_static: bool,
    pub pose: Pose,
    pub block_count: usize,
    /// je Block 6 Werte: Mitte x, y, z und Größe x, y, z (Meter, Grid-Achsen)
    pub boxes: Vec<f32>,
    /// je Block 6 Werte: Ecke (Min) und gedrehte Größe in Zellen
    pub cells: Vec<i32>,
    /// je Block 3 Werte RGB (0–1)
    pub colors: Vec<f32>,
    /// je Block Index in `BlueprintView::defs`
    pub def_index: Vec<u32>,
    /// je Block `CustomName` (leer, wenn keiner)
    pub custom_names: Vec<String>,
    /// je Block 2 Werte: Forward und Up als Index in `Dir6` (Forward, Backward, Left, Right, Up, Down)
    pub orient: Vec<u8>,
    /// je Block 3 Werte: `ColorMaskHSV` wie gespeichert (für die Lackfarbe der Modelle)
    pub hsv: Vec<f32>,
    /// je Block `SkinSubtypeId` (leer = kein Skin)
    pub skins: Vec<String>,
    /// Spiegelebenen X, Y, Z (Phase 13)
    pub symmetry: [Option<super::edit::SymPlane>; 3],
    /// je Block 1 = Panzerwürfel ringsum von Panzerwürfeln umschlossen: unsichtbar, muss nicht gezeichnet werden
    /// (Phase 19, reine Zeichen-Ersparnis; die Ansicht zeichnet sie bei Schnitt/Bauanleitung trotzdem)
    pub enclosed: Vec<u8>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlueprintView {
    pub name: String,
    pub author: Option<String>,
    pub path: Option<String>,
    pub dlcs: Vec<String>,
    pub grids: Vec<GridView>,
    pub defs: Vec<DefView>,
    pub block_count: usize,
    /// Blöcke ohne Definition (Mod nicht aktiv?) als „TypeId/SubtypeId“
    pub unknown: Vec<String>,
    /// Definitionen ohne lesbare Größe (als 1×1×1 gezeigt)
    pub size_missing: Vec<String>,
    /// Masse aller bekannten Blöcke (kg), ohne Inventar
    pub mass_kg: f64,
    /// Zellen, die von mehr als einem Block belegt sind (sollte 0 sein)
    pub overlapping_cells: usize,
}

pub fn build_view(bp: &Blueprint, cat: &Catalog) -> BlueprintView {
    let mut defs: Vec<DefView> = Vec::new();
    let mut index: HashMap<DefId, u32> = HashMap::new();
    let mut unknown = BTreeSet::new();
    let mut size_missing = BTreeSet::new();
    let mut mass = 0.0;
    let mut overlapping = 0;

    let grids = bp
        .grids
        .iter()
        .enumerate()
        .map(|(gi, g)| {
            let cell = g.grid_size.cell_size_m();
            let n = g.blocks.len();
            let mut gv = GridView {
                display_name: g.display_name.clone(),
                grid_size: g.grid_size,
                cell_m: cell,
                is_static: g.is_static,
                pose: g.pose.clone(),
                symmetry: bp.symmetry(gi),
                block_count: n,
                boxes: Vec::with_capacity(n * 6),
                cells: Vec::with_capacity(n * 6),
                colors: Vec::with_capacity(n * 3),
                def_index: Vec::with_capacity(n),
                custom_names: Vec::with_capacity(n),
                orient: Vec::with_capacity(n * 2),
                hsv: Vec::with_capacity(n * 3),
                skins: Vec::with_capacity(n),
                enclosed: vec![0; n],
            };
            // volle Panzerwürfel (Topologie „Box“, 1 Zelle) und ihre Zelle
            let full: HashMap<[i32; 3], usize> = g
                .blocks
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    cat.blocks.get(&b.def_id()).is_some_and(|(d, _)| {
                        d.size.unwrap_or([1, 1, 1]) == [1, 1, 1] && d.cube.as_ref().is_some_and(|c| c.topology == "Box")
                    })
                })
                .map(|(i, b)| (b.min, i))
                .collect();
            const NB: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
            for (c, &i) in &full {
                if NB.iter().all(|d| full.contains_key(&[c[0] + d[0], c[1] + d[1], c[2] + d[2]])) {
                    gv.enclosed[i] = 1;
                }
            }
            let mut occupied: HashMap<[i32; 3], u8> = HashMap::new();
            for b in &g.blocks {
                let id = b.def_id();
                let def = cat.blocks.get(&id);
                let di = *index.entry(id.clone()).or_insert_with(|| {
                    defs.push(def_view(cat, &id));
                    (defs.len() - 1) as u32
                });
                let key = || format!("{}/{}", id.type_id, id.subtype_id);
                let size = match def {
                    None => {
                        unknown.insert(key());
                        [1, 1, 1]
                    }
                    Some((d, _)) => d.size.unwrap_or_else(|| {
                        size_missing.insert(key());
                        [1, 1, 1]
                    }),
                };
                if let Some(m) = defs[di as usize].mass_kg {
                    mass += m;
                }
                let (lo, hi) = block_cells(b, size);
                for x in lo[0]..=hi[0] {
                    for y in lo[1]..=hi[1] {
                        for z in lo[2]..=hi[2] {
                            let c = occupied.entry([x, y, z]).or_insert(0);
                            *c += 1;
                            if *c == 2 {
                                overlapping += 1;
                            }
                        }
                    }
                }
                for k in 0..3 {
                    gv.boxes.push(((lo[k] + hi[k]) as f64 / 2.0 * cell) as f32);
                }
                for k in 0..3 {
                    gv.boxes.push(((hi[k] - lo[k] + 1) as f64 * cell) as f32);
                }
                gv.cells.extend(lo);
                gv.cells.extend([hi[0] - lo[0] + 1, hi[1] - lo[1] + 1, hi[2] - lo[2] + 1]);
                gv.colors.extend(mask_to_rgb(b.color_mask));
                gv.def_index.push(di);
                gv.custom_names.push(b.custom_name.clone().unwrap_or_default());
                gv.orient.extend_from_slice(&[b.orientation.forward as u8, b.orientation.up as u8]);
                gv.hsv.extend_from_slice(&b.color_mask);
                gv.skins.push(b.skin.clone().unwrap_or_default());
            }
            gv
        })
        .collect();
    let fmap = cat.function_map();
    for d in &mut defs {
        d.function = fmap.get(&format!("{}/{}", d.type_id, d.subtype_id)).copied().unwrap_or("");
    }

    BlueprintView {
        name: bp.name.clone(),
        author: bp.author.clone(),
        path: bp.path.as_ref().map(|p| p.display().to_string()),
        dlcs: bp.dlcs.clone(),
        grids,
        defs,
        block_count: bp.block_count(),
        unknown: unknown.into_iter().collect(),
        size_missing: size_missing.into_iter().collect(),
        mass_kg: mass,
        overlapping_cells: overlapping,
    }
}

fn def_view(cat: &Catalog, id: &DefId) -> DefView {
    match cat.blocks.get(id) {
        Some((d, origin)) => DefView {
            type_id: id.type_id.clone(),
            subtype_id: id.subtype_id.clone(),
            name: cat.localized_name(d.display_name.as_deref(), &id.subtype_id),
            known: true,
            mod_id: match &origin.source {
                Source::Vanilla => None,
                Source::Mod { workshop_id } => Some(workshop_id.clone()),
            },
            dlcs: d.dlcs.clone(),
            mass_kg: cat.block_mass_kg(d),
            function: "",
        },
        None => DefView {
            type_id: id.type_id.clone(),
            subtype_id: id.subtype_id.clone(),
            name: LocalizedName { de: id.subtype_id.clone(), en: id.subtype_id.clone(), source: NameSource::Subtype },
            known: false,
            mod_id: None,
            dlcs: Vec::new(),
            mass_kg: None,
            function: "",
        },
    }
}
