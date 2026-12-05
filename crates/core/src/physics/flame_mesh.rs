//! Flammen-Treffer gegen die Form des Blockmodells (Phase 33): Dreiecke des Modells (LOD 1, wenn vorhanden; Panzer
//! aus der Würfel-Topologie, also mit echten Schrägen) statt des Zellquaders. Das Spiel prüft seine Havok-
//! Kollisionsform, die SE Designer nicht liest; die sichtbare Form liegt dieser aber viel näher als der Quader.
//! Ohne lesbares Modell bleibt es beim Quader.

use crate::catalog::Catalog;
use crate::defs::DefId;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

type V = [f64; 3];

/// Dreiecke in Modellkoordinaten (Meter); leer = Modell nicht lesbar
pub type Tris = Arc<Vec<[V; 3]>>;

/// Dreiecke je Blockdefinition (einmal gelesen)
pub fn triangles(cat: &Catalog, id: &DefId) -> Tris {
    static CACHE: OnceLock<Mutex<HashMap<DefId, Tris>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(t) = cache.lock().ok().and_then(|c| c.get(id).cloned()) {
        return t;
    }
    let model = cat.block_model_lod(id, 1).and_then(Result::ok);
    let tris: Vec<[V; 3]> = model
        .map(|m| {
            let p = |i: u32| {
                let i = i as usize * 3;
                [f64::from(m.positions[i]), f64::from(m.positions[i + 1]), f64::from(m.positions[i + 2])]
            };
            m.parts
                .iter()
                .flat_map(|part| part.indices.as_chunks::<3>().0.iter().filter(|c| c.iter().all(|&i| (i as usize) * 3 + 2 < m.positions.len())).map(|c| [p(c[0]), p(c[1]), p(c[2])]).collect::<Vec<_>>())
                .collect()
        })
        .unwrap_or_default();
    let t = Arc::new(tris);
    if let Ok(mut c) = cache.lock() {
        c.insert(id.clone(), t.clone());
    }
    t
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn mad(a: V, b: V, s: f64) -> V {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}

/// Nächster Punkt eines Dreiecks zu `p` (Ericson, „Real-Time Collision Detection“, 5.1.5)
pub fn closest_on_triangle(p: V, [a, b, c]: [V; 3]) -> V {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return mad(a, ab, d1 / (d1 - d3));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return mad(a, ac, d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return mad(b, sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    mad(mad(a, ab, vb * denom), ac, vc * denom)
}

/// Trifft eine der Kugeln (Mittelpunkte `points` in Modellkoordinaten, Radius `r`) ein Dreieck?
pub fn spheres_touch(tris: &[[V; 3]], points: &[V], r: f64) -> bool {
    let r2 = r * r;
    tris.iter().any(|t| {
        // grob: Kugel um das Dreieck
        let lo: V = [0, 1, 2].map(|k| t[0][k].min(t[1][k]).min(t[2][k]) - r);
        let hi: V = [0, 1, 2].map(|k| t[0][k].max(t[1][k]).max(t[2][k]) + r);
        points.iter().any(|&p| (0..3).all(|k| p[k] >= lo[k] && p[k] <= hi[k]) && {
            let q = closest_on_triangle(p, *t);
            let d = sub(p, q);
            dot(d, d) < r2
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naechster_punkt() {
        let t = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let q = closest_on_triangle([0.2, 0.2, 1.0], t);
        assert!((q[0] - 0.2).abs() < 1e-12 && (q[1] - 0.2).abs() < 1e-12 && q[2].abs() < 1e-12);
        assert_eq!(closest_on_triangle([-1.0, -1.0, 0.0], t), [0.0, 0.0, 0.0]);
        let q = closest_on_triangle([1.0, 1.0, 0.0], t);
        assert!((q[0] - 0.5).abs() < 1e-12 && (q[1] - 0.5).abs() < 1e-12);
        assert!(spheres_touch(&[t], &[[0.2, 0.2, 0.3]], 0.31));
        assert!(!spheres_touch(&[t], &[[0.2, 0.2, 0.3]], 0.29));
    }
}
