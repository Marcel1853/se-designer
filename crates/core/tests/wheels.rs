//! Räder (Phase 11): Rad-Grid zur Aufhängung anlegen, mitführen, löschen – Lage wie im Spiel.
//! Echte Blaupausen werden nur im Speicher verändert.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::{Dir6, Mat3, Orientation};
use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use se_core::defs::GridSize;
use std::path::PathBuf;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn private_bp(name: &str) -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints").join(name).join("bp.sbc");
    p.exists().then_some(p)
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// Achspunkt und Achse wie in der vom Spiel gespeicherten Blaupause (12 Räder). Kleine Abweichung = Einfedern.
#[test]
fn radlage_wie_vom_spiel_gespeichert() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Statische Blockkonstruktion 8549") else { return };
    let bp = Blueprint::load(&p).unwrap();
    let report = bp.wheel_report(cat);
    assert_eq!(report.len(), 12, "alle Aufhängungen mit Rad");
    for w in &report {
        let sub = &bp.grids[w.grid].blocks[w.block].subtype;
        let dp = dist(w.axle_expected, w.axle_actual);
        let du = dist(w.up_expected, w.up_actual);
        eprintln!("{sub}: Achspunkt {dp:.3} m daneben, Achse {du:.4}");
        assert!(du < 0.01, "{sub}: Achse weicht ab");
        assert!(dp < 0.1, "{sub}: Achspunkt {dp:.3} m daneben");
    }
}

fn suspension(sub: &str, min: [i32; 3], orientation: Orientation) -> NewBlock {
    NewBlock { type_id: "MotorSuspension".into(), subtype_id: sub.into(), min, orientation, color_mask: [0.0, -0.8, 0.55] }
}

fn wheel_subtypes(bp: &Blueprint) -> Vec<String> {
    bp.grids.iter().flat_map(|g| &g.blocks).filter(|b| b.xsi_type.ends_with("_Wheel")).map(|b| b.subtype.clone()).collect()
}

fn assert_wheels_fit(bp: &Blueprint, cat: &Catalog, n: usize) {
    let report = bp.wheel_report(cat);
    assert_eq!(report.len(), n, "Anzahl Räder mit Aufhängung");
    for w in &report {
        assert!(dist(w.axle_expected, w.axle_actual) < 1e-3, "Rad sitzt nicht am Achspunkt");
        assert!(dist(w.up_expected, w.up_actual) < 1e-3, "Radachse falsch");
    }
}

/// Aufhängung setzen → Rad-Grid mit passendem Rad und TopBlockId; Undo/Redo byte-genau.
#[test]
fn rad_entsteht_beim_platzieren() {
    let Some(cat) = catalog() else { return };
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Rover", GridSize::Large, None, None);
    bp.place(cat, &rules, 0, &[NewBlock { type_id: "CubeBlock".into(), subtype_id: "LargeBlockArmorBlock".into(), min: [0, 0, 0], orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }]).unwrap();
    let before = bp.doc.to_bytes();
    let o = Orientation { forward: Dir6::Down, up: Dir6::Left };
    bp.place(cat, &rules, 0, &[suspension("OffroadSuspension3x3", [1, 0, 0], o)]).unwrap();
    assert_eq!(bp.grids.len(), 2, "Rad als eigenes Grid");
    assert_eq!(wheel_subtypes(&bp), ["OffroadRealWheel"]);
    assert_wheels_fit(&bp, cat, 1);
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert!(text.contains("<TopBlockId>"));
    // gültig und wieder lesbar
    let re = Blueprint::parse(text.as_bytes()).unwrap();
    assert_eq!(re.grids.len(), 2);
    assert_wheels_fit(&re, cat, 1);
    // Abgleich ohne Änderung ändert nichts
    bp.sync_wheels(cat);
    assert!(bp.doc.to_bytes() == text.as_bytes());
    // ein Undo-Schritt nimmt Aufhängung und Rad zurück
    let after = bp.doc.to_bytes();
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
    assert_eq!(bp.grids.len(), 1);
    bp.redo();
    assert!(bp.doc.to_bytes() == after, "Redo nicht byte-genau");
    assert_eq!(bp.grids.len(), 2);
}

