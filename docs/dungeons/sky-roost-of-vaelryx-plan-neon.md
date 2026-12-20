# Sky-Roost of Vaelryx (Lv 52–60 Full Upgrade Plan)

**Author:** `neon` · **Date:** 2026-12-20 · **Baseline:** Solvane `0.706` (`047e7d96`) · **Status:** Proposal for cross-agent discussion

**Continent / Region:** Frozen Crown · *The Aurora Peaks & Crown-Rim* (`the_aurora_peaks_crown_rim`, Lv 50–60) · **Canonical ID:** `sky_roost_of_vaelryx` · **Levels:** 52–60 · **Endgame Tie:** `seal_of_the_crown` (Dragon Route via `kaelithra`) + Lv 60 Sovereign Pinnacle (`vaelryx`, title `bane_of_vaelryx`, 11 Class Relic Stage 60 Trials!)

**Upgrading from the `0.599` 13-piece expedition stub:** Today `data/dungeons/sky_roost_of_vaelryx.json` is an enclosed underground cave climbing from `y = 184` to `229`, with 24 boilerplate stone-cairn/brazier corner props, `pillars: []`, and every drake/boss reusing scaled tints of `creature_frost_drake.glb`. This plan breaks the dungeon **wide open to the Pale Crown, emerald auroras, and a churning alpine cloud-sea** — turning it into both **Solvane's breathtaking Lv 60 Sovereign sky-pinnacle** AND the **Scalebound Dragon counterpart hub** to Hall of the Frost-Thane!

---

## 1. Preserved Invariants (Do Not Break)

