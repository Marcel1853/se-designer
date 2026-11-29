//! Gyroskope (Phase 12): Drehmoment, Strom, Drehzeiten je Achse und „wie viele Gyros?“.
//! Fundstellen: `docs/analyse/gyro-quellen.md`.
//!
//! - Drehmoment `G = Σ ForceMagnitude · GyroPower` (`MyGyro.MaxGyroForce`), Strom `Σ RequiredPowerInput · GyroPower`.
//! - `MyGridGyroSystem.UpdateGyros`: Steuer-Drehmoment je Achse `G / f`, mit `f = max(1, 125000 / max I_ii)`
//!   (`INV_TENSOR_MAX_LIMIT`), dann je Achse mit `S_k / max S` gewichtet (S = Zeilenlängen des Trägheitstensors).
//!   → Winkelbeschleunigung `α_k = G · S_k / (max S · f) / I_k`.
//! - Abbremsen ohne Eingabe: Drehmoment `0,93 · min(ω · m · I_k, G · m)` mit m = 2 (groß) bzw. 5 (klein)
//!   (`SLOWDOWN_FACTOR_TORQUE_MULTIPLIER…`, `MAX_SLOWDOWN` = 0,93).
//! - Höchst-Drehgeschwindigkeit: `LargeShipMaxAngularSpeed` 180 °/s, `SmallShipMaxAngularSpeed` 360 °/s.

use super::inertia::MassProps;
use super::{vec, Note, V3};
use crate::blueprint::Blueprint;
use crate::catalog::{Catalog, LocalizedName};
use crate::defs::GridSize;
use serde::Serialize;

