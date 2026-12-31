# The Veil of Flame (level 60)

Smiths of fire guard the chain that holds the Veil shut. **A fight wakes their great anvils: they hum, then they ring, and the next smiths come. Whoever stands at the anvil keeps it silent.**

A forge city on black bridges over a lake of gold, far beyond the map. The ring in the dragons' gallery opens onto it once one has the Loom-Key. The gold that falls upwards is the great sight, and has stayed as it was. Reworked on 2026-12-31. How a realm is built: [SPINE](../SPINE.md#lava-volcanoes-and-the-realms-beyond-the-veil).

| Wing | What is there |
| --- | --- |
| The Toll Bridge | the ring and Ysmere, two forge-hands at the bucket station, the first anvil, the cooling stage, the toll-warden's round, Orrun at his scales |
| The Street of Hammers | the square with the second anvil, the mould house, the quench house, the street watch, Kharn Four-Hammers and the third anvil |
| The Rising Falls | the falls landing, the terrace of cold candles where nobody fights, the foot of the chain, Aurkath |

## How it plays

- **Ones and pairs.** Two hands make an ordinary fight. Golems, wardens and whelps stand alone; at high density each has one more.
- **The first anvil teaches it.** It stands beside the two hands of the bucket station. Let it ring, and one more pair of hands comes up from the cooling stage.
- **In the square** three groups would come, one with each stroke: the street watch, the mould house, the quench house. Fight with your back to the anvil and nobody does.
- **In the hall** Kharn's two strikers work at the outer hammers. Take them first, or fight Kharn at the anvil, or be ready for them.
- An anvil can be broken like any nest. It is tougher than a bell, and cold helps.

## What is hidden

| What | Where | What it gives |
| --- | --- | --- |
| The cloakroom | behind the ring: one comes out of it with one's back to the way | twelve pegs, eleven cloaks. The empty peg is Ysmere's, who stands outside and has hers on |
| The king's room | a dusted stone in the west wall of the quench house, and a stair round it down | a throne that is polished every day for a king nobody ever had, the hand who polishes it, and his wages |
| The casters' way | a warm stone between the moulds of the mould house | past the street watch into the hall, right beside its anvil |
| Small ones | the mould house (a stone), the supper on the terrace of cold candles (a false bottom), the cloakroom and the king's room (writing) | |

## How it is built

- Rooms, passages and finds: `data/dungeons/veil_of_flame.json` (the hidden ones under `fixed`); who lives there: `data/encounters/` and `data/bestiary/veil_of_flame.json`.
- Great anvils: a nest of the source `great_anvil` ([nests](nests.md#a-great-anvil)).
- What stands under the roofs: `game/src/dungeon/landmarks/veil/hidden.rs`, and props in `data/looks/dungeons/veil_of_flame.json`.
- A roofed way does not show in the land's height, so the city's houses are kept off the three hidden ones by name (`veil/city.rs`, `raise`).
- Pictures: `WARREN_ID=veil_of_flame GNOLL_VIEW=tour:cloaks,king,moulds,bells,quench,casters,hall_anvil,square_anvil,bucket_anvil` in the `gnollcrag` scene. Concepts: [calibration/veil_of_flame](../../calibration/veil_of_flame/concept).
