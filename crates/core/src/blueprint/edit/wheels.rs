//! Räder an Radaufhängungen (Phase 11): Das Rad ist im Spiel ein eigenes Grid, mit der Aufhängung über
//! `<TopBlockId>` (EntityId des Radblocks) verbunden. Nach jeder Änderung gleicht SE Designer die Räder ab:
//! fehlt das Rad, wird es angelegt; sitzt es falsch (Drehen, Spiegeln, Verschieben), wird es neu gesetzt;
//! wird die Aufhängung gelöscht, verschwindet auch ihr Rad.
//!
//! Lage aus dem Spielcode (docs/analyse/fahrzeuge-quellen.md):
//! - Ausrichtung des Rad-Grids = die des Aufhängungsblocks (`MyMotorSuspension.GetTopGridMatrix`).
//! - Der Constraint (`MyMotorSuspension.FillConstraintData`) verbindet den Punkt `DummyPosition + Forward · Höhe`
//!   der Aufhängung (Dummy `electric_motor`) mit `WheelDummy` des Rads (Dummy mit „wheel“ im Namen, umgerechnet mit
//!   der Blockmatrix, `MyAttachableTopBlockBase`). Gespeichert wird diese Lage – geprüft an 12 Rädern einer vom
//!   Spiel gespeicherten Blaupause (Achspunkt bis 6 cm genau, Rest = Einfedern).
//! - Höhe ohne Angabe: −0,458 (`MyObjectBuilder_MotorSuspension..ctor`), begrenzt auf Min-/MaxHeight der Definition
//!   (Standard −0,32 / 0,26).

use super::history::{Op, Target};
use super::xmlgen::{new_entity_id, used_entity_ids};
use crate::blueprint::{Blueprint, Pose};
use crate::catalog::Catalog;
use crate::defs::{BlockDef, DefId, GridSize};
use crate::xml::lossless::{element_from_snippet, LElement, LNode};
use std::collections::HashMap;

type V = [f64; 3];

fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V) -> V {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
    scale(a, 1.0 / l)
}
/// Spalten (rechts, oben, hinten) · v
fn rot(cols: &[V; 3], v: V) -> V {
    add(add(scale(cols[0], v[0]), scale(cols[1], v[1])), scale(cols[2], v[2]))
}

/// Rad (Blockdefinition) zu einer Aufhängung: `RotorPart` = `BlockPairName` des Rads, gleiche Rastergröße.
pub fn wheel_def(cat: &Catalog, susp: &BlockDef) -> Option<DefId> {
    let part = susp.fields.get("RotorPart")?;
    cat.blocks
        .iter()
        .filter(|(id, (d, _))| id.type_id == "Wheel" && d.pair_name.as_deref() == Some(part.as_str()) && d.grid_size == susp.grid_size)
        .map(|(id, _)| id.clone())
        .min_by(|a, b| a.subtype_id.cmp(&b.subtype_id))
}

fn field(def: &BlockDef, n: &str) -> Option<f64> {
    def.fields.get(n)?.trim().parse().ok()
}

/// Grenzen einer Aufhängung aus der Definition; fehlende Werte = Standard von
/// `MyObjectBuilder_MotorSuspensionDefinition` (MaxSteer 0,8, MinHeight −0,32, MaxHeight 0,26).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuspensionLimits {
    pub min_height: f64,
    pub max_height: f64,
    /// rad
    pub max_steer: f64,
}

pub fn suspension_limits(def: &BlockDef) -> SuspensionLimits {
    SuspensionLimits {
        min_height: field(def, "MinHeight").unwrap_or(-0.32),
        max_height: field(def, "MaxHeight").unwrap_or(0.26),
        max_steer: field(def, "MaxSteer").unwrap_or(0.8),
    }
}

