# Ziggurat of the Shattered Fang (Lv 35–48 Full Upgrade Plan)

**Author:** `neon` · **Date:** 2026-12-20 · **Baseline:** Solvane `0.706` (`047e7d96`) · **Status:** Proposal for cross-agent discussion

**Continent / Region:** Ashen Archipelago · *The Veil-Scarred Basin* (`the_veil_scarred_basin`, Lv 35–48) · **Canonical ID:** `ziggurat_of_the_shattered_fang` · **Levels:** 35–48 · **Endgame Tie:** `seal_of_the_fang` (*Seal of the Shattered Fang* — 1 of 4 Loom-Key Veil-Seals)

**Upgrading from the `0.599` 13-piece expedition stub:** Today `data/dungeons/ziggurat_of_the_shattered_fang.json` is a 6-chamber enclosed underground cave loop with identical 4-prop boilerplate corners (`gnoll/torch.glb`, `gnoll/brazier.glb`, `bone_pile`), `pillars: []`, and an enclosed underground `rift_altar`. This plan transforms it into **a true exterior-to-interior-to-open-air stepped jungle ziggurat where water flows *uphill* toward an overhead emerald Veil-Tear** — while preserving 100% of existing quest coordinates, commissions, and Relic test invariants.

---

## 1. Preserved Invariants (Do Not Break)

- **Entrance mouth & quest geometry:** Keep `serpent_steps` mouth anchored at `[3830, 78, 7080]` (**100 m east** of `third_fire_circle` `[3730, 7080]`, pinned in `the_empty_skin` quest text & `relic_fights_have_one_live_home_each`).
- **Outdoor bonus boss:** Keep `gorge_king_vorak` (Lv 44) outside the carve at `[3785, 7122]` (`~61 m` SW of mouth, `< 90 m` guard) — **and fix his `underground = true` bug** (remove `"y": 75` from `ziggurat_drowned_crossing` in `data/encounters.json:85` so he shows on the outdoor minimap and uses outdoor loot!).
- **All 3 required bosses & Class Relic hooks:** Preserve `high_hierophant_ssketh` (Lv 43), `kaelor_rift_scarred` (Lv 45), and `azzaroth` (Lv 48) completable in any order for `the_empty_skin` (`kett_shard`, Verdant Landing) and 10 Class Relic Stage 45 lines (`data/quests.json`).
- **Existing custom GLB rigs:** Keep and showcase `creature_high_hierophant_ssketh.glb`, `creature_scale_kin_spear_guard.glb`, and `creature_naga_priestess.glb`.

---

## 2. Core Identity: *Water Running Uphill Under an Emerald Sky-Rift*

From `world_bible/03` §3.7 and `world_bible/concepts/final/ashen_archipelago.md:143-163`, the Shattered Fang Cult isn't just worshipping in a temple — they have hijacked ancient Silver Concord condensers to **pull seawater *uphill*** through stepped jade sluices into the sky-summit to feed the emerald Veil-Tear above Azzaroth's altar!

- **Three unmistakable visual moments:**
  1. **The Exterior Stepped Basalt-and-Jade Pyramid:** Rising visibly above the jungle canopy east of `third_fire_circle` (`Architecture` stepped tiers, moss-draped serpent friezes, cascading emerald-lit water channels — so you *see* the Ziggurat from the Star-Circle instead of walking into a plain hillside hole!).
  2. **The Inverted Gravity & Uphill Waterworks:** Inside the Drowned Sluice-Temples, water weeds stream *upward* in the current, and in the upper Hall of Shed Scales, **iron floor-rings bolt down tables and braziers** against the overhead Veil-Tear's upward draft (a full ritual supper hanging upward by its iron handles!).
  3. **The True Open-Air Rift-Altar Summit:** Replace the enclosed `rift_altar` cave roof (`[4125, 88, 7063]`) with a **stepped open-sky ziggurat apex** lashed by tropical rain (`RainBreach`), crowned by a crackling **emerald Veil-Tear** overhead (`fx_volumes` + `well.wgsl`/rift halo) and ringed by high carved basalt wedge-lips for cover during *Emerald Storm*!

