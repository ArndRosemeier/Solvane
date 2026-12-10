# Ability augments

Arnd, 2026-12-10. Design page: https://claude.ai/artifact/4T959zcVS27KaDgi6soTYW. **The numbers live in `data/augments.json`; the rules in `rules/src/augments.rs`.**

- **Points:** every level from 2 to 60 at which the class learns no ability and opens no mastery tier gives one augment point (40 to 47 by level 60, `Rules::augment_points`). Points can be banked.
- **Augment:** a point puts one catalogue entry onto an ability the character has. Its `effects` run right after the ability's own, through the same seam (`Sheet::augments`, `Fight::finish`).
- **Fit:** `any`, `enemy` (aimed at a foe), `damage` (deals direct damage), `heal` (heals or heals over time), `self` (aimed at the user), `toggle` (on/off powers: songs, forms). Summons take the `any` and `self` ones. Only portals take none. Each class may use only the augments in its `pools` entry, and every pool has neutral ones. A test (`every_ability_takes_augments`) holds every ability to at least three, one of them free.
- **Toggle augments** (0.193, Arnd: "for 3 of my 6 abilities there is no augment"): they change what the power holds while it is on, never a second effect on use, so switching off stays free. `amplify` makes its stats, pulses and what it gives allies stronger (not a drain like Lich Form's); stat mods join its own status; the price adds to the start cost and the upkeep. Harmonious and Bracing are free; Resonant, Emboldening and Swift Measure are priced.
- **Price:** `cast_s` seconds added to the cast (an instant becomes a cast) and `cost_pct` added to every cost the ability has. Neutral augments have no price and little effect, so an instant can stay instant.
- **Strength:** amounts (damage, healing, shields, pool returns) × the ability's weight, `(cast + cooldown / 4) / 2` held to 0.5..2: a 3 s strike carries half, a long nuke twice. Percentages (slows, debuffs, haste) follow only the rank. Amounts with weapon or spell parts grow with the character.
- **Ranks:** the same augment again on the same ability: magnitude × 1.5, ×2... (`rank.magnitude_step`), price × 2, ×3 (`price_step`). No cap; the price is the limit.
- **`power`:** in a pool return, the class's first pool (mana, endurance, Ki...).
- **Respec:** out of combat, no silver: `refund_s` per ability to take its augments off, `apply_s` to put a set on (10 s each).
- **Simulator:** `combat-sim --augment ABILITY=AUG[,AUG]` (repeatable).
- **Tests:** `rules/tests/augments.rs` (points, prices, ranks, `power`, refusals); the slow `no_augment_is_a_must_pick` holds every rank-1 augment on every ability at Lv 30 against +2 under a 30% gain in time per kill (`cargo test -p solvane_rules --test augments -- --ignored`, about a minute).

## In the game (0.188)

- **Save:** `CharacterSave::augments` and `Kit::augments` (ability → augment ids, a repeat is a rank). `sheet_for` applies them, so a sheet that does not add up (too many points, an augment outside the pool) is refused, never trimmed.
- **The augment screen (K):** `game/src/augment_ui.rs`, after the concept in project files `augments/concept/a_orbit.webp` (0.189). A painted backdrop; the abilities as big medallions in a column that scrolls; the chosen ability large in the middle of a brass orrery, its augments as gems riding the ring (click one to take it off); below, every augment that fits as a gem with its price, the free ones in silver moonstone; a card on the right only for the augment under the pointer (what it does, its price, cast and cost now and with or without it). "Apply" opens the old-and-new panel; "Confirm" sends `Intent::Augment`. Emblems: `game/ui/icons/augments/` from `tools/icons/make_augment_emblems.py`.
- **The change:** `game/src/host_augments.rs`. Refused in a fight, dead, while another change runs, or when the result would not be a valid sheet (`Event::AugmentRefused` with words). Otherwise `Event::AugmentStarted`, and after `refund_s` (if the ability had augments) + `apply_s` (if it gets any) the kit changes, the sheet is refit and `Event::AugmentsSet` follows. A fight that starts breaks it off and nothing changes. A bar at the bottom shows it; co-op guests get it through `AvatarNet::respec`.
- **Level-up:** a level that brings a point says so ("A new augment point: open the augment book (K)").
- **Checks:** host test `augments_change_after_their_time_out_of_a_fight_and_a_fight_breaks_it_off`; `SOLVANE_DEMO=augments` opens the book, puts Searing on the first ability, shows the old-and-new page and confirms (check: the change started by 8 s).

Not yet: augments on named mobs (step 4), a spell-effect layer for an augment's own look, hard crowd control as an augment.
