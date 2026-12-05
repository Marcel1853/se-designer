//! Triebwerksflammen, die eigene Blöcke treffen (das Spiel beschädigt sie: `MyThrust.DamageGrid`).
//! Schadenskapsel wie im Spielcode (`GetDamageCapsuleLine`, siehe `models::Flame`): bei Volllast
//! L = 5 · Radius · FlameLengthScale · FlameDamageLengthScale, Kapsel 2L − R ab Düse, Radius R.
//! Treffer: erst der Zellquader, dann die Dreiecke des Blockmodells (Phase 33, flame_mesh.rs); das Spiel prüft
//! seine Havok-Kollisionsform, die nicht gelesen wird.

use crate::blueprint::Blueprint;
use crate::catalog::Catalog;
use crate::models::thrust_flames;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FlameHit {
    pub grid: usize,
    /// Triebwerk (Blockindex)
    pub thruster: usize,
    /// getroffener Block
    pub block: usize,
}

fn field(cat: &Catalog, id: &crate::defs::DefId, n: &str) -> Option<f64> {
    cat.blocks.get(id)?.0.fields.get(n)?.trim().parse().ok()
}

/// Abstand Punkt–Quader
fn dist_box(p: [f64; 3], lo: [f64; 3], hi: [f64; 3]) -> f64 {
    let d: f64 = (0..3).map(|k| (lo[k] - p[k]).max(0.0).max(p[k] - hi[k]).powi(2)).sum();
    d.sqrt()
}

/// Trifft die Flamme (Kugeln um `samples`, Grid-Koordinaten) die Form des Blocks? Ohne Modell: ja (Quader).
fn touches_model(cat: &Catalog, b: &crate::blueprint::Block, (lo, hi): ([f64; 3], [f64; 3]), samples: &[[f64; 3]], r: f64) -> bool {
    let id = b.def_id();
    let tris = super::flame_mesh::triangles(cat, &id);
    if tris.is_empty() {
        return true;
    }
    let center = [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0);
    let offset = cat.blocks.get(&id).and_then(|(d, _)| d.model_offset).unwrap_or([0.0; 3]);
    let basis = b.orientation.basis().map(|c| c.map(f64::from));
    // Grid → Modell: Rᵀ · (p − Mitte) − ModelOffset
    let local: Vec<[f64; 3]> = samples
        .iter()
        .map(|p| {
            let v = [0, 1, 2].map(|k| p[k] - center[k]);
            [0, 1, 2].map(|j| basis[j][0] * v[0] + basis[j][1] * v[1] + basis[j][2] * v[2] - offset[j])
        })
        .collect();
    super::flame_mesh::spheres_touch(&tris, &local, r)
}

pub fn flame_hits(bp: &Blueprint, cat: &Catalog) -> Vec<FlameHit> {
    let mut out = Vec::new();
    let mut cache: HashMap<String, Vec<crate::models::Flame>> = HashMap::new();
    for (gi, g) in bp.grids.iter().enumerate() {
        let cm = g.grid_size.cell_size_m();
        // Quader aller Blöcke in Metern
        let boxes: Vec<([f64; 3], [f64; 3])> = g
            .blocks
            .iter()
            .map(|b| {
                let size = cat.blocks.get(&b.def_id()).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]);
                let r = b.orientation.rotated_size(size);
                let lo = [0, 1, 2].map(|k| (b.min[k] as f64 - 0.5) * cm);
                let hi = [0, 1, 2].map(|k| (b.min[k] + r[k]) as f64 * cm - 0.5 * cm);
                (lo, hi)
            })
            .collect();
        for (ti, b) in g.blocks.iter().enumerate() {
            let id = b.def_id();
            if id.type_id != "Thrust" {
                continue;
            }
            let key = format!("{}/{}", id.type_id, id.subtype_id);
            let flames = cache
                .entry(key)
                .or_insert_with(|| cat.block_model_path(&id).and_then(|(p, _)| thrust_flames(&p).ok()).unwrap_or_default())
                .clone();
            let fls = field(cat, &id, "FlameLengthScale").unwrap_or(1.0);
            let fdls = field(cat, &id, "FlameDamageLengthScale").unwrap_or(1.0);
            let offset = cat.blocks.get(&id).and_then(|(d, _)| d.model_offset).unwrap_or([0.0; 3]);
            let basis = b.orientation.basis();
            let (lo, hi) = boxes[ti];
            let center = [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0);
            let to_grid = |v: [f64; 3]| [0, 1, 2].map(|k| v[0] * basis[0][k] as f64 + v[1] * basis[1][k] as f64 + v[2] * basis[2][k] as f64);
            let mut hit = std::collections::BTreeSet::new();
            for f in flames.iter().filter(|f| f.damage && f.radius > 0.0) {
                let r = f64::from(f.radius);
                let l = 5.0 * r * fls * fdls;
                let p = to_grid([0, 1, 2].map(|k| f64::from(f.position[k]) + offset[k]));
                let p = [0, 1, 2].map(|k| p[k] + center[k]);
                let d = to_grid([0, 1, 2].map(|k| f64::from(f.direction[k])));
                let (a, len) = if l > r { (p, 2.0 * l - r) } else { ([0, 1, 2].map(|k| p[k] + d[k] * l), 0.0) };
                let steps = ((len / (cm / 4.0)).ceil() as usize).max(1);
                let samples: Vec<[f64; 3]> = (0..=steps).map(|s| {
                    let t = len * s as f64 / steps as f64;
                    [0, 1, 2].map(|k| a[k] + d[k] * t)
                }).collect();
                for (bi, &(blo, bhi)) in boxes.iter().enumerate() {
                    if bi == ti || hit.contains(&bi) {
                        continue;
                    }
                    // erst der Zellquader, dann die Form des Modells (Phase 33)
                    if samples.iter().any(|&q| dist_box(q, blo, bhi) < r) && touches_model(cat, &g.blocks[bi], (blo, bhi), &samples, r) {
                        hit.insert(bi);
                    }
                }
            }
            out.extend(hit.into_iter().map(|block| FlameHit { grid: gi, thruster: ti, block }));
        }
    }
    out
}
