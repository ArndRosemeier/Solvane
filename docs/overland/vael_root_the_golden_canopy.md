# Vael-Root & The Golden Canopy, levels 1 to 10

**The golden giants bleed amber, and everything in the wood comes for it.** ([principles](PRINCIPLES.md))

Concept views: [calibration/vael_root_wild](../../calibration/vael_root_wild/concept/README.md). Data: `data/world/veridia/regions/vael_root_the_golden_canopy.json`,
recipes `vael_*` in `data/areas/camps/` and `habitats/`.

## Who lives there

| Who | When | What it does |
| --- | --- | --- |
| Silklings (1 to 4) | always | The weavers' young, one or two, on the ground round the town |
| Goldleaf sprites (1 to 8) | dusk to dawn | Lick amber from the bark, one or two at a time |
| Bough-weavers (3 to 12) | always | Golden spiders, alone, on a round between their webs. They walk, so one sees them |
| Mast boars, black bears | day | Boars root under the giants, bears break the bark |
| Lynx, puma | always | Among the rocks; the puma only in the north |
| Sap thieves (2 to 12) | day | Goblins with an auger, one or two, from tree to tree |
| Amber haulers | night | A thief and a boiler with a lantern, always on the move |
| Boiling places | always | A boiler and a thief who stay put. The snares nearby are theirs |
| Bough-weavers on silk | always | One under a giant's crown, head down, its larder of cocoons beside it. The threads are its sign |

**What feeds on amber shines by night**: the sprites, the weavers and their young carry an amber light, seen from up to 45 m (`glowing` in `data/perception.json`, the light in
`data/looks/creatures.json`). So the wood is dark, and still nobody jumps out of it unseen.

No wolves: the neighbours have them. Everything comes alone or in twos.

## The land

North of the town stood a wall of rock up to 300 m high: 30% of the region could be walked on, now 54%. The hill of the Gold Bough is 50 m high and broad, the crags begin at 170 m
and the bluffs are fewer (`map.json` ridge `gold_bough`, `crags_m` and `rugged` in the biome). The mountains in the north-east, towards Khaz-Dûrn, are as they were. The region is small and its corners lie in the sea,
so the levels stand at four points (`levels.anchors`): 1 at the town, 6 in the western groves, 7 on the hill, 10 at the north point.

## Places that change hands

Fallen giants (up to 5), rocks (up to 2) and ponds (up to 2). Thieves have the hollow trunks by day and sprites by night; a weaver, a bear or nobody has them else.

## The tapped giants

One giant in seven, 300 m and more from the town and every place of the map, has been tapped: taps in rows up to where a goblin with a ladder reaches, and amber running down from them (`land/giants/tapped.rs`).
**The Bled Giant** (7391, -1689; pocket `bled_giant`) is where it is boiled: a kettle on its fire, tubs, a sledge, barrels, two beds, and the watch (`vael_sap_watch`).

## The First to Fall

(6980, -1210; pocket `first_to_fall`.) The oldest giant fell before there was a town and rotted hollow: a hall 32 m long, from its roots to its broken end, with light falling through the roof. It changes hands:
thieves by day, sprites by night, a weaver or a bear at any hour, or nobody. Its model is `pockets/giant_hall.rs` (`lod:giant_hall`), grown from the same wood as the standing giants.

## What crosses the wood (`great`, on a third of the days)

| What | When | |
| --- | --- | --- |
| **The Hive That Walks** (14) | day, dusk | A hollow oak 7.5 m high that got up on its roots with Sennel's bees in it (the town's quest "The Hive That Walked" tells how it began). It trudges, so one can always leave it behind |
| The hive and two black bears | day | They want its honey. Whoever is left walks on, wounded |
| A weaver and her brood | dawn, day | Twelve silklings behind her in a line |
| The sprites' line | night | Ten of them, all to the same tree |

## Trails

| Trail | Cunning | Leads to |
| --- | --- | --- |
| Boots and something dragged | easy | The thieves' tub of raw amber, buried |
| Hooves | easy | Where the boars lie |
| One bear, prints that stick | sharp | **Sweetjaw** (7), glazed with amber |
| Claws and a dragged hem of silk | sharp | **Old Selvedge** (10), the eldest weaver |
| Somebody barefoot and light | rare | A Singer's seed chest, buried |

## The walks, before and after

| | Before (1.299) | After |
| --- | --- | --- |
| Hidden threats on a walk | 4 to 6 | 0 or 1 (a snare or a weaver on silk) |
| Enemies at once | up to 6 | 2, on 1 of 12 walks 3 |
| Kinds one meets | 3 | 10 |
| Level of the land one crosses | 3 to 4 | 7 on the long ways |
| New the next day | 0 to 9% | 29 to 47% |
| Came out of the dark before one saw them, on 12 walks | | 4 times (12 before they shone) |

At low density the walks meet about a third of the groups and the nights get lonely (up to 5 minutes with nobody in sight); at high density
a fifth more, never more than 3 at once. Every class wins all 26 ordinary fights alone (`combat-sim --region`). By night one still goes up to
230 s without an enemy in sight on one of the ways: that is the hill above the last groves, and quiet there is fine.

## Open

- Nobody has played it.
