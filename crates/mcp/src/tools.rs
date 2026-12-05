//! Beschreibung der Werkzeuge für das KI-Programm (Englisch, wie bei MCP üblich).

use serde_json::{json, Value};

pub const INSTRUCTIONS: &str = "\
SE Designer edits Space Engineers blueprints (bp.sbc) with the same rules as the game and the SE Designer editor.

When SE Designer is running with its MCP server switched on, you work on the blueprint open in its editor and the \
user sees every change live (and can undo it there too). Call blueprint_info first to see what is open.

Workflow: open_blueprint or new_blueprint -> search_blocks (find block ids) -> place_blocks / fill_box -> \
blueprint_info / analyze_physics (check) -> save_blueprint_as (new local blueprint) or save_blueprint (overwrite, \
with backup). Every edit is one undo step (undo/redo). Nothing is written to disk before saving.

Coordinates: integer grid cells per grid (grid 0 is the main grid). Cell size: Large grid 2.5 m, Small grid 0.5 m. \
Axes: +X = Right, +Y = Up, -Z = Forward (the cockpit looks Forward). A block occupies the cells from 'min' to \
min + rotated size - 1. Orientation: 'forward' and 'up' are one of Forward, Backward, Left, Right, Up, Down \
(perpendicular; default Forward/Up). For thrusters 'forward' is the direction the flame points to, so a thruster \
pushing the ship up has forward = Down.

Block ids: 'TypeId/SubtypeId', e.g. 'CubeBlock/LargeBlockArmorBlock'. Use search_blocks; block grid size must match \
the grid. Blocks must attach to a neighbour by mount points (unless free placement is on in SE Designer) and DLC \
blocks need the DLC under 'My DLCs'. Colors: '#rrggbb'.

Tips for good designs: build a closed armor hull (fill_box with hollow=true), put a cockpit, power (reactor, \
batteries or solar), thrusters in all six directions, gyroscopes and conveyors inside, then run analyze_physics and \
fix the issues it lists.";

fn cell() -> Value {
    json!({ "type": "array", "items": { "type": "integer" }, "minItems": 3, "maxItems": 3, "description": "[x, y, z] grid cell" })
}

fn dir(desc: &str) -> Value {
    json!({ "type": "string", "enum": ["Forward", "Backward", "Left", "Right", "Up", "Down"], "description": desc })
}

fn tool(name: &str, desc: &str, props: Value, required: &[&str]) -> Value {
    json!({ "name": name, "description": desc, "inputSchema": { "type": "object", "properties": props, "required": required } })
}

