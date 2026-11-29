//! Tests gegen die echten Spieldateien (werden nicht mitgeliefert, sondern aus der Installation gelesen).
//! Die erwarteten Werte stammen aus den Dateien selbst (siehe docs/analyse/spieldaten.md).

mod common;

use se_core::catalog::{self, Catalog, NameSource};
use se_core::defs::{DefId, GridSize};
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

#[test]
fn laedt_ohne_fehler() {
    let Some(cat) = catalog() else { return };
    assert!(cat.report.errors.is_empty(), "Fehler: {:#?}", cat.report.errors);
    assert!(cat.blocks.len() > 500, "nur {} Blöcke", cat.blocks.len());
    assert!(cat.components.len() > 20);
    assert!(cat.recipes.len() > 50);
    println!(
        "{} Blöcke, {} Komponenten, {} Rezepte, {} Planeten, {} Dateien, {} ms",
        cat.blocks.len(), cat.components.len(), cat.recipes.len(), cat.planets.len(),
        cat.report.files_read, cat.report.millis
    );
}

#[test]
fn kleines_ionentriebwerk() {
    let Some(cat) = catalog() else { return };
    let (b, _) = &cat.blocks[&DefId::new("Thrust", "SmallBlockSmallThrust")];
    assert_eq!(b.grid_size, Some(GridSize::Small));
    assert_eq!(b.size, Some([1, 1, 2]));
    let t = b.thrust.as_ref().unwrap();
    assert_eq!(t.thruster_type.as_deref(), Some("Ion"));
    assert_eq!(t.force_magnitude_n, Some(14400.0));
    assert_eq!(t.min_planetary_influence, Some(0.0));
    assert_eq!(t.max_planetary_influence, Some(1.0));
    assert_eq!(t.effectiveness_at_min_influence, Some(1.0));
    assert_eq!(t.effectiveness_at_max_influence, Some(0.2));
    let totals = b.component_totals();
    let count = |s: &str| totals.iter().find(|c| c.subtype == s).map(|c| c.count);
    assert_eq!(count("SteelPlate"), Some(2));
    assert_eq!(count("Construction"), Some(2));
    assert_eq!(count("LargeTube"), Some(1));
    assert_eq!(count("Thrust"), Some(1));
    assert!(cat.block_mass_kg(b).unwrap() > 0.0);
}

#[test]
fn bauteil_und_rezept() {
    let Some(cat) = catalog() else { return };
    let (c, _) = &cat.components["Construction"];
    assert_eq!(c.mass_kg, Some(8.0));
    assert_eq!(c.volume_l, Some(2.0));
    let (r, _) = &cat.recipes["StoneOreToIngot"];
    assert_eq!(r.inputs.len(), 1);
    assert_eq!(r.inputs[0].amount, 1000.0);
    assert_eq!(r.outputs.len(), 4);
}

#[test]
fn planeten() {
    let Some(cat) = catalog() else { return };
    let (earth, _) = &cat.planets["EarthLike"];
    assert_eq!(earth.surface_gravity_g, Some(1.0));
    assert_eq!(earth.has_atmosphere, Some(true));
    let atm = earth.atmosphere.as_ref().unwrap();
    assert_eq!(atm.density, Some(1.0));
    assert_eq!(atm.limit_altitude, Some(2.0));
    assert_eq!(earth.hill_params, Some((-0.01, 0.12)));
    assert_eq!(earth.gravity_falloff_power, None);
    for p in ["Alien", "Mars", "Moon", "Europa", "Titan", "Pertam", "Triton"] {
        assert!(cat.planets.contains_key(p), "Planet {p} fehlt");
    }
}

#[test]
fn namen_deutsch_und_englisch() {
    let Some(cat) = catalog() else { return };
    let loc = &cat.localization;
    assert_eq!(loc.lookup("DisplayName_Block_SmallThrust", "de"), Some("Ionen-Triebwerk (klein)"));
    assert!(loc.lookup("DisplayName_Block_SmallThrust", "en").is_some());
    let entries = cat.block_entries();
    let unresolved: Vec<_> = entries.iter().filter(|e| e.name.source != NameSource::Localized).map(|e| &e.subtype_id).collect();
    println!("{} von {} Blocknamen ohne Übersetzung: {:?}", unresolved.len(), entries.len(), &unresolved[..unresolved.len().min(15)]);
    // Fast alle Vanilla-Blöcke müssen einen übersetzten Namen haben
    assert!(unresolved.len() * 20 < entries.len());
}

#[test]
fn alle_bloecke_haben_masse() {
    let Some(cat) = catalog() else { return };
    let missing: Vec<_> = cat
        .blocks
        .values()
        .filter(|(b, _)| cat.block_mass_kg(b).is_none())
        .map(|(b, _)| b.id.subtype_id.clone())
        .collect();
    assert!(missing.is_empty(), "ohne Masse: {missing:?}");
}

#[test]
fn welten_und_mod_namen() {
    let detected = se_core::paths::detect();
    let Some(saves) = detected.blueprints.iter().find_map(|b| se_core::saves::saves_dir_for_blueprints(b)) else {
        eprintln!("keine Spielstände gefunden – übersprungen");
        return;
    };
    let worlds = se_core::saves::list_worlds(&saves);
    let names = se_core::saves::mod_names(&worlds);
    println!("{} Welten, {} Mod-Namen; neueste: {:?} mit {} Mods",
        worlds.len(), names.len(), worlds.first().map(|w| &w.name), worlds.first().map_or(0, |w| w.mods.len()));
    assert!(!worlds.is_empty());
}

#[test]
fn dlcs_und_vorschlag() {
    let Some(cat) = catalog() else { return };
    assert!(cat.dlcs.iter().any(|d| d.id == "Contact" && d.app_id == Some(3066290)));
    let dlc_blocks = cat.blocks.values().filter(|(b, _)| !b.dlcs.is_empty()).count();
    let d = se_core::paths::detect();
    let s = se_core::dlc::suggest(&cat.dlcs, &d.libraries, &d.blueprints);
    println!("{} DLCs, {} DLC-Blöcke, Vorschlag: {:?}", cat.dlcs.len(), dlc_blocks, s.keys().collect::<Vec<_>>());
    assert!(dlc_blocks > 500);
}

#[test]
fn kategorien_varianten_und_bilder() {
    let Some(cat) = catalog() else { return };
    assert!(cat.categories.len() > 30, "nur {} Kategorien", cat.categories.len());
    assert!(cat.variant_groups.len() > 100);
    // Bilder aller Vanilla-Blöcke finden und dekodieren
    let mut ok = 0;
    let mut missing = Vec::new();
    for id in cat.blocks.keys() {
        match cat.block_icon_path(id) {
            Some(p) => {
                let img = se_core::icons::decode_dds(&std::fs::read(&p).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
                assert!(img.width > 0 && img.pixels.iter().skip(3).step_by(4).any(|&a| a > 0));
                ok += 1;
            }
            None => missing.push(format!("{}/{}", id.type_id, id.subtype_id)),
        }
    }
    println!("{ok} Blockbilder dekodiert, {} ohne Bild: {:?}", missing.len(), &missing[..missing.len().min(10)]);
    assert!(missing.len() * 50 < cat.blocks.len());
    let g = &cat.variant_groups[0].0;
    assert!(cat.group_icon_path(&g.id).is_some());
}
