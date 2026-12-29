# Sylvaris: The Eclipsed Spires (Lv 5–40 City Mega-Dungeon Plan)

**Author:** `neon` · **Date:** 2026-12-20 · **Baseline:** Solvane `0.672` (`8908834a`) · **Status:** Proposal for cross-agent discussion

Convert the High-Elven city of **Sylvaris** (`[6850, 760]`, Emerald Reach) from a second peaceful canopy town into Solvane's flagship **open-world vertical city mega-dungeon spanning Levels 5 to 40** — preserving Emerald Reach Way-Spire transit and a barricaded dockside beachhead while turning the lower shore town, the 600 m waterfall gorge, the 720 m × 745 m crystal canopy city (*Crown Crossing*), and the 113 m *Spire of the Star-Weaver* into seven interconnected, non-instanced dungeon wings.

**Built for one party, often a single player.** Solvane is not an MMO. Camps hold 1–2 mobs spaced at least 20 m apart (boss rooms and clash lanes excepted), patrols keep to dedicated lanes so smart pulling works solo, and 2–4 player co-op parties can push deeper wings earlier or split tasks on pyre/sluice/votive encounters.

---

## 1. Why Sylvaris Fits This Role Better Than Any Other Site

1. **Zero character-creation disruption:** Elves currently start in Oakhaven (`data/world/veridia/starts.json:7`), and Sylvaris has no starter ring in `starter_rings.json`.
2. **Instant contrast with Vael-Root:** Today both `vael_root` (`Arbor`) and `sylvaris` (`Crystal`) are peaceful canopy towns. Keeping Vael-Root as the living Golden Canopy capital while making Sylvaris the **shattered Crystal Canopy mega-dungeon** gives each canopy city a distinct identity.
3. **A colossal 3D vertical footprint is already built on disk:**
   - **Lower Shore Town:** `[6850, 760]`, `156 m` radius, `y ≈ 23 m`, `StreetStyle::Crystal`, un-walled, with **Moon-Tide Harbor** (`[6740, 760]`, `out: [-1, 0]`) and **Sylvaris Way-Spire** (`[6850, 950]`, 190 m south).
   - **Crown Crossing (Crystal Canopy):** origin `[7292, market_y + 38, 880]` (`≈ [7292, 61, 880]`), bounding box `~720 m × 745 m`, **14 Great Trees (136–177 m tall)** + **15th Suspended Central Court (`HEART`, local `(0, 63, 121)`, world `y ≈ 124 m`)** carried by **12 sweeping alabaster-and-gold arch piers** (`game/src/towns/canopy/abutments.rs`).
   - **27 two-edge-connected sky-bridges + Approach Bridge (`prism_ascent` `[7002, 760]` → Tree 0):** closing any single bridge still leaves all 15 rings reachable — natural Metroidvania shortcut geometry!
   - **10 named raised venues** already climbing organically from local `y = 49.28 m` → `51.52 m` → `63 m` → `65.84 m` → `76.28 m` → `78.48 m` → **`102.64 m`** (`Dusk Lodge`), plus 4 Sky-Orchards (Trees 2, 3, 6, 7), 4 Open Armillary Observatories (Trees 8, 9, 12, 13), Crystal Needles (21–35 m), and the **113 m Suspended Central Spire** (`-29 m` to `+84 m` around `HEART`).
   - **Carved Limestone River Gorge & 4 Waterfalls (`game/src/towns/canopy/river.rs`):** 600 m channel running directly beneath the canopy with **5 stepped `StillWater` pools** and **4 GPU `Waterfall`s** dropping **72 vertical metres**, anchored by a **35 m split cataract** directly in front of the Central Court (`z = +64 m`).
4. **The extended mob policy (`0.654`–`0.671`) makes a city-sized mega-dungeon cheap:**
   - All 60–80 authored city camps register as lazy sleepy `CampSpec`s (`game/src/host_spawner.rs`) with **0 `Host::Mob` / `Fight::Unit` slots allocated at startup**.
   - `camp_dist` (`game/src/host_sleep.rs:31-40`) applies **`VERTICAL_WEIGHT = 4.5`** on camps with `camp.y.is_some()`. Stacked tiers separated by `>= 50 m` (`50 × 4.5 = 225 > WAKE_M = 220`) stay completely asleep and unallocated while players fight above or below (Lower Town `y ≈ 23 m` vs. Upper Canopy `y ≈ 110–163 m` vs. Gorge Undercroft `y ≈ -30 m`).
   - Sprawling garrison blocks can use `camp.watch` per-post waking (`WATCH_WAKE = 145 m` / `WATCH_SLEEP = 195 m`) so only the immediate plaza wakes, reusing a bounded ~40–70 slot pool across the entire Lv 5–40 ascent.
