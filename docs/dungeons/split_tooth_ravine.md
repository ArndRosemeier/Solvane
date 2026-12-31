# Split-Tooth Ravine

Level 9 to 12, in the west of the March; Aldric Thorne and Bryn in Oakhaven send people there. Reworked on 2026-12-31 by [the principles](PRINCIPLES.md).

**Who lives here:** bears in the rock south of the cleft, spiders in its far half. They have been at war since the spiders hung up a yearling with a honey pot.
**The twist:** whoever harms only one side is left in peace by the other ([sides and clashes](../SPINE.md#dungeons)). The first thing one sees behind the wedge is a bear and a spider fighting.

```text
 wedge ── first_cleft ══ (open cleft) ══ larder ══ web across the way ══ widows_court ── the Dowager
   │         │   └ secret: rangers_perch ──┘ (drop)   │                     │   │
   │      bears_den ─ secret: honey_hall ─┐        silk_cellar ─ secret: dowry ── dowagers_stair
   │         │                            │
   └──── winter_den (Old Honeycomb) ── old_crack ── (they fight here) ──────┘
```

**Two ways to the Dowager:** the strung way, where one cuts the anchor line beside the web, or through the bears' winter den and the old crack.
Who fights the spiders may walk the second way without a blow; who fights the bears finds the spiders quiet, until the Dowager.

**Ways back:** boughs from the winter den to the wedge and a curtain of silk on the Dowager's stair, each broken from its far side.

**Secrets**
1. The rangers' perch over the first cleft (boots that end at a wall, a joint too clean): a lamp, supper, a tally of what lives here, a
   window on the cleft and a drop into the larder.
2. The honey hall behind the bears' den (claws on a slab, a draught): the wild combs that the war is about, and a way round the winter den.
3. The dowry behind the silk cellar (light in a joint, footprints): nine wedding gifts from nine husbands, never opened, and a stair to the court.
4. Small ones: the tally on the perch, a stone the cubs hid something behind in the winter den.

**Enemies** (`data/encounters/split_tooth_ravine.json`, `data/bestiary/split_tooth_ravine.json`): den bears and yearlings; larder spiders,
some of them hanging over the way, their hatchlings, and egg sacs that open when one comes near. Bosses: Old Honeycomb (lies down on people; step
aside) and the Dowager Nettlecoil (burn or cut her webs, mind the egg sacs).

**Quests:** `honey_season` (the scratches in the bears' den, Old Honeycomb), `family_recipe` (the anchor line, the Dowager), `trouble_at_split_tooth`.

**Set pieces:** `game/src/dungeon/landmarks/split_tooth.rs`. References: `calibration/split_tooth/`.
