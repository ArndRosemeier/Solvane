# The Amber Riverlands

**The Red-Briar hold the crossings of the golden river, and the crocodiles hold what the Red-Briar lose.** By the
[principles](PRINCIPLES.md); the region's file is `data/world/veridia/regions/the_amber_riverlands.json`.

## What one meets

| What | Where (x, z) | How it is made |
| --- | --- | --- |
| **The Thursday Coach**: the mail coach that missed the bridge, sunk in the shallows of the Valen, its letters on the bank. By day a crocodile lives in it or the Red-Briar look for the mail; by night and in fog a passenger is back | 1396, -662 | story pocket `drowned_coach` with `prop:drowned_coach`; `holders` with a `place`; the trail `into_the_coach` leads there |
| **The Barefoot Line**: a clothes line with the boots of everybody the Red-Briar sent home, one pair fit for a giant. The militia come by now and then | 1936, -376 | story pocket `barefoot_line` with `prop:boot_line`, `prop:boot_heap`; `holders`; the trail `barefoot`, read backwards |
| **The Orchard of Roots**: apple trees pulled out and put back upside down. A hill giant is at it by day; when he is away the bears have the apples, or the orcs look what he left | 2524, -904 | story pocket `pulled_orchard` with `prop:upturned_tree`; `holders`; the trail `pulled_trees` |
| Broken walls, small woods and ponds that change hands: the Red-Briar's toll, the militia, orc outriders from the steppe, bears, crocodiles, the drowned | drawn by the world's seed | `holders` with a `kind` |
| **Windfall**, a giant twice as high as the others, on some days; or the griffin over the river, or the whole Red-Briar with a day's takings, or Windfall and somebody who wants his orchard | anywhere in the wild | `great`; one feels the steps from 110 m (`treads` in `data/sounds.json`) |
| Six trails: three easy ones to the three sights, a sharp one to Gnarljaw, a sharp one to buried toll money, and one that a thief alone reads at first | both sides of the river | `trails` |
| A felled tree or a broken cart on the way, with the Red-Briar behind it. About every second cart is only a cart | few, 300 m apart | `ambushes` |

## Who lives here

Almost everybody goes alone or in a pair, with recipes of the region's own (`amber_*`). People carry a lantern by night. The
full camps of the Red-Briar and their skirmishes with the militia are for a group and stand well apart; one sees their fires from afar.
Steel does nothing to a mist wraith, so there is never more than one, it keeps to the banks and it only comes by night or in fog.
The militia are friends of whoever Oakhaven likes. The Iron Tusk are friends of an orc.

The roads keep their owners ([roads](roads.md)). The town, the fort, the toll bridge and the dungeons are as they were, and
so are the quests that hunt highwaymen, crocodiles and the way spire.
