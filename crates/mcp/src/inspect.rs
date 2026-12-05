//! Lesen: Blaupausen-Liste, Übersicht, Blöcke, Planeten, Physik.

use crate::blocks::key;
use crate::server::{arg_usize, Ctx, ToolResult};
use se_core::blueprint::list;
use se_core::blueprint::summary::summarize;
use se_core::blueprint::view::block_cells;
use se_core::defs::GridSize;
use se_core::physics::{self, diameters, Cargo, FlightInput};
use serde_json::{json, Value};

/// Durchmesser, wenn keine mitgelieferte Welt den Planeten enthält – Annahme wie in der App
const FALLBACK_DIAMETER_M: f64 = 120_000.0;

pub fn list_blueprints(s: &mut Ctx, a: &Value) -> ToolResult {
    let filter = a.get("filter").and_then(Value::as_str).unwrap_or("").to_lowercase();
    let mut out = Vec::new();
    for dir in &s.cfg.blueprints {
        for e in list::list_local(dir) {
            out.push(json!({ "name": e.name, "path": e.path, "local": true }));
        }
    }
    for w in &s.cfg.workshop {
        for e in list::list_workshop(w) {
            out.push(json!({ "name": e.name, "path": e.path, "local": false }));
        }
    }
    out.retain(|v| v["name"].as_str().is_some_and(|n| n.to_lowercase().contains(&filter)));
    Ok(json!({ "count": out.len(), "blueprints": out }))
}

fn size_name(g: GridSize) -> &'static str {
    match g {
        GridSize::Large => "Large",
        GridSize::Small => "Small",
    }
}

pub fn info(s: &mut Ctx) -> ToolResult {
    let cat = s.catalog()?;
    let writable = s.bp.as_ref().and_then(|b| b.path.clone()).is_some_and(|p| s.cfg.is_local(&p));
    let bp = s.bp()?;
    let grids: Vec<Value> = bp
        .grids
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let (mut lo, mut hi) = ([i32::MAX; 3], [i32::MIN; 3]);
            for b in &g.blocks {
                let size = cat.blocks.get(&b.def_id()).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]).map(|v| v.max(1));
                let (l, h) = block_cells(b, size);
                for k in 0..3 {
                    lo[k] = lo[k].min(l[k]);
                    hi[k] = hi[k].max(h[k]);
                }
            }
            let bbox = if g.blocks.is_empty() { Value::Null } else { json!({ "min": lo, "max": hi }) };
            json!({ "index": i, "name": g.display_name, "grid_size": size_name(g.grid_size), "static": g.is_static, "blocks": g.blocks.len(), "cells": bbox })
        })
        .collect();
    let sum = summarize(bp, &cat);
    Ok(json!({
        "name": bp.name, "path": bp.path, "overwritable": writable, "description": bp.description(),
        "grids": grids, "blocks_total": sum.blocks, "dlcs": sum.dlcs, "unknown_blocks": sum.unknown_blocks,
        "can_undo": bp.can_undo(), "can_redo": bp.can_redo(), "unsaved": bp.history.dirty,
    }))
}

pub fn list_blocks(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let grid = a.get("grid").and_then(Value::as_u64).unwrap_or(0) as usize;
    let (offset, limit) = (arg_usize(a, "offset", 0), arg_usize(a, "limit", 200).clamp(1, 2000));
    let bp = s.bp()?;
    let g = bp.grids.get(grid).ok_or_else(|| format!("no grid {grid}"))?;
    let area = match (crate::server::arg_cell(a, "from")?, crate::server::arg_cell(a, "to")?) {
        (Some(f), Some(t)) => Some(([0, 1, 2].map(|k| f[k].min(t[k])), [0, 1, 2].map(|k| f[k].max(t[k])))),
        _ => None,
    };
    let rows: Vec<Value> = g
        .blocks
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let def = cat.blocks.get(&b.def_id()).map(|(d, _)| d);
            let size = def.and_then(|d| d.size).unwrap_or([1, 1, 1]).map(|v| v.max(1));
            let (l, h) = block_cells(b, size);
            if area.is_some_and(|(lo, hi)| !(0..3).all(|k| l[k] <= hi[k] && h[k] >= lo[k])) {
                return None;
            }
            Some(json!({ "index": i, "id": def.map_or_else(|| format!("{}/{}", b.def_id().type_id, b.def_id().subtype_id), key),
                "min": l, "max": h, "forward": b.orientation.forward.name(), "up": b.orientation.up.name(), "name": b.custom_name, "known": def.is_some() }))
        })
        .collect();
    let total = rows.len();
    Ok(json!({ "grid": grid, "total": total, "offset": offset, "blocks": rows.into_iter().skip(offset).take(limit).collect::<Vec<_>>() }))
}

pub fn planets(s: &mut Ctx) -> ToolResult {
    let cat = s.catalog()?;
    let mut v: Vec<Value> = cat
        .planets
        .values()
        .map(|(p, _)| {
            let name = cat.localized_name(p.display_name.as_deref(), &p.id.subtype_id);
            json!({ "id": p.id.subtype_id, "name": name.en, "surface_gravity_g": p.surface_gravity_g, "atmosphere": p.has_atmosphere.unwrap_or(false) })
        })
        .collect();
    v.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    Ok(json!({ "planets": v }))
}

pub fn physics(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let planet = a.get("planet").and_then(Value::as_str).map(str::to_string);
    let mut assumed_diameter = false;
    let diameter_m = match &planet {
        Some(id) => {
            if !cat.planets.values().any(|(p, _)| &p.id.subtype_id == id) {
                return Err(format!("unknown planet '{id}' – use list_planets"));
            }
            let defaults = cat.game_data.parent().map(diameters::scan).unwrap_or_default();
            defaults.get(&id.to_lowercase()).map(|d| d.diameter_m).unwrap_or_else(|| {
                assumed_diameter = true;
                FALLBACK_DIAMETER_M
            })
        }
        None => 0.0,
    };
    let cargo = a.get("cargo_kg").and_then(Value::as_f64).filter(|k| *k > 0.0).map_or(Cargo::None, |kg| Cargo::Mass { kg });
    let input = FlightInput {
        planet,
        diameter_m,
        altitude_m: a.get("altitude_m").and_then(Value::as_f64).unwrap_or(0.0),
        cargo,
        inventory_multiplier: 1.0,
        up: a.get("up").and_then(Value::as_str).unwrap_or("up").to_string(),
        ground_friction: 1.0,
        target_180_s: 10.0,
        kind: a.get("kind").and_then(Value::as_str).map(str::to_string),
        exclude_separate: false,
        joints: Vec::new(),
    };
    if !physics::DIRECTIONS.contains(&input.up.as_str()) {
        return Err("'up' must be one of forward, backward, up, down, left, right".into());
    }
    let bp = s.bp()?;
    let r = physics::report::full(bp, &cat, input);
    let hits = r.flame_hits.len();
    let mut v = serde_json::to_value(&r).map_err(|e| e.to_string())?;
    // Einzeltreffer der Flammen sind für die KI zu viel – Anzahl reicht
    v["flameHits"] = json!(hits);
    if assumed_diameter {
        v["planetDiameterAssumed"] = json!(FALLBACK_DIAMETER_M);
    }
    Ok(v)
}
