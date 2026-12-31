# The Eastern Bloodsteppe (levels 10 to 22)

**What one tells others about it: the herds lead to everything.** Wildebeest and antelopes cross the open grass, and lions, hyenas and both orc clans live off them. Whoever
finds a herd finds who hunts it, and whoever sees vultures knows who won. One sees far enough to choose, until the dust storm comes.

## What is there

| What | Where it is written | How it plays |
| --- | --- | --- |
| Herds | `wildebeest`, `steppe_antelopes` in `data/wildlife.json` | The antelopes see a walker first and run; the wildebeest look up when they do. Lions and hyenas hunt both |
| Who follows them | the recipes `steppe_hyenas`, `steppe_hunters` (lionesses), `steppe_exiles`, `steppe_outriders`, `steppe_rhinoceros` with their habitats | Everybody alone or in a pair. The orcs carry lanterns at night. The rhinoceros is out by day only |
| Dust storms | `dust_storms` in `weather.json` ([WEATHER.md](WEATHER.md)) | Twice in 48 hours of the world's clock, for about nine minutes, nobody sees far, and single dust-devils (`storm_devil`) spin up in it and go with it |
| Places that change hands | `holders` in the region's file | Both new sights, Bone-Cairn Ridge, the Dust-Devil Pan, and waterholes, acacia islands, outcrops, cairns and washes. Lions in the shade by day, a basilisk on a warm stone, riders who count the herds, exiles at a carcass, or nobody |
| Exiles who hide | `traps` and `ambushes` | A covered pit beside a Blood-Fang fire, and two exiles behind a dead horse. Never on a guarded road |
| Trails | `trails` | Six. Easy: the herds' own road to the last water, the exiles' buried toll. Sharp: a lioness that dragged her kill home, the furrow of Old Ploughshare, a basilisk's groove. Rare: somebody who robbed the exiles and looks behind them |
| Something big | `great` | The cyclops on its way to the highway by day, seven hyenas at night, a Blood-Fang warlord with his band at dusk, or three rhinoceroses at dawn. On most days nothing |
| The Last Water | `last_water` in `pockets.json` | What is left of a lake, with the bones of those who came too late. Lions wait at it, a rhinoceros drinks in peace. The herds' trail ends there |
| The Thrown Wagon | `thrown_wagon` in `pockets.json` | A covered wagon on top of a standing stone, 45 m off the western end of the Steppe Highway, between the first red walls. The cyclops put it there and comes home to it by day |

Kept as they were: the Korrath Line and its camps, the caravan at the oasis with its outriders, the quests' places, the Contested Pillar where the patrols of both clans clash, Scarmane with his pride (rare now) and the Grey Gaze, the
roads and their guards. Hyenas in packs of four and war parties of six no longer roam: nobody could beat them alone.

## Measured

`python3 tools/region_walk.py the_eastern_bloodsteppe`, normal monster density:

| | Before (1.352) | After |
| --- | --- | --- |
| Walks that break no principle | 7 of 24 | 10 to 14 of 25, from run to run |
| New groups a day later | 0 to 54% | 17 to 64% |
| Groups on a wild walk | 15 to 43 | 9 to 25 |
| Most enemies at once | 11 | 3 |
| Trails | none | 6 |

What the walks still call a fault: a quiet stretch of four minutes now and then (long views over grass, with the herds in them), and by night lionesses and hyenas seen first from
15 to 20 m.

## Nobody has played yet

- The dust storm: whether nine minutes are too long, and whether dust-devils in it are fun or unfair.
- Old Ploughshare: whether the blow with the long wind-up can be dodged in high grass.
- Whether the herds lead to the hunters in play as they do on paper.
- The hyenas by night: one hears them before one sees them, from about 15 m.

## Fights

`combat-sim --region the_eastern_bloodsteppe`: every ordinary fight, one enemy or a pair, is won by every class alone. The pride with its male, the skirmishes between the
clans and the caravan's guards are for company.
