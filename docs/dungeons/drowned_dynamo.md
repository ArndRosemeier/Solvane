# The Drowned Dynamo

Level 10 to 15, on Shift Path north of Last Shift Works. **A dead night shift still works at an engine that stands under water.** Eighteen went down and none clocked out. Current runs through the water every few breaths.

```text
 larder ┄┄ mess (room_3) ── clocking-in (room_0) ── mouth
              │                   │
              │              gallery round the ENGINE HALL (room_2): a drowned basin, dry quays round it
              │                 │ stair       │            │              │
              │              ═ cable gallery ═╯ (water)    │ key          └── bunks ┄┄ pay office
              │              │                             │                    │
           winding shop (room_4)                     Overtime's hall (room_6) ══╯ relief door, barred from inside
              │                                            ┊
           pump sump (room_5, water) ── shelf ┄┄┄ tail race ┄┄╯       ┄┄ behind a wall that gives way
```

- **Who lives here.** Drowned greasers (plain, a first foe at the clock), stokers (brawlers), linemen (the trade `lineman`, new: long casts of lightning, a loose live end round your legs, a jolt that gets a failing friend going again) and one charge hand. One crew with its beds in the bunk room: a pair walks the quays, from normal density a pair goes up to the clock and back, at high density a pair wades the cable gallery. Old Overtime waits alone.
- **The current** ([steam.md](steam.md), `of: current`): the hall's basin, the cable gallery and the sump. The cable ends spit for three seconds, then lightning runs over the water. The quays are dry, and so is any stone above the water. It hits the dead as well once they fight you, and harder: draw them in.
- **Three ways to Overtime.** The charge hand in the winding shop has the key to the iron door on the north quay. The relief door behind the bunks is barred from his side: it can be broken, and everybody hears it. Behind the sump's shelf the old tail race lies walled up, dry, and comes out beside him.
- **What nobody shows you.** The cook's larder behind the shelf with the bowls. The paymaster's office behind a locker, with the letter that explains all of it. A loose brick over a bunk, and what is scratched on the wall of the mess.
- **Old Overtime** stops for supper now and then once he is hurt, as he always did when the soup came. For seven seconds he is slow and takes a third more. When he strikes the hour, be ten metres away.
- **Kept:** the ids of the camps, of the paybox and of the punch clock, the wonder in the hall (now *The Engine in the Sea*), the quest *Clocking Off* (its directions are new). It was a generated delve (`delves.json`); it is an ordinary small cave now (`own` in `hollows.json`).
- **Built by** `game/src/dungeon/landmarks/{night_shift,timekeeper}.rs` (`entrance_style: dynamo`); concept and pictures in [`calibration/drowned_dynamo`](../../calibration/drowned_dynamo/README.md).
