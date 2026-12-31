# The Emerald Reef & Sea-Cliffs, levels 26 to 38

**The sea goes out and comes back twice a day, and with it changes who is there.** ([principles](PRINCIPLES.md))

Concept views: [calibration/emerald_reef_wild](../../calibration/emerald_reef_wild/concept/README.md). Data: `data/world/veridia/regions/the_emerald_reef_sea_cliffs.json`,
recipes `reef_*` in `data/areas/camps/` and `habitats/`.

## The tide

Low water is about 11 and 23 o'clock, high water about 5 and 17. The sea falls by 2.2 m round the hook and not at all 2.1 km away (`tide.daily` in `data/events.json`). Two words
in `active` go by it: `low_water` (9 to 13, 21 to 1) and `high_water` (3 to 7, 15 to 19), and a habitat with `sea_m` lives only so near to the water ([WEATHER.md](WEATHER.md#who-comes-when)).

## Who lives there

| Who | When | What it does |
| --- | --- | --- |
| Scale-Kin raiders | high water | A spear-guard and a net-caster, never far from the sea they came out of |
| Red-Sail corsairs | low water | A wader and a tide-watch: into the caves while they are dry, out with somebody's crates |
| Shelf crabs | low water | As big as a cart, one or two, on whatever the sea has just left |
| Tide scholars | night | The drowned of the College of the Tide on their way to a lecture, each with a teal lamp one sees from afar |
| Harpies | day | One or two on the cliff tops; they hunt the goats |
| Salt puma | always | Alone among the rocks, near the goats. The only one that is seen late |
| Walking waves | rain and storm | A wave that did not go back |
| Crag griffins | always | High and few |

Goats climb the cliffs; harpies, pumas and griffins live off them. Everything comes alone or in twos, and the corsairs go for everybody but rogues.

## Places that change hands

What is left of the College's outer walls (2) and rocks one can sit behind (2). At low water corsairs stow things there, at high water a raid gathers there, a scholar reads there or a puma sleeps there, or nobody.

## What crosses the hook (`great`, on three days in ten)

| What | When | |
| --- | --- | --- |
| **Nobody's Island** (36) | day, dusk | A sea turtle, 13 m long, that once slept so long that a small wood grew on her. Wherever she stops she sleeps, and then she looks like a rock with pines on it. She trudges, so one can always leave her behind |
| A whole raid | high water | Six Scale-Kin come up on one side and go down on the other |
| The end of the lecture | night | Seven scholars walk home, lamp behind lamp |

## Trails

| Trail | Cunning | Leads to |
| --- | --- | --- |
| Boots and something heavy, dragged | easy | A Red-Sail sea chest, buried |
| Wet claws | easy | Where a raid gathers |
| One big cat, with blood | sharp | **Plumstone** (33), the orchard thief |
| Boots in a hurry | rare | A satchel of the College, buried |

## The walks, before and after

| | Before | Low water | High water |
| --- | --- | --- | --- |
| Walks of 20 that break no principle | 10 | WLOW | WHIGH |
| Enemies at once at most | 4 | MLOW | MHIGH |
| Kinds one meets | 6 | KLOW | KHIGH |
| New the next day | 23 to 61% | NLOW | NHIGH |

Every class wins all 24 ordinary fights alone (`combat-sim --region`).

## Open

- Nobody has played it.
- Still to come: a drowned lecture hall that low water lays bare, and a ship upside down among the orchids.
