# Shattered Sump of Korrath

**The beasts of the steppe have taken over a cool hole under the basalt.** The twist: they lie far apart and leave each other
alone. Blood draws the next one, it comes by itself, and one hears it.

Level 14 to 17, for one player; the Matriarch at the bottom is for a group. On the Bloodsteppe, the mouth at (3570, 40), the lion
hunter's crawl at (3420, 5). By the giants' cut a painted hide warns of it: *bind your wounds before you go in*.

## The place

| Room | What it is |
| --- | --- |
| the mouth | Ranks of columns taller than a house, and a drum the giants cut and never fetched. Tracks lead in |
| `room_0`, the larder | The first fight: one lioness over old bones. The water carriers' packs |
| `room_1` and `ledge` | A gallery that ends in the open, 8 m over the pool. One can count the beasts from here, or jump into the water |
| `room_2`, the great hall | The hub. A deep blue pool under one shaft of daylight, and round it a hollow in the dust for each beast |
| `room_5` | An old manticore, alone, between the hall and the red light |
| `room_3`, the hot gallery | A stone basilisk between two vents that burn it as well |
| `room_4`, the Fire-Well | The garden: everything that ever looked at the Basalt Matriarch, as it stood (wonder `korrath_basalt_fire_well`). No lamps: the well's breath lights it every ten seconds (`vent_light`) |

Ways round: larder to `room_5` behind the hall (`back_run`), and `room_3` and `room_5` both lead on to the well.

## The beasts

Crew `korrath_basalt_sump_room_2` with `scents` ([crews.md](crews.md#beasts-that-follow-blood-scents)): the old lion stays at the
pool, a lioness, a hyena and a lion are always there, a honey badger from normal and a second lioness at high density. Each lies at
the foot of its own broken columns, 16 m or more from the next.

- **Whatever dies draws the next**, half a minute later, always in the same order. It roars, laughs or growls as it sets out.
- **While it feeds its head is down**: for 45 s it notices a visitor from less than half as far.

The good plan: kill one, step back, listen, and meet the next at the body. The bad one: two wounds in the middle of the hall.

**The Basalt Matriarch.** *Look at Me* takes 3.5 s and finds only eyes: turn your back, step out of her sight or interrupt it, or
stand as stone for 5 s. *Sweep of the Tail* takes 2.4 s, 6.5 m round her: step back. The garden says it before she does: the
beasts that ran from her without turning round have no mark on them.

## What is hidden

- **The lion hunter's hide** (`korrath_hide_wall`, on the `back_run`: boot prints and a draught). A window high over the hall, a
  bedroll and a book that says how the beasts take turns. The crawl from it comes out on the hillside in the west.
- **The giants' room** (`korrath_giants_wall`, at the end of the garden: a clean joint and light). An unfinished drum with half of
  the storm's eye cut round it. They stopped when Harn looked; he stands before their door.

## How it is made

`data/encounters`, `data/dungeons` and `data/looks/dungeons` under `korrath_basalt_sump.json`, set pieces in
`game/src/dungeon/landmarks/korrath.rs`. The stone beasts are the living ones, caught in a clip (`hewn::posed`).

## Not played yet

Nobody has played it. Worth watching: whether half a minute between two beasts is enough to breathe, whether one hears which way the
next one comes from, and whether everybody finds out that one may turn one's back on the Matriarch.
