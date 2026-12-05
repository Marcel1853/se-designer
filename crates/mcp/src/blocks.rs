//! Blockdefinitionen suchen und beschreiben.

use crate::server::{arg_str, arg_usize, Ctx, ToolResult};
use se_core::catalog::Catalog;
use se_core::defs::{BlockDef, DefId, GridSize};
use serde_json::{json, Value};

/// Seiten der Montagepunkte in der Reihenfolge des Parsers (`defs/parse_block.rs`)
const SIDES: [&str; 6] = ["Right", "Top", "Front", "Left", "Bottom", "Back"];

/// „TypeId/SubtypeId“ oder eindeutiger SubtypeId → Definition
pub fn find<'a>(cat: &'a Catalog, id: &str) -> Result<&'a BlockDef, String> {
    if let Some((t, s)) = id.split_once('/') {
        let key = DefId { type_id: t.trim().into(), subtype_id: s.trim().into() };
        return cat.blocks.get(&key).map(|(d, _)| d).ok_or_else(|| format!("unknown block '{id}' – use search_blocks"));
    }
    let hits: Vec<&BlockDef> = cat.blocks.values().map(|(d, _)| d).filter(|d| d.id.subtype_id == id).collect();
    match hits.as_slice() {
        [one] => Ok(one),
        [] => Err(format!("unknown block '{id}' – use search_blocks")),
        _ => Err(format!("'{id}' is ambiguous, use TypeId/SubtypeId: {}", hits.iter().map(|d| key(d)).collect::<Vec<_>>().join(", "))),
    }
}

pub fn key(d: &BlockDef) -> String {
    format!("{}/{}", d.id.type_id, d.id.subtype_id)
}

fn grid_name(g: Option<GridSize>) -> &'static str {
    match g {
        Some(GridSize::Large) => "Large",
        Some(GridSize::Small) => "Small",
        None => "?",
    }
}

fn short(cat: &Catalog, d: &BlockDef) -> Value {
    let name = cat.localized_name(d.display_name.as_deref(), &d.id.subtype_id);
    json!({
        "id": key(d), "name": name.en, "name_de": name.de, "grid_size": grid_name(d.grid_size),
        "size": d.size.unwrap_or([1, 1, 1]), "mass_kg": cat.block_mass_kg(d).map(|m| m.round()), "dlcs": d.dlcs,
    })
}

pub fn search(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let q = arg_str(a, "query")?.to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    let gs = a.get("grid_size").and_then(Value::as_str).and_then(GridSize::parse);
    let limit = arg_usize(a, "limit", 30).clamp(1, 200);
    let mut hits: Vec<(i32, &BlockDef)> = cat
        .blocks
        .values()
        .map(|(d, _)| d)
        .filter(|d| d.public != Some(false) && gs.is_none_or(|g| d.grid_size == Some(g)))
        .filter_map(|d| {
            let name = cat.localized_name(d.display_name.as_deref(), &d.id.subtype_id);
            let hay = format!("{} {} {}", key(d), name.en, name.de).to_lowercase();
            if !words.iter().all(|w| hay.contains(w)) {
                return None;
            }
            // genauer Treffer vorne, sichtbare Blöcke vor versteckten
            let exact = name.en.to_lowercase() == q || d.id.subtype_id.to_lowercase() == q;
            Some((i32::from(!exact) * 2 + i32::from(d.gui_visible == Some(false)), d))
        })
        .collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| key(a.1).cmp(&key(b.1))));
    let total = hits.len();
    let list: Vec<Value> = hits.into_iter().take(limit).map(|(_, d)| short(&cat, d)).collect();
    Ok(json!({ "total": total, "blocks": list }))
}

pub fn info(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let d = find(&cat, arg_str(a, "id")?)?;
    let mut v = short(&cat, d);
    let mut sides: Vec<&str> = d.mount_points.iter().filter_map(|m| SIDES.get(m.side as usize).copied()).collect();
    sides.sort();
    sides.dedup();
    v["mount_sides"] = if d.mount_points_defined { json!(sides) } else { json!("all (no mount points defined = every side)") };
    v["components"] = json!(d.components.iter().map(|c| json!({ "subtype": c.subtype, "count": c.count })).collect::<Vec<_>>());
    v["airtight"] = json!(d.is_airtight);
    if let Some(t) = &d.thrust {
        v["thrust"] = json!({ "type": t.thruster_type, "force_n": t.force_magnitude_n, "max_power_mw": t.max_power_mw,
            "note": "force acts against the block's forward direction (flame points forward)" });
    }
    Ok(v)
}
