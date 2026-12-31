# The Hall of the Frost-Thane (48 to 58)

[Data](../../data/dungeons/hall_of_the_frost_thane.json) · [enemies](../../data/encounters/hall_of_the_frost_thane.json) · [the older rooms and how they are built](frozen-crown.md)

**In one sentence:** frost giants and berserkers fight over an empty throne, and the king they fight for stands two halls below it at a window.

## What one sees

- **The gate.** One of each side goes at the other in the Gate of Skulls, blue-white against black. Whoever comes in sees at once who lives here and that they are not friends. The porter, a troll, sits at his fire.
- **South** are Skadi’s frost giants: the wall walk, the bears, the thralls’ way and the mead hall. **North** are Hrungnir’s berserkers: barracks, foundry and vault. Kill one of a side and the other lets you be, until you turn on it as well.
- **Giants, one at a time.** Almost every giant is alone at the lowest density, and a second one stands farther off at the next. A pair is the hardest ordinary fight.
- **Their steps are heard two rooms away.** See below.
- **The throne hall.** Two of each side meet before the empty seat. In the west arm the king’s stair goes down.
- **The Long Stare.** Six old thanes stand frozen at the window over the fjord. One more of them still breathes (two at a higher density): [a statue](statues.md) whose breath smokes. Torvald stands in front of all of them with his back to the door.

## Another way in

The Seal Hunters’ Cleft opens on the shore of the fjord, at 4907, -6189, below the window. It climbs to the hunters’ cave, and from there behind the walls to a plug of clouded ice in the north wall of the Long Stare. It leads past both sides to the king, who is no weaker for it.

## Hidden

| What | Where | What gives it away |
| --- | --- | --- |
| The thralls’ dormitory | north wall of the undercroft | muddy prints, a draught |
| The struck-out names | the bare stretch of the barracks’ long wall | clean joints, scrapes on the floor |
| The listener’s shelf, 9 m over the throne hall | east side of the Oath Table | prints, clean joints |
| The plug of ice | north wall of the Long Stare, from both sides | a draught, scrapes |

## Heavy steps (`tread`)

A family in `data/sounds.json` may have `"tread": {"set": "step/giant", "stride_m": 2.6}`. Everybody of that family is then heard walking: one sound for each `stride_m` of ground, half as long again at a run. The set’s `range_m` says how far it carries. One hears where they are, how many, and whether they come nearer. `game/src/sounds/treads.rs`. Mobs without it make no steps.
