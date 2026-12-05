//! Editor-Tests: Platzieren, Prüfungen, Undo/Redo, Drehen, Spiegeln, Kopieren/Einfügen, Gruppen.
//! Echte Blaupausen werden nur im Speicher oder in Wegwerf-Ordnern verändert.

mod common;

use se_core::blueprint::edit::{EditError, EditRules, NewBlock};
use se_core::blueprint::orient::{Dir6, Mat3, Orientation};
use se_core::blueprint::{save, view, Blueprint};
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
    p.is_file().then_some(p)
}

fn block(t: &str, s: &str, min: [i32; 3]) -> NewBlock {
    NewBlock {
        type_id: t.into(),
        subtype_id: s.into(),
        min,
        orientation: Orientation::default(),
        color_mask: [0.0, -0.8, 0.55],
    }
}

#[test]
fn neue_blaupause_platzieren_und_pruefen() {
    let Some(cat) = catalog() else { return };
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Test", GridSize::Large, Some("tester"), None);
    assert_eq!(bp.empty_grids(), [0]);
    let r = bp
        .place(cat, &rules, 0, &[block("CubeBlock", "LargeBlockArmorBlock", [0, 0, 0]), block("CubeBlock", "LargeBlockArmorBlock", [1, 0, 0])])
        .unwrap();
    assert_eq!(r.blocks, [0, 1]);
    // Triebwerk (groß, 3×3×4 o. ä.) neben die Panzerung, gedreht
    let mut t = block("Thrust", "LargeBlockLargeThrust", [0, 1, 0]);
    t.orientation = Orientation { forward: Dir6::Down, up: Dir6::Forward };
    bp.place(cat, &rules, 0, &[t]).unwrap();
    assert_eq!(bp.grids[0].blocks.len(), 3);
    // Überlappung, falsche Grid-Größe, unbekannter Block
    assert!(matches!(bp.place(cat, &rules, 0, &[block("CubeBlock", "LargeBlockArmorBlock", [0, 0, 0])]), Err(EditError::Overlap(_))));
    assert!(matches!(bp.place(cat, &rules, 0, &[block("CubeBlock", "SmallBlockArmorBlock", [5, 5, 5])]), Err(EditError::GridSize)));
    assert!(matches!(bp.place(cat, &rules, 0, &[block("CubeBlock", "GibtEsNicht", [5, 5, 5])]), Err(EditError::UnknownBlock(_))));
    // DLC-Block ohne DLC
    let dlc_block = cat.blocks.values().find(|(b, _)| b.grid_size == Some(GridSize::Large) && !b.dlcs.is_empty()).unwrap().0.clone();
    let no_dlcs = EditRules { owned_dlcs: Some(vec![]), ..Default::default() };
    let nb = block(&dlc_block.id.type_id, &dlc_block.id.subtype_id, [10, 10, 10]);
    assert!(matches!(bp.place(cat, &no_dlcs, 0, std::slice::from_ref(&nb)), Err(EditError::DlcMissing(_))));
    bp.place(cat, &rules, 0, &[nb]).unwrap();
    assert!(bp.sync_dlcs(cat));
    assert_eq!(bp.dlcs, dlc_block.dlcs);

    // Speichern, neu laden, gleich
    let tmp = common::temp_dir("editor-new");
    let target = tmp.join("local/Test/bp.sbc");
    save::save(&mut bp, &target, &tmp.join("backups")).unwrap();
    let again = Blueprint::load(&target).unwrap();
    assert_eq!(again.block_count(), 4);
    assert_eq!(again.dlcs, dlc_block.dlcs);
    assert_eq!(again.grids[0].blocks[2].orientation, Orientation { forward: Dir6::Down, up: Dir6::Forward });
    assert_eq!(std::fs::read(&target).unwrap(), again.doc.to_bytes());
    // Funktionsblock hat EntityId nach Spielmuster, Panzerung nicht
    let text = String::from_utf8(std::fs::read(&target).unwrap()).unwrap();
    assert_eq!(text.matches("<EntityId>").count(), 1 + 1 + usize::from(dlc_block.id.type_id != "CubeBlock"));
    assert_eq!(view::build_view(&again, cat).overlapping_cells, 0);
    std::fs::remove_dir_all(&tmp).ok();
}

