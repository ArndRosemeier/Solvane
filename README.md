# Solvane

![The Pale Crown over Veridia](./world_bible/art/01_pale_crown_horizon.jpg)

**Solvane** is an original, classic-*EverQuest*-inspired high-fantasy RPG built for **solo heroes and small groups (1–4 players)** and built on Arnd's own Rust engine, [`ArndRosemeier/Engine`](https://github.com/ArndRosemeier/Engine). It is a single-player game with optional 1–4 player co-op, **not an MMO**: there is no persistent shared server, no raids and no player-to-player economy.

Set in **Year 612 AS** (*Age IV — The Frontier Age*), six centuries after the catastrophic **Moon-Sundering** shattered the inner moon Orelis into the sweeping silver-white ring known as **The Pale Crown**, Solvane is a dangerous, untamed world of sunlit limestone ports, towering redwood canopies, subterranean obsidian spires, smoking volcanic ruins, and glacial fjords where the ancient war between Stoneborn Giants and Scalebound Elder Dragons is thawing once again.

---

## Core Design Pillars

* **Solo & Small-Group First (1–4 Players):** Fixed-level world design with real tension and meaningful danger—playable seamlessly solo or with 1–3 friends. Every encounter and signature dungeon is soloable in principle through smart class mastery, preparation, consumables, and out-leveling, while small parties unlock classic **Trinity+** synergy (tank, healer, crowd control, puller/DPS) without large-group scheduling of any kind.
* **Loom-Forged Procedural Loot Engine:** Zero static boss-camping spreadsheets. Every drop rolls through a biome- and faction-biased procedural generator across five rarity tiers (*Common → Mythic/Star-Forged*), complete with build-defining procedural aspects, salvage and reforging loops, and **Seeded Boss & Soulbound Epic Archetypes**.
* **Grounded Next-Gen High Fantasy:** Physically calibrated PBR materials, dynamic global illumination (the Engine's voxel-probe GI), true pitch-dark frontier nights (`2400K–2800K` firelight against `6500K–8000K` moonlight), and real racial vision tiers (*Normal*, *Low-Light*, *Infravision*, and *Ultravision*).
* **Built on Arnd's Own Toolchain:** The game runs on [`ArndRosemeier/Engine`](https://github.com/ArndRosemeier/Engine) (Rust + `wgpu`: physical sky with moons, voxel-probe GI, streamed terrain, Rapier physics, characters, crowds, navigation, particles, egui HUD). Characters come from [`ArndRosemeier/Actors`](https://github.com/ArndRosemeier/Actors) (all **10 playable races**, `0.85 m` Goblin to `3.20 m` Giantkin, `7` undead palettes, quadrupeds) as glTF; props, creatures and tiles come from [`ArndRosemeier/AssetGenerator`](https://github.com/ArndRosemeier/AssetGenerator). Bespoke rigs, mythic creatures and planar shaders extend that base (see [Chapter 05](./world_bible/05_visual_art_and_engine_direction.md)).

---

## The Ten Peoples of Solvane

![The Ten Peoples of Solvane](./world_bible/art/08_ten_peoples_lineup.jpg)

Ten playable peoples—**Human**, **Elf**, **Dwarf**, **Halfling**, **Sylvan**, **Giantkin**, **Orc**, **Goblin**, **Drakeborn**, and **Umbral** (plus Mixed Heritage *Crossbloods*)—span **14 playable classes** and a living multi-faction reputation web across four continents and ten open dungeons.

---

## World Bible (`v1.2`)

Start with the **[Master World Bible Index & Canonical Spine](./world_bible/README.md)**, or dive directly into any chapter:

| Chapter | Document | Scope |
| :---: | :--- | :--- |
| **Index** | [`world_bible/README.md`](./world_bible/README.md) | Master index, locked Canonical Spine constants, race/class/continent quick-reference tables, and cross-discipline governance. |
| **01** | [`01_cosmology_pantheon_and_history.md`](./world_bible/01_cosmology_pantheon_and_history.md) | **The Loom**, Four Traditions of Magic, **Star-Ash**, **The Pale Crown** astronomy, **The Nine Thrones**, **Outer Veils**, **The Four Ages**, and 612 AS crises. |
| **02** | [`02_peoples_classes_and_factions.md`](./world_bible/02_peoples_classes_and_factions.md) | All **10 Playable Races** & Crossbloods, all **14 Playable Classes**, canonical Race × Class matrix, and the nine-tier living faction web (`/consider`). |
| **03** | [`03_world_gazetteer_and_dungeons.md`](./world_bible/03_world_gazetteer_and_dungeons.md) | **4 Continents (+ The Under-Roots)** across 30 zones, travel networks (**Way-Spires**, Druid Star-Circles, galleons), Lv 1–10 starting paths, and **10 Signature Open Dungeons**. |
| **04** | [`04_bestiary_threats_and_systems.md`](./world_bible/04_bestiary_threats_and_systems.md) | Living ecosystems, mounts, **7 Skeletal Undead palettes**, **Ashen Blight** & Order of the Silver Beak, nocturnal/Star-Ash systems, Solo/1–4 combat, death recovery, crafting, and Soulbound Relics. |
| **05** | [`05_visual_art_and_engine_direction.md`](./world_bible/05_visual_art_and_engine_direction.md) | Grounded Next-Gen High Fantasy PBR & lighting rules, **Pale Crown** skybox law, biome color scripts, 10-race shader bible, AAA extensions beyond `Actors`, UI/camera philosophy, and concept art gallery. |
| **06** | [`06_classes_abilities_and_procedural_loot.md`](./world_bible/06_classes_abilities_and_procedural_loot.md) | Complete **14-Class Ability Kits** (solo loops & 1–4 player synergies) and the **Loom-Forged Procedural Loot Engine** (5 rarity tiers, affixes, aspects, salvage/reforging, Seeded Boss/Epic Archetypes). |

**Game systems:** what the bible does not yet define well enough to build (combat math, progression, loot numbers, economy, quests, AI, co-op, save), prioritized, is in [`systems/GAPS.md`](./systems/GAPS.md).

**Combat as data:** the combat rules, all 14 class kits, races, mobs and XP are JSON in [`data/`](./data/), read by the `rules` crate; `combat-sim` (crate `sim`) fights one character against one mob, or a party against a group, thousands of times a second. Decisions, formulas and the current balance are in [`systems/COMBAT.md`](./systems/COMBAT.md).

**Loot and world rules as data:** items, drops, affixes and aspects (`items.json`, `loot.json`), economy, death, AI, quests, co-op and saves (`economy.json`, `death.json`, `ai.json`, `quests.json`, `session.json`) load with the same strict rules; `loot-sim` rolls drops and items. See [`systems/LOOT.md`](./systems/LOOT.md) and [`systems/WORLD.md`](./systems/WORLD.md).

**The game (0.032):** the `game` crate is the playable program: walk the Suncoast Downs (`cargo run --release -p solvane_game`, see [`game/README.md`](./game/README.md)). On Windows, double-click `start.bat`: it updates Solvane to the last version that passed its checks (GitHub's branch `passed`; the licensed assets it needs are in `assets/`), builds in release, removes what older builds left in `target/` and starts the game.

**Alpha plan (0.029):** how the game itself gets built, milestone by milestone, is in [`systems/ALPHA_PLAN.md`](./systems/ALPHA_PLAN.md).

**Content and the rest of the systems as data (0.024):** the bestiary and named bosses (`bestiary.json`), factions and deities (`factions.json`, `character.json`), crafting (`crafting.json`), the world's own rules (`world.json`), endgame (`endgame.json`) and controls and HUD (`ui.json`). See [`systems/BESTIARY.md`](./systems/BESTIARY.md), [`systems/SOCIETY.md`](./systems/SOCIETY.md), [`systems/CRAFTING.md`](./systems/CRAFTING.md), [`systems/PROGRESSION.md`](./systems/PROGRESSION.md) and [`systems/ENDGAME_UI.md`](./systems/ENDGAME_UI.md).

**Music (0.098):** crate `song` improvises the bard's songs as parts of one piece and writes the pieces town musicians play, with its own synthesizer; rhythms, modes, instruments and the mix are in `data/music.json`. See [`systems/MUSIC.md`](./systems/MUSIC.md); listen on the page in `song/web/`.

**Co-op (0.030):** crate `coop` runs a host and up to three guests over [gamehub](https://github.com/ArndRosemeier/gamehub) (its Rust client): guests' intents in, the host's event stream out, snapshots, no host migration. See [`systems/WORLD.md`](./systems/WORLD.md#co-op-cop-0108-lot-12).

---

## Concept Art Plates

All 9 audited concept art plates live in [`world_bible/art/`](./world_bible/art/) and are embedded inline throughout the World Bible chapters and cataloged in [Chapter 05 §6](./world_bible/05_visual_art_and_engine_direction.md#6-audited-concept-art-reference-gallery). What still has no picture, and in which order it should get one, is in [`world_bible/art/COVERAGE.md`](./world_bible/art/COVERAGE.md).
