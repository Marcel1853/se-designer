# Editor

Click a blueprint in the **Blueprints** tab to open it. In the middle the 3D view with frame and dimensions, on the
right properties, physics, build guide and air, at the bottom the **block picker** as a bar: tabs (hotbar, search,
recent, custom and game categories) with counts, numbered cards (keys 1–9), paging with the arrows or the mouse wheel.
Right-click a card to pin the block to the hotbar.

## New blueprint

**New** (blueprint list, editor bar or Ctrl+N) opens a window: name, kind – **ship**, **vehicle** with wheels or
**station** (fixed base) – and grid size. The kind decides what the physics tab shows: a station only mass and power,
a vehicle its wheels, and flight values only once thrusters are attached. Change it under properties. A description and a preview image can be added too (choose an image or “From view” under properties →
blueprint; written as `thumb.png` on save).

## Continue after a restart

On start SE Designer reopens the last blueprint – with undo/redo and all unsaved changes (even after a crash). If the
file was changed elsewhere in the meantime, e.g. saved in the game, the file wins and the status bar says so. Under
**Settings → On start** you can switch this to “only reopen the blueprint” or “open nothing”.

## Modules

Reuse your own parts: select blocks, right-click → **Save as module …**, pick a name and kind. At the bottom,
**Modules** switches the bar: click a card and the orange docking point docks to the face under the mouse (R/F/V: rotate –
the point then facing the face docks; Tab: another point, D: docking off, place freely; click: place). Right-click a card to open the module for editing – there, right-clicking a face
sets or removes a docking point. Modules are normal blueprints stored in SE Designer's data folder (`bausteine/`).

“Save as module …” is greyed out while nothing is selected or the selection spans several grids. So select first
(click, Shift+click, drag a box or Ctrl+A), then right-click one of the selected blocks.

## View by function

The **Function** button in the toolbar colours every block by its job: weapons, power, propulsion, logistics,
production, control, armour and other. The groups come from the game's build menu (mod blocks too, if the mod sorts them
there). The legend in the bottom left shows the counts; a click highlights one group, a second click shows all again.
While the view is on you see boxes instead of models.

## Conveyor network

**Conveyors** shows which blocks are connected through conveyor ports: every network has a colour (the largest is
green), unconnected blocks are red, blocks without conveyor ports are pale. Red dots mark gaps – a block with conveyor
ports sits in front, but none matches (wrong rotation, or a small line meets a large one). Click “Gaps” to select the
blocks. The check runs per grid; connectors, rotors and sorter rules are not considered.

## Lay a conveyor route

SE Designer lays conveyor lines for you: straight pieces and curves rotated to fit, with a T junction or conveyor
junction where needed, and through walls if you want.

1. Click the **start block**, then **Shift-click** the targets. All must be in the same grid. The order matters: the
   block you click first is the start.
2. Right-click and choose **“Lay a conveyor route …”** in the context menu.
3. In the window, set the tube type, open side and “Go through walls” (see below) and click **Lay**.
4. Done: the line is placed as **one undo step** (Ctrl+Z removes all of it at once). The status bar shows how many
   tubes, branches and replaced wall blocks there were.

![Lay a conveyor route](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/en/f%C3%B6rderweg.gif)

### Several targets and branches

- **Several targets:** with more than two selected blocks, SE Designer connects the start to each target in turn. Each
  target is connected to the **nearest point of the line** that is already there. Example: start in the north, targets
  in the west, east and south give a cross of conveyor lines with one click.
- **Branch:** where a new line meets a tube, that tube is swapped: a straight piece or curve becomes a **T junction**
  (“Conveyor Tube T Junction”) if it fits, otherwise a **Conveyor Junction**. A T junction becomes a conveyor junction
  if needed. If the old tube was reinforced, SE Designer prefers a reinforced piece as well.
- This also works later: click a tube of an existing line as the start, add the new target, lay. Branches are only
  made at selected tubes and at tubes being laid, never at other lines.

### The settings in the window

- **Straight piece / Curve:** all matching conveyor tubes of the grid size: regular, reinforced and the newer “Conveyor
  Pipe”, with the names from the game. DLC pieces only if you own the DLC (set under “My DLCs”). The default is the
  regular large or small conveyor tube. If the chosen type does not match the ports (small/large), SE Designer uses
  the default tube.