/// Soll-Pose des Rad-Grids (Welt), `height` = Wert aus der Blaupause oder None (Standard).
#[allow(clippy::too_many_arguments)]
fn wheel_pose(cat: &Catalog, grid_pose: &Pose, gs: GridSize, susp_block: &crate::blueprint::Block, susp: &BlockDef, wheel_id: &DefId, wheel: &BlockDef, height: Option<f64>) -> Pose {
    let cm = gs.cell_size_m();
    let b = susp_block.orientation.basis();
    let rb: [V; 3] = b.map(|c| c.map(f64::from));
    let size = susp.size.unwrap_or([1, 1, 1]);
    let r = susp_block.orientation.rotated_size(size);
    let center = [0, 1, 2].map(|k| (2 * susp_block.min[k] + r[k] - 1) as f64 / 2.0 * cm);
    let t_b = add(center, rot(&rb, susp.model_offset.unwrap_or([0.0; 3])));
    // Dummy „electric_motor“ im Modell der Aufhängung (`MyMotorBase.DummyPosition`)
    let dummy = model_dummy(cat, &susp_block.def_id(), |n| n.eq_ignore_ascii_case("electric_motor")).unwrap_or([0.0; 3]);
    let lim = suspension_limits(susp);
    let h = height.unwrap_or(-0.458).clamp(lim.min_height.min(lim.max_height), lim.max_height.max(lim.min_height));
    let fwd = rot(&rb, [0.0, 0.0, -1.0]);
    let pos = add(add(t_b, rot(&rb, dummy)), scale(fwd, h));
    // Der Constraint (`FillConstraintData`) hält `WheelDummy` des Rads an diesem Punkt: Dummy mit „wheel“ im
    // Namen, umgerechnet mit der Blockmatrix des Radblocks (Min 0, ohne Drehung) – ohne Dummy der Grid-Ursprung.
    let local = add(pos, rot(&rb, scale(wheel_dummy(cat, gs, wheel_id, wheel), -1.0)));
    // Grid-lokal → Welt
    let gf = norm(grid_pose.forward);
    let gu = norm(grid_pose.up);
    let gcols: [V; 3] = [cross(gf, gu), gu, scale(gf, -1.0)];
    Pose {
        position: add(grid_pose.position, rot(&gcols, local)),
        forward: rot(&gcols, fwd),
        up: rot(&gcols, rot(&rb, [0.0, 1.0, 0.0])),
    }
}

/// `MyAttachableTopBlockBase.WheelDummy` in Koordinaten des Rad-Grids.
fn wheel_dummy(cat: &Catalog, gs: GridSize, wheel_id: &DefId, wheel: &BlockDef) -> V {
    let ws = wheel.size.unwrap_or([1, 1, 1]);
    let wcenter = add(ws.map(|v| f64::from(v - 1) / 2.0 * gs.cell_size_m()), wheel.model_offset.unwrap_or([0.0; 3]));
    model_dummy(cat, wheel_id, |n| n.to_lowercase().contains("wheel")).map_or([0.0; 3], |d| add(wcenter, d))
}

/// Achspunkt (Welt) eines Rad-Grids mit Pose `p`: Ursprung + gedrehter WheelDummy.
fn axle_point(p: &Pose, wd: V) -> V {
    let f = norm(p.forward);
    let u = norm(p.up);
    add(p.position, rot(&[cross(f, u), u, scale(f, -1.0)], wd))
}

/// Prüfangaben zu einem Rad (siehe [`Blueprint::wheel_report`]).
#[derive(Debug, Clone)]
pub struct WheelCheck {
    pub grid: usize,
    pub block: usize,
    /// Achspunkt nach SE Designer bzw. laut Blaupause (Welt, m)
    pub axle_expected: [f64; 3],
    pub axle_actual: [f64; 3],
    /// Radachse (Up) nach SE Designer bzw. laut Blaupause
    pub up_expected: [f64; 3],
    pub up_actual: [f64; 3],
}

