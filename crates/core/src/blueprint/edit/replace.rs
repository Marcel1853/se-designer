//! Blöcke ersetzen (Phase 44): Paare Quelle → Ziel, Bereich (alles, ein Grid, Auswahl) und eine Maske, was nicht
//! ersetzt wird (Farben, geschützte Blöcke, Grids). Lage, Drehung, Farbe und Skin bleiben.
//!
//! - Gleiche TypeId (z. B. leichter → schwerer Panzerwürfel, oder ein Cockpit gegen ein anderes): nur `<SubtypeName>`
//!   wird getauscht, alles andere im Element (Name, Einstellungen, Inventar) bleibt.
//! - Andere TypeId: neues Element wie beim Platzieren; eine vorhandene EntityId bleibt, wenn auch der neue Block eine
//!   braucht. Gruppen verweisen über `Min` und bleiben gültig, weil Lage und Größe gleich sind.
//! - Übersprungen werden Ziele mit anderer Größe (Marcel, 07.12.2026), anderer Grid-Größe, fehlendem DLC oder
//!   unbekannte Ziele. Belegte Zellen ändern sich nicht, Montagepunkte werden deshalb nicht neu geprüft.

use super::history::{Edit, Op, Target};
use super::xmlgen::{block_insert_point, new_block_element, new_entity_id, used_entity_ids, BlockXml};
use super::{EditError, EditRules};
use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::defs::DefId;
use crate::xml::lossless::{element_from_snippet, LNode};
use quick_xml::escape::escape;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Ein Paar „Typ/Subtyp“ → „Typ/Subtyp“
#[derive(Debug, Clone, Deserialize)]
pub struct ReplacePair {
    pub from: String,
    pub to: String,
}

/// Wo ersetzt wird
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReplaceScope {
    All,
    Grid { grid: usize },
    Selection { blocks: Vec<(usize, Vec<usize>)> },
}

/// Was nicht ersetzt wird
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ReplaceMask {
    /// ColorMaskHSV, wie in der Blaupause
    pub colors: Vec<[f32; 3]>,
    /// geschützte Blöcke (Grid, Indizes)
    pub protect: Vec<(usize, Vec<usize>)>,
    pub grids: Vec<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReplaceRequest {
    pub pairs: Vec<ReplacePair>,
    pub scope: ReplaceScope,
    #[serde(default)]
    pub mask: ReplaceMask,
}

/// Ergebnis bzw. Vorschau
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceReport {
    pub replaced: usize,
    /// passende Blöcke, die die Maske schützt
    pub masked: usize,
    pub skipped_size: usize,
    pub skipped_grid_size: usize,
    pub skipped_dlc: usize,
    pub skipped_unknown: usize,
    /// Blöcke, die ersetzt werden (Grid, Indizes) – für die Markierung in der Ansicht
    pub hits: Vec<(usize, Vec<usize>)>,
}

fn parse_key(s: &str) -> Option<DefId> {
    let (t, st) = s.split_once('/')?;
    Some(DefId::new(t.to_string(), st.to_string()))
}

fn same_color(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3)
}

/// Warum ein Ziel nicht passt (None = passt)
enum Skip {
    Size,
    GridSize,
    Dlc,
    Unknown,
}

impl Blueprint {
    /// Vorschau: was ersetzt würde, ohne etwas zu ändern
    pub fn replace_preview(&self, cat: &Catalog, rules: &EditRules, req: &ReplaceRequest) -> ReplaceReport {
        self.replace_plan(cat, rules, req).0
    }

