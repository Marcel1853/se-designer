//! Inventare (Phase 15): Regeln je Block, Lesen/Schreiben, Undo, Volumen und Masse.

mod common;

use se_core::catalog::{self, Catalog};
use se_core::defs::DefId;
use se_core::inventory::{slots_for, Allowed};
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

fn id(t: &str, s: &str) -> DefId {
    DefId::new(t, s)
}

fn allows(cat: &Catalog, block: (&str, &str), slot: usize, item: (&str, &str)) -> bool {
    let s = slots_for(cat, &id(block.0, block.1));
    s.get(slot).is_some_and(|x| x.allowed.allows(&id(item.0, item.1)))
}

/// Regeln wie im Spiel: Reaktor Uran, Gas-Generator Eis, Raffinerie Erz/Barren, Geschütz Munition, Fallschirm Stoff
#[test]
fn regeln_je_block() {
    let Some(cat) = catalog() else { return };
    assert!(allows(cat, ("Reactor", "LargeBlockSmallGenerator"), 0, ("Ingot", "Uranium")));
    assert!(!allows(cat, ("Reactor", "LargeBlockSmallGenerator"), 0, ("Ore", "Ice")), "kein Eis im Reaktor");
    assert!(allows(cat, ("OxygenGenerator", ""), 0, ("Ore", "Ice")));
    assert!(!allows(cat, ("OxygenGenerator", ""), 0, ("Ingot", "Uranium")));
    let refinery = slots_for(cat, &id("Refinery", "LargeRefinery"));
    assert_eq!(refinery.iter().map(|s| s.role).collect::<Vec<_>>(), ["input", "output"]);
    assert!(allows(cat, ("Refinery", "LargeRefinery"), 0, ("Ore", "Iron")));
    assert!(allows(cat, ("Refinery", "LargeRefinery"), 1, ("Ingot", "Iron")));
    assert!(!allows(cat, ("Refinery", "LargeRefinery"), 0, ("Component", "SteelPlate")));
    assert!(allows(cat, ("Assembler", "LargeAssembler"), 0, ("Ingot", "Iron")));
    assert!(allows(cat, ("Assembler", "LargeAssembler"), 1, ("Component", "SteelPlate")));
    assert!(allows(cat, ("LargeGatlingTurret", ""), 0, ("AmmoMagazine", "NATO_25x184mm")));
    assert!(!allows(cat, ("LargeGatlingTurret", ""), 0, ("Ore", "Iron")));
    assert!(allows(cat, ("Parachute", "LgParachute"), 0, ("Component", "Canvas")) || slots_for(cat, &id("Parachute", "LgParachute")).is_empty());
    // Frachtcontainer nimmt alles
    let cargo = slots_for(cat, &id("CargoContainer", "LargeBlockSmallContainer"));
    assert_eq!(cargo.len(), 1);
    assert_eq!(cargo[0].allowed, Allowed::Any);
    assert!(cargo[0].volume_m3.is_some_and(|v| v > 0.0));
    // Panzer hat kein Inventar
    assert!(slots_for(cat, &id("CubeBlock", "LargeBlockArmorBlock")).is_empty());
}


use se_core::blueprint::edit::{EditError, EditRules, NewBlock};
use se_core::blueprint::orient::Orientation;
use se_core::blueprint::Blueprint;
use se_core::defs::GridSize;
use std::path::PathBuf;

fn private_bp(name: &str) -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../private/blueprints").join(name).join("bp.sbc");
    p.exists().then_some(p)
}

fn place(bp: &mut Blueprint, cat: &Catalog, t: &str, s: &str, min: [i32; 3]) -> usize {
    bp.place(cat, &EditRules::default(), 0, &[NewBlock { type_id: t.into(), subtype_id: s.into(), min, orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] }]).unwrap().blocks[0]
}

/// Inhalt aus einer vom Spiel gespeicherten Blaupause lesen; ändern, Undo byte-genau, Werkzeuge bleiben unverändert
#[test]
fn echte_blaupause_lesen_und_aendern() {
    let Some(cat) = catalog() else { return };
    let Some(p) = private_bp("Small Grid 2874") else { return };
    let original = std::fs::read(&p).unwrap();
    let mut bp = Blueprint::parse(&original).unwrap();
    // Container mit Erz finden
    let mut hit = None;
    'outer: for g in 0..bp.grids.len() {
        for b in 0..bp.grids[g].blocks.len() {
            let inv = bp.block_inventory(cat, g, b);
            if let Some(it) = inv.first().and_then(|s| s.items.iter().find(|i| i.type_id == "Ore")) {
                hit = Some((g, b, it.subtype_id.clone(), it.amount));
                break 'outer;
            }
        }
    }
    let (g, b, sub, amount) = hit.expect("Block mit Erz");
    let inv = bp.block_inventory(cat, g, b);
    assert!(inv[0].from_file && inv[0].volume_m3.is_some());
    assert!(inv[0].mass_kg > 0.0 && inv[0].used_l > 0.0);
    let ore = DefId::new("Ore", sub.as_str());
    bp.set_inventory_amount(cat, &[(g, b)], 0, &ore, amount / 2.0).unwrap();
    let after = bp.block_inventory(cat, g, b);
    let now = after[0].items.iter().find(|i| i.type_id == "Ore" && i.subtype_id == sub).unwrap().amount;
    assert!((now - amount / 2.0).abs() < 1e-5);
    assert_eq!(after[0].items.len(), inv[0].items.len(), "andere Gegenstände bleiben");
    bp.undo();
    assert!(bp.doc.to_bytes() == original, "Undo nicht byte-genau");
    // Gesamtmasse aller Inventare
    assert!(bp.inventory_mass_kg(cat) > 0.0);
}