#[test]
fn loeschen_undo_ergibt_originaldatei() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Statische Blockkonstruktion 8549") else { return };
    let original = std::fs::read(&p).unwrap();
    let mut bp = Blueprint::parse(&original).unwrap();
    let n = bp.grids[0].blocks.len();
    bp.remove_blocks(cat, &[(0, vec![0, 3, n - 1])]).unwrap();
    assert_eq!(bp.grids[0].blocks.len(), n - 3);
    let after = bp.doc.to_bytes();
    assert!(bp.can_undo());
    bp.undo();
    assert!(bp.doc.to_bytes() == original, "Undo stellt die Datei nicht exakt wieder her");
    assert_eq!(bp.grids[0].blocks.len(), n);
    bp.redo();
    assert!(bp.doc.to_bytes() == after);
    // Die geänderte Datei ist gültig und wieder lesbar
    let re = Blueprint::parse(&after).unwrap();
    assert_eq!(re.grids[0].blocks.len(), n - 3);
    assert_eq!(view::build_view(&re, cat).overlapping_cells, 0);
}

#[test]
fn drehen_spiegeln_ohne_ueberlappung_und_undo() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Statische Blockkonstruktion 8549") else { return };
    let original = std::fs::read(&p).unwrap();
    let mut bp = Blueprint::parse(&original).unwrap();
    let grid = (0..bp.grids.len()).max_by_key(|&g| bp.grids[g].blocks.len()).unwrap();
    let all: Vec<usize> = (0..bp.grids[grid].blocks.len()).collect();
    // Ganzes Grid drehen: kann nicht mit sich selbst kollidieren
    bp.rotate_blocks(cat, grid, &all, Mat3::rotation(1, 1)).unwrap();
    assert_eq!(view::build_view(&bp, cat).overlapping_cells, 0);
    bp.undo();
    assert!(bp.doc.to_bytes() == original);
    // Ganzes Grid an Ort und Stelle spiegeln (Ebene durch die Mitte)
    let (lo, hi) = bounds(&bp, cat, grid);
    bp.mirror_blocks(cat, &EditRules::default(), grid, &all, 0, lo[0] + hi[0], false).unwrap();
    assert_eq!(view::build_view(&bp, cat).overlapping_cells, 0, "Spiegeln an Ort und Stelle überlappt");
    bp.undo();
    // Gespiegelte Kopie neben das Grid (Ebene hinter der größten X-Zelle)
    let r = bp.mirror_blocks(cat, &EditRules::default(), grid, &all, 0, 2 * hi[0] + 1, true).unwrap();
    assert_eq!(r.blocks.len(), all.len());
    let v = view::build_view(&bp, cat);
    assert_eq!(v.overlapping_cells, 0, "gespiegelte Kopie überlappt");
    println!("gespiegelt: {} Blöcke, genähert: {:?}", r.blocks.len(), r.approximated);
    bp.undo();
    assert!(bp.doc.to_bytes() == original);
}

fn bounds(bp: &Blueprint, cat: &Catalog, grid: usize) -> ([i32; 3], [i32; 3]) {
    let mut lo = [i32::MAX; 3];
    let mut hi = [i32::MIN; 3];
    for b in &bp.grids[grid].blocks {
        let s = b.orientation.rotated_size(cat.blocks.get(&b.def_id()).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]));
        for k in 0..3 {
            lo[k] = lo[k].min(b.min[k]);
            hi[k] = hi[k].max(b.min[k] + s[k] - 1);
        }
    }
    (lo, hi)
}

