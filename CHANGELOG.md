# Changelog

English · [Deutsch](CHANGELOG.de.md)

## 0.29.0 – Cut, move arrows, overwrite, tidier toolbar (2026-12-10)

### Editing
- **Cut** (Ctrl + X or right-click): copies the selection and removes it in one undo step. Wheels go along with
  their suspensions.
- **Move with arrows:** the **Move** button (toolbar or right-click) shows three arrows at the selection (X red,
  Y green, Z blue). Drag an arrow to move the blocks cell by cell; releasing applies it as one undo step, Esc ends
  the tool. G and the arrow keys still work.
- **Overwrite when moving or pasting:** blocks in the way no longer stop you. They are shown orange, and before
  anything is replaced you are asked („N existing blocks will be replaced“). „Don't ask again“ works for this session
  or for good and can be switched back on in the settings. Replacing plus moving or pasting is one undo step.
- **Paste next to the ship:** if the mouse points into empty space while pasting, the copy floats on a plane at the
  height of the ship (Page Up/Down moves the plane) and can be placed there without a mount point – then push it to
  the ship with the arrows. When saving, SE Designer warns about loose parts: in the game they break off as soon as
  a block in the grid is removed.
- **The paste preview shows the real block models**, rotated and mirrored as they will be placed.

### Mirroring
- New **Mirror on** menu with the axis at the top: **Mirrored copy** puts the mirrored selection in your hand as a
  preview (click places it, N mirrors it again), **In place** and **At mirror plane**.
- Without a selection, Mirrored copy takes what you already copied. With a copy in hand the menu offers
  **Mirror copy in hand**.

### Toolbar and block bar
- The toolbar is sorted into groups: building tools, Edit (cut, copy, paste, delete, move), **Rotate around ▾** and
  **Mirror on ▾** menus. Tooltips show the keys.
- The block bar at the bottom can be resized by dragging its top edge (double-click: default height). A taller bar
  shows more rows of blocks instead of stretching them, and an open variant group no longer squeezes the cards.
- **Categories** button: a menu with all categories and their blocks. Picking a block opens its variant group in the
  bar.

### Updates
- Linux (deb/rpm): the update is installed right away (system password prompt) and SE Designer restarts. If you
  cancel, the package opens in the software center as before.
- Windows: the installer runs without the wizard and restarts SE Designer afterwards (untested).

## 0.28.0 – Mirroring copies, wheel suspension check (2026-12-08)

### Mirroring
- **Copy at mirror plane:** new button in the mirror bar. It puts a mirrored copy of the selection on the other side
  of the grid's mirror plane – handy if you forgot to turn on mirror mode. Without a mirror plane it mirrors at the
  grid's center.
- **N while pasting** mirrors the copied blocks or a module left ↔ right before you place them.
- Blocks that exist as a left and a right variant are swapped like in the game, including wheel suspensions with
  their wheels.

### Wheel suspensions
- While placing, and while the mouse is over a suspension or its wheel, a marker shows whether it is the right way
  up: green ✓, red ✗ (upside down), yellow ! (on its side). For several selected suspensions there is one summary.
  The **Suspension** switch in the view bar turns it off.

### Fixes
- Shift + drag without moving the mouse could place several large blocks at once.

## 0.27.0 – Replace blocks, drag rows and areas, grid list menu (2026-12-07)

### Building
- **Replace blocks** (Ctrl + H or right-click): choose the block to replace and the new block. Only blocks with the
  same size and grid size are offered, similar ones first (e.g. heavy armor of the same shape). Scope: whole
  blueprint, one grid or the selection. Mask: keep certain colors, protect the selected blocks, leave out grids. Hits
  are marked in the view; position, rotation, color and skin stay. One undo step.
- **Drag rows and areas:** with a block in hand, hold Shift and drag to place a row or an area at once. Occupied spots
  are skipped, one undo step.