/// Neuer Container ohne Inventar im XML: anlegen wie das Spiel; Regeln und Platz
#[test]
fn neu_anlegen_regeln_platz() {
    let Some(cat) = catalog() else { return };
    let mut bp = Blueprint::new_empty("Inv", GridSize::Large, None, None);
    let cargo = place(&mut bp, cat, "CargoContainer", "LargeBlockSmallContainer", [0, 0, 0]);
    let before = bp.doc.to_bytes();
    let iron = DefId::new("Ore", "Iron");
    bp.set_inventory_amount(cat, &[(0, cargo)], 0, &iron, 100.0).unwrap();
    let text = String::from_utf8(bp.doc.to_bytes()).unwrap();
    assert!(text.contains("<TypeId>MyInventoryBase</TypeId>") && text.contains("xsi:type=\"MyObjectBuilder_Ore\"") && text.contains("<Amount>100</Amount>"));
    let re = Blueprint::parse(text.as_bytes()).unwrap();
    let inv = re.block_inventory(cat, 0, cargo);
    assert_eq!(inv[0].items.len(), 1);
    assert!((inv[0].items[0].amount - 100.0).abs() < 1e-9);
    // Volumen und Masse: 100 · (Masse, Volumen von Eisenerz)
    let (m, v) = (inv[0].items[0].mass_kg.unwrap(), inv[0].items[0].volume_l.unwrap());
    assert!((inv[0].mass_kg - 100.0 * m).abs() < 1e-6 && (inv[0].used_l - 100.0 * v).abs() < 1e-6);
    // Zweiter Gegenstand bekommt die nächste ItemId; Menge ändern; auf 0 = entfernen
    bp.set_inventory_amount(cat, &[(0, cargo)], 0, &DefId::new("Component", "SteelPlate"), 10.0).unwrap();
    assert!(String::from_utf8(bp.doc.to_bytes()).unwrap().contains("<ItemId>1</ItemId>"));
    bp.set_inventory_amount(cat, &[(0, cargo)], 0, &iron, 0.0).unwrap();
    assert_eq!(bp.block_inventory(cat, 0, cargo)[0].items.len(), 1);
    // Platz: viel zu viel → abgelehnt
    let cap_l = bp.block_inventory(cat, 0, cargo)[0].volume_m3.unwrap() * 1000.0;
    let r = bp.set_inventory_amount(cat, &[(0, cargo)], 0, &iron, cap_l / v * 2.0);
    assert!(matches!(r, Err(EditError::InventoryFull(_))));
    // Rückgängig bis zum leeren Container
    bp.undo();
    bp.undo();
    bp.undo();
    assert!(bp.doc.to_bytes() == before, "Undo nicht byte-genau");
    // Reaktor: kein Eis, Uran ja
    let reactor = place(&mut bp, cat, "Reactor", "LargeBlockSmallGenerator", [3, 0, 0]);
    assert!(matches!(bp.set_inventory_amount(cat, &[(0, reactor)], 0, &DefId::new("Ore", "Ice"), 1.0), Err(EditError::ItemNotAllowed(_))));
    bp.set_inventory_amount(cat, &[(0, reactor)], 0, &DefId::new("Ingot", "Uranium"), 5.0).unwrap();
    // Assembler: zwei Inventare (Eingang Barren, Ausgang Komponenten)
    let asm = place(&mut bp, cat, "Assembler", "LargeAssembler", [6, 0, 0]);
    bp.set_inventory_amount(cat, &[(0, asm)], 0, &DefId::new("Ingot", "Iron"), 50.0).unwrap();
    bp.set_inventory_amount(cat, &[(0, asm)], 1, &DefId::new("Component", "SteelPlate"), 20.0).unwrap();
    let inv = bp.block_inventory(cat, 0, asm);
    assert_eq!(inv.len(), 2);
    assert_eq!((inv[0].items.len(), inv[1].items.len()), (1, 1));
    assert!(String::from_utf8(bp.doc.to_bytes()).unwrap().contains("MyObjectBuilder_InventoryAggregate"));
}
