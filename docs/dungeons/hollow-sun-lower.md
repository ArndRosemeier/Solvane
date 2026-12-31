# The Hollow Sun: from the water clock down

**Below the sun temple the dead still serve Solenne's clock, and whenever the light turns red they are at their strongest until it is over.**

Levels 13 to 25, for one player: the Water Clock (13 to 17), the Burnt Ephemeris (18 to 21), the Engine of the Eclipse (22 to 25). One comes down
from the court through the crossing or the caged dawn, or over the high walk. Meret, Ved, Nineweight and Solenne stay.
[The arcade and the court](hollow-sun-upper.md) are a part of their own.

## The red light

Every 180 s the lamps of all three parts falter for 6 s and then burn red for 32 s. While they do, whoever serves the clock strikes harder and
faster. The line on the screen says so, and how long it still lasts. How it works in every place: [dark_hours.md](dark_hours.md).

White lamps do not turn. They hang in the dripping cave behind Nineweight, in the index, at the plumb line and in all hidden rooms. A foe that
follows one there loses its strength at once: so one can choose where to fight.

## Who is there

| Who | Trade | Where |
| --- | --- | --- |
| Drawer of the water clock (13 to 24) | brawler | everywhere, always as the plain one of a pair |
| Clerk of the hours (15 to 21) | hexer | sluice, debtors, the archive |
| Reader of the burnt year (18 to 24) | grave caller | shadows, ash stacks, eaves |
| Acolyte of the unset sun (21 to 25) | firebrand | flue and engine; its halo shines ahead of it |
| Shade bearer (21 to 25) | shield bearer | engine |
| Noon ward (13 to 24) | none, a guard like those of the court | by the fallen counterweight, stands like a [statue](statues.md) |

Three [crews](crews.md): the Night Shift at the brass wheel (down to the cistern; at normal density also up to the high walk), the Evening Office in
Nightfall (to the Equinox), and the Shade Bearers in the Corona (west to the winding house; at high density north to the escapement).

## What is hidden

- **The debtors' tunnel** (`sun_debtor_hole`, behind the counting bench): comes out in the dripping cave, behind Nineweight.
- **The clockmaker's room** (`sun_night_lamp_wall`, off the high walk): the white lamp, and what white light is good for, on the wall.
- **The true chart** (`sun_true_chart_wall`, in the binder's room): the day of the eclipse, on the one chart that Ved kept.
- **The winder's way** (`sun_mirror_door`, in the escapement): past brass mirrors to the back of the black sun, round the Corona and its guard.
- **The summer room** (`sun_summer_door`, behind the black sun; the stones are warm): why she stopped the clock.

## In the code

`game/src/dungeon/landmarks/hollow_sun_low.rs` builds what stands in the rooms. `hollow_sun_dress.rs` fills them: `ROOMS` says how
many weights, pipes, wheels and bookcases each one gets, and they look for free walls themselves. The bodies come from `tools/creatures/sun_servants.py` (numpy alone:
it dresses the risen skeleton). Rooms, foes and rounds were written by `dungeons/hollow_sun/low.py` and then `low2.py` (piers, sizes, shade) in the project's files; the floors under a round come
from `cargo run --release -p solvane_areas --example floors -- hollow_sun corona windlass`.
Concept pictures: [calibration](../../calibration/hollow_sun/concept/lower/README.md).

Old saves: every camp keeps its id. `sun_brass_wheel`, `sun_nightfall` and `sun_corona` are now the homes of the crews.

## Not played yet

Nobody has played it. Worth watching: whether 32 s of red are felt as danger without stopping the way for too long, and whether a pair of an acolyte
and a shade bearer is too much for a ranger or a wizard of its own level (the simulator says so; see the open question about the classes).
