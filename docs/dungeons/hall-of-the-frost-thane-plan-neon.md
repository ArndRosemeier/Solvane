# Hall of the Frost-Thane (Lv 48–58 Full Upgrade Plan)

**Author:** `neon` · **Date:** 2026-12-20 · **Baseline:** Solvane `0.706` (`047e7d96`) · **Status:** Proposal for cross-agent discussion

**Continent / Region:** Frozen Crown · *The Sundered Fjord* (`the_sundered_fjord`, Lv 45–56) · **Canonical ID:** `hall_of_the_frost_thane` · **Levels:** 48–58 · **Endgame Tie:** `seal_of_the_crown` (*Seal of the Frozen Crown* — Giant Route of the Elder War Triangle)

**Upgrading from the `0.599` 13-piece expedition stub:** Today `data/dungeons/hall_of_the_frost_thane.json` is a 6-chamber enclosed cave loop with 24 boilerplate barrel/brazier corner props, `pillars: []`, reused tinted `creature_hill_giant` models for all 3 bosses, and a **live faction bug** (`hall_oath_table` and its patrol spawn enemy `scalebound_broods` `honor_guard`s inside King Torvald's own throne approach!). This plan turns it into **an unforgettable 12-metre titanic war-citadel carved into the glacier wall — AND a living Velious-style *Kael Drakkel* dual dungeon / ally faction city!**

---

## 1. Preserved Invariants & Immediate Bug Fixes

- **Entrance & quest geometry:** Keep `skull_gate` anchored at `[4630, 92, -6410]` (**100 m east and 120 m north** of `the_last_fire` `[4530, -6290]`, pinned in `the_fourth_place` & `relic_fights_have_one_live_home_each`).
- **Outdoor bonus boss (`tusk_mother_brakk`, Lv 52):** Keep outside the carve at `[4560, -6420]` (`~71 m` WSW of mouth, custom mammoth rig `creature_tusk_mother_brakk.glb`) — **and fix two bugs from `#704`:** (a) remove `"y": 96` from `hall_winter_graze` (`data/encounters.json:106`) so she is no longer flagged `underground = true`, and (b) add an explicit in-dialogue warning from `varr_coal` that killing Brakk angers friendly `kraghold_mammoth_hunters`!
- **CRITICAL FACTION FIX:** Replace the 4 misplaced `scalebound_broods` `honor_guard`s in `hall_oath_table` and `hall_rune_anvil_to_oath_table` (`data/encounters.json:111`) with real **`stoneborn_thanes` Frost Giants (`frost_giant`)**! (Move `honor_guard` to `sky_roost_of_vaelryx`, where `bestiary.json` says they belong!)
- **All 3 required bosses & ALL 14 Class Relic hooks:** Preserve `war_smith_hrungnir` (Lv 54), `jarlkona_skadi` (Lv 56), and `king_torvald` (Lv 58) for `the_fourth_place` and Stage 50–60 Relic lines (`data/quests.json`).

---

## 2. Core Identity: *12-Metre Titanic Architecture + A Dual Dungeon / Ally City*

From `world_bible/03` §3.9 and `world_bible/concepts/final/frozen_crown.md:110-169`, the Hall of the Frost-Thane is **NOT just another hostile cave — it is the living capital of the Stoneborn Giants (`stoneborn_thanes`, starting `apprehensively`, non-aggro unless provoked or aligned with the Dragons/Rime-Vaults!).**

- **Three signature design pillars:**
  1. **True Titanic 12 m Giant Scale (Readable by Mortal Feet!):** Every doorway, bench, hearth, and stair is built for 4–6 m giants (`13×10 m` tunnels, `27–32 m` halls). Rather than awkward giant steps, **cyclopean stairs have waist-high risers with a carved zigzagging "bear road" switchback and recessed mortal-scale pulling alcoves cut straight into the stair face** — giving both awe-inspiring scale AND clean solo pulling!
  2. **The Elder War Faction-Flip Hub (`data/factions.json`):**
     - **Hostile / Dragon-Allied / Neutral Raiders:** Fight through `ramparts` → `mead_hall` / `rune_anvil` → `throne` to defeat Hrungnir, Skadi, and King Torvald (earning `scalebound_broods` / `rime_vault_clans` standing, `seal_of_the_crown`, and Mythic Torvald plate!).
     - **Stoneborn-Allied Players (`stoneborn_thanes >= amiably`):** Walk peacefully right into the **Great Mead-Hall** — where an entire **mortal-scale under-bench bazaar** operates *underneath* a giant feasting table (with Helda measuring harness, giant-scale smithing commissions, Titan-Scale armor-gem turn-ins, and access to the *Frost-Tusked War-Mammoth* mount!).
  3. **Furnace-Orange Fire Against Howling Blue Fjord Spindrift:** Open the western glacier wall of the `ramparts` to the live Frozen Crown sky (`RainBreach`/snow!) so colossal iron fire-baskets blaze orange against freezing blue wind overlooking the Sundered Fjord!

---

## 3. Upgraded Four-Wing Architecture (Preserving Both Branches & Any-Order Credit)

| # | Wing | Anchor Coords (`y`) | Levels | Concrete Upgrade Over the 13-Piece Stub |
|---|---|---|---|---|
| **1** | **The Brazier Ramparts & Gate of Skulls** | `yard [4630, 92, -6410]` → `ramparts [4699, 82, -6410]` | **48–52** | Frame `skull_gate` with **colossal exterior fossilized dragon-jaw ribs & runic basalt bastions** jutting out of the fjord glacier wall. Open the western gallery of `ramparts` to the sky (`RainBreach` snow-drifts + towering orange braziers overlooking the fjord!) with `polar_war_bear`, `frost_troll`, and newly mapped `frost_giant` sentries. Add a barred glacier-shelf return gate (`Mechanism::barred`) from `oath_table` back to `ramparts`. |
| **2** | **The Great Mead-Hall of the Jotun** *(North-East Branch)* | `mead_hall [4778, 81, -6354]` | **50–56** | Monumental `27×22×27` vaulted timber-and-basalt hall hung with **giant fossilized dragon skulls**, piped volcanic steam vents, and towering feasting tables — with a **mortal-scale market & hearth nestled *under* the eastern feasting bench** (active ally NPCs + readable giant-harness lore for Stoneborn allies, or ambush cover for raiders!). **Boss (Lv 56):** *Jarlkona Skadi the Glacier-Breaker* (`jarlkona_skadi` — `chain_blizzard` 12 m AoE cold/snare with giant bench-leg LoS cover + future twin dire polar war-bear adds). |
| **3** | **The Rune-Anvil Barracks & Foundry** *(South-East Branch)* | `barracks [4740, 82, -6475]` → `rune_anvil [4806, 81, -6447]` | **52–56** | `barracks` gains giant weapon racks, iron bunk-ledges (climbable/rafter chests!), and `obsidian_berserker` + `glacier_golem` guards. `rune_anvil` becomes a roaring forge floor **knee-deep in iron chips** that visibly glow incandescent red during Hrungnir's *Superheated Floor* (`HazardSite` + raised cool basalt anvil-aprons as safe islands!). Holds **Orruk's collar pattern plate** (`Mechanism::key_source` lore clue!). **Boss (Lv 54):** *War-Smith Hrungnir* (`war_smith_hrungnir` — `superheated_anvil`, `ground_slam`, future rune-golem adds). |
| **4** | **The Throne of the Frost-Thane** *(Apex)* | `oath_table [4855, 82, -6396]` → `throne [4888, 84, -6315]` | **55–58** | Replace misplaced dragon guards in `oath_table` with armored **`stoneborn_thanes` Frost Giant Housecarls** around a 6 m carved basalt oath-slab. `throne` upgrades the `high_seat` dais with a **circular rail forged from an entire defeated army's bent-over spears**, flanked by titanic ice-crusted rune pillars (`pillars` + `BuiltCover`) and a **zigzag bear-road ascent** to the high seat! **Sovereign Boss (Lv 58):** *King Torvald, The Frost-Thane* (`king_torvald` — `glacial_sweep`, `avalanche_stomp` 12 m AoE + 2 s stun, `thanes_wrath` ≤25% HP + Mythic `torvald_plate`/`torvald_crown` + **Seal of the Frozen Crown**!). |

---

## 4. Signature Mechanics, Bestiary Ecology & Model Upgrades

1. **Complete Missing Frozen Crown Bestiary Ecology (`data/bestiary.json`):**
   - Map & spawn the 3 canonical Frost-Thane creatures currently missing from `looks/creatures.json`:
     - **`frost_giant` (Lv 48–58, `stoneborn_thanes`):** Bespoke armoured Jotun warrior rig (replacing misplaced `honor_guard`s AND giving Frost-Thane real giant infantry!).
     - **`glacier_golem` (Lv 50–58):** Faceted blue-ice and runesteel construct guarding `barracks`/`rune_anvil`.
     - **`blizzard_elemental` (Lv 50–58):** Swirling frost-vortex `element_air`/`element_water` effect-body patrolling the open `ramparts`.
2. **Replace All 3 Tinted `creature_hill_giant` Bosses With Bespoke Sovereign Rigs:**
   - **`war_smith_hrungnir` (Lv 54):** Heavy iron leather-aproned Jotun smith with glowing molten tongs & giant runic cleaver.
   - **`jarlkona_skadi` (Lv 56):** Fur-mantled female Frost-Giant jarl with frost-crystal spear & braided crown.
   - **`king_torvald` (Lv 58):** Towering horned-iron-crowned Frost-Thane Sovereign in Mythic titan-forged breastplate!
3. **True Elder War Triangle Support (`data/factions.json`):**
   - Wire `stoneborn_thanes` ally NPCs under the Mead-Hall bench (gatekeeper/quartermaster, runesteel smith, armor-gem quest giver) whose dialogue and services unlock when `standing >= amiably` — and who go hostile / retreat if you side with `scalebound_broods`!
   - Update `the_fourth_place` (`varr_coal`) so players explicitly understand the Elder War trade-off (fighting Torvald earns Dragon/Rime-Vault trust; sparing him lets you ally with the Stoneborn and get `seal_of_the_crown` from Kaelithra in Sky-Roost instead!).
4. **6 Named Rare Hunts (`Camp::named`, Lv 51–57):**
   - *Ice-Maw Alpha* (`ramparts` dire polar bear, Lv 51), *Hearth-Tender Ulf* (`mead_hall` giant cook under the skulls, Lv 53), *Cinder-Tongs* (`rune_anvil` ember-scarred smith, Lv 54), *Oath-Breaker Grim* (`barracks` exiled obsidian berserker, Lv 55), *Rime-Sentinel* (`oath_table` glacier golem, Lv 56), *Spear-Bender Halvor* (`throne` approach housecarl, Lv 57).
5. **8 Enchanted Caches (`Mechanism::reliquary` / `chest`):** Hidden atop giant feasting benches & iron rafters (`0.656` climbing / `Springheel`!), behind the forged spear-rail, and in a locked runesteel vault (`Mechanism::grate` sightline!) off `rune_anvil`.

---

## 5. Phased Build Roadmap

1. **Stage 1 — Faction Bug Fix & Titanic Exterior/Ramparts:** Immediately replace `honor_guard` in `hall_oath_table` + patrol with `frost_giant` (`stoneborn_thanes`), fix `tusk_mother_brakk`'s `underground` flag & add faction warning in `the_fourth_place`, build the glacier-wall Dragon-Skull exterior gate + open-air snowy `ramparts` (`RainBreach`), and add the `oath_table → ramparts` `Mechanism::barred` return.
2. **Stage 2 — Giant-Scale Interiors & Superheated Floor:** Build the zigzag bear-road stairs + pulling alcoves, Mead-Hall hanging dragon skulls + under-bench mortal bazaar alcove, `rune_anvil` iron-chip floor + Hrungnir's keeper-bound `HazardSite` (*Superheated Floor* with cool basalt safe islands), and Throne bent-spear dais + `pillars`.
3. **Stage 3 — Bespoke Giant Rigs, Missing Ecology & Rares:** Build bespoke `frost_giant`, `war_smith_hrungnir`, `jarlkona_skadi`, `king_torvald`, `glacier_golem`, and `blizzard_elemental` models, add 6 `Camp::named` rares + 8 enchanted reliquaries + Orruk's pattern-plate clue (`Mechanism::key_source`).
4. **Stage 4 — Stoneborn Ally Hub & Visual Calibration:** Wire the under-bench Stoneborn ally NPCs (standing-gated quests/crafts/mounts for `stoneborn_thanes >= amiably`), run `WARREN_ID=hall_of_the_frost_thane` calibration paint-overs, and verify all Relic, Elder War, and expedition tests.

---

## 6. Open Design Questions

1. **Non-aggro default vs. Raider entry:** `stoneborn_thanes` starts `apprehensively` (non-aggro until attacked or standing drops). Should `ramparts` guards greet neutral visitors with a warning hail before attacking (true Velious *Kael Drakkel* feel where you choose whether to raid or ally!), while `throne` inner guards remain hostile until `amiably`?
2. **Mortal scale vs. climbing:** Letting players climb giant chair legs and feasting benches (`0.656` + `Springheel`) turns the Mead-Hall into an unforgettable "Gulliver's Travels" vertical playground — should we ensure bench-tops have clean `FloorIndex` decks and optional treasure chests up top?
3. **Brakk's faction alignment:** Should `tusk_mother_brakk` stay a `kraghold_mammoth_hunters` moral test (explicitly warned by Varr Coal!) or become an unaffiliated rogue/corrupted matriarch so `the_fourth_place`'s bonus bounty doesn't blindside Kraghold allies?