/// Verschiebung des letzten Dummys, dessen Name passt (das Spiel überschreibt beim Durchlaufen).
fn model_dummy(cat: &Catalog, id: &DefId, pick: impl Fn(&str) -> bool) -> Option<V> {
    cat.block_model_path(id)
        .and_then(|(p, _)| crate::models::dummies(&p).ok())
        .and_then(|ds| ds.into_iter().rfind(|(n, _)| pick(n)))
        .map(|(_, m)| [f64::from(m[12]), f64::from(m[13]), f64::from(m[14])])
}

/// Für die Platzier-Vorschau: Rad (Definition) und Mitte des Radblocks in Grid-Koordinaten (m) relativ zur
/// Zelle `min` = 0 einer Aufhängung mit Ausrichtung `orientation`. Das Rad ist gleich ausgerichtet.
pub fn wheel_preview(cat: &Catalog, id: &DefId, orientation: crate::blueprint::orient::Orientation) -> Option<(DefId, [f64; 3])> {
    let (susp, _) = cat.blocks.get(id).filter(|_| id.type_id == "MotorSuspension")?;
    let wid = wheel_def(cat, susp)?;
    let (wdef, _) = cat.blocks.get(&wid)?;
    let block = crate::blueprint::Block {
        xsi_type: format!("MyObjectBuilder_{}", id.type_id),
        subtype: id.subtype_id.clone(),
        min: [0; 3],
        orientation,
        color_mask: [0.0; 3],
        skin: None,
        custom_name: None,
        main_cockpit: false,
    };
    let gs = susp.grid_size?;
    let p = wheel_pose(cat, &Pose::default(), gs, &block, susp, &wid, wdef, None);
    let rb: [V; 3] = orientation.basis().map(|c| c.map(f64::from));
    let ws = wdef.size.unwrap_or([1, 1, 1]);
    let wcenter = ws.map(|v| f64::from(v - 1) / 2.0 * gs.cell_size_m());
    Some((wid, add(p.position, rot(&rb, wcenter))))
}

/// Quaternion (x, y, z, w) einer Drehung mit Zeilen rechts, oben, hinten (`Quaternion.CreateFromRotationMatrix`)
fn quat(p: &Pose) -> [f64; 4] {
    let f = norm(p.forward);
    let u = norm(p.up);
    let r = cross(f, u);
    let b = scale(f, -1.0);
    let m = [r, u, b]; // m[i][j] = M(i+1)(j+1)
    let tr = m[0][0] + m[1][1] + m[2][2];
    if tr > 0.0 {
        let s = (tr + 1.0).sqrt();
        let w = s * 0.5;
        let s = 0.5 / s;
        [(m[1][2] - m[2][1]) * s, (m[2][0] - m[0][2]) * s, (m[0][1] - m[1][0]) * s, w]
    } else if m[0][0] >= m[1][1] && m[0][0] >= m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt();
        let i = 0.5 / s;
        [0.5 * s, (m[0][1] + m[1][0]) * i, (m[0][2] + m[2][0]) * i, (m[1][2] - m[2][1]) * i]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt();
        let i = 0.5 / s;
        [(m[1][0] + m[0][1]) * i, 0.5 * s, (m[2][1] + m[1][2]) * i, (m[2][0] - m[0][2]) * i]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt();
        let i = 0.5 / s;
        [(m[2][0] + m[0][2]) * i, (m[2][1] + m[1][2]) * i, 0.5 * s, (m[0][1] - m[1][0]) * i]
    }
}

fn f(v: f64) -> String {
    format!("{}", v as f32)
}

