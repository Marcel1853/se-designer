//! Luftdichtheit (Phase 8) an selbst gebauten Räumen und echten Blaupausen.

mod common;

use se_core::air;
use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::{Dir6, Orientation};
use se_core::blueprint::Blueprint;
use se_core::catalog::{self, Catalog};
use se_core::defs::{DefId, GridSize};
use std::path::PathBuf;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn nb(t: &str, s: &str, min: [i32; 3], o: Orientation) -> NewBlock {
    NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: o, color_mask: [0.0, -0.8, 0.55] }
}

/// Hohle Kiste 5×5×5 aus Panzerwürfeln; `skip` = Wandzelle, die frei bleibt (für Loch oder Tür).
fn hollow_box(cat: &Catalog, skip: Option<[i32; 3]>) -> Blueprint {
    let mut bp = Blueprint::new_empty("Luft", GridSize::Large, None, None);
    let mut list = Vec::new();
    for x in 0..5 {
        for y in 0..5 {
            for z in 0..5 {
                let wall = [x, y, z].iter().any(|&c| c == 0 || c == 4);
                if wall && Some([x, y, z]) != skip {
                    list.push(nb("CubeBlock", "LargeBlockArmorBlock", [x, y, z], Orientation::default()));
                }
            }
        }
    }
    bp.place(cat, &EditRules::default(), 0, &list).unwrap();
    bp
}

fn vent_cap(cat: &Catalog) -> f64 {
    cat.blocks[&DefId::new("AirVent", "")].0.fields["VentilationCapacityPerSecond"].parse().unwrap()
}

#[test]
fn geschlossene_kiste_ist_ein_raum() {
    let Some(cat) = catalog() else { return };
    let mut bp = hollow_box(cat, None);
    // Belüfter in die Raummitte
    bp.place(cat, &EditRules::default(), 0, &[nb("AirVent", "", [2, 2, 2], Orientation::default())]).unwrap();
    let r = air::analyze(&bp, cat, false);
    let g = &r.grids[0];
    assert_eq!(g.rooms.len(), 1, "{:?}", g.rooms.iter().map(|r| r.cells.len()).collect::<Vec<_>>());
    let room = &g.rooms[0];
    println!("Raum: {} Zellen, {} m³, Belüfter {}, Füllen {:?} s", room.cells.len(), room.volume_m3, room.vents.len(), room.fill_s);
    assert!((26..=27).contains(&room.cells.len()));
    assert_eq!(room.vents.len(), 1, "Belüfter nicht dem Raum zugeordnet: offen {:?}", g.open_vents.iter().map(|v| v.vent.cell).collect::<Vec<_>>());
    let cap = vent_cap(cat);
    assert!((room.fill_s.unwrap() - room.cells.len() as f64 * 2.5f64.powi(3) / cap).abs() < 1e-9);
    assert!(g.open_vents.is_empty());
}

#[test]
fn loch_macht_undicht() {
    let Some(cat) = catalog() else { return };
    let mut bp = hollow_box(cat, Some([2, 4, 2]));
    bp.place(cat, &EditRules::default(), 0, &[nb("AirVent", "", [2, 2, 2], Orientation::default())]).unwrap();
    let r = air::analyze(&bp, cat, false);
    let g = &r.grids[0];
    assert!(g.rooms.is_empty(), "Raum trotz Loch");
    assert_eq!(g.open_vents.len(), 1);
    let leak = g.open_vents[0].leak.expect("Leck");
    println!("Leck bei {:?} Richtung {:?}", leak.0, leak.1);
    assert_eq!(leak.0, [2, 4, 2], "Leck sollte im Loch liegen");
}

#[test]
fn tuer_zu_dicht_tuer_auf_undicht() {
    let Some(cat) = catalog() else { return };
    let mut bp = hollow_box(cat, Some([2, 1, 0]));
    let rules = EditRules::default();
    // Tür in der Vorderwand (z = 0), 1×1×1 groß? Größe aus der Definition
    let door = DefId::new("Door", "");
    let size = cat.blocks[&door].0.size.unwrap();
    println!("Tür: Größe {size:?}");
    if size != [1, 1, 1] {
        return; // Testaufbau nur für 1×1×1
    }
    bp.place(cat, &rules, 0, &[nb("Door", "", [2, 1, 0], Orientation { forward: Dir6::Forward, up: Dir6::Up })]).unwrap();
    bp.place(cat, &rules, 0, &[nb("AirVent", "", [2, 2, 2], Orientation::default())]).unwrap();
    let closed = air::analyze(&bp, cat, false);
    let open = air::analyze(&bp, cat, true);
    println!("Tür zu: {} Räume, Tür auf: {} Räume", closed.grids[0].rooms.len(), open.grids[0].rooms.len());
    assert_eq!(closed.grids[0].rooms.len(), 1);
    assert_eq!(closed.grids[0].rooms[0].doors.len(), 1);
    assert!(open.grids[0].rooms.is_empty());
}

