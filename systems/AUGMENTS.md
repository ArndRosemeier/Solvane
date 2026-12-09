# Ability augments

Arnd, 2026-12-10. Design page: https://claude.ai/artifact/4T959zcVS27KaDgi6soTYW. **The numbers live in `data/augments.json`; the rules in `rules/src/augments.rs`.**

- **Points:** every level from 2 to 60 at which the class learns no ability and opens no mastery tier gives one augment point (40 to 47 by level 60, `Rules::augment_points`). Points can be banked.
- **Augment:** a point puts one catalogue entry onto an ability the character has. Its `effects` run right after the ability's own, through the same seam (`Sheet::augments`, `Fight::finish`).
- **Fit:** `any`, `enemy` (aimed at a foe), `damage` (deals direct damage), `heal` (heals or heals over time), `self` (aimed at the user). Switches (songs, forms), summons and portals take no augments. Each class may use only the augments in its `pools` entry, and every pool has neutral ones.
- **Price:** `cast_s` seconds added to the cast (an instant becomes a cast) and `cost_pct` added to every cost the ability has. Neutral augments have no price and little effect, so an instant can stay instant.
- **Strength:** amounts (damage, healing, shields, pool returns) × the ability's weight, `(cast + cooldown / 4) / 2` held to 0.5..2: a 3 s strike carries half, a long nuke twice. Percentages (slows, debuffs, haste) follow only the rank. Amounts with weapon or spell parts grow with the character.
- **Ranks:** the same augment again on the same ability: magnitude × 1.5, ×2... (`rank.magnitude_step`), price × 2, ×3 (`price_step`). No cap; the price is the limit.
- **`power`:** in a pool return, the class's first pool (mana, endurance, Ki...).
- **Respec:** out of combat, no silver: `refund_s` per ability to take its augments off, `apply_s` to put a set on (10 s each).
- **Simulator:** `combat-sim --augment ABILITY=AUG[,AUG]` (repeatable).
- **Tests:** `rules/tests/augments.rs` (points, prices, ranks, `power`, refusals); the slow `no_augment_is_a_must_pick` holds every rank-1 augment on every ability at Lv 30 against +2 under a 30% gain in time per kill (`cargo test -p solvane_rules --test augments -- --ignored`, about a minute).

Not yet: the augment screen, the save field and respec in the game (step 3), augments on named mobs (step 4), hard crowd control as an augment.