- **Eyedropper:** key I or the context menu picks up the block under the mouse, rotated the same way.

### Grids
- **Right-click in the grid list:** rename the grid (with “use blueprint name”), set as main grid, hide/show, delete
  the grid. The grid name is separate from the blueprint name.
- Deleting all blocks of a grid now removes the grid too, so the blueprint can be saved again. Older sessions with
  empty grids get a **Remove empty grids** button.

### Controls
- **Ctrl + left mouse drag** pans the view. Shift + middle mouse pans again (it rotated before).
- Dragging across the interface no longer selects text by accident.

## 0.26.0 – Conveyor routes: tube type, through walls, branches (2026-12-05)

### Lay a conveyor route
- **Lay a conveyor route** now opens a window with options. The settings are remembered.
- **Tube type:** choose the straight piece and the curve from all matching conveyor tubes of the grid size (regular,
  reinforced, conveyor pipe), with the names from the game. DLC pieces only if you own the DLC.
- **Reinforced tubes:** choose where the open side points (towards the room, outwards, up or down).
- **Go through walls** (off by default): armor blocks in the way are replaced by reinforced conveyor tubes, but only if
  the route gets much shorter. Windows, slopes and functional blocks are never replaced.
- **Branches:** where a new line meets a tube, it becomes a T junction or, if needed, a conveyor junction.
- **Several targets:** select a start block and any number of targets; each target is connected to the nearest point
  of the line. Everything is one undo step.
- If a room is no longer airtight afterwards, a note points to the Air tab.

### Wiki
- English start page, more detail on the Air page and on laying conveyor routes, with screenshot and GIF.

## 0.25.0 – Heading, view alignment, main grid (2026-12-05)

### Heading and main cockpit
- **Heading** button: a hologram arrow on the build pad shows which way is forward for the physics (main cockpit,
  otherwise the first cockpit).
- If several cockpits face different directions and none is the main cockpit, a hint points this out. The main cockpit
  can be set right from there. The hint can be turned off (also in the settings).
- Passenger seats and other seats without ship control no longer decide which way is forward.

### Align the view
- Blueprints with several grids no longer stand on end: the view now follows the main cockpit or the largest grid
  instead of the first grid in the file. Selectable in the toolbar (automatic, largest grid, cockpit, first grid). Only
  the view turns, the file stays unchanged.

### Set the main grid
- Under **Grids**, any grid can be made the **main grid** (first grid), e.g. the station instead of a small ship.
  Everything attached stays. Afterwards “Save as” opens with its name, leaving the original unchanged.
- The blueprint list now takes the size (Large/Small) from the main grid, as it already did for “station”. Other sizes
  are shown in brackets, e.g. “Large (+ Small)”.

### Fixed
- After opening another blueprint, the dimensions of the previous one stayed on screen.
- After switching the language, the block names in the hotbar stayed in the old language.

## 0.24.0 – AI integration, key bindings, fly mode, logs (2026-12-05)

### AI programs (MCP server)
- SE Designer is now also an **MCP server** (Model Context Protocol). AI programs such as Claude Code can open or create
  blueprints, search and place blocks, fill boxes (optionally hollow), delete, paint, undo, check the physics, use
  modules and save. The same rules as in the editor apply: mount points, My DLCs, backup before overwriting, only local
  blueprints are overwritten.
- **Live:** Settings → MCP server for AI programs (off by default, 127.0.0.1 only, port 47863). The AI builds on the open
  blueprint, the view follows immediately, Ctrl+Z undoes its changes. It discards unsaved changes only when explicitly
  asked to.
- **Without a window:** `se-designer --mcp` edits the files directly. The settings card shows ready-made commands; see
  the wiki page “MCP server” for details.

### Key bindings
- New **Key bindings** tab: rebind every editor action (up to two keys), duplicates are marked red, reset per action or
  all at once. Hints in the editor always show your own bindings.
