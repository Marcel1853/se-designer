//! Gelenke und lose Grids für die Physik (Phase 31): Rotoren, Scharniere und Kolben verstellen, angedockte
//! Schiffe ausklammern. Fundstellen in `docs/analyse/physik-quellen.md` (Abschnitt Phase 31):
//! - Verbindung: `<TopBlockId>` am Fuß (Stator, Kolben, Aufhängung) = `<EntityId>` des Oberteils im Ober-Grid.
//! - Drehachse: „Oben“ des Stators (`MyMotorStator.SetConstraintPosition`), Drehpunkt = Dummy `electric_motor…`
//!   des Modells (`MyMotorBase.LoadDummies`, `get_DummyPosition`).
//! - Winkel: `<CurrentAngle>` (Bogenmaß) zählt gegen die rechtshändige Drehung um „Oben“
//!   (`MyMotorStator.ComputeCurrentAngle`).
//! - Kolben: Oberteil fährt entlang „Oben“ (`MyPistonBase.UpdateAnimation`), `<CurrentPosition>` in Metern,
//!   Grenzen `Minimum`/`Maximum` der Definition.
//! - Angedockt/lose: Grids, die nicht über Gelenke mit Grid 0 verbunden sind (Verbinder: `<ConnectedEntityId>`).

use crate::blueprint::edit::Target;
use crate::blueprint::{Blueprint, Pose};
use crate::catalog::Catalog;
use crate::physics::inertia::block_center;
use crate::physics::{vec, Note, V3};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// Ein verstellbares Gelenk
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Joint {
    pub grid: usize,
    pub block: usize,
    pub top_grid: usize,
    /// „rotate“ (Rotor, Scharnier; Grad) oder „slide“ (Kolben; Meter)
    pub kind: &'static str,
    /// Stand laut Blaupause (Grad bzw. Meter)
    pub current: f64,
    /// Grenzen: Kolben aus der Definition, Rotor/Scharnier nur bei `<LimitsActive>true`
    pub limits: Option<[f64; 2]>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Links {
    pub joints: Vec<Joint>,
    /// Grids ohne Gelenk-Verbindung zu Grid 0 (angedockt oder lose)
    pub separate: Vec<usize>,
    /// davon über einen Verbinder angedockt
    pub docked: Vec<usize>,
}

/// Gewünschter Stand eines Gelenks (Grad bzw. Meter)
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JointSetting {
    pub grid: usize,
    pub block: usize,
    pub value: f64,
}

struct Link {
    grid: usize,
    block: usize,
    top_grid: usize,
    xsi: String,
    fields: HashMap<&'static str, String>,
}

const FIELDS: [&str; 5] = ["CurrentAngle", "LimitsActive", "MinAngle", "MaxAngle", "CurrentPosition"];

/// Gelenk-Verbindungen, Verbinder (Grid, Gegenstück-EntityId), Block-EntityId → Grid
type Scan = (Vec<Link>, Vec<(usize, String)>, HashMap<String, usize>);

fn scan(bp: &Blueprint) -> Scan {
    let mut owner: HashMap<String, usize> = HashMap::new();
    let mut links = Vec::new();
    let mut connectors = Vec::new();
    let Some(list) = bp.target(Target::Grids) else { return (links, connectors, owner) };
    let mut pending = Vec::new();
    for (gi, g) in list.children_named("CubeGrid").enumerate() {
        let Some(cb) = g.child("CubeBlocks") else { continue };
        for (bi, b) in cb.children_named("MyObjectBuilder_CubeBlock").enumerate() {
            if let Some(id) = bp.doc.child_text(b, "EntityId") {
                owner.insert(id, gi);
            }
            if let Some(top) = bp.doc.child_text(b, "TopBlockId").filter(|t| !t.is_empty() && t != "0") {
                let fields = FIELDS.iter().filter_map(|f| bp.doc.child_text(b, f).map(|v| (*f, v))).collect();
                pending.push((gi, bi, top, b.xsi_type().unwrap_or_default().to_string(), fields));
            }
            if let Some(c) = bp.doc.child_text(b, "ConnectedEntityId").filter(|t| !t.is_empty() && t != "0") {
                connectors.push((gi, c));
            }
        }
    }
    for (grid, block, top, xsi, fields) in pending {
        if let Some(&top_grid) = owner.get(&top).filter(|&&t| t != grid) {
            links.push(Link { grid, block, top_grid, xsi, fields });
        }
    }
    (links, connectors, owner)
}

fn num(l: &Link, name: &str) -> Option<f64> {
    l.fields.get(name).and_then(|v| v.trim().parse().ok())
}

fn kind_of(xsi: &str) -> Option<&'static str> {
    if xsi.ends_with("MotorStator") || xsi.ends_with("MotorAdvancedStator") {
        Some("rotate")
    } else if xsi.ends_with("PistonBase") {
        Some("slide")
    } else {
        None
    }
}

