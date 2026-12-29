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

## In Veridia

The branch leaves the bowl landing to the west. The gallery and the two stair
routes remain open. The in-game walk uses `ArchSite` and `Visit::update` with
the game's own character and checks for an existing gravity field before mounting.
The calibration’s spoon game stays here. In the palace, turning over the bowl
earns personal credit for the optional objective in The Short Way Round.

See [Testing](../../docs/TESTING.md) for the full traversal. For a check of the
architecture alone, use the [sights example](../sights/README.md) with
`SIGHT=thirteenth_hour`. Use the live game to judge actor scale, visibility
in different weather, camera comfort and guest behaviour.
