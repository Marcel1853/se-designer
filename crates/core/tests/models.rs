//! Blockmodelle (.mwm) aller Vanilla-Blöcke lesen; Maße gegen die Blockgröße prüfen; Texturen dekodieren.

mod common;

use se_core::catalog::{self, Catalog};
use se_core::defs::DefId;
use se_core::models::{self, texture};
use std::collections::BTreeMap;
use std::sync::OnceLock;

fn catalog() -> Option<&'static Catalog> {
    static CAT: OnceLock<Option<Catalog>> = OnceLock::new();
    CAT.get_or_init(|| common::game_data().map(|d| catalog::load(&d, &[]))).as_ref()
}

#[test]
fn alle_vanilla_modelle() {
    let Some(cat) = catalog() else { return };
    let t = std::time::Instant::now();
    let (mut ok, mut missing, mut too_big) = (0, 0, Vec::new());
    let mut errors = BTreeMap::new();
    for (id, (def, origin)) in &cat.blocks {
        if def.model.is_none() {
            continue;
        }
        let Some((path, _)) = cat.block_model_path(id) else { missing += 1; continue };
        let resolve = |rel: &str| cat.resolve_asset(rel, origin);
        match models::read(&path, &resolve) {
            Ok(m) => {
                ok += 1;
                assert!(!m.positions.is_empty() && !m.parts.is_empty(), "{id:?} leer");
                // Modell liegt um die Blockmitte und passt (mit Spielraum) in die Blockgröße
                if let (Some(size), Some(g)) = (def.size, def.grid_size) {
                    let (lo, hi) = m.bounds();
                    let cell = g.cell_size_m() as f32;
                    let half: Vec<f32> = size.iter().map(|&s| s as f32 * cell / 2.0).collect();
                    let tol = cell * 1.5 + 0.5;
                    if (0..3).any(|k| hi[k] > half.iter().cloned().fold(0.0, f32::max) + tol || lo[k] < -half.iter().cloned().fold(0.0, f32::max) - tol) {
                        too_big.push(format!("{}/{}", id.type_id, id.subtype_id));
                    }
                }
            }
            Err(e) => {
                errors.insert(format!("{}/{}", id.type_id, id.subtype_id), e.to_string());
            }
        }
    }
    println!("{ok} Modelle gelesen, {missing} Dateien fehlen, {} Fehler, {} auffällig groß, {} ms", errors.len(), too_big.len(), t.elapsed().as_millis());
    for (k, e) in errors.iter().take(10) {
        println!("  {k}: {e}");
    }
    println!("  groß: {:?}", too_big.iter().take(10).collect::<Vec<_>>());
    assert!(errors.is_empty(), "{} Modelle nicht lesbar", errors.len());
    assert!(ok > 1000);
}

#[test]
fn panzer_aus_seitenplatten() {
    let Some(cat) = catalog() else { return };
    let (mut ok, mut err) = (0, Vec::new());
    for (id, (d, _)) in &cat.blocks {
        if d.model.is_some() || d.cube.is_none() {
            continue;
        }
        match cat.block_model(id).unwrap() {
            Ok(_) => ok += 1,
            Err(e) => err.push(format!("{}/{}: {e}", id.type_id, id.subtype_id)),
        }
    }
    println!("Panzer: {ok} zusammengesetzt, {} Fehler {:?}", err.len(), err.iter().take(5).collect::<Vec<_>>());
    assert!(err.is_empty());
    // großer Panzerwürfel füllt genau seine Zelle (±1,25 m)
    let m = cat.block_model(&DefId::new("CubeBlock", "LargeBlockArmorBlock")).unwrap().unwrap();
    let (lo, hi) = m.bounds();
    println!("Panzerwürfel: {} Teile, {lo:?} … {hi:?}", m.parts.len());
    for k in 0..3 {
        assert!((hi[k] - 1.25).abs() < 0.05 && (lo[k] + 1.25).abs() < 0.05, "{lo:?} {hi:?}");
    }
}

#[test]
fn raffinerie_und_textur() {
    let Some(cat) = catalog() else { return };
    // Panzerblöcke haben kein eigenes Modell (CubeDefinition mit Seitenplatten) – daher ein Funktionsblock
    assert!(cat.blocks[&DefId::new("CubeBlock", "LargeBlockArmorBlock")].0.model.is_none());
    let id = DefId::new("Refinery", "LargeRefinery");
    let (path, origin) = cat.block_model_path(&id).expect("Modell");
    let m = models::read(&path, &|rel: &str| cat.resolve_asset(rel, &origin)).unwrap();
    let (lo, hi) = m.bounds();
    let size = cat.blocks[&id].0.size.unwrap();
    for k in 0..3 {
        let half = size[k] as f32 * 1.25;
        assert!((hi[k] - half).abs() < 0.2 && (lo[k] + half).abs() < 0.2, "{lo:?} {hi:?} {size:?}");
    }
    let part = &m.parts[0];
    let (cm, add) = texture::part_textures(part);
    let cm = cat.resolve_asset(cm.expect("cm"), &origin).expect("cm-Datei");
    let add = add.and_then(|a| cat.resolve_asset(a, &origin));
    let (w, h, px) = texture::combine(&cm, add.as_deref(), 256).unwrap();
    assert!(w <= 256 && h <= 256 && px.len() == w * h * 4);
    println!("Raffinerie: {} Eckpunkte, {} Teile, Textur {w}×{h}, Lackmaske {}", m.positions.len() / 3, m.parts.len(), add.is_some());
}

