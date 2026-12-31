# The Crocodile Bend Sinkhole

Level 14 to 18, under the bend of the Valen 650 m north of Wayfarer's Rest. Reworked on 2026-12-31 by [the principles](PRINCIPLES.md).

**Who lives here:** crocodiles, round the oldest of them all.
**The twist:** some of the logs are not logs. The river left real trees on every bank, and between them lies now and then a crocodile that does not move
until somebody comes near ([statues](statues.md): `statue` on the mob). A log has no legs. The angler's notches at the bottom of the hole say so.

```text
 slide ── sinkhole ── willow_cellar ── green_hall ── root gate ── old_bank ── Old Mother Bend
   (open sky) │  └ secret: anglers_nook     │                        │  └ secret: toll_cellar
              │        │ line_hole      hatchery ─ small_run ────────┤
              │        └────────────────────┼──── (joins it)         │
              │                          secret: kettle              │
              └──────────────── mud_chute (boards, from below) ──────┘
```

**Two ways to the old bank:** the root gate, whose wedge sits beside it, or the small run, where the hatchlings go down to their grandmother.
It leaves the hatchery behind Twelve Got Away.

**Secrets**
1. The angler's nook in the sinkhole (wet boots that end at a wall, a draught): his bench, his rods, the ten boots he still has, and the hole he
   lets his line down: a way to the small run that passes the willow roots, the hatchery and the green hall.
2. The kettle behind the hatchery (a draught, a joint too clean): the hot spring that keeps the caves as warm as a kitchen.
3. The toll cellar off the old bank (a cut stone among round ones, scratches): the strongroom of a toll-gang that went down with the bank in 409 AS.
4. Small ones: a line in the angler's log, a boot under an odd pebble in the willow cellar.

**Enemies** (`data/encounters/crocodile_bend_sinkhole.json`, `data/bestiary/crocodile_bend_sinkhole.json`): sinkhole crocodiles (the first lies
alone in the open, three real logs beside it), hatchlings in twos, willow lurkers that hang in the roots, clutches of eggs that hatch when one
comes near (`clutch`, a source any place may use: [nests](nests.md), `tools/creatures/clutch.py`). Bosses: Twelve Got Away and Old Mother Bend.
Density adds crocodiles and clutches in new spots, never a bigger fight.

**Quests:** `ten_boots` (the notches), `his_mother` (the wedge of the root gate, Old Mother Bend).

**Set pieces:** `game/src/dungeon/landmarks/croc.rs`. References: `calibration/crocodile_bend/`.