#[test]
fn kopieren_in_neue_blaupause() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Statische Blockkonstruktion 8549") else { return };
    let src = Blueprint::load(&p).unwrap();
    let grid = (0..src.grids.len()).max_by_key(|&g| src.grids[g].blocks.len()).unwrap();
    let all: Vec<usize> = (0..src.grids[grid].blocks.len()).collect();
    let clip = src.copy_blocks(cat, grid, &all).unwrap();
    let mut dst = Blueprint::new_empty("Kopie", src.grids[grid].grid_size, None, None);
    let r = dst.paste(cat, &EditRules::default(), 0, &clip, [0, 0, 0], Mat3::rotation(1, 1)).unwrap();
    assert_eq!(r.blocks.len(), all.len());
    assert_eq!(view::build_view(&dst, cat).overlapping_cells, 0);
    // Noch einmal an dieselbe Stelle → überlappt
    assert!(matches!(dst.paste(cat, &EditRules::default(), 0, &clip, [0, 0, 0], Mat3::rotation(1, 1)), Err(EditError::Overlap(_))));
    // EntityIds sind eindeutig
    let text = String::from_utf8(dst.doc.to_bytes()).unwrap();
    let ids: Vec<&str> = text.split("<EntityId>").skip(1).map(|s| s.split('<').next().unwrap()).collect();
    let unique: std::collections::HashSet<_> = ids.iter().collect();
    assert_eq!(ids.len(), unique.len());
    // gespeicherte Kopie lesbar
    let re = Blueprint::parse(&dst.doc.to_bytes()).unwrap();
    // dazu je Aufhängung ein neues Rad (Phase 11)
    let suspensions = src.grids[grid].blocks.iter().filter(|b| b.xsi_type.ends_with("_MotorSuspension")).count();
    assert_eq!(re.block_count(), all.len() + suspensions);
}

#[test]
fn gruppen_verweisen_auf_min_und_werden_mitgefuehrt() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Statische Blockkonstruktion 8549") else { return };
    let mut bp = Blueprint::load(&p).unwrap();
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    // Annahme prüfen: jede Gruppenposition ist das Min eines Blocks im selben Grid
    let doc = se_core::xml::lossless::LDoc::parse_bytes(text.as_bytes()).unwrap();
    let grids: Vec<_> = doc.root().unwrap().path(&["ShipBlueprints", "ShipBlueprint", "CubeGrids"]).unwrap().children_named("CubeGrid").collect();
    let mut checked = 0;
    let mut target = None;
    for (gi, g) in grids.iter().enumerate() {
        let Some(groups) = g.child("BlockGroups") else { continue };
        for grp in groups.children_named("MyObjectBuilder_BlockGroup") {
            for v in grp.child("Blocks").unwrap().children_named("Vector3I") {
                let pos: [i32; 3] = ["X", "Y", "Z"].map(|n| doc.child_text(v, n).unwrap().parse().unwrap());
                let idx = bp.grids[gi].blocks.iter().position(|b| {
                    let d = cat.blocks.get(&b.def_id());
                    let size = d.and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]);
                    b.orientation.position_in_grid(b.min, size, d.and_then(|(d, _)| d.center)) == pos
                });
                assert!(idx.is_some(), "Gruppenposition {pos:?} passt zu keiner Blockposition in Grid {gi}");
                target.get_or_insert((gi, idx.unwrap(), pos));
                checked += 1;
            }
        }
    }
    println!("{checked} Gruppenverweise geprüft");
    let (gi, idx, pos) = target.expect("Testdatei hat Gruppen");
    let count = |bp: &Blueprint| String::from_utf8(bp.doc.to_bytes()).unwrap().matches(&format!("<X>{}</X>", pos[0])).count();
    let before = count(&bp);
    bp.remove_blocks(cat, &[(gi, vec![idx])]).unwrap();
    assert!(count(&bp) < before, "Gruppenverweis wurde nicht entfernt");
}

