# *The World of Solvane* — Master World Bible Index & Canonical Spine

> **Single Source of Truth** for Engineering, Character Tech, Art Direction, Level Design, Quest/Narrative, and Systems Agents building **Solvane** — an original, classic-*EverQuest*-inspired high-fantasy RPG for **solo players and 1–4 player co-op** (not an MMO), built on Arnd's own Rust engine [`ArndRosemeier/Engine`](https://github.com/ArndRosemeier/Engine) and grounded on the [`ArndRosemeier/Actors`](https://github.com/ArndRosemeier/Actors) character baseline (with room to extend it).

---

## 1. World Bible Chapters

| Chapter | File | Primary Scope & Owned Truths | Primary Consumers |
| :---: | :--- | :--- | :--- |
| **01** | [`01_cosmology_pantheon_and_history.md`](./01_cosmology_pantheon_and_history.md) | **The Loom**, Four Traditions of Magic, **Star-Ash**, **The Nine Thrones** pantheon, **Outer Veils** (Elemental & Divine Dominions), **The Four Ages** chronicle, Moon-Sundering & 612 AS crises. | Narrative, Quest Design, Cleric/Paladin Systems, Outer Veil & Planar Systems |
| **02** | [`02_peoples_classes_and_factions.md`](./02_peoples_classes_and_factions.md) | All **10 Playable Races** (culture, lifespans, capitals, Mixed Heritage / Crossbloods), all **14 Playable Classes**, canonical Race × Class matrix, multi-faction standing web (`/consider`). | Character Design, Class Identity, Faction & Quest Engineering |
| **03** | [`03_world_gazetteer_and_dungeons.md`](./03_world_gazetteer_and_dungeons.md) | **4 Continents (+ The Under-Roots)** across 30 playable zones, travel networks (**Way-Spires**, Druid Circles, ships), Lv 1–10 starting paths, and all **10 Signature Open Dungeons** (Lv 8–60). | Level Design, World-Building, Zone Progression, Encounter Design |
| **04** | [`04_bestiary_threats_and_systems.md`](./04_bestiary_threats_and_systems.md) | Living ecosystems, `Actors` fauna/mounts, **7 Skeletal Undead palettes**, `giant` & `blight` deforms, threat families, nocturnal/Star-Ash danger, travel, Solo & Small-Group (1–4) combat/death/corpse, crafting, and Soulbound Relics. | Gameplay Systems, AI/Encounter Engineering, Economy & Progression |
| **05** | [`05_visual_art_and_engine_direction.md`](./05_visual_art_and_engine_direction.md) | **"Grounded Next-Gen High Fantasy"** PBR & lighting rules, **Engine target & pipeline**, **The Pale Crown** sky law, biome/city color scripts, 10-race shader & scale bible, 7 skeletal palettes, AAA extensions beyond `Actors`, environmental archaeology & HUD/camera philosophy. | Art Direction, Lighting, Shaders, Character Tech, UI/UX |
| **06** | [`06_classes_abilities_and_procedural_loot.md`](./06_classes_abilities_and_procedural_loot.md) | Full **14-Class Ability Kits** (solo-viable loops & 1–4 player Trinity+ synergies), **Loom-Forged Procedural Loot Engine** (5 rarity tiers *Common → Mythic/Star-Forged*, biome/faction-biased affixes, procedural aspects, salvage/reforging, and Seeded Boss/Epic Archetypes). | Class Design, Combat Engineering, Economy, Loot & Itemization |
| **07** | [`07_histories_of_places.md`](./07_histories_of_places.md) | **Tivik's Histories of Places**: the long history of every Veridian region and place of note, the far-shore capitals and dungeons, and the Four Ages, in the voice of the Grand Athenaeum's historian. Source of the game's `histories.json` (`tools/build_histories.py`). | Lore, Quest & Dialogue Writing, UI Text |
| **08** | [`08_the_loom_key.md`](./08_the_loom_key.md) | **The Loom-Key**: the big story from level 5 to the first realm beyond the Veil, with its secret, its seven chapters and what is built. Holds the twist. | Quest & Dialogue Writing, Endgame |

