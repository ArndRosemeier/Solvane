# The Pale Crown: glowing wound and rubble stream

Arnd asked on 2026-12-17 for the broken moon to look more interesting. From four concept views
(`concept/`, made from the bible text alone; prompts in `prompts.txt`) he picked **a glowing
wound plus a rubble stream** (`a_wound` mixed with `c_stream`). The other two were a burst
shell with a bright inner core (`b_shell`) and a crown ring of debris (`d_ring`).

What the concepts teach:
- Light from inside reads at any phase. The cracks and the torn side glow on the dark side too,
  so the Crown is a sight even as a thin crescent.
- Scale matters. The Crown should look far bigger than Vespera.
- Rubble with dark sides, not only bright specks. Boulders hide the dust behind them, which
  gives the ribbon depth.
- The face needs crisp craters, not soft blobs.

## How it is built

Engine 0.397 (`MoonSpec::glowing`, `MoonSpec::shedding`, README "A broken moon whose core
still burns"). Data: `data/looks/light.json` `moons[pale_crown]`: `glow` 0.9, `glow_color`
[150, 190, 255], `shed` 0.8, `size` 3.6 (was 2.6). `brightness` falls with the disc area
(0.13), so the moonlight on the land stays the same. `shine` rises by the same factor (2.01),
so the disc keeps its brightness.

## References (`reference/`)

`f-rise.jpg` (22:00 day 0, the Crown rising ESE) and `f-high.jpg` (02:00 day 1, high) are frames
of the first pass. `p-rise.webp` and `p-high.webp` are Muse paint-overs of them. They teach:
a darker, more saturated navy sky, finer and brighter dust in the ribbon, and a stronger halo.
The model kept the moon itself almost as it was.

## Shots (`shots/`)

`before-after.jpg` (rising, setting crescent, high), `close-up.jpg` (fov 18). These were shot in
the cloud on lavapipe with a scratch Engine program that copies the game's moons, an
approximate night grade and no land. The game's own frames are still to come.

## Open

- The night sky is still lighter than the paint-overs (see calibration/night work list 1).
- The title screen's dome shows the bigger Crown: check that it still frames well.
- A shot in the game on the PC (night, `SOLVANE_HOUR=22 SOLVANE_CLOCK=stop`).
