# Paint-over references for the Pineward March

Targets for our own frames: each picture repaints an Engine frame of the `continent` scene (same
camera, every shape kept), by Meta Muse (`meta/muse-image` through OpenRouter, 2026-12-08) with
the frame as `--ref`.

| Picture | Repaints | Camera |
| --- | --- | --- |
| `tour59-paintover.webp` | `../shots/tour59-v1.png` | tour from `oakhaven` to `gnollcrag_warrens`, 4 stops, 30 frames each, height 2.5 m, hour 10, frame 59 |
| `tour89-paintover.webp` | `../shots/tour89-v1.png` | the same tour, frame 89 |
| `tour119-paintover.webp` | `../shots/tour119-v1.png` | the same tour, frame 119 (the gorge before Gnollcrag) |

`tour<N>-compare.jpg` puts frame and target side by side.

Prompt:

> Repaint this same frame, same camera, keep every shape: the land, the trees, the road, the rock
> and the horizon stay exactly where they are. Make it a grounded high-fantasy open-world game
> frame, photoreal but clearly a game: the Pineward March, old-growth ponderosa pine forest with
> tall straight orange-brown plated trunks, an open forest floor of brown pine needles with
> patches of grass, moss and ferns, grey granite boulders, a few stumps and fallen logs, grey
> granite crags above the trees, a packed dirt road. Crisp alpine morning sunlight, a little cold
> mist in the distance. Natural colours, no people, no text.

## Work list (frame against target)

Done in pass 2 (`../shots/tour*-v2.png`): a brown dirt forest road (`forest_track`), granite at
5 m, pale boulders.

Open:
1. Stumps and fallen logs: done (Engine 0.210 `stump_model`, `log_model`; recipe `deadwood`, shots v3_deadwood_*). Logs read grey and weathered from above; their bark plates are big.
2. Ferns on the floor.
3. Ponderosa shape: tall straight trunks bare to high crowns (Engine's pine reads as a stone pine).
4. The gorge before Gnollcrag: broken granite with boulders and trees on its sides instead of
   smooth walls (the dungeon's carved gorge).
5. Mist and sun shafts (the light thread's air).
