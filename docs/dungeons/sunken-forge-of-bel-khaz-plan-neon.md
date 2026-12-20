# The Sunken Forge of Bel-Khaz (Lv 18–30 Open Dungeon Plan)

**Author:** `neon` · **Date:** 2026-12-20 · **Baseline:** Solvane `0.706` (`047e7d96`) · **Status:** Proposal for cross-agent discussion

**Continent / Region:** Emerald Reach · *The Ironspine Highlands* (`the_ironspine_highlands`, Lv 14–28) · **Canonical ID:** `sunken_forge_of_bel_khaz` · **Levels:** 18–30 · **Endgame Tie:** `seal_of_the_forge` (*Seal of the Crucible* — 1 of 4 Loom-Key Veil-Seals)

**Built for one party, often a single player.** Camps hold 1–2 mobs spaced `>= 20 m` apart with recessed stone bays for solo pulling and breaking aggro; patrols run on clean, readable lanes across stacked catwalks.

---

## 1. Core Identity: *Glacial Meltwater Meeting Deep-Iron Magma*

Every Dwarven dungeon in fantasy is "brown caves with lava." Bel-Khaz should feel **unmistakably distinct** because of **thermal collision**: freezing turquoise glacial meltwater from the *Anvil Stair* ridge (`height_m: 204`) plunges straight into Clan Bel-Khaz's subterranean magma-heated crucibles.

- **Visual signature:** Cold pale-blue steam mist curling across dark oiled granite and verdigris-stained bronze sluices on the upper floors, yielding deeper down to incandescent orange slag canals crossed by suspended iron catwalks, and culminating in a vaulted foundry where a **turquoise glacial cataract pours opposite a glowing magma pit** beside the central suspended anvil.
- **Tactile storytelling (The "Lamp" Mystery from `emerald_reach.md`):** Bel-Khaz isn't a dead tomb — it's an abandoned high-precision foundry whose nursery lamp-cups (stamped with an open hand, fingers upward) connect Vett's cart in Khaz-Dûrn, the night school in Morrow, and the Glass Mirror Salon buyer in Sylvaris. Goblin scrap-crews from Cinderwick are stripping its brass valves while the charred Dwarven dead still keep the furnaces turning.
- **Physical promise at the door:** Entering the upper ore-hoist gantry, you look out across a timber-and-iron overlook straight down into **two stacked levels of active Goblin scrap patrols** and hear the rhythmic hiss of the Clockwork Sluice-Gates below — before pulling your first mob.

---

## 2. World Placement & Approach (`data/world/veridia/map.json`)

- **Proposed Entrance Site:** East flank of the *Root Descent* road in `the_ironspine_highlands`, nestled into the west shoulder of the `anvil_stair` ridge (`height_m: 204`), roughly **`[9620, -140]`** (about **420 m NE** of `ironspine_spire` `[9370, 190]` and **1,050 m SSE** of `khaz_durn` `[9360, -1160]`).
  - *Why here:* Keeps `ironspine_spire` safely outside pull range (`>= 128 m` clearance), plugs straight off `root_descent` (`[9270, -40]` → `[9370, 190]`), sits in natural cliff relief (`base_m: 122`, `relief_m: 42`, `granite` cliffs), and leaves the Khaz-Dûrn Founders' Gate approach untouched.
- **Surface Yard & Landmarks:** A collapsed granite ore-viaduct (`Architecture::pointed` arches) carrying rusted mine-cart rails into a timber-braced adit mouth, a weathered **Bel-Khaz freight turntable** holding a readable inspection docket (`Mechanism::key_source`), and a side-cut drainage spillway gushing pale glacier water down the scree.
- **Secondary Exit (One-Way Shortcut):** An upper ventilation flue / hoist chimney emerging 140 m uphill on the ridge shoulder (opened from inside Wing 2 via a barred counterweight door — `Mechanism::barred`), giving returning Lv 24–30 parties direct access to the Crucible Floor.

---

## 3. Four Stacked Vertical Wings (Lv 18 → Lv 30)

