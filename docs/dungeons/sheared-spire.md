# The Sheared Spire

A Concord Way-Spire cut through on the night the Moon broke, for levels 38 to 44 ([#905](https://github.com/ArndRosemeier/Solvane/issues/905); first sketched in the [proposals](missing-dungeons-ideas-claude-opus-5.5.md)). The stump stands on the headland at (-1150, 1900), 84 m across and 83 m high. The half that fell lies on its side south of it, and its torn end at (-1116, 2059) is the way in.

| Part | Levels | Rooms | Boss |
| --- | --- | --- | --- |
| The fallen half, y 26 | 38–40 | Lantern, library and observatory, all on their side; the third man's camp under them | The Third Man, 40 (off the main way) |
| The Keepers' Round, y 26 and 32 | 39–41 | Foundation hall, lamp room, scriptorium, chapter house, bell loft | Keeper-Prime Ostra, 41 |
| The Unmoored Round, y 48 | 41–43 | Wind gate, refectory with its tables on the ceiling, hanging orrery, core workshop | |
| The Cut, y 64 | 43–44 | Half a tower's top, open to the storm | The Unmoored Core, 44 |

The light shaft runs through the middle of all of it. Balconies on both rounds look into it, and a fall from any of them ends in the pool: the overflow leads to the cistern, a stepped basin under the same water, where a wheel opens the drain gate back to the foundation hall. That is the short way out from the top.

**What makes it look like nowhere else.** Built floors round a shaft instead of caves on a string. The fallen storeys have their floors for end walls, a stair winding along under the roof and windows underfoot. Materials: `keepers_spire` (pale marble, blue star-chart floor) and `fallen_spire` (the same tower, broken and stained).

**The tower outside.** The rock is raised by the dungeon (`raises`, `RaiseForm::Round` and `RaiseForm::Fallen`), and its masonry is the monument `sheared_spire` (`Shape::Shell` in `areas/src/monuments.rs`, `game/src/monuments/shell.rs`), seen from the whole coast. Both hold the same numbers: `a_shell_fits_the_rock_a_dungeon_raises`.

| What | Where |
| --- | --- |
| Rooms, doors, caches | `data/dungeons/the_sheared_spire.json` |
| Light, props, castings | `data/looks/dungeons/the_sheared_spire.json`, `game/src/dungeon/landmarks/spire.rs` |
| Monsters and drops | `data/bestiary/<place>.json`, `data/encounters/<place>.json`, `data/loot.json` |
| Props, the Core | `game/assets/props/spire/`, AssetGenerator `tools/props/spire.py` |
| Storm | the spot `sheared_spire` in `data/world/veridia/weather.json` |
| Wonders | The Way-Light, The Cut |
| Pictures | [calibration](../../calibration/sheared_spire/) |