### Beyond Veridia

These three chapters set the design direction for future lands in 612 AS. Each journey starts with a small local mystery a lone traveler can pursue. Friends and companions are optional throughout. Chapters 01–06 and the game data remain authoritative for existing lore and rules.

| Journey | First clue | Final design |
| --- | --- | --- |
| East | Why does a dead tree still get more letters than any street in Sylvaris? | [The Emerald Reach and the Under-Roots](./concepts/final/emerald_reach.md) |
| South | Two fires guide the fishing boats home. Who lit the third? | [The Ashen Archipelago and the Verdant Rim](./concepts/final/ashen_archipelago.md) |
| North | A child counts an extra four people on a road sealed under the ice. | [The Frozen Crown](./concepts/final/frozen_crown.md) |

<details>
<summary>Original proposals and editorial choices</summary>

The deciding questions were what a traveler could discover by looking, how a solo player could recover from a mistake, and what would be different on the road home.

| Land | Claude | Astra | Neon | Editorial decision |
| --- | --- | --- | --- | --- |
| East | [Stacked habitats](./concepts/continents/emerald_reach.md) | [Morrow and the lamp school](./concepts/astra/emerald_reach.md) | [Secret trade and the threatened canopy](./concepts/neon/emerald_reach.md) | A wooden fish carries letters between layers. Following the post works in either direction and gives the people below a reason to investigate on their own. |
| South | [The drowned colonies](./concepts/continents/ashen_archipelago.md) | [The floating Acre](./concepts/astra/ashen_archipelago.md) | [The quarantine and rival claims](./concepts/neon/ashen_archipelago.md) | Sell the right to extinguish a beacon. The player can test the bidders’ promises by piloting the same channel at both tides. |
| North | [The thaw](./concepts/continents/frozen_crown.md) | [The long supper](./concepts/astra/frozen_crown.md) | [The suspended battle](./concepts/neon/frozen_crown.md) | Follow the road under the ice to learn who was left behind. Rescuing a street stays possible under every allegiance. |

See also the [original overview and concept maps](./concepts/continents/README.md). Use the [current travel data](../data/world.json) to trace the ship routes.

</details>

---

## 2. Canonical Spine — Locked World Constants

Every agent, tool, shader, zone blockout, and quest script **must** adhere to the constants below. Do not invent competing spellings, alternate moon motifs, or out-of-band races/classes without updating this spine first.

### 2.1 Core Identity & Technical Anchors

