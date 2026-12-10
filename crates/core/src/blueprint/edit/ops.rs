//! Bearbeitungen: Platzieren, Löschen, Drehen, Spiegeln, Kopieren/Einfügen.
//!
//! Jede Bearbeitung wird erst vollständig geprüft (freie Zellen, Grid-Größe, DLCs) und dann als ein
//! Undo-Schritt ausgeführt. Gruppen (`<BlockGroups>`) verweisen über `Min` auf Blöcke und werden mitgeführt.

use super::history::{Edit, Op, Target};
use super::xmlgen::{block_insert_point, new_block_element, new_entity_id, update_block, used_entity_ids, BlockXml};
use super::{EditError, EditRules};
use crate::blueprint::mirror::{mirror_orientation, MirrorRules, Symmetry};
use crate::blueprint::orient::{Mat3, Orientation};
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::{DefId, GridSize};
use crate::xml::lossless::{LElement, LNode};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Neuer Block zum Platzieren.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewBlock {
    pub type_id: String,
    pub subtype_id: String,
    pub min: [i32; 3],
    pub orientation: Orientation,
    pub color_mask: [f32; 3],
}

/// Kopierte Blöcke (unabhängig von der Quelldatei).
#[derive(Debug, Clone)]
pub struct Clipboard {
    pub grid_size: GridSize,
    pub items: Vec<ClipItem>,
    /// Größe des umschließenden Quaders in Zellen
    pub size: [i32; 3],
}

#[derive(Debug, Clone)]
pub struct ClipItem {
    pub element: LElement,
    pub def: DefId,
    /// relativ zur Ecke des umschließenden Quaders
    pub min: [i32; 3],
    pub orientation: Orientation,
    pub size: [i32; 3],
}

/// Ergebnis einer Bearbeitung mit neuen Blöcken.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EditResult {
    /// Indizes der neuen bzw. veränderten Blöcke im Grid (für die Auswahl)
    pub blocks: Vec<usize>,
    /// Blöcke, deren Spiegelung nur genähert ist („Offset“-Regeln)
    pub approximated: Vec<String>,
    /// Spiegelkopien, die wegen belegter Zellen (oder fehlendem DLC) nicht gesetzt wurden
    pub symmetry_skipped: usize,
    /// Bewegte Blöcke, die danach an keinem Nachbarn mehr halten (nur Hinweis, Phase 14)
    pub unattached: usize,
    /// Vorhandene Blöcke, die beim Verschieben/Einfügen überschrieben wurden (Phase 46)
    pub overwritten: usize,
    /// Neuer Index des bearbeiteten Grids, wenn ihn entfernte Rad-Grids verschoben haben (Überschreiben)
    pub grid: Option<usize>,
}

type Cells = HashMap<[i32; 3], usize>;

