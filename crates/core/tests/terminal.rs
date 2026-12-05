//! Alle Terminal-Einstellungen (Phase 17): Tabelle, Werte lesen/ändern, fehlende Felder anlegen, Undo.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::Orientation;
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

/// Verbinder aus einer Spiel-Blaupause: Werte lesen, ändern, Undo byte-genau
#[test]
fn verbinder_aus_dem_spiel() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Small Grid 2874") else { return };
    let original = std::fs::read(&p).unwrap();
    let mut bp = Blueprint::parse(&original).unwrap();
    let (g, b) = (0..bp.grids.len())
        .flat_map(|g| (0..bp.grids[g].blocks.len()).map(move |b| (g, b)))
        .find(|&(g, b)| bp.grids[g].blocks[b].xsi_type.ends_with("_ShipConnector"))
        .expect("Verbinder");
    let s = bp.terminal_settings(cat, g, b);
    let fields: Vec<&str> = s.iter().map(|x| x.field.as_str()).collect();
    for f in ["ShowInTerminal", "ThrowOut", "CollectAll", "TradingEnabled", "AutoUnlockTime", "IsParkingEnabled"] {
        assert!(fields.contains(&f), "{f} fehlt: {fields:?}");
    }
    // Basistypen zuerst (wie im Terminal)
    assert!(fields.iter().position(|f| *f == "ShowInTerminal") < fields.iter().position(|f| *f == "ThrowOut"));
    let throw = s.iter().find(|x| x.field == "ThrowOut").unwrap();
    // Felder mit [DefaultValue] lässt das Spiel weg, solange sie auf dem Standard stehen → dann gilt `default`
    assert_eq!(throw.default, Some(0.0));
    assert!(s.iter().find(|x| x.field == "AutoUnlockTime").unwrap().value.is_some(), "Felder ohne DefaultValue stehen immer da");
    // Grenzen aus der Definition
    let unlock = s.iter().find(|x| x.field == "AutoUnlockTime").unwrap();
    assert!(unlock.min.is_some() && unlock.max.is_some(), "Grenzen aus AutoUnlockTime_Min/Max");
    // Beschriftung aus der Lokalisierung (nicht der Schlüssel selbst)
    assert!(!throw.title.de.starts_with("Terminal_"), "Beschriftung: {}", throw.title.de);
    let new = if throw.value.as_deref() == Some("true") { "false" } else { "true" };
    // vorher Standard (aus) → Feld wird angelegt
    bp.set_fields(&[(g, vec![b])], &[("ThrowOut".into(), new.into())]).unwrap();
    assert_eq!(bp.terminal_settings(cat, g, b).iter().find(|x| x.field == "ThrowOut").unwrap().value.as_deref(), Some(new));
    bp.undo();
    assert!(bp.doc.to_bytes() == original, "Undo nicht byte-genau");
    // Felder, die nicht zum Typ gehören, sind nicht änderbar
    assert!(bp.set_fields(&[(g, vec![b])], &[("GyroPower".into(), "0.5".into())]).is_err());
}

/// Neu gesetzter Block: fehlendes Feld wird an der Stelle angelegt, an der das Spiel es speichert
#[test]
fn neues_feld_an_richtiger_stelle() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::new_empty("Term", GridSize::Large, None, None);
    let b = bp.place(cat, &EditRules::default(), 0, &[NewBlock { type_id: "ShipConnector".into(), subtype_id: "Connector".into(), min: [0, 0, 0], orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }]).unwrap().blocks[0];
    let before = bp.doc.to_bytes();
    bp.set_fields(&[(0, vec![b])], &[("TradingEnabled".into(), "true".into()), ("ThrowOut".into(), "true".into())]).unwrap();
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    let (a, c) = (text.find("<ThrowOut>").unwrap(), text.find("<TradingEnabled>").unwrap());
    assert!(a < c, "ThrowOut steht vor TradingEnabled (Reihenfolge des Spiels)");
    assert!(text.find("<ColorMaskHSV").unwrap() < a, "nach den Grundfeldern des Blocks");
    let s = bp.terminal_settings(cat, 0, b);
    assert_eq!(s.iter().find(|x| x.field == "TradingEnabled").unwrap().value.as_deref(), Some("true"));
    bp.undo();
    assert!(bp.doc.to_bytes() == before);
}

