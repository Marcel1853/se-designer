# Physics

**Physics** tab on the right of the editor. Choose planet, altitude and cargo – SE Designer calculates with the values
from the game data:

- mass, centre of mass, thrust and acceleration per direction, traffic light “enough / tight / too weak”
- hovering: throttle, maximum hover altitude, chart of upward thrust against weight over altitude
- power (generation, thrusters, other consumers as stated in the definitions), battery and hydrogen run time
- gyroscopes: how fast the ship turns and whether there are enough gyros
- rovers: wheels, slope, top speed
- “centre of mass” overlay in the 3D view

![Physics](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/en/physik.png)

Missing values (e.g. with mods) are shown as a note – nothing is guessed.

## Which way is forward?

“Forward” (forward thrust, driving direction of rovers) comes from the **main cockpit** (“Main cockpit” checkbox in the
terminal). Without one, the first cockpit or remote control on the main grid counts, otherwise the grid axes. Passenger
seats and other seats without ship control do not count.

- **Heading** button in the toolbar: a hologram arrow on the build pad shows what the physics treats as forward, with
  the cockpit's name. If it faces up or down, the arrow stands upright at the edge.
- If several cockpits face different directions and none is the main cockpit, the hint **“Which way is forward?”**
  appears. Pick a cockpit there, jump to it with **Show** and check the box with **Set as main cockpit** (it is removed
  from the others; Ctrl+Z undoes it).
- **Don't show this hint again** turns it off; turn it back on under Settings → “Show a hint when it is unclear which way
  is forward”.

## Joints and docked ships

If the blueprint has rotors, hinges or pistons, **Adjust joints** sets them to another angle or extension. Everything
attached moves with them, and the centre of mass and inertia are recalculated. **Leave out docked ships** drops grids
that are not connected to the first grid through joints.

## Issues and lift-off

At the top of the physics tab are the **issues**: red where the ship would fail in the game (e.g. no power source,
no upward thrust, no gyros), yellow where it is tight. **Lift-off** shows the strongest gravity in which the ship still
lifts off – without air and in air. The white mark in the “up” bar shows how much thrust the weight needs. The
blueprint's **PCU** is listed with the mass.