const INV_TENSOR_MAX_LIMIT: f64 = 125_000.0;
const MAX_SLOWDOWN: f64 = 0.93;
/// Drehung gilt als beendet unter 0,5 °/s (eigene Festlegung, das Spiel bremst asymptotisch)
const STOP_RAD_S: f64 = 0.5 * std::f64::consts::PI / 180.0;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AxisResult {
    /// „yaw“, „pitch“, „roll“
    pub axis: &'static str,
    pub inertia: f64,
    /// wirksames Drehmoment auf dieser Achse (N·m)
    pub torque_nm: f64,
    pub accel_rad_s2: f64,
    pub time_to_max_s: f64,
    pub time_90_s: f64,
    pub time_180_s: f64,
    /// Abbremsen aus der Höchst-Drehgeschwindigkeit bis 0,5 °/s
    pub stop_from_max_s: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GyroNeed {
    pub id: String,
    pub name: LocalizedName,
    pub dlcs: Vec<String>,
    pub force_nm: f64,
    /// insgesamt nötig für die Wunsch-Zeit (bei 100 % Leistung); None = wegen Höchstdrehzahl nicht erreichbar
    pub total: Option<usize>,
    /// zusätzlich zu den vorhandenen Gyros
    pub extra: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GyroReport {
    pub count: usize,
    pub torque_nm: f64,
    pub power_mw: f64,
    pub max_speed_rad_s: f64,
    pub axes: Vec<AxisResult>,
    /// Wunsch: 180° in dieser Zeit (s)
    pub target_180_s: f64,
    pub needs: Vec<GyroNeed>,
    pub notes: Vec<Note>,
}

/// Dynamik einer Achse: Beschleunigung α, Trägheit I, Gyro-Drehmoment G, Bremsfaktor m
#[derive(Debug, Clone, Copy)]
struct Axis {
    alpha: f64,
    inertia: f64,
    g: f64,
    mult: f64,
    max_speed: f64,
}

impl Axis {
    fn omega_c(&self) -> f64 {
        self.g / self.inertia.max(1e-9)
    }
    /// Bremsweg (rad) aus ω
    fn brake_dist(&self, w: f64) -> f64 {
        let k = MAX_SLOWDOWN * self.mult;
        let wc = self.omega_c();
        if w > wc { (w * w - wc * wc) / (2.0 * k * wc) + wc / k } else { w / k }
    }
    /// Bremszeit (s) aus ω bis 0,5 °/s
    fn brake_time(&self, w: f64) -> f64 {
        let k = MAX_SLOWDOWN * self.mult;
        let wc = self.omega_c();
        let (t1, w1) = if w > wc { ((w - wc) / (k * wc), wc) } else { (0.0, w) };
        t1 + if w1 > STOP_RAD_S { (w1 / STOP_RAD_S).ln() / k } else { 0.0 }
    }
    /// Zeit für eine Drehung um θ aus dem Stand bis zum Stillstand am Ziel (Vollgas, dann loslassen)
    fn turn_time(&self, theta: f64) -> f64 {
        if self.alpha <= 0.0 {
            return f64::INFINITY;
        }
        let dist = |w: f64| w * w / (2.0 * self.alpha) + self.brake_dist(w);
        let (peak, cruise) = if dist(self.max_speed) <= theta {
            (self.max_speed, (theta - dist(self.max_speed)) / self.max_speed)
        } else {
            let (mut lo, mut hi) = (0.0, self.max_speed);
            for _ in 0..80 {
                let mid = 0.5 * (lo + hi);
                if dist(mid) < theta { lo = mid } else { hi = mid }
            }
            (lo, 0.0)
        };
        peak / self.alpha + cruise + self.brake_time(peak)
    }
}

/// Achsen des Bezugs (Cockpit) in Grid 0: Gieren um oben, Nicken um rechts, Rollen um vorn.
fn ship_axes(forward: V3, up: V3) -> [(&'static str, V3); 3] {
    let f = vec::norm(forward);
    let u = vec::norm(up);
    [("yaw", u), ("pitch", vec::cross(f, u)), ("roll", f)]
}

/// Achsdynamik für ein Gyro-Drehmoment `g`
fn axes_for(props: &MassProps, g: f64, mult: f64, max_speed: f64, forward: V3, up: V3) -> Vec<(&'static str, Axis, f64)> {
    let s = props.axis_scale();
    let s_max = s.iter().cloned().fold(0.0, f64::max).max(1e-9);
    let diag_max = (0..3).map(|i| props.inertia[i][i]).fold(0.0, f64::max).max(1e-9);
    let f = (INV_TENSOR_MAX_LIMIT / diag_max).max(1.0);
    ship_axes(forward, up)
        .into_iter()
        .map(|(name, a)| {
            // Achse liegt auf einer Grid-Achse (Blöcke sind achsparallel); Gewicht S_k wie im Spiel
            let k = (0..3).max_by(|&i, &j| a[i].abs().total_cmp(&a[j].abs())).unwrap_or(0);
            let inertia = props.about(a).max(1e-9);
            let torque = g / f * s[k] / s_max;
            (name, Axis { alpha: torque / inertia, inertia, g, mult, max_speed }, torque)
        })
        .collect()
}

fn field(def: &crate::defs::BlockDef, n: &str) -> Option<f64> {
    def.fields.get(n)?.trim().parse().ok()
}

pub fn analyze(bp: &Blueprint, cat: &Catalog, props: &MassProps, forward: V3, up: V3, target_180_s: f64) -> Option<GyroReport> {
    let gs = bp.grids.first()?.grid_size;
    let mut notes = Vec::new();
    let (mut count, mut g, mut power) = (0, 0.0, 0.0);
    for (gi, grid) in bp.grids.iter().enumerate() {
        for (bi, b) in grid.blocks.iter().enumerate() {
            let id = b.def_id();
            if id.type_id != "Gyro" {
                continue;
            }
            let Some((def, _)) = cat.blocks.get(&id) else { continue };
            let p = bp
                .block_element(gi, bi)
                .and_then(|(_, el)| bp.doc.child_text(el, "GyroPower"))
                .and_then(|t| t.trim().parse::<f64>().ok())
                .unwrap_or(1.0)
                .clamp(0.0, 1.0);
            let enabled = bp.block_element(gi, bi).and_then(|(_, el)| bp.doc.child_text(el, "Enabled")).is_none_or(|t| t.trim() != "false");
            if !enabled {
                continue;
            }
            count += 1;
            g += field(def, "ForceMagnitude").unwrap_or(0.0) * p;
            power += field(def, "RequiredPowerInput").unwrap_or(0.0) * p;
            if gi != 0 {
                notes.push(Note::assumed("gyroSubgrid", String::new()));
            }
        }
    }
    notes.dedup();
    let (mult, max_speed) = match gs {
        GridSize::Large => (2.0, std::f64::consts::PI),
        GridSize::Small => (5.0, 2.0 * std::f64::consts::PI),
    };
    let axes: Vec<AxisResult> = axes_for(props, g, mult, max_speed, forward, up)
        .into_iter()
        .map(|(name, a, torque)| AxisResult {
            axis: name,
            inertia: a.inertia,
            torque_nm: torque,
            accel_rad_s2: a.alpha,
            time_to_max_s: if a.alpha > 0.0 { max_speed / a.alpha } else { f64::INFINITY },
            time_90_s: a.turn_time(std::f64::consts::FRAC_PI_2),
            time_180_s: a.turn_time(std::f64::consts::PI),
            stop_from_max_s: if g > 0.0 { a.brake_time(max_speed) } else { f64::INFINITY },
        })
        .collect();
    // Nötiges Drehmoment für 180° in der Wunsch-Zeit (langsamste Achse)
    let slowest = |g: f64| axes_for(props, g, mult, max_speed, forward, up).iter().map(|(_, a, _)| a.turn_time(std::f64::consts::PI)).fold(0.0, f64::max);
    let target = target_180_s.max(0.1);
    let needed = if props.mass_kg <= 0.0 {
        None
    } else {
        let mut hi = 1e3;
        while slowest(hi) > target && hi < 1e15 {
            hi *= 4.0;
        }
        (slowest(hi) <= target).then(|| {
            let mut lo = 0.0;
            for _ in 0..80 {
                let mid = 0.5 * (lo + hi);
                if slowest(mid) > target { lo = mid } else { hi = mid }
            }
            hi
        })
    };
    let mut needs: Vec<GyroNeed> = cat
        .blocks
        .iter()
        .filter(|(id, (d, _))| id.type_id == "Gyro" && d.grid_size == Some(gs) && field(d, "ForceMagnitude").is_some_and(|f| f > 0.0))
        .map(|(id, (d, _))| {
            let fm = field(d, "ForceMagnitude").unwrap_or(1.0);
            GyroNeed {
                id: format!("{}/{}", id.type_id, id.subtype_id),
                name: cat.localized_name(d.display_name.as_deref(), &id.subtype_id),
                dlcs: d.dlcs.clone(),
                force_nm: fm,
                total: needed.map(|n| (n / fm).ceil() as usize),
                extra: needed.map(|n| ((n - g).max(0.0) / fm).ceil() as usize),
            }
        })
        .collect();
    needs.sort_by(|a, b| a.force_nm.total_cmp(&b.force_nm));
    if count == 0 {
        notes.push(Note::info("noGyros", String::new()));
    }
    notes.push(Note::assumed("gyroStop", String::new()));
    Some(GyroReport { count, torque_nm: g, power_mw: power, max_speed_rad_s: max_speed, axes, target_180_s: target, needs, notes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drehzeit_symmetrisch() {
        // ohne Bremsgrenze (großes G): Dreieck-Profil, Bremsen exponentiell
        let a = Axis { alpha: 1.0, inertia: 1.0, g: 1.0, mult: 2.0, max_speed: 100.0 };
        let t = a.turn_time(std::f64::consts::PI);
        assert!(t.is_finite() && t > 0.0);
        // mehr Drehmoment → schneller
        let b = Axis { alpha: 4.0, inertia: 1.0, g: 4.0, mult: 2.0, max_speed: 100.0 };
        assert!(b.turn_time(std::f64::consts::PI) < t);
        // Höchstdrehzahl begrenzt: lange Fahrt mit Höchstdrehzahl
        let c = Axis { alpha: 1000.0, inertia: 1.0, g: 1000.0, mult: 2.0, max_speed: 0.1 };
        assert!((c.turn_time(10.0) - 100.0).abs() < 2.0);
    }
}
