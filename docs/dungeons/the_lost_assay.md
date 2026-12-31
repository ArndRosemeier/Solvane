# The Lost Assay

Level 6 to 7, on Assay Lane east of Cinderwick (Concord Rise east, then Assay Lane; keep east when the lane bends south). Reworked on 2026-12-31 by [the principles](PRINCIPLES.md).

**Who lives here:** the buried shift of a silver mine that never held silver. They still carry their stone to the scales to be weighed.
**The twist:** loose earth with a hand in it. Somebody lies there, and gets up when one comes near, or when the knocker knocks.

```text
 yard ── mouth ── room_0 (tag board) ── haul_road ── upper_bench ┐ 18.6 m
          customs_desk ┘ │  └ store_way ─ room_1 (powder) ─ ladder_way ─ middle_bench ┤ 14.4 m ── scale_way ── room_4 (the queue)
          (false wall)   └ fall_way ─ room_2 (the fall) ─ fallen_drift ───────────────│──────────────────────┘   │ queue_door
                                        └ false wall ─ refuge ─ false wall ───────────│──────────────────── room_5 (weigh-house)
                                                                     room_3 (pool) ───┘ 10 m ── wet_drift ───────┘
```

| Piece | What it is for |
| --- | --- |
| `room_0` | The board says it all: sixty tags under *In the hill*, none under *Home*. One hewer looks for his. The first loose earth lies on the way to the store. |
| `room_1` | The powder and candle store: a quiet way round to the middle bench. |
| `room_2` | Where the hill came down. The knocker raises whoever falls beside him, so he goes first. |
| `upper_bench`, `middle_bench`, `room_3` | The great stope: three benches one below the other, each a 4 m drop, open to each other. From the first one sees the pool, the wonder *The Counterfeit Sky* and the lamps of the haulers. |
| `room_4` | Home of the crew: nine baskets wait for the scales. |
| `room_5` | The weigh-house: the scales, the furnace, the drawers, and Weigh-Master Hask. |

**Ways to Hask:** with the haulers through the queue, by the wet drift from the pool, or through the refuge behind his back.

**Secrets**
1. The refuge behind the fall (a draught, scratches): nineteen lamps in a row and what the nineteen put together. A last wall one push
   thick opens behind the scales, so one meets Hask without the crew.
2. The customs desk behind painted planks in the tag hall (boots that walk into a wall): somebody living forges the seal of the dead
   here. That is the thumbprint of the quest *The Cold Seal*. The chest has a false bottom.
3. Small ones: a warning in the haul road, a stone in the store that comes out.

**Enemies** (`data/encounters/the_lost_assay.json`, `data/bestiary/the_lost_assay.json`): buried hewers (plain), basket-haulers
(`brawler`), one knocker (`grave_caller`), Hask (always there; step aside when he lifts the weight, break the verdict).
The crew walks with its baskets: one pair at a low density, two at a normal one, three at a high one. Loose earth: two, five, seven.
One loose wall in the fallen drift. No fight has more than three.

**Its people** are the risen skeleton with a pick, a cap and a basket (`tools/creatures/risen_miner.py`); the earth is
`tools/creatures/loose_earth.py`, a thing of the kind `gets_up` ([nests](nests.md)) that any place may use.

**Set pieces:** `game/src/dungeon/landmarks/false_silver.rs`. Rock: the set `false_silver`. Concept pictures: `calibration/lost_assay/concept/`.

**Fair:** all 14 classes win every ordinary fight in at least 8 of 10 (`combat-sim --dungeon the_lost_assay`, level 6).

Lady Morren, who used to sit here too, lives in Bellkeeper's Rest alone now.