/// Grids, die über Gelenke (ohne Richtung) mit Grid 0 verbunden sind
fn reachable(n: usize, links: &[Link]) -> Vec<bool> {
    let mut seen = vec![false; n];
    let mut stack = vec![0];
    while let Some(g) = stack.pop() {
        if g >= n || seen[g] {
            continue;
        }
        seen[g] = true;
        for l in links {
            if l.grid == g { stack.push(l.top_grid) }
            if l.top_grid == g { stack.push(l.grid) }
        }
    }
    seen
}

/// Gelenke und lose Grids der Blaupause
pub fn links(bp: &Blueprint, cat: &Catalog) -> Links {
    let (links, connectors, owner) = scan(bp);
    let n = bp.grids.len();
    let seen = reachable(n, &links);
    let separate: Vec<usize> = (0..n).filter(|&g| !seen[g] && !bp.grids[g].blocks.is_empty()).collect();
    let mut docked: Vec<usize> = connectors
        .iter()
        .flat_map(|(g, c)| [Some(*g), owner.get(c).copied()])
        .flatten()
        .filter(|g| separate.contains(g))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    docked.sort_unstable();
    let joints = links
        .iter()
        .filter_map(|l| {
            let kind = kind_of(&l.xsi)?;
            let (current, limits) = if kind == "rotate" {
                let cur = num(l, "CurrentAngle").unwrap_or(0.0).to_degrees();
                let on = l.fields.get("LimitsActive").is_some_and(|v| v.trim() == "true");
                let lim = on.then(|| Some([num(l, "MinAngle")?.to_degrees(), num(l, "MaxAngle")?.to_degrees()])).flatten();
                (normalize_deg(cur), lim)
            } else {
                let def = cat.blocks.get(&bp.grids[l.grid].blocks.get(l.block)?.def_id()).map(|(d, _)| d);
                let f = |k: &str| def.and_then(|d| d.fields.get(k)).and_then(|v| v.trim().parse::<f64>().ok());
                (num(l, "CurrentPosition").unwrap_or(0.0), f("Minimum").zip(f("Maximum")).map(|(a, b)| [a, b]))
            };
            Some(Joint { grid: l.grid, block: l.block, top_grid: l.top_grid, kind, current, limits })
        })
        .collect();
    Links { joints, separate, docked }
}

/// Winkel auf −180 … 180°
fn normalize_deg(d: f64) -> f64 {
    let r = d.rem_euclid(360.0);
    if r > 180.0 { r - 360.0 } else { r }
}

/// Grids hinter einem Gelenk (Ober-Grid und alles, was daran hängt; ohne den Fuß)
fn subtree(top: usize, base: usize, links: &[Link]) -> Vec<usize> {
    let mut seen = HashSet::from([base]);
    let mut out = Vec::new();
    let mut stack = vec![top];
    while let Some(g) = stack.pop() {
        if !seen.insert(g) {
            continue;
        }
        out.push(g);
        for l in links {
            if l.grid == g { stack.push(l.top_grid) }
            if l.top_grid == g { stack.push(l.grid) }
        }
    }
    out
}

fn basis(p: &Pose) -> [V3; 3] {
    let f = vec::norm(p.forward);
    let u = vec::norm(p.up);
    [vec::cross(f, u), u, f]
}

/// Grid-Vektor (x rechts, y oben, z hinten) → Welt
fn to_world(p: &Pose, v: V3) -> V3 {
    let b = basis(p);
    vec::add(vec::add(vec::scale(b[0], v[0]), vec::scale(b[1], v[1])), vec::scale(b[2], -v[2]))
}

/// Drehung (Rodrigues) um die Einheitsachse `a`
fn rotate(v: V3, a: V3, angle: f64) -> V3 {
    let (s, c) = angle.sin_cos();
    let k = vec::scale(a, vec::dot(a, v) * (1.0 - c));
    vec::add(vec::add(vec::scale(v, c), vec::scale(vec::cross(a, v), s)), k)
}