#[test]
fn echte_blaupausen() {
    let Some(cat) = catalog() else { return };
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints");
    for name in ["Small Grid 2874", "Statische Blockkonstruktion 8549", "workshop-2923012732 Theta Outpost"] {
        let Ok(bp) = Blueprint::load(&dir.join(name).join("bp.sbc")) else { continue };
        let t = std::time::Instant::now();
        let r = air::analyze(&bp, cat, false);
        let rooms: usize = r.grids.iter().map(|g| g.rooms.len()).sum();
        let vents: usize = r.grids.iter().map(|g| g.rooms.iter().map(|x| x.vents.len()).sum::<usize>()).sum();
        let open: usize = r.grids.iter().map(|g| g.open_vents.len()).sum();
        println!("{name}: {rooms} Räume, {vents} Belüfter in Räumen, {open} undicht, {} ms", t.elapsed().as_millis());
    }
}

#[test]
#[ignore]
fn leck_untersuchen() {
    let Some(cat) = catalog() else { return };
    let p = std::env::var("SE_LECK_BP").unwrap_or_else(|_| "../../private/blueprints/workshop-2923012732 Theta Outpost/bp.sbc".into());
    let bp = Blueprint::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(p)).unwrap();
    let r = air::analyze(&bp, cat, false);
    for g in &r.grids {
        for v in &g.open_vents {
            let grid = &bp.grids[g.grid];
            println!("Grid {} Belüfter {} Zelle {:?} Leck {:?} Weglänge {}", g.grid, grid.blocks[v.vent.block].subtype, v.vent.cell, v.leak, v.path.len());
            if let Some((c, d)) = v.leak {
                for (i, b) in grid.blocks.iter().enumerate() {
                    let near = (0..3).all(|k| (b.min[k] - c[k]).abs() <= 1);
                    if near { println!("   Block {i} {}/{} min {:?} {:?}", b.def_id().type_id, b.subtype, b.min, b.orientation); }
                }
                println!("   Richtung {d:?}");
            }
        }
    }
}

#[test]
#[ignore]
fn alle_workshop_blaupausen() {
    let Some(cat) = catalog() else { return };
    let d = se_core::paths::detect();
    let (mut with_rooms, mut total, mut vents_ok, mut vents_open) = (0, 0, 0, 0);
    for w in &d.workshop {
        for e in se_core::blueprint::list::list_workshop(w) {
            let Ok(bp) = Blueprint::load(&e.path) else { continue };
            let r = air::analyze(&bp, cat, false);
            let rooms: usize = r.grids.iter().map(|g| g.rooms.len()).sum();
            let ok: usize = r.grids.iter().map(|g| g.rooms.iter().map(|x| x.vents.len()).sum::<usize>()).sum();
            let open: usize = r.grids.iter().map(|g| g.open_vents.len()).sum();
            total += 1;
            if rooms > 0 { with_rooms += 1; }
            vents_ok += ok;
            vents_open += open;
            println!("{:<45} Räume {rooms:>3}  Belüfter dicht {ok:>2} undicht {open:>2}", e.name.chars().take(45).collect::<String>());
        }
    }
    println!("{total} Blaupausen, {with_rooms} mit Räumen; Belüfter dicht {vents_ok}, undicht {vents_open}");
}

/// Sauerstofftanks je Grid (Phase 19): Anzahl und Inhalt laut `Capacity` der Definition
#[test]
fn sauerstofftanks() {
    let Some(cat) = catalog() else { return };
    let mut bp = hollow_box(cat, None);
    let id = DefId::new("OxygenTank", "");
    let Some((def, _)) = cat.blocks.get(&id) else { return };
    let cap: f64 = def.fields["Capacity"].trim().parse().unwrap();
    bp.place(cat, &EditRules::default(), 0, &[nb("OxygenTank", "", [6, 0, 0], Orientation::default())]).unwrap();
    let r = air::analyze(&bp, cat, false);
    let t = &r.grids[0].oxygen_tanks;
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].count, 1);
    assert!((t[0].capacity_l - cap).abs() < 1e-9);
}
