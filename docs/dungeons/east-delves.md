# The Pyre-Field Catacombs, the Star-Circle Barrow and Mirelle's Flooded Dig

Three small places ([#923](https://github.com/ArndRosemeier/Solvane/issues/923); first sketched in the [proposals](missing-dungeons-ideas-claude-opus-5.5.md)). Each takes 10 to 20 minutes, has one key, one short way out and one thing worth going for.

| | Pyre-Field Catacombs | Star-Circle Barrow | Mirelle's Flooded Dig |
| --- | --- | --- | --- |
| Levels | 26–30 | 28–32 | 42–46 |
| Where | Under the burned chapel; (3000, 1560) | Under the druids' ring; (3850, 680) | Behind the sea wall; (-1700, 1548) |
| Rooms | Lych hall, shelf gallery, lamp chapel, washing room, burned nave, sexton's cell | Made anew, see [its own page](star_circle_barrow.md) | Long trench under the sky, finds shed, fallen hall, breach, sea gate |
| Who lives there | Soot hounds, shelf sleepers, a Birchbury hulk | Hill-keepers in pairs, rotted wardens, knots of rot | Hired diggers, drowned scholars |
| Boss | Sexton Grieve, 30 | Ansgar Hollow-Heart, 32 | Foreman Two Hundred and Eleven, 46 |
| Short way out | Lift the sexton's bar: the soot gate opens to the lych hall | Push the stones back from the heart: the stone door opens to the black side | Let off the pump brake: the pump gate opens to the trench |
| Wonder | The Fallen Floor: ash falling through a burned roof | The Heart of the Circle: sap and rot fighting over the stones | The Sea Gate: a mosaic of a white city standing in the flood |
| Stone | `pyre_crypt`: scorched plaster over small tiles, dry | `star_barrow`: megaliths and drystone over chalk | `flooded_dig`: striped clay, sand and shell |
| Rooms and ways | Crosses with pointed roofs, barrel vaults | Octagons with stepped roofs, square ways | Boxes, shored trenches |

**The Pyre-Field Catacombs were reworked on 2026-12-31**: rooms, enemies and secrets are in [pyre_field_catacombs.md](pyre_field_catacombs.md); this page keeps how the first rooms were built.

**Mirelle's Flooded Dig was reworked on 2026-12-31**: see [mirelles_flooded_dig.md](mirelles_flooded_dig.md).

**Files.** `data/dungeons/<id>.json` and `data/looks/dungeons/<id>.json`; set pieces in `game/src/dungeon/landmarks/graves.rs` (forms `loculi`, `burnt_floor`, `lamp_bearers`, `standing_stones`, `sap_basin`, `shoring`, `toppled_columns`, `sea_gate_mosaic`). Sexton Grieve is a person: `data/looks/humanoids.json`. The mosaic is one picture, `calibration/assets/textures/concord_mosaic`, laid once over the wall and never repeated.

**Pictures.** [calibration](../../calibration/east_delves/).
