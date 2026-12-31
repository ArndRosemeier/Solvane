# The Verdant Rim Jungles, levels 10 to 24

**The jungle is full of statues, and nobody carved them.** Basilisks live here, and what they look at stays where it is. ([principles](PRINCIPLES.md))

Concept views: [calibration/verdant_rim_wild](../../calibration/verdant_rim_wild/concept/README.md). Data: `data/world/veridia/regions/the_verdant_rim_jungles.json`,
recipes `rim_*` in `data/areas/camps/` and `habitats/`.

## Who lives there

| Who | When | What it does |
| --- | --- | --- |
| Moss-back boars (9 to 24) | dawn to dusk | One or two, rooting under the big leaves. Everything else here eats them |
| Pumas | always | On a round, or lying up on rocks and in gullies |
| Alligators | day in the ponds, night on land | After dark they walk from one pond to the next |
| Thorn-shamblers (10 to 24) | dry weather, fog, night | Stand among the plants and are one of them, a small sprout beside them at times |
| Walking shamblers | rain | They pull up their roots and walk to where the water runs |
| Liana-weavers (8 to 24) | always, on a round by night | Green spiders in gullies and under fallen giants. The webs across the ways are theirs |
| Scale-Kin dart hunters (9 to 24) | day; their hides always | One throws, a younger one tracks. They are after basilisk hides, and the snares are theirs |
| Stone basilisks | day in the sun, else on a round | Slow, and hard to leave once they have looked at you |

Everything comes alone or in twos, and of two weavers or two hunters one is weaker. `combat-sim --region`: 24 of 24 ordinary fights are won by every class alone.
Now and then the Rim-Rangers fight the hunters (`skirmish_rim`); they were at it before you came.

## Places that change hands

A pond (alligator by day, boars in the wallow, a shambler that drinks), two clearings (basilisk by day, shambler, hunters) and
both sights. The region is small: a place that changes hands lies at least 300 m from the next, also across the border, so there is room for no more kinds, and one kind too many fails `tools/starts.py`
(tors and fallen giants lost their room when the Caldera next door got its own).
The hunters have a sign of their own (`scale_kin`): hides on frames, spears in the ground, and a fire of wet wood whose smoke hangs low.

## Two sights

- **The Grey Herd** (1760, 6480; pocket `grey_herd`): eleven boars and the puma behind them, all of grey stone, in the middle of a run. An easy trail of hooves ends under the hooves that made it.
- **The Honest Sculptor** (1190, 6735, beside the Glass Road; pocket `sculptors_stall`): a stall with beasts "carved from life", with prices. The sculptor went back for the big one. He is part of the stock now.

## What crosses the jungle (`great`, on a third of the days)

| What | When | |
| --- | --- | --- |
| **The Grey Mother** (24) | day, dusk | A basilisk as long as a cart and team, looking for her young, who moult by the Sloughing Ground. One feels her steps |
| She and four hunters | day | They found her first. Whoever is left walks on, wounded |
| Eight boars at a run | dawn, dusk, night | From something |
| A great drake over the crowns | day, dusk | It takes whoever stands in the open; under the trees one is safe |

## Trails

| Trail | Cunning | Leads to |
| --- | --- | --- |
| A whole herd at a gallop | easy | The Grey Herd |
| Boots and something very heavy | easy | The sculptor's strongbox, buried |
| Belly and claws | easy | Where an alligator lies |
| Three paws and a stone | sharp | **Greyfoot** (17), the puma that got away |
| Bare claws of two hunters | sharp | Their poison chest, buried |
| Something that walks this way often | rare | A clutch of stone eggs, buried |

## Measured (`tools/region_walk.py`, a human cleric, 24 walks)

| | Before (1.359) | After |
| --- | --- | --- |
| Kinds of enemies one meets, without the named ones | 5 | 9 |
| Walks that break no principle | 13 of 25 | 17 of 24 |
| Most enemies at once | 3 | 2 |
| New groups on the same wild walk a day later | 10 to 55% | 35 to 50% |
| Groups on a walk off the roads | 10 to 17 | 14 to 21 |
| Tracks | 0 | 6 |

What the tool still names: pumas, weavers and boars that come out of the bushes from 15 to 18 m, which is what a jungle does; two stretches of three minutes with nobody in sight
(the Sloughing Ground and the steep shoulder in the north-east); and Pilots' Way on one night, since its patrols stay the same.

Nobody has played it yet.