/// XML eines Rad-Grids wie in echten Blaupausen (ohne Geschwindigkeiten).
#[allow(clippy::too_many_arguments)]
fn wheel_grid_xml(ind: &str, grid_id: u64, block_id: u64, gs: GridSize, wheel_subtype: &str, pose: &Pose, color: &str, skin: Option<&str>) -> String {
    let i = |n: usize| format!("{ind}{}", "  ".repeat(n));
    let q = quat(pose);
    let size = if gs == GridSize::Large { "Large" } else { "Small" };
    let skin = skin.map(|s| format!("{}<SkinSubtypeId>{s}</SkinSubtypeId>", i(4))).unwrap_or_default();
    format!(
        "<CubeGrid>{i1}<SubtypeName />{i1}<EntityId>{grid_id}</EntityId>{i1}<PersistentFlags>CastShadows InScene</PersistentFlags>{i1}<Name>{grid_id}</Name>\
{i1}<PositionAndOrientation>{i2}<Position x=\"{px}\" y=\"{py}\" z=\"{pz}\" />{i2}<Forward x=\"{fx}\" y=\"{fy}\" z=\"{fz}\" />{i2}<Up x=\"{ux}\" y=\"{uy}\" z=\"{uz}\" />\
{i2}<Orientation>{i3}<X>{qx}</X>{i3}<Y>{qy}</Y>{i3}<Z>{qz}</Z>{i3}<W>{qw}</W>{i2}</Orientation>{i1}</PositionAndOrientation>\
{i1}<LocalPositionAndOrientation xsi:nil=\"true\" />{i1}<GridSizeEnum>{size}</GridSizeEnum>{i1}<CubeBlocks>\
{i2}<MyObjectBuilder_CubeBlock xsi:type=\"MyObjectBuilder_Wheel\">{i3}<SubtypeName>{wheel_subtype}</SubtypeName>{i3}<EntityId>{block_id}</EntityId>{i3}{color}{skin}\
{i2}</MyObjectBuilder_CubeBlock>{i1}</CubeBlocks>{i1}<DisplayName>{size} Grid {n}</DisplayName>{i1}<DestructibleBlocks>true</DestructibleBlocks>\
{i1}<CreatePhysics>false</CreatePhysics>{i1}<EnableSmallToLargeConnections>false</EnableSmallToLargeConnections>{i1}<IsRespawnGrid>false</IsRespawnGrid>\
{i1}<LocalCoordSys>0</LocalCoordSys>{i1}<TargetingTargets />{i0}</CubeGrid>",
        i0 = i(0),
        i1 = i(1),
        i2 = i(2),
        i3 = i(3),
        px = f(pose.position[0]),
        py = f(pose.position[1]),
        pz = f(pose.position[2]),
        fx = f(pose.forward[0]),
        fy = f(pose.forward[1]),
        fz = f(pose.forward[2]),
        ux = f(pose.up[0]),
        uy = f(pose.up[1]),
        uz = f(pose.up[2]),
        qx = f(q[0]),
        qy = f(q[1]),
        qz = f(q[2]),
        qw = f(q[3]),
        n = grid_id % 10000,
    )
}

/// Sitzt das Rad noch richtig? Im Spiel dreht es sich um die Achse und federt ein (gemessen bis 6 cm), daher
/// nur Achspunkt (Toleranz 0,15 m) und Achsrichtung vergleichen – so bleiben Räder aus dem Spiel unverändert.
fn close(soll: &Pose, ist: &Pose, wd: V) -> bool {
    let d = |x: V, y: V| (0..3).map(|k| (x[k] - y[k]).powi(2)).sum::<f64>().sqrt();
    d(axle_point(soll, wd), axle_point(ist, wd)) < 0.15 && d(norm(soll.up), norm(ist.up)) < 0.01
}

impl Blueprint {
    /// Räder aller Aufhängungen abgleichen; die Änderungen hängen am letzten Undo-Schritt.
    pub fn sync_wheels(&mut self, cat: &Catalog) {
        let ops = self.wheel_ops(cat);
        self.commit_append(ops);
    }

    /// Fehlende Räder als eigenen Undo-Schritt ergänzen (beim Öffnen, z. B. für Blaupausen, die mit einer
    /// älteren SE-Designer-Version gebaut wurden). Gibt die Zahl der neuen Räder zurück.
    pub fn add_missing_wheels(&mut self, cat: &Catalog) -> usize {
        let ops = self.wheel_ops(cat);
        let added = ops.iter().map(|o| match o {
            Op::Insert { t: Target::Grids, nodes, .. } => nodes.iter().filter(|n| n.as_element().is_some()).count(),
            _ => 0,
        }).sum();
        if !ops.is_empty() {
            self.commit(super::history::Edit { label: "wheels", ops });
        }
        added
    }

