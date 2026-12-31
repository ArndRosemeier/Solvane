# The Ash Vault (level 3)

**Who lives here:** the watch of the Silver Concord's star clock. Star-ash came down the shaft in the night the second moon fell and buried them where they stood. They still lie in it, and get up when somebody comes near.

**Reworked 2026-12-31.** Before, it was a string of five round rooms with burial guards, rats and shades.

## Its shape

Local directions: `f` is the way in (yaw 51), `r` is square to it, to the north. The hall's middle is (4509.5, -2698).

| Room | What it is | Floor |
| --- | --- | --- |
| `room_0` | Porch. One watchman stands, one shape lies in the ash beside the path and gets up: that is the whole place in one room | 176.45 |
| `room_1` | Watch room, with the duty roster | 173 |
| `room_3` | The clock hall: eight sides, 25 m high, a gallery 8 m over the floor, the clock hung in the middle | 163, gallery 171 |
| `room_2` | The bunks of the watch. Its captain has the key to the winding room on the belt | 167 |
| `stair_landing` | The winders' stair, the other way down | 168 |
| `room_4` | Senn winds the clock | 163 |
| `keepers_cell`, `second_moon` | Hidden, see below | 165, 171 |

One comes out on the gallery and sees all of the hall first: the shapes on the floor, the reader of the clock before the locked door, the watchman on his round on the other side. Down by the bunks, by the winders' stair, or with one jump (8 m, the most that does not hurt).

**Hidden.** Behind the end wall of the stair landing (bare footprints, a cobweb that stirs) the keeper's cell, and behind that a second false wall into the winding room: so one gets to Senn past the captain, without the key. On the gallery, across from the way in, a wall with a clean joint: there they put the second moon when they had taken it off the clock.

## Its enemies

`ash_watchman` (plain), `ash_star_reader` (hexer), `ash_watch_captain` (brawler, veteran), `senn_ash_clad` (always there now, before a rare one). All of them stand in `data/bestiary.json`, as with the other starter caves.

The shapes are nests of the kind `gets_up` ([nests](nests.md)): one shape, one watchman. Eight of them at a low monster density, twelve at a normal one, fourteen at a high one. They lie 7 m apart or more and wake at 3.5 to 5 m, so whoever looks where they walk meets one at a time, and whoever strikes a shape first has one enemy less.

## Set pieces

`game/src/dungeon/landmarks/ash_vault.rs` (`entrance_style` `ash_vault`): the clock, the ring that fell off it, the balustrade it broke, the dial in the floor, cots, the winding drum, the second moon, ash. The moon that is left still goes round, in 74 s, and the drum turns with it. Concept pictures: `calibration/ash_vault/concept/`.
