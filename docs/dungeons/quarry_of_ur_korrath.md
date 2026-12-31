# The Quarry of Ur-Korrath (levels 18 to 24)

Slavers drive prisoners to break up the giants' last stone. **Kill a gang's drivers, and its prisoners drop their hammers and run for the way out.**

The Stoneborn cut the monoliths of the steppe here. Four benches go down round the last stone they began. Exiled orcs under Overseer Gruul have put prisoners to work on it, and a basilisk, the Long Stare, has moved into the galleries below. Reworked on 2026-12-31.

| Wing | Levels | What is there |
| --- | --- | --- |
| The Open Pit | 18 to 20 | the haul road under the eyes of the watch, the last stone, two gangs, the derricks, the giants' gate |
| The Cut Galleries | 19 to 22 | square pillars, the long saw, the tally hall with Gruul, the brand pens, three gangs |
| The Giants' Stair | 20 to 22 | the back way in; its gate is wound up from inside; Ridge-Scratch |
| The Deep Pillars | 21 to 24 | Old One-Eye, and the Grey Court with everyone the basilisk looked at |

## How it plays

- **From the rim one sees all of it:** drivers standing over people with hammers. The bench-watchers (`quarry_slinger`) are lookouts. The three posts on the road and the benches `warn` the pit gang: a whistle from up there, and the pit's pairs come up the road. Take the watcher first.
- **Two crews** ([crews](crews.md)): `qk_pit` at the gallery mouth with a round over the floor and one up to the second bench, and `qk_galleries` in the tally hall with rounds through the saw floor, the splitting hall and (at high density) the pens.
- **Five gangs of prisoners** ([captives](captives.md)), each with its guards. They run up the haul road. The nearest pair hears them and comes to look, so helping costs something, and where one waits for that pair is up to the player.
- Below the tally hall there are no orcs. Whoever is down there is alone, or stone.
- **The stair gate** has its windlass beside it, on the inside. Out this way once, and it is the short way in.

## What is hidden

| What | Where | What it gives |
| --- | --- | --- |
| The nine's way | north wall of the first gallery, bare footprints; and behind a stone in the pens' east wall | round the saw floor and the tally hall into the pens, or out of them; nine pairs of irons in a row, a bundle for the tenth |
| The masons' lodge | east wall of the splitting hall, a slab without a pick mark | a giants' bench, one finished stone at a person's height, and their gift |
| The walled drift | east wall of the deep pillars | the relief shift, a grey basilisk and the wages |
| Small ones | the tally hall (a branded stone), the crate of wedges (a false bottom), the pens (writing), the passage down to the saw (a tripwire) | |

## How it is built

- Rooms, passages and fittings: `data/dungeons/quarry_of_ur_korrath.json`; who lives there: `data/encounters/` and `data/bestiary/quarry_of_ur_korrath.json`.
- The pit is `pit` on the warren (`areas/src/dungeon/pit.rs`), see [how both majors are built](undercroft-quarry.md#how-they-are-built).
- The set pieces are in `game/src/dungeon/landmarks/quarry.rs`; the three hidden rooms and the prisoners' blocks in `quarry/kept.rs`, which draws its random numbers last, so the rest stays as it was.
- Pictures: `WARREN_ID=quarry_of_ur_korrath GNOLL_VIEW=tour:hide,lodge,drift,gang,pens` in the `gnollcrag` scene. It shows no humanoids. References: [calibration/quarry](../../calibration/quarry).
