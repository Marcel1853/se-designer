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

SE Designer lays conveyor tubes between two blocks for you, straight pieces and curves rotated to fit.

1. Click the first block, then **Shift-click** the second. Both must be in the same grid.
2. Right-click and choose **“Lay a conveyor route between the two blocks”** in the context menu.
3. Done: the route is placed as **one undo step** (Ctrl+Z removes all of it at once).

![Lay a conveyor route](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/en/f%C3%B6rderweg.gif)

How SE Designer does it:

- **Free ports only:** a conveyor port counts as free if the cell in front of it is empty. If everything on a block
  is already connected, there is no starting point there.
- **Same kind:** small ports are only joined with small ones, large with large. If both blocks have both kinds
  free, SE Designer takes the shorter route.
- **Shortest free path:** the search goes through empty cells, up to 3 cells outside the current blueprint.
  Existing blocks are never built over or replaced.
- **Parts:** on large grids "Conveyor Tube" and "Curved Conveyor Tube", on small grids "Small Conveyor Tube" and
  its curved version. Reinforced conveyor tubes and the other tube types are not used yet. The route gets the color
  of the first block.
- **Walls stay in place:** if a wall is in the way, the route goes around it through free cells, if necessary along
  the outside of the ship. If there is no free path, you get the message.
- If no route is found, you get a message and nothing changes.

The feature does not add **branches** (T junction, conveyor junction) on its own. To branch off an existing line,
put a T junction (“Conveyor Tube T Junction”) or a Conveyor Junction there yourself. That block then has a free port,
and you can lay a new route from it.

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

## Keys and mouse (Blender controls)

These are the defaults. The **Key bindings** tab lets you rebind every action (up to two keys, duplicates are marked
red) and the mouse: swap pan and zoom between Shift and Ctrl + middle button, turn Alt + left on or off. Hints in the
editor always show the current bindings.

| Key | Action |
|---|---|
| Middle mouse / Alt + left | rotate view |
| Shift + middle mouse | pan |
| Mouse wheel | zoom |
| Left / Shift + left / drag | select / add / rectangle |
| Ctrl + middle mouse | zoom |
| Right | context menu (while placing: cancel) |
| G, then X / Y / Z | move the selection with the mouse, lock an axis (click/Enter applies, right click/Esc cancels) |
| A / Alt + A / Shift + A | select all / none / add block (search) |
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