| Invariant | Canonical Value | Governing Chapter |
| :--- | :--- | :--- |
| **World Name** | **Solvane** (Center-Knot of **The Loom**) | [Chapter 01](./01_cosmology_pantheon_and_history.md) |
| **Playable Era & Year** | **Age IV — The Frontier Age**, Year **612 AS** (*After Sundering*) | [Chapter 01](./01_cosmology_pantheon_and_history.md) |
| **Signature Sky Motif** | **The Pale Crown** — shattered second moon in **tilted orbital perspective** (fractured lunar core + sweeping silver-white debris arc). **NEVER** a flat Saturn-eclipse ring or cartoonish radial beam. | [Chapter 01](./01_cosmology_pantheon_and_history.md) / [Chapter 05](./05_visual_art_and_engine_direction.md) |
| **Nocturnal Anomaly** | **Star-Ash** (lunar mineral fallout during Ashfall Showers; fuels Ley-Arcana, triggers **Ashen Blight**, empowers **Hollowed Dead**). | [Chapter 01](./01_cosmology_pantheon_and_history.md) / [Chapter 05](./05_visual_art_and_engine_direction.md) |
| **Visual Mandate** | **Grounded Next-Gen High Fantasy** — physically calibrated PBR, dynamic GI, true pitch-dark frontier nights (`2400K–2800K` firelight vs. `6500K–8000K` moonlight), zero mobile-game neon VFX or 2D diorama shortcuts. | [Chapter 05](./05_visual_art_and_engine_direction.md) |
| **Engine & Toolchain** | [`ArndRosemeier/Engine`](https://github.com/ArndRosemeier/Engine) (Rust + `wgpu`) runs the game. Characters come from `Actors` as glTF; props, creatures and tiles from [`ArndRosemeier/AssetGenerator`](https://github.com/ArndRosemeier/AssetGenerator) (`.glb` / `.fmpk`). Co-op runs through [`ArndRosemeier/gamehub`](https://github.com/ArndRosemeier/gamehub) (host-authoritative relay). No Unreal Engine. | [Chapter 05 §0](./05_visual_art_and_engine_direction.md#0-engine-target--asset-pipeline) |
| **Character Tech Baseline** | [`ArndRosemeier/Actors`](https://github.com/ArndRosemeier/Actors) (`hm08` CC0 mesh, `game_engine` UE rig, 3D bind-pose patterns, `MAX_HEAD_SCALE = 1.10`, `raceMix` `0..1`, 7 skeletal palettes, `giant` deform) — **starting head start, NOT a hard ceiling** (extended via bespoke dragon/golem/wraith rigs, planar shaders, and tiered Legendary/Relic VFX in Ch. 05 §4.7). | [Chapter 04](./04_bestiary_threats_and_systems.md) / [Chapter 05](./05_visual_art_and_engine_direction.md) |
| **Player Scale & Difficulty Model** | **Solo & Small-Group First (1–4 players)**; fixed-level world where **everything is soloable in principle** by out-leveling +3–6 levels with strong procedural gear & consumables. **Not an MMO:** single-player with optional 1–4 player co-op, no persistent shared server, no raids, no player-to-player market. Changing this means updating this spine first. | [Chapter 04](./04_bestiary_threats_and_systems.md) / [Chapter 06](./06_classes_abilities_and_procedural_loot.md) |
| **Loot Philosophy** | **Loom-Forged Procedural Loot Engine** with biome/faction-biased affixes, 5 rarity tiers (*Common → Mythic/Star-Forged*), procedural aspects, salvage/reforging, and **Seeded Boss/Epic Archetypes** — zero static loot tables or boss-camping spreadsheets. | [Chapter 04](./04_bestiary_threats_and_systems.md) / [Chapter 06](./06_classes_abilities_and_procedural_loot.md) |

---

### 2.2 The 10 Playable Races & Capital Cities

| # | `RaceId` | Display Name | Adult Height (m) | Capital City | Home Continent / Region | Signature Visual & Shader Anchor |
| :---: | :--- | :--- | :---: | :--- | :--- | :--- |
| 1 | `human` | **Human** | `1.55–1.95 m` | **Valenport**, **Oakhaven** | Veridia | Photorealistic skin calibration baseline; coastal limestone & northern pine-keep architecture |
| 2 | `elf` | **Elf** | `1.70–2.00 m` | **Sylvaris** | The Emerald Reach | Tall, slender, long up-and-back pointed ears, slow greying (`0.15`), faint moonlight eye sheen |
| 3 | `dwarf` | **Dwarf** | `1.25–1.45 m` | **Khaz-Dûrn** | Emerald Reach / Under-Roots (*Ironspine Gate*) | Broad heavy-boned barrel torso (`headScale 1.08`), ubiquitous braided beards (97% M / 12% F) |
| 4 | `halfling` | **Halfling** | `0.95–1.15 m` | **Brambleford** | Veridia | Compact, rosy-cheeked, frequent freckles, **oversized broad feet (`len 1.25, girth 1.15`)** |
| 5 | `sylvan` | **Sylvan** | `1.70–1.95 m` | **Vael-Root** | The Emerald Reach | **Bark-furrowed matte skin** (`0.78–0.94`) with mossy grooves & **two-sided seasonal living-leaf hair** |
| 6 | `giantkin` | **Giantkin** | `2.60–3.20 m` | **Kraghold** | The Frozen Crown | Towering colossus (`headScale 0.90`, `3.76×` Goblin height), stone-hued skin, **faceted mineral crystals** |
| 7 | `orc` | **Orc** | `1.80–2.10 m` | **Grom-Vash** | Veridia (*The Red Crags*) | Massive V-torso, saturated green/olive skin (ochre-brown SSS), **100% lower ivory tusks**, 70% warpaint |
| 8 | `goblin` | **Goblin** | `0.85–1.05 m` | **Cinderwick** | Ashen Archipelago (*Brass Quays*) | Smallest race (`headScale 1.10`), long simian fingers (`1.20`), **huge backlit horizontal bat-ears**, hooked nose |
| 9 | `drakeborn` | **Drakeborn** | `1.80–2.05 m` | **Solkara** | Ashen Archipelago (*Ember Terraces*) | **100% Voronoi scales** (dual roughness + pale belly), **100% horns**, **100% 6-bone tail**, **slit ember eyes** |
| 10 | `umbral` | **Umbral** | `1.65–1.90 m` | **Nyx-Vael** | The Under-Roots (*Obsidian Terraces*) | Gaunt pale subterranean frame, **depth-layered subdermal shadow veins** (budgeted emission), bright glowing eyes |

---

### 2.3 The 14 Playable Classes

| Archetype Pillar | Canonical Classes (14 Total) | Magic Tradition / Role Summary |
| :--- | :--- | :--- |
| **Frontline & Knights (3)** | **Warrior**, **Paladin**, **Shadowknight** | Pure martial mitigation (Warrior), Divine Grace plate tank (Paladin), Shadow & Hollowing dark knight (Shadowknight). |
| **Divine & Primal Healers (3)** | **Cleric**, **Druid**, **Shaman** | Premier Throne-bound healer (Cleric), Primal Sap/Star-Circle traveler & healer (Druid), ancestral spirit buffer/slower (Shaman). |
| **Scouts, Skirmishers & Hybrids (4)** | **Ranger**, **Rogue**, **Monk**, **Bard** | Wilderness tracker/archer (Ranger), stealth/lockpick DPS (Rogue), agile puller/martial artist (Monk), song-weaving utility hybrid (Bard). |
| **Arcane Casters (4)** | **Wizard**, **Magician**, **Enchanter**, **Necromancer** | Ley-Arcana burst & **Way-Spire** teleport (Wizard), Elemental Veil summoner (Magician), crowd-control/illusion master (Enchanter), Hollowed Dead summoner (Necromancer). |

---

### 2.4 The Four Continents (+ Under-Roots) & 10 Signature Dungeons

| Continent / Realm | Signature Biome & Lighting Mood | Capitals Located Here | Signature Open Dungeons (Lv Band) |
| :--- | :--- | :--- | :--- |
| **1. Veridia** *(The Sun-Lit Heartland)* | Misty pine highlands, golden river valleys, rain-slicked fens, red-crag steppes, sundered limestone coast. | **Valenport** (Human), **Oakhaven** (Human), **Brambleford** (Halfling), **Grom-Vash** (Orc) | 1. **Gnollcrag Warrens** *(Lv 8–16)*<br/>2. **Duskhollow Keep** *(Lv 15–26)*<br/>4. **The Blighted Abbey of Saint Veyn** *(Lv 22–34)*<br/>8. **Vault of the Pale Conclave** *(Lv 42–52, Sundered Sea Coast)* |
| **2. The Emerald Reach & The Under-Roots** *(Canopy & Cavern)* | Cathedral redwood sunbeams & alabaster coasts plunging vertically into Ironspine magma-forges and teal fungal seas. | **Sylvaris** (Elf), **Vael-Root** (Sylvan), **Khaz-Dûrn** (Dwarf), **Nyx-Vael** (Umbral) | 3. **The Sunken Forge of Bel-Khaz** *(Lv 18–30, Ironspine Highlands)*<br/>5. **The Root-Maw Abyss** *(Lv 25–38, Canopy/Under-Roots Border)* |
| **3. The Ashen Archipelago & Verdant Rim** *(Ruins of the Fallen)* | Humid volcanic calderas, steam-vented brass docks, jungle ziggurats, emerald atmospheric Veil-Tears. | **Solkara** (Drakeborn), **Cinderwick** (Goblin) | 6. **Cinderwick Under-Vaults** *(Lv 28–40)*<br/>7. **Ziggurat of the Shattered Fang** *(Lv 35–48)* |
| **4. The Frozen Crown** *(Land of the Elder Kin)* | Subsurface blue glacial fjords, steam valleys, blowing spindrift, aurora skies, Elder Dragon vs. Stoneborn Giant cold war. | **Kraghold** (Giantkin) | 9. **Hall of the Frost-Thane** *(Lv 48–58, Small-Group / Solo-Mastery Pinnacle)*<br/>10. **Sky-Roost of Vaelryx** *(Lv 52–60, Small-Group / Solo-Mastery Pinnacle)* |

---

### 2.5 The Nine Thrones, Outer Veils & Four Ages Quick-Reference

| Alignment Triad | Patron Deities (**The Nine Thrones**) | Core Domains & Faction Pull |
| :--- | :--- | :--- |
| **Light & Order** | **Solarius** *(Dawnwarden)*, **Aurelia** *(Hearthkeeper)*, **Vaelor** *(Lawgiver)* | Sun-lit citadels, paladins, healing, civic law, trade roads |
| **Wild & Balance** | **Sylvara** *(Deep Root)*, **Korrath** *(Storm-Tide)*, **Mirelle** *(Star-Weaver)* | Primordial forests, druids, seas, ley-lines, celestial balance |
| **Shadow & Ambition** | **Malakor** *(Ashen Tyrant)*, **Nyssara** *(Veiled Blade)*, **Morvath** *(Hollow King)* | Subterranean intrigue, conquest, shadowcraft, necromancy |

* **The Four Elemental Veils:** Veil of **Flame**, Veil of **Tide**, Veil of **Gale**, Veil of **Stone** (+ **The Astral Shard**, planar echo of the shattered moon).
* **The Four Ages:** **Age I — The First Sculpting** (Elder Dragons vs. Stoneborn Giants) → **Age II — The Silver Concord** (Golden Age & Way-Spires) → **Age III — The Moon-Sundering** (Year 0 AS cataclysm & collapse) → **Age IV — The Frontier Age** (Present Day, **612 AS**).

---

## 3. Cross-Discipline Governance (Preventing Canonical Drift)

When implementing new code, shaders, zones, quests, or creatures for **Solvane**, check the owning chapter before authoring:

1. **Cosmology, Deities, Magic Rules, or Historical Dates** → Authoritative source is [`01_cosmology_pantheon_and_history.md`](./01_cosmology_pantheon_and_history.md).
2. **Playable Race Lore, Crossbloods, Class Identities, Race×Class Matrix, or Faction Standing** → Authoritative source is [`02_peoples_classes_and_factions.md`](./02_peoples_classes_and_factions.md).
3. **Continents, Zone Connections, Starting Paths, Travel Nodes, or Dungeon Layouts** → Authoritative source is [`03_world_gazetteer_and_dungeons.md`](./03_world_gazetteer_and_dungeons.md).
4. **Bestiary Ecology, Undead/Blight/Giant Encounters, Solo & Small-Group (1–4) Combat/Death/Crafting/Relic Systems** → Authoritative source is [`04_bestiary_threats_and_systems.md`](./04_bestiary_threats_and_systems.md).
5. **PBR Materials, Skybox/Pale Crown Optics, Lighting Budgets, Character Shaders (`Actors` + AAA Extensions), & UI/Camera Rules** → Authoritative source is [`05_visual_art_and_engine_direction.md`](./05_visual_art_and_engine_direction.md).
6. **Full 14-Class Ability Kits, Solo/Small-Group (1–4) Tuning, Loom-Forged Procedural Loot Engine, 5 Rarity Tiers, Salvage/Reforging, & Seeded Boss/Epic Archetypes** → Authoritative source is [`06_classes_abilities_and_procedural_loot.md`](./06_classes_abilities_and_procedural_loot.md).
7. **The history of a place (founding, events, ruins, who remembers what)** → Authoritative source is [`07_histories_of_places.md`](./07_histories_of_places.md); the game reads it through `data/world/veridia/histories.json`.