    /// Grid-Indizes der Räder, auf die Aufhängungen in `blocks` verweisen, sowie die Grids der Radblöcke in
    /// `blocks` selbst (vor dem Löschen bestimmen, danach mit [`Self::remove_grids`] entfernen).
    pub(crate) fn wheel_grids_of(&self, selection: &[(usize, Vec<usize>)]) -> Vec<usize> {
        let mut ids = Vec::new();
        let mut out = Vec::new();
        for (g, idx) in selection {
            let Some(grid) = self.grids.get(*g) else { continue };
            let positions = self.block_positions(*g);
            let Some(cbs) = self.target(Target::Blocks(*g)) else { continue };
            for &i in idx {
                let Some(b) = grid.blocks.get(i) else { continue };
                match b.def_id().type_id.as_str() {
                    "MotorSuspension" => {
                        let el = positions.get(i).and_then(|&p| cbs.children.get(p)).and_then(LNode::as_element);
                        if let Some(t) = el.and_then(|e| self.doc.child_text(e, "TopBlockId")) {
                            ids.push(t);
                        }
                    }
                    "Wheel" => out.push(*g),
                    _ => {}
                }
            }
        }
        if !ids.is_empty() {
            out.extend(self.wheel_index().into_iter().filter(|(id, _)| ids.contains(id)).map(|(_, (_, g))| g));
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Ganze Grids (Index) entfernen; hängt am letzten Undo-Schritt.
    pub(crate) fn remove_grids(&mut self, grids: &[usize]) {
        if grids.is_empty() {
            return;
        }
        let Some(list) = self.target(Target::Grids) else { return };
        let mut items = Vec::new();
        let mut gi = 0;
        for (pos, n) in list.children.iter().enumerate() {
            if !n.as_element().is_some_and(|e| e.name == "CubeGrid") {
                continue;
            }
            if grids.contains(&gi) {
                if pos > 0 && self.doc.raw_text(&list.children[pos - 1]).is_some_and(|t| t.trim().is_empty()) {
                    items.push((pos - 1, list.children[pos - 1].clone()));
                }
                items.push((pos, n.clone()));
            }
            gi += 1;
        }
        if !items.is_empty() {
            self.commit_append(vec![Op::Remove { t: Target::Grids, items }]);
        }
    }

    /// Radblock-EntityId → (Position in `<CubeGrids>`, Grid-Index)
    fn wheel_index(&self) -> HashMap<String, (usize, usize)> {
        let mut wheels = HashMap::new();
        let Some(list) = self.target(Target::Grids) else { return wheels };
        let mut gi = 0;
        for (pos, n) in list.children.iter().enumerate() {
            let Some(g) = n.as_element().filter(|e| e.name == "CubeGrid") else { continue };
            if let Some(cb) = g.child("CubeBlocks") {
                for b in cb.children_named("MyObjectBuilder_CubeBlock") {
                    if b.xsi_type().is_some_and(|t| t.ends_with("_Wheel")) {
                        if let Some(id) = self.doc.child_text(b, "EntityId") {
                            wheels.insert(id, (pos, gi));
                        }
                    }
                }
            }
            gi += 1;
        }
        wheels
    }

    /// Je Aufhängung mit Rad: Achspunkt und Achse nach SE Designer und laut Blaupause (das Rad dreht sich
    /// um die Achse, daher wird nicht der Grid-Ursprung verglichen).
    pub fn wheel_report(&self, cat: &Catalog) -> Vec<WheelCheck> {
        let wheels = self.wheel_index();
        let mut out = Vec::new();
        for (g, grid) in self.grids.iter().enumerate() {
            let positions = self.block_positions(g);
            let Some(cbs) = self.target(Target::Blocks(g)) else { continue };
            for (bi, block) in grid.blocks.iter().enumerate() {
                let Some((susp, _)) = cat.blocks.get(&block.def_id()).filter(|_| block.def_id().type_id == "MotorSuspension") else { continue };
                let Some(wid) = wheel_def(cat, susp) else { continue };
                let Some((wdef, _)) = cat.blocks.get(&wid) else { continue };
                let Some(el) = positions.get(bi).and_then(|&p| cbs.children.get(p)).and_then(LNode::as_element) else { continue };
                let Some(&(_, wg)) = self.doc.child_text(el, "TopBlockId").and_then(|t| wheels.get(&t)) else { continue };
                let height = self.doc.child_text(el, "Height").and_then(|h| h.parse().ok());
                let soll = wheel_pose(cat, &grid.pose, grid.grid_size, block, susp, &wid, wdef, height);
                let ist = &self.grids[wg].pose;
                let wd = wheel_dummy(cat, grid.grid_size, &wid, wdef);
                out.push(WheelCheck {
                    grid: g,
                    block: bi,
                    axle_expected: axle_point(&soll, wd),
                    axle_actual: axle_point(ist, wd),
                    up_expected: norm(soll.up),
                    up_actual: norm(ist.up),
                });
            }
        }
        out
    }

    fn wheel_ops(&self, cat: &Catalog) -> Vec<Op> {
        let Some(list) = self.target(Target::Grids) else { return Vec::new() };
        let doc = &self.doc;
        let wheels = self.wheel_index();
        // Ein Rad gehört nur einer Aufhängung (Kopien erben sonst die alte TopBlockId)
        let mut claimed: std::collections::HashSet<String> = std::collections::HashSet::new();
        let ind = list
            .children
            .iter()
            .position(|n| n.as_element().is_some_and(|e| e.name == "CubeGrid"))
            .and_then(|p| p.checked_sub(1))
            .and_then(|p| doc.raw_text(&list.children[p]))
            .filter(|t| t.trim().is_empty())
            .unwrap_or("\n        ")
            .to_string();
        let mut used = used_entity_ids(doc);
        let mut ops = Vec::new();
        let mut inserts: Vec<LNode> = Vec::new();
        for (g, grid) in self.grids.iter().enumerate() {
            let positions = self.block_positions(g);
            let Some(cbs) = self.target(Target::Blocks(g)) else { continue };
            for (bi, block) in grid.blocks.iter().enumerate() {
                let id = block.def_id();
                if id.type_id != "MotorSuspension" {
                    continue;
                }
                let Some((susp, _)) = cat.blocks.get(&id) else { continue };
                let Some(wid) = wheel_def(cat, susp) else { continue };
                let Some((wdef, _)) = cat.blocks.get(&wid) else { continue };
                let Some(&pos) = positions.get(bi) else { continue };
                let Some(el) = cbs.children.get(pos).and_then(LNode::as_element) else { continue };
                let height = doc.child_text(el, "Height").and_then(|h| h.parse().ok());
                let pose = wheel_pose(cat, &grid.pose, grid.grid_size, block, susp, &wid, wdef, height);
                let color = el.child("ColorMaskHSV").map(|c| format!("<ColorMaskHSV x=\"{}\" y=\"{}\" z=\"{}\" />", c.attr("x").unwrap_or("0"), c.attr("y").unwrap_or("-1"), c.attr("z").unwrap_or("0"))).unwrap_or_default();
                let skin = doc.child_text(el, "SkinSubtypeId");
                let top = doc.child_text(el, "TopBlockId");
                let top = top.filter(|t| claimed.insert(t.clone()));
                match top.as_ref().and_then(|t| wheels.get(t).map(|w| (t.clone(), *w))) {
                    Some((top_id, (gpos, wg))) => {
                        let w = &self.grids[wg];
                        let sub_ok = w.blocks.first().is_some_and(|b| b.subtype == wid.subtype_id);
                        if sub_ok && close(&pose, &w.pose, wheel_dummy(cat, grid.grid_size, &wid, wdef)) {
                            continue;
                        }
                        // neu setzen, IDs behalten
                        let old_grid = &list.children[gpos];
                        let grid_id = old_grid.as_element().and_then(|e| doc.child_text(e, "EntityId")).and_then(|t| t.parse().ok()).unwrap_or_else(|| new_entity_id(&mut used));
                        let xml = wheel_grid_xml(&ind, grid_id, top_id.parse().unwrap_or(0), grid.grid_size, &wid.subtype_id, &pose, &color, skin.as_deref());
                        let Ok(new) = element_from_snippet(&wrap(&xml)) else { continue };
                        ops.push(Op::Replace { t: Target::Grids, pos: gpos, old: Box::new(old_grid.clone()), new: Box::new(LNode::Element(unwrap(new))) });
                    }
                    None => {
                        let (grid_id, block_id) = (new_entity_id(&mut used), new_entity_id(&mut used));
                        let xml = wheel_grid_xml(&ind, grid_id, block_id, grid.grid_size, &wid.subtype_id, &pose, &color, skin.as_deref());
                        let Ok(new) = element_from_snippet(&wrap(&xml)) else { continue };
                        inserts.push(LNode::raw_text(ind.clone()));
                        inserts.push(LNode::Element(unwrap(new)));
                        // Aufhängung verweist auf den Radblock
                        let mut new_el = el.clone();
                        set_top(doc, &mut new_el, block_id);
                        ops.push(Op::Replace { t: Target::Blocks(g), pos, old: Box::new(LNode::Element(el.clone())), new: Box::new(LNode::Element(new_el)) });
                    }
                }
            }
        }
        if !inserts.is_empty() {
            // vor dem abschließenden Leerraum von <CubeGrids>
            let n = list.children.len();
            let at = if n > 0 && matches!(list.children[n - 1], LNode::Text(_)) { n - 1 } else { n };
            ops.push(Op::Insert { t: Target::Grids, at, nodes: inserts });
        }
        ops
    }
}

/// Das Schnipsel braucht die xsi-Deklaration, damit der Parser `xsi:` akzeptiert; danach wieder auspacken.
fn wrap(xml: &str) -> String {
    format!("<w xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">{xml}</w>")
}

fn unwrap(w: LElement) -> LElement {
    w.children.into_iter().find_map(|n| match n {
        LNode::Element(e) => Some(e),
        _ => None,
    }).expect("CubeGrid")
}

/// `<TopBlockId>` setzen (nach `Enabled`, wie in echten Blaupausen).
fn set_top(doc: &crate::xml::lossless::LDoc, el: &mut LElement, id: u64) {
    if let Some(c) = el.child_mut("TopBlockId") {
        c.set_text(&id.to_string());
        return;
    }
    let ws = {
        let mut ws = format!("{}  ", doc.line_ending());
        for (i, c) in el.children.iter().enumerate() {
            if c.as_element().is_some() {
                if let Some(t) = i.checked_sub(1).and_then(|p| doc.raw_text(&el.children[p])).filter(|t| t.trim().is_empty()) {
                    ws = t.to_string();
                }
                break;
            }
        }
        ws
    };
    let after = ["SubtypeName", "EntityId", "Min", "BlockOrientation", "ColorMaskHSV", "SkinSubtypeId", "Owner", "BuiltBy", "ShareMode", "ComponentContainer", "CustomName", "ShowOnHUD", "ShowInTerminal", "ShowInToolbarConfig", "ShowInInventory", "NumberInGrid", "Enabled"];
    let pos = after.iter().filter_map(|a| el.child_index(a)).max().map_or(el.children.len(), |p| p + 1);
    let node = element_from_snippet(&format!("<TopBlockId>{id}</TopBlockId>")).expect("gültig");
    el.children.splice(pos..pos, [LNode::raw_text(ws), LNode::Element(node)]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_einheit() {
        let p = Pose::default();
        let q = quat(&p);
        assert!((q[3] - 1.0).abs() < 1e-9 && q[0].abs() < 1e-9);
    }
}
