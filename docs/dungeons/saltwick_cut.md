# Saltwick Cut

Level 3 to 4, off the King's Causeway, 400 m east of Valenport market. Reworked on 2026-12-31 by [the principles](PRINCIPLES.md).

**Who lives here:** wreckers, in a flooded salt mine. **The twist:** the false lamp. They hang a light where nobody lives and wait
beside it in the dark, for ships and for visitors alike.

```text
 yard ── mouth ── room_0 (the loot, a lookout) ── link_0 ── room_1 (the false lamp)
                   │  └ false wall ─ bolt_hole ──────────┐        │ link_1
             hatch door                                  │        │
                haul_way ─ rope_store                    │        │
                   │         │                  spy_window│        │
                  quay (home, cook fire, boat) ─ oil_way ─┴─ room_2 (Keziah, the salt pool)
                   │ quay_basin ─ drowned_level (swim) ─ tally_shelf
```

| Piece | What it is for |
| --- | --- |
| `room_0` | One sees at once who lives here: a figurehead, an anchor, the name board of the *Prudence*. The lookout whistles for the den. |
| `room_1` | The bait: a lantern on a boat hook over a chest. The lamp-waiter (a lurker, `data/perception.json`) and a hull-breaker stand behind the pillars. |
| `quay` | The crew's home: hammocks, a cook fire, the wreck book, the strongbox. |
| `rope_store` | The side gallery the second pair comes out of, and a loop round the haul way. |
| `room_2` | Keziah Lanthorn with the stolen lens. The wonder *The Brine-Glass Skylight* is here, so the room is as it was. |

**Ways to Keziah:** past the lamp, through the den, or by the bolt hole.

**Secrets**
1. The bolt hole behind the painted salt in `room_0` (footprints, scratches). A window looks down on the quay from it, one can drop
   in, and it comes out behind Keziah. Under a long alarm the crew carries its strongbox away by it.
2. The drowned level: a rope runs from the stage into the water and along a dark gallery, where one swims under a low roof to a dry
   shelf. The tally man of 471 stayed there.
3. Small ones: a warning scratched into the wall before the passage to the lamp, a false bottom in the crate of the rope store,
   and a tripwire behind the hatch door.

**The crew** (`data/encounters/saltwick_cut.json`): two at home, one pair out at low density, two at normal, three at high.
The camps `saltwick_cut_room_0` and `saltwick_cut_guardian` kept their ids.

**Set pieces:** `game/src/dungeon/landmarks/wreckers.rs` (the bait, the lens, the stage, the ribs, the board). Concept and target
pictures: `calibration/saltwick/`.

**Fair:** all 14 classes win every ordinary fight in at least 8 of 10 (`combat-sim --dungeon saltwick_cut`, level 3).
Against Keziah alone at level 4 every class wins but the enchanter: the simulated one never beats a lone fire thrower, here or elsewhere.

The plan is written in the cave's own metres, across and along from the yard; the scripts that turned it into world coordinates
are not in the repository. Move a room by hand in the file, and what stands in it with it.
