//! Rover-Physik (Phase 11 Teil B): Schwerpunkt, Gewicht je Rad, Antrieb, Haftung, Steigung, Beschleunigung,
//! Höchstgeschwindigkeit und Strom der Radaufhängungen. Fundstellen: `docs/analyse/fahrzeuge-quellen.md`.
//!
//! - Antrieb (`MyMotorSuspension.UpdatePropulsion`/`Accelerate`): je Simulationsschritt (60 je Sekunde,
//!   `MyGridWheelSystem` läuft in `BeforeSimulation`) ein Drehimpuls `PropulsionForce · Leistung` am Rad, ab 10 m/s
//!   linear bis auf die Hälfte gedrosselt; Kraft am Boden = Drehmoment ÷ Radradius (Radius = Size.X · halbe
//!   Rastergröße wie im Spielcode).
//! - Haftung (`MyMotorSuspension.PropagateFriction`, `MyWheel.ContactPointCallback`, `MyGridPhysics`): Reibwert
//!   des Rads `35 · (tanh(6 · Reibung − 3) / 2 + 0,5)`, mal Reibung des Bodenmaterials.
//! - Tempo: kein Antrieb über `SpeedLimit`; Rad höchstens 37,7 rad/s (`MaxRotorAngularVelocity`); Welt 100 m/s.
//! - Strom (`ComputeRequiredPowerInput`): Lerp(Leerlauf, RequiredPowerInput, Leistung) je Aufhängung.
//!
//! Annahmen (im UI gekennzeichnet): ebener Boden, alle Federn gleich steif (Lastverteilung linear über die
//! Radpositionen), Schwerpunkt ohne Ladung, Radträgheit und Schlupf nicht simuliert – die Kräfte sind Obergrenzen.

use super::{vec, Note, V3};
use crate::blueprint::{Blueprint, Pose};
use crate::catalog::Catalog;
use crate::defs::BlockDef;
use serde::Serialize;

