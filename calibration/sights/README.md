# Sights: one landmark by itself

`game/examples/sights.rs` draws one landmark on a paved square, as its town builds it, with its
moving parts, its lamps and its fire. It is ready in seconds where a whole town takes twenty
minutes, so use it to judge shapes and motion, and the game itself for light and neighbours.

```bash
cd game && SIGHT=steam_clock SIGHT_HOUR=10 SIGHT_HOLD=5 SIGHT_VIEWS="4,1.7,8>0,4.4,0" \
  python <Engine>/tools/verify.py sights --manifest-path Cargo.toml --shots 4
```

`SIGHT_SECONDS` sets how long the world has run, which the geyser goes by (it boils at 0 and plays
from 14 to 31 of every 210), and `SIGHT_STEP=0.1` makes long frames, so that steam has time to
rise. `SIGHT_GROUND=x,z,reach,step` prints the heights round a place, to find level ground.

A view is `eye>target` in metres from the landmark's foot; `SIGHT_HOUR` sets the clock (the steam
clock whistles for the first minutes of every hour). `SIGHT_PLAN=<town>` prints a town's plan as
JSON (market, streets, houses, fixtures, posts), to find a free place for the next one.

| `SIGHT` | Where it stands | Code |
| --- | --- | --- |
| `steam_clock` | Cinderwick, south-west corner of the market | `towns/landmarks/cinderwick/clock.rs` |
| `ore_mine` | Khaz-Dûrn, side wall of the great hall | `towns/landmarks/holds/forge/mine.rs` |
| `merry_go_round` | Brambleford, on the green | `towns/landmarks/brambleford/carousel.rs` |
| `sundial` | Solkara, the Sun-Terrace, east of the road | `towns/landmarks/solkara/dial.rs` |
| `geyser` | Sulfur Basin, west of the houses | `towns/landmarks/geyser.rs` |

What moves follows the world's clock (`towns::Moment`), so everyone in a party sees the same.

## Pictures

- `concept/`: drawn from a description alone before anything was built (Meta Muse, 2026-12-24).
  What they taught: the clock needs its boiler and its fire at eye height and its works behind
  glass, or it is only a tower; the mine needs the galleries for its height, one great wheel as its
  mark, and ore in bold slanting seams, never as specks; the merry-go-round lives by its animals,
  each a different one, and by its striped canvas seen from far off.
- `reference/`: paint-overs of our own frames (Meta Muse with the frame as input, "same camera,
  keep every shape"). They ask for brighter edges on the metal, ore that glitters in lamplight and
  more lamplight on the rock, and dirt that runs down the canvas to its hem.
