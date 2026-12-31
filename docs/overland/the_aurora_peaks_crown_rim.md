# The Aurora Peaks & Crown-Rim, made wild

Levels 50 to 60. **The wind decides.** Under a clear sky everything with wings hunts, and whoever walks keeps to the rock. When snow
drives, nothing flies, and the giants and trolls cross the open. The weather changes while one is on the way, and with it who is out. By the
[principles](PRINCIPLES.md); the region's file is `data/world/veridia/regions/the_aurora_peaks_crown_rim.json`, the camp recipes are `crown_*`.

## The land

Only 8% of it could be walked: the road up to the Sky-Roost, and walls on both sides. Now it is 20%
(`cargo run -p solvane_areas --example walkable`). Two snow ways climb out of the basin, one past the spoon to the west rim, one past the
Long Stare to the east rim. They are `flats` with `levels_m` in `map.json`: a strip that rises evenly from its first point to its last.
**None of them may touch the road** `last_board`: a strip across it lifts the graded road, and with it the ground at the Sky-Roost's door.

## The weather

A climate of its own, `crown` in `weather.json`: two clear steps of three hours, a dark one, then snow. The dark step always comes between, so
one sees the snow coming and can choose where to stand when it is there. It snows in a third of all hours.

## What one meets

| What | When | How it is made |
| --- | --- | --- |
| A frost drake, alone | clear sky | `crown_drake` |
| A crystal wyrm, alone | clear nights | `crown_wyrm` |
| Wardens of the Broods, two, who read the wind | fair days, dawn, dusk | `crown_brood_pair` |
| A frost troll, sometimes with a young one | snow, fog, night | `crown_troll` |
| A frost giant who looks for the rest of the Second Company | snow, fog, rain | `crown_giant_walk` |
| Two giantkin of the Thanes with a lantern | bad weather, night | `crown_thane_pair` |
| A white bear | by day and in snow; weather is all one to it | `crown_bear` |
| Places that change hands: the three sights, an outcrop, a boulder field | with the sky | `holders`; the signs are `thanes`, `broods`, `giants`, `drakes` and `beasts` |
| The whole **Second Company** in single file, behind Captain Ymra Lastfile | in snow, on some days | `great`, `crosses` |
| A wyrm or a great drake over the rim; a giant and a drake who met because the sky cleared too fast | on some days | `great`, `flies_over` and `fights` |

Everybody goes alone or in a pair. Whoever belongs to the Thanes or the Broods carries a light at night.

## Sights off the road

| Sight | Where (x, z) | What it tells |
| --- | --- | --- |
| **The Last Board**: a spoon of stone as high as a house with a boot hung on it, a bowl as big as a bath, a uniform folded for a seat | 2038, -6886, west of the road | A giant left the war here, in his shirt |
| **The Shed Wings**: two wings a drake outgrew. They make the only roof on the rim | 1970, -7215, on the west rim | The Broods look after them; everybody else sleeps under them |
| **The Long Stare**: a giant and a dragon, frozen, eye to eye, and between them the stool of whoever counts the blinks | 2655, -7095, east of the Sky-Roost | Both sides still send somebody to count |

## Trails and named ones

| Trail | Cunning | Leads to |
| --- | --- | --- |
| `one_boot_on`: very large feet, one in a boot and one bare | easy | the Last Board |
| `carried_the_wing`: many clawed feet and something wide between them | easy | the Shed Wings |
| `relief_of_the_watch`: the same way there and back, trodden to ice | easy | the Long Stare |
| `nobodys_feet`: a white beast that walks round every camp | sharp | **Old Nobody**, a white bear |
| `north_without_collars`: many small bare feet, and one giant behind them who treads on none | sharp | forty open collars, buried |
| `stops_in_the_open`: claws that end in the middle of the snow, because it flew | rare | what the drake let go |

**The Absent Guest** (the giant whose uniform lies under the spoon) stands in for a frost giant now and then, and **the Unblinking** for a
frost drake (`rares.json`).

## What stays as it was

The Sky-Roost, the star-circle at the Last Table before its door, the war front at the cold nest, the road and its owners.

## Measured

`tools/region_walk.py the_aurora_peaks_crown_rim`, 15 walks across the snow, on foot by day and night and mounted:

| | |
| --- | --- |
| Groups met on a walk of 5 to 6 minutes | 13 or 14 under a clear sky, 4 or 5 while it snows, 6 to 10 by night |
| New ones on the same walk a day later | 62 to 80% |
| At once, at most | 2 |
| Walks that break no principle | 8 of 15; on the others one is alone for up to 230 s in the snow, or a bear came unseen |

In falling snow one sees somebody from 40 m, under a clear sky from 100 m. So a snowy walk feels empty with as many about.

The Broods and the Thanes are at war, and so few places can be lived in that a gap of 300 m between them left one drake in the whole
region. `faction_gap_m` 70 in the region's file lets them live as near as any two groups.

`combat-sim --region`: every class wins 14 of the 16 ordinary fights alone. The other two are the frost giant against a wizard of its own
level (72%). It stays: it goes for nobody by itself, it is seen from 90 m, and in the land it stands two levels below the place.
