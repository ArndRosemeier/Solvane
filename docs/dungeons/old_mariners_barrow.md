# Old Mariner's Barrow

Levels 6 to 9, on the Suncoast Downs, 1.6 km east and 1.27 km south of Millwright's Crossing. **Sea captains lie buried here with their crews. When a captain pipes, his crew gets up. When he falls, they fall with him.**

```text
   mouth → LANDING ═══ grille (lever on the deck) ═══ THE LONGSHIP
              │                                            │ stair
        THE FIRST BOAT ── keel watch ──────── stern ─── BOSUN HALDRICK
              │                              ╱    ┊            ┊
              └────────── dry shelf ────────╱     └┄┄ crawl ┄┄┄┘
                            ┊    └─ tide chapel ┄┄ robbers' hoard
                          cat's berth
   ┄┄ behind a wall that gives way
```

- **Who lies here.** A drowned mate with one hand (6), where everybody sees the rule. Then a choice: a captain (7) in the lower passage, or Captain Teague of the *Patience* (7, veteran) on the dry shelf. Another captain (8) in the stern. Bosun Haldrick (9) before the stair with two of his boat's crew. In the chapel a grave-wisp, at night only.
- **The rule** ([how it works](nests.md#a-captain-and-his-crew)): one of the crew is up at a time, gets up once more, and falls with the captain. The board over the way in says so. Density changes how many lie beside a captain (1, 2 or 3).
- **What nobody shows you.** A cat's prints end at the wall of the dry shelf. Behind it lies the ship's cat, and nobody disturbs it: there is nothing to take there. In the stern a wall has scraped the floor: the robbers' crawl comes out behind Haldrick, beside the bones of his crew. In the chapel light falls through a joint: what the robbers could not carry.
- **Kept:** the camps' ids, the grille with its lever, the sounding lead on the deck, the ferryman's token, the quest *A Whistle of Bone*.
- **Built by** `game/src/dungeon/landmarks/mariner.rs` (`entrance_style: mariner`): every captain's room is a lens with a lancet roof, and his ship is laid against the walls it really has. Concept in [`calibration/old_mariners_barrow`](../../calibration/old_mariners_barrow/concept/README.md).
