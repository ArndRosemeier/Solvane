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

**The Last Lecture** (below): scholars in their seats by night, corsairs with a spade at low water by day, or only the twelve who are always there.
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
| A furrow a cart could use | easy | Where Nobody's Island came ashore to lay: her nest, dug under |
| Wet claws | easy | Where a raid gathers |
| One big cat, with blood | sharp | **Plumstone** (33), the orchard thief |
| Boots in a hurry | rare | A satchel of the College, buried |

## Two sights

**The Tide Organ** (2970, 5738; pocket `tide_organ`), 270 m west of Auntie's Acre on the strand under the cliff. Eleven marble pipes in green bronze, ten metres
high, two broken. While the sea comes in (about one to half past three, by day and by night) it pushes the air up through them and one hears it 400 m away, in the town too: the raiders come with
that water. Whoever has learned that has a clock for the whole coast (`tide_organ` in the emitters of `data/sounds.json`; two generated chords).

**The Last Lecture** (2780, 5160; pocket `last_lecture`), on the bar between the main land and the small island in the north-west. A half-round lecture hall of the
College of the Tide: seven sections of marble benches round a desk, columns behind them. Twelve of the drowned still sit there with a book. High water covers the first three rows, low water lays
the hall bare, and then one can also walk across to the island.

The models are AssetGenerator's `tools/props/tide_hall.py` (benches, desk, columns) and the generated `prop_tide_organ` and `prop_drowned_listener`.

## The walks, before and after

| | Before | Low water | High water |
| --- | --- | --- | --- |
| Walks of 20 that break no principle | 10 | 16 | 17 |
| Enemies at once at most | 4 | 4 (once: two corsairs and two scholars) | 2 |
| Kinds one meets | 6 | 15 | 11 |
| New the next day | 23 to 61% | 38 to 60% | 15 to 50% |

Every class wins all 24 ordinary fights alone (`combat-sim --region`).

## Open

- Nobody has played it.
- Nobody has heard the organ in the game; its chords were judged by their pictures only.
