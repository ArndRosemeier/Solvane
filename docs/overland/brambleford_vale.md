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

Everybody comes alone or in twos, and of two hedges or two sprites one is small (`briar_sapling`, `sprite_whisperer`). The sapling cannot stand
still yet, so it gives the hedge beside it away. `combat-sim --region`: 30 of 30 ordinary fights are won by every class alone (before: 27).

## What changes

- **Places that change hands** (`holders`): two broken walls (goblins, cutpurses, the dead), three copses (Redjaw, boars, sprites, a walking
  hedge) and three thickets (boars, briar folk, a walking hedge, sprites). Now and then nobody is home. One sees from outside who it is: scrap and a small
  fire of the goblins (sign `scavengers`), a ring of flowers with a light over it where sprites dance (`sprites`).
- **Something big, now and then** (`great`): Old Wallop, a boar as big as a cart, by day; nine hedges walking in a row by night; a
  sow with eight piglets in the morning.

## Two sights

- **The Scarecrow Moot** (north of the village, x 540, z -1962): in the corner of a field, seven scarecrows sit round a long table with a lamp on
  it. One sleeps, one listens. There is one seat left. No farm knows who put them there. At night somebody else may be sitting beside the hedge.
- **The Great Tun** (east, x 1064, z -1945): a cider cask as big as a cottage that rolled away from its cart and stopped at an oak. The lid is out and
  one can walk in; boars, cutpurses or a lynx may have had the same idea.

Both are pockets with something to read and 40 XP, both change hands, and `straw_feet`, an easy trail of something light that was dragged, ends at the Moot.
Pictures to aim for: `calibration/brambleford_wild/`.

## What sharp eyes find

A pit by some Redjaw camps, and six trails: straw feet to the Moot, drag marks of roots to a sleeping briar thicket, trodden windfalls to a boar lair (both easy), Tuskmother
Brindle's way, the way of Silent Moll, and coins somebody lost on the way to where they buried the cider press's money.

## Measured (`tools/region_walk.py`, 20 walks)

| | Before | After |
| --- | --- | --- |
| Most enemies at once | 6 | 2 |
| Walks that break no principle | 4 | 6 |
| Groups on a ten minute walk off the roads | 21 to 24 | 12 to 24 |

What the tool still names: three to five quiet minutes round the star circle, by the river and near the settlements, where nobody may camp;
two hidden dangers on a night walk, because it counts walking hedges as hidden though they hide only while they stand; and few new
groups on the next day; that was before ordinary groups moved on with the day (1.308).

Nobody has played it yet.
