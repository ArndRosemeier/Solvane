# Sunken Vane's Crossing

**A drowned village keeps house under the peat.** The twist: its people sit behind real doors, and a fight in the street brings them
out, one house after the other. A flood board across a door keeps that house in.

Level 18 to 22, for one player; Reeve Hollis is for a group. In Duskhollow Fen, down the stair cut into the dyke at (1236, 1520).

## The place

| Room | What it is |
| --- | --- |
| `ferry_row` | The foot of the stair, the first door and its flood board, and a silver-hunter's note that says how the street works |
| `drowned_street` | Six real houses among the buried ones. A real door has a lamp beside it; a buried house has boards over peat |
| `eel_and_anchor`, `mill_house` | The tavern with its last guests, and the mill |
| `chapel_yard` | The chapel up to its gables in black water, the sexton's house |
| `reeves_court` | The reeve before his roll, between the clerk's door and the bell-widow's |

Behind each door is one room that says who lives there: a table laid for two, a loom with rotten threads, forty eels, coffins, flour,
two hundred and seven pegs, pens nobody has used, the end of a bell rope.

Ways round: `back_lane` from the ferry to the court (an Eel-wives' gate that bites), and the eel-men's drop from the tavern to the
chapel yard.

## The neighbours

Crew `vane_street` with `neighbours` ([crews.md](crews.md#households-that-come-out-one-after-the-other-neighbours)): eight
households of one. Four are at home at every density, the eel-wife, the sawyer and the sexton from normal, the bell-widow at high.
They walk their rounds with a lantern, so one often meets them outside.

The good plan: lay the boards, then fight in the street. Or stand before a door and take them one at a time. The bad one: a long
fight in the middle of the street.

**Reeve Hollis.** Below 85 % he begins to read *The Roll* (3.5 s, every 45 s). Whoever is nearest and not shut in answers. Lay the
boards of his court first, or interrupt him.

## What is hidden

- **The cradle room** (`vane_cradle_wall`, in the midwife's dark house: light and footprints). The only warm lamp of the village, a
  cradle, and the name that is missing from the reeve's roll.
- **The eel-men's cellar** (`vane_eel_wall`, behind the tavern: a draught and scratches), with a way of its own to the chapel yard.
- **The reeve's strong room** (`vane_strong_wall`, behind his bench: a clean joint), with the silver the hunters came for.

Quests: Hester Fenn in Wayfarer's Rest, *The Blank Line* (19, the cradle and the roll) and *Everybody Present* (21, the reeve).

## How it is made

`data/encounters`, `data/dungeons` and `data/looks/dungeons` under `sunken_vanes_crossing.json`; the houses in
`game/src/dungeon/landmarks/vane.rs`, the buried fronts and the chapel in `drowned.rs`. The drowned eel-man and housewife come from
`tools/creatures/risen_neighbour.py`.

## Not played yet

Nobody has played it. Worth watching: whether one finds out what the boards are for before the first house comes out, whether the time
between two houses is enough to breathe, and whether a barred house that pounds on its door is heard.