- Mouse: swap pan and zoom between Shift and Ctrl + middle button, Alt + left can be turned off.

### Fly mode
- **Shift + Space**, like in Blender: fly through large stations with W/A/S/D, Space/C up and down, the mouse looks
  around, the wheel sets the speed, Shift flies faster.
- Click, Enter or Shift + Space again stays there, Esc or right-click jumps back. All fly keys can be rebound.

### Logs and bug reports
- **Logs** button at the top: app log, a separate log of AI calls, and crash reports – live, with filter, copy and open
  folder. After a crash, SE Designer offers the report on the next start.
- **Create bug report** collects everything in one file (your home folder becomes `~`). **Report on GitHub** and
  **Suggest an idea** open the matching page in your browser.

### Modules
- R/F/V now really rotates a module while placing it; the docking point that then faces the surface docks. Tab picks
  another point, D turns docking off (place freely at the surface).
- Modules can have a German and an English name.

### Fixed
- On start, the editor briefly accessed settings that were not loaded yet.

## 0.23.0 – Shipyard features (2026-12-05)

### Physics
- Issue list in red (fails in the game) and yellow (tight): no power source, no thrusters, no upward thrust, thrust not
  or barely enough on the planet, too few gyros, no cockpit, hydrogen thrusters without a tank, atmospheric thrusters
  without air, ion thrusters in dense air, no landing gear. Stations are only checked for power.
- Lift-off: the strongest gravity in which the ship still lifts off – without and with air. Demand marker on the upward
  thrust bar. Blueprint PCU.
- **Adjust joints:** rotors and hinges (degrees) and pistons (meters) can be set in the Physics tab; everything attached
  moves along, mass, center of mass and inertia are recalculated. Docked ships can be left out of the calculation.
- Thruster flames are checked against the real shape of the blocks (including slopes) instead of full cubes.

### New blueprints
- **New** (blueprint list, editor, Ctrl+N): name, kind (spaceship, vehicle, station), grid size, description and
  thumbnail. A station is created as a static grid. Description and thumbnail can be changed later under Properties,
  also “From view”.
- The Physics tab only shows what fits the kind (station without thrust and lift-off, vehicle with wheels).

### Modules
- A selection can be saved as a **module** (right-click → “Save as module …”): name and kind (cockpit, drive, hull,
  cargo, power, other). A module is a normal blueprint in SE Designer's data folder.
- Docking points are detected (preferably on conveyor, connector and merge blocks) and can be set or removed by
  right-clicking a face in the opened module.
- Bar at the bottom with a **Blocks / Modules** switch; click a card to place it, the orange docking point docks to the
  face under the mouse. Cards show mass, PCU and components.

### Views
- **Function:** blocks colored by their job (weapons, power, propulsion, logistics, production, control, armor),
  following the build menu categories of the game, with a legend.
- **Conveyor network:** blocks colored per network, unconnected ones red, gaps (wrong rotation, small vs. large) as red
  dots.
- More ranges when a block is selected: antenna and beacon broadcast range, ore detector, gravity field, turret target
  range.
- Large blueprints load simpler model levels (LOD); the threshold is in the settings.

### Building
- **Subgrids:** add rotor, hinge and piston heads, detach, split the selection into its own grid, weld two grids
  together.
- **Lay conveyor route:** select two blocks and SE Designer lays the shortest free route with correctly rotated tubes
  and curves.

### Other
- **Work state across restarts:** on start, SE Designer reopens the last blueprint with its undo history and unsaved
  changes (Settings → On start). If the file was changed elsewhere in the meantime, the file wins.
- **Mod names from the Workshop:** mods without a name fetch it from Steam at the press of a button; stored offline
  afterwards.

## 0.22.0 – Shipyard look, block bar at the bottom, Blender controls

Includes 0.21.1, which was not released separately.
- New look inspired by the SE2 prototype “Virtual Shipyard”: night blue, fine cyan lines, orange accents; 3D view with a
  blue grid, round build pad and a frame with corner marks and sizes in meters (“Dimensions” button).
