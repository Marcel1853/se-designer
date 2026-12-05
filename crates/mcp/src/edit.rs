//! Öffnen, neu anlegen, bearbeiten, speichern – wie im Editor, jede Bearbeitung ein Undo-Schritt.

use crate::blocks;
use crate::server::{arg_cell, arg_str, Change, Ctx, ToolResult};
use se_core::blueprint::color::rgb_to_mask;
use se_core::blueprint::edit::{EditError, NewBlock};
use se_core::blueprint::orient::{Dir6, Orientation};
use se_core::blueprint::view::block_cells;
use se_core::blueprint::{save, Blueprint};
use se_core::defs::GridSize;
use serde_json::{json, Value};
use std::path::PathBuf;

/// Standardfarbe neuer Blöcke (wie im Editor)
const DEFAULT_COLOR: [f32; 3] = [0.0, -0.8, 0.55];
/// Obergrenze für fill_box (Schutz vor Versehen)
const MAX_FILL: usize = 50_000;

pub(crate) fn edit_err(e: EditError) -> String {
    let code = serde_json::to_value(&e).ok().and_then(|v| v.get("code").cloned()).unwrap_or(Value::Null);
    json!({ "error": e.to_string(), "code": code }).to_string()
}

fn color(v: Option<&Value>) -> Result<Option<[f32; 3]>, String> {
    let Some(s) = v.and_then(Value::as_str) else { return Ok(None) };
    let h = s.trim().trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("x"), 16).map(|b| f32::from(b) / 255.0);
    match (h.len(), p(0), p(2), p(4)) {
        (6, Ok(r), Ok(g), Ok(b)) => Ok(Some(rgb_to_mask([r, g, b]))),
        _ => Err(format!("color '{s}' must be #rrggbb")),
    }
}

fn orientation(a: &Value) -> Result<Orientation, String> {
    let d = |k: &str, def: Dir6| match a.get(k).and_then(Value::as_str) {
        None => Ok(def),
        Some(s) => Dir6::parse(s).ok_or_else(|| format!("'{k}' must be Forward, Backward, Left, Right, Up or Down")),
    };
    let o = Orientation { forward: d("forward", Dir6::Forward)?, up: d("up", Dir6::Up)? };
    if o.is_valid() { Ok(o) } else { Err("'forward' and 'up' must be perpendicular".into()) }
}

fn grid_of(s: &mut Ctx, a: &Value) -> Result<usize, String> {
    let g = a.get("grid").and_then(Value::as_u64).unwrap_or(0) as usize;
    if g >= s.bp()?.grids.len() {
        return Err(format!("no grid {g}"));
    }
    Ok(g)
}

/// Antwort nach einer Bearbeitung: kurzer Stand
fn done(s: &mut Ctx, extra: Value) -> ToolResult {
    let bp = s.bp()?;
    let mut v = json!({ "ok": true, "blocks_total": bp.block_count(), "can_undo": bp.can_undo(), "can_redo": bp.can_redo(), "unsaved": bp.history.dirty });
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        o.extend(e.clone());
    }
    Ok(v)
}

/// Ungespeicherte Änderungen nur auf ausdrücklichen Wunsch verwerfen (live: was der Nutzer im Editor gebaut hat)
fn guard_unsaved(s: &Ctx, a: &Value) -> Result<(), String> {
    let dirty = s.bp.as_ref().is_some_and(|b| b.history.dirty);
    if dirty && a.get("discard_changes").and_then(Value::as_bool) != Some(true) {
        return Err("the open blueprint has unsaved changes – save it first or pass discard_changes: true".into());
    }
    Ok(())
}

pub fn open(s: &mut Ctx, a: &Value) -> ToolResult {
    guard_unsaved(s, a)?;
    let mut p = PathBuf::from(arg_str(a, "path")?);
    if p.is_dir() {
        p = p.join("bp.sbc");
    }
    let mut bp = Blueprint::load(&p).map_err(|e| format!("cannot open {}: {e}", p.display()))?;
    let cat = s.catalog()?;
    let wheels = bp.add_missing_wheels(&cat);
    *s.bp = Some(bp);
    s.change = Change::Opened;
    let mut v = crate::inspect::info(s)?;
    if wheels > 0 {
        v["wheels_added"] = json!(wheels);
    }
    Ok(v)
}

