# Sights: one landmark by itself

For `SIGHT=thirteenth_hour`, the origin is the centre of the rotunda.
Use `SIGHT_VIEWS=98,-5,246>0,59,12;-4.23,1.25,93.25>-4.11,1.1,96;2,51,-85>-32,44,-106;0,113.56,2>-0.41,113.25,-3`
for the skyline, kitchen, stair and supper. This uses the same survey, glass,
light sources and fixtures as Cinderwick. The rest of the town and the people
appear only in the game.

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
| `solkara` | The great stair and its lava, on the real land (`SIGHT_ROUND=x,z`, views in the world's metres, y over the ground) | `towns/landmarks/solkara.rs`, `lava_run.rs` |
| `ore_mine` | Khaz-Dûrn, side wall of the great hall | `towns/landmarks/holds/forge/mine.rs` |
| `merry_go_round` | Brambleford, on the green | `towns/landmarks/brambleford/carousel.rs` |
| `sundial` | Solkara, the Sun-Terrace, east of the road | `towns/landmarks/solkara/dial.rs` |
| `geyser` | Sulfur Basin, west of the houses | `towns/landmarks/geyser.rs` |
| `pay_chest` | Contraband Cove, under the sail: shut on the left, open on the right | `towns/landmarks/cinderwick/trail/cove/chest.rs` |
| `door_walls` | The walls round dungeon doors side by side, 8 m apart: those of the linings in `SIGHT_OF`, or all ([pictures](../dungeon_doors/README.md)) | `dungeon/delves/surround.rs` |
| `dungeon_chests` | What dungeons keep treasure in, 1.4 m apart: shut, and open in the row before | `dungeon/delves/chests.rs` |
| `secrets` | A false wall for each clue side by side, 7 m apart, and one that stands open, in the linings of `SIGHT_OF` ([pictures](../secrets/README.md)) | `dungeon/delves/clues.rs` |
| `traps`, `ambushes` | A pit covered and open, a snare set and sprung; the four things that lie by a road where somebody waits ([pictures](../traps/README.md)) | `dungeon/delves/traps.rs`, `dungeon/delves/ambush.rs` |
| `balloon` | Wayfarer's Rest, south of the temple | `towns/landmarks/balloon.rs` |
| `war_gong` | Grom-Vash, north-east edge of the market | `towns/landmarks/grom_vash/gong.rs` |
| `sylvaris_summit` | Sylvaris: the gallery, spiral and crown on the heights, and the inverted palace (views in the canopy's metres, [pictures](../sylvaris_summit/README.md)) | `towns/canopy/summit.rs`, `palace.rs` |
| `way_spire` | Cinderwick and the other travel nodes, while a Loom-Key is forged in it (14 s from the first frame; the key is whole at 10.8 s) | `portals.rs`, `assets/fx/spire_voice.json` |
| `gravestones` | Wherever a player fell (`SIGHT_VIEWS="1.2,1.5,2.6>0,0.5,0"`) | `gravestone.rs` |
| `fallen_sand`, `fallen_chalk` | Everywhere below sandstone and chalk walls (`SIGHT_VIEWS="0,5,10>0,0.5,-3"`) | `land/scarps.rs` |

The balloon waits 38 seconds, climbs for 36, looks round for 40 and comes down (`SIGHT_SECONDS`
picks the moment, of every 150). `SIGHT_GONG=1` strikes the gong as the run begins; `SIGHT_KNOCK=<0..2>` knocks at the palace's cupboard and picks the dance; the ram meets
the disc after 1.55 seconds.

The White Griffin on the Suncoast Downs is land, not a building: `data/world/veridia/figures.json`,
drawn by `areas/src/continent/figure.rs` (the hill, the bared chalk, the short turf) and
`game/src/land/hill_figure.rs` (its far look). Shoot it with the `continent` scene
([map_landmarks](../map_landmarks/README.md)).

What moves follows the world's clock (`towns::Moment`), so everyone in a party sees the same.

## Pictures

- `concept/`: drawn from a description alone before anything was built (Meta Muse, 2026-12-24).
  What they taught: the clock needs its boiler and its fire at eye height and its works behind
  glass, or it is only a tower; the mine needs the galleries for its height, one great wheel as its
  mark, and ore in bold slanting seams, never as specks; the merry-go-round lives by its animals,
  each a different one, and by its striped canvas seen from far off; the balloon needs its winch and
  its junk as much as its patches; the gong needs tusks taller than a man and real fire; a chalk
  figure is a handful of open strokes that do not touch.
- `concept/chalk_griffin_drawing.jpg`: the drawing the griffin's outlines were traced from (Meta Muse:
  a hill figure of a walking griffin in the manner of the Uffington White Horse, a few separate
  tapering white strokes on flat green, seen straight on). Traced with OpenCV contours, simplified to
  491 points in 16 strokes.
- `reference/`: paint-overs of our own frames (Meta Muse with the frame as input, "same camera,
  keep every shape"). They ask for brighter edges on the metal, ore that glitters in lamplight and
  more lamplight on the rock, dirt that runs down the canvas to its hem, a net that runs slantwise
  over the balloon, and flames in the gong's braziers.