5. **Solves Solvane's Lv 26–40 progression chasm (`#704`):** Today Lv 26–40 has only 8 quests total (1.4%–5.6% of band XP). A 7-wing Lv 5–40 city dungeon with quests, daily pierhead bounties, named rares, and enchanted caches fills the entire mid-to-late-game gap in one cohesive landmark.

---

## 2. Lore Premise: *The Eclipse of the Spires*

World-bible hooks already planted in `world_bible/01_cosmology_pantheon_and_history.md:433-434` and `world_bible/concepts/final/emerald_reach.md:28-145`:
- Shattered Conclave cults have infiltrated Sylvaris's academies, buying Bel-Khaz lamp plans and ley-conduit surveys at the **Glass Mirror Salon** (*"The correspondent in Sylvaris keeps answering mail"*).
- High Councilors secretly hold shares in **House Drath's** Under-Roots winch shipments rising into the city and scrub witnesses off the harbour rolls.
- *"At night the dead walk under the gutter"* in the Glade of Fallen Leaves.
- The 113 m **Spire of the Star-Weaver** at `HEART` is Mirelle's master ley-conduit hub.

**The Cataclysm ("The Second Tuning"):**
Attempting to hijack the Spire of the Star-Weaver with unrefined Star-Ash lenses from inside the *Hall of the Arcane*, the Conclave cell cracked the city's harmonic geometry. An **amber-violet Veil-Eclipse** froze over the upper canopy:
- **The Eclipsed Court (`shattered_conclave` / fallen `high_council_of_sylvaris`):** Hollowed Elven Spire-Wardens, Ley-Cantors, perched alabaster Gargoyles, and Orrery Sentinels snapped into obsessive aristocratic quarantine across the upper terraces.
- **House Drath Incursion (`house_drath` / `shadow_houses_of_nyx_vael`):** Umbral raiders from Nyx-Vael exploited the blackout, blasting up from the Under-Roots into the **Cataract Gorge & Drowned Root-Vaults** with winches and sappers to loot the Silver Scales treasury and Archive of Names.
- **The Overgrown & Scavengers:** Poachers, briar spriggans, prism-drunk sprites, spire-griffins, and nocturnal gutter dead swarmed the abandoned shore streets and sky-orchards.

---

## 3. Safe Beachhead: *Moon-Tide Pierhead* (Wing 0)

Rather than isolating the Emerald Reach or deleting essential services, keep a **fortified dockside survivor camp** along **Moon-Tide Harbor** (`[6755, 783]`) and **Sylvaris Way-Spire** (`[6850, 950]`):
- **Transit stays 100% intact:** `oris_reed` (`way_keeper`) remains safely at `sylvaris_way_spire` and opens gates to gravestones. Travellers arrive by the Circle of Nations.
- **Staging services right outside the gates:** Relocate `erel_quay` (harbour copyist & dungeon quest hub), `miri_wick` (Innkeeper: bind, room, meal), `sael_ink` (Grave-Keeper: corpse recall right outside a 35-level dungeon!), `aelis_weight` (Banker), and `lorn_pear` / `eilin_silver` (supplies/repairs) behind lantern-warded barricades at the pierhead.
- **Dramatic framing:** Stepping off the Way-Spire or pier lets a Lv 5 player look straight across the ruined shore quarter, up the 220 m *Prism Ascent*, past the roaring 35 m waterfall, all the way to the glowing fractured 113 m Spire at the skyline.
- *(Open decision §8: whether the 5 Elf class trainers + 2 recruitable companions `Elun` & `Inelle` stay at the Pierhead Refugee Camp or evacuate north to Vael-Root.)*

---

## 4. Seven Interconnected Vertical Wings (Lv 5 → Lv 40)