- **Open side of reinforced tubes:** reinforced conveyor tubes are open on one side (where you can see the tube) and
  closed on the others. You choose where the open side points: **towards the room**, **outwards**, **up** or
  **down** (up and down along the grid axes). If that is not possible, for example on a vertical tube, SE Designer
  picks another direction.
- **Go through walls** (default: off):
  - **Off:** the line only uses free cells. If a wall is in the way, it goes around it, if necessary along the outside
    of the ship. Existing blocks stay as they are.
  - **On:** armor blocks (1×1×1, airtight on all sides) in the way may be replaced by **reinforced conveyor tubes**.
    The line only goes through the wall if that makes the route much shorter. Windows, slopes and functional blocks
    are never replaced. The tube in the wall keeps the color of the wall block.

The program remembers the settings for next time.

### Air and rules

- After laying, SE Designer compares the air before and after. If a room is no longer airtight because of this, you
  get a note (details in the [[Air|en-Air]] tab). This happens, for example, when a line leads from inside to the
  outside, because tubes are not airtight on their port sides.
- **Free ports only:** a conveyor port counts as free if the cell in front of it is empty (or a replaceable wall when
  “Go through walls” is on).
- **Same kind:** small ports are only joined with small ones, large with large.
- **Shortest route:** the search goes up to 3 cells outside the current blueprint. If no route is found, you get a
  message and nothing changes.
- The line gets the color of the start block.

**Conveyor network** (see above) shows whether everything is connected in the end.

## Subgrids

Right-click the base of a rotor, hinge or piston: **Add top part** places the head as its own grid where the game puts
it, **Detach from top part** disconnects it (the grid stays). **Split … off as their own grid** turns the selection
into a new grid in the same position. With blocks from two grids selected, **Weld grid … onto grid …** makes the
second grid part of the first – this only works if both are on the same lattice.

## Ranges

When you select a single block, the view shows its range: sensor, safe zone, drill, antenna and beacon (broadcast
range), ore detector, gravity generator (box or sphere) and turret (targeting range). Large ranges (antennas up to
50 km) only show up when you zoom out.

## Align the view

The **Align** choice in the toolbar decides what the view's up and forward follow:

- **automatic** (default): the main cockpit if one is set, otherwise the largest grid. Stations with docked ships lie
  flat even if the first grid in the file is tilted.
- **largest grid**, **cockpit** (the cockpit that decides forward for the physics: it looks forward, its top is up) or
  **first grid** (as before).

Only the view turns, the file stays unchanged. The choice is kept across restarts.

## Set the main grid

The first grid is the blueprint's **main grid**. Station or ship and the size in the blueprint list follow it. If, for
example, a small ship comes first and the station after it, you can bring the station to the front: on the right under
**Grids**, click **Make main** on the grid you want. Everything attached (rotors, connectors, docked ships) stays;
Ctrl+Z undoes it.

Afterwards **Save as** opens with the new main grid's name, creating a new blueprint and leaving the original
unchanged. (Plain **Save** would overwrite the original – with a backup.)

**Getting rid of other grids:** if you delete all blocks of a grid, the grid goes with them (like in the game, one
undo step). This way you can, for example, take a ship out of a station: select everything else, delete it, and save
the ship as a new blueprint with “Save as”. The game does not save empty grids. If some are left over from an older
state, the grid list shows a **Remove empty grids** button.

**Right-click in the grid list** opens a menu for that grid: **Rename …**, main grid, hide/show and **Delete grid**
(with all its blocks; Ctrl+Z brings it back, the last grid stays). The grid name is separate from the blueprint name;
the game shows it e.g. in the terminal. In the rename window, one button takes over the blueprint name.

## Keys and mouse (Blender controls)

These are the defaults. The **Key bindings** tab lets you rebind every action (up to two keys, duplicates are marked
red) and the mouse: swap pan and zoom between Shift and Ctrl + middle button, turn Alt + left on or off. Hints in the
editor always show the current bindings.

