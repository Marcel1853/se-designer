# MCP server (let an AI build)

SE Designer contains an MCP server (Model Context Protocol). With it an AI program such as **Claude Code**, Claude
Desktop or any other MCP client can open blueprints, search and place blocks, check the physics and save. It uses
the same logic as the editor:
- Mount points are checked, unless free placement is switched on.
- DLC blocks are only available if the DLC is ticked under **My DLCs**.
- Every change is one undo step.
- A backup is made before overwriting.

## Two ways

**Live with the running app** (recommended): switch it on under **Settings → MCP server for AI programs**. The AI
then builds on the blueprint open in the editor – you see every change right away in 3D and can undo it with
Ctrl+Z. The server is only reachable from your own computer (`http://127.0.0.1:47863/mcp`, port can be changed).
The settings card shows the ready-made command, e.g. for Claude Code:

```sh
claude mcp add --transport http se-designer http://127.0.0.1:47863/mcp
```

**Without a window**, when SE Designer is closed: `se-designer --mcp` runs the same server over stdin/stdout. It
edits the files directly and uses SE Designer's settings (game folder, active mods, blueprint folders, My DLCs).
The settings card also shows the exact program path:

```sh
claude mcp add se-designer -- "/path/to/se-designer" --mcp
```

## What the AI can do

| Tool | Purpose |
|---|---|
| `list_blueprints`, `open_blueprint`, `new_blueprint` | find, open or create a blueprint (ship, vehicle, station) |
| `search_blocks`, `block_info` | search blocks (game names, EN/DE), size, mount sides, mass, thrust |
| `place_blocks`, `fill_box` | place blocks; fill a box, optionally only the shell |
| `remove_blocks`, `paint_blocks` | remove and paint (by index, box or all), colors as `#rrggbb` |
| `undo`, `redo` | undo, redo |
| `blueprint_info`, `list_blocks` | overview and block list with position and orientation |
| `list_modules`, `save_module`, `place_module` | list modules, save the selection as a module, place a module |
| `list_planets`, `analyze_physics` | flight check like the physics tab: mass, thrust per direction, lift-off, power, issues |
| `save_blueprint_as`, `save_blueprint` | save as a new local blueprint or overwrite the opened local one (with backup) |

Only `<Blueprints>/local` is written – the folder the game shows as “Local”. Workshop blueprints are never
overwritten. The AI only discards unsaved changes in the editor if it explicitly asks to when opening
(`discard_changes`).

## Example

> “Build me a small large-grid ship: armor hull 7 × 3 × 9, cockpit at the front, ion thrusters in all directions,
> gyros and batteries. Then check whether it lifts off on Earth and save it as ‘AI Shuttle’.”

The AI searches blocks, places them, reads the issues from `analyze_physics` and fixes them.