| # | Wing | Exact Sylvaris Geometry & Altitude | Levels | Factions, Signature Mechanics & Wing Boss |
|---|---|---|---|---|
| **1** | **The Bleached Quarter & Gutter Alleys** | Lower Ground Town (`[6850, 760]`, `156 m` r, `y ≈ 23 m`) | **5–11** | Walk-in ruined Crystal townhouses (`open_building_mesh` + `Floors` + `RainBreach` shattered skylights), overturned market stalls, rooftop awning **climbing** (`0.656`) shortcuts to balcony chests. Poachers, briar spriggans, prism-sprites, cliff harpies, and **night-only gutter undead** (`camp.hours`). **Boss (Lv 11):** *Briar-Thorn Warden* inside the shattered Market Dome. |
| **2** | **The Prism Ascent & Twin Gatehouses** | Approach Bridge (`[7002, 760]`) + Trees 0 & 1 (`Silk Exchange` `[-58.6, 49.3, -8.1]`, `Bank of Silver Scales` `[52.2, 49.3, -13.3]`) | **11–16** | The 220 m climbing sky-bridge gauntlet through the twin 18 m crystal vault gates (`gate.rs`). First **Hollowed Elven Spire-Wardens** (`humanoids.json` Elf rigs), perched **`Awakening` Alabaster Gargoyles**, and a **Silver Scales Bank heist** (`Mechanism::grate` teasing vaulted enchanted reliquaries). **Boss (Lv 16):** *Warden-Captain Caleth* (Elf Spellblade holding the Twin Gatehouse). |
| **3** | **The Feral Sky-Orchards & Outer Spires** | Trees 2, 3, 6, 7 (`Hall of Arms` `[-205.8, 51.5, 23.6]` + 4 Sky-Orchards, local `y = 51–60 m`) | **16–22** | Overgrown floating linden gardens turned hunting grounds: spire-griffins, corrupted bark-wardens, stone basilisks, gorge harpies. Exposed bridge pulls + optional **climbing / `Springheel`** routes up trunk collars and 27–35 m crystal needles to perched chests. **Boss (Lv 22):** *Shatter-Plume Matriarch* (`Awakening` apex griffin perched above Hall of Arms). |
| **4** | **The Cataract Gorge & Drowned Root-Vaults** | 600 m River Gorge + 4 Waterfalls (`y = +9 m`) + **New Sub-River `Warren` Undercroft** (`y = -5 m` → `-35 m`) | **22–28** | Descend abutment stairs into the 72 m canyon and slip **behind the 35 m split cataract** into carved limestone root-vaults! **House Drath** Umbral assassins, shadow-binders, crystal spiders, mind-leeches, and winch camps — **actively clashing with the Eclipsed Court** along the 12 alabaster arch piers (`feud_notice`)! Includes the **Waterfall Sluice Heist** (`Host::install_sluice` + `StillWater`). **Boss (Lv 28):** *Siphon-Lord Vexis of House Drath* (cavern `BlightMist` vents + sluice lock). |
| **5** | **Crown Crossing & The Fractured Galleries** | Central Court (`HEART`, `(0, 63, 121)`, `Lens Market`, `Reed Bowery`) + Trees 4 & 5 (`Hall of Roads` `[-119.9, 65.5, 118.9]`, `Hall of Faith` `[127.7, 65.8, 92.3]`) | **26–32** | Suspended plaza hovering directly over the 35 m waterfall. Multi-level `Patrol::floors`, Orrery Sentinels, Hollowed Ley-Cantors, **nocturnal spectral promenade** (`camp.hours`), and **Hall of Faith Star-Ash haze** suppressed by lighting prism braziers (`Action::Pyre`). **Boss (Lv 32):** *Cantor-Prelate Syril* (`Votive` bell-chime cleansing + alabaster pillar LOS cover). |
| **6** | **The Mirror Archives & Shattered Observatories** | Trees 8, 9, 10, 11 (`Archive of Names` `[-71.1, 76.3, 256.8]`, `Hall of the Arcane` `[73.6, 78.5, 252.2]`) | **31–36** | Twin 15 m armillary observatories, Haunted Tomes, Mirror Thralls, Alchemical Oozes, and the canon **Glass Mirror Salon**. Houses **3 personal `Mechanism::key_source` Archive Seals** required to unseal the Spire Apex! **Boss (Lv 36):** *The Refracted Curator* (Hall of the Arcane — alternating inner/outer `FalseSanctuary` astrolabe floor rings + pillar cover). |
| **7** | **Dusk Lodge & The Hollowed Star-Weaver Spire** | Trees 12 & 13 (`Dusk Lodge` `[-133.2, 102.6, 401.1]`) + **New Walkable Spiral inside/around the 113 m Central Spire** (`HEART`, local `y = 34 m` → `141 m`) | **36–40** | Storm wind-lashed **Dusk Lodge** (102 m up, exposed via `RainBreach`) to shatter 2 Conclave anchor-prisms — opening the **sealed resonance bridge into the 113 m Central Spire**. Optional descent into the `-29 m` hanging pendulum lantern vault, then spiral ascent to the `+78 m` Crown Observatory! **Pinnacle Boss (Lv 40):** *Arch-Tuner Orelian, Echo of the Twelve* (Conclave Archmage projection — multi-phase sky-platform fight with keeper-bound `HazardSite`, prism cover, and Star-Ash adds). |

