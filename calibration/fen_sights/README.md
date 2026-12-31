# The two sights of Duskhollow Fen

`elsins_ferry` (a sunken ferry at its landing in the Black Mere) and `vanes_long_table` (a banquet table sinking in the peat), both in
`data/world/veridia/pockets.json`. Their parts: AssetGenerator, `tools/props/fen.py`. The region: [its page](../../docs/overland/duskhollow_fen.md).

## concept/

Drawn from the description alone (Meta Muse 2, 2026-12-31), before anything was built. Every prompt began "Realistic high-end video game
screenshot, third-person camera at eye height, haunted fen, black water, mist, dead cypress trees, muted green and brown", then:

| Picture | Then |
| --- | --- |
| `ferry_shore`, `ferry_far` | a rotten jetty with missing boards, a flat ferry half sunk beside it, a bell on a post, a green lantern burning under the water; from the landing, and from 60 m along the shore |
| `table_near`, `table_night` | a long banquet table sinking into a peat island, high-backed carved chairs, a torn canopy, silver candelabra; by day from close by, and at night with cold blue candles |

What they teach:

- The ferry reads by its mast and its rope from far, by the holes in its deck from near. The deck lies just at the water, the stern is under.
- The green light is brightest on the hull beside it, not on the surface.
- The table needs its chairs: high backs in a crooked row are what one sees first, before the table.
- The canopy frames the head of the table. Strips hang from its edges, and one looks through its holes.
- Little stands round either: water, reeds and mist do the rest.

## reference/

Paint-overs of Engine's own frames at 17:00 (Meta Muse 2 with `--ref`, 2026-12-31): "Repaint this same frame as the finished look of a
high-end fantasy game: same camera, same composition, keep every shape and object where it is. A drowned fen under low cloud, late
afternoon, cold thin mist. Dark wet peat, moss, sedge tussocks, puddles that mirror the sky …".

| Picture | Frame (`CONT_SHOTS` of scene `continent`) |
| --- | --- |
| `ferry` | `1313,1205,2.0,1329,1217,0.4` |
| `table_side` | `1907,1187,1.9,1912,1198,1.1` |
| `table` | `1917,1207,1.9,1911,1195,1.0` |

They asked for ragged holes in the canopy instead of square ones, more growing between the table and the trees, and thinner mist: done.
Still missing: wet peat that shines and puddles between the chairs.