/// Simulationsschritte je Sekunde (`MyEngineConstants.UPDATE_STEP_SIZE_IN_SECONDS` = 1/60)
const STEPS_PER_S: f64 = 60.0;
/// `MyMotorSuspension.MaxRotorAngularVelocity`
const MAX_WHEEL_RAD_S: f64 = 37.699_111;
/// `LargeShipMaxSpeed`/`SmallShipMaxSpeed` aus Environment.sbc (Standard der Welt)
const WORLD_MAX_SPEED: f64 = 100.0;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelLoad {
    pub grid: usize,
    pub block: usize,
    pub subtype: String,
    /// Anteil am Gewicht (0–1); negativ = Rad hebt ab
    pub share: f64,
    pub load_kg: f64,
    pub driven: bool,
    /// Antriebskraft am Boden bis 10 m/s (N)
    pub drive_n: f64,
    /// Haftgrenze μ · Normalkraft (N)
    pub grip_n: f64,
    pub radius_m: f64,
    pub mu: f64,
    /// Aufstandspunkt (Grid 0, m) – Achspunkt minus Radius nach unten
    pub contact: V3,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoverReport {
    /// Schwerpunkt im Bezugssystem von Grid 0 (m), ohne Ladung
    pub center_of_mass: V3,
    pub wheels: Vec<WheelLoad>,
    /// Summe der übertragbaren Antriebskraft: Anfahren (≤ 10 m/s) und ab 10 m/s (N)
    pub drive_n: f64,
    pub drive_fast_n: f64,
    pub accel_ms2: f64,
    pub accel_fast_ms2: f64,
    /// Steilste Steigung, die der Rover hinauffahren kann (Grad); None ohne Schwerkraft
    pub max_slope_deg: Option<f64>,
    /// Steigung, an der er (gebremst) noch nicht rutscht (Grad)
    pub hold_slope_deg: Option<f64>,
    pub max_speed_ms: f64,
    /// „speedLimit“, „wheelSpin“ oder „world“
    pub speed_reason: String,
    pub power_idle_mw: f64,
    pub power_full_mw: f64,
    pub ground_friction: f64,
    /// Kippen (eigene Geometrie): Schwerpunkthöhe über den Aufstandspunkten, Kippwinkel seitlich und längs
    pub com_height_m: f64,
    pub tip_side_deg: Option<f64>,
    pub tip_long_deg: Option<f64>,
    /// Drehmoment, das zum Aufrichten aus der Kipplage höchstens nötig ist (m·g·√(d² + h²)), und was die Gyros
    /// auf der Roll- bzw. Nickachse schaffen
    pub upright_side_nm: Option<f64>,
    pub upright_long_nm: Option<f64>,
    pub gyro_roll_nm: Option<f64>,
    pub gyro_pitch_nm: Option<f64>,
    pub notes: Vec<Note>,
}

/// Abstand vom Ursprung bis zum Rand des konvexen Polygons in Richtung `d` (None = Ursprung außerhalb)
fn ray_to_hull(hull: &[(f64, f64)], d: (f64, f64)) -> Option<f64> {
    if hull.len() < 3 {
        return None;
    }
    let mut best: Option<f64> = None;
    for i in 0..hull.len() {
        let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
        let e = (b.0 - a.0, b.1 - a.1);
        let den = d.0 * e.1 - d.1 * e.0;
        if den.abs() < 1e-12 {
            continue;
        }
        let t = (a.0 * e.1 - a.1 * e.0) / den;
        let s = (a.0 * d.1 - a.1 * d.0) / den;
        if t >= 0.0 && (-1e-9..=1.0 + 1e-9).contains(&s) {
            best = Some(best.map_or(t, |x: f64| x.min(t)));
        }
    }
    // Ursprung innen? (alle Kreuzprodukte gleiches Vorzeichen)
    let inside = (0..hull.len()).all(|i| {
        let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
        (b.0 - a.0) * (-a.1) - (b.1 - a.1) * (-a.0) >= -1e-9
    });
    if inside { best } else { Some(0.0) }
}

/// Konvexe Hülle (gegen den Uhrzeigersinn, Monotone Chain)
fn hull(mut p: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    p.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6);
    if p.len() < 3 {
        return p;
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut lower: Vec<(f64, f64)> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<(f64, f64)> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

fn field(def: &BlockDef, n: &str) -> Option<f64> {
    def.fields.get(n)?.trim().parse().ok()
}

/// Grid-Achsen in Welt (rechts, oben, vorn) und Umrechnungen wie in `ship.rs`
fn basis(p: &Pose) -> [V3; 3] {
    let f = vec::norm(p.forward);
    let u = vec::norm(p.up);
    [vec::cross(f, u), u, f]
}
fn to_local(b: &[V3; 3], w: V3) -> V3 {
    [vec::dot(w, b[0]), vec::dot(w, b[1]), -vec::dot(w, b[2])]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Reibwert des Rads aus dem Terminalwert 0–1 (`PropagateFriction`)
pub fn wheel_mu(friction: f64) -> f64 {
    35.0 * ((6.0 * friction - 3.0).tanh() / 2.0 + 0.5)
}

/// Lastverteilung auf Federn gleicher Steifigkeit: F_i = a + b·u_i + c·v_i mit ΣF = 1 und Momenten 0 um den
/// Schwerpunkt (u, v = waagerechte Lage relativ zum Schwerpunkt). Liegen alle Räder auf einer Linie, nur längs.
fn load_shares(pts: &[(f64, f64)]) -> Vec<f64> {
    let n = pts.len() as f64;
    if pts.is_empty() {
        return Vec::new();
    }
    let (mu, mv) = pts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
    // zentrierte Koordinaten: ΣF·u = 0 → a·Σu + b·Σuu + c·Σuv = 0 usw.
    let (mut suu, mut svv, mut suv) = (0.0, 0.0, 0.0);
    for p in pts {
        let (du, dv) = (p.0 - mu, p.1 - mv);
        suu += du * du;
        svv += dv * dv;
        suv += du * dv;
    }
    // F_i = 1/n + b·(u_i − ū) + c·(v_i − v̄); Momente um den Schwerpunkt (0, 0): Σ F_i u_i = 0, Σ F_i v_i = 0
    // → ū + b·suu + c·suv = 0, v̄ + b·suv + c·svv = 0
    let det = suu * svv - suv * suv;
    let (b, c) = if det.abs() > 1e-9 * (suu + svv).powi(2).max(1e-12) {
        ((-mu * svv + mv * suv) / det, (-mv * suu + mu * suv) / det)
    } else if suu + svv > 1e-12 {
        // auf einer Linie: nur entlang der Linie verteilen
        let (lu, lv) = if suu >= svv { (1.0, suv / suu) } else { (suv / svv, 1.0) };
        let l = (lu * lu + lv * lv).sqrt();
        let (lu, lv) = (lu / l, lv / l);
        let sll: f64 = pts.iter().map(|p| ((p.0 - mu) * lu + (p.1 - mv) * lv).powi(2)).sum();
        let k = -(mu * lu + mv * lv) / sll;
        (k * lu, k * lv)
    } else {
        (0.0, 0.0)
    };
    pts.iter().map(|p| 1.0 / n + b * (p.0 - mu) + c * (p.1 - mv)).collect()
}

/// Gesamtmasse `mass_kg` (mit Ladung), Schwerpunkt `com` (Grid 0), Schwerkraft in g, Bodenreibung (1 = Standard),
/// `gyro`: wirksames Gyro-Drehmoment auf Roll- und Nickachse.
#[allow(clippy::too_many_arguments)]
pub fn analyze(bp: &Blueprint, cat: &Catalog, mass_kg: f64, com: V3, gravity_g: f64, ground_friction: f64, forward: V3, up: V3, gyro: Option<(f64, f64)>) -> Option<RoverReport> {
    let checks = bp.wheel_report(cat);
    if checks.is_empty() {
        return None;
    }
    let mut notes = vec![Note::assumed("roverModel", String::new())];
    let g0 = bp.grids.first()?;
    let base0 = basis(&g0.pose);
    let world_to0 = |w: V3| to_local(&base0, sub(w, g0.pose.position));
    let f = vec::norm(forward);
    let u = vec::norm(up);
    let right = vec::cross(f, u);
    let gs = g0.grid_size;
    let ground = ground_friction.max(0.0);
    let weight_n = mass_kg * gravity_g * super::planet::G;

    struct W {
        grid: usize,
        block: usize,
        subtype: String,
        pos: (f64, f64),
        contact: V3,
        driven: bool,
        drive: f64,
        radius: f64,
        mu: f64,
        speed_limit: f64,
        idle: f64,
        full: f64,
    }
    let mut ws = Vec::new();
    for c in &checks {
        let block = &bp.grids[c.grid].blocks[c.block];
        let Some((susp, _)) = cat.blocks.get(&block.def_id()) else { continue };
        let Some((wdef, _)) = crate::blueprint::edit::wheel_def(cat, susp).and_then(|w| cat.blocks.get(&w)) else { continue };
        let Some((_, el)) = bp.block_element(c.grid, c.block) else { continue };
        let val = |n: &str| bp.doc.child_text(el, n).and_then(|t| t.trim().parse::<f64>().ok());
        let flag = |n: &str| bp.doc.child_text(el, n).is_none_or(|t| t.trim() != "false");
        // Werte wie `MyMotorSuspension.Init` (Standard aus dem Objekt-Builder, wenn das Feld fehlt)
        let power = val("Power").unwrap_or(0.2).max(val("PowerNew").unwrap_or(0.6)).clamp(0.0, 1.0);
        let friction = match val("FrictionNew") {
            Some(v) => v.clamp(0.0, 1.0),
            None if val("Friction").unwrap_or(2.8) / 4.0 < 0.2 => 0.05,
            None => 0.5,
        };
        let grid_size = susp.grid_size.unwrap_or(gs);
        let radius = f64::from(wdef.size.unwrap_or([1, 1, 1])[0]) * grid_size.cell_size_m() / 2.0;
        let idle = field(susp, "RequiredIdlePowerInput").unwrap_or(0.0);
        let full = field(susp, "RequiredPowerInput").unwrap_or(0.0);
        let p = world_to0(c.axle_actual);
        let contact = sub(p, vec::scale(u, radius));
        let d = sub(contact, com);
        ws.push(W {
            grid: c.grid,
            block: c.block,
            subtype: block.subtype.clone(),
            pos: (vec::dot(d, right), vec::dot(d, f)),
            contact,
            driven: flag("Propulsion") && field(susp, "PropulsionForce").unwrap_or(0.0) > 0.0,
            drive: field(susp, "PropulsionForce").unwrap_or(0.0) * power * STEPS_PER_S / radius.max(1e-3),
            radius,
            mu: wheel_mu(friction) * ground,
            speed_limit: val("SpeedLimit").unwrap_or(180.0).clamp(0.0, 360.0) / 3.6,
            idle,
            full: idle + (full - idle) * power,
        });
    }
    if ws.is_empty() {
        return None;
    }
    let shares = load_shares(&ws.iter().map(|w| w.pos).collect::<Vec<_>>());
    if shares.iter().any(|s| *s < 0.0) {
        notes.push(Note::info("roverTips", String::new()));
    }
    let wheels: Vec<WheelLoad> = ws
        .iter()
        .zip(&shares)
        .map(|(w, s)| WheelLoad {
            grid: w.grid,
            block: w.block,
            subtype: w.subtype.clone(),
            share: *s,
            load_kg: s * mass_kg,
            driven: w.driven,
            drive_n: if w.driven { w.drive } else { 0.0 },
            grip_n: w.mu * s.max(0.0) * weight_n,
            radius_m: w.radius,
            mu: w.mu,
            contact: w.contact,
        })
        .collect();
    // übertragbare Kraft bei Steigung θ (Normalkraft · cos θ)
    let transfer = |cos: f64, fast: bool| -> f64 {
        wheels.iter().filter(|w| w.driven).map(|w| (w.drive_n * if fast { 0.5 } else { 1.0 }).min(w.grip_n * cos)).sum()
    };
    let drive_n = transfer(1.0, false);
    let drive_fast_n = transfer(1.0, true);
    let m = mass_kg.max(1e-6);
    let slope = |pull: &dyn Fn(f64) -> f64| -> Option<f64> {
        if weight_n <= 0.0 {
            return None;
        }
        // größtes θ mit pull(θ) ≥ m g sin θ (Halbierung)
        let ok = |t: f64| pull(t) >= weight_n * t.sin();
        if ok(std::f64::consts::FRAC_PI_2) {
            return Some(90.0);
        }
        let (mut lo, mut hi) = (0.0, std::f64::consts::FRAC_PI_2);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if ok(mid) { lo = mid } else { hi = mid }
        }
        Some(lo.to_degrees())
    };
    let max_slope_deg = slope(&|t: f64| transfer(t.cos(), false));
    // Gebremst halten: alle Räder mit doppeltem Reibwert (`ShouldBrake` → Reibung × 2)
    let hold_slope_deg = slope(&|t: f64| wheels.iter().map(|w| 2.0 * w.grip_n * t.cos()).sum());
    // Tempo
    let mut max_speed = WORLD_MAX_SPEED;
    let mut reason = "world";
    for w in ws.iter().filter(|w| w.driven) {
        if w.speed_limit < max_speed {
            max_speed = w.speed_limit;
            reason = "speedLimit";
        }
        if MAX_WHEEL_RAD_S * w.radius < max_speed {
            max_speed = MAX_WHEEL_RAD_S * w.radius;
            reason = "wheelSpin";
        }
    }
    if !ws.iter().any(|w| w.driven) {
        notes.push(Note::info("roverNoDrive", String::new()));
    }
    if gravity_g <= 0.0 {
        notes.push(Note::info("roverNoGravity", String::new()));
    }
    // Kippen: Schwerpunkthöhe über den Aufstandspunkten, Abstand zur Kippkante seitlich/längs
    let h = ws.iter().map(|w| vec::dot(sub(com, w.contact), u)).sum::<f64>() / ws.len() as f64;
    let poly = hull(ws.iter().map(|w| w.pos).collect());
    let side = [(1.0, 0.0), (-1.0, 0.0)].iter().filter_map(|&d| ray_to_hull(&poly, d)).reduce(f64::min);
    let long = [(0.0, 1.0), (0.0, -1.0)].iter().filter_map(|&d| ray_to_hull(&poly, d)).reduce(f64::min);
    let tip = |d: Option<f64>| d.filter(|_| h > 0.0).map(|d| d.atan2(h).to_degrees());
    let upright = |d: Option<f64>| d.filter(|_| weight_n > 0.0).map(|d| weight_n * (d * d + h * h).sqrt());
    if poly.len() < 3 {
        notes.push(Note::info("roverLine", String::new()));
    }
    Some(RoverReport {
        com_height_m: h,
        tip_side_deg: tip(side),
        tip_long_deg: tip(long),
        upright_side_nm: upright(side),
        upright_long_nm: upright(long),
        gyro_roll_nm: gyro.map(|g| g.0),
        gyro_pitch_nm: gyro.map(|g| g.1),
        center_of_mass: com,
        drive_n,
        drive_fast_n,
        accel_ms2: drive_n / m,
        accel_fast_ms2: drive_fast_n / m,
        max_slope_deg,
        hold_slope_deg,
        max_speed_ms: max_speed,
        speed_reason: reason.into(),
        power_idle_mw: ws.iter().map(|w| w.idle).sum(),
        power_full_mw: ws.iter().map(|w| w.full).sum(),
        ground_friction: ground,
        wheels,
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_gleichmaessig_und_verschoben() {
        // Vier Räder im Rechteck, Schwerpunkt in der Mitte → je 1/4
        let s = load_shares(&[(-1.0, -2.0), (1.0, -2.0), (-1.0, 2.0), (1.0, 2.0)]);
        assert!(s.iter().all(|x| (x - 0.25).abs() < 1e-9));
        // Schwerpunkt 1 m nach vorn (Räder relativ also 1 m nach hinten): vorn mehr Last, Summe 1
        let s = load_shares(&[(-1.0, -3.0), (1.0, -3.0), (-1.0, 1.0), (1.0, 1.0)]);
        assert!((s.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert!((s[2] - 0.375).abs() < 1e-9 && (s[0] - 0.125).abs() < 1e-9);
        // Momente um den Schwerpunkt verschwinden
        let pts = [(-1.0, -3.0), (1.0, -3.0), (-1.0, 1.0), (1.0, 1.0)];
        let mv: f64 = pts.iter().zip(&s).map(|(p, f)| p.1 * f).sum();
        assert!(mv.abs() < 1e-9);
    }

    #[test]
    fn huelle_und_kippkante() {
        let h = hull(vec![(-1.0, -2.0), (1.0, -2.0), (-1.0, 2.0), (1.0, 2.0), (0.0, 0.0)]);
        assert_eq!(h.len(), 4);
        assert!((ray_to_hull(&h, (1.0, 0.0)).unwrap() - 1.0).abs() < 1e-9);
        assert!((ray_to_hull(&h, (0.0, -1.0)).unwrap() - 2.0).abs() < 1e-9);
    }

    #[test]
    fn radreibung() {
        assert!((wheel_mu(0.5) - 17.5).abs() < 1e-9);
        assert!(wheel_mu(1.0) > 34.0 && wheel_mu(0.0) < 1.0);
    }
}
