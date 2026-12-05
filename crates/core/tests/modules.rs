//! Bausteine (Phase 24): Speichern, Liste, Laden, Andockpunkte, Löschen – in einem Wegwerf-Ordner.

mod common;

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::{Mat3, Orientation};
use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use se_core::defs::GridSize;
use se_core::modules::{self, Dock};
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn block(t: &str, s: &str, min: [i32; 3]) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }
}

#[test]
fn baustein_speichern_laden_andocken() {
    let Some(cat) = catalog() else { return };
    let dir = std::env::temp_dir().join(format!("se-bausteine-{}", std::process::id()));
    let backups = dir.join("_backups");
    let rules = EditRules::default();
    // Reihe aus 3 Panzerblöcken bei x = 5..7, rechts ein Förderblock
    let mut bp = Blueprint::new_empty("Schiff", GridSize::Large, None, None);
    let blocks: Vec<NewBlock> = (5..8).map(|x| block("CubeBlock", "LargeBlockArmorBlock", [x, 2, 0])).chain([block("Conveyor", "LargeBlockConveyor", [8, 2, 0])]).collect();
    bp.place(cat, &rules, 0, &blocks).unwrap();
    let e = modules::save_module(&bp, cat, 0, &[0, 1, 2, 3], &dir, "Röhre", "hull", (None, None), &backups).unwrap();
    assert_eq!((e.blocks, e.size, e.docks), (4, [4, 1, 1], 6));
    // Werte: Masse und PCU aus den Definitionen, Komponenten mit Stahlplatten
    assert!(e.mass_kg > 0.0 && e.pcu >= 4);
    assert!(e.components.iter().any(|c| c.id == "Component/SteelPlate" && c.amount > 0.0));
    assert!(dir.join("Röhre/bp.sbc").is_file() && dir.join("Röhre/baustein.json").is_file());
    assert!(matches!(modules::save_module(&bp, cat, 0, &[0], &dir, "Röhre", "hull", (None, None), &backups), Err(modules::ModuleError::Exists(_))));
    // Andockpunkt rechts (+X) liegt auf dem Förderblock (Vorzug), links am Rand
    let folder = dir.join("Röhre");
    let (clip, docks) = modules::load(&folder, cat).unwrap();
    assert_eq!(clip.items.len(), 4);
    assert!(docks.contains(&Dock { cell: [3, 0, 0], dir: [1, 0, 0] }));
    assert!(docks.contains(&Dock { cell: [0, 0, 0], dir: [-1, 0, 0] }));
    // oben: Förderblock bevorzugt, obwohl die Mitte bei x = 1/2 liegt
    assert!(docks.contains(&Dock { cell: [3, 0, 0], dir: [0, 1, 0] }));
    // Liste
    let l = modules::list(&dir, cat);
    assert_eq!(l.len(), 1);
    assert_eq!((l[0].name.as_str(), l[0].kind.as_str()), ("Röhre", "hull"));
    // Andockpunkt entfernen und wieder setzen, neu erkennen
    let d = Dock { cell: [0, 0, 0], dir: [-1, 0, 0] };
    assert_eq!(modules::toggle_dock(&folder, d).unwrap().len(), 5);
    assert_eq!(modules::toggle_dock(&folder, d).unwrap().len(), 6);
    assert!(modules::toggle_dock(&folder, Dock { cell: [0, 0, 0], dir: [1, 1, 0] }).is_err());
    modules::toggle_dock(&folder, d).unwrap();
    assert_eq!(modules::redetect(&folder, cat).unwrap().len(), 6);
    modules::set_kind(&folder, "cargo").unwrap();
    assert_eq!(modules::list(&dir, cat)[0].kind, "cargo");
    // Baustein in ein anderes Schiff einfügen (gedreht)
    let mut ship = Blueprint::new_empty("Ziel", GridSize::Large, None, None);
    ship.paste(cat, &EditRules::default(), 0, &clip, [0, 0, 0], Mat3::rotation(1, 1)).unwrap();
    assert_eq!(ship.grids[0].blocks.len(), 4);
    // Löschen nur echter Bausteine
    assert!(modules::delete(&dir, "../x").is_err());
    assert!(modules::delete(&dir, "_backups").is_err());
    modules::delete(&dir, "Röhre").unwrap();
    assert!(modules::list(&dir, cat).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}
