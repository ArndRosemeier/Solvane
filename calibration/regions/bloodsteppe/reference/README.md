# Paint-over references for the Eastern Bloodsteppe

Targets for our own frames: each picture repaints an Engine frame of the `continent` scene
(same camera, every shape kept), by Meta Muse (`meta/muse-image` through OpenRouter,
2026-12-08) with the frame as `--ref`.

| Picture | Repaints | Camera |
| --- | --- | --- |
| `tour29-paintover.webp` | `../shots/tour29-v2.png` | tour from `bloodsteppe_way_spire` to `grom_vash`, 5 stops, 30 frames each, height 2.5 m, hour 16.5, frame 29 (by the Way-Spire) |
| `tour89-paintover.webp` | `../shots/tour89-v2.png` | the same tour, frame 89 (open steppe, mesas on the skyline) |

`tour<N>-compare.jpg` puts frame and target side by side.

Prompt:

> Repaint this same frame, same camera, keep every shape: the land, the stones, the trees, the
> track and the horizon stay exactly where they are. Make it a grounded high-fantasy open-world
> game frame, photoreal but clearly a game: the Eastern Bloodsteppe, a vast wind-scoured
> red-ochre steppe. Thick tussocks of dry grass, gold and rust red mixed, over bare red earth;
> tall grey weathered standing stones from an ancient age; lone flat-crowned thorn acacias; low
> flat-topped red mesas on the horizon. The track is packed red dirt. Harsh late-afternoon sun,
> warm dust haze toward the horizon, pale scorched sky. Natural colours, no people, no text.

## Work list (frame against target)

Done: straw tussocks instead of green grass (Engine 0.204), no flowers, rust-red brush
(`rust_shrub`), v3 shots.

Open:
1. Warm dust haze, a pale scorched sky (per-region air; the same gap as the Red Crags).
2. Acacias with flat, spreading crowns (Engine's acacia reads as a round tree).
3. Grass ends at 60 m; beyond it the ground is bare red: far ground should read gold and rust.
4. Arroyos (dry gullies with steep red banks) are not in the land yet.