    /// Ersetzen als ein Undo-Schritt. Kein Treffer = `EditError::Empty`.
    pub fn replace_blocks(&mut self, cat: &Catalog, rules: &EditRules, req: &ReplaceRequest) -> Result<ReplaceReport, EditError> {
        let (report, todo) = self.replace_plan(cat, rules, req);
        if todo.is_empty() {
            return Err(EditError::Empty);
        }
        let mut ids = used_entity_ids(&self.doc);
        let nl = self.doc.line_ending().to_string();
        let mut ops = Vec::new();
        for (grid, list) in todo {
            let pos = self.block_positions(grid);
            let cb = self.target(Target::Blocks(grid)).ok_or(EditError::NoSuchGrid)?;
            let (_, ws) = block_insert_point(&self.doc, cb);
            let indent = ws.trim_start_matches(['\r', '\n']).to_string();
            for (i, to) in list {
                let p = *pos.get(i).ok_or(EditError::NoSuchBlock)?;
                let old = cb.children[p].clone();
                let el = old.as_element().ok_or(EditError::NoSuchBlock)?;
                let b = &self.grids[grid].blocks[i];
                let new = if b.def_id().type_id == to.type_id {
                    // gleiche Art: nur den Subtyp tauschen, Einstellungen bleiben
                    let mut e = el.clone();
                    let sub = LNode::Element(element_from_snippet(&format!("<SubtypeName>{}</SubtypeName>", escape(&to.subtype_id))).expect("gültig"));
                    match e.child_index("SubtypeName") {
                        Some(k) => e.children[k] = sub,
                        None => e.children.insert(0, sub),
                    }
                    LNode::Element(e)
                } else {
                    let functional = to.type_id != "CubeBlock";
                    let keep = self.doc.child_text(el, "EntityId").and_then(|s| s.trim().parse::<u64>().ok());
                    let entity_id = functional.then(|| keep.unwrap_or_else(|| new_entity_id(&mut ids)));
                    LNode::Element(new_block_element(
                        &BlockXml {
                            type_id: &to.type_id,
                            subtype: &to.subtype_id,
                            entity_id,
                            min: b.min,
                            orientation: b.orientation,
                            color_mask: b.color_mask,
                            skin: b.skin.as_deref(),
                        },
                        &indent,
                        &nl,
                    ))
                };
                ops.push(Op::Replace { t: Target::Blocks(grid), pos: p, old: Box::new(old), new: Box::new(new) });
            }
        }
        self.commit(Edit { label: "replace", ops });
        self.sync_wheels(cat);
        Ok(report)
    }

    /// Bericht und Liste (Grid → [(Block, Ziel)])
    #[allow(clippy::type_complexity)]
    fn replace_plan(&self, cat: &Catalog, rules: &EditRules, req: &ReplaceRequest) -> (ReplaceReport, Vec<(usize, Vec<(usize, DefId)>)>) {
        let pairs: HashMap<DefId, DefId> = req.pairs.iter().filter_map(|p| Some((parse_key(&p.from)?, parse_key(&p.to)?))).filter(|(a, b)| a != b).collect();
        let protect: HashSet<(usize, usize)> = req.mask.protect.iter().flat_map(|(g, v)| v.iter().map(move |&i| (*g, i))).collect();
        let selection: Option<HashSet<(usize, usize)>> = match &req.scope {
            ReplaceScope::Selection { blocks } => Some(blocks.iter().flat_map(|(g, v)| v.iter().map(move |&i| (*g, i))).collect()),
            _ => None,
        };
        let mut report = ReplaceReport::default();
        let mut todo = Vec::new();
        for (gi, g) in self.grids.iter().enumerate() {
            if matches!(req.scope, ReplaceScope::Grid { grid } if grid != gi) {
                continue;
            }
            let mut list = Vec::new();
            for (i, b) in g.blocks.iter().enumerate() {
                if selection.as_ref().is_some_and(|s| !s.contains(&(gi, i))) {
                    continue;
                }
                let from = b.def_id();
                let Some(to) = pairs.get(&from) else { continue };
                if req.mask.grids.contains(&gi) || protect.contains(&(gi, i)) || req.mask.colors.iter().any(|&c| same_color(c, b.color_mask)) {
                    report.masked += 1;
                    continue;
                }
                match self.replace_skip(cat, rules, gi, &from, to) {
                    Some(Skip::Size) => report.skipped_size += 1,
                    Some(Skip::GridSize) => report.skipped_grid_size += 1,
                    Some(Skip::Dlc) => report.skipped_dlc += 1,
                    Some(Skip::Unknown) => report.skipped_unknown += 1,
                    None => list.push((i, to.clone())),
                }
            }
            if !list.is_empty() {
                report.replaced += list.len();
                report.hits.push((gi, list.iter().map(|(i, _)| *i).collect()));
                todo.push((gi, list));
            }
        }
        (report, todo)
    }