/// Drehpunkt und Achse (Welt) eines Gelenks
fn axis(bp: &Blueprint, cat: &Catalog, grid: usize, block: usize) -> Option<(V3, V3)> {
    let g = &bp.grids[grid];
    let b = g.blocks.get(block)?;
    let id = b.def_id();
    let (def, _) = cat.blocks.get(&id)?;
    let cs = g.grid_size.cell_size_m();
    let size = def.size.unwrap_or([1, 1, 1]).map(|s| s.max(1));
    let center = block_center(b, size, cs);
    let dummy = cat
        .block_model_path(&id)
        .and_then(|(p, _)| crate::models::dummies(&p).ok())
        .and_then(|d| d.into_iter().find(|(n, _)| n.to_lowercase().starts_with("electric_motor")))
        .map(|(_, m)| [f64::from(m[12]), f64::from(m[13]), f64::from(m[14])])
        .unwrap_or([0.0; 3]);
    let off = def.model_offset.unwrap_or([0.0; 3]);
    let local = vec::add(dummy, off);
    let r = b.orientation.basis().map(|c| c.map(f64::from));
    let in_grid = [0, 1, 2].map(|k| r[0][k] * local[0] + r[1][k] * local[1] + r[2][k] * local[2]);
    let pivot = vec::add(g.pose.position, to_world(&g.pose, vec::add(center, in_grid)));
    let up = vec::norm(to_world(&g.pose, r[1]));
    Some((pivot, up))
}

/// Blaupause für die Physik: Gelenke verstellt, lose Grids auf Wunsch ohne Blöcke (Indizes bleiben gleich).
/// Ohne Änderung wird die Blaupause selbst geliehen.
pub fn prepare<'a>(bp: &'a Blueprint, cat: &Catalog, exclude_separate: bool, settings: &[JointSetting], notes: &mut Vec<Note>) -> Cow<'a, Blueprint> {
    if !exclude_separate && settings.is_empty() {
        return Cow::Borrowed(bp);
    }
    let info = links(bp, cat);
    let (raw, _, _) = scan(bp);
    // ohne Undo-Verlauf kopieren (der kann groß sein)
    let mut out = Blueprint { path: None, doc: bp.doc.clone(), name: bp.name.clone(), author: bp.author.clone(), dlcs: bp.dlcs.clone(), grids: bp.grids.clone(), history: Default::default() };
    let mut moved = 0;
    for s in settings {
        let Some(j) = info.joints.iter().find(|j| j.grid == s.grid && j.block == s.block) else { continue };
        let target = j.limits.map_or(s.value, |[lo, hi]| s.value.clamp(lo.min(hi), hi.max(lo)));
        let delta = target - j.current;
        if delta.abs() < 1e-9 {
            continue;
        }
        // Lage aus der bereits verstellten Blaupause (Gelenke hintereinander)
        let Some((pivot, up)) = axis(&out, cat, j.grid, j.block) else { continue };
        for g in subtree(j.top_grid, j.grid, &raw) {
            let p = &mut out.grids[g].pose;
            if j.kind == "rotate" {
                // CurrentAngle zählt gegen die rechtshändige Drehung um „Oben“
                let a = -delta.to_radians();
                p.position = vec::add(pivot, rotate(vec::add(p.position, vec::scale(pivot, -1.0)), up, a));
                p.forward = rotate(p.forward, up, a);
                p.up = rotate(p.up, up, a);
            } else {
                p.position = vec::add(p.position, vec::scale(up, delta));
            }
        }
        moved += 1;
    }
    if moved > 0 {
        notes.push(Note::info("jointsMoved", moved.to_string()));
    }
    if exclude_separate {
        for &g in &info.separate {
            out.grids[g].blocks.clear();
        }
        if !info.separate.is_empty() {
            notes.push(Note::info("separateExcluded", info.separate.len().to_string()));
        }
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drehung() {
        // 90° um +Y (rechtshändig): +X → −Z
        let v = rotate([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], std::f64::consts::FRAC_PI_2);
        assert!((v[0]).abs() < 1e-12 && (v[2] + 1.0).abs() < 1e-12);
        assert_eq!(normalize_deg(334.8), 334.8 - 360.0);
    }
}
