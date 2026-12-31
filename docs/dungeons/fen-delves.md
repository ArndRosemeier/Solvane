# Sunken Vane's Crossing and the Drowning Sink

**The Drowning Sink was made anew in the dungeon overhaul: [its page](the_drowning_sink.md).** What stands here about it is how it was before, except for the entrance and the stone.

Two small places under Duskhollow Fen ([#923](https://github.com/ArndRosemeier/Solvane/issues/923); first sketched in the [proposals](missing-dungeons-ideas-claude-opus-5.5.md)). Each takes 10 to 20 minutes, has one key, one short way out and one thing worth going for.

| | Sunken Vane's Crossing | The Drowning Sink |
| --- | --- | --- |
| Levels | 18–22 | 20–24 |
| Where | Under the village; the dyke stair at (1236, 1517) | By the drowned causeway; the root door at (1524, 2182) |
| Rooms | Ferry Row, the drowned street, the Eel and Anchor, the mill, Chapel Yard, Reeve's Court | Sinkhole of 27 m with two ledges, clay shelf, eel pot, sleeper's cell, log jam, drowned dome |
| Who lives there | Drowned villagers, lantern neighbours, bailiffs | Sink-lights, peat oozes |
| Boss | Reeve Hollis, 22 | Grendis Mudmother, 24 |
| Short way out | Cast off the ferry rope in Reeve's Court: the eel-wives' gate opens to Ferry Row | Wind up the windlass on the sinkhole's floor: the root gate opens to the rim |
| Wonder | The Bell of Aurelia, beside a chapel up to its gables in water | The Children of the Mere: jellies under the dome |
| Stone | `sunken_village`: peat and roots over trodden lanes | `sink_beds`: thin beds of wet slate mud, bog oak underfoot |
| Rooms and ways | Boxes with a flat lid of peat, lanes that narrow upwards | A round shaft open to the day, caves, tall clefts |

**Files.** `data/dungeons/<id>.json` and `data/looks/dungeons/<id>.json`; set pieces in `game/src/dungeon/landmarks/drowned.rs` (forms `peat_roof`, `house_fronts`, `lane_bridges`, `sunken_chapel`, `bog_oaks`, `fen_eye`, `troll_isle`); the colour of the water under `water.<id>` in `data/looks/light.json`.

`house_fronts` finds the long walls of a room as carved and stands houses against them, leaving the mouths of the lanes open: the street needs no list of houses.

**Entrances in the fen.** Pools lie every few metres there, each at a level of its own, and a cut below one leaves its water hanging in the air. Both doors stand where no pool lies within 13 m of the way in, up to 20 m out from the door: that is how wide its ramp is cut (`cargo run --example land_grid` with a 1 m step marks the water; 4 m misses the tips of pools).

**Pictures.** [calibration](../../calibration/fen_delves/).