fn place(bp: &mut Blueprint, cat: &Catalog, t: &str, s: &str, min: [i32; 3]) -> usize {
    bp.place(cat, &EditRules::default(), 0, &[NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }]).unwrap().blocks[0]
}

/// Umgerechnete Werte: Sensor-Reichweite (Vektor-Bestandteil, Vorzeichen), Timer (s ↔ ms)
#[test]
fn umgerechnete_werte() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::new_empty("Term", GridSize::Large, None, None);
    let sensor = place(&mut bp, cat, "SensorBlock", "LargeBlockSensor", [0, 0, 0]);
    let timer = place(&mut bp, cat, "TimerBlock", "TimerBlockLarge", [3, 0, 0]);
    let before = bp.doc.to_bytes();
    let s = bp.terminal_settings(cat, 0, sensor);
    let left = s.iter().find(|x| x.field == "FieldMin" && x.component.as_deref() == Some("x")).expect("Sensor links");
    assert_eq!(left.value, None);
    assert_eq!(left.default, Some(5.0));
    assert_eq!(left.max, Some(50.0), "MaxRange-Standard 50");
    // Links = −FieldMin.X; fehlender Vektor wird mit dem Standard (−5) für die übrigen Bestandteile angelegt
    bp.set_terminal_value(cat, &[(0, vec![sensor])], "FieldMin", Some("x"), "12").unwrap();
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert!(text.contains(r#"<FieldMin x="-12" y="-5" z="-5" />"#), "{}", &text[text.find("SensorBlock").unwrap()..][..600]);
    let s = bp.terminal_settings(cat, 0, sensor);
    assert_eq!(s.iter().find(|x| x.field == "FieldMin" && x.component.as_deref() == Some("x")).unwrap().value.as_deref(), Some("12"));
    // Rechts = FieldMax.X ohne Vorzeichen
    bp.set_terminal_value(cat, &[(0, vec![sensor])], "FieldMax", Some("x"), "7.5").unwrap();
    assert!(String::from_utf8(bp.doc.to_bytes()).unwrap().contains(r#"<FieldMax x="7.5" y="5" z="5" />"#));
    // Timer: 2,5 s → Delay 2500 ms
    bp.set_terminal_value(cat, &[(0, vec![timer])], "Delay", None, "2.5").unwrap();
    assert!(String::from_utf8(bp.doc.to_bytes()).unwrap().contains("<Delay>2500</Delay>"));
    let t = bp.terminal_settings(cat, 0, timer);
    let d = t.iter().find(|x| x.field == "Delay").unwrap();
    assert_eq!(d.value.as_deref(), Some("2.5"));
    assert_eq!((d.min, d.max), (Some(1.0), Some(3600.0)));
    for _ in 0..3 {
        bp.undo();
    }
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
}

/// Weitere Arten: Kind-Element-Vektor mit Drehschritt (Projektor), Farbe aus drei Feldern (Lampe),
/// Farbattribute 0–255 (Abluft), Winkel mit „leer = unbegrenzt“ (Rotor), Grenzen aus der Definition
#[test]
fn weitere_umrechnungen() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::new_empty("Term", GridSize::Large, None, None);
    let proj = place(&mut bp, cat, "Projector", "LargeProjector", [0, 0, 0]);
    let lamp = place(&mut bp, cat, "ReflectorLight", "LargeBlockFrontLight", [0, 3, 0]);
    let vent = place(&mut bp, cat, "HeatVentBlock", "LargeHeatVentBlock", [0, 6, 0]);
    let rotor = place(&mut bp, cat, "MotorStator", "LargeStator", [0, 9, 0]);
    let before = bp.doc.to_bytes();
    let text = |bp: &Blueprint| String::from_utf8(bp.doc.to_bytes()).unwrap();
    let get = |bp: &Blueprint, b: usize, f: &str, c: Option<&str>| bp.terminal_settings(cat, 0, b).into_iter().find(|x| x.field == f && x.component.as_deref() == c).unwrap_or_else(|| panic!("{f} fehlt"));

    // Projektor: Versatz X = −ProjectionOffset.X, Drehung X = ProjectionRotation.Y × 90°
    bp.set_terminal_value(cat, &[(0, vec![proj])], "ProjectionOffset", Some("X"), "3").unwrap();
    let t = text(&bp);
    let po = &t[t.find("<ProjectionOffset>").expect("Versatz angelegt")..];
    assert!(po.contains("<X>-3</X>") && po.contains("<Y>0</Y>") && po.contains("<Z>0</Z>"), "{}", &po[..120]);
    assert_eq!(get(&bp, proj, "ProjectionOffset", Some("X")).value.as_deref(), Some("3"));
    let rx = get(&bp, proj, "ProjectionRotation", Some("Y"));
    assert_eq!(rx.step, Some(90.0));
    bp.set_terminal_value(cat, &[(0, vec![proj])], "ProjectionRotation", Some("Y"), "90").unwrap();
    let t = text(&bp);
    assert!(t[t.find("<ProjectionRotation>").unwrap()..].contains("<Y>1</Y>"));
    assert_eq!(get(&bp, proj, "ProjectionRotation", Some("Y")).value.as_deref(), Some("90"));

    // Scheinwerfer: Radius-Regler schreibt ReflectorRadius, Grenzen aus <LightReflectorRadius> der Definition
    let rr = get(&bp, lamp, "ReflectorRadius", None);
    assert!(rr.min.is_some() && rr.max.is_some() && rr.default.is_some());
    bp.set_terminal_value(cat, &[(0, vec![lamp])], "ColorRed", None, "#ff8000").unwrap();
    let t = text(&bp);
    assert!(t.contains("<ColorRed>1</ColorRed>") && t.contains("<ColorGreen>0.501961</ColorGreen>") && t.contains("<ColorBlue>0</ColorBlue>"));
    assert_eq!(get(&bp, lamp, "ColorRed", None).value.as_deref(), Some("#ff8000"));

    // Abluft: Farbe als Attribute 0–255, Standard aus der Definition
    assert!(get(&bp, vent, "ColorMinimalPower", Some("rgba")).default_text.is_some());
    bp.set_terminal_value(cat, &[(0, vec![vent])], "ColorMinimalPower", Some("rgba"), "#10ff00").unwrap();
    assert!(text(&bp).contains(r#"<ColorMinimalPower R="16" G="255" B="0" A="255" />"#));

    // Rotor: −45° → −0,785399 rad; leer = Feld weg = unbegrenzt
    bp.set_terminal_value(cat, &[(0, vec![rotor])], "MinAngle", None, "-45").unwrap();
    assert!(text(&bp).contains("<MinAngle>-0.785399</MinAngle>"));
    assert_eq!(get(&bp, rotor, "MinAngle", None).value.as_deref(), Some("-45"));
    assert!(get(&bp, rotor, "MinAngle", None).unlimited);
    bp.set_terminal_value(cat, &[(0, vec![rotor])], "MinAngle", None, "").unwrap();
    assert!(!text(&bp).contains("<MinAngle>"));

    for _ in 0..6 {
        bp.undo();
    }
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
}

/// Wirkbereiche (0.21): Sensor-Quader aus FieldMin/FieldMax, Safe Zone mit Standardradius der Definition
#[test]
fn wirkbereiche() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::new_empty("Bereich", GridSize::Large, None, None);
    let sensor = place(&mut bp, cat, "SensorBlock", "LargeBlockSensor", [0, 0, 0]);
    let a = bp.block_area(cat, 0, sensor).unwrap();
    assert_eq!((a.shape, a.min, a.max, a.stored), ("box", [-5.0; 3], [5.0; 3], false));
    bp.set_terminal_value(cat, &[(0, vec![sensor])], "FieldMin", Some("x"), "12").unwrap();
    let a = bp.block_area(cat, 0, sensor).unwrap();
    assert_eq!((a.min[0], a.stored), (-12.0, true));
    let id = se_core::defs::DefId::new("SafeZoneBlock", "SafeZoneBlock");
    let Some((def, _)) = cat.blocks.get(&id) else { return };
    let want: f64 = def.fields["DefaultSafeZoneRadius"].trim().parse().unwrap();
    let zone = place(&mut bp, cat, "SafeZoneBlock", "SafeZoneBlock", [5, 0, 0]);
    let a = bp.block_area(cat, 0, zone).unwrap();
    assert_eq!((a.shape, a.radius, a.stored), ("sphere", want, false));
}

/// Bohrer (0.21): Abbau-Kugel vor dem Block (vorn = −Z), Radius/Versatz laut Definition
#[test]
fn bohrer_bereich() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::new_empty("Bohrer", GridSize::Large, None, None);
    let d = place(&mut bp, cat, "Drill", "LargeBlockDrill", [0, 0, 0]);
    let (def, _) = &cat.blocks[&se_core::defs::DefId::new("Drill", "LargeBlockDrill")];
    let f = |k: &str| -> f64 { def.fields[k].trim().parse().unwrap() };
    let a = bp.block_area(cat, 0, d).unwrap();
    assert_eq!((a.kind, a.radius, a.center), ("drill", f("CutOutRadius"), [0.0, 0.0, -f("CutOutOffset")]));
    assert_eq!(a.second.unwrap().1, f("SensorRadius"));
    let mult = def.fields.get("DiscardingMultiplier").map_or(3.0, |v| v.trim().parse().unwrap());
    assert_eq!(a.radius_discard, Some(f("CutOutRadius") * mult));
}

/// Safe Zone einstellen (0.21.1): Zone wird im Block angelegt, Radius begrenzt, Form/Größe, Undo byte-genau
#[test]
fn safe_zone_einstellen() {
    let Some(cat) = catalog() else { return };
    let id = se_core::defs::DefId::new("SafeZoneBlock", "SafeZoneBlock");
    let Some((def, _)) = cat.blocks.get(&id) else { return };
    let max: f64 = def.fields["MaxSafeZoneRadius"].trim().parse().unwrap();
    let mut bp = Blueprint::new_empty("Zone", GridSize::Large, None, None);
    let z = place(&mut bp, cat, "SafeZoneBlock", "SafeZoneBlock", [0, 0, 0]);
    let before = bp.doc.to_bytes();
    let ch = |r: Option<f64>, s: Option<&str>, size: Option<[f64; 3]>| se_core::blueprint::edit::SafeZoneChange { radius: r, shape: s.map(str::to_string), size };
    bp.set_safe_zone(cat, &[(0, vec![z])], &ch(Some(250.0), None, None)).unwrap();
    let a = bp.block_area(cat, 0, z).unwrap();
    assert_eq!((a.radius, a.stored, a.shape), (250.0, true, "sphere"));
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert!(text.contains("<TypeId>MySafeZoneComponent</TypeId>") && text.contains("<Radius>250</Radius>"));
    bp.set_safe_zone(cat, &[(0, vec![z])], &ch(Some(99999.0), None, None)).unwrap();
    assert_eq!(bp.block_area(cat, 0, z).unwrap().radius, max, "auf MaxSafeZoneRadius begrenzt");
    bp.set_safe_zone(cat, &[(0, vec![z])], &ch(None, Some("Box"), Some([100.0, 40.0, 60.0]))).unwrap();
    let a = bp.block_area(cat, 0, z).unwrap();
    assert_eq!((a.shape, a.max), ("box", [50.0, 20.0, 30.0]));
    assert_eq!(String::from_utf8(bp.doc.to_bytes()).unwrap().matches("MySafeZoneComponent").count(), 1, "Komponente nur einmal");
    for _ in 0..3 {
        bp.undo();
    }
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
}

/// Weitere Wirkbereiche (Phase 26): Antenne, Erzdetektor, Schwerkraft (Quader und Kugel), Geschützturm
#[test]
fn weitere_wirkbereiche() {
    let Some(cat) = catalog() else { return };
    let f = |t: &str, s: &str, k: &str| -> Option<f64> { cat.blocks.get(&se_core::defs::DefId::new(t, s))?.0.fields.get(k)?.trim().parse().ok() };
    let mut bp = Blueprint::new_empty("Reichweiten", GridSize::Large, None, None);
    // Antenne ohne Wert: MaxBroadcastRadius / 10; mit Wert: gespeichert und begrenzt
    let ant = place(&mut bp, cat, "RadioAntenna", "LargeBlockRadioAntenna", [0, 0, 0]);
    let max = f("RadioAntenna", "LargeBlockRadioAntenna", "MaxBroadcastRadius").unwrap_or(50000.0);
    let a = bp.block_area(cat, 0, ant).unwrap();
    assert_eq!((a.kind, a.shape, a.radius, a.stored), ("antenna", "sphere", max / 10.0, false));
    bp.set_terminal_value(cat, &[(0, vec![ant])], "BroadcastRadius", None, "1234").unwrap();
    assert_eq!(bp.block_area(cat, 0, ant).unwrap().radius, 1234.0);
    // Erzdetektor ohne Wert: volle Reichweite
    let ore = place(&mut bp, cat, "OreDetector", "LargeOreDetector", [3, 0, 0]);
    let a = bp.block_area(cat, 0, ore).unwrap();
    assert_eq!((a.kind, Some(a.radius)), ("oreDetector", f("OreDetector", "LargeOreDetector", "MaximumRange")));
    // Schwerkraft: Quader, Standard 150 je Achse (begrenzt auf die Definition)
    let grav = place(&mut bp, cat, "GravityGenerator", "", [6, 0, 0]);
    let a = bp.block_area(cat, 0, grav).unwrap();
    let hx = 150f64.min(f("GravityGenerator", "", "MaxFieldSize.x").unwrap_or(150.0)) / 2.0;
    assert_eq!((a.kind, a.shape, a.max[0], a.min[0]), ("gravity", "box", hx, -hx));
    let sph = place(&mut bp, cat, "GravityGeneratorSphere", "", [9, 0, 0]);
    assert_eq!(bp.block_area(cat, 0, sph).unwrap().kind, "gravitySphere");
    // Geschützturm: min(MaxRangeMeters, Standard 600)
    let tur = place(&mut bp, cat, "LargeGatlingTurret", "", [12, 0, 0]);
    let a = bp.block_area(cat, 0, tur).unwrap();
    assert_eq!((a.kind, a.radius), ("turret", f("LargeGatlingTurret", "", "MaxRangeMeters").unwrap_or(800.0).min(600.0)));
}

/// Hauptcockpit festlegen (Phase 39): Feld an der Stelle wie im Spiel (nach `SelectedGunId`), beim alten entfernt,
/// Bezug „vorne“ folgt, ein Undo-Schritt byte-genau
#[test]
fn hauptcockpit_festlegen() {
    let cockpit = |fwd: &str, extra: &str| format!(
        "        <MyObjectBuilder_CubeBlock xsi:type=\"MyObjectBuilder_Cockpit\">\n          <SubtypeName>LargeBlockCockpit</SubtypeName>\n          <Min x=\"0\" y=\"0\" z=\"0\" />\n          <BlockOrientation Forward=\"{fwd}\" Up=\"Up\" />\n          <SelectedGunId xsi:nil=\"true\" />\n{extra}          <BuildToolbar />\n        </MyObjectBuilder_CubeBlock>\n");
    let blocks = cockpit("Forward", "") + &cockpit("Backward", "") + &cockpit("Left", "          <IsMainCockpit>true</IsMainCockpit>\n");
    let xml = format!("<?xml version=\"1.0\"?>\n<Definitions xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n  <ShipBlueprints>\n    <ShipBlueprint>\n      <CubeGrids>\n        <CubeGrid>\n          <GridSizeEnum>Large</GridSizeEnum>\n          <CubeBlocks>\n{blocks}          </CubeBlocks>\n        </CubeGrid>\n      </CubeGrids>\n    </ShipBlueprint>\n  </ShipBlueprints>\n</Definitions>\n");
    let mut bp = Blueprint::parse(xml.as_bytes()).unwrap();
    let before = bp.doc.to_bytes();
    assert_eq!(se_core::physics::reference::reference(&bp, None).chosen, Some(2));
    assert_eq!(bp.set_main_cockpit(0, 1).unwrap(), 2, "neues setzen + altes entfernen");
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert_eq!(text.matches("<IsMainCockpit>true</IsMainCockpit>").count(), 1);
    let gun = text.match_indices("<SelectedGunId").nth(1).unwrap().0;
    let main = text.find("<IsMainCockpit>").unwrap();
    let build = text.match_indices("<BuildToolbar").nth(1).unwrap().0;
    assert!(gun < main && main < build, "Stelle wie im Spiel");
    let r = se_core::physics::reference::reference(&bp, None);
    assert_eq!((r.chosen, r.ambiguous), (Some(1), false));
    assert!(r.forward[2] > 0.99, "Blick nach hinten: {:?}", r.forward);
    // keine Änderung, wenn es schon das Hauptcockpit ist; Undo stellt alles wieder her
    assert_eq!(bp.set_main_cockpit(0, 1).unwrap(), 0);
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
    assert!(bp.set_main_cockpit(0, 9).is_err());
}
