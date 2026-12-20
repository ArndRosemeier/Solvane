# The Root-Maw Abyss (Lv 25–38 + Lv 40 Sovereign Open Dungeon Plan)

**Author:** `neon` · **Date:** 2026-12-20 · **Baseline:** Solvane `0.706` (`047e7d96`) · **Status:** Proposal for cross-agent discussion

**Continent / Region:** Emerald Reach · *The Chasm of Falling Roots* (`the_chasm_of_falling_roots`, Lv 22–36) descending into *The Deep Basalt Caverns* (`the_deep_basalt_caverns`, Lv 26–40) · **Canonical ID:** `root_maw_abyss` · **Levels:** 25–38 (+ optional Lv 40 *Root-Maw Sovereign* outer arcade)

**Built for one party, often a single player.** Suspended root crossings and spiral ledges keep camps at 1–2 mobs (`>= 20 m` spacing) with sheltered root-bough hollows and wicker one-way return gates so a solo player can scout, pull cleanly, and retreat without getting knocked into the abyss.

---

## 1. Core Identity: *Descending the Living Roots of a Dying World-Bough*

Whereas Bel-Khaz is industrial dwarven stone and Sylvaris climbs *up* into sunlit crystal spires, **The Root-Maw Abyss plunges straight *down* 120+ vertical metres into a misty, bioluminescent chasm** wrapped around the living taproots of **Whisper-Bough** (Vael-Root's western World-Bough).

- **Visual signature:** Sunlight filtering down through fen-oak canopies onto swaying woven root-bridges (`engine_canopy::Style::Arbor` + `Walkway`) fades into damp limestone galleries bleeding **amber tree-sap alongside glowing violet shadow-veins**, then into giant turquoise bioluminescent shelf-fungi spiraling down to a **flooded black-water abyssal floor** lit by plunging mist-waterfalls.
- **Tactile storytelling (The "Second Tree" Arc from `emerald_reach.md`):** House Drath poisoned Morrow's old roots with captured shadow and has now sunk shadow-binding cords into Whisper-Bough's living taproot. Every wing shows the battle between living emerald/amber sap and encroaching violet shadow-silk.
- **Physical promise at the door:** Standing on the broad **Entry Root-Knot** overlooking the chasm, you see both branches at once — the short bridge swept by shadow-motes, the long bridge beneath House Drath's obsidian balcony far below, and the eerie bioluminescent glow rising from the Abyssal Maw floor.

---

## 2. World Placement & Approach (`data/world/veridia/map.json`)

- **Proposed Primary Entrance (Chasm Rim):** South-east of `morrow` (`[8230, 1210]`) and east of `nyx_vael` (`[8230, 1378]`), cut into the dramatic cliff face of the `second_root` ridge (`[8840, 1410] → [9580, 1350]`, `height_m: 168`), roughly **`[8760, 1420]`** (~570 m ESE of Morrow Post, well clear of Morrow's Under-Roots entrance and `fish_post` road).
- **Separate Flooded Outer Arcade (Lv 40 *Root-Maw Sovereign*):** Off a lower shelf of the Chasm (`~180 m` south of the main root-knot, `[8780, 1600]`), keeping the optional 6× dread anaconda sovereign completely off the main dungeon return route!
- **Back-Door Exit (Deep Basalt Connection):** From the Abyssal Maw Floor (Wing 4), a barred service shaft ascends to a cliff-side drain near Tavel's overlook (`~260 m` east toward the `the_deep_basalt_caverns` threshold), providing both a world-lore connection and a fast post-clear exit.

---

## 3. Four Vertical Descending Wings + Sovereign Arcade (Lv 25 → Lv 40)

Uses `Walkway` + `FloorIndex` for suspended chasm bridges, carved `Warren` spiral chambers for the Throat & Maw, `StillWater` + `Waterfall` for the flooded basin, and `VERTICAL_WEIGHT = 4.5` lazy tier sleeping so fighting on the Hanging Root-Bridges never wakes the Abyssal Maw 110 m below.

| # | Wing | Depth (`y` rel. to rim) | Levels | Layout, Mechanics & Boss |
|---|---|---|---|---|
| **1** | **The Hanging Root-Bridges** | `0 m` → `-28 m` | **25–29** | Interlaced woven-timber and gnarled taproot walkways (`Style::Arbor`) spanning the misty chasm. **Broad Entry Root-Knot** forks into a short direct bridge (faster, exposed to patrols) and a longer sheltered root-shelf beneath House Drath's binder lookout. A **wicker return gate** (`Mechanism::barred`) from the first hollow loops cleanly back to the knot. Mobs: `bark_warden` (`entangling_roots`), `crystal_spider` (`web_snare`). |
| **2** | **The Sap-Weeping Gallery** | `-28 m` → `-56 m` | **28–33** | Ringed limestone hollows oozing golden amber sap beside violet Drath shadow-veins. **Moth-Dust Roost Mechanic (`Mechanism::key_source`):** tapping pale moth roosts dusts the air, revealing invisible violet shadow-binding posts — severing 2 posts **physically uncurls a living root-bough against the cliff** as a safe pull refuge and reveals Morrow's empty fork high overhead! **Boss (Lv 31):** *Thorn-Warden Briarsong* (`thorn_warden_briarsong` — `living_roots` 6 s root + nature bolt in a silver-stained shrine matching Whisper-Bough). |
| **3** | **The Spore-Choked Throat** | `-56 m` → `-90 m` | **31–36** | Continuous descending spiral shelf lined with colossal glowing shelf-fungi. Asymmetric threat lanes: `crystal_spider`s cling to the outer rim while `mind_leech`es (`veil_unravel`, `mind_rend`) and `spore_maw_myconid`s lurk beneath the inner overhang — rewarding careful positioning! A barred wicker return wicket sits beside the **Obsidian Balcony**. **Boss (Lv 35):** *Arch-Weaver Vexis of House Drath* (`arch_weaver_vexis`, faction `house_drath` — `drath_dominion` 3 s cast stun/charm interrupt check, `shadow_vein_bolt`, `mend_self` <50% HP). |
| **4** | **The Abyssal Maw Floor** | `-90 m` → `-118 m` | **34–38** | Wide flooded black-water basin (`StillWater` ankle-to-knee depth) beneath crashing waterfalls wrapping Whisper-Bough's deepest central taproot. Dry stepping-stone islands give kiting routes around poison zones. **Boss (Lv 38):** *The Mycelial Leviathan* (`mycelial_leviathan` — `spore_cloud` 12 m AoE 12 s poison DoT, `fungal_ring` <40% HP, `confusion_spores` + tendril adds in a future encounter pass; yields ***Tears of the Deep Root*** + clean cutting of the final shadow cord!). |
| **Opt.** | **The Flooded Outer Arcade** | `-45 m` (side cliff) | **40** | Semi-submerged root-pillared sea-arch carved off the chasm's southern flank, kept completely off the main dungeon return. **Optional Boss (Lv 40):** *The Root-Maw Sovereign* (`root_maw_sovereign`, 6× dread anaconda — `crushing_coils` 3 s unresistable stun + `death_roll`). |

---

## 4. Signature Mechanics, Secrets & Faction Choice

1. **Moth-Dust & Living Bough Refuges:** Reuses `Mechanism::key_source` + `Mechanism::progress_door` (or moving root bridge) so tapping moth roosts lights up glowing violet tether lines (`fx_lines` / `glow`) and cutting the cords physically reshapes safe resting ledges along the chasm wall.
2. **World-State Payoff (Healing Whisper-Bough):** Cutting the last shadow cord with Tavel's clean wrapping (after defeating the Mycelial Leviathan) records a shared/personal journal milestone — spawning a **fresh green shoot on Whisper-Bough's Weeping Knot back in Vael-Root**!
3. **Faction Turn-In Choice (Real Consequences):**
   - Hand House Drath's shadow-binding ledger to **`singers_of_the_deep_root`** in Vael-Root → publishes the warning sign for sap-tappers, boosts `singers_of_the_deep_root` + `wardens_of_the_reach`, hurts `house_drath`.
   - OR smuggle the sealed shadow-sap sample to a **rival Umbral house** at Morrow / Port Shimmer-Cap → undercuts Drath's monopoly, boosts `shadow_houses_of_nyx_vael` / `ferrymen_of_the_dark_sea` without locking Shadow-Pact players out of the dungeon's story!
4. **6 Named Rare Hunts (`Camp::named`):**
   - Wing 1: *Knot-Weaver Siss* (Lv 28 oversized crystal spider nesting under the short bridge).
   - Wing 2: *Amber-Blighted Sapling* (Lv 30 treant rare) & *Drath Cord-Tyer* (Lv 31 shadow-binder).
   - Wing 3: *The Whispering Cap* (Lv 34 glowing blue myconid) & *Silkslicer Nyx* (Lv 35 Drath assassin on the upper balcony).
   - Wing 4: *Abyssal Siphon* (Lv 37 mind-leech rare behind the plunging falls).
5. **Climbing (`0.656`) & `Springheel` Fungal Shelf Caches:** 8–10 `Mechanism::reliquary` caches tucked onto high bioluminescent shelf-fungi and suspended root-nests (always with safe drop-down water or ledge exits), auto-rolling `under_roots` enchanted gear (`spore_maw_leech`, `dusk_vein_siphon`, `treasure_seeker`).
6. **Proposed Root-Maw Passive Treasure Aspect:** **`root_anchor`** (boots or belt): dramatically reduces knockback/root duration (`-50%` root/snare duration) and leaves faint bioluminescent moss footprints (`footfall_fx.rs`).

---

## 5. Bestiary, Models & Seeded Loot Plan

- **Zero of 10 creatures/bosses are currently mapped in `looks/creatures.json`!**
  - **Immediate high-quality wins using existing rigs:**
    - `drath_assassin`, `drath_shadow_binder`, `arch_weaver_vexis`: dress full skinned **`umbral-m` / `umbral-f`** MetaHuman rigs in `data/looks/humanoids.json` (dark violet shadow-silk + silver masks — immediately solves House Drath across BOTH Root-Maw and Sylvaris!).
    - `crystal_spider`: faceted crystal recolour/variant of the spider rig (`ag.py variant --recolour` + glowing carapace).
  - **Bespoke AssetGenerator / Creature silhouettes (high payoff):**
    - **Bark-Warden & Thorn-Warden Briarsong** (gnarled silver-bark treant with amber sap veins — reusable across Emerald Reach).
    - **Spore-Maw Myconid & The Mycelial Leviathan** (bioluminescent gill-cap stalker & massive rooted fungal colossus).
    - **Mind-Leech** (floating translucent lantern-tentacle outsider) and **The Root-Maw Sovereign** (coiled giant serpent/anaconda rig — shares articulated-tail tech with `creature_high_hierophant_ssketh.glb`!).
- **Seeded Boss Drops to Author in `data/loot.json` (currently 0/4):**
  1. `thorn_warden_briarsong` (Lv 31): *Heartwood Bow of the Weeping Bough* (`ilvl 32`, rare longbow, `under_roots` / nature proc).
  2. `arch_weaver_vexis` (Lv 35): *Shadow-Vein Silk Robes* (`ilvl 36`, rare cloth chest, `dusk_vein_siphon`) & *Drath Signet Ring* (`ilvl 36`, rare ring).
  3. `mycelial_leviathan` (Lv 38): *Mantle of the Abyssal Gill* (`ilvl 39`, exquisite cloak, `spore_maw_leech`) + ***Tears of the Deep Root*** (Druid/Sylvan relic reagent).
  4. `root_maw_sovereign` (Lv 40): *Coiled Fang Band* (`ilvl 41`, exquisite ring/belt, `root_anchor`).
- **Quests & Class Relics:**
  - Gives **Morrow Post** (`morrow`) and **Vael-Root** (`vael_root`) — both currently sitting at **only 1 Lv 1 quest each**! — a gripping Lv 25–38 multi-quest arc tying together Morrow's night school, Whisper-Bough, and House Drath!
  - Wires directly into **Druid** (*Heartbranch of the First Canopy*) and **Ranger** (*Wind-String & Briar-Fang*) Stage 45 `explore: root_maw_abyss` Relic steps (`data/quests.json`).
  - *Naming note:* Clarify/distinguish `arch_weaver_vexis` (House Drath leader in Root-Maw Lv 35) from `Siphon-Lord Vexis` (named in Sylvaris's `against_the_current` Lv 28 quest) — either make them the same recurring Drath antagonist who flees Sylvaris's gorge down into the Root-Maw (awesome continuity!), or give Sylvaris's siphon-lord a distinct name!

---

## 6. Phased Build Roadmap

1. **Stage 1 — Chasm Rim & Descending `Warren` Blockout:** Add `root_maw_abyss` to `map.json` (`[8760, 1420]`), build the 4-tier descending `Warren` + `Walkway` hanging root-bridges + flooded basin `StillWater` & waterfalls + separate Sovereign outer arcade; verify `walk_authored_wings` & fall-recovery shelves.
2. **Stage 2 — Bioluminescent Dressing & Moth-Dust Mechanisms:** Author amber-sap / violet-vein props, giant glowing shelf-fungi, `Mechanism::key_source` moth roosts + uncurling bough shortcuts, `Mechanism::barred` wicker return wickets, and back exit shaft.
3. **Stage 3 — House Drath Humanoids, Bespoke Creatures & Seeded Loot:** Add `house_drath` Umbral outfits to `humanoids.json`, build bespoke Treant / Myconid / Leviathan / Sovereign rigs, populate `encounters.json` (lazy camps + 6 `Camp::named` rares + spiral patrols), and author all 4 bosses' seeded drops.
4. **Stage 4 — Morrow / Vael-Root Quest Spine & Visual QA:** Add Lv 25–38 quest arc with the Singers vs. Rival Umbral House choice + Whisper-Bough green-shoot world payoff + 1 Morrow daily bounty, calibrate lighting/paint-overs via `verify.py`, and verify co-op & save/reload.

---

## 7. Open Design Questions

1. **Vexis continuity:** Should *Siphon-Lord Vexis* in Sylvaris (Lv 28) and *Arch-Weaver Vexis* in Root-Maw Abyss (Lv 35) be explicitly written as the **same recurring House Drath villain** (escaping Sylvaris's pumping hall down into her Under-Roots stronghold), or renamed to avoid accidental duplication?
2. **Abyss falls:** Should slipping off a Hanging Root-Bridge be lethal, or drop the player cleanly onto a misty catch-water pool / mossy shelf below (with a safe swim/walk-out ladder) so solo exploration feels daring rather than punishing?
3. **Hostile vs. Neutral Drath for Umbrals:** Should `house_drath` attack everyone equally (rogue expansionists even Nyx-Vael resents), or tolerate Umbral characters wearing a `Drath Signet Ring` / *Borrowed Stature*?