pub fn list() -> Vec<Value> {
    let color = json!({ "type": "string", "description": "color as #rrggbb" });
    let grid = json!({ "type": "integer", "description": "grid index (0 = main grid)", "default": 0 });
    let selection = json!({
        "grid": grid,
        "indices": { "type": "array", "items": { "type": "integer" }, "description": "block indices from list_blocks" },
        "from": cell(), "to": cell(),
        "all": { "type": "boolean", "description": "all blocks of the grid" }
    });
    vec![
        tool("list_blueprints", "List local and workshop blueprints (name, path, local). Only local ones can be overwritten.",
            json!({ "filter": { "type": "string", "description": "part of the name" } }), &[]),
        tool("open_blueprint", "Open a blueprint (path to bp.sbc or its folder). Replaces the blueprint open in this server.",
            json!({ "path": { "type": "string" }, "discard_changes": { "type": "boolean", "description": "drop unsaved changes of the open blueprint" } }), &["path"]),
        tool("new_blueprint", "Create a new, empty blueprint with one grid (not saved yet).",
            json!({ "name": { "type": "string" }, "grid_size": { "type": "string", "enum": ["Large", "Small"] },
                    "kind": { "type": "string", "enum": ["ship", "rover", "station"], "description": "station = static grid" },
                    "description": { "type": "string" },
                    "discard_changes": { "type": "boolean", "description": "drop unsaved changes of the open blueprint" } }), &["name", "grid_size"]),
        tool("blueprint_info", "Name, path, grids (size, static, block count, bounding box), DLCs, unknown blocks, undo state.", json!({}), &[]),
        tool("list_blocks", "Blocks of a grid with index, id, min cell, orientation and occupied max cell. Paged.",
            json!({ "grid": grid, "offset": { "type": "integer" }, "limit": { "type": "integer", "default": 200 }, "from": cell(), "to": cell() }), &[]),
        tool("search_blocks", "Search block definitions by name or id (game and active mods). Returns id, English/German name, size in cells, mass, DLCs.",
            json!({ "query": { "type": "string" }, "grid_size": { "type": "string", "enum": ["Large", "Small"] }, "limit": { "type": "integer", "default": 30 } }), &["query"]),
        tool("block_info", "Details of a block definition: size, mount point sides, components, mass, DLCs, thrust.",
            json!({ "id": { "type": "string", "description": "TypeId/SubtypeId" } }), &["id"]),
        tool("place_blocks", "Place blocks in one undo step. Fails as a whole if a cell is occupied, the block does not attach (mount points) or a DLC is missing.",
            json!({ "grid": grid, "blocks": { "type": "array", "items": { "type": "object", "properties": {
                "id": { "type": "string" }, "min": cell(), "forward": dir("default Forward"), "up": dir("default Up"), "color": color },
                "required": ["id", "min"] } }, "color": color }), &["blocks"]),
        tool("fill_box", "Fill a box of cells with one block type (e.g. armor), optionally only the shell (hollow). Occupied cells are skipped. One undo step.",
            json!({ "grid": grid, "id": { "type": "string" }, "from": cell(), "to": cell(), "hollow": { "type": "boolean" },
                    "forward": dir("default Forward"), "up": dir("default Up"), "color": color }), &["id", "from", "to"]),
        tool("remove_blocks", "Remove blocks by indices, by a box (from/to, every block touching it) or all. One undo step.", selection.clone(), &[]),
        tool("paint_blocks", "Paint blocks (indices, box or all) with a color.",
            { let mut s = selection; s["color"] = color; s }, &["color"]),
        tool("undo", "Undo the last edit.", json!({}), &[]),
        tool("redo", "Redo the last undone edit.", json!({}), &[]),
        tool("list_modules", "List the user's modules (Bausteine): reusable parts saved from a selection, with size, kind and dock points.", json!({}), &[]),
        tool("save_module", "Save blocks (indices, box or all) of the open blueprint as a new module. Dock points are detected automatically (prefers conveyors, connectors, merge blocks on each side).",
            json!({ "grid": grid, "indices": { "type": "array", "items": { "type": "integer" } }, "from": cell(), "to": cell(), "all": { "type": "boolean" },
                    "name": { "type": "string", "description": "folder/blueprint name, unique" },
                    "kind": { "type": "string", "enum": ["cockpit", "drive", "hull", "cargo", "power", "other"] },
                    "name_de": { "type": "string" }, "name_en": { "type": "string" } }), &["name", "kind"]),
        tool("place_module", "Insert a module into the open blueprint (one undo step). 'min' is the min corner of the (rotated) module box; forward/up rotate the module like a block.",
            json!({ "id": { "type": "string" }, "grid": grid, "min": cell(), "forward": dir("default Forward"), "up": dir("default Up") }), &["id", "min"]),
        tool("list_planets", "Planets for analyze_physics (id, surface gravity, atmosphere).", json!({}), &[]),
        tool("analyze_physics", "Flight check like the SE Designer physics tab: mass, thrust and acceleration per direction, lift-off gravity, hover, power, gyros, issues.",
            json!({ "planet": { "type": "string", "description": "planet id; omit for space" },
                    "altitude_m": { "type": "number", "default": 0 }, "cargo_kg": { "type": "number", "default": 0 },
                    "up": { "type": "string", "enum": ["forward", "backward", "up", "down", "left", "right"], "default": "up", "description": "ship side facing away from the planet" },
                    "kind": { "type": "string", "enum": ["ship", "rover", "station"] } }), &[]),
        tool("save_blueprint", "Overwrite the opened local blueprint (backup first, the game cache file is deleted).", json!({}), &[]),
        tool("save_blueprint_as", "Save as a new local blueprint in the game's blueprint folder (folder name from the name).",
            json!({ "name": { "type": "string" } }), &["name"]),
    ]
}