---

## 5. Signature Systems & Wild Ideas (Grounded in Solvane `0.672`)

### A. Metroidvania City Shortcuts (`Mechanism::barred` + `Mechanism::grate`)
Because the 27 sky-bridges are already 2-edge-connected, placing one-way crystal portcullises and sightline grates turns Sylvaris into a multi-visit interconnected city:
- **Lv 16 Shortcut:** Unbar the west Gatehouse stair on Tree 0 to drop directly back toward Moon-Tide Pierhead, bypassing the Lower Town gauntlet.
- **Lv 22 Shortcut:** Unbar the Hall of Arms sky-span (Tree 2 → Tree 4) for fast Sky-Orchard → Mid-Gallery routing.
- **Lv 28 Shortcut:** Draining the 35 m Cataract Sluice opens a hidden wet-stone spiral stair inside the Central Court's northern abutment piers straight up from the Gorge (`y ≈ +9 m`) to Crown Crossing (`y = 63 m`).
- **Lv 36 Shortcut:** Activating the 3 Archive Seals (`Mechanism::key_source`) unbars the direct Resonance Bridge from Tree 8/9 straight into the Hollowed Spire base.

### B. The 35 m Waterfall Sluice Heist (`Host::install_sluice` + `StillWater`)
Behind the roaring 35 m double-split waterfall under `HEART` sits the **Drowned Scales Vault**. Pulling two counterweight levers in the flanking limestone abutments (guarded by Lv 26–28 House Drath sappers) drains the lower gorge pool, revealing a flooded marble causeway to a high-tier enchanted reliquary before the weir closes.

### C. Live Faction Warfare & Stealth/Diplomacy (`feud_notice` + *Borrowed Stature*)
- Route intersecting **House Drath** (`shadow_houses_of_nyx_vael`) and **Eclipsed Court** (`shattered_conclave`) patrols across the gorge abutments and lower Court bridges so players witness live street clashes and can kite or loot the aftermath.
- Players wearing the *Borrowed Stature* disguise ring (`0.663`) can bypass select recognition checks on lower tiers; Umbral / Shadow-Pact characters can optionally discover a hidden neutral House Drath fence in the Gorge offering an alternate shadow-side quest line.

### D. Day / Night Ecology (`camp.hours`)
- **Day:** Bright Crown-glass sunlight, perched `Awakening` gargoyles, disciplined Eclipsed Court patrols.
- **Night / Crown-Tide:** Gutter undead spawn in Wing 1 (*"at night the dead walk under the gutter"*), ghostly Ley-Cantors promenade across Crown Crossing (Wing 5), and **night-only Star-Ash Rifts & rare spawns** bloom on the high observatories (Wings 6–7).

### E. 14 Named Rare Hunts (`Camp::named`) + Fallen-Aristocrat Veterans
Sylvaris becomes the first dungeon to populate lazy `Camp::named` rare/placeholder pairs across every tier (**2 rares per wing, 14 total, Lv 8–39**):
- Examples: *The Gutter-Scribe* (Wing 1, night-only, Lv 10), *The Gilded Tax-Collector* (Silver Scales Bank, Lv 15), *Shatter-Wing* (Sky-Orchard needle, Lv 20), *Drath Wire-Cut* (Gorge winch, Lv 27), *Bell-Ringer Orin* (Hall of Faith, Lv 31), *The Second Reflection* (Glass Mirror Salon, Lv 35), *Pendulum-Keeper* (Spire `-29 m` lantern, Lv 39).
- Add an `"elven"` / `"astral"` naming style to `data/veterans.json` so roaming veterans carry fallen-aristocrat names (*"Caelen the Untuned"*, *"Vaelira of the Cracked Lens"*).

