# The Ashen Marches: the dead walk home

**By night the dead walk home with candles, also on the road. In the morning somebody comes to burn them.** The linen villages buried their people in
their own blue. The Ossuary Court has called them up, and most of them are no use to it: every night they get up and go home. The Dawnwarden walk the
Blight Road from first light and burn whoever did not get there in time. By day thieves take the washing of the dead off the racks.

A light in the dark is a sleeper. A bundle by day is a thief.

## What is there

| | What | Where it is written |
| --- | --- | --- |
| Sleepers in blue linen | One or two behind a candle, from dusk to dawn, across the meadows. By night also on the Blight Road, where nobody guards it | `marches_sleepers`, `marches_road_dead` |
| Burners | An inquisitor and a sun-priest on the road by day. Whoever has no quarrel with the Dawnwarden passes them | `marches_burners` |
| Burners and sleepers | At dawn and dusk one may come upon them in a fight | `skirmish_marches` |
| Swollen hinds | Grey deer, too fat, still fast. The hounds live off them | `grey_deer` in `wildlife.json`, `found` in `ai.json` |
| Ash-hounds | An old one, often with a whelp | `marches_hounds` |
| Cracked stags | Alone, slow, in a bad temper, with something that glows in the cracks | `marches_stag` |
| Banshees and cantors | Always one alone. The banshee comes at dusk, at night and in fog | `marches_banshee`, `marches_cantor` |
| Mist-wraiths | In the amber fog, never outside it | `marches_fog_wraith`, `fog_bank` in `weather.json` |
| Linen thieves | Behind a pit, off the road | `marches_linen_thieves`, `traps` |
| Places that change hands | Two walls without a roof (thieves by day, the owners by night, or hounds), two old graves, two fallen birches | `holders` |
| The Queue | Ten carts that waited before the Quarantine Wall until birches grew through them, 180 m south of the wall (x 2836, z 1030). Thieves by day, the owners by night, or hounds, or nobody | `the_queue` in `pockets.json`, `holders` |
| The Bee Wall | A white bow of niches with straw hives, mourning ribbons and old honey, in the east (x 4318, z 1268). A stag by day, a cantor, the villagers by night, or nobody. The last beekeeper's trail may end here | `bee_wall` in `pockets.json`, `holders` |
| Things that cross | A whole linen village on its way home, two by two with candles; the Last White Stag, as high as a house, at dawn, at dusk or in fog. On three days of ten one of the two | `great` |
| Trails | Wet feet (easy, buried linen), the hounds' run (easy, their den), round the gate (sharp, to Gate-Shy), heavy washing (sharp, buried), the last beekeeper (rare, buried) | `trails` |
| Named ones | Quarantine among the hounds, the Unlisted among the sleepers, Gate-Shy at the end of his trail | `rares.json`, `bosses` in `bestiary.json` |

The war over the three fields (`fronts.json`), Ashbury and the dungeons are as they were.

## How it is made

- The region was `"alpha": false` in `map.json`, so it had no small places and no treasure. Now it has both.
- A third of the land can be walked freely: the north along the road, a strip in the west, one in the east and the south. The middle is the war's.
- Levels follow four anchors in the region's file: 21 in the north, 25 and 26 in the east and west, 32 in the south.
- The Dawnwarden's own guards end at x 2400, a little before the region does, so that the dead on the road never walk into their beat.
- A hound's companion is a whelp (`minion`). Two grown hounds are too much for a druid alone.
- The singers of the Chasm keep the old recipes (`ashen_banshee`, `hollow_cantors`).

- The two sights: concepts and references in `calibration/ashen_marches_wild/`. The models are AssetGenerator's (`prop_queue_*`, `prop_bee_wall_*`, `prop_straw_skep*`,
  written by `tools/props/bee_wall.py` there); the birches that grow through the carts are `lod:ash_birch`.

## What nobody has played yet

Everything here. Look first at the road by night (is a pair of the dead seen in time?), at the burners as an orc, a drakeborn or an umbral, and at the hounds, which are fast.

## Measured

`tools/region_walk.py the_ashen_marches` at 1.379: 12 of 25 walks without a fault (10 before), 7 at low and 12 at high density. By road nobody meets more than one fight they did not
choose. What is left: the longest way crosses the grounds of the abbey, whose people count as six at once on every such walk; the way north from the south gate is empty for five
minutes; some groups on the road are the same the next day; by night the dead come from 15 to 20 m in the wild.