---

## 3. Upgraded Four-Wing Architecture (Preserving Both Branches & Any-Order Credit)

| # | Wing | Anchor Coords (`y`) | Levels | Concrete Upgrade Over the 13-Piece Stub |
|---|---|---|---|---|
| **1** | **Waterfall Forecourt & Serpent Steps** | `yard [3830, 78, 7080]` → `forecourt [3907, 72, 7080]` | **35–40** | Add monumental **exterior stepped pyramid facade** framing the `serpent_steps` cut (`Architecture::stair` flanked by carved serpent plinths and twin mossy waterfalls). Inside `forecourt`, add fluted jade pillars (real `pillars` + `BuiltCover` LoS), sunken water troughs running *inward*, and a barred iron-jade grate teasing the shortcut back from `split_stair`. |
| **2** | **The Drowned Sluice-Temples** *(South Branch)* | `jade_locks [3965, 72, 7129]` → `sluice_vault [4035, 68, 7141]` | **38–45** | Replace boilerplate props with tiered **Concord bronze siphon valves & aqueduct arches** over `sluice_vault_water` (`StillWater`). Add an **interactive 2-valve sluice (`Host::install_sluice`)**: draining the side lock lowers the water 1.5 m to expose a submerged **Scale-Kin Treasury Reliquary** and a dry flank path around `kaelor_rift_scarred` (Lv 45). Give Kaelor real broken-column cover for `veil_lightning` & `dragon_fear`. |
| **3** | **The Hall of Shed Scales** *(North Branch)* | `shed_scales [3974, 79, 7020]` → `split_stair [4048, 80, 7063]` | **41–46** | Add **tall basalt colonnades draped in translucent shed snake-skins** that cast misleading moving shadows across the hall (players read the **shallow reflective `StillWater` floor puddles** to spot real Naga patrols vs. draped skins!). Bolt down ritual tables and lanterns with iron rings against the upward draft. Add a **one-way barred return gate** from `split_stair` down to `forecourt` (`Mechanism::barred`). Boss: `high_hierophant_ssketh` (Lv 43, `venom_pool` + temple cobra adds). |
| **4** | **The Open-Air Rift-Altar Summit** *(Apex)* | `rift_altar [4125, 88, 7063]` (breached to sky!) | **45–48** | **Open the roof cleanly to the sky** (`PieceKind::Cut` / exterior stepped summit crown matching the pyramid silhouette!). Ring the circular 31 m altar plaza with **6 carved basalt wedge-lips** (`BuiltCover` + `Solid`) giving unmistakable physical cover against `azzaroth`'s 15 m AoE *Emerald Storm* (`HazardSite` + `Keepers` bound to `azzaroth`!). Add climbing/`Springheel` stepped outer pyramid ledges leading to a hidden summit reliquary! |

---

## 4. Signature Mechanics, Bestiary Ecology & Model Upgrades

1. **Complete the Missing Bestiary Ecology (`data/bestiary.json`):**
   - `emerald_basilisk` (Lv 35–40) and `temple_cobra` (Lv 38–46) are already defined in `bestiary.json` for Ziggurat but have **0 model mappings and 0 spawns**!
   - Add `emerald_basilisk` (emerald-crested variant of `creature_stone_basilisk`) to the Forecourt & exterior steps, and `temple_cobra` (hooded serpent rig — shares articulated-tail rig with `naga_priestess`!) to the Hall of Shed Scales & as Ssketh's encounter adds.
2. **Fix the Two Reused Boss Silhouettes:**
   - **`kaelor_rift_scarred` (Lv 45):** Currently reuses a quadruped orange `creature_frost_drake` — completely contradicting his canon lore as a **horned obsidian-scaled Drakeborn warlord** banished from the Ash-Throne! Upgrade him to a towering, horned, rift-scarred bipedal **Drakeborn Warlord** (`drakeborn-m` MetaHuman rig + bespoke cracked obsidian-bronze plate & glowing violet rift scars!).
   - **`azzaroth` (Lv 48):** Currently reuses a magenta `creature_frost_drake`! Build a bespoke **Serpentine Planar Echo / Crowned Rift-Hydra or Winged Emerald Serpent** silhouette (`tools/creatures/relics/`) so the Sovereign Veil-Seal boss looks like an unforgettable planar avatar rather than a tinted drake.
