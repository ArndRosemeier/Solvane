# The Inverted Arch

One optional passage in the [Palace of the Thirteenth Hour](../../docs/dungeons/thirteenth-hour-plan.html#gravity).
The test room runs on its own. It opens no campaign, changes no save and gives no quest credit.

From the Solvane checkout, run `cargo run --locked -p thirteenth_hour`. The room has no audio.

Walk straight ahead with **W**. The gallery turns up the wall and then folds back overhead.
Approach the violet spoon in the middle of the far window and press **F**. Press **Q** to
turn around, follow the gallery back and press **F** at the sun. The two window signs
stay in place. The objective at the top of the screen records who has the spoon.

| Control | Action |
| --- | --- |
| WASD or arrows | Walk, strafe or back out partway through either bend |
| Hold right mouse | Look around |
| Space | Jump away from the surface underfoot |
| Hold V | View the whole arch from outside. The orange dot follows the walker. |
| Q | Turn around and level the view |
| R | Reset the walk and the spoon |
| Esc | Exit |

## What the walk tests

The same two 5 m quarter circles and a 6 m straight wall define the field, collision
mesh and architecture. The upper landing is 16 m above the lower one. Only the test
walker receives the field, and only inside the room. Movement follows the character’s
local up. The camera looks 2.7 m ahead into each turn. The overview changes the view
while the same body continues to walk.

A sharp corner could turn the capsule upside down with its feet still on the floor.
The check therefore compares feet to the measured surface and checks the local normal.
Pushing into the glass end stop also exposed an automatic climbing grab that lifted the
character off the ceiling. Hand-climbing is off in this all-glass room. Preserve ordinary
climbing elsewhere when integrating it into Solvane.

## Repeat the checks

`cargo test --locked -p thirteenth_hour` checks ownership of the field, a continuous
round trip, backing out after stopping on each bend, reset and a ceiling jump at the
window. The airborne walker cannot take the spoon.

For a muted GPU check, use a fresh output folder on the scratch drive. These commands
run from the repository root in PowerShell.

```powershell
$env:CARGO_TARGET_DIR = 'D:\Workspace\Solvane-Film\Production\build'
$env:TEMP = 'D:\Workspace\Solvane-Film\Production\tmp'
$env:TMP = $env:TEMP
$env:SOLVANE_MUTE = '1'
$env:ENGINE_VERIFY = Join-Path $env:TEMP ('arch-' + (Get-Date -Format yyyyMMdd-HHmmss))
New-Item -ItemType Directory -Path $env:ENGINE_VERIFY | Out-Null
$env:ENGINE_HITCH_LOG = Join-Path $env:ENGINE_VERIFY 'hitch.log'
$env:ENGINE_VERIFY_FRAMES = '1350'
$env:ENGINE_VERIFY_SHOTS = '35,180,245,310,415,525,615,660,820,1100,1290,1340'
cargo run --locked -p thirteenth_hour
```

Use a fresh shell for manual play. In the automatic run the walker goes forward,
takes the spoon, pauses, turns around and returns. Check all three results in
`report.json`. Look at 180 and 415 for the bends, 615 for the upper window, 820
for the reverse bend, 1290 for the return and 1340 for the side view.

## Ada's room

The far window stands open in the palace: behind it is the room where Ada lives on all six
sides. `room.rs` is its ground (24 m across, floors joined by curves of 5 m, down is always
the nearest wall), `home/` what one sees of it, and
[`data/looks/ada_room.json`](../../data/looks/ada_room.json) where each of her things stands,
one to a line. A place on a side is `[to the right, ahead]` in metres from its middle, as
somebody sees it who stands there.

Look at it alone. With `HOUR_ROOM=1` one walks it (WASD, right mouse button, Space), and

```bash
HOUR_ROOM=1 HOUR_SKY=18.4 HOUR_HOLD=5 \
HOUR_VIEWS="entrance:0,-10.6,1.75>entrance:0,2,4;floor:-4.5,-5,2.1>floor:1,2.5,0.7;-34,16,-22>0,2,1" \
ENGINE_VERIFY=/tmp/ada ENGINE_VERIFY_FRAMES=15 ENGINE_VERIFY_SHOTS=4,9,14 \
xvfb-run -a cargo run --locked -p thirteenth_hour
```

shoots it from any place: `<side>:<right>,<ahead>,<high>` stands on a side (`entrance`, `floor`,
`north`, `south`, `west`, `east`), three bare numbers are metres from the room's middle.
`HOUR_FILM=<file>` plays the game's own camera instead, a line a frame from `HOUR_FROM` on.
The file is written by the game's test:
`HOUR_FILM_TO=<file> cargo test -p solvane_game -- --ignored film_the_walk_round_adas_room`.

How one walks there:

- **Which way is ahead is carried along**, never worked out from the up alone: any such
  rule has a direction in which it spins. Engine's `walking_frame` gives a plain frame for
  each up, and `carried` is what the heading must be turned by when the up changes.
- `room::ROOM` is Engine's `RoundedRoom`: a place, its up and a heading on each of the six
  sides. `ArchSite` adds the arch and the passage and is the `WalkSurface` the game gives to
  the world. `tour.rs` walks: right round, over corners where three curves meet, back out of
  a curve, strafing, and jumps from every side and in the middle.
- What one walks on has no edges. Carpets, gold bands and window leads lie within a
  centimetre of the floor and have no bodies, and what stands about is met by boxes.
- `cargo test -p thirteenth_hour -- --ignored a_walk_past_all_she_owns` (5 s) loads every
  model, looks for faces that look the wrong way and walks the whole round among her things.

The pictures it was built against are in [`reference`](reference/README.md).

## In Veridia

The branch leaves the bowl landing to the west. The gallery and the two stair
routes remain open. The game gives `ArchSite` to the
world once (`World::add_walk_surface`), and every character in it walks there.
The window is open there and leads into Ada's room (`game/src/towns/palace/ada_room.rs`).
The calibration’s spoon game stays here. In the palace, turning over the bowl
earns personal credit for the optional objective in The Short Way Round.

See [Testing](../../docs/TESTING.md) for the full traversal. For a check of the
architecture alone, use the [sights example](../sights/README.md) with
`SIGHT=thirteenth_hour`. Use the live game to judge actor scale, visibility
in different weather, camera comfort and guest behaviour.