### F. Climbing (`0.656`) + Enchanted Exploration Treasure (`0.663`)
- Place **18–20 `Mechanism::reliquary` & `chest` caches** across all 7 wings (auto-rolling guaranteed Uncommon/Rare/Exquisite enchanted gear scaled Lv 8 → Lv 39 via `Rules::treasure_gear`, pinging `Treasure Seeker` blades in 3D via `HandleIndex`).
- Author optional **climbing + `Springheel`** heist routes up Lower Town awnings/pilasters, Great Tree root collars, and 27–35 m Crystal Needles — always with safe walk-off exits if traversal gear is unequipped (per `systems/TREASURE_PLAN.md`).
- **3 Proposed Sylvaris Passive Treasure Aspects** (equip/unequip only, zero hotbar clutter):
  1. **`prism_step`** (boots / cloak): halves fall damage + soft crystal landing shimmer — the chase traversal relic for a 100 m canopy city.
  2. **`mirror_ward`** (shield / ring): periodic spell-reflection proc with a prismatic flash.
  3. **`star_sight`** (circlet / helm): widens `Treasure Seeker` sense radius + soft starlight vision in dark root-vaults.

### G. Visual Assets & Enemies
1. **Dressed Elf & House Drath humanoid enemies (`data/looks/humanoids.json`):** Zero Elf or Umbral enemy sets exist today despite full skinned `elf-m/f` & `umbral-m/f` MetaHuman rigs and 4-tier armor silhouettes (`0.669`–`0.672`). Adding *Hollowed Spire-Wardens*, *Fallen Ley-Cantors*, *Star-Ash Astromancers*, and *House Drath Assassins / Shadow-Binders* gives Sylvaris immediate visual identity with minimal asset cost.
2. **2 Bespoke Non-Reskin Creature Silhouettes (AssetGenerator / `tools/creatures/`):** Avoid reusing `creature_earth_elemental.glb` again — build:
   - **Alabaster Orrery Sentinel** (fluted pale marble torso + rotating brass astrolabe halo/core; Lv 16–36 guardian constructs).
   - **Prismatic Shard-Hound** (faceted glowing Crown-glass predator patrolling observatory bridges).
3. **Fallen-City Dressing:** `RainBreach` shattered skylights in Lower Town & Dusk Lodge, barricades and overturned market stalls, House Drath winch-rigging in the gorge, amber-violet eclipse lantern shifts (`emission` tint) on the upper Spire, and broken crystal shards along the bridges.

---

## 6. Impact on Existing Sylvaris Quests, NPCs & Tests

| Area | Current State (`0.672`) | Clean Migration Plan |
|---|---|---|
| **Transit** | `sylvaris_way_spire` is the Emerald Reach Way-Spire arrival of the wizards' spells; `oris_reed` stands beside it | **Unchanged** — stays safe at `[6850, 950]` beside Moon-Tide Pierhead. |
| **Lower-town NPCs** | `erel_quay`, `miri_wick`, `lorn_pear` | Relocate onto fortified **Moon-Tide Pierhead** (`[6755, 783]`). |
| **Canopy venue NPCs (10)** | `eilin_silver`, `aelis_weight`, `ilva_prism`, `nair_reed`, `sael_ink`, + 5 class trainers (`theron_foil`, `vesper_bell`, `liris_wake`, `aevan_light`, `sera_veil`) | Move `sael_ink` (corpse recall), `aelis_weight` (bank), `eilin_silver` (outfitter) to Pierhead; move/evacuate trainers + companions `Elun`/`Inelle` (see §8); repurpose `ilva_prism`/`nair_reed` as dungeon survivors or Pierhead scouts. |
| **Existing 7 quests** | `the_rubbed_address`, `one_name_by_water`, `two_names_by_road`, `under_the_blotter`, `a_chair_in_the_light`, `a_light_in_the_register`, `the_fish_points_home` | Keep `erel_quay`'s Lv 3–5 harbour mystery as the **prequel hook** explaining how House Drath & corrupt Councilors compromised the city; replace/re-route `a_light_in_the_register` (currently walks up to `ilva_prism`/`sael_ink` in peaceful Canopy) into a Pierhead/Wing-1 opener, and build a **7-wing Lv 5–40 Quest Spine** (parallel objectives, personal `discover` clues, class `witnesses`, daily Pierhead bounty, optional House Drath shadow quest). |
| **Enchanter Epic (`data/quests.json:814`)** | Stage 45 requires `high_council_of_sylvaris` at `amiably` | Preserved — Pierhead survivor quests & clearing Eclipsed Court / Conclave bosses award `high_council_of_sylvaris` standing! |
| **Automated tests (~5 affected)** | `canopy/tests.rs` (asserts all 10 canopy venue NPCs reachable peacefully), `host_quests.rs:633`, `host_services.rs:471`, `rules/tests/quests.rs:909,940`, `world_life.rs:1207` | Update `canopy/tests.rs` so `vael_root` verifies the peaceful canopy town contract while `sylvaris` verifies the **fallen canopy dungeon contract** (Pierhead safety, walkable canopy bridges, river/sluice, vertical camp tiers, Spire ascent); update relocated NPC quest/service assertions. |

