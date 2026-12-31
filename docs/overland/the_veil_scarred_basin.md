# The Veil-Scarred Basin (levels 34 to 48)

**What one tells others about it: things fall out of the sky there, and whoever stands about in stone is looking at something.** The sky over the basin tore and does not heal. What comes down
with the green star-ash stays: a thing that has lost its way, a street with a lamp and a front door. Few people live here, and nobody keeps the roads.

## What is there

| What | Where it is written | How it plays |
| --- | --- | --- |
| Stone figures | the sign `stone_figures` (`data/areas/signs`), models from `tools/stone_figures.py` | Whoever met a basilisk stands there, face to the place where it lay. A ring of small stone goblins and rams says: this stone is taken, today or tomorrow. They stay when the basilisk is out |
| Rams | `ash_rams` in `data/wildlife.json` | Small herds with great horns. Basilisks and griffins hunt them |
| Who roams | the recipes `basin_*` with their habitats | Everybody alone or in a pair. Basilisks and griffins by day, a golem that walks a road nobody sees, water-bearers of the Fang, star-pickers with a lantern, and by night one veil spawn that missed the storm's end |
| The star-ash storm | `dust_storms` and `storm_color` in `weather.json` ([WEATHER.md](WEATHER.md)) | Like the steppe's dust storm, but green. Veil spawn (`basin_star_ash_brood`) are about in it and go with it |
| Places that change hands | `holders` in the region's file | All three sights, boulder fields, gullies, outcrops and cairns. Fang singers over a bronze bowl that burns green, or what answered them; star-pickers with their finds; two of the Vanguard who count priests; a griffin over its meal; a basilisk among its figures; or nobody |
| A snare | `traps` | The Fang needs something alive for the summit. One owner, never on a road |
| Trails | `trails` | Six. Easy: a basilisk's groove to the Audience, the star-pickers' sledge box. Sharp: Standing Ovation, water that burns (to the singers), a ram with one stone hoof. Rare: town shoes that begin in the middle of nowhere |
| Something big | `great` | The golem without a head on its road, the Fang's procession with a matriarch at dusk, or four veil spawn in the ash. On most days nothing |
| Named beasts | `rares.json`, and `standing_ovation` at the end of its trail | Lost Property, which fell with the street and looks for its house by night. Heavy Landing, a griffin with one side of slate. Standing Ovation, whom the Audience is waiting for |
| The Audience | `the_audience` in `pockets.json` | Thirty stone figures round one flat warm rock, 70 m off the Glass Road |
| The Fallen Street | `the_fallen_street` | Cobbles, a burning lamp and a front door in a crater of star glass, far in the south |
| The Road That Is Gone | `the_road_that_is_gone` | Five milestones without a road, and the golem's head, which has gone on counting |

Kept as they were: the Third Fire, the ziggurat, the roads, the quests' places.

## Measured

`python3 tools/region_walk.py the_veil_scarred_basin`, normal monster density:

| | Before (1.373) | After |
| --- | --- | --- |
| Walks that break no principle | 8 of 20 | 17 of 20 |
| New groups a day later | 27 to 38% | 17 to 57%, one wild walk under 25% |
| Groups on a wild walk | 15 to 40 | 12 to 23 |
| Most enemies at once | 4 | 2 |
| Trails | none | 6 |

## Nobody has played yet

- Whether one understands the stone figures by oneself.
- The green storm: whether veil spawn in it are fun or unfair.
- Whether the headless golem can be told from afar, and whether anybody finds its head.
- The basilisk's gaze has 2.5 seconds of warning. Whether that is enough at 15 m in high grass.

## Fights

`combat-sim --region the_veil_scarred_basin`: 14 of 16 ordinary fights are won by every class in at least 80%.
The others are the veil spawn at level 34 (ranger 77%, rogue 78%: only magic hurts it) and a griffin at
level 44 (wizard 73%). The skirmish of the Vanguard and the Fang (`basin_skirmish`) is meant to be watched, or
fought in company. What the walk still finds: two of twenty times somebody in plain sight came before the walker
had noticed them.
