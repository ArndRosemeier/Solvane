# The Steam-Vent Valleys

**In one sentence:** the ground breathes here, and whoever lives long enough learns to count.

Level 12 at the shelter of Sulfur Basin, 19 in the southern basins, 25 on the eastern shore and 27 in the snows of the west. Nobody has played any of this yet.

## The ground

Seven holes blow on the open land, besides the Kettle in the town ([WEATHER.md](WEATHER.md), `vents`). Each has a beat of its own, and hurts its neighbours more than
the player: one can count, and lead somebody over it.

| Vent | Every | Where |
| --- | --- | --- |
| `first_breath`, `the_tutor` | 16 s, 14 s | south of the shelter, small: where one learns it |
| `old_wheeze`, `sledge_hiss` | 12 s, 13 s | by the East Sledge Road |
| `long_breath` | 20 s | the largest, seen from the road |
| `yellow_seam` (gas) | 18 s | the meadow by the Supper Road |
| `north_whistle` | 15 s | the northern meadow |

## Who lives there

| Who | Where and when | What it is like |
| --- | --- | --- |
| Mud-dredgers, one or two; a runner between crews | warm, wet ground | goblins after brass; the crew counts out loud |
| White wolves, one or two | off the snow, dusk to dawn | fast; they leave carcasses |
| Snow leopard, alone | rocks, at the edges of the day | the one that is seen late |
| Scald ooze | by the pools | slow: one can always walk away |
| Loose steam | fog and the cold hours | hangs where a vent blew |
| Vent harpies, a young lava drake, a hill giant | rocks, warm stone, open basins | all seen from afar |
| Mammoths, one at a time | the green edges | they mind nobody who does not mind them |

**The roads** belong to the mammoth hunters (East Sledge Road, Rune-Road) ([roads.md](roads.md)).

**Places that change hands** ([holders.md](holders.md)): warm springs, outcrops and boulder fields.

**Hidden:** the dredgers' pits, and carts that only look broken; four in ten are honest.

## What comes by

- **Scaldback**, level 22: an old bull scalded down one side. By day and at dusk; the ground shakes within 100 m.
- **The herd**: six mammoths on their way, at dawn or by day.
- **The wolves of the snowfield** (7), by night.
- **The Sleeper**, a great drake that flies a round over the basins; and once in a while it finds Scaldback.

## Tracks

| Track | Cunning | Ends |
| --- | --- | --- |
| `dredgers_sledge` | easy | something buried |
| `white_kill` | easy | the wolves' den |
| `cutters_wages` | sharp | something buried |
| `scaldbacks_way` | sharp | Scaldback |
| `nobodys_way` | rare | Nobody's Cat, a snow leopard with a collar |
| `tally_box` | rare | something buried in the week the outpost did not count |

## How it is made

`data/world/veridia/regions/the_steam_vent_valleys.json`, the recipes `mud_dredgers`, `dredger_runner`, `white_wolves`, `snow_leopard`, `scald_oozes`, `loose_steam`,
`vent_harpies`, `basking_drake`, `basin_giant`, `browsing_mammoths` and `dredgers_cart` in `data/areas/`, and the four named ones in `data/bestiary.json`. The mammoth and
the snow leopard are WildMesh3D animals (`tools/animals/`). Concepts: `calibration/steam_vent_valleys/concept/`.
