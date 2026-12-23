# Under Thornwall

The cellars, prison, root cellar and family crypt below the
[Thornwall Estate](../../../docs/dungeons/thornwall.md) (levels 15 to 20).

- [concept](concept/README.md): six views from words alone, before the blockout.
- `reference/<view>_frame.webp`: our frame. `reference/<view>.webp`: the same
  frame repainted by Meta Muse through OpenRouter (23 December 2026).

Prompt: "Repaint this same video game frame, same camera, keep every shape and
object where it is. The brick cellars and family crypt under a ruined English
country house taken over by a living rose briar: worn chipped brick, damp
stains, lime bloom, old iron, pale ashlar, warm candle light against one cold
shaft of day. Add the missing fine detail: cracks, broken joints, moss, cobwebs,
dust in the light, puddles, dead leaves, small litter. Realistic high-end game
graphics, no people, no text." and one sentence that names the room.

| Picture | View |
| --- | --- |
| `cellar` | `cellar_back` |
| `landing` | `landing` |
| `cells` | `cell_kept` |
| `crypt` | `crypt` |

What they asked for beyond our frames, and what came of it:

- Dead leaves blown into every corner, white petals over the grave slabs: added.
- The day from the grate colder than any lamp: added.
- Thin creepers with small leaves over the brick, wet flags that throw the
  candles back, moss at the foot of the piers: still open.

To shoot it, from `calibration/gnollcrag`: `WARREN_ID=thornwall_undercroft
GNOLL_VIEW=tour:<view>,<view> GNOLL_LANTERN=1` (views are in
`data/looks/dungeons/thornwall_undercroft.json`).