impl Blueprint {
    pub(super) fn def_size(&self, cat: &Catalog, def: &DefId) -> [i32; 3] {
        cat.blocks.get(def).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1])
    }

    /// „Position“ eines Blocks wie im Spiel (für Gruppenverweise).
    pub(super) fn position_of(&self, cat: &Catalog, def: &DefId, min: [i32; 3], o: Orientation) -> [i32; 3] {
        let center = cat.blocks.get(def).and_then(|(d, _)| d.center);
        o.position_in_grid(min, self.def_size(cat, def), center)
    }

    /// Belegte Zellen eines Grids → Blockindex, ohne die Blöcke in `skip`.
    pub(super) fn occupancy(&self, cat: &Catalog, grid: usize, skip: &HashSet<usize>) -> Cells {
        let mut cells = HashMap::new();
        for (i, b) in self.grids[grid].blocks.iter().enumerate() {
            if skip.contains(&i) {
                continue;
            }
            let (lo, hi) = box_of(b.min, b.orientation.rotated_size(self.def_size(cat, &b.def_id())));
            for_cells(lo, hi, |c| {
                cells.insert(c, i);
            });
        }
        cells
    }

    pub(super) fn check_new(&self, cat: &Catalog, rules: &EditRules, grid: usize, def: &DefId) -> Result<(), EditError> {
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        let (d, _) = cat.blocks.get(def).ok_or_else(|| EditError::UnknownBlock(format!("{}/{}", def.type_id, def.subtype_id)))?;
        if d.grid_size.is_some_and(|s| s != g.grid_size) {
            return Err(EditError::GridSize);
        }
        if let Some(owned) = &rules.owned_dlcs {
            let missing: Vec<String> = d.dlcs.iter().filter(|x| !owned.contains(x)).cloned().collect();
            if !missing.is_empty() {
                return Err(EditError::DlcMissing(missing));
            }
        }
        Ok(())
    }

    /// Prüft, ob Quader frei sind (auch untereinander).
    pub(super) fn check_free(cells: &Cells, boxes: &[([i32; 3], [i32; 3])]) -> Result<(), EditError> {
        let mut new: HashSet<[i32; 3]> = HashSet::new();
        let mut hits = Vec::new();
        for &(lo, hi) in boxes {
            for_cells(lo, hi, |c| {
                if cells.contains_key(&c) || !new.insert(c) {
                    hits.push(c);
                }
            });
        }
        if hits.is_empty() { Ok(()) } else { Err(EditError::Overlap(hits.into_iter().take(10).collect())) }
    }

    pub(super) fn block_positions(&self, grid: usize) -> Vec<usize> {
        self.target(Target::Blocks(grid))
            .map(|cb| {
                cb.children
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.as_element().is_some_and(|e| e.name == "MyObjectBuilder_CubeBlock"))
                    .map(|(i, _)| i)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Neue Blöcke platzieren.
    pub fn place(&mut self, cat: &Catalog, rules: &EditRules, grid: usize, blocks: &[NewBlock]) -> Result<EditResult, EditError> {
        if blocks.is_empty() {
            return Err(EditError::Empty);
        }
        let mut boxes = Vec::new();
        for b in blocks {
            let def = DefId::new(b.type_id.clone(), b.subtype_id.clone());
            self.check_new(cat, rules, grid, &def)?;
            if !b.orientation.is_valid() {
                return Err(EditError::InvalidOrientation);
            }
            boxes.push(box_of(b.min, b.orientation.rotated_size(self.def_size(cat, &def))));
        }
        Self::check_free(&self.occupancy(cat, grid, &HashSet::new()), &boxes)?;
        if rules.check_mounts {
            // jeder Block muss an einem vorhandenen oder einem der anderen neuen Blöcke halten
            let ids: Vec<DefId> = blocks.iter().map(|b| DefId::new(b.type_id.clone(), b.subtype_id.clone())).collect();
            let cands: Vec<super::Candidate> = blocks.iter().zip(&ids).map(|(b, id)| super::Candidate { def_id: id, min: b.min, orientation: b.orientation }).collect();
            let loose: Vec<String> = (0..cands.len())
                .filter(|&i| {
                    let others: Vec<super::Candidate> = cands.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, c)| super::Candidate { def_id: c.def_id, min: c.min, orientation: c.orientation }).collect();
                    !self.is_attached(cat, grid, &cands[i], &HashSet::new(), &others)
                })
                .map(|i| format!("{}/{}", ids[i].type_id, ids[i].subtype_id))
                .collect();
            if !loose.is_empty() {
                return Err(EditError::NotAttached(loose));
            }
        }
        let mut ids = used_entity_ids(&self.doc);
        let cb = self.target(Target::Blocks(grid)).ok_or(EditError::NoSuchGrid)?;
        let (at, ws) = block_insert_point(&self.doc, cb);
        let indent = ws.trim_start_matches(['\r', '\n']).to_string();
        let nl = self.doc.line_ending();
        let mut nodes = Vec::new();
        for b in blocks {
            let functional = b.type_id != "CubeBlock";
            let el = new_block_element(
                &BlockXml {
                    type_id: &b.type_id,
                    subtype: &b.subtype_id,
                    entity_id: functional.then(|| new_entity_id(&mut ids)),
                    min: b.min,
                    orientation: b.orientation,
                    color_mask: b.color_mask,
                    skin: None,
                },
                &indent,
                nl,
            );
            nodes.push(LNode::raw_text(ws.clone()));
            nodes.push(LNode::Element(el));
        }
        let first = self.grids[grid].blocks.len();
        self.commit(Edit { label: "place", ops: vec![Op::Insert { t: Target::Blocks(grid), at, nodes }] });
        self.sync_wheels(cat);
        Ok(EditResult { blocks: (first..first + blocks.len()).collect(), ..Default::default() })
    }

    /// Blöcke löschen (mehrere Grids möglich). Gruppen verlieren die Verweise.
    pub fn remove_blocks(&mut self, cat: &Catalog, selection: &[(usize, Vec<usize>)]) -> Result<(), EditError> {
        self.remove_blocks_keep_grids(cat, selection)?;
        self.drop_empty_grids();
        Ok(())
    }

    /// Wie [`Self::remove_blocks`], leere Grids bleiben aber stehen (Überschreiben: gleich kommen Blöcke hinein).
    pub(super) fn remove_blocks_keep_grids(&mut self, cat: &Catalog, selection: &[(usize, Vec<usize>)]) -> Result<(), EditError> {
        let wheel_grids = self.wheel_grids_of(selection);
        let mut ops = Vec::new();
        for (grid, idx) in selection {
            let g = self.grids.get(*grid).ok_or(EditError::NoSuchGrid)?;
            let pos = self.block_positions(*grid);
            let cb = self.target(Target::Blocks(*grid)).ok_or(EditError::NoSuchGrid)?;
            let mut remove: Vec<usize> = Vec::new();
            let mut mapping = HashMap::new();
            for &i in idx {
                let p = *pos.get(i).ok_or(EditError::NoSuchBlock)?;
                // Leerraum davor mit entfernen, damit die Datei ordentlich bleibt
                if p > 0 && self.doc.raw_text(&cb.children[p - 1]).is_some_and(|t| t.trim().is_empty()) {
                    remove.push(p - 1);
                }
                remove.push(p);
                let b = &g.blocks[i];
                mapping.insert(self.position_of(cat, &b.def_id(), b.min, b.orientation), None);
            }
            remove.sort_unstable();
            remove.dedup();
            let items = remove.iter().map(|&p| (p, cb.children[p].clone())).collect();
            ops.push(Op::Remove { t: Target::Blocks(*grid), items });
            ops.extend(self.group_update(*grid, &mapping));
        }
        self.commit(Edit { label: "remove", ops });
        // Räder gelöschter Aufhängungen mitnehmen; ein einzeln gelöschtes Rad setzt der Abgleich neu
        self.remove_grids(&wheel_grids);
        self.sync_wheels(cat);
        Ok(())
    }

    /// Auswahl in einem Grid um 90°-Schritte um die Mitte ihres umschließenden Quaders drehen.
    pub fn rotate_blocks(&mut self, cat: &Catalog, grid: usize, idx: &[usize], rot: Mat3) -> Result<EditResult, EditError> {
        if !rot.is_rotation() {
            return Err(EditError::InvalidOrientation);
        }
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        let mut sel_lo = [i32::MAX; 3];
        let mut sel_hi = [i32::MIN; 3];
        let mut plan = HashMap::new();
        for &i in idx {
            let b = g.blocks.get(i).ok_or(EditError::NoSuchBlock)?;
            let (lo, hi) = box_of(b.min, b.orientation.rotated_size(self.def_size(cat, &b.def_id())));
            for k in 0..3 {
                sel_lo[k] = sel_lo[k].min(lo[k]);
                sel_hi[k] = sel_hi[k].max(hi[k]);
            }
        }
        for &i in idx {
            let b = &g.blocks[i];
            let size = self.def_size(cat, &b.def_id());
            let o = Orientation::from_matrix(&rot.mul(&b.orientation.matrix())).ok_or(EditError::InvalidOrientation)?;
            let new_min = rotate_box(b.min, b.orientation.rotated_size(size), rot, sel_lo, sel_hi, o.rotated_size(size));
            plan.insert(i, (new_min, o, None));
        }
        self.apply_in_place(cat, grid, idx, "rotate", &plan)
    }

    /// Auswahl in einem Grid um `offset` Zellen verschieben (freie Zellen geprüft, Gruppen mitgeführt).
    pub fn move_blocks(&mut self, cat: &Catalog, grid: usize, idx: &[usize], offset: [i32; 3]) -> Result<EditResult, EditError> {
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        let mut plan = HashMap::new();
        for &i in idx {
            let b = g.blocks.get(i).ok_or(EditError::NoSuchBlock)?;
            plan.insert(i, ([b.min[0] + offset[0], b.min[1] + offset[1], b.min[2] + offset[2]], b.orientation, None));
        }
        self.apply_in_place(cat, grid, idx, "move", &plan)
    }

    /// Spiegeln an der Ebene senkrecht zur Grid-Achse `axis` bei `plane2 / 2` (Zellkoordinate; ungerade
    /// Werte = zwischen zwei Zellen). `copy`: gespiegelte Kopien hinzufügen statt die Blöcke zu verändern.
    #[allow(clippy::too_many_arguments)]
    pub fn mirror_blocks(
        &mut self,
        cat: &Catalog,
        rules: &EditRules,
        grid: usize,
        idx: &[usize],
        axis: usize,
        plane2: i32,
        copy: bool,
    ) -> Result<EditResult, EditError> {
        if axis > 2 {
            return Err(EditError::InvalidOrientation);
        }
        let g = self.grids.get(grid).ok_or(EditError::NoSuchGrid)?;
        let mut approximated = Vec::new();
        let mut plan: HashMap<usize, ([i32; 3], Orientation, Option<String>)> = HashMap::new();
        for &i in idx {
            let b = g.blocks.get(i).ok_or(EditError::NoSuchBlock)?;
            let def = b.def_id();
            let mrules = mirror_rules(cat, &def);
            let (o, rule) = mirror_orientation(b.orientation, axis, &mrules);
            if rule.is_offset_rule() {
                approximated.push(format!("{}/{}", def.type_id, def.subtype_id));
            }
            let new_def = DefId::new(def.type_id.clone(), mrules.mirroring_block.clone().unwrap_or(def.subtype_id.clone()));
            if copy {
                self.check_new(cat, rules, grid, &new_def)?;
            }
            let old_size = b.orientation.rotated_size(self.def_size(cat, &def));
            let new_min = mirror_box(b.min, old_size, axis, plane2, o.rotated_size(self.def_size(cat, &new_def)));
            plan.insert(i, (new_min, o, mrules.mirroring_block));
        }
        approximated.sort();
        approximated.dedup();
        let mut r = if copy {
            let items: Vec<_> = idx.iter().map(|i| (*i, plan[i].0, plan[i].1, plan[i].2.clone())).collect();
            self.insert_copies(cat, grid, &items, "mirror-copy")?
        } else {
            self.apply_in_place(cat, grid, idx, "mirror", &plan)?
        };
        r.approximated = approximated;
        Ok(r)
    }

    /// Blöcke an Ort und Stelle ändern (Lage, Ausrichtung, ggf. Subtype). Prüft freie Zellen und führt
    /// die Gruppen mit.
    fn apply_in_place(
        &mut self,
        cat: &Catalog,
        grid: usize,
        idx: &[usize],
        label: &'static str,
        plan: &HashMap<usize, ([i32; 3], Orientation, Option<String>)>,
    ) -> Result<EditResult, EditError> {
        let skip: HashSet<usize> = idx.iter().copied().collect();
        let cells = self.occupancy(cat, grid, &skip);
        let g = &self.grids[grid];
        let boxes: Vec<_> = idx
            .iter()
            .map(|i| {
                let (m, o, sub) = &plan[i];
                let sub = sub.clone().unwrap_or(g.blocks[*i].subtype.clone());
                let def = DefId::new(g.blocks[*i].def_id().type_id, sub);
                box_of(*m, o.rotated_size(self.def_size(cat, &def)))
            })
            .collect();
        Self::check_free(&cells, &boxes)?;
        let pos = self.block_positions(grid);
        let cb = self.target(Target::Blocks(grid)).ok_or(EditError::NoSuchGrid)?;
        let mut ops = Vec::new();
        let mut mapping = HashMap::new();
        for &i in idx {
            let (m, o, sub) = &plan[&i];
            let p = pos[i];
            let old = cb.children[p].clone();
            let mut el = old.as_element().cloned().ok_or(EditError::NoSuchBlock)?;
            update_block(&self.doc, &mut el, *m, *o, sub.as_deref(), None);
            let b = &self.grids[grid].blocks[i];
            let new_def = DefId::new(b.def_id().type_id, sub.clone().unwrap_or(b.subtype.clone()));
            mapping.insert(self.position_of(cat, &b.def_id(), b.min, b.orientation), Some(self.position_of(cat, &new_def, *m, *o)));
            ops.push(Op::Replace { t: Target::Blocks(grid), pos: p, old: Box::new(old), new: Box::new(LNode::Element(el)) });
        }
        ops.extend(self.group_update(grid, &mapping));
        self.commit(Edit { label, ops });
        self.sync_wheels(cat);
        Ok(EditResult { blocks: idx.to_vec(), ..Default::default() })
    }
}

