# World events, by themselves

`game/examples/fallen_star.rs` draws the fallen star on a quick mesh of the real downs: the streak, the
landing and the crater, with the game's own code (`game/src/events/`). It is ready in under a minute.
Judge shapes and light here; grass, paint and the voxel land in the game (cheat menu, World page).

```bash
cargo build -p solvane_game --example fallen_star
cd game && STAR_VIEWS="3@0,1.8,60>30,60,-120;40@9,3.2,17>0,-0.5,0" STAR_HOLD=12 STAR_HOUR=19.5 \
  ENGINE_VERIFY=/tmp/star ENGINE_VERIFY_FRAMES=24 ENGINE_VERIFY_SHOTS=10,22 \
  xvfb-run -a ../target/debug/examples/fallen_star
```

A view is `seconds since the star showed @ eye > target`, in metres from the middle of the crater.

## Concepts (2026-12-24, Meta Muse, `meta/muse-image-2`), from words alone

Each prompt began with "In-game screenshot of a realistic high-end fantasy RPG, third-person game camera
at eye height, rich natural detail, broken rock, no text, no HUD."

| Picture | What it teaches |
| --- | --- |
| `concept/crater.jpg` | A bowl of about 8 m with a low, broken rim of clods and snapped flat slabs. A man-high, jagged, pale blue splinter glows in the middle, with thin cracks of light round it. Thin smoke and embers. The grass is burnt outwards in rays. |
| `concept/streak.jpg` | A white-blue head low over the land at dusk, and a long trail that breaks up into sparks. |
| `concept/low_tide.jpg` | Wet rippled sand like a mirror, broken rocks hung with weed, the bare ribs of a wreck, a low sea cave under slabs. |
| `concept/migration.jpg` | One long braided column of horned cattle and horses in low sun, dust over it, wolves behind. |

## Reference (paint-over)

`reference/crater.jpg` repaints the example's view of the crater (`40@9,3.2,17>0,-0.5,0`) with the same model:
"Repaint this same frame, same camera, keep every shape", then the scorched crust, ash, glass and embers.
