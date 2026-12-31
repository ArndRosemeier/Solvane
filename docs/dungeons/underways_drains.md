# The rats of the Crooked Drains

Levels 3 to 5. Situation in one sentence: *the rats below the market have a king, and a squeak brings the next rats.*

**How to get there.** Cinderwick, down the market grate, southwest at the fork to the sluices. The gnawed hole on their north side
leads to the rats. Cora Cork at the market has the errand "The Drainage Tax" (level 5).

```text
  sluices ── gnawed hole ── LARDER ───────── THE KING'S HALL ── worn stair ── court (the empty throne) ── inn
                              │  ┊              │        │
                              │  loose bricks   │        sump, below the market grate
                              └── nursery ──────┘        ┊
                                                 mudlark's room ┄┄ inspection walk
        ┊ ┄ behind a wall that gives way, or that something breaks through
```

All pieces are called `king_*` in `data/dungeons/underways.json`. The hall lies 9 m under the court.

- **Who lives here.** Crew `kings_rats`: the king alone at home, and one, two or three pairs by the monster density. A **squeaker** goes with
  every pair. It bites little, but its squeal (2 s, any interrupt or a stun stops it) sends the next pair. That is the shared trade
  `squealer`, the first one for animals: it has no weapon (`arms` may be left out of a trade). At half health the king squeals himself, and whoever of his
  court is still alive comes. Whoever clears the pairs first has him alone.
- **Nests** in the nursery and the larder, and bricks in the larder's south wall that two rats gnaw through from normal density up.
- **The king** (`majesty_of_spoons`, level 5): the black-tailed rat at twice its size with a crown of bent spoons on its head bone
  (`tools/creatures/crowned_rat.py`). Every class wins against him alone at level 5; at level 4 all but the enchanter.
- **The best of what fell through the grate** stands behind him.

## Hidden

| What | Where | What gives it away |
| --- | --- | --- |
| The mudlark's room | the east wall of the sump | one dry patch in a wet wall, prints that end at it |
| Its other door | the inspection walk above | a draught, scrapes. So one can come in behind the king |
| What one rat kept from the king | the north wall of the larder | crumbs of mortar |

## What stayed

The four quiet ways for beginners are quiet: no round of the rats leaves their hole or their stair, and a test keeps it so. The cheese errand, the blue ring, the bung and
the guard's key work as before. The king on his throne in the court was a figure one bargained with. It is now an empty throne with
a spoon that waits for the ring, because the king himself is at home below.

Set pieces: `game/src/dungeon/landmarks/rat_king.rs`; the filth on the floors is `Loose` in `works.rs`. Concepts: [`calibration/underways/king`](../../calibration/underways/king/README.md).
