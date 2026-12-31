# The Ash-Censer Reliquary

**Twelve wardens promised to keep an abbey's dead dry until somebody came for them. Nobody came.** For characters of level 20 to 24, in the Ashen Marches, 740 m south and 70 m west of Ashbury. Its twist: [censers](censers.md). The dead near a burning one are stronger and get up once more. A censer can be knocked over.

Reworked on 31 December 2026 by [the principles](PRINCIPLES.md); it was a generated delve before. Shape, doors and finds: `data/dungeons/ash_censer_reliquary.json`. People: `data/encounters/ash_censer_reliquary.json`, `data/bestiary/ash_censer_reliquary.json`. Look: `data/looks/dungeons/ash_censer_reliquary.json` and `game/src/dungeon/landmarks/censer_house.rs`. Reference pictures: `calibration/ash_censer_reliquary`.

## The way through

| Room | What is there |
| --- | --- |
| The porch (`porch`) | One of the kept dead in the smoke of one censer, and the house rules on a board. The lesson. |
| The coat hall (`coat_hall`) | Shelves of the dead, twelve coats on their pegs. A warden and one of the dead go round by the first censer, two of the dead stand by the second. |
| The ash kitchen (`ash_kitchen`) | Where the ash is burnt. A kindler, who throws fire and has the key to the nave on their belt, with one of the dead. |
| The wardens' cells (`warden_cells`) | Two wardens and no censer: a plain fight. |
| The long table (`refectory`) | Laid for twelve. A warden and a kindler. |
| The quenching pool (`quench`) | Aside: two of the dead by the water, and the linen store with a chest behind them. No way needs it. |
| The Pale Astrolabe Nave (`room_6`) | Behind the locked door: two bearers, then the Reliquary Warden between four censers under a painted sky. |

Hall, kitchen, cells and table make a loop. From the nave the bearers' way leads up to the porch; its door has a bar on the inside, so it is the short way out, and the short way back.

**The Reliquary Warden** (level 23) swings his great censer (step out of it), breathes out poison when he is hurt (leave the ring), and while he stands in smoke he breathes in and is whole again. Tip the censers, draw him out, or break the cast.

## What is hidden

| What | Where | What gives it away |
| --- | --- | --- |
| The sweep's hole, and a crawl past half of the coat hall that comes out behind the long table | behind the thirteenth peg | prints, a draught, a peg without a coat |
| The same from the other end | the west wall by the long table | scratches, a clean joint |
| The founders' room: twelve seats and the order book | behind the painted wall of the nave | a clean joint, light through it |
| A second bottom in the founders' coffer, a loose stone in the cells, soot on the bearers' way | | [secrets](secrets.md) |

The order book leads to the abbey: every spring somebody still orders frankincense for the crypt, under the seal of an abbey that has been shut since 571. Tessa Wynne in Ashbury asks for it once the Warden is dead (`who_pays_for_the_smoke`).

## Changed on purpose

- Gargoyles, wraiths and banshees are gone. Everybody here belongs to the order or lies on its shelves.
- The Warden is no longer a ghost but one of the kept.
- The mouth is where it was, and the finds of the old chests keep their ids, so nobody finds them twice.
