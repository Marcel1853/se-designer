//! Physik mit echten Spieldaten: Werte werden aus dem Katalog gelesen, nicht im Test festgeschrieben.

mod common;

use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use se_core::defs::DefId;
use se_core::physics::{self, diameters, thrust, Cargo, FlightInput, Traffic};
use std::path::PathBuf;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

/// Großes Grid: Cockpit (vorn = −Z, oben = +Y) und ein großes H₂-Triebwerk, das nach oben drückt
/// (Forward = Down, Kraft = −Forward = +Y).
const BP: &str = r#"<?xml version="1.0"?>
<Definitions xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <ShipBlueprints><ShipBlueprint xsi:type="MyObjectBuilder_ShipBlueprintDefinition">
    <Id Type="MyObjectBuilder_ShipBlueprintDefinition" Subtype="Test" />
    <CubeGrids><CubeGrid>
      <GridSizeEnum>Large</GridSizeEnum>
      <CubeBlocks>
        <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_Cockpit">
          <SubtypeName>LargeBlockCockpitSeat</SubtypeName>
          <Min x="0" y="5" z="0" />
          <BlockOrientation Forward="Forward" Up="Up" />
          <IsMainCockpit>true</IsMainCockpit>
        </MyObjectBuilder_CubeBlock>
        <MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_Thrust">
          <SubtypeName>LargeBlockLargeHydrogenThrust</SubtypeName>
          <Min x="0" y="0" z="0" />
          <BlockOrientation Forward="Down" Up="Forward" />
        </MyObjectBuilder_CubeBlock>
      </CubeBlocks>
    </CubeGrid></CubeGrids>
  </ShipBlueprint></ShipBlueprints>
</Definitions>"#;

fn input(planet: Option<&str>, diameter: f64, altitude: f64) -> FlightInput {
    FlightInput {
        planet: planet.map(str::to_string),
        diameter_m: diameter,
        altitude_m: altitude,
        cargo: Cargo::None,
        inventory_multiplier: 1.0,
        up: "up".into(),
        ground_friction: 1.0,
        target_180_s: 10.0,
        kind: None,
        exclude_separate: false,
        joints: Vec::new(),
    }
}

#[test]
fn wasserstoff_nach_oben() {
    let Some(cat) = catalog() else { return };
    let bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let mut notes = Vec::new();
    let ship = physics::collect(&bp, cat, &mut notes);
    assert_eq!(ship.thrusters.len(), 1);
    assert_eq!(ship.reference_cockpit.as_deref(), Some("LargeBlockCockpitSeat"));
    let (thr, _) = &cat.blocks[&DefId::new("Thrust", "LargeBlockLargeHydrogenThrust")];
    let t = thr.thrust.as_ref().unwrap();
    let force = t.force_magnitude_n.unwrap();

    let r = physics::analyze(&ship, cat, &input(Some("EarthLike"), 120_000.0, 0.0), notes);
    let up = r.directions.iter().find(|d| d.dir == "up").unwrap();
    assert!((up.thrust_n - force).abs() < 1e-6, "{} ≠ {force}", up.thrust_n);
    assert_eq!(r.directions.iter().find(|d| d.dir == "down").unwrap().thrust_n, 0.0);
    assert_eq!(r.gravity_g, 1.0);
    let twr = up.twr.unwrap();
    assert!((twr - force / (r.mass_kg * 9.81)).abs() < 1e-9);
    assert_eq!(r.traffic, Traffic::Green);
    // Wasserstoff bei Volllast: MaxPower · Verbrauchsfaktor / (Eff · Energiedichte)
    let ed = cat.gas_energy["Hydrogen"];
    let eff = t.fuel.as_ref().and_then(|f| f.efficiency).unwrap_or(1.0);
    let cm = thrust::consumption_multiplier(t, 1.0);
    let want = t.max_power_mw.unwrap() * cm / (eff * ed);
    assert!((r.power.h2_full_lps - want).abs() < 1e-6, "{} ≠ {want}", r.power.h2_full_lps);
    // Schweben: Drossel = Gewicht / Schub
    let thr_hover = r.hover.throttle.unwrap();
    assert!((thr_hover - 1.0 / twr).abs() < 1e-9);
    assert!(r.hover.everywhere, "{:?}", r.hover.ranges);
    println!("TWR {twr:.2}, H₂ voll {:.0} L/s, schwebend {:.0} L/s", r.power.h2_full_lps, r.power.h2_hover_lps.unwrap());
}

