//! Prüfwerkzeug: Bauanleitung einer Blaupause ohne UI – Ebenen, Inseln, Stückliste (Komponenten, Barren, Erz).
//! Aufruf: `cargo run -p se-core --release --example anleitung -- <bp.sbc> [--achse X|Y|Z] [--effizienz 3] [--alle-mods]`

use se_core::blueprint::Blueprint;
use se_core::guide::{self, BomInput};
use se_core::{catalog, mods, paths};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let Some(file) = args.iter().find(|a| a.ends_with(".sbc")) else {
        eprintln!("Aufruf: anleitung <bp.sbc> [--achse X|Y|Z] [--effizienz 3] [--alle-mods]");
        std::process::exit(2);
    };
    let axis = match opt("--achse").as_deref() {
        Some("X" | "x") => 0,
        Some("Z" | "z") => 2,
        _ => 1,
    };
    let detected = paths::detect();
    let game = std::env::var_os("SE_GAME_DIR").map(Into::into).or(detected.game_data.clone()).expect("Spielordner fehlt");
    let chosen: Vec<_> = if args.iter().any(|a| a == "--alle-mods") {
        detected.workshop.iter().flat_map(|w| mods::list_mods(w)).collect()
    } else {
        Vec::new()
    };
    let cat = catalog::load(&game, &chosen);
    let bp = Blueprint::load(std::path::Path::new(file)).expect("keine Blaupause");
    println!("„{}“ · {} Grids", bp.name, bp.grids.len());
    for (gi, g) in bp.grids.iter().enumerate() {
        let layers = guide::layers(g, &cat, axis, false);
        let steps = guide::build_order(g, &cat);
        let islands = steps.iter().map(|s| s.island).max().map_or(0, |m| m + 1);
        let sizes: Vec<usize> = layers.iter().map(|l| l.blocks.len()).collect();
        println!("  Grid {gi}: {} Blöcke, {} Ebenen {:?}, {} Inseln", g.blocks.len(), layers.len(), sizes, islands);
    }
    let input = BomInput { assembler_efficiency: opt("--effizienz").and_then(|v| v.parse().ok()).unwrap_or(3.0), ..Default::default() };
    let r = guide::bill(bp.grids.iter().flat_map(|g| &g.blocks), &cat, &input);
    for (title, lines) in [("Komponenten", &r.components), ("Barren (kg)", &r.ingots), ("Erz (kg)", &r.ores)] {
        println!("{title}:");
        for l in lines {
            println!("  {:>12.1}  {}", l.amount, l.id);
        }
    }
    println!("Raffinerie {:?}, Ausbeute {:.3}", r.refinery, r.refinery_yield);
    if !r.no_recipe.is_empty() {
        println!("Ohne Rezept: {:?}", r.no_recipe);
    }
    if !r.unknown_blocks.is_empty() {
        println!("Unbekannte Blöcke: {:?}", r.unknown_blocks);
    }
}