    fn replace_skip(&self, cat: &Catalog, rules: &EditRules, grid: usize, from: &DefId, to: &DefId) -> Option<Skip> {
        if !cat.blocks.contains_key(to) {
            return Some(Skip::Unknown);
        }
        match self.check_new(cat, rules, grid, to) {
            Err(EditError::GridSize) => return Some(Skip::GridSize),
            Err(EditError::DlcMissing(_)) => return Some(Skip::Dlc),
            Err(_) => return Some(Skip::Unknown),
            Ok(()) => {}
        }
        (self.def_size(cat, from) != self.def_size(cat, to)).then_some(Skip::Size)
    }
}

/// Möglicher Zielblock im Fenster
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceTarget {
    /// „Typ/Subtyp“
    pub key: String,
    pub name: crate::catalog::LocalizedName,
    /// gleiche Variantengruppe wie die Quelle (z. B. andere Panzerform)
    pub same_group: bool,
    /// ähnliche SubtypeId (gleiches Ende, z. B. `LargeBlockArmorSlope` ↔ `LargeHeavyBlockArmorSlope`) – steht ganz oben.
    /// Nur eine Sortierhilfe für die Liste, kein Spielwert.
    pub similar: bool,
}

/// Gemeinsames Ende zweier SubtypeIds, mindestens 8 Zeichen bzw. die ganze kürzere ID
fn similar(a: &str, b: &str) -> bool {
    let n = a.chars().rev().zip(b.chars().rev()).take_while(|(x, y)| x == y).count();
    n >= 8.min(a.len().min(b.len()))
}

/// Zielblöcke, die für `from` in Frage kommen: gleiche Grid-Größe, gleiche Größe, im Baumenü (sichtbar oder in einer
/// Variantengruppe), DLC vorhanden.
/// Sortiert: ähnliche zuerst, dann gleiche Variantengruppe, dann nach englischem Namen (die Oberfläche sortiert nach Sprache um).
pub fn replace_targets(cat: &Catalog, rules: &EditRules, from: &str) -> Vec<ReplaceTarget> {
    let Some(from) = parse_key(from) else { return Vec::new() };
    let Some((fd, _)) = cat.blocks.get(&from) else { return Vec::new() };
    let size = fd.size.unwrap_or([1, 1, 1]);
    let group: HashSet<&DefId> = cat.variant_groups.iter().filter(|(g, _)| g.blocks.contains(&from)).flat_map(|(g, _)| g.blocks.iter()).collect();
    // Im Baumenü: sichtbar oder Teil einer Variantengruppe (z. B. schwere Panzerung hat GuiVisible=false)
    let grouped: HashSet<&DefId> = cat.variant_groups.iter().flat_map(|(g, _)| g.blocks.iter()).collect();
    let mut out: Vec<ReplaceTarget> = cat
        .blocks
        .iter()
        .filter(|(id, (d, _))| {
            **id != from
                && d.grid_size == fd.grid_size
                && d.size.unwrap_or([1, 1, 1]) == size
                && d.public != Some(false)
                && (d.gui_visible != Some(false) || grouped.contains(id))
                && rules.owned_dlcs.as_ref().is_none_or(|o| d.dlcs.iter().all(|x| o.contains(x)))
        })
        .map(|(id, (d, _))| ReplaceTarget {
            key: format!("{}/{}", id.type_id, id.subtype_id),
            name: cat.localized_name(d.display_name.as_deref(), &id.subtype_id),
            same_group: group.contains(id),
            similar: similar(&from.subtype_id, &id.subtype_id),
        })
        .collect();
    out.sort_by(|a, b| b.similar.cmp(&a.similar).then(b.same_group.cmp(&a.same_group)).then_with(|| a.name.en.to_lowercase().cmp(&b.name.en.to_lowercase())));
    out
}