pub fn new(s: &mut Ctx, a: &Value) -> ToolResult {
    guard_unsaved(s, a)?;
    let name = arg_str(a, "name")?.trim();
    if name.is_empty() {
        return Err("name must not be empty".into());
    }
    let gs = GridSize::parse(arg_str(a, "grid_size")?).ok_or("grid_size must be Large or Small")?;
    let mut bp = Blueprint::new_empty(name, gs, None, None);
    if a.get("kind").and_then(Value::as_str) == Some("station") {
        bp.init_station();
    }
    if let Some(d) = a.get("description").and_then(Value::as_str).filter(|d| !d.trim().is_empty()) {
        bp.set_description(d);
    }
    bp.history = Default::default();
    *s.bp = Some(bp);
    s.change = Change::Opened;
    crate::inspect::info(s)
}

pub fn place(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let rules = s.cfg.rules();
    let grid = grid_of(s, a)?;
    let default_color = color(a.get("color"))?.unwrap_or(DEFAULT_COLOR);
    let items = a.get("blocks").and_then(Value::as_array).ok_or("missing 'blocks' array")?;
    let mut list = Vec::with_capacity(items.len());
    for (i, b) in items.iter().enumerate() {
        let d = blocks::find(&cat, arg_str(b, "id").map_err(|e| format!("block {i}: {e}"))?)?;
        let min = arg_cell(b, "min")?.ok_or_else(|| format!("block {i}: missing 'min'"))?;
        list.push(NewBlock { type_id: d.id.type_id.clone(), subtype_id: d.id.subtype_id.clone(), min, orientation: orientation(b)?, color_mask: color(b.get("color"))?.unwrap_or(default_color) });
    }
    let r = s.bp()?.place(&cat, &rules, grid, &list).map_err(edit_err)?;
    done(s, json!({ "placed": r.blocks.len(), "indices": r.blocks }))
}

pub fn fill_box(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let rules = s.cfg.rules();
    let grid = grid_of(s, a)?;
    let d = blocks::find(&cat, arg_str(a, "id")?)?;
    let (from, to) = (arg_cell(a, "from")?.ok_or("missing 'from'")?, arg_cell(a, "to")?.ok_or("missing 'to'")?);
    let lo = [0, 1, 2].map(|k| from[k].min(to[k]));
    let hi = [0, 1, 2].map(|k| from[k].max(to[k]));
    let o = orientation(a)?;
    let step = o.rotated_size(d.size.unwrap_or([1, 1, 1]).map(|v| v.max(1)));
    let hollow = a.get("hollow").and_then(Value::as_bool).unwrap_or(false);
    let col = color(a.get("color"))?.unwrap_or(DEFAULT_COLOR);
    // belegte Zellen überspringen
    let bp = s.bp()?;
    let mut occupied = std::collections::HashSet::new();
    for b in &bp.grids[grid].blocks {
        let size = cat.blocks.get(&b.def_id()).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]).map(|v| v.max(1));
        let (l, h) = block_cells(b, size);
        for x in l[0]..=h[0] { for y in l[1]..=h[1] { for z in l[2]..=h[2] { occupied.insert([x, y, z]); } } }
    }
    let mut list = Vec::new();
    let (mut x, mut skipped) = (lo[0], 0);
    while x + step[0] - 1 <= hi[0] {
        let mut y = lo[1];
        while y + step[1] - 1 <= hi[1] {
            let mut z = lo[2];
            while z + step[2] - 1 <= hi[2] {
                let min = [x, y, z];
                let maxc = [x + step[0] - 1, y + step[1] - 1, z + step[2] - 1];
                let shell = (0..3).any(|k| min[k] == lo[k] || maxc[k] == hi[k]);
                if !hollow || shell {
                    let free = (min[0]..=maxc[0]).all(|cx| (min[1]..=maxc[1]).all(|cy| (min[2]..=maxc[2]).all(|cz| !occupied.contains(&[cx, cy, cz]))));
                    if free {
                        list.push(NewBlock { type_id: d.id.type_id.clone(), subtype_id: d.id.subtype_id.clone(), min, orientation: o, color_mask: col });
                    } else {
                        skipped += 1;
                    }
                }
                if list.len() > MAX_FILL {
                    return Err(format!("more than {MAX_FILL} blocks – use a smaller box"));
                }
                z += step[2];
            }
            y += step[1];
        }
        x += step[0];
    }
    if list.is_empty() {
        return Err("nothing to place (box smaller than the block or all cells occupied)".into());
    }
    let r = bp.place(&cat, &rules, grid, &list).map_err(edit_err)?;
    done(s, json!({ "placed": r.blocks.len(), "skipped_occupied": skipped }))
}