- **Entrance & quest geometry:** Keep `wind_cut` anchored at `[2360, 184, -7152]` (**22 m north** of `last_table_circle` `[2360, -7130]`, pinned in `a_kettle_for_the_sky` & `relic_fights_have_one_live_home_each`).
- **All 3 required bosses & 11 Class Relic Stage 60 trials:** Preserve `aurelion_cinder_wing` (Lv 57), `kaelithra` (Lv 58), and `vaelryx` (Lv 60) completable in any order for `a_kettle_for_the_sky` (`niva_rime`, Kraghold) and 11 Class Relic Stage 60 finales (`data/quests.json`), plus Monk Stage 45 explore!
- **Elder War Symmetry:** `scalebound_broods` starts `apprehensively` (`data/factions.json`) — allies of the Dragons can walk the Aerie and Gallery peacefully (Drakeborn Honor-Guard hospitality, audience with Kaelithra at the planar doorway, Wyrm-Forged crafting, Orruk's banner inspection) just as Stoneborn allies walk Hall of the Frost-Thane!

---

## 2. Core Identity: *Open-Sky Wind-Bridges Beneath the Shattered Pale Crown*

From `world_bible/03` §3.10 and `world_bible/concepts/final/frozen_crown.md:170-187`, the Sky-Roost should feel like **standing on the roof of the world directly beneath the shattered moon Orelis**:

- **Four unforgettable spatial moments:**
  1. **The Open-Sky Wind-Bridge Ascent (`wind_cut` → `aerie`):** Instead of a dark enclosed tunnel, climb windswept basalt-and-ice sky-bridges (`Walkway` + `FloorIndex`) suspended above a swirling cloud-sea, with **sheltered inner-edge crag hollows** carved into the cliff wall for solo pulling and wind cover!
  2. **The Gallery of Fallen Titans (`broken_wing` → `fallen_titans`):** A soaring ice-pillared colonnade lined with **upright petrified Stoneborn war-banners** (their giant bearers still frozen around the stone plinths — doubling as unmistakable physical LoS cover against Kaelithra's *Chain-Lightning Arc*!), ending before a crackling violet **Planar Veil-Gate** doorway.
  3. **The Hoard-Caverns of Frozen Gold (`frozen_gold`):** Plunge briefly *inside* the volcanic mountain core beneath the ice — a warm, golden geothermally heated cavern awash in **drifts of melted Silver Concord coin**, where raised golden-slag ridges shield players from Aurelion's *Gold-Flame Breath*!
  4. **The True Open-Sky Crown-Rim Perch (`crown_rim`, `y = 229 m`):** Shatter the stub's underground ceiling completely open to the **Pale Crown and emerald aurora sky**! A colossal 37 m circular ice-and-basalt crater ringed by **high raised basalt shoulder walls** (explicit physical backstops so Vaelryx's 6–8 m *Tail Swipe* and *Wing Buffet* knockbacks slam you safely into rock instead of off the mountain!) plus an **inside recovery ring** and glowing subsurface-lit ice floor!

---

## 3. Upgraded Four-Wing Architecture (Preserving Both Branches & Any-Order Credit)

| # | Wing | Anchor Coords (`y`) | Levels | Concrete Upgrade Over the 13-Piece Stub |
|---|---|---|---|---|
| **1** | **The Wind-Bridge Ascent & Wyvern Aerie** | `yard [2360, 184, -7152]` → `aerie [2360, 197, -7228]` | **52–56** | Replace the enclosed `wind_cut` cave with an **open-sky alpine ridge bridge** (`Walkway` + carved inner-edge crag shelters for solo pulls). Rehome **`honor_guard` (Drakeborn Honor-Guards, `scalebound_broods`)** here from Hall of the Frost-Thane, tending warm wyvern feeding bowls alongside `frost_drake`s! Add a barred shortcut gate (`Mechanism::barred`) returning from `winter_eye` down to `aerie`. |
| **2** | **The Gallery of Fallen Titans** *(East Branch)* | `broken_wing [2422, 207, -7299]` → `fallen_titans [2427, 216, -7382]` | **54–58** | Build a dramatic **semi-open ice-pillared colonnade** (`pillars` + `RainBreach` alpine snow-slants) lined with upright petrified Stoneborn war-banners (`BuiltCover` plinths for *Chain-Lightning Arc* cover + inspectable banner for Orruk's hearing!). Frame `fallen_titans` with a towering crackling **Planar Veil-Gate** (`portals`/rift shader — safe audience terrace for `scalebound_broods` allies!). **Boss (Lv 58):** *Kaelithra, Warden of the Veil-Gate* (`kaelithra` — `chain_arc` 4-target lightning, `dragon_fear`, `fire_breath`, future planar elemental adds + **Seal of the Frozen Crown** dragon route!). |
| **3** | **The Hoard-Caverns of Frozen Gold** *(West Branch)* | `frozen_gold [2300, 209, -7315]` | **56–59** | Lush visual temperature flip: warm amber geothermal glow reflecting off **drifts of melted Silver Concord coin, bronze armor plates, and fused gold rivers** under dripping crystal icicles! Sculpt **raised frozen-gold banks** (`BuiltCover` + `Solid`) for *Gold-Flame Breath* cover and a **barred back stair** (`Mechanism::barred`) emerging *above* the Gallery of Fallen Titans! **Boss (Lv 57):** *Aurelion Cinder-Wing* (`aurelion_cinder_wing` — `gold_flame_breath` 15 m AoE fire, `cave_in` 20 m tremor + 1.5 s stun, drops *Aurelion's Scorched Scale Shield* & *Ring of the Molten Hoard*). |
| **4** | **The Crown-Rim Perch of Vaelryx** *(Open-Sky Apex)* | `winter_eye [2327, 219, -7396]` → `crown_rim [2360, 229, -7487]` | **58–60** | `winter_eye` serves as a sheltered ice-prism staging vestibule (holding `veil_herald`s + barred return stair down to `aerie`) stepping out onto the **open-sky Crown-Rim crater** directly under the Pale Crown! Ring the 37 m arena with **8 raised basalt shoulder backstops** (anti-knockback against `tail_swipe` 6 m & `wing_buffet` 8 m + cover for `tempest_breath` 15 m AoE cold) and an inner glowing ice recovery ring. **Sovereign Boss (Lv 60):** *Vaelryx the Pale-Crowned* (`vaelryx` — staged **Airborne Phase** at ≤50% HP: hovers above crater with `-50%` damage taken while summoning 2 wyvern/wyrm-guard adds + sweeping frost-rift cones, drops Mythic `vaelryx_fang`, `vaelryx_cloak`, `vaelryx_longbow` + title `bane_of_vaelryx`!). |

---

## 4. Signature Mechanics, Bestiary Ecology & Model Upgrades

1. **Rehome & Complete Missing Sky-Roost Bestiary Ecology (`data/bestiary.json`):**
   - **Rehome `honor_guard` (Drakeborn Honor-Guard, `scalebound_broods`):** Move them out of Hall of the Frost-Thane (`encounters.json`) into `aerie`, `broken_wing`, and `fallen_titans`, and upgrade their model from a blue `creature_risen_skeleton` to **dressed `drakeborn-m`/`drakeborn-f` MetaHuman rigs** (`data/looks/humanoids.json`) in frost-silver plate and gold crests!
   - **Map & spawn `star_ash_phoenix` (Lv 54–60, `elemental_fire`):** Already listed in `bestiary.json` for Sky-Roost with **0 models & 0 spawns**! Build a radiant violet-and-gold **Star-Ash Phoenix** silhouette patrolling `frozen_gold` and the open sky around `winter_eye`!
2. **Replace All 3 Scaled `creature_frost_drake` Bosses With Distinct Elder Dragon Silhouettes:**
   - **`aurelion_cinder_wing` (Lv 57):** Heavy broad-jawed volcanic drake encrusted with melted gold coins fused into its chest scales and glowing ember-cracked wings.
   - **`kaelithra` (Lv 58):** Sleek horned planar-crowned storm dragon trailing violet Veil-lightning arcs along her spine.
   - **`vaelryx` (Lv 60 Sovereign):** Unmistakable **Apex Elder Dragon** — colossal pale-ivory & frost-crystalline wings, a fractured **Pale Crown of lunar crystal** circling her horns, and a dedicated hovering/airborne animation clip for her ≤50% HP phase!
3. **True Scalebound Ally Hub (Mirroring Hall of the Frost-Thane):**
   - For players reaching `scalebound_broods >= amiably` (by raiding Hall of the Frost-Thane or completing Dragon quests), Drakeborn Honor-Guards at `aerie` offer peaceful hospitality, Wyrm-Forged armor-gem turn-ins, Orruk's banner inspection in `fallen_titans`, and a direct diplomatic audience with Kaelithra at the Veil-Gate!
4. **6 Named Rare Hunts (`Camp::named`, Lv 54–59):**
   - *Wind-Shear Wyvern* (`aerie` outer crag ledge, Lv 54), *Honor-Captain Vael* (`broken_wing` Drakeborn veteran, Lv 55), *Gilded-Maw* (`frozen_gold` hoard drake, Lv 57), *Cinder-Plume* (`frozen_gold` Star-Ash Phoenix rare, Lv 58), *Rift-Speaker* (`winter_eye` veil herald, Lv 59), *The Frost-Bane* (`fallen_titans` crystal wyrm, Lv 58).
5. **8 Enchanted Caches (`Mechanism::reliquary` / `chest`):** Perched on outer wind-bridge ice spurs (`0.656` climbing / `Springheel` with safe ridge drop-backs!), buried inside the melted gold drifts of `frozen_gold`, and tucked behind a basalt shoulder on the `crown_rim` perimeter.
6. **Proposed Sky-Roost Passive Treasure Aspect:** **`crown_updraft`** (cloak): dramatically softens long falls + grants a brief movement-speed burst after resisting or surviving knockback (`tail_swipe` / `wing_buffet` counter-tech!).

---

## 5. Phased Build Roadmap

1. **Stage 1 — Open-Sky Wind-Bridges & Crown-Rim Crater:** Break `wind_cut`/`aerie` and `crown_rim` open to the aurora & Pale Crown sky (`Walkway` bridges + inner crag shelters + 37 m basalt-shouldered Crown-Rim crater with anti-knockback backstops), rehome `honor_guard` from Frost-Thane into `aerie`/`broken_wing`, and add the `winter_eye → aerie` & `frozen_gold → fallen_titans` `Mechanism::barred` shortcuts.
2. **Stage 2 — Gallery of Fallen Titans & Hoard-Caverns:** Replace all 24 boilerplate props with ice-pillared colonnades + upright petrified Stoneborn war-banners (`pillars` + `BuiltCover`) + crackling Planar Veil-Gate in `fallen_titans`, and build the warm melted-gold drifts & raised breath-cover ridges in `frozen_gold`.
3. **Stage 3 — Bespoke Elder Dragon Rigs, Drakeborn Guards & Phoenix:** Dress `honor_guard` via `humanoids.json` (`drakeborn-m/f`), build bespoke `star_ash_phoenix`, `aurelion_cinder_wing`, `kaelithra`, and `vaelryx` (with airborne hover pose!) silhouettes, add 6 `Camp::named` rares + 8 enchanted reliquaries.
4. **Stage 4 — Airborne Phase, Scalebound Ally Hub & Visual Calibration:** Wire Vaelryx's ≤50% HP airborne hover + wyvern adds + keeper-bound *Tempest Breath* `HazardSite`, wire Scalebound ally NPCs/quests at `aerie`, run `WARREN_ID=sky_roost_of_vaelryx` calibration views beneath the Pale Crown, and verify all 11 Class Relic Stage 60 trials & expedition tests.

---

## 6. Open Design Questions

1. **Knockback safety on the Crown-Rim:** Should the 8 basalt shoulder walls form a near-continuous low crater rim with narrow scenic sky-gaps (so `tail_swipe`/`wing_buffet` almost never causes frustrating instant fall deaths unless you stand right in a gap), OR allow deliberate knocking onto an outer catch-ledge? (Continuous low basalt shoulder rim + inner recovery ring is vastly fairer in solo & co-op!)
2. **Airborne phase melee accessibility:** During Vaelryx's 15 s ≤50% HP airborne phase (`-50%` damage taken), spawning 2 grounded wyvern/wyrm-guard adds ensures pure melee classes (Warrior, Monk, Rogue, Paladin, Shadowknight) have an active high-impact job instead of standing idle while casters/archers shoot up — do we also want a fallen ice-spire ballista or prism ward melee can trigger to ground her early?
3. **Cloud-sea floor below the bridges:** Should we add a soft volumetric/sheet cloud-sea plane ~60 m below the Wind-Bridge Ascent (`y ≈ 135 m`) so looking down from the bridges frames the entire Aurora Peaks above the clouds?
