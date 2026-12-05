//! Prüfwerkzeug: Physik einer Blaupause ausgeben (Triebwerke je Richtung, TWR, Schweben, Strom, H₂).
//! Aufruf: `cargo run -p se-core --release --example physik -- <bp.sbc> [Planet] [Durchmesser_m] [Höhe_m] [--alle-mods]`

use se_core::blueprint::Blueprint;
use se_core::physics::{self, Cargo, FlightInput};
use se_core::{catalog, mods, paths};
use std::collections::BTreeMap;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pos: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let Some(file) = pos.first() else {
        eprintln!("Aufruf: physik <bp.sbc> [Planet] [Durchmesser_m] [Höhe_m] [--alle-mods]");
        std::process::exit(2);
    };
    let detected = paths::detect();
    let game = std::env::var_os("SE_GAME_DIR").map(Into::into).or(detected.game_data.clone()).expect("Spielordner fehlt");
    let chosen: Vec<_> = if args.iter().any(|a| a == "--alle-mods") {
        detected.workshop.iter().flat_map(|w| mods::list_mods(w)).collect()
    } else {
        Vec::new()
    };
    let cat = catalog::load(&game, &chosen);
    let mut bp = Blueprint::load(std::path::Path::new(file.as_str())).expect("keine Blaupause");
    // fehlende Räder nur im Speicher ergänzen (wie beim Öffnen in der App)
    let added = bp.add_missing_wheels(&cat);
    if added > 0 {
        println!("{added} fehlende Räder ergänzt (nur im Speicher)");
    }
    let mut notes = Vec::new();
    let ship = physics::collect(&bp, &cat, &mut notes);
    println!("Bezug: {:?} vorn {:?} oben {:?}", ship.reference_cockpit, ship.forward, ship.up);
    let mut dirs: BTreeMap<String, usize> = BTreeMap::new();
    for t in &ship.thrusters {
        let d = t.dir.map(|c| (c * 100.0).round() / 100.0);
        *dirs.entry(format!("{} Kraft {:?}", t.kind, d)).or_default() += 1;
    }
    for (k, n) in dirs {
        println!("  {n:>3} × {k}");
    }
    let input = FlightInput {
        planet: pos.get(1).map(|s| s.to_string()),
        diameter_m: pos.get(2).and_then(|s| s.parse().ok()).unwrap_or(120_000.0),
        altitude_m: pos.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.0),
        cargo: Cargo::None,
        inventory_multiplier: 1.0,
        up: "up".into(),
        ground_friction: 1.0,
        target_180_s: 10.0,
        kind: None,
        exclude_separate: false,
        joints: Vec::new(),
    };
    let (fwd, up) = (ship.forward, ship.up);
    let r = physics::analyze(&ship, &cat, &input, notes);
    let props = physics::inertia::mass_props(&bp, &cat, r.cargo_kg);
    println!("Schwerpunkt {:?} · Trägheit (Diagonale) {:?} kg·m²", props.com.map(|v| (v * 100.0).round() / 100.0), [0, 1, 2].map(|i| props.inertia[i][i].round()));
    if let Some(gy) = physics::gyro::analyze(&bp, &cat, &props, fwd, up, 10.0) {
        println!("Gyros: {} · {:.0} kN·m · {:.3} MW", gy.count, gy.torque_nm / 1000.0, gy.power_mw);
        for a in &gy.axes {
            println!("  {}: I {:.0} · M {:.0} kN·m · α {:.3} rad/s² · 90° {:.1} s · 180° {:.1} s · bis max {:.1} s · stoppen {:.1} s", a.axis, a.inertia, a.torque_nm / 1000.0, a.accel_rad_s2, a.time_90_s, a.time_180_s, a.time_to_max_s, a.stop_from_max_s);
        }
        for n in &gy.needs {
            println!("  180° in 10 s: {} × {} (zusätzlich {:?})", n.total.map_or("–".into(), |v| v.to_string()), n.id, n.extra);
        }
    }
    if let Some(rv) = physics::rover::analyze(&bp, &cat, r.mass_kg, props.com, r.gravity_g, 1.0, fwd, up, None) {
        println!("Rover: Schwerpunkt {:?}", rv.center_of_mass.map(|v| (v * 100.0).round() / 100.0));
        for w in &rv.wheels {
            println!("  {} Last {:.0} kg ({:.0} %), Antrieb {:.0} kN, Haftung {:.0} kN, r {:.2} m", w.subtype, w.load_kg, w.share * 100.0, w.drive_n / 1000.0, w.grip_n / 1000.0, w.radius_m);
        }
        println!("  Antrieb {:.0} kN (ab 10 m/s {:.0} kN) · a {:.1} m/s² · Steigung {:?}° · halten {:?}° · max {:.1} m/s ({})", rv.drive_n / 1000.0, rv.drive_fast_n / 1000.0, rv.accel_ms2, rv.max_slope_deg.map(|v| v.round()), rv.hold_slope_deg.map(|v| v.round()), rv.max_speed_ms, rv.speed_reason);
        println!("  Strom Leerlauf {:.3} MW, Volllast {:.3} MW", rv.power_idle_mw, rv.power_full_mw);
        println!("  Schwerpunkt {:.2} m hoch · kippt seitlich bei {:?}° · längs bei {:?}°", rv.com_height_m, rv.tip_side_deg.map(|v| v.round()), rv.tip_long_deg.map(|v| v.round()));
    }
    println!("Masse {:.0} kg · g {:.3} · ρ {:.3}", r.mass_kg, r.gravity_g, r.air_density);
    for d in &r.directions {
        println!("  {:>8}: {:>12.0} N  TWR {:?}", d.dir, d.thrust_n, d.twr.map(|x| (x * 100.0).round() / 100.0));
    }
    println!("Schweben: {:?}", r.hover);
    println!("Strom: {:?}", r.power);
    for n in &r.notes {
        println!("  {} {}: {}", if n.assumed { "Annahme" } else { "Hinweis" }, n.key, n.value);
    }
}
