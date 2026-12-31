# Brambleford Vale (level 1 to 10)

**By day the hedges are hedges. By night they walk.** Boars and goblins have the orchards in daylight; after dark the briar folk
come out of the hedges. Rules: [the principles](PRINCIPLES.md). Data: `data/world/veridia/regions/brambleford_vale.json`.

## Who is there, and when

| When | Who |
| --- | --- |
| Day | Boars in their thickets (`vale_boar_lair`), goblins who go from orchard to orchard (`vale_goblin_pickers`), cutpurses, briar folk asleep in a thicket |
| Dusk | Boars leave the thickets for the windfalls (`vale_windfall_boars`), sprites, cutpurses |
| Night | Walking hedges (`walking_hedge`): one or two briar spriggans on a round, who stand still for a moment now and then and look like a bush |
| Always | Redjaw scouts and lynxes in the rougher north and west, the Shire-Wardens on their roads |

Everybody comes alone or in twos.

## What changes

- **Places that change hands** (`holders`): two broken walls (goblins, cutpurses, the dead), three copses (Redjaw, boars, sprites, a walking
  hedge) and three thickets (boars, briar folk, a walking hedge, sprites). Now and then nobody is home.
- **Something big, now and then** (`great`): Old Wallop, a boar as big as a cart, by day; nine hedges walking in a row by night; a
  sow with eight piglets in the morning.

## What sharp eyes find

A pit by some Redjaw camps, and five trails: drag marks of roots to a sleeping briar thicket, trodden windfalls to a boar lair (both easy), Tuskmother
Brindle's way, the way of Silent Moll, and coins somebody lost on the way to where they buried the cider press's money.

## Measured (`tools/region_walk.py`, 20 walks)

| | Before | After |
| --- | --- | --- |
| Most enemies at once | 6 | 2 |
| Walks that break no principle | 4 | 6 |
| Groups on a ten minute walk off the roads | 21 to 24 | 12 to 24 |

What the tool still names: three to five quiet minutes round the star circle, by the river and near the settlements, where nobody may camp;
two hidden dangers on a night walk, because it counts walking hedges as hidden though they hide only while they stand; and few new
groups on the next day, until ordinary groups change with the day everywhere (work order D).

Nobody has played it yet.
