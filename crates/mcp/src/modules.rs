//! Bausteine (wie in der Baustein-Leiste des Editors): auflisten, aus einer Auswahl speichern, einsetzen.

use crate::edit::{edit_err, selection};
use crate::server::{arg_cell, arg_str, Change, Ctx, ToolResult};
use se_core::blueprint::orient::{Dir6, Orientation};
use se_core::modules::{self, ModuleNames, KINDS};
use serde_json::{json, Value};

fn dir(s: &Ctx) -> Result<std::path::PathBuf, String> {
    s.cfg.modules_dir.clone().ok_or_else(|| "no module folder".into())
}

pub fn list(s: &mut Ctx) -> ToolResult {
    let cat = s.catalog()?;
    let d = dir(s)?;
    let list: Vec<Value> = modules::list(&d, &cat)
        .into_iter()
        .map(|m| {
            let docks = modules::load(m.path.parent().unwrap_or(&d), &cat).map(|(_, docks)| docks).unwrap_or_default();
            json!({ "id": m.id, "name": m.names.as_ref().map_or(m.name.clone(), |n| n.en.clone()), "kind": m.kind,
                "grid_size": format!("{:?}", m.grid_size), "size": m.size, "blocks": m.blocks, "mass_kg": m.mass_kg.round(),
                "docks": docks.iter().map(|d| json!({ "cell": d.cell, "dir": d.dir })).collect::<Vec<_>>() })
        })
        .collect();
    Ok(json!({ "note": "dock cells are relative to the module's min corner (unrotated); size is in cells", "modules": list }))
}

pub fn save(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let d = dir(s)?;
    let name = arg_str(a, "name")?.trim().to_string();
    let kind = a.get("kind").and_then(Value::as_str).unwrap_or("other");
    if !KINDS.contains(&kind) {
        return Err(format!("kind must be one of {KINDS:?}"));
    }
    let (grid, idx) = selection(s, a)?;
    if idx.is_empty() {
        return Err("no blocks selected".into());
    }
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let backups = s.cfg.backups.clone();
    let bp = s.bp()?;
    let e = modules::save_module(bp, &cat, grid, &idx, &d, &name, kind, (None, None), &backups).map_err(|e| e.to_string())?;
    if let (Some(de), Some(en)) = (a.get("name_de").and_then(Value::as_str), a.get("name_en").and_then(Value::as_str)) {
        let folder = e.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        modules::set_names(&folder, Some(ModuleNames { de: de.into(), en: en.into() })).map_err(|e| e.to_string())?;
    }
    s.change = Change::Modules;
    Ok(json!({ "saved": e.id, "blocks": e.blocks, "size": e.size, "docks": e.docks, "path": e.path }))
}

pub fn place(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let rules = s.cfg.rules();
    let id = arg_str(a, "id")?;
    if id.contains(['/', '\\']) || id.contains("..") {
        return Err("bad module id".into());
    }
    let (clip, _) = modules::load(&dir(s)?.join(id), &cat).map_err(|e| format!("cannot load module '{id}': {e}"))?;
    let grid = a.get("grid").and_then(Value::as_u64).unwrap_or(0) as usize;
    let min = arg_cell(a, "min")?.ok_or("missing 'min'")?;
    let d = |k: &str, def: Dir6| a.get(k).and_then(Value::as_str).map_or(Ok(def), |v| Dir6::parse(v).ok_or_else(|| format!("bad '{k}'")));
    let o = Orientation { forward: d("forward", Dir6::Forward)?, up: d("up", Dir6::Up)? };
    if !o.is_valid() {
        return Err("'forward' and 'up' must be perpendicular".into());
    }
    let bp = s.bp()?;
    if grid >= bp.grids.len() {
        return Err(format!("no grid {grid}"));
    }
    let r = bp.paste(&cat, &rules, grid, &clip, min, o.matrix()).map_err(edit_err)?;
    let out = json!({ "ok": true, "placed": r.blocks.len(), "blocks_total": bp.block_count(), "can_undo": bp.can_undo() });
    s.change = Change::Edit;
    Ok(out)
}