/// Auswahl aus `indices`, `from`/`to` (jeder Block, der den Quader berührt) oder `all`
pub fn selection(s: &mut Ctx, a: &Value) -> Result<(usize, Vec<usize>), String> {
    let cat = s.catalog()?;
    let grid = grid_of(s, a)?;
    let g = &s.bp()?.grids[grid];
    if a.get("all").and_then(Value::as_bool) == Some(true) {
        return Ok((grid, (0..g.blocks.len()).collect()));
    }
    if let Some(list) = a.get("indices").and_then(Value::as_array) {
        let idx: Vec<usize> = list.iter().filter_map(Value::as_u64).map(|v| v as usize).collect();
        if let Some(bad) = idx.iter().find(|&&i| i >= g.blocks.len()) {
            return Err(format!("no block {bad} in grid {grid}"));
        }
        return Ok((grid, idx));
    }
    let (Some(from), Some(to)) = (arg_cell(a, "from")?, arg_cell(a, "to")?) else { return Err("give 'indices', 'from' and 'to', or 'all'".into()) };
    let lo = [0, 1, 2].map(|k| from[k].min(to[k]));
    let hi = [0, 1, 2].map(|k| from[k].max(to[k]));
    let idx = g.blocks.iter().enumerate().filter(|(_, b)| {
        let size = cat.blocks.get(&b.def_id()).and_then(|(d, _)| d.size).unwrap_or([1, 1, 1]).map(|v| v.max(1));
        let (l, h) = block_cells(b, size);
        (0..3).all(|k| l[k] <= hi[k] && h[k] >= lo[k])
    }).map(|(i, _)| i).collect();
    Ok((grid, idx))
}

pub fn remove(s: &mut Ctx, a: &Value) -> ToolResult {
    let cat = s.catalog()?;
    let (grid, idx) = selection(s, a)?;
    if idx.is_empty() {
        return Err("no blocks selected".into());
    }
    let n = idx.len();
    s.bp()?.remove_blocks(&cat, &[(grid, idx)]).map_err(edit_err)?;
    done(s, json!({ "removed": n, "note": "block indices after the removed ones have shifted" }))
}

pub fn paint(s: &mut Ctx, a: &Value) -> ToolResult {
    let c = color(a.get("color"))?.ok_or("missing 'color'")?;
    let (grid, idx) = selection(s, a)?;
    let n = s.bp()?.paint_blocks(&[(grid, idx)], Some(c), None).map_err(edit_err)?;
    done(s, json!({ "painted": n }))
}

pub fn undo(s: &mut Ctx, back: bool) -> ToolResult {
    let bp = s.bp()?;
    let label = if back { bp.undo() } else { bp.redo() };
    match label {
        Some(l) => done(s, json!({ if back { "undone" } else { "redone" }: l })),
        None => Err(if back { "nothing to undo" } else { "nothing to redo" }.into()),
    }
}

fn prepare(s: &mut Ctx) -> Result<(), String> {
    let cat = s.catalog()?;
    let bp = s.bp()?;
    if !bp.empty_grids().is_empty() {
        return Err(format!("grids without blocks cannot be saved: {:?}", bp.empty_grids()));
    }
    bp.sync_dlcs(&cat);
    Ok(())
}

fn report(r: save::SaveReport) -> Value {
    json!({ "saved": r.path, "backup": r.backup, "deleted_cache_files": r.deleted_caches, "bytes": r.bytes })
}

pub fn save(s: &mut Ctx) -> ToolResult {
    let path = s.bp()?.path.clone().ok_or("blueprint has no file yet – use save_blueprint_as")?;
    if !s.cfg.is_local(&path) {
        return Err("only local blueprints (<Blueprints>/local) can be overwritten – use save_blueprint_as".into());
    }
    prepare(s)?;
    let backups = s.cfg.backups.clone();
    let r = save::save(s.bp()?, &path, &backups).map_err(|e| e.to_string())?;
    Ok(report(r))
}

pub fn save_as(s: &mut Ctx, a: &Value) -> ToolResult {
    let name = arg_str(a, "name")?.trim().to_string();
    let local = s.cfg.local_dir().ok_or("no blueprint folder found")?;
    prepare(s)?;
    let backups = s.cfg.backups.clone();
    let r = save::save_as(s.bp()?, &local, &name, &backups).map_err(|e| e.to_string())?;
    Ok(report(r))
}
