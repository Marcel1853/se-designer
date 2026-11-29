//! Prüfwerkzeug: Blaupause laden und Übersicht ausgeben (Grids, Blöcke, unbekannte Blöcke, Masse,
//! Überlappungen, Round-Trip). Aufruf: `cargo run -p se-core --release --example blaupause -- <bp.sbc> [--alle-mods]`

use se_core::blueprint::{view, Blueprint};
use se_core::{catalog, mods, paths};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(file) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("Aufruf: blaupause <bp.sbc> [--alle-mods]");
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
    let bytes = std::fs::read(file).expect("Datei nicht lesbar");
    let bp = Blueprint::parse(&bytes).expect("keine Blaupause");
    let v = view::build_view(&bp, &cat);
    println!("„{}“ von {} · DLCs: {:?}", bp.name, bp.author.as_deref().unwrap_or("?"), bp.dlcs);
    println!("Round-Trip byte-gleich: {}", bp.doc.to_bytes() == bytes);
    println!("Blöcke {} · Masse {:.0} kg · überlappende Zellen {}", v.block_count, v.mass_kg, v.overlapping_cells);
    for (i, g) in v.grids.iter().enumerate() {
        println!("  Grid {i:>2}: {:?} {:>5} Blöcke{} {}", g.grid_size, g.block_count,
            if g.is_static { " statisch" } else { "" }, g.display_name.as_deref().unwrap_or(""));
    }
    // Schwerste Blocktypen (Anzahl × Masse)
    let mut per: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for g in &v.grids {
        for &d in &g.def_index {
            *per.entry(d as usize).or_default() += 1;
        }
    }
    let mut top: Vec<_> = per.iter().map(|(&d, &n)| (v.defs[d].mass_kg.unwrap_or(0.0) * n as f64, n, d)).collect();
    top.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("Schwerste Blocktypen:");
    for (m, n, d) in top.iter().take(8) {
        let def = &v.defs[*d];
        println!("  {:>10.0} kg  {:>5} × {:<40} {}", m, n, def.name.de, def.subtype_id);
    }
    if !v.size_missing.is_empty() {
        println!("Definitionen ohne Größe: {:?}", v.size_missing);
    }
    if !v.unknown.is_empty() {
        println!("Unbekannte Blöcke (Mod nicht geladen?):");
        for u in &v.unknown {
            println!("  {u}");
        }
    }
}