#[test]
fn auswahl_verschieben() {
    let Some(cat) = catalog() else { return };
    let rules = EditRules::default();
    let mut bp = Blueprint::new_empty("Schieben", GridSize::Large, None, None);
    bp.place(cat, &rules, 0, &[block("CubeBlock", "LargeBlockArmorBlock", [0, 0, 0]), block("CubeBlock", "LargeBlockArmorBlock", [1, 0, 0]), block("CubeBlock", "LargeBlockArmorBlock", [5, 0, 0])]).unwrap();
    let before = bp.doc.to_bytes();
    // zwei Blöcke um 2 nach oben
    bp.move_blocks(cat, 0, &[0, 1], [0, 2, 0]).unwrap();
    assert_eq!(bp.grids[0].blocks[0].min, [0, 2, 0]);
    assert_eq!(bp.grids[0].blocks[1].min, [1, 2, 0]);
    // auf belegte Zelle: Fehler, nichts geändert
    let mid = bp.doc.to_bytes();
    assert!(bp.move_blocks(cat, 0, &[2], [-4, 2, 0]).is_err());
    assert_eq!(bp.doc.to_bytes(), mid);
    bp.undo();
    assert_eq!(bp.doc.to_bytes(), before, "Undo ergibt den Stand vor dem Verschieben");
}

/// Innen liegende Panzerwürfel (Phase 19): Bei einem 3×3×3-Würfel aus Panzerblöcken ist nur der mittlere
/// ringsum umschlossen und muss nicht gezeichnet werden.
#[test]
fn innen_liegende_panzerwuerfel() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::new_empty("Würfel", GridSize::Large, None, None);
    let mut list = Vec::new();
    for x in 0..3 {
        for y in 0..3 {
            for z in 0..3 {
                list.push(block("CubeBlock", "LargeBlockArmorBlock", [x, y, z]));
            }
        }
    }
    bp.place(cat, &EditRules::default(), 0, &list).unwrap();
    let v = view::build_view(&bp, cat);
    let g = &v.grids[0];
    assert_eq!(g.enclosed.iter().filter(|&&e| e == 1).count(), 1);
    let i = g.enclosed.iter().position(|&e| e == 1).unwrap();
    assert_eq!(&g.cells[i * 6..i * 6 + 3], &[1, 1, 1]);
}

/// Art der Blaupause (0.23): neue Station ist statisch ohne Undo-Schritt; Umschalten mit Undo
#[test]
fn station_anlegen_und_umschalten() {
    let mut bp = Blueprint::new_empty("Basis", GridSize::Large, None, None);
    bp.init_station();
    assert!(bp.grids[0].is_static);
    assert!(String::from_utf8(bp.doc.to_bytes()).unwrap().contains("<IsStatic>true</IsStatic>"));
    assert!(!bp.history.dirty, "neue Station gilt nicht als geändert");
    bp.set_static(0, false).unwrap();
    assert!(!bp.grids[0].is_static);
    bp.undo();
    assert!(bp.grids[0].is_static);
}

#[test]
fn beschreibung_setzen_undo_und_reihenfolge() {
    let mut bp = Blueprint::new_empty("Test", GridSize::Large, Some("tester"), None);
    assert_eq!(bp.description(), None);
    bp.set_description("Erzschiff & <Bohrer>");
    assert_eq!(bp.description().as_deref(), Some("Erzschiff & <Bohrer>"));
    let xml = String::from_utf8(bp.doc.to_bytes()).unwrap();
    let (d, n) = (xml.find("<Description>").unwrap(), xml.find("<DisplayName>").unwrap());
    assert!(n < d && xml.contains("Erzschiff &amp; &lt;Bohrer&gt;"));
    // neu laden: gleicher Text
    assert_eq!(Blueprint::parse(&bp.doc.to_bytes()).unwrap().description().as_deref(), Some("Erzschiff & <Bohrer>"));
    bp.set_description("Anders");
    assert_eq!(bp.description().as_deref(), Some("Anders"));
    bp.set_description("");
    assert_eq!(bp.description(), None);
    bp.undo();
    assert_eq!(bp.description().as_deref(), Some("Anders"));
    bp.undo();
    bp.undo();
    assert_eq!(bp.description(), None);
    // echte Blaupause mit DLCs: Beschreibung vor dem ersten <DLC>
    if let Some(p) = private_bp("Small Grid 2874") {
        let mut bp = Blueprint::load(&p).unwrap();
        bp.set_description("Test");
        let xml = String::from_utf8(bp.doc.to_bytes()).unwrap();
        assert!(xml.find("<Description>Test</Description>").unwrap() < xml.find("<DLC>").unwrap());
    }
}
