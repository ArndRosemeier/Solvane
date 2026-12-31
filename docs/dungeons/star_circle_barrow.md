# Star-Circle Barrow (level 28 to 32)

Under the druids' ring at the edge of the Ashen Marches. A ring of great stones goes round a wound in the earth, and Ansgar Hollow-Heart, a tree that can walk, holds it shut.

- **Who is here:** the old singers, dead who walk the ring two by two, and wardens that the rot has taken. Only magic weapons, spells and pets hurt the dead.
- **What a new player learns first:** the first room has one dead singer in it and a low bright passage straight ahead. At its end is a window: the heart lies below, and in it the one you came for. The ring goes left and right.
- **The danger:** the rot. On the black side it creeps out of knots in the floor while somebody is near ([creeping_rot.md](creeping_rot.md)). It hurts whoever stands in it and mends the wardens. Burn or cut the knot, and it draws back.
- **Another way to win:** the knots in the heart can be shot from the sun window and from the tenth's window before Ansgar is woken. With three of them standing the fight gets smaller and smaller ground.

## The way through

1. The **threshold**. Straight on: the **sun window**, 6 m over the heart. One can jump, and then there is no way back up.
2. East, where the sap still runs: the **nine beds** with their linen thrown back, and the **bone cell**.
3. The **song cell** in the north, home of the singers. A pair is out on the ring at every hour, a second one the other way round at a higher density. Wait in a cell until they have passed.
4. West, the **black side**: the ring goes on through the **rot cell** and the **sour cell** back to the threshold. Trees stand along the walls, and some of them are not dead ([statues.md](statues.md)).
5. From the song cell down into the **heart**. The stone door in its west wall opens from this side and leads out over the black side.

## Hidden

| What | Where | What gives it away |
| --- | --- | --- |
| The tenth bed, with its sleeper, and a second window over the heart | the ring between bone cell and song cell | the only stone without a spiral, a clean joint, a draught |
| The druids' last clean sap | behind the song cell | honey light through a slit, scratches |
| The badger's den, a way in to the black side past the singers | the entrance ramp, on the west | paw prints that go into the wall, a draught |
| What the fourth singer hid | a loose stone among the nine beds | pale mortar |
| A second bottom in the bone cell's coffer | | a finger hole |

## In the files

`data/dungeons/star_circle_barrow.json`, `data/encounters/star_circle_barrow.json` (the crew `barrow_song`, the knots under `nests`), `data/bestiary/star_circle_barrow.json`, `data/looks/dungeons/star_circle_barrow.json`. The stones, the basin: `game/src/dungeon/landmarks/graves.rs`; the ring, the beds, the dead trees, the window and the den: `landmarks/star_barrow.rs`. [Concept views](../../calibration/star_circle_barrow/concept/README.md).