| Key | Action |
|---|---|
| Middle mouse / Alt + left | rotate view |
| Shift + middle mouse / Ctrl + left | pan |
| Mouse wheel | zoom |
| Left / Shift + left / drag | select / add / rectangle |
| Ctrl + middle mouse | zoom |
| Right | context menu (while placing: cancel) |
| G, then X / Y / Z | move the selection with the mouse, lock an axis (click/Enter applies, right click/Esc cancels) |
| A / Alt + A / Shift + A | select all / none / add block (search) |
| I | **Eyedropper**: pick up the block under the mouse, rotated the same way (also in the context menu) |
| Shift + drag (block in hand) | place a **row or area** at once |
| Ctrl + H | **Replace blocks** (also in the context menu) |
| N (while pasting) | **mirror** the copy or module (left ↔ right) |
| R / F / V | rotate around Y / X / Z (Shift: reverse) |
| Ctrl + C / V, Shift + D, X / Del | copy / paste, duplicate, delete |
| Ctrl + Z / Y | undo / redo |
| M | symmetry mode (like in the game) |
| H, Page Up / Page Down | look inside: hide layers and step through them |
| Numpad 1 / 3 / 7 / 5 | front / right / top / orthographic |
| Numpad 2 / 4 / 6 / 8, 9, + / − | rotate in 15° steps, opposite side, zoom |
| Home | show all |
| Shift + Space | **Fly mode**: W/A/S/D fly, Space/C up/down, mouse looks, Shift faster, wheel = speed; click, Enter or Shift + Space again stays there, Esc/right-click jumps back |
| Ctrl + S | save (a backup is made first) |
| Tab / Shift + Tab, D | placing a module: next / previous docking point, docking on/off |

## Look inside

Press **H** or the “Cut” button to hide everything above (or below) a layer, e.g. the roof. Clicks pass through
hidden blocks, so you can keep building inside. Hidden blocks stay in the blueprint.

![Look inside](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/en/schnitt.gif)

## Placing

A block only holds where its mount points meet matching mount points of a neighbour – like in the game. The green
preview shows the mount faces. DLC blocks can only be placed if you ticked the DLC under **Settings → My DLCs**.

**Many blocks at once:** with a block in hand, hold **Shift** and drag with the left button. Along one axis you get a
row, diagonally an area – on the layer where the first block would go. The preview shows how many blocks are added;
occupied spots are skipped. Releasing places everything as one step (Ctrl+Z takes it back), Esc cancels.

**Wheel suspensions:** while placing, and while the mouse is over a suspension or its wheel, a marker shows whether it
is the **right way up**: green ✓ right way up, red ✗ upside down (the wheel would be on top), yellow ! on its side. If
the suspension is selected, all selected ones get a marker and one shared label, e.g. “4 × right way up · 1 × upside
down”. The reference is the build area below the blueprint. If you build suspensions the other way round on purpose,
turn the marker off with **Suspension** in the view bar.

## Mirroring

Forgot mirror mode? In the **Mirror on** bar (choose the axis):

- **in place** mirrors the selection at its own center, **copy − / +** puts the mirrored copy right next to it.
- **at mirror plane** puts the mirrored copy at the grid's mirror plane (set with **M**), e.g. the thrusters of the
  left side onto the right. Without a mirror plane on that axis, it mirrors at the grid's center.
- While **pasting** (a copy or a module), **N** mirrors left ↔ right as you are looking; press N again to undo it.

Mirroring works like in the game: blocks that exist as a left and a right variant are swapped for the other variant
(wheel suspensions including their wheel), and the orientation follows the game's mirror rules.

## Replace blocks

**Ctrl + H** or right-click → **Replace blocks …** opens a small window:

1. **Scope:** whole blueprint, one grid or the selection.
2. **Block to replace:** press the button and pick the block from the list of blocks in the scope. If the selection
   consists of a single block kind, it is already filled in.
3. **Replace with:** only blocks with the same size and grid size are offered (and only DLC blocks you own). Similar
   blocks come first, e.g. for light armor the heavy armor of the same shape.
4. **Do not replace (mask):** click colors that should stay, protect the selected blocks or leave out single grids.

The hits are marked in the view, with their count below. Position, rotation, color and skin stay; with the same block
kind (e.g. one cockpit for another) the name and settings stay too. Replacing is one step, Ctrl+Z undoes it. Drag
the title bar to move the window.
