# Kraghold & The South Rim Fjord, made wild

Levels 1 to 12. **Everything here follows its nose.** Fish oil drips from the sledges on the Supper Road. The rime
wolves come after it, then the ice bears, then the drip-lickers. Whoever holds the oil holds the place.

How a region is made wild: [the principles](PRINCIPLES.md). All of it is data in
`data/world/veridia/regions/kraghold_the_south_rim_fjord.json` and the camp recipes `rim_*`.

## What is there

| What | How |
| --- | --- |
| Rime wolves, white, alone or in twos | `rim_drip_wolves`, along the ways and over the open heath |
| Timber wolves, alone or in twos, in the inner wood | `rim_timber_wolves`; Tallow-Tooth runs among them |
| Ice bears by day, and at any hour while it snows | `rim_ice_bear`, among boulders and by the water |
| Drip-lickers, goblins with a stolen lantern, from dusk to dawn and in fog | `rim_drip_lickers` |
| Places that change hands (about 10): thickets, rocks, fallen giants and the three sights | `holders`: Mammoth-Hunters or a Hearth-Clan pair (sign `giantkin`, a big tidy fire), drip-lickers on a cask (sign `oil_goblins`), wolves, bears |
| Snares | `traps`, owned by drip-lickers who stay at home (`rim_snare_den`) |
| Broken carts, two of five honest | `ambushes`, `rim_cart_ambush` |
| Something big on some days | `great`: Broken-Tusk, the old mammoth cow, or nine rime wolves in file |
| Snow | `"snow": true` in `weather.json`: what falls here is snow |

No sick wolves live here any more, and hardly any brown bears: they came on top of a pair and made three or four.

## Trails

| Trail | Cunning | Leads to |
| --- | --- | --- |
| `dripping_cask`: goblins dragging something that drips | easy | a buried cask of lamp oil |
| `oil_on_the_paws`: wolves that walked through a puddle | easy | their lair |
| `short_measure_round`: one bear, very heavy | sharp | Short-Measure, an ice bear that drinks casks down to where nobody notices |
| `place_at_the_table`: one pair of boots | rare | what somebody without a hearth laid by for the next guest |

## Sights off the road

Story pockets in `pockets.json`; the models are AssetGenerator's `prop_oil_sledge`, `prop_boat_hall` and
`prop_giants_supper`, the pictures they were made from are in `calibration/kraghold/concept`.

| Sight | Where | What it tells |
| --- | --- | --- |
| The Spilled Sledge | 2088, -5316, 40 m east of the Supper Road | Four casks of fish oil went into the snow, and everything with a nose has been there since |
| The Hall Under the Boat | 1490, -5446, on the shore of the inner fjord | An old boat turned over, and people moved in underneath |
| The Long Supper | 1410, -5566, on the moor above it | A giants' table nobody cleared away |

Broken-Tusk is the library's mammoth with one tusk broken off by `tools/creatures/broken_tusk.py`. The whole one
(`mammoth` in `creatures.json`) is there for every region.

## Not played yet

Nobody has played any of it. Measured with `region_walk.py`: at most three enemies at once (before: six), no stretch of three
minutes with nobody, all 22 ordinary fights won alone by all 14 classes. From one day to the next 5 to 50% of the groups are
new: the ordinary ones move on every third day only. Clearings (`glade`) find no room in this land, and places that change hands need 300 m
between them, so tors and boulder fields got none. Wishes: a sledge that really drives along the Supper Road with a
lantern and wolves behind it, and cracks in the ice that breathe frost (a kind of vent that is not there yet).