#[test]
fn weltraum_ohne_gewicht() {
    let Some(cat) = catalog() else { return };
    let bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let mut notes = Vec::new();
    let ship = physics::collect(&bp, cat, &mut notes);
    let r = physics::analyze(&ship, cat, &input(None, 0.0, 0.0), notes);
    assert_eq!(r.traffic, Traffic::None);
    assert!(r.directions.iter().all(|d| d.twr.is_none()));
    assert!(r.directions.iter().find(|d| d.dir == "up").unwrap().accel_ms2 > 0.0);
}

#[test]
fn spieldaten_fuer_physik() {
    let Some(cat) = catalog() else { return };
    assert!(cat.gas_energy.contains_key("Hydrogen"));
    let large = cat.inventories.get("LargeBlockLargeContainer").copied().unwrap();
    assert!(large > 100.0, "{large} m³");
    let stone = cat.items.iter().find(|i| i.id == DefId::new("Ore", "Stone")).expect("Ore/Stone");
    assert!(stone.mass_kg.is_some() && stone.volume_l.is_some());
    let content = cat.game_data.parent().unwrap();
    let d = diameters::scan(content);
    assert_eq!(d["earthlike"].diameter_m, 120_000.0);
    assert_eq!(d["moon"].diameter_m, 19_000.0);
    println!("Durchmesser: {d:?}");
}

#[test]
fn echte_blaupause() {
    let Some(cat) = catalog() else { return };
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints/Small Grid 2874/bp.sbc");
    let Ok(bp) = Blueprint::load(&p) else { return };
    let mut notes = Vec::new();
    let ship = physics::collect(&bp, cat, &mut notes);
    let mut inp = input(Some("EarthLike"), 120_000.0, 500.0);
    inp.cargo = Cargo::Fill { fraction: 0.5, item: "Ore/Stone".into() };
    let r = physics::analyze(&ship, cat, &inp, notes);
    assert!(r.mass_kg > 0.0);
    for d in &r.directions {
        println!("{:>8}: {:>10.0} N, TWR {:?}", d.dir, d.thrust_n, d.twr);
    }
    println!("Masse {:.0} kg (Fracht {:.0} kg), Schweben {:?}, Notizen {:?}", r.mass_kg, r.cargo_kg, r.hover.max_altitude_m, r.notes);
}

#[test]
fn flamme_trifft_block_dahinter() {
    let Some(cat) = catalog() else { return };
    use se_core::blueprint::edit::{EditRules, NewBlock};
    use se_core::blueprint::orient::Orientation;
    use se_core::defs::GridSize;
    let mut bp = Blueprint::new_empty("Flamme", GridSize::Large, None, None);
    let nb = |t: &str, s: &str, min: [i32; 3]| NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] };
    // Großes Wasserstofftriebwerk (3×3×3), Flamme nach vorn (−Z); Panzerwürfel 2 Zellen davor, einer dahinter
    bp.place(cat, &EditRules::default(), 0, &[nb("Thrust", "LargeBlockLargeHydrogenThrust", [0, 0, 0]), nb("CubeBlock", "LargeBlockArmorBlock", [1, 1, -3]), nb("CubeBlock", "LargeBlockArmorBlock", [1, 1, 5])]).unwrap();
    let hits = se_core::physics::flames::flame_hits(&bp, cat);
    println!("Treffer: {hits:?}");
    assert!(hits.iter().any(|h| h.block == 1), "Block vor der Düse muss getroffen werden");
    assert!(!hits.iter().any(|h| h.block == 2), "Block hinter dem Triebwerk darf nicht getroffen werden");
}

/// Fracht auch im Cockpit (Phase 19): Das Testschiff hat nur Cockpit + Triebwerk; das Cockpit-Inventar zählt.
#[test]
fn fracht_im_cockpit() {
    let Some(cat) = catalog() else { return };
    let bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let mut notes = Vec::new();
    let ship = physics::collect(&bp, cat, &mut notes);
    let inv = se_core::inventory::slots_for(cat, &DefId::new("Cockpit", "LargeBlockCockpitSeat"));
    let v: f64 = inv.iter().filter_map(|s| s.volume_m3).sum();
    assert!(v > 0.0, "Cockpit hat laut Definition ein Inventar");
    assert!((ship.cargo_l - v * 1000.0).abs() < 1e-6, "Frachtvolumen = Cockpit-Inventar");
}