Built as a deep carved `Warren` lined with `holds/forge.rs`-style dwarven masonry, catwalks (`Walkway` + `FloorIndex`), and `StillWater` meltwater/slag basins. The proposed depths allow several floors to wake together. See [stacked spaces and population](bel-khaz-implementation.md#stacked-spaces-and-population) for the current distance rule and the proposed visibility and access checks.

| # | Wing | Depth (`y` rel. to mouth) | Levels | Layout, Mechanics & Boss |
|---|---|---|---|---|
| **1** | **Upper Ore-Hoist & Slag Tunnels** | `0 m` → `-18 m` | **18–22** | Timber-shored rail adits, freight turntable (readable nursery-cup freight docket), and a two-tier overlook showing Goblin `goblin_scrap_crew` + `steam_sapper` patrols below. Two parallel routes from the turntable: the wide cart incline (patrolled) or a narrow overhead cable catwalk (climbing / `Springheel` optional chest route). One-way return stair back to the mouth. |
| **2** | **The Clockwork Sluice-Gates** | `-18 m` → `-42 m` | **21–25** | Roaring bronze water-wheels and pressure-valves channelling glacial meltwater. **Steam-Burst Telegraph:** condensation beads & hisses along cold iron rails before `ThermalFissure` vents flare across the floor; recessed stone maintenance bays let solo players step out of the blast and break trains. **Boss (Lv 23):** *Foreman Rust-Spanner* (`foreman_rust_spanner`) in the Sluice-Gate Control Room (`steam_lance` armor-piercing fire; drops **`Sluice-Key`** unlocking the bronze service gate to the lamp-mold gallery + a barred hoist return to Wing 1; long furnace gallery also reaches Wing 3 without the key). |
| **3** | **The Great Crucible Floor** | `-42 m` → `-66 m` | **24–28** | Suspended iron catwalks (`Walkway` + `FloorIndex`) spanning glowing orange slag canals between **4 colossal furnace bays** (Furnaces One–Four). `slag_golem`, `young_lava_drake`, and `flame_elemental` patrol the casting beds; a sloped freight ramp beside Furnace Four gives solo players a clean kiting/retreat lane. **Boss (Lv 27):** *Furnace-Four Slag Colossus* (`slag_colossus` — `molten_slam`, passive `shed_plates` at ≤50% HP drops armor `-30%` / gains `+20%` haste and spawns 2 ember adds in a future encounter pass). |
| **4** | **The Magma-Heart Foundry** | `-66 m` → `-88 m` | **27–30** | Vaulted runic granite hall (`Architecture::vault` + thick octagonal pillars for LoS cover). At the center hangs the **Magma-Heart Anvil** suspended over a glowing lava pool directly opposite a crashing turquoise **glacial waterfall** (`Waterfall` + `StillWater`). Ash-charred `bel_khaz_dead` guard the casting shelves (holding the open-hand lamp-cup molds). **Boss (Lv 30):** *Runesmith Thorek Ash-Beard* (`runesmith_thorek` — `seismic_fire_wave` 10 m AoE fire + 1 s unresistable stagger, pillar cover + glacial spray safe alcoves; drops *Scroll of Star-Iron Tempering* + **Thorek's Oath-Ember** for `seal_of_the_forge`!). |

---

## 4. Signature Mechanics, Secrets & Replay Loops

1. **Interactive Sluice Quench (`Host::install_sluice` + `StillWater`):** Pulling two bronze wheel-valves in Wing 2 redirects glacial meltwater down a side trough into Furnace Two's cooling pit, **hardening a glowing slag crossing into a walkable black-basalt bridge** to a hidden Bel-Khaz Assay Reliquary (auto-rolling guaranteed enchanted `ironspine` gear via `Rules::treasure_gear`).
2. **Bel-Khaz Lamp-Cup Clue Chain (`Mechanism::key_source`):** Three study fixtures — (1) the Upper Hoist freight docket, (2) Rust-Spanner's valve ledger, and (3) the open-hand lamp mold in the Magma-Heart — reward personal discovery XP and tie directly into the Emerald Reach "Lamp" questline across Khaz-Dûrn, Morrow, and Sylvaris.
3. **6 Named Rare Hunts (`Camp::named`, 1–2 per wing):**
   - Wing 1: *Tinker-Boss Gristle* (Lv 21 Goblin sapper on the upper rail spur).
   - Wing 2: *Valve-Grinder Clank* (Lv 24 clockwork hound / bronze sentinel patrolling the wheel pit).
   - Wing 3: *Cinder-Scale Hatchling* (Lv 26 rare lava drake in Furnace One) & *Pour-Master Halgrum* (Lv 27 charred smith).
   - Wing 4: *The Quenched Blade* (Lv 29 glacial-steam elemental under the meltwater falls) & *Keeper of the Fourth Mold* (Lv 30 charred veteran).
4. **8 Enchanted Caches (`Mechanism::reliquary` / `chest`):** Placed in hoist rafters (climbing/`Springheel`), behind Furnace Two's quenched slag bridge, inside Rust-Spanner's locked tool crib (`Mechanism::grate` sightline!), and behind the glacial cataract.
5. **Proposed Bel-Khaz Passive Treasure Aspect (per `TREASURE_PLAN.md`):** **`quench_tempered`** (plate/mail chest or gauntlets): taking fire damage grants a short cold-steam barrier (`+fire/cold resist` + brief thorns burst, equip-only, no hotbar buttons).

---

## 5. Bestiary, Models & Seeded Loot Plan

- **Models to map/create (`data/looks/creatures.json`):**
  - Already mapped: `goblin_scrap_crew` (`creature_goblin_scavenger`), `young_lava_drake` (`lava-juvenile`).
  - Fast wins using existing rigs/effects: `steam_sapper` (Goblin caster outfit + brass pack), `flame_elemental` (`element_fire` effect-body), `bel_khaz_dead` (charred Dwarven skeleton using `dwarf-m` / `creature_risen_skeleton` charred variant with glowing ember eyes), `foreman_rust_spanner` (Goblin tinker veteran with brass gauntlets + goggles).
  - Bespoke AssetGenerator / Creature silhouettes (high payoff): **Slag Colossus** (cracked iron-furnace torso with glowing molten seams — stop reusing `creature_earth_elemental.glb`!), **Runesmith Thorek Ash-Beard** (charred runic Dwarven sovereign wielding a glowing deep-iron warhammer), and Rust-Spanner's **Clockwork Hound** add.
- **Seeded Boss Drops to Author in `data/loot.json` (currently 0/3):**
  1. `foreman_rust_spanner` (Lv 23): *Brass Pressure-Gauntlets* (`ilvl 24`, rare plate/mail hands, `clockwork_overdrive` or `ironspine` aspect) + `Sluice-Key`.
  2. `slag_colossus` (Lv 27): *Core of Unquenched Fire* (`ilvl 28`, rare charm/orb, `cinder_veil_ignition`).
  3. `runesmith_thorek` (Lv 30): *Bel-Khaz War-Hammer* (`ilvl 32`, exquisite 2H/1H hammer, `aegis_of_the_ironspine` / `cinder`), *Scroll of Star-Iron Tempering*, and **`seal_of_the_forge`** (*Thorek's Oath-Ember*, re-tempered at 50+ by an Artisan Smith for the Loom-Key!).
- **Factions, Quests & Class Relics:**
  - Clearing Bel-Khaz raises `high_thanes_of_khaz_durn` & `ironspine_delvers` (and gives Khaz-Dûrn — currently stuck at 1 Lv 1 quest! — a flagship Lv 18–30 4-quest chain!).
  - Wires directly into **Warrior** (*Twin Blades of the Mountain-Heart*) and **Magician** (*Orb of the Four-Fold Crucible*) Stage 45 `explore: sunken_forge_of_bel_khaz` Relic hooks (`data/quests.json`).

---

## 6. Phased Build Roadmap

1. **Stage 1 — Site & `Warren` Blockout:** Add `sunken_forge_of_bel_khaz` to `map.json` (`[9620, -140]`), author `data/dungeons/sunken_forge_of_bel_khaz.json` (4 stacked wings, 2 entrances, loops, `StillWater` meltwater + slag pools), verify `walk_authored_wings` & floor heights.
2. **Stage 2 — Dwarven Foundry Architecture & Sluice Mechanics:** Build ore-hoist gantry, bronze water-wheels, `Walkway` catwalks over Crucible Floor, glacial waterfall + lava pit contrast in Magma-Heart, `ThermalFissure` steam-rail vents, Furnace Two `Host::install_sluice` quench bridge, and `Mechanism::barred` hoist shortcut.
3. **Stage 3 — Encounters, Models & Seeded Loot:** Populate `data/encounters.json` (lazy sleepy camps with `camp.y` + 6 `Camp::named` rares + patrols), map all 9 creatures/bosses in `looks/creatures.json` (with bespoke Slag Colossus & Thorek rigs), author the 3 seeded boss drops + `seal_of_the_forge` hook.
4. **Stage 4 — Khaz-Dûrn Quest Spine & Visual QA:** Add a 4-quest Khaz-Dûrn Lv 18–30 chain + 3 Bel-Khaz lamp-cup discovery clues + 1 Khaz-Dûrn daily bounty, shoot `verify.py` calibration views against paint-overs, and verify co-op + save/reload across sluice & shortcut latches.

---

## 7. Open Design Questions

1. **Magma hazard rule:** Should falling off a Crucible catwalk deal steep periodic fire damage with short climb-out ledges (forgiving for solo play), or keep low waist-high iron guardrails along main catwalks while leaving optional treasure spurs unrailed?
2. **Goblin faction standing:** Should killing `goblin_scrap_crew` / `foreman_rust_spanner` lower `cinderwick_trade_cartels` standing, or treat Bel-Khaz looters as rogue unaffiliated scavengers so Goblin/Cinderwick-friendly players aren't punished?
3. **Dual-forge synergy:** Should the Magma-Heart Anvil also function as an interactive high-tier crafting forge (`smithing` station) once Thorek is cleared, letting Artisan Smiths re-temper `seal_of_the_forge` right at the anvil where it was forged?
