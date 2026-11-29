//! Masse, Schwerpunkt und Trägheitstensor wie das Spiel (`MyCubeBlockCollector.AddMass`, `MyGridMassComputer`):
//! je Block ein Quader `(Max − Min + 1) · Rastergröße` mit der Blockmasse an der Blockmitte
//! (`HkInertiaTensorComputer.ComputeBoxVolumeMassProperties`), alle kombiniert (Steiner). Ladung kommt wie bei
//! `UpdateMassFromInventories` auf die Blöcke mit Inventar – hier auf Frachtcontainer, Cockpits, Verbinder und Bohrer,
//! nach Inventarvolumen verteilt.
//! Bezugssystem: Grid 0 (x rechts, y oben, z hinten), Meter.

use super::{vec, V3};
use crate::blueprint::{Blueprint, Pose};
use crate::catalog::Catalog;

pub type M3 = [[f64; 3]; 3];

#[derive(Debug, Clone, Default)]
pub struct MassProps {
    /// Mitte des Umrisses (Quader um alle Blöcke, Grid 0, m)
    pub center: V3,
    pub mass_kg: f64,
    /// Schwerpunkt (Grid 0, m)
    pub com: V3,
    /// Trägheitstensor um den Schwerpunkt in Achsen von Grid 0 (kg·m²)
    pub inertia: M3,
}

impl MassProps {
    /// `Matrix.Scale` des Tensors: Längen der Zeilen (so liest `MyGridGyroSystem` die Trägheit je Achse)
    pub fn axis_scale(&self) -> V3 {
        self.inertia.map(|r| (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt())
    }
    /// Trägheitsmoment um eine Achse (Einheitsvektor): aᵀ·I·a
    pub fn about(&self, a: V3) -> f64 {
        let ia = [0, 1, 2].map(|i| vec::dot(self.inertia[i], a));
        vec::dot(a, ia)
    }
}

fn basis(p: &Pose) -> [V3; 3] {
    let f = vec::norm(p.forward);
    let u = vec::norm(p.up);
    [vec::cross(f, u), u, f]
}
/// Grid-lokal (x rechts, y oben, z hinten) → Welt
fn to_world(b: &[V3; 3], v: V3) -> V3 {
    vec::add(vec::add(vec::scale(b[0], v[0]), vec::scale(b[1], v[1])), vec::scale(b[2], -v[2]))
}
fn to_local(b: &[V3; 3], w: V3) -> V3 {
    [vec::dot(w, b[0]), vec::dot(w, b[1]), -vec::dot(w, b[2])]
}

/// Einen Punkt aus Grid `g` nach Grid 0 umrechnen (Meter)
pub fn grid_to0(bp: &Blueprint, g: usize, local: V3) -> V3 {
    let g0 = &bp.grids[0].pose;
    let p = &bp.grids[g].pose;
    let w = vec::add(p.position, to_world(&basis(p), local));
    to_local(&basis(g0), [w[0] - g0.position[0], w[1] - g0.position[1], w[2] - g0.position[2]])
}

/// Richtung aus Grid `g` nach Grid 0
pub fn dir_to0(bp: &Blueprint, g: usize, local: V3) -> V3 {
    to_local(&basis(&bp.grids[0].pose), to_world(&basis(&bp.grids[g].pose), local))
}

/// Blockmitte in Grid-Koordinaten (m): (Min + Max)/2 · Rastergröße
pub fn block_center(b: &crate::blueprint::Block, size: [i32; 3], cell_m: f64) -> V3 {
    let r = b.orientation.rotated_size(size);
    [0, 1, 2].map(|k| (2 * b.min[k] + r[k] - 1) as f64 / 2.0 * cell_m)
}

pub fn mass_props(bp: &Blueprint, cat: &Catalog, cargo_kg: f64) -> MassProps {
    // (Masse, Mitte in Grid 0, Kantenlängen in Grid 0, Frachtvolumen m³)
    let mut parts: Vec<(f64, V3, V3, f64)> = Vec::new();
    for (gi, g) in bp.grids.iter().enumerate() {
        let cm = g.grid_size.cell_size_m();
        for b in &g.blocks {
            let id = b.def_id();
            let Some((def, _)) = cat.blocks.get(&id) else { continue };
            let Some(m) = cat.block_mass_kg(def) else { continue };
            let size = def.size.unwrap_or([1, 1, 1]);
            let r = b.orientation.rotated_size(size);
            let center = grid_to0(bp, gi, block_center(b, size, cm));
            let edges = dir_to0(bp, gi, r.map(|v| f64::from(v) * cm)).map(f64::abs);
            let vol = if super::ship::is_cargo_holder(&id.type_id) { super::ship::cargo_volume_m3(cat, &id).unwrap_or(0.0) } else { 0.0 };
            parts.push((m, center, edges, vol));
        }
    }
    // Ladung auf die Blöcke mit Fracht-Inventar, nach Volumen
    let total_vol: f64 = parts.iter().map(|p| p.3).sum();
    if cargo_kg > 0.0 && total_vol > 0.0 {
        for p in parts.iter_mut().filter(|p| p.3 > 0.0) {
            p.0 += cargo_kg * p.3 / total_vol;
        }
    }
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for (_, c, e, _) in &parts {
        for k in 0..3 {
            lo[k] = lo[k].min(c[k] - e[k] / 2.0);
            hi[k] = hi[k].max(c[k] + e[k] / 2.0);
        }
    }
    let center = if parts.is_empty() { [0.0; 3] } else { [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0) };
    let mass: f64 = parts.iter().map(|p| p.0).sum();
    if mass <= 0.0 {
        return MassProps { center, ..Default::default() };
    }
    let com = vec::scale(parts.iter().fold([0.0; 3], |s, p| vec::add(s, vec::scale(p.1, p.0))), 1.0 / mass);
    let mut t = [[0.0; 3]; 3];
    for (m, c, e, _) in &parts {
        // Quader: I_xx = m (b² + c²) / 12 …
        let (a2, b2, c2) = (e[0] * e[0], e[1] * e[1], e[2] * e[2]);
        t[0][0] += m * (b2 + c2) / 12.0;
        t[1][1] += m * (a2 + c2) / 12.0;
        t[2][2] += m * (a2 + b2) / 12.0;
        // Steiner: m (|r|² E − r rᵀ)
        let r = [c[0] - com[0], c[1] - com[1], c[2] - com[2]];
        let rr = vec::dot(r, r);
        for i in 0..3 {
            for j in 0..3 {
                t[i][j] += m * (if i == j { rr } else { 0.0 } - r[i] * r[j]);
            }
        }
    }
    MassProps { center, mass_kg: mass, com, inertia: t }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quader_traegheit() {
        // ein 2,5-m-Würfel mit 1000 kg: I = m · (2 · 2,5²) / 12
        let m = MassProps { center: [0.0; 3], mass_kg: 1000.0, com: [0.0; 3], inertia: [[1000.0 * 12.5 / 12.0, 0.0, 0.0], [0.0, 1000.0 * 12.5 / 12.0, 0.0], [0.0, 0.0, 1000.0 * 12.5 / 12.0]] };
        assert!((m.about([1.0, 0.0, 0.0]) - 1_041.666_666).abs() < 1e-3);
        assert!((m.axis_scale()[1] - 1_041.666_666).abs() < 1e-3);
    }
}