- Block selection as a bar at the bottom: tabs with counts, paging (also mouse wheel), numbered cards with picture, name
  and size or variants; keys 1–9 pick a card. The former hotbar is now the “Hotbar” tab. Ctrl+B hides the bar.
- Blender controls: Ctrl + middle button zooms, Alt + left replaces the middle button; numpad 2/4/6/8 orbits in 15°
  steps, 9 opposite side, +/− zoom; A / Alt+A select all/none, Shift+A add block (search), Shift+D duplicate. The right
  mouse button opens a context menu instead of deleting; while placing it cancels.
- G moves the selection with the mouse (preview), X/Y/Z locks an axis, click/Enter confirms, right-click/Esc cancels.

## 0.21.1 – Safe zone settings, settings page

- Safe zone: shape (sphere/box), radius (10–500 m) and width/height/depth (10–1,000 m) in the properties, stored in the
  block like the game does. New zones start with the default radius of 10 m.
- Settings as cards across the full width.
- Readable error messages instead of codes, e.g. “That no longer fits – the inventory is full (5.2 / 5.0 L)”.

## 0.21.0 – Ranges and clean uninstall

- Sensor: detection area as a blue box when the sensor is selected; grows while you adjust the ranges.
- Safe zone: zone as an orange sphere or box.
- Drill: mining area in front of the drill head (left-click and right-click mode) and ore detection.
- Version and updates in the settings: shows the version, checks GitHub for a newer one (can be turned off at start)
  and installs it – the AppImage replaces itself and restarts, .deb/.rpm open in the software manager, on Windows the
  installer starts. “Update x.y.z” hint in the header.
- “Remove SE Designer completely” in the settings: lists and deletes all folders SE Designer created; blueprints and
  game files stay untouched.
- All own data now lives under the app ID `de.marcel.sedesigner` (existing settings move on first start).

## 0.20.0 – Loading screen

- Splash screen at start showing what is being loaded (mods, blueprints, game data).
- Thin progress bar at the top while something loads (game data, blueprint, 3D models with progress).

## 0.19.0 – Open ideas list

- Orthographic view: numpad 5 or the “Ortho” button.
- Block catalog with block pictures; list of overrides per mod.
- The Physics tab remembers planet, altitude, cargo etc. per blueprint, and shows a chart of upward thrust and weight
  over altitude.
- Build guide step by step: “From the ground up” (for stations) and “Only via mount points”; arrows for front/up on the
  current block; progress “Built up to here” remembered per blueprint.
- Blueprint list: block count, grid size, ship/station, required DLCs and unknown blocks per card; filters for grid
  size, ship/station and “Only with my DLCs”.
- Physics: cargo also in cockpits, connectors and drills; more power consumers (lights, refineries, assemblers, doors,
  jump drives …) with peak and idle demand.
- Air: oxygen tanks per grid; how many fills or airlock cycles full tanks provide per room.
- Script editor with C# syntax highlighting, line numbers, search (Ctrl+F) and indentation.
- 3D preview with the real model in the catalog and when hovering a tile; real models with normal maps; hidden inner
  armor cubes are skipped for speed.
- Packages for Linux (.deb, .rpm, AppImage) and Windows (.exe, .msi) for every new version.

## 0.18.0 – Look inside

- “Cut” button or H: hides blocks of a grid beyond a plane – above, below or only this layer, along X, Y or Z.
  Page Up/Down steps layer by layer.
- Clicks and box selection go through hidden blocks; physics, air, build guide and saving still see all blocks.
- Hidden blocks optionally as a transparent outline; count of hidden blocks and “Show all”.

## 0.17.0 – All block settings

- The “Terminal” section shows all settings of a block like in the game: order, label (game localization), limits,
  default; changes are marked, “↺” resets. 183 settings in 59 block types, including lights, spotlights, color pickers,
  projector offset and rotation, rotor/hinge limits in degrees, gyro override in RPM, sensor ranges, timer delay and
  more.
