# Barrow-Hill

**Two households of the dead lie in one hill, each round its own lord.** For characters of level 6 to 9, 890 m west of Brambleford. Its twist: the lids. The dead lie in log boats, and whoever hurries past one, or fights beside it, hears knocking. Three seconds later the lid slides off and somebody gets out. Whoever sneaks lets them sleep, and a lid that is broken first stays shut for good.

Reworked on 31 December 2026 by [the principles](PRINCIPLES.md). Shape, doors and finds: `data/dungeons/barrow_hill.json`. The dead and the boats: `data/encounters/barrow_hill.json`, `data/bestiary/barrow_hill.json`. Look: `data/looks/dungeons/barrow_hill.json` and `game/src/dungeon/landmarks/barrow_hill.rs`. Pictures: `calibration/barrow_hill/`.

## The way through

| Room | What is there |
| --- | --- |
| The log road (`kerb_way`) | One barrow sleeper, alone. |
| The offering house | One more, and to the right of the door the first log boat. The lesson costs little. From here two ways lead on. |
| The long house | Ulwen's people: a pair in the middle, one at the far end, boats along both walls. |
| The wagon road (`offering_house_to_cart_house`) | Two barrow drovers walk it. They swing hard and slowly. |
| The cart house | The Seated Wife beside her wagon, and a drover. |
| The yoke house | Where the drovers lie: yokes, a manger, the horns of four oxen. |
| The bog eye | A pair that fetches water, and a barrow light over the pool that stays there. No way needs it fought. |
| The root hall, under the oak | Both ways meet. A lamp-bearer and a sleeper go round. The lamp-bearer casts hexes: break the cast, or look away. |
| The chief's house | A door tied up with withies, Ulwen's two sons behind it, Ulwen at the end. Boats lie at the walls near the door, none near the high seat. |

## What is hidden

| What | Where | What gives it away |
| --- | --- | --- |
| The tally house, where the list is kept, and a short way between the two households | the south wall of the long house | scratches, a draught, no wattle there |
| The same from the other end | the north wall of the cart house | prints, light in the joint |
| The guest house, laid for the halflings who gave the hill away and never came in | the south wall of the chief's house | a clean joint, a draught |
| The robber's hole, a back way in with a pin of its own once found | the north side of the hill, 110 m west of the road | one sees it from the hill |
| Dob's camp and his wire | inside that hole | the wire and its tins |
| Small finds | soot between the offering house and the long house, a stone in the yoke house, the crate under the wagon seat | [secrets](secrets.md) |

The robber has a name now, Dob, and three pieces of advice. Two of them are how the boats work.

## The boats

A log boat is a [nest](nests.md) of the kind `barrow_boat`. Only its lid is a creature (`tools/creatures/barrow_lid.py`). The hull is a set piece, so an open boat stays, and at a low density some stand open and empty. Whoever moves a boat changes its place in the encounters file and in `BOATS` in `barrow_hill.rs`. `every_lid_lies_on_its_boat` fails if only one of the two was changed. `free_feet` keeps the set pieces off all of them.

Low density: six boats. Normal: nine to ten. High: twelve. One comes out of each, of the level of the room.

## Changed on purpose

- The two barrow lights under the oak are gone. Before level 15 few weapons hurt a `spectral` enemy, and they stood on the only way to the end.
- The offering house has one sleeper instead of two. The boat brings the second.
- The bog skeletons of the surface pocket camp north-east of it now, because the robber's hole opens where they sat.
