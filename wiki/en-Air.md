# Air

**Air** tab on the right of the editor. SE Designer checks whether your rooms hold air and shows leaks right in the
3D view, without starting the game.

![Air](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/en/luft.png)

## What you see

At the top there is a status for the whole blueprint:

- **Airtight** (green): every vent is in a closed room.
- **Leaking** (red): at least one vent is connected to the outside.
- **No air vents**: nothing to check.

Below it is a line such as "2 rooms · 3 vents in sealed rooms · 1 leaking", then the **oxygen tanks** of each grid
with their total capacity.

### Leaking vents

Every vent that is connected to the outside gets an entry marked ⚠:

- **Leak at cell x, y, z, direction …**: the last cell of the ship on the shortest path from the vent to the
  outside, and the direction in which the air escapes.
- **Click the entry** to color that path red, so you can see right away where the gap is. Click again to remove
  the highlight.

Common causes are gaps in the hull and blocks without airtight sides (e.g. the full LCD block or recessed lights).

### Sealed rooms

Every closed room gets its own entry. Click it to highlight the room in the view. For each room you see:

- **Cells and volume**, number of vents and doors on the room
- **Fill / drain**: how long the vents need (volume ÷ total vent capacity)
- **Oxygen per fill** and **how many fills** full tanks provide
- A warning if one fill needs more than a single tank holds
- **No air vent in this room** if the room is sealed but never gets air

### Airlocks

A small room (at most 12 cells) with at least two doors, one of them leading outside, is detected as an
**airlock**. SE Designer shows how long one airlock cycle takes (drain + fill) and how many cycles the tanks provide
if the air is lost each time. If the room is drained first, the air goes back into the tanks.

The 12-cell limit is SE Designer's own definition, not a value from the game.

## Doors open or closed

By default all doors count as **closed**. Tick **Assume doors open** to check what happens when every door is
open, for example whether an airlock still separates the main room.

Which side of a door seals follows the game:

- Regular door: front and back
- Sliding door: front only
- Hangar door: front and back

## Rules and assumptions

The rules can be expanded at the bottom of the tab. In short:

- A block is **airtight** if its definition has `IsAirTight`; otherwise each side that is fully covered by a mount
  point seals. This is how the game does it.
- **Each grid is its own air system.** Connectors, rotors and pistons do not join rooms, just like in the game.
- **Fill time** = volume ÷ vent capacity from the game data. For **draining** SE Designer assumes the same
  capacity. Power, tank level, oxygen generators and weather are not taken into account.
- Blocks without a definition (e.g. from missing mods) count as **leaking**.

The check is still new. If something behaves differently in the game, please report it as an
[issue](https://github.com/Marcel1853/se-designer/issues).
