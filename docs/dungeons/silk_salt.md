# The Salt Loom

**Spiders have spun the rope makers' salt cave shut, and they sit under the roof.** The twist: they drop. Threads that glitter
show where, so one looks up before one walks.

Level 3, for one player. From Solkara along Warm-Spring Road, west past Solkara Way-Spire, then The Molt south-west. The mouth is
at (-1710, 4800), under a timber frame hung with sounding leads. Errand: Rath Three-Knots, "Salt on the Shuttle".

## The place

The pilots of Solkara spun their sounding line here. Its light comes from clear cubes of salt; the only warm lights are candles in
the two rooms the spiders never found.

| Room | What it is |
| --- | --- |
| `room_0`, the winding room | The first fight, and the whole lesson: one weaver over the middle of the floor, its threads against the dark wall |
| `room_1`, the rope walk | Thirty metres of posts with line still on them. One weaver walks below, one or two hang above |
| `room_2` | The Salt Mirror (wonder), with one that hangs and one that stands |
| `room_3`, the great loom | A pillar of salt with silk strung from it to every wall like warp, and the bells of lost ships in it. The Silk matron or Bellspindle |
| `line_store` | The line master's store, on the pilots' own way from the winding room to the great loom |

One ring: winding room, rope walk, great loom, line store. Whoever finds the pilots' way gets round the rope walk, and has a second
way to run.

## What is hidden

- **The pilots' way** (`loom_pilots_way` in the winding room, `loom_back_way` in the great loom): a slab on a greased pin, with a
  draught and scratches. In the store a line book, the line master's chest and a false bottom in it.
- **The salt garden** (`loom_garden_wall`, behind the mirror): a cave of clear cubes as large as chests. Its light comes through
  the joint.
- **The watchman's cell** (`loom_watch_wall`, off the rope walk): a bed, candles, and wax in the cracks from the inside.
- A line scratched into the wall of the first room says it outright: where the thread shines do not stand.

## Density

Low: five fights. Normal adds one over the last door; high one more over the rope walk and one at the edge of the great web.
Nobody is ever added to a fight. Alone, every class wins every fight here (`combat-sim --dungeon silk_salt`).

## In the code

`game/src/dungeon/landmarks/salt_loom.rs` builds everything in the rooms' own metres and asks the carve where walls and roofs are,
so the rooms may still change. Look: `data/looks/dungeons/silk_salt.json`. Old saves: the camps `silk_salt_room_1`, `_room_2` and
`_guardian` keep their ids.

Learnt here:

- Where can one hang? `cargo run --release -p solvane_areas --example roofs -- silk_salt -1775 9.86 4758 5 14` prints the roof as
  numbers. Under a stepped roof only the middle is level.
- A web has to be tied from its hub outward. Ties that begin at its rim miss it, and it hangs in the air.
- Warp has to be tight (no slack), or the weft floats beside it.

## Not played yet

Nobody has played it. Worth watching: whether the threads are seen in time while walking, and whether anybody finds the pilots' way.