- Missing fields are created where the game stores them; several identical blocks can be edited together.
- Smaller fixes to the block selection and windows (slim scroll indicator, collapsible properties with memory).

## 0.16.0 – Block selection and sidebars (2026-11-29)

- Block selection like the G menu: vertical tabs with icons (search, recent, own categories, game categories), tile size
  slider, mouse wheel cycles variants.
- Customize: reorder blocks and tabs by dragging, own categories, hide tabs, reset; drag blocks onto the hotbar.
- Left and right sidebars collapsible (button at the edge, Ctrl+B / Ctrl+Shift+B), width adjustable.

## 0.15.0 – Inventory (2026-11-29)

- New “Inventory” section: contents with game names, amount, volume and fill level; production blocks with input and
  output.
- Add only what the block accepts in the game (reactor uranium, generator ice, refinery ore, turret its ammo …), change
  amounts, remove, “Fill up”; several blocks at once; undoable.
- Physics: cargo “Blueprint contents” uses the real contents.

## 0.14.0 – Mount points (2026-11-29)

- Blocks only attach where a mount point touches a matching mount point of a neighbor – like in the game. Otherwise the
  preview turns red and placing is refused.
- Green areas in the preview show where the block can attach (e.g. thruster only at the back).
- Mirror mode and paste check the same way; “Check mount points” switch for free design.

## 0.13.0 – Mirror mode (2026-11-29)

- Mirror mode like in the game (M key, “Symmetry” switch): X/Y/Z planes per grid, on a cell or between two cells, set by
  number or by clicking a block.
- Placing, deleting, painting and pasting are mirrored on all planes (up to 8 copies, mirrored variants such as left and
  right suspensions with wheels); one undo step.
- The planes are stored in the blueprint like the game does.
- “Center of mass” overlay with labels and legend; the Physics tab shows how far the center of mass is from the middle.

## 0.12.0 – Gyroscopes and center of mass (2026-11-28)

- Physics, “Rotation”: gyro torque and power, times for 90°/180°, to top rotation speed and to stop per axis; “Target:
  180° in … s” shows how many gyros of each type are needed.
- Torque from off-center thrust per direction and whether the gyros compensate.
- Vehicles: height of the center of mass, tipping angles, whether the gyros can right the vehicle.
- “Center of mass” switch: center of mass, thrust centers as arrows and wheel contact points in the 3D view.

## 0.11.0 – Vehicles (2026-11-28)

- A suspension automatically gets its wheel (own grid, linked like in the game), also in the preview. Delete, rotate,
  move, mirror and copy take the wheel along.
- Suspension settings: height, strength, friction, power, speed limit, steering angle, propulsion/steering/brakes.
- Physics, “Vehicle”: load per wheel, drive, grip per surface, acceleration, steepest slope, holding with brakes, top
  speed with reason, power demand; formulas from the game code. Warning when a wheel lifts off.

## 0.10.0 – Editor comfort (2026-11-28)

- Move the selection with the arrow keys (direction follows the camera), Page Up/Down = up/down.
- Name several blocks at once (“Thruster {n}”), turn them on/off and set them together.
- Terminal settings: thrust override, light color/radius/intensity/blinking, LCD text and font size.

## 0.9.0 – Preview, flames, painting (2026-11-28)

- While placing, the preview shows the real model in the chosen rotation (green/red), thrusters with their flame area.
- “Flames” switch: damage area of all thrusters; the Physics tab warns when flames hit own blocks.
- New “Paint” tool (P): game color palette (14 slots), eyedropper by right-click, skins with real textures (DLC skins
  only with the DLC), paint the selection, select same color.

## 0.8.0 – Airtightness and vents (2026-11-28)