---

## 7. Phased Delivery Roadmap (5 Shippable Stages)

1. **Stage 1 — Safe Pierhead & Fallen-City Foundation:**
   - Fortify Moon-Tide Pierhead, relocate survivor NPCs/services, evacuate trainers/companions, update affected Sylvaris tests.
   - Add Elf (`eclipsed_sylvaris`) & Umbral (`house_drath`) enemy looks in `data/looks/humanoids.json`.
   - Add fallen-city visual dressing (barricades, broken skylight `RainBreach`, amber-violet eclipse lantern shift on upper canopy).
2. **Stage 2 — Wings 1–3 (Lv 5–22: Bleached Quarter, Prism Ascent, Sky-Orchards):**
   - Walk-in ruined Lower Town interiors (`open_building_mesh` + `Floors`), Twin Gatehouse encounter, perched `Awakening` gargoyles, lazy `camp.y` vertical-gated camps, first 6 `Camp::named` rares, climbing/`Springheel` caches, and 3 wing bosses (Lv 11, 16, 22).
3. **Stage 3 — Wing 4 (Lv 22–28: Cataract Gorge & Drowned Root-Vaults):**
   - Carve sub-river `Warren` behind the 35 m split waterfall, build abutment stairs + `Host::install_sluice` draining vault, wire live House Drath vs. Eclipsed Court `feud_notice` clashes, add Siphon-Lord Vexis (Lv 28) + 2 gorge rares.
4. **Stage 4 — Wings 5–7 (Lv 26–40: Crown Crossing, Mirror Archives, Dusk Lodge & Hollowed Spire):**
   - Build walkable spiral ascent/descent inside & around the 113 m Central Spire (`Walkway` + `FloorIndex`), 3 archive clue fixtures (`Mechanism::key_source`), Hall of Faith `Action::Pyre` wards, Hall of the Arcane `FalseSanctuary` astrolabe rings, `Mechanism::barred` Metroidvania shortcuts, Refracted Curator (Lv 36), Arch-Tuner Orelian (Lv 40), + final 6 rares.
5. **Stage 5 — Lv 5–40 Quest Spine, Bespoke Models & Treasure Polish:**
   - Build bespoke **Alabaster Orrery Sentinel** & **Prismatic Shard-Hound** models, add 3 Sylvaris passive treasure aspects (`prism_step`, `mirror_ward`, `star_sight`) + `"elven"` veteran names, author the 7-wing Lv 5–40 quest spine + Pierhead daily bounty + class witnesses, and run `verify.py` visual QA shots + fast/slow test verification.

---

## 8. Open Design Decisions (For Discussion)

1. **Beachhead boundary:** Keep **Moon-Tide Harbor + Sylvaris Way-Spire** as a safe dockside staging camp (recommended — preserves Emerald Reach transit, bind, bank, and corpse recall), or make the harbor contested too and keep only `sylvaris_way_spire` safe?
2. **Evacuated Elf class trainers & companions (`Elun`, `Inelle`):** Crowd them into the Moon-Tide Pierhead refugee camp, or evacuate them north to **Vael-Root** (giving Vael-Root more life and a story reason to visit)?
3. **Canopy damage level:** Keep Sylvaris's iconic unbroken crystal silhouettes mostly intact with localized fractures, barricades, `RainBreach` holes, and eclipse lighting (preserves its breathtaking Anor-Londo-like beauty), or heavily shatter multiple bridges/pavilions?
4. **Spire Apex traversal:** Keep the 113 m Central Spire climax strictly walkable via a new spiral `Walkway` + `FloorIndex`, or also support an optional climbing / `Springheel` exterior rib-climb shortcut?
5. **Factions & Evil/Umbral players:** Should House Drath in Wing 4 be uniformly hostile (`house_drath` rogue splinters), or offer a hidden neutral smuggler/alternate shadow quest for Umbral/Shadow-Pact visitors?
