# Duskhollow Fen (levels 14 to 26)

**What one tells others about it: in the fen every light means something.** Green goes ahead of you and leads off the road, warm is the
Dawnwardens, cold blue is the dead of House Vane. A player who learns to read them can plan a night here; one who does not follows the
first pretty light into a pond.

## What is there

| What | Where it is written | How it plays |
| --- | --- | --- |
| Four green lights | `trails` with `light` in the region's file | Two wait for whoever stands still and lead to something buried. Two come back for you: one leads to a murkwatcher, one to Elsin of the Reeds. Nothing in the game says which is which |
| Fog | `weather.json`, `active: fog` | The drowned get up in it, alone or in pairs, also by day |
| By day | `alligator_pond`, `peat_boars`, `fen_diggers`, `fen_deer` | Alligators at the ponds, black boars in the peat, Red Briar men at the old walls, deer for whoever hunts them |
| By night | `marsh_lights`, `vane_revenants`, `vane_knight_patrol`, `fen_banshee`, `murkwatcher_pond` | One or two at a time. Those who shine or carry a lantern are seen from far off |
| Dawnwardens | `fen_wardens`, `fen_warden_round` | The warm light: they fight the dead and leave you alone |
| Places that change hands | `holders` | The walls: diggers by day, their dead at night and in fog, sometimes wardens. The ponds, the copses and the two sights as well |
| Something big | `great` | The Barge, a huge alligator, by day; the drowned village behind a knight at night. Nothing at all on most days |
| Trails on the ground | `trails` | Easy: boars, diggers with a sack. Sharp: Old Tolljaw's slide, a Dawnwarden's last round. Rare: the night porters |
| The Reedwife's Ferry | `elsins_ferry` in `pockets.json` | A ferry sunk at its landing on the west shore of the Black Mere |
| The Long Table | `vanes_long_table` in `pockets.json` | A banquet table for twenty sinking in the peat between the pools west of the fen road |

Old Tolljaw and Elsin are no rares of `rares.json` any more, because a named beast at the end of a trail may stand nowhere else.

Targets for both sights: `calibration/fen_sights/`.

Pictures of the leading light: `CONT_VIEW=trail CONT_TRAIL=duskhollow_fen/honest_light CONT_HOUR=21` of scene `continent`.

## Measured

`python3 tools/region_walk.py duskhollow_fen`, normal monster density:

| | Before (1.359) | After |
| --- | --- | --- |
| Walks that break no principle | 2 of 20 | 10 of 20 |
| Longest time without an enemy in sight | up to 511 s | 86 to 274 s, once 422 s |
| Groups on ten minutes across the wild | 2 to 12 by day | 8 to 22 |
| New groups a day later | 0% by day | 27 to 30% by day, 12 to 54% by night |
| Most enemies at once | 4 | 2, outside the ruins of the keep |

With few monsters 4 of 20 walks are clean (the land is then too quiet), with many 13 of 20.

The two or three who come at once now stand at Duskhollow Keep, where a straight walk leads through the dungeon's own yard. The road is the same
every day, because it ends there.

Fights of all 14 classes, alone (`combat-sim --region`): most single enemies and pairs are won in 80% of the fights or more. The second of a pair is a
little weaker than the first (`"level": -2`). Marsh-lights, wraiths and murkwatchers are hurt by magic only: whoever fights with plain iron at
level 14 or 15 cannot win and should walk round them, so marsh-lights begin at 16. The drowned at Vane's Crossing and the watch at the Hanging Tree are
for a group.

## Nobody has played yet

- Whether one understands the two kinds of green light, and how a light looks while it flees.
- The fen in fog, by day and by night.
- The Barge and the drowned procession, near and far.
