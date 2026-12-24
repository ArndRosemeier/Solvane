# The Soot Mother, the first active volcano

The land is `areas/src/continent/volcano.rs` from `data/world/veridia/volcanoes.json`
(another volcano is another entry there and a place on `map.json`). The lava, the plume
and the fire are `game/src/volcano.rs`. Everything moves by the world's clock.

## Look at it

Alone, in a minute and a half, on a quick mesh of its land (no paint, plants or stones):

```bash
cd game && SCENE=volcano VOLCANO_VIEWS="300@0,3,-480>0,20,0;555@0,3,-480>0,60,0" VOLCANO_HOLD=30 VOLCANO_HOUR=15.5 \
  ENGINE_VERIFY=/tmp/volcano ENGINE_VERIFY_FRAMES=60 ENGINE_VERIFY_SHOTS=29,59 \
  xvfb-run -a ../target/release/examples/world_events
```

A view is `second of the world @ eye > target`, in metres from the middle of the lake, y over the
ground. She erupts for the first 40 seconds of every 540.

In the real land: `calibration/continent` with `CONT_VIEW=shot_list`, `CONT_FROM=soot_glass_spire`,
`CONT_TO=third_fire_circle` and `CONT_CLOCK` (the second of the world at the start).
The shape alone, without a GPU, in fifteen seconds: `land_grid -- 1540 7560 1800 3 <out>` and `tools/land_view.py`.

## Concepts (meta/muse-image-2, from the description alone)

Every prompt began: "In-game screenshot of a realistic high-end fantasy RPG, third-person game
camera at eye height, rich natural detail, broken rock, no text, no HUD, no characters."

- `approach.jpg`: the cone from the road below. `dusk.jpg`: an eruption at dusk.
- `rim.jpg`: the lake from the rim. `flow.jpg`: beside a lava stream.

What they teach: the rim is notched and the main stream leaves through the notch. The plume is
thick at the foot, leans with the wind and thins. Lava is mostly dark crust, with orange threads
and few white-hot spots. A flow lies between black banks and ends in a high front of blocks.
At dusk the smoke is lit red from below.

## References (meta/muse-image-2, painted over our own frames)

Prompt: "Repaint this same frame, same camera, keep every shape in its place", with the art
direction of chapter 05 of the world bible.

- `reference/dusk.jpg` repaints the eruption at dusk, `reference/rim.jpg` the lake from the rim.

What they ask for: smoke lit red from below, a fountain that stands clear over the rim, orange
rather than white in all but its core.
