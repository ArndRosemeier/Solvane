# The Blind Mint

Level 5 to 7, north of the road east of Solkara. **Goblins strike false coin in a cave without a lamp.** Their furnace breathes: every ten seconds its light swells and dies again, and shows you who stands before it.

```text
  mouth → landing (room_0) ─── wire ─── blank store ┄┄ bolt hole ┄┄ good coin ┄┄┄┐
             │                              │                                    ┊
             │                              └──── PRESS HALL (room_2) ── pit boss's post ── door ── counting floor (room_3)
             │                                       │
           their beds (room_1) ──────────────────────┘
             ┊
             └┄┄ engraver's cell                                    ┄┄ behind a wall that gives way
```

- **Who lives here.** Press hands (brawlers), ladle hands (firebrands, whose ladle glows wherever they go) and soot-faces (cutpurses blacked with soot, who are not noticed beyond 8 m while they stand still). One crew with its beds in room_1: a pair carries trays to the hall, from normal density a pair looks at the mouth, at high density a pair walks to the store. The pit boss and Keel Nine-Nails keep the door. Obol counts behind it.
- **The furnace** is the wonder *The Last Stamp*: `mint_furnace` in `data/wonders.json`, a `thermal_vent` with a `light` of its own (`strength` and `reach_m` with the breath held and at the full, `shadows`). Any vent can have one.
- **What nobody shows you.** The end shelf of the blank store turns on a pin: Obol's way out, by his good coin, comes up behind his chair. The wall beside the beds is newer than the rest: the engraver sits behind it in what he wrote. A stone by the beds is loose. A wire with tins hangs in the way to the store.
- **Kept:** the camps' ids, the wonder, the quest *The Blind Stamp* (it asks for Obol now, not for the pit boss).
- **Built by** `game/src/dungeon/landmarks/mint.rs` (`entrance_style: mint`); concept and pictures in [`calibration/the_blind_mint`](../../calibration/the_blind_mint/README.md).
