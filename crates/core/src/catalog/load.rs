//! Lädt Spiel und Mods in einen [`Catalog`].

use super::{Catalog, LoadReport, Override};
use crate::defs::{parse_definitions, DefsFile, Origin, Source};
use crate::loc::LocTable;
use crate::mods::{sbc_files, ModInfo};
use crate::xml::{self, read_text_file};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Dateien des Spiels: wie im Spiel alle `.sbc` in `Content/Data` (alle Unterordner) und
/// `Content/DataPlatform`. Die meisten enthalten keine Blöcke und werden per Vorprüfung übersprungen.
fn vanilla_files(data: &Path) -> Vec<PathBuf> {
    let mut files = sbc_files(data);
    if let Some(content) = data.parent() {
        files.extend(sbc_files(&content.join("DataPlatform")));
    }
    files
}

/// Liest das Spiel und danach die Mods in der angegebenen Reihenfolge.
/// Spätere Definitionen mit gleicher TypeId/SubtypeId überschreiben frühere.
pub fn load(game_data: &Path, mods: &[ModInfo]) -> Catalog {
    let started = Instant::now();
    let mut cat = Catalog { game_data: game_data.to_path_buf(), ..Default::default() };
    let mut report = LoadReport::default();

    if !game_data.join("CubeBlocks").is_dir() {
        report.errors.push(format!("Spielordner ohne CubeBlocks: {}", game_data.display()));
    }
    for file in vanilla_files(game_data) {
        load_file(&mut cat, &mut report, &file, Source::Vanilla);
    }
    let loc_dir = game_data.join("Localization");
    let mut game_loc = LocTable::load_dir(&loc_dir, &mut report.errors);
    let core = LocTable::load_dir(&loc_dir.join("CoreTexts"), &mut report.errors);
    for (lang, map) in core.by_lang {
        let entry = game_loc.by_lang.entry(lang).or_default();
        for (k, v) in map {
            entry.entry(k).or_insert(v);
        }
    }
    cat.localization.tables.push(game_loc);

    for m in mods {
        let source = Source::Mod { workshop_id: m.workshop_id.clone() };
        for file in sbc_files(&m.data_dir()) {
            load_file(&mut cat, &mut report, &file, source.clone());
        }
        let t = LocTable::load_dir(&m.data_dir().join("Localization"), &mut report.errors);
        if !t.is_empty() {
            cat.localization.tables.push(t);
        }
        if m.has_scripts {
            cat.mods_with_scripts.insert(m.workshop_id.clone());
        }
    }
    report.millis = started.elapsed().as_millis() as u64;
    cat.report = report;
    cat
}

/// Schnelle Vorprüfung: Viele .sbc enthalten keine Blöcke (Sound, Effekte, Prefabs …).
/// Erst ein Textvergleich, dann nur die oberste Ebene lesen.
fn may_contain_defs(text: &str) -> bool {
    let markers = ["<CubeBlocks", "<Components", "<Blueprints", "PlanetGeneratorDefinition", "<DLCs", "<CategoryClasses", "<BlockVariantGroups", "<EntityComponents", "<PhysicalItems", "<GasProperties", "<AssetModifiers", "<AmmoMagazines", "<BlueprintClassEntries", "<Weapons", "<EntityContainers"];
    if !markers.iter().any(|m| text.contains(m)) {
        return false;
    }
    xml::root_child_names(text).iter().any(|n| {
        matches!(n.as_str(), "CubeBlocks" | "Components" | "Blueprints" | "PlanetGeneratorDefinitions" | "Definition" | "DLCs" | "CategoryClasses" | "BlockVariantGroups" | "EntityComponents" | "PhysicalItems" | "GasProperties" | "AssetModifiers" | "AmmoMagazines" | "BlueprintClassEntries" | "Weapons" | "EntityContainers")
    })
}

fn load_file(cat: &mut Catalog, report: &mut LoadReport, file: &Path, source: Source) {
    let text = match read_text_file(file) {
        Ok(t) => t,
        Err(e) => {
            report.errors.push(format!("{}: {e}", file.display()));
            return;
        }
    };
    if !may_contain_defs(&text) {
        return;
    }
    let root = match xml::parse(&text) {
        Ok(r) => r,
        Err(e) => {
            report.errors.push(format!("{}: {e}", file.display()));
            return;
        }
    };
    report.files_read += 1;
    let defs = parse_definitions(&root);
    if !defs.is_empty() {
        merge(cat, report, defs, Origin { source, file: file.to_path_buf() });
    }
}

fn merge(cat: &mut Catalog, report: &mut LoadReport, defs: DefsFile, origin: Origin) {
    let mut note = |kind: &'static str, id: String, old: Option<Origin>| {
        if let Some(old) = old {
            report.overrides.push(Override { kind, id, previous: old, by: origin.clone() });
        }
    };
    for b in defs.blocks {
        let id = format!("{}/{}", b.id.type_id, b.id.subtype_id);
        let old = cat.blocks.insert(b.id.clone(), (b, origin.clone())).map(|(_, o)| o);
        note("block", id, old);
    }
    for c in defs.components {
        let id = c.id.subtype_id.clone();
        let old = cat.components.insert(c.id.subtype_id.clone(), (c, origin.clone())).map(|(_, o)| o);
        note("component", id, old);
    }
    for r in defs.recipes {
        let id = r.id.subtype_id.clone();
        let old = cat.recipes.insert(r.id.subtype_id.clone(), (r, origin.clone())).map(|(_, o)| o);
        note("recipe", id, old);
    }
    for d in defs.dlcs {
        match cat.dlcs.iter_mut().find(|x| x.id == d.id) {
            Some(x) => *x = d,
            None => cat.dlcs.push(d),
        }
    }
    // Kategorien mit gleichem Namen werden zusammengeführt (Mods ergänzen Spielkategorien)
    for c in defs.categories {
        match cat.categories.iter_mut().find(|x| x.name == c.name) {
            Some(x) => {
                for i in c.items {
                    if !x.items.contains(&i) {
                        x.items.push(i);
                    }
                }
            }
            None => cat.categories.push(c),
        }
    }
    for sk in defs.skins {
        cat.skins.retain(|(x, _)| x.subtype != sk.subtype);
        cat.skins.push((sk, origin.clone()));
    }
    for g in defs.variant_groups {
        cat.variant_groups.retain(|(x, _)| x.id != g.id);
        cat.variant_groups.push((g, origin.clone()));
    }
    for i in defs.inventories {
        if i.volume_m3 > 0.0 {
            cat.inventories.insert(i.subtype.clone(), i.volume_m3);
        }
        if let Some(c) = i.constraint {
            cat.inventory_filters.insert(i.subtype.clone(), c);
        }
    }
    for (class, bp) in defs.blueprint_classes {
        let v = cat.blueprint_classes.entry(class).or_default();
        if !v.contains(&bp) {
            v.push(bp);
        }
    }
    for (w, ammo) in defs.weapons {
        cat.weapon_ammo.insert(w, ammo);
    }
    for (block, inv) in defs.containers {
        cat.block_inventory.insert(block, inv);
    }
    for it in defs.items {
        cat.items.retain(|x| x.id != it.id);
        cat.items.push(it);
    }
    for g in defs.gases {
        if let Some(e) = g.energy_density {
            cat.gas_energy.insert(g.subtype, e);
        }
    }
    for p in defs.planets {
        let id = p.id.subtype_id.clone();
        let old = cat.planets.insert(p.id.subtype_id.clone(), (p, origin.clone())).map(|(_, o)| o);
        note("planet", id, old);
    }
}
