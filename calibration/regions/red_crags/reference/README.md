# Paint-over references for the Red Crags

Targets for our own frames: each picture repaints an Engine frame of the `continent` scene
(same camera, every shape kept), by Meta Muse (`meta/muse-image` through OpenRouter,
2026-12-08) with the frame as `--ref`.

| Picture | Repaints | Camera |
| --- | --- | --- |
| `road1-paintover.webp` | `../shots/road1-v1.png` | tour from `bloodsteppe_way_spire` to `grom_vash`, 5 stops, 30 frames each, height 2.5 m, hour 16.5, frame 119 (the road where the Bloodsteppe meets the crags) |
| `road2-paintover.webp` | `../shots/road2-v1.png` | the same tour, frame 149 (the road cut below Grom-Vash) |

`road<N>-compare.jpg` puts frame and target side by side.

Prompt:

> Repaint this same frame, same camera, keep every shape: the land, the mesas, the road and the
> horizon stay exactly where they are. Make it a grounded high-fantasy open-world game frame,
> photoreal but clearly a game: the Red Crags, arid rust-red sandstone canyon country. Flat-topped
> mesas with sheer cliffs and continuous horizontal strata (thick rust-red beds, thinner cream and
> ochre bands, vertical joints), talus aprons of fallen metre-sized blocks at their feet, pale
> tan-orange dusty floor with sparse dry grass tufts, saltbush and a few gnarled junipers, red
> slickrock outcrops. The track is packed reddish-brown dirt with wheel ruts and pebbles. Harsh
> raking late-afternoon sun, orange light, warm dust haze in the distance, layered depth. Natural
> colours, no people, no text.

## Work list (frame against target)

Done in pass 2 (`../shots/road*-v2.png`): red dirt track instead of grey earth; dry tussocks in
the scrub patches (recipe `tufts`); close-set pale saltbush there (recipe `brush`).

Open:
1. Warm dust haze and a paler, warmer sky over the crags (a per-region air look: the light
   thread's `look.rs` has one air for the whole game).
2. Road cuts and valley sides read as smooth slopes; the target makes them cliffs with talus
   of metre-sized blocks. Talus rocks only follow mesa talus today, not steep cuts.
3. Bigger blocks at the foot of the mesas, and dead or gnarled trees.
4. The Bloodsteppe side (frame 119's foreground) still wears the Suncoast's flags, flowers and
   green grass: it gets its own recipe next.
