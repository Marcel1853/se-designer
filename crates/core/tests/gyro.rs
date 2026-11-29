//! Gyroskope, Trägheit und Schub-Gleichgewicht (Phase 12) gegen Rechnung von Hand.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::{Dir6, Orientation};
use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use se_core::defs::{DefId, GridSize};
use se_core::physics::{self, balance, gyro, inertia};
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn nb(t: &str, s: &str, min: [i32; 3], orientation: Orientation) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation, color_mask: [0.0, -0.8, 0.55] }
}

fn mass(cat: &Catalog, t: &str, s: &str) -> f64 {
    let (d, _) = cat.blocks.get(&DefId::new(t.to_string(), s.to_string())).unwrap();
    cat.block_mass_kg(d).unwrap()
}

/// Vier Panzerblöcke in einer Reihe (x = 0, 1, 3, 4) und ein großer Gyro in der Mitte (x = 2).
fn reihe(cat: &Catalog) -> Blueprint {
    let mut bp = Blueprint::new_empty("Gyro", GridSize::Large, None, None);
    let o = Orientation::default();
    let mut blocks: Vec<NewBlock> = [0, 1, 3, 4].iter().map(|&x| nb("CubeBlock", "LargeBlockArmorBlock", [x, 0, 0], o)).collect();
    blocks.push(nb("Gyro", "LargeBlockGyro", [2, 0, 0], o));
    bp.place(cat, &EditRules::default(), 0, &blocks).unwrap();
    bp
}

#[test]
fn traegheit_von_hand() {
    let Some(cat) = catalog() else { return };
    let bp = reihe(cat);
    let (ma, mg) = (mass(cat, "CubeBlock", "LargeBlockArmorBlock"), mass(cat, "Gyro", "LargeBlockGyro"));
    let p = inertia::mass_props(&bp, cat, 0.0);
    let m = 4.0 * ma + mg;
    assert!((p.mass_kg - m).abs() < 1e-6);
    // Schwerpunkt in der Mitte: x = 2 · 2,5 m
    assert!((p.com[0] - 5.0).abs() < 1e-9 && p.com[1].abs() < 1e-9 && p.com[2].abs() < 1e-9);
    // Mitte des Umrisses: x von −1,25 bis 11,25 m → 5 m
    assert!((p.center[0] - 5.0).abs() < 1e-9 && p.center[1].abs() < 1e-9);
    // Würfel 2,5 m: m · 12,5 / 12 je Block; Steiner m_a · 2,5² · (4 + 1 + 1 + 4) um y und z
    let cube = m * 12.5 / 12.0;
    let steiner = ma * 6.25 * 10.0;
    assert!((p.inertia[0][0] - cube).abs() < 1e-6);
    assert!((p.inertia[1][1] - (cube + steiner)).abs() < 1e-6);
    assert!((p.inertia[2][2] - (cube + steiner)).abs() < 1e-6);
    assert!(p.inertia[0][1].abs() < 1e-9 && p.inertia[0][2].abs() < 1e-9);
}

#[test]
fn drehen_von_hand() {
    let Some(cat) = catalog() else { return };
    let bp = reihe(cat);
    let p = inertia::mass_props(&bp, cat, 0.0);
    let r = gyro::analyze(&bp, cat, &p, [0.0, 0.0, -1.0], [0.0, 1.0, 0.0], 10.0).unwrap();
    assert_eq!(r.count, 1);
    assert!((r.torque_nm - 3.36e7).abs() < 1.0);
    assert!((r.power_mw - 0.01).abs() < 1e-12);
    // α = G / (f · max S) auf allen Achsen, f = max(1, 125000 / max I_ii)
    let i_max = p.inertia[1][1];
    let f = (125_000.0 / i_max).max(1.0);
    let alpha = 3.36e7 / (f * i_max);
    for a in &r.axes {
        assert!((a.accel_rad_s2 - alpha).abs() / alpha < 1e-9, "{}: α {} statt {alpha}", a.axis, a.accel_rad_s2);
        assert!(a.time_90_s < a.time_180_s);
        // Höchst-Drehgeschwindigkeit großer Grids: π rad/s
        assert!((a.time_to_max_s - std::f64::consts::PI / alpha).abs() < 1e-9);
    }
    // Pitch (um x) hat das kleinere Trägheitsmoment, aber das gleiche α – das Drehmoment ist entsprechend kleiner
    let pitch = r.axes.iter().find(|a| a.axis == "pitch").unwrap();
    assert!((pitch.torque_nm - 3.36e7 / f * p.inertia[0][0] / i_max).abs() < 1e-3);
    // Gyro-Bedarf: der große Gyro ist dabei, mit 1 Stück erreicht (dieser Block ist leicht)
    let need = r.needs.iter().find(|n| n.id == "Gyro/LargeBlockGyro").unwrap();
    assert_eq!(need.total, Some(1));
    assert_eq!(need.extra, Some(0));
}

#[test]
fn schiefer_schub() {
    let Some(cat) = catalog() else { return };
    let mut bp = reihe(cat);
    // Ionentriebwerk (klein, 1×1×2) nach hinten ausblasend → Kraft nach vorn; nur auf einer Seite
    let back = Orientation { forward: Dir6::Backward, up: Dir6::Up };
    bp.place(cat, &EditRules::default(), 0, &[nb("Thrust", "LargeBlockSmallThrust", [0, 1, 0], back)]).unwrap();
    let mut notes = Vec::new();
    let ship = physics::collect(&bp, cat, &mut notes);
    let p = inertia::mass_props(&bp, cat, 0.0);
    let axes = [ship.up, physics::vec_cross(ship.forward, ship.up), ship.forward];
    let b = balance::analyze(&ship, p.com, &physics::dir_vectors(&ship), 0.0, false, axes, None);
    let t = &ship.thrusters[0];
    let fwd = b.iter().find(|x| x.force_dir.iter().zip(t.dir).all(|(a, b)| (a - b).abs() < 1e-9)).expect("Richtung des Triebwerks");
    // Drehmoment = r × F, F = 345,6 kN (im Weltraum volle Kraft beim Ionentriebwerk)
    let r = [t.pos[0] - p.com[0], t.pos[1] - p.com[1], t.pos[2] - p.com[2]];
    let fv = t.dir.map(|c| c * 345_600.0);
    let tq = [r[1] * fv[2] - r[2] * fv[1], r[2] * fv[0] - r[0] * fv[2], r[0] * fv[1] - r[1] * fv[0]];
    let total: f64 = tq.iter().map(|v| v * v).sum::<f64>().sqrt();
    let sum: f64 = fwd.torque_nm.iter().map(|v| v * v).sum::<f64>().sqrt();
    assert!((sum - total).abs() < 1e-3, "Drehmoment {sum} statt {total}");
    assert!(total > 1000.0, "einseitiges Triebwerk dreht");
    // Gegenstück auf der anderen Seite → kein Drehmoment mehr um Gieren
    bp.place(cat, &EditRules::default(), 0, &[nb("Thrust", "LargeBlockSmallThrust", [4, 1, 0], back)]).unwrap();
    let ship = physics::collect(&bp, cat, &mut notes);
    let p = inertia::mass_props(&bp, cat, 0.0);
    let b = balance::analyze(&ship, p.com, &physics::dir_vectors(&ship), 0.0, false, axes, Some([1e9; 3]));
    let fwd = b.iter().find(|x| x.force_n > 600_000.0).unwrap();
    assert!(fwd.torque_nm[0] < 1e-6, "symmetrisch: kein Gieren");
    assert_eq!(fwd.gyros_ok, Some(true));
}