/// Weitere Verbraucher laut Definition (Phase 19): eine Innenlampe zählt mit ihrem `RequiredPowerInput`,
/// das Triebwerk nicht (steht eigens).
#[test]
fn weitere_verbraucher() {
    let Some(cat) = catalog() else { return };
    let bp = BP.replace("</CubeBlocks>", r#"<MyObjectBuilder_CubeBlock xsi:type="MyObjectBuilder_InteriorLight"><SubtypeName>SmallLight</SubtypeName><Min x="3" y="0" z="0" /></MyObjectBuilder_CubeBlock></CubeBlocks>"#);
    let bp = Blueprint::parse(bp.as_bytes()).unwrap();
    let mut notes = Vec::new();
    let ship = physics::collect(&bp, cat, &mut notes);
    let lamp = DefId::new("InteriorLight", "SmallLight");
    let (def, _) = &cat.blocks[&lamp];
    let want: f64 = def.fields["RequiredPowerInput"].trim().parse().unwrap();
    let c = &ship.consumers[&lamp];
    assert_eq!((c.count, c.max_field), (1, "RequiredPowerInput"));
    assert!((c.max_mw - want).abs() < 1e-12);
    assert!(!ship.consumers.keys().any(|k| k.type_id == "Thrust"));
}

/// Probleme-Liste, Abheben und PCU (Phase 23) am Testschiff: Cockpit + Wasserstoff-Triebwerk nach oben
#[test]
fn probleme_abheben_pcu() {
    let Some(cat) = catalog() else { return };
    let bp = Blueprint::parse(BP.as_bytes()).unwrap();
    let mut notes = Vec::new();
    let ship = physics::collect(&bp, cat, &mut notes);
    let r = physics::analyze(&ship, cat, &input(Some("EarthLike"), 120_000.0, 0.0), notes);
    // PCU = Summe laut Definition (Standard 1)
    let pcu: u64 = ["Cockpit/LargeBlockCockpitSeat", "Thrust/LargeBlockLargeHydrogenThrust"].iter().map(|k| {
        let (t, s) = k.split_once('/').unwrap();
        cat.blocks[&DefId::new(t, s)].0.fields.get("PCU").map_or(1, |v| v.trim().parse::<u64>().unwrap())
    }).sum();
    assert_eq!(r.pcu, pcu);
    // Wasserstoff schiebt mit und ohne Luft gleich
    let (v, a) = (r.liftoff_vacuum_g.unwrap(), r.liftoff_air_g.unwrap());
    assert!(v > 0.0 && (v - a).abs() < 1e-9, "{v} {a}");
    let issues = physics::issues::find(&ship, &r, "ship");
    let codes: Vec<&str> = issues.iter().map(|i| i.code).collect();
    assert!(codes.contains(&"noGyros") && codes.contains(&"h2NoTank") && codes.contains(&"noLandingGear"), "{codes:?}");
    assert!(!codes.contains(&"noThrustUp") && !codes.contains(&"noThrusters"));
    // Station: nur Strom wird geprüft
    assert!(physics::issues::find(&ship, &r, "station").iter().all(|i| i.code == "noPower"));
    // Fahrzeug ohne Räder: „keine Räder“, aber keine Flug-Meldungen zu Landefüßen und Gyros
    let rover: Vec<&str> = physics::issues::find(&ship, &r, "rover").iter().map(|i| i.code).collect();
    assert!(rover.contains(&"noWheels") && !rover.contains(&"noLandingGear") && !rover.contains(&"noGyros"), "{rover:?}");
}

/// Phase 33: Formen für die Flammen-Treffer liegen in Blockkoordinaten (Panzerwürfel ±1,25 m, Schräge halb voll)
#[test]
fn flammen_form() {
    let Some(dir) = common::game_data() else { return };
    let cat = se_core::catalog::load(&dir, &[]);
    let bbox = |s: &str| {
        let tris = se_core::physics::flame_mesh::triangles(&cat, &se_core::defs::DefId::new("CubeBlock", s));
        assert!(!tris.is_empty(), "{s}");
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        for t in tris.iter() { for p in t { for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } } }
        (lo, hi)
    };
    let (lo, hi) = bbox("LargeBlockArmorBlock");
    for k in 0..3 { assert!((lo[k] + 1.25).abs() < 0.05 && (hi[k] - 1.25).abs() < 0.05, "{lo:?} {hi:?}"); }
    // Schräge: eine Kugel in der leeren Ecke trifft nicht, an der vollen Seite schon
    let tris = se_core::physics::flame_mesh::triangles(&cat, &se_core::defs::DefId::new("CubeBlock", "LargeBlockArmorSlope"));
    let corners = [-1.0, 1.0];
    let mut hits = 0;
    for x in corners { for y in corners { for z in corners {
        if se_core::physics::flame_mesh::spheres_touch(&tris, &[[x * 1.1, y * 1.1, z * 1.1]], 0.3) { hits += 1; }
    } } }
    assert!((4..8).contains(&hits), "Ecken getroffen: {hits}");
}
