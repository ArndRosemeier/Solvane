# The Caravan Pool Grotto

Level 17 to 21, under the mesa of the Nomad Caravan Oasis on the Bloodsteppe: the cleft on its north foot at (3988, -65). Reworked on
2026-12-31 by [the principles](PRINCIPLES.md).

**Who lives here:** Blood-Fang orcs who sell the only water for miles, and their lionesses.
**The danger:** the lionesses hunt in pairs. Their keeper blows a horn when he is attacked, and then they all come. Stop the horn.
**The neutral one:** Saffa Cupkeeper sold water here before the raiders came. She sells to them too, and to you. Nobody fights in her corner.

```text
 oasis_cleft ── camel_gate ─┬─ waterskin_store     raiders_camp ─┬─ (camp_cleft to the gate)
                            │      ┊ secret: culvert             ├─ east_seep ───────── blue_spring ── painted_shrine
                            └──────┊──────────────┘              │     ┊ secret: dry_basin   │  │        (Saffa)
                                   └┈ diggers_rest ┈┈┈┈┈┈┈┈┈┈┈┈┈┈│┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┈┘  │
                                                                 │        keepers_hollow ──────┤
                                                                 │             │ lion_hole     │ lion_cleft
                                                                 └─ gate ── dry_spring ── pride_den ┈ secret: silver_hole
```

**Two ways to the den:** the lions' cleft from the spring, or through the keeper's hollow and the dry spring to its back door.
The gate at the top of the dry spring unhooks from behind and is the short way out.

**Secrets**
1. The culvert from the waterskin store to the spring (a joint too clean, a draught; from the other side scratches): Concord masonry, and the
   room where the diggers of 594 AS sat for two summers. It passes the raiders' camp and the seep.
2. The dry basin off the east seep (footprints that end at a wall): where the water stood until 290 AS. Somebody drinks there who has nothing to drink.
3. The silver hole off the den (paws, scratches): a year of silver at one a cup.
4. Small ones: what the diggers wrote on their wall, a raider's own water money behind a loose stone.

**Enemies** (`data/encounters/caravan_pool_grotto.json`, `data/bestiary/caravan_pool_grotto.json`): two [crews](crews.md). `grotto_sellers`
walk between the camp, the clefts and the spring, and carry their waterskins down to the den when they lose. `grotto_pride` are
lionesses in pairs round a keeper with a horn (trade `horn_blower`). New: the water toller (`shield_bearer`) and the lion keeper.
Urgha Seventh-Cup, 21, sits alone in the den. Density adds pairs, never a bigger one.

**Quests** from Vek Six-Cups at the gate of Grom-Vash: `one_silver_a_cup` (the price board, five raiders), then `somebody_from_outside` (Urgha).

**Set pieces:** `game/src/dungeon/landmarks/water_sellers.rs`, and for the flowstone, the spring and the awnings `lairs.rs`.
References: `calibration/red_steppe_delves/`.
