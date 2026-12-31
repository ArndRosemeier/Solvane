# The Sheared Spire

A Concord Way-Spire cut through on the night the Moon broke, for levels 38 to 44. The stump stands on the headland at (-1150, 1900), 84 m across and 83 m high. The half that fell lies on its side south of it, and its torn end at (-1116, 2059) is the way in.

**What a player grasps in the first room.** The tower is cut in half, and nobody who works in it has noticed. Marble porters carry the fallen half home, block by block: walk behind one and it shows the way. Perrin Vole sits inside the torn end, observes for the Scholars, and pays.

| Part | Levels | Rooms | Boss |
| --- | --- | --- | --- |
| The fallen half, y 26 | 38–40 | Lantern, library and observatory, all on their side; the Third Man's camp under them | The Third Man, 40 (off the main way) |
| The Keepers' Rounds, y 26 and 32 | 39–41 | Foundation hall, lamp room, scriptorium, chapter house, bell loft | Keeper-Prime Ostra, 41 |
| The Unmoored Rooms, y 48 | 41–43 | Wind gate, refectory with its tables on the ceiling, hanging orrery, core workshop | |
| The Cut, y 64 | 43–44 | Half a tower's top, open to the storm | The Unmoored Core, 44 |

## The danger of the place: the beat of the stones

Lumps of the upper rounds circle the light on a steady beat ([how](steam.md#circling-stones)). It is taught in three steps.

1. **Lower ledge, y 32.** Two stones fly far out over the drop and touch nobody. One looks and counts.
2. **Upper ledge, y 48.** One comes by every six seconds, over the edge of the ledge. The railing is torn to stumps where they pass. Whoever is struck is thrown off, and lands in the pool at the bottom. The strip along the wall is safe. A notice at the door says so.
3. **The Cut, y 64.** Three stones circle the mouth of the shaft while one fights the Core, and they strike its helpers as well.

## Who lives here

- **Porters**: two pairs carry blocks from the fallen lantern to the stack in the foundation hall, for ever.
- **The Forty-One** (Keeper's echoes): one walks the lower round with the lamps (two on high density), one goes to the bells. They stop whoever they meet.
- **Gargoyles** sit as [statues](statues.md) in the observatory, among four that are really dead: those are worn and weathered, the living have clean edges.
- **Unmoored shades** stand on the ceiling of the refectory, at the tables ([how](hangs.md#standing-on-the-ceiling)), and drop.

## Secrets

| What | Where | Told by |
| --- | --- | --- |
| The lamp-lighters' back stair, from the lower to the upper ledge | A lamp panel on the lower ledge of the shaft, south-east side | Light and draught at the panel, the rota in the lamp-lighters' room |
| The Third Man's drift, from his camp to the drain stair | Stacked blocks at the west wall of his camp | Footprints, Perrin ("his blocks keep getting fewer") |
| The walled cell | Newer masonry in the west wall of the chapter house | A clean joint |
| The chart room | A star on the wall of the last climb, west side | Draught, Perrin's quest |
| A false bottom | The card index of the library | |

The light shaft runs through the middle of all of it. A fall from any balcony ends in the pool: the overflow leads to the cistern, where a wheel opens the drain gate back to the foundation hall. That is the short way out from the top.

## Quests

From Perrin Vole: *The Third Attempt* (40) and *Forty-One Voted No* (41: the chapter roll and the chart of lights). From Ilse Quill at Scholars' Cliff Camp, topic "spire": *Stop the Heart* (44).

**The tower outside.** The rock is raised by the dungeon (`raises`, `RaiseForm::Round` and `RaiseForm::Fallen`), and its masonry is the monument `sheared_spire` (`Shape::Shell` in `areas/src/monuments.rs`, `game/src/monuments/shell.rs`), seen from the whole coast. Both hold the same numbers: `a_shell_fits_the_rock_a_dungeon_raises`.

| What | Where |
| --- | --- |
| Rooms, doors, stones, secrets, caches | `data/dungeons/the_sheared_spire.json` |
| Light, props, castings | `data/looks/dungeons/the_sheared_spire.json`, `game/src/dungeon/landmarks/spire.rs`, `spire/carried.rs` |
| Monsters and drops | `data/bestiary/<place>.json`, `data/encounters/<place>.json`, `data/loot.json` |
| Props, the Core | `game/assets/props/spire/`, AssetGenerator `tools/props/spire.py` |
| The porter's body | AssetGenerator `creature_marble_porter` |
| Storm | the spot `sheared_spire` in `data/world/veridia/weather.json` |
| Wonders | The Way-Light, The Cut |
| Pictures | [calibration](../../calibration/sheared_spire/) |