/// Vorzeichen des umschlossenen Volumens: > 0 = Dreiecke gegen den Uhrzeigersinn (WebGL-Vorderseite außen)
fn signed_volume(m: &models::Model) -> f64 {
    let p = |i: u32| { let i = i as usize * 3; [m.positions[i] as f64, m.positions[i + 1] as f64, m.positions[i + 2] as f64] };
    let mut v = 0.0;
    for part in &m.parts {
        for t in part.indices.as_chunks::<3>().0 {
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            v += a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
        }
    }
    v / 6.0
}

#[test]
fn drehrichtung_der_dreiecke() {
    let Some(cat) = catalog() else { return };
    let (mut pos, mut neg) = (0, 0);
    for id in [("Thrust", "LargeBlockLargeThrust"), ("Thrust", "LargeBlockSmallHydrogenThrust"), ("ShipConnector", "Connector"), ("Refinery", "LargeRefinery"), ("CargoContainer", "LargeBlockLargeContainer")] {
        let id = DefId::new(id.0, id.1);
        let Some((path, origin)) = cat.block_model_path(&id) else { continue };
        let m = models::read(&path, &|r: &str| cat.resolve_asset(r, &origin)).unwrap();
        let v = signed_volume(&m);
        println!("{:<40} Volumen {:>9.3} m³", id.subtype_id, v);
        if v > 0.0 { pos += 1 } else { neg += 1 }
    }
    // Tür: die beiden Türflügel (Unterteile) gehören dazu
    let id = DefId::new("Door", "");
    if let Some((path, origin)) = cat.block_model_path(&id) {
        let resolve = |r: &str| cat.resolve_asset(r, &origin);
        let with = models::read(&path, &resolve).unwrap();
        println!("Tür: {} Eckpunkte mit Unterteilen", with.positions.len() / 3);
        assert!(with.parts.len() >= 3, "Türflügel fehlen: {} Teile", with.parts.len());
    }
    // Schiebetür: Flügel (Unterteile) an der Vorderseite
    let id = DefId::new("AirtightSlideDoor", "LargeBlockSlideDoor");
    if let Some((path, origin)) = cat.block_model_path(&id) {
        let m = models::read(&path, &|r: &str| cat.resolve_asset(r, &origin)).unwrap();
        println!("Schiebetür: {} Teile, {} Eckpunkte", m.parts.len(), m.positions.len() / 3);
        assert!(m.parts.len() > 2);
    }
    println!("positiv {pos}, negativ {neg}");
    assert_eq!(neg, 0, "Dreiecke müssen nach dem Lesen gegen den Uhrzeigersinn laufen");
}

#[test]
#[ignore]
fn atmo_triebwerk_lage() {
    let Some(cat) = catalog() else { return };
    for st in ["LargeBlockLargeAtmosphericThrust", "LargeBlockLargeThrust", "LargeBlockLargeHydrogenThrust"] {
        let id = DefId::new("Thrust", st);
        let (d, _) = &cat.blocks[&id];
        let m = cat.block_model(&id).unwrap().unwrap();
        let (lo, hi) = m.bounds();
        println!("{st}: Größe {:?} Center {:?} ModelOffset {:?} Modell {lo:?} … {hi:?}", d.size, d.center, d.model_offset);
        if let Some((p, _)) = cat.block_model_path(&id) {
            println!("   Flammen {:?}", models::thrust_flames(&p).unwrap());
            for (n, mm) in models::dummies(&p).unwrap() {
                if n.to_lowercase().contains("flame") || n.to_lowercase().contains("thrust") { println!("   Dummy {n} bei {:?} Skala {:?}", [mm[12], mm[13], mm[14]], [mm[0], mm[5], mm[10]]); }
            }
        }
    }
}

/// LOD-Stufen (Phase 29): Spielmodelle nennen ihre LOD-Dateien; die erste Stufe ist lesbar und hat weniger Dreiecke
#[test]
fn lod_stufen() {
    let Some(dir) = common::game_data() else { return };
    let cat = se_core::catalog::load(&dir, &[]);
    let mut found = 0;
    let mut ids: Vec<_> = cat.blocks.keys().cloned().collect();
    ids.sort_by(|a, b| (&a.type_id, &a.subtype_id).cmp(&(&b.type_id, &b.subtype_id)));
    for id in ids.iter().filter(|i| i.type_id == "Refinery" || i.type_id == "Assembler" || i.type_id == "Reactor") {
        let Some((path, _)) = cat.block_model_path(id) else { continue };
        let lods = se_core::models::lods(&path).unwrap_or_default();
        if lods.is_empty() {
            continue;
        }
        let full = cat.block_model(id).unwrap().expect("LOD0");
        let low = cat.block_model_lod(id, 1).unwrap().expect("LOD1");
        let tri = |m: &se_core::models::Model| m.parts.iter().map(|p| p.indices.len()).sum::<usize>();
        assert!(tri(&low) < tri(&full), "{id:?}: {} !< {}", tri(&low), tri(&full));
        assert!(lods[0].0 > 0.0, "{lods:?}");
        found += 1;
    }
    assert!(found > 0, "kein Modell mit LOD-Stufen gefunden");
}