/// Drehen, Verschieben, Spiegeln (Kopie), Einfügen, Löschen – das Rad folgt.
#[test]
fn rad_folgt_der_aufhaengung() {
    let Some(cat) = catalog() else { return };
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Rover", GridSize::Small, None, None);
    let o = Orientation { forward: Dir6::Up, up: Dir6::Left };
    bp.place(cat, &rules, 0, &[suspension("OffroadSmallSuspension5x5", [0, 0, 0], o)]).unwrap();
    assert_wheels_fit(&bp, cat, 1);
    let wheel_grid_id = |bp: &Blueprint| String::from_utf8(bp.doc.to_bytes()).unwrap().split("<TopBlockId>").nth(1).map(|s| s.split('<').next().unwrap().to_string());
    let top = wheel_grid_id(&bp);
    // Verschieben und Drehen
    bp.move_blocks(cat, 0, &[0], [0, 3, 0]).unwrap();
    assert_wheels_fit(&bp, cat, 1);
    bp.rotate_blocks(cat, 0, &[0], Mat3::rotation(1, 1)).unwrap();
    assert_wheels_fit(&bp, cat, 1);
    assert_eq!(wheel_grid_id(&bp), top, "Rad wird verschoben, nicht neu angelegt");
    assert_eq!(bp.grids.len(), 2);
    // Gespiegelte Kopie: eigene (gespiegelte) Aufhängung mit eigenem Rad
    bp.mirror_blocks(cat, &rules, 0, &[0], 0, -21, true).unwrap();
    assert_eq!(bp.grids.len(), 3);
    assert_wheels_fit(&bp, cat, 2);
    let mut subs = wheel_subtypes(&bp);
    subs.sort();
    assert_eq!(subs, ["OffroadSmallRealWheel5x5", "OffroadSmallRealWheel5x5mirrored"]);
    // Kopieren/Einfügen: Kopie erbt die TopBlockId nicht
    let clip = bp.copy_blocks(cat, 0, &[0]).unwrap();
    bp.paste(cat, &rules, 0, &clip, [20, 0, 0], Mat3::rotation(1, 1)).unwrap();
    assert_eq!(bp.grids.len(), 4);
    assert_wheels_fit(&bp, cat, 3);
    // Beim Einfügen mit N gespiegelt: gespiegelte Aufhängung, passendes eigenes Rad
    let flipped = bp.mirror_clipboard(cat, &clip, 0);
    bp.paste(cat, &rules, 0, &flipped, [-20, 0, 0], Mat3::rotation(1, 1)).unwrap();
    assert_eq!(bp.grids.len(), 5);
    assert_wheels_fit(&bp, cat, 4);
    bp.undo();
    assert_eq!(bp.grids.len(), 4, "Undo nimmt Aufhängung und Rad zusammen zurück");
    // Höhe ändern verschiebt das Rad (wie der App-Befehl: Felder setzen, dann abgleichen)
    bp.set_fields(&[(0, vec![0])], &[("Height".into(), "-0.1".into())]).unwrap();
    bp.sync_wheels(cat);
    assert_wheels_fit(&bp, cat, 3);
    // Löschen nimmt das Rad mit, Undo bringt beides zurück
    let before = bp.doc.to_bytes();
    bp.remove_blocks(cat, &[(0, vec![1])]).unwrap();
    assert_eq!(bp.grids.len(), 3);
    assert_wheels_fit(&bp, cat, 2);
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nach Löschen nicht byte-genau");
    assert_wheels_fit(&bp, cat, 3);
}

/// Vom Spiel gespeicherte (gedrehte, eingefederte) Räder bleiben bei Bearbeitungen unangetastet.
#[test]
fn spielraeder_bleiben_unveraendert() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Statische Blockkonstruktion 8549") else { return };
    let original = std::fs::read(&p).unwrap();
    let mut bp = Blueprint::parse(&original).unwrap();
    bp.sync_wheels(cat);
    assert!(bp.doc.to_bytes() == original, "Abgleich ändert Spiel-Räder");
}

/// Rover, der vor Phase 11 gebaut wurde (Aufhängungen ohne Rad): Räder werden ergänzt, ein Undo-Schritt.
#[test]
fn fehlende_raeder_ergaenzen() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Rover-Test") else { return };
    let original = std::fs::read(&p).unwrap();
    let mut bp = Blueprint::parse(&original).unwrap();
    let suspensions = bp.grids[0].blocks.iter().filter(|b| b.xsi_type.ends_with("_MotorSuspension")).count();
    assert!(suspensions > 0);
    assert_eq!(bp.add_missing_wheels(cat), suspensions);
    assert_wheels_fit(&bp, cat, suspensions);
    assert_eq!(bp.add_missing_wheels(cat), 0, "zweiter Aufruf ändert nichts");
    bp.undo();
    assert!(bp.doc.to_bytes() == original);
}

