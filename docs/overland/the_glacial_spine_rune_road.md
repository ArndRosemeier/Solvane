# The Glacial Spine & Rune-Road, levels 38 to 48

**The golems still sweep the Rune-Road, and travellers are what they sweep.** Nobody remembers who told them to. ([principles](PRINCIPLES.md))

This is the one region where the road is not the quiet way: its keepers attack whoever is on it. The stones at both ends say so, for those who can read them.

Concept views: [calibration/glacial_spine_wild](../../calibration/glacial_spine_wild/concept/README.md). Data: `data/world/veridia/regions/the_glacial_spine_rune_road.json`,
recipes `spine_*` in `data/areas/camps/` and `habitats/`.

## The land

- Only 16% of it could be walked, because every hill above 65 m counted as cliff and the whole region lies higher. Now rock begins at 170 m (`crags_m`), fewer slopes break up (`rugged.share` 0.4),
  and the ridge `icebound_west` has a gap, so one gets from the road to the snowfields in the west. 50% can be walked.
- The weather is its own (`high_pass` in `weather.json`): clear cold days, and snowstorms.

## Who lives there

| Who | When | What it does |
| --- | --- | --- |
| Sweepers and gleaners of the Rune-Road (38 to 54) | always, on the road | A golem with a smaller one, from the hunters' post to the Thanes' banner. Whoever stands on the road is dirt |
| Strayed star-ash golems | always | Alone, far from the road, still sweeping |
| Rune golems | storm | When it storms the runes light up, and the golems that sat still get up |
| Gleaners | always | Small, one or two. They carry off what lies about, also what is still in use |
| Barefoot travellers (34 to 50) | night, fog | Sat down for a moment, were swept up, want their boots back. Each alone, with the lantern they had |
| Drift wolves (34 to 52) | snow | Come down with the snowfall, gone when it stops. One or two |
| Polar war bears | always | Alone, on a round or asleep in a hollow |
| Alpine griffins | dawn to dusk | After the slate goats. At night they sit on their perches |
| Frost trolls (40 to 54) | always | At home beside their pit |

Everything comes alone or in twos, and of two one is weaker. Now and then two of the Thanes stand on the road and explain that it is theirs (`skirmish_spine`).

**Pits under snow.** Where snow lies, a pit is covered by a crust of snow and not by leaves: it has sunk a little, shows blue in its cracks, and what came out of the hole lies beside it as a bank.
That holds for every snowy region (`snow_lies` in `areas/src/continent.rs`).

## Four sights

- **The First Waymarker** (2890, -6258) and **the Last Waymarker** (3960, -6330), where the keepers' stretch begins and ends.
- **The Sweepings** (3045, -6452): everything that ever stood still on the road, sorted by size. Boots, wheels, crates, travellers.
- **The Shift** (3515, -6335): five golems that sat down beside the road, and the empty place of the sixth.

## Places that change hands

The Shift (a golem that is off, mostly; a griffin by day; a bear), the Sweepings (whoever was put there gets up at night; a golem; wolves), up to two spruce thickets (wolves, a bear, a row of people at night) and up to two outcrops (a griffin, a golem, a bear).
The keepers have a sign of their own (`swept`): a broom nobody else could lift, wheels and boots by size, and no fire, because a fire is litter.

## What crosses the pass (`great`, on a third of the days)

| What | When | |
| --- | --- | --- |
| **The Quartermaster** (49) | dawn to dusk | A white war bear in what is left of a harness. Her army has been gone for longer than anybody remembers, and she still goes round its posts |
| **The Plough** (50) | storm, snow, night | A golem as high as a house that clears the pass when the snow is too deep for brooms |
| Nine barefoot travellers | night | Everybody who was swept up walks home at once |
| Two golems against four of the Thanes | day | Whose road it is |

## Trails

| Trail | Cunning | Leads to |
| --- | --- | --- |
| Steps an arm long | easy | The empty place in the row |
| Feet wrapped in rags | easy | Somebody else's boots, buried |
| Wide and flat, round one spot in a careful circle | easy | Where the trolls live, and their pit |
| Here and there a polished buckle | sharp | **The Buckle Thief** (45), a griffin |
| A cart, and then no cart | sharp | The carter's strongbox, buried |
| A bear that stops where posts were | rare | The pay chest of a forgotten army, buried |

Named ones among the ordinary: **Ninth Broom** (44) among the strayed golems, **One-Boot Hallgrim** (43) among the barefoot.

## Measured (`tools/region_walk.py`, a human cleric)

| | Before | After |
| --- | --- | --- |
| Walks of 20 that break no principle | 12 | 17 |
| Land one can walk on | 16% | 50% |
| Longest time without an enemy in sight, by day off the road | 138 s | 86 s |
| The same by night | 291 s | 114 s |
| Somebody came for the walker, 8 walks by day | 15 times | 2 times |
| The same, 8 walks by night | 20 times | 20 times |
| Others there on the next day | 11 to 29% | 25 to 86% |
| Trails | 0 | 6 |

The walks do not go along the same lines, because the land is another. By night the road alone still has long quiet stretches (329 s): its keepers are few, and one hears them.

Nobody has played it yet.
