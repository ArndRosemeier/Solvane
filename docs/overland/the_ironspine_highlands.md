# The Ironspine Highlands, made wild

Levels 14 to 28. **The passes belong to whoever is biggest today.** The road runs up a long valley. East of it stands the Anvil Stair, with
a pass at its northern and one at its southern end, and behind it a high shelf over the sea. So there is always a second way round.
At every pass somebody sits, and what stands beside them says who.

How a region is made wild: [the principles](PRINCIPLES.md). All of it is data in `data/world/veridia/regions/the_ironspine_highlands.json`
and the camp recipes `pass_*`.

## The land

Only 15% of it could be walked; now it is 55% (`cargo run -p solvane_areas --example walkable -- the_ironspine_highlands`). The ridges Anvil Stair and
Fell Root are open where the passes are (`map.json`), and the foot of the crags is wider (`crags_m`, `rugged` in its biome).
The levels rise with the way over the passes: 15 to 18 along the road, 21 in the passes, 25 to 28 on the shelf (`levels.anchors`).

## What is there

| What | How |
| --- | --- |
| Pass giants, alone, by day | `pass_giant_walk`: on the way from one pass to the next, to see who sits there |
| Cyclopes on the pastures by day | `pass_cyclops_walk` |
| Gorge harpies, one or two, as long as it is light | `pass_harpy_flight`; Grandmother Updraft is one of them |
| Fold rams, one or two, that got out of the fold | `pass_rams`; they butt whoever stands with a slope behind. Mind-the-Drop is one of them |
| Manticores by day, pumas from dusk to dawn | `pass_manticore_hunt`, `pass_puma_hunt`; both hunt deer |
| Crag gargoyles at night and while it snows | `pass_gargoyle_walk`; in a pass one sits still like a stone until somebody is near |
| Hoist goblins with a lamp, at night and in fog | `pass_goblin_round` |
| Stone basilisks by day, a bear here and there | as in other lands |
| Places that change hands: the five sights, outcrops, fallen rock and tors | `holders`; the signs are `giants`, `flock`, `harpies`, `gargoyle`, `hoist_goblins` and `beasts` |
| Snares, and broken ore carts, two of five honest | owned by hoist goblins (`pass_snare_den`, `pass_cart_ambush`) |
| Wind in the passes and at the brink | `vents` of the kind `gust`: it carries one along and hurts nobody. The one at the brink blows inland |
| Something big on some days | `great`: the Wool-Gatherer, a cyclops as tall as a house, with five rams; the rams alone; a giant and a cyclops who both want the same pass; a drake that looks down |
| Snow | `"snow": true` in `weather.json`: what falls here is snow |

## Trails

| Trail | Cunning | Leads to |
| --- | --- | --- |
| `wool_on_the_stones`: many hooves and tufts of wool | easy | a cyclops with his fire |
| `iron_on_a_string`: goblins dragging something heavy | easy | a buried crate of Delver lamps |
| `quills_on_the_ledge`: paws, a dragging tail and blood | sharp | a manticore's lair |
| `heavier_than_the_stone`: one giant, very heavy | sharp | Old Counterweight |
| `toll_paid_in_advance`: a pedlar with one short leg | rare | the toll somebody paid the giants once and for all |

## Sights off the road

Story pockets in `pockets.json`, drawn first in `calibration/ironspine/concept`.

| Sight | Where | What it tells |
| --- | --- | --- |
| The Giants' Scale | 9460, 230, east of the Way-Spire | On it giants weigh each other for the pass |
| The Northern Toll | 9690, -500 | What those wore who did not pay |
| The Western Toll | 8820, 190 | The same, mostly pots |
| The Shepherd's Fold | 9120, 335, in a ring of rock west of the road | Where the Wool-Gatherer counts his rams |
| The Hoist at the Brink | 10176, -90, on the shelf over the sea | Where the Delvers let their ore down to the ships |

## Measured

Twenty walks of ten minutes, before and after: 18 to 34 groups by day and 7 to 24 at night (it was 1 to 11), 14 to 53% of them new
the next day, 10 of 20 walks break no principle. At most three come at once, two rams and a giant by the hoist.
Every class wins each of the 26 ordinary fights alone (`combat-sim --region the_ironspine_highlands`).

## Not played yet

Nobody has played any of it. Worth a look by hand: whether the ways through the Anvil Stair are easy to find from the road, whether the wind at
the brink is fun or only a nuisance, whether a gargoyle that sits like a stone is noticed in time, and the Wool-Gatherer with his five rams, who has
been tested but never seen in a picture.