/// Spiegelregeln aus den Definitionsfeldern.
pub fn mirror_rules(cat: &Catalog, def: &DefId) -> MirrorRules {
    let Some((d, _)) = cat.blocks.get(def) else { return MirrorRules::default() };
    let get = |k: &str| d.fields.get(k).and_then(|v| Symmetry::parse(v));
    MirrorRules {
        x: get("MirroringX"),
        y: get("MirroringY"),
        z: get("MirroringZ"),
        mirroring_block: d.fields.get("MirroringBlock").cloned().filter(|s| !s.is_empty()),
    }
}

pub(super) fn box_of(min: [i32; 3], size: [i32; 3]) -> ([i32; 3], [i32; 3]) {
    (min, [min[0] + size[0] - 1, min[1] + size[1] - 1, min[2] + size[2] - 1])
}

pub(super) fn for_cells(lo: [i32; 3], hi: [i32; 3], mut f: impl FnMut([i32; 3])) {
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                f([x, y, z]);
            }
        }
    }
}

/// Neue Ecke eines gedrehten Blocks. Gerechnet in doppelten Koordinaten (Zellmitten und -kanten ganzzahlig).
/// `sel_lo`/`sel_hi` = Ecken der ganzen Auswahl; Drehpunkt ist deren Mitte. Halbe Zellen werden abgerundet.
pub(super) fn rotate_box(min: [i32; 3], size: [i32; 3], rot: Mat3, sel_lo: [i32; 3], sel_hi: [i32; 3], new_size: [i32; 3]) -> [i32; 3] {
    let pivot2 = [sel_lo[0] + sel_hi[0], sel_lo[1] + sel_hi[1], sel_lo[2] + sel_hi[2]];
    // Mitte des Blocks (doppelt) relativ zum Drehpunkt (doppelt) drehen
    let c2 = [2 * min[0] + size[0] - 1, 2 * min[1] + size[1] - 1, 2 * min[2] + size[2] - 1];
    let rel = [c2[0] - pivot2[0], c2[1] - pivot2[1], c2[2] - pivot2[2]];
    let r = rot.apply(rel);
    let nc2 = [r[0] + pivot2[0], r[1] + pivot2[1], r[2] + pivot2[2]];
    std::array::from_fn(|k| (nc2[k] - (new_size[k] - 1)).div_euclid(2))
}

/// Neue Ecke eines gespiegelten Blocks: Mitte an der Ebene `plane2/2` spiegeln.
pub(super) fn mirror_box(min: [i32; 3], size: [i32; 3], axis: usize, plane2: i32, new_size: [i32; 3]) -> [i32; 3] {
    let mut c2 = [2 * min[0] + size[0] - 1, 2 * min[1] + size[1] - 1, 2 * min[2] + size[2] - 1];
    c2[axis] = 2 * plane2 - c2[axis];
    std::array::from_fn(|k| (c2[k] - (new_size[k] - 1)).div_euclid(2))
}