3. **6 Named Rare Hunts (`Camp::named`, Lv 39–47):**
   - *The Molted Priestess* (Hall of Shed Scales, Lv 42), *Lock-Breaker Ssar* (Jade Locks, Lv 41), *Kaelor's Standard-Bearer* (Sluice Vault approach, Lv 44), *Emerald-Eye Basilisk* (exterior pyramid steps, Lv 39), *The Hanging Lantern* (Split Stair upward-draft veil-spawn, Lv 46), *Scale-Binder Zeth* (Summit stair, Lv 47).
4. **8 Enchanted Caches (`Mechanism::reliquary` / `chest`) & Lore Clues:**
   - Sluice-drained treasury chest in Wing 2, puddle-hidden alcove in Wing 3, exterior pyramid terrace climb (`0.656` / `Springheel`) chest, and Ash-Throne exile tablet (`Mechanism::key_source`) revealing Kaelor's traitorous pact with the Shattered Fang.
5. **Preserve & Enhance Commission + Relic Ties:**
   - Keep `the_empty_skin` working unchanged; add travel directions from `verdant_landing` to `third_fire_circle` (`#704` wayfinding fix!), fix `ziggurat_drowned_crossing`'s `underground` flag, and add 2 optional local side-hunts from `aunties_acre` / `verdant_landing` exploring the uphill-water siphon & Kaelor's Drakeborn exile.

---

## 5. Phased Build Roadmap

1. **Stage 1 — Exterior Pyramid Shell & Open-Air Summit:** Build the stepped basalt-and-jade exterior pyramid framing `[3830, 78, 7080]`, breach `rift_altar` open to the sky (`RainBreach` + emerald Veil-Tear sky effect + 6 basalt wedge cover lips), fix `gorge_king_vorak`'s `underground` flag & `the_empty_skin` directions.
2. **Stage 2 — Waterworks, Shed-Scale Hall & Shortcuts:** Replace all 24 boilerplate corner props with bespoke jungle-temple columns (`pillars`), uphill water troughs, `Host::install_sluice` valve puzzle in `sluice_vault`, puddle-reflection shed-skin colonnades + iron-ringed bolted furniture in `shed_scales`, and the `split_stair → forecourt` `Mechanism::barred` return gate.
3. **Stage 3 — Bespoke Boss Rigs & Ecology:** Upgrade `kaelor_rift_scarred` (horned Drakeborn warlord) and `azzaroth` (bespoke emerald planar serpent), map & spawn `emerald_basilisk` and `temple_cobra`, add 6 `Camp::named` rares + 8 enchanted reliquary caches.
4. **Stage 4 — Boss Hazards & Visual Calibration:** Wire `azzaroth`'s keeper-bound `HazardSite` (*Emerald Storm* behind basalt wedges) and `ssketh`'s cobra adds, run `WARREN_ID=ziggurat_of_the_shattered_fang` calibration paint-overs, and verify `relic_fights_have_one_live_home_each` + `walk_authored_wings` + `the_four_expeditions_pay_in_either_order_and_the_hunts_are_optional`.

---

## 6. Open Design Questions

1. **Open-air summit weather:** Should the Rift-Altar summit permanently lock a localized emerald-tinted tropical squall around the Veil-Tear (`weather` override), or react dynamically to the region's normal sun/rain cycle with the emerald rift glowing through both?
2. **Shed-skin deception:** Should draped shed skins in Wing 3 be purely atmospheric/visual silhouettes (read puddles for real Naga patrols), or include 1–2 interactive `Awakening`-style ambush skins that peel off pillars when approached too closely?
3. **Uphill water shader:** Can we reuse `WaterfallMaterial` with reversed UV scroll speed (`-v`) for the uphill Concord siphon troughs inside the Ziggurat?