- New “Air” tab: airtight rooms with volume, vents, fill and drain time, airlocks with cycle time.
- Leaking vents with the leak location; clicking highlights the room or leak path in the 3D view.
- Rules like in the game (IsAirTight, mount points, door types); “Doors open” switch.

## 0.7.0 – Real block models (2026-11-28)

- The 3D view shows the real models of the game and mods with textures and paint color. “Models” switch in the toolbar.
- Armor blocks are assembled from side plates like in the game (cubes, slopes, corners, rounded shapes).
- Doors and other blocks with moving parts show their subparts.

## 0.6.0 – Block settings and scripts (2026-11-28)

- Edit a block's name and Custom Data.
- Programmable blocks: view, edit, load from file, save to file and clear the script; default argument; optionally clear
  the stored script state. Running scripts is not supported.
- Groups: show, create from the selection, add/remove blocks, rename, delete. List of all programmable blocks.
- Everything with undo/redo and saved losslessly.

## 0.5.0 – Build guide (2026-11-28)

- New “Build guide” tab: layer mode (axis and direction selectable) and step mode (build order from the core outwards).
- Bill of materials for a layer, grid or the whole blueprint: components, ingots and ore – with the world's assembler
  efficiency, refinery and yield modules.
- Export as a standalone, printable HTML file with pictures per layer.

## 0.4.0 – Physics (2026-11-28)

- New “Physics” tab: planet (including mod planets) with diameter, altitude, cargo and direction away from the planet.
- Thrust, TWR and acceleration in all 6 directions relative to the main cockpit; thruster efficiency by air density.
- Traffic light (enough / tight / not enough), hovering at the chosen altitude and maximum hover altitude.
- Power (generation vs. demand idle, hovering and at full load, battery runtime) and hydrogen (L/s, tanks, flight
  time).
- Assumptions and formulas shown openly; all values from the game files and game code.

## 0.3.2 – Editor layout and block selection (2026-11-28)

- Editor laid out like other 3D editors: toolbar with icons, side panels with headings, status bar, axis indicator,
  Ctrl+S saves.
- Block selection like in the game: block pictures, build menu categories, variant groups in one tile.
- Hotbar with 9 slots (keys 1–9) and “recently used”.

## 0.3.1 – Editor after feedback (2026-11-28)

- Editor as its own tab; “Blueprints” is an overview with large thumbnails.
- Pan the camera with Shift + middle mouse button.
- Floor grid stays visible and grows with the blueprint; blocks sit inside the grid cells.

## 0.3.0 – Editor (2026-11-27)

- Place blocks (palette with search, green/red preview, R/F/V rotate), delete, rotate, mirror, copy and paste – also
  between blueprints.
- Undo/redo, selection by click, Shift, box and Ctrl+A. New empty blueprint (large or small grid).
- DLC blocks can only be placed if the DLC is listed under “My DLCs”.
- Camera like in Blender (middle mouse button, numpad views, center selection).

## 0.2.0 – Load, show and save blueprints (2026-11-27)

- Blueprint list (local and Workshop) with thumbnails and search.
- 3D view with placeholder boxes in the right size, position, orientation and color; all grids including subgrids.
- Lossless saving: unchanged parts stay byte for byte identical. Automatic backup first, the game's cache file is
  deleted afterwards. Workshop blueprints only via “Save as”.
- DLCs: “My DLCs” with a suggestion, DLC markers in the catalog and in blueprints.

## 0.1.0 – Reading game data (2026-11-27)

- Read blocks, components, recipes and planets from the game and mods, like the game does: all `.sbc` files, the game
  first, then mods in load order, later ones override earlier ones.
- Localization from the `.resx` files of game and mods (German/English, falling back to English).
- Block catalog with search, filters and details; mass from the components.
- Mods: enable, order, take the mod list from a save, names from saves, marking of mods with C# scripts.
- Settings: language without restart, paths detected automatically (Steam libraries, Proton) and overridable.
