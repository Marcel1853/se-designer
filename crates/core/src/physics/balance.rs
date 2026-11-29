//! Schub-Gleichgewicht (Phase 12): Drehmoment, das die Triebwerke einer Richtung um den Schwerpunkt erzeugen, der
//! Schubmittelpunkt (Wirkungslinie des Gesamtschubs) und ob die Gyros das Drehmoment ausgleichen können.
//! Angriffspunkt je Triebwerk = Blockmitte (eigene Näherung, im UI gekennzeichnet).

use super::ship::Ship;
use super::{thrust, vec, V3};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThrustBalance {
    pub dir: &'static str,
    pub force_n: f64,
    /// Drehmoment um den Schwerpunkt, zerlegt in Gieren/Nicken/Rollen (N·m, Betrag)
    pub torque_nm: [f64; 3],
    /// Punkt auf der Wirkungslinie, der dem Schwerpunkt am nächsten liegt (Grid 0, m)
    pub center: V3,
    /// Richtung des Schubs (Grid 0)
    pub force_dir: V3,
    /// Gyros reichen auf allen drei Achsen (None ohne Gyro-Angaben)
    pub gyros_ok: Option<bool>,
}

/// `axes`: Gieren/Nicken/Rollen-Achsen (Grid 0), `gyro_torque`: wirksames Gyro-Drehmoment je Achse.
pub fn analyze(ship: &Ship, com: V3, dirs: &[(&'static str, V3)], rho: f64, atm: bool, axes: [V3; 3], gyro_torque: Option<[f64; 3]>) -> Vec<ThrustBalance> {
    dirs.iter()
        .filter_map(|&(name, d)| {
            let (mut force, mut torque) = ([0.0; 3], [0.0; 3]);
            for t in &ship.thrusters {
                if vec::dot(t.dir, d) < 0.99 {
                    continue;
                }
                let f = t.def.force_magnitude_n.unwrap_or(0.0) * thrust::force_multiplier(&t.def, rho, atm);
                let fv = vec::scale(t.dir, f);
                let r = [t.pos[0] - com[0], t.pos[1] - com[1], t.pos[2] - com[2]];
                force = vec::add(force, fv);
                torque = vec::add(torque, vec::cross(r, fv));
            }
            let f2 = vec::dot(force, force);
            if f2 <= 0.0 {
                return None;
            }
            // nächster Punkt der Wirkungslinie zum Schwerpunkt: com + (F × τ) / |F|²
            let center = vec::add(com, vec::scale(vec::cross(force, torque), 1.0 / f2));
            let comp = axes.map(|a| vec::dot(torque, a).abs());
            Some(ThrustBalance {
                dir: name,
                force_n: f2.sqrt(),
                torque_nm: comp,
                center,
                force_dir: vec::norm(force),
                gyros_ok: gyro_torque.map(|g| (0..3).all(|k| comp[k] <= g[k] + 1e-6)),
            })
        })
        .collect()
}
