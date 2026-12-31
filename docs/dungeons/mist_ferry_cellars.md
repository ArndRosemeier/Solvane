# The Mist Ferry Cellars

Level 13 to 16, under the bank of the Valen north of Wayfarer's Rest. Reworked on 2026-12-31 by the [principles](PRINCIPLES.md). Nobody has played it yet.

**Who lives here:** the dead who missed the last ferry wait in its cellars, each with a lantern, and when the bell rings the next two come up. **The twist:** the cellars are full of mist, and one sees their cold lights before one sees them. Count the lights and you know how many come. Warm light is a lamp of the house, cold light is somebody.

## The way

| Where | Floor | What is there |
| --- | --- | --- |
| The old slip, `cable_way` | 11.4 to -4 | the first of the queue, alone, its light far down in the dark |
| First hull, `fare_house` | -4 | the rates, the counter, a fare-taker and a passenger |
| Second hull, `hull_row` | -8 | the waiting room, home of the queue |
| Third hull, `rope_walk` | -12 | the crew's coils of rope |
| Fourth hull, `hands_hull` | -16 | hammocks, home of the last crew |
| The well, `bell_cellar` | -21, walk at -10 | the well through which every old ferry was let down. The bell hangs in it at the height of the walk. Osk is at the bottom |
| The landing, `dry_landing` | -25 | black water, the last ferry with its ramp on the bank, the Last Ferryman |

From the second hull one gets out on the walk round the well, sees the bell close by and Osk far below, and can jump: it hurts, and saves two hulls. So there are two ways to the bottom.

**The gate** to the landing opens for the bell, as it always has, but the rope now hangs three steps beside it. It was 60 m away and out of sight before.

## What is hidden

- **The sixth hull.** The family always said six boats, and a visitor counts five. In the north wall of the fare house the planks swing in (`sixth_plank`: footprints and scratches on the floor). Behind them a stair goes down to the sixth hull, with three hundred years of fares in jars, and on to the far bank of the black water. Whoever swims over from there comes up behind the ferryman, past Osk, the bell and the gate.
- From the landing one sees a light on the far bank, so a swimmer finds the same way from the other end, as a short way out.
- A stone that Osk took out of the wall of the well, a false bottom in the oilskin locker, and what the hands scratched beside their hammocks.

## Who is there

- **Waiting passenger** (`ferry_passenger`): was a ghost, which six classes cannot hurt at this level. Now a traveller with a body, a staff and a lantern (family `skeleton`). The Underways have them too.
- **Fare-taker** (`ferry_fare_taker`, trade `grave_caller`): calls whoever has fallen back into the queue, once. Break the call or begin with the fare-taker.
- **Ferry hand** (`ferry_hand`, trade `brawler`), **landing light** (`ferry_light`, a ghost: one, on the far bank, on nobody's way), Osk and the Last Ferryman as before.
- Two [crews](crews.md): `mf_queue` out of the second hull, up to the slip and (from normal density) round the well, and `mf_hands` out of the fourth, up the rope walk and (high density) to the foot of the well. When a pair of the queue turns for home the bell is heard.

## Shared parts made here

- **`mists`** in a dungeon's look file: mist that lies in one room, `{"in": "hull_row", "high_m": 3.4, "see_m": 20}`. `see_m` is how far one sees into it. Lights shine through it (`game/src/dungeon/gloom.rs`).
- **`shines`** on a creature in `data/looks/humanoids.json`: what glows on a person beside what burns in their hands, for example a lantern at the belt, with a `light` of its own. For other bodies that is `volumes` in `data/looks/creatures.json`.

## How to look at it

`WARREN_ID=mist_ferry_cellars GNOLL_VIEW=tour:slip,fares,hulls,ring,ring_down,ropes,hands,well,landing,ferry,over_water,sixth` with the `gnollcrag` calibration ([how](../TESTING.md)).