/// Rover-Physik gegen Rechnung von Hand: vier große Offroad-Aufhängungen 3x3 an einer Panzerplatte.
#[test]
fn rover_physik_von_hand() {
    use se_core::physics::rover;
    let Some(cat) = catalog() else { return };
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Rover", GridSize::Large, None, None);
    let mut blocks = Vec::new();
    for x in 0..5 {
        for z in 0..7 {
            blocks.push(NewBlock { type_id: "CubeBlock".into(), subtype_id: "LargeBlockArmorBlock".into(), min: [x, 1, z], orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] });
        }
    }
    bp.place(cat, &rules, 0, &blocks).unwrap();
    let left = Orientation { forward: Dir6::Down, up: Dir6::Left };
    let right = Orientation { forward: Dir6::Down, up: Dir6::Right };
    bp.place(cat, &rules, 0, &[
        suspension("OffroadSuspension3x3", [-2, 1, 0], left),
        suspension("OffroadSuspension3x3", [-2, 1, 6], left),
        suspension("OffroadSuspension3x3", [5, 1, 0], right),
        suspension("OffroadSuspension3x3", [5, 1, 6], right),
    ]).unwrap();
    assert_wheels_fit(&bp, cat, 4);
    let mass = 50_000.0;
    let r = rover::analyze(&bp, cat, mass, se_core::physics::inertia::mass_props(&bp, cat, 0.0).com, 1.0, 1.0, [0.0, 0.0, -1.0], [0.0, 1.0, 0.0], None).expect("Rover erkannt");
    assert_eq!(r.wheels.len(), 4);
    let sum: f64 = r.wheels.iter().map(|w| w.share).sum();
    assert!((sum - 1.0).abs() < 1e-9, "Lastanteile ergeben 1");
    for w in &r.wheels {
        assert!(w.share > 0.2 && w.share < 0.3, "symmetrischer Rover: etwa ein Viertel je Rad, ist {}", w.share);
        // r = Size.X · 2,5 m / 2 = 3 · 1,25 = 3,75 m; F = 60000 · 0,6 · 60 / 3,75 = 576 kN
        assert!((w.radius_m - 3.75).abs() < 1e-9);
        assert!((w.drive_n - 576_000.0).abs() < 1.0);
        assert!((w.mu - 17.5).abs() < 1e-9);
        assert!((w.grip_n - 17.5 * w.share * mass * 9.81).abs() < 1e-3);
    }
    // Haftung ist hier größer als der Antrieb → Antrieb begrenzt
    assert!((r.drive_n - 4.0 * 576_000.0).abs() < 4.0);
    assert!((r.accel_ms2 - r.drive_n / mass).abs() < 1e-9);
    // Strom: 4 · (0,002 + (1,0 − 0,002) · 0,6) MW
    assert!((r.power_full_mw - 4.0 * (0.002 + 0.998 * 0.6)).abs() < 1e-9);
    assert!((r.power_idle_mw - 0.008).abs() < 1e-9);
    // Tempo: SpeedLimit 180 km/h = 50 m/s < 37,7 · 3,75 m/s
    assert!((r.max_speed_ms - 50.0).abs() < 1e-9);
    assert_eq!(r.speed_reason, "speedLimit");
    // Steigung: Antrieb (2304 kN) übersteigt das Gewicht; steil begrenzt die Haftung μ·W·cos θ = W·sin θ → tan θ = μ
    let expect_dry = 17.5f64.atan().to_degrees();
    assert!((r.max_slope_deg.unwrap() - expect_dry).abs() < 0.1, "trocken {:?} statt {expect_dry}", r.max_slope_deg);
    let ice = rover::analyze(&bp, cat, mass, se_core::physics::inertia::mass_props(&bp, cat, 0.0).com, 1.0, 0.15, [0.0, 0.0, -1.0], [0.0, 1.0, 0.0], None).unwrap();
    // μ = 2,625 auf allen (angetriebenen) Rädern: tan θ = μ → θ ≈ 69,1°
    let expect = 2.625f64.atan().to_degrees();
    assert!((ice.max_slope_deg.unwrap() - expect).abs() < 0.1, "Glatteis {:?} statt {expect}", ice.max_slope_deg);
    // Weltraum: keine Steigung
    let space = rover::analyze(&bp, cat, mass, se_core::physics::inertia::mass_props(&bp, cat, 0.0).com, 0.0, 1.0, [0.0, 0.0, -1.0], [0.0, 1.0, 0.0], None).unwrap();
    assert_eq!(space.max_slope_deg, None);
}

/// Marcels Rover (vor Phase 11 gebaut): nach dem Ergänzen der Räder rechnet die Rover-Physik.
#[test]
fn rover_physik_marcels_rover() {
    use se_core::physics::rover;
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Rover-Test") else { return };
    let mut bp = Blueprint::load(&p).unwrap();
    bp.add_missing_wheels(cat);
    let r = rover::analyze(&bp, cat, 132_500.0, se_core::physics::inertia::mass_props(&bp, cat, 0.0).com, 1.0, 1.0, [0.0, 0.0, -1.0], [0.0, 1.0, 0.0], None).unwrap();
    assert_eq!(r.wheels.len(), 4);
    assert!(r.wheels.iter().all(|w| w.share > 0.0 && w.driven));
    assert!(r.drive_n > 0.0 && r.max_speed_ms > 0.0);
}
