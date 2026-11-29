//! Prüfwerkzeug: Test-Blaupause mit vielen Blöcken nebeneinander (zum Ansehen einzelner Modelle).
//! Aufruf: `cargo run -p se-core --release --example testblaupause -- <ziel/bp.sbc> [--klein] [--filter Text] [--max N] [--ebenen]`
//! `--ebenen`: Spiegelebenen X (zwischen Zellen, links neben den Blöcken) und Z (vor den Blöcken) setzen (Phase 13).
//! Nimmt Vanilla-Blöcke mit Modell (eigenes oder Panzer aus Seitenplatten), sortiert nach TypeId, je Block eine
//! Zelle Abstand, Reihen zu je 10. Schreibt nur die angegebene Datei.

use se_core::blueprint::edit::{EditRules, NewBlock};
use se_core::blueprint::orient::Orientation;
use se_core::blueprint::Blueprint;
use se_core::defs::{GridSize, Source};
use se_core::{catalog, paths};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let Some(target) = args.iter().find(|a| a.ends_with(".sbc")) else {
        eprintln!("Aufruf: testblaupause <ziel/bp.sbc> [--klein] [--filter Text] [--max N]");
        std::process::exit(2);
    };
    let size = if args.iter().any(|a| a == "--klein") { GridSize::Small } else { GridSize::Large };
    let filter = opt("--filter").map(|f| f.to_lowercase());
    let max: usize = opt("--max").and_then(|m| m.parse().ok()).unwrap_or(200);
    let game = std::env::var_os("SE_GAME_DIR").map(Into::into).or(paths::detect().game_data).expect("Spielordner fehlt");
    let cat = catalog::load(&game, &[]);
    let mut list: Vec<_> = cat
        .blocks
        .iter()
        .filter(|(_, (d, o))| matches!(o.source, Source::Vanilla) && d.grid_size == Some(size) && (d.model.is_some() || d.cube.is_some()) && d.size.is_some())
        .filter(|(_, (d, _))| d.public != Some(false))
        .filter(|(id, _)| filter.as_ref().is_none_or(|f| format!("{}/{}", id.type_id, id.subtype_id).to_lowercase().contains(f)))
        .collect();
    list.sort_by(|a, b| (&a.0.type_id, &a.0.subtype_id).cmp(&(&b.0.type_id, &b.0.subtype_id)));
    list.truncate(max);
    let mut bp = Blueprint::new_empty("SE Designer Test-Blöcke", size, Some("SE Designer"), None);
    let rules = EditRules::default();
    let (mut x, mut z, mut row_depth, mut placed) = (0, 0, 0, 0);
    for (n, (id, (d, _))) in list.iter().enumerate() {
        let s = d.size.unwrap();
        if n > 0 && n % 10 == 0 {
            x = 0;
            z += row_depth + 1;
            row_depth = 0;
        }
        let nb = NewBlock { type_id: id.type_id.clone(), subtype_id: id.subtype_id.clone(), min: [x, 0, z], orientation: Orientation::default(), color_mask: [0.0, -0.8, 0.55] };
        match bp.place(&cat, &rules, 0, &[nb]) {
            Ok(_) => placed += 1,
            Err(e) => eprintln!("übersprungen {}/{}: {e:?}", id.type_id, id.subtype_id),
        }
        x += s[0] + 1;
        row_depth = row_depth.max(s[2]);
    }
    if args.iter().any(|a| a == "--ebenen") {
        use se_core::blueprint::edit::SymPlane;
        bp.set_symmetry(0, 0, Some(SymPlane { cell: -1, odd: true })).expect("Ebene X");
        bp.set_symmetry(0, 2, Some(SymPlane { cell: -2, odd: false })).expect("Ebene Z");
    }
    if let Some(dir) = std::path::Path::new(target).parent() {
        std::fs::create_dir_all(dir).expect("Ordner");
    }
    std::fs::write(target, bp.doc.to_bytes()).expect("schreiben");
    println!("{placed} Blöcke → {target}");
}
