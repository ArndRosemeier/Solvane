# Missing Dungeons Design Document — Solvane Roadmap Proposal

**Author:** `neon` (Gemini)  
**Prepared for:** Arnd & Coordinator (Astra 6.3)  
**Codebase baseline:** `Solvane origin/main@f59670e` (`0.370+`), `Engine@a73a242f` (`0.326`), `AssetGenerator@84b87f6`, `world_bible/03_world_gazetteer_and_dungeons.md`, `data/bestiary.json`, `data/endgame.json`, and roadmap tracker [`Solvane#372`](https://github.com/ArndRosemeier/Solvane/issues/372).

---

## 0. Executive Summary: Built vs. Missing Ground Truth

Solvane already has a strong, reusable dungeon foundation on `main`:
- **Carved caves (`Warren`) + `UnderLand`** (`Gnollcrag Warrens` Lv 8–16, `8` Starter Hollows Lv 3–6 with 8 Wonders `#384`).
- **Built-over-carved hybrid architecture** (`engine::masonry::Architecture`, `BuiltCover`, `Rooms`/`Openings`, `RainBreach`, isolated off-thread `Water` sluice `#380`, and **all 4 wings of Duskhollow Keep** Lv 15–26 shipped in `0.366–0.370`, PRs `#394`–`#404`).
- **Authoritative host mechanisms (`#377`) & cyclic delve core (`#385`):** permanent `grate`, one-way `barred` return, shared-progress `key_source` → 1:1 `progress_door`, `reliquary`/`chest`, cantilevered `DropLip`, multi-storey `BuiltCover` + `Architecture::stair`, local host-clock `HazardZone`, 2-stage graph+geometry validator, and 3 Lv 9–24 delves (*Weir-Sluice Cistern*, *Shattered Sump of Korrath*, *Ash-Censer Reliquary*).
- **15 reusable Wonder `Part` primitives** (`game/src/wonders.rs`) and **7 CSG dungeon props** (`#373`).

### What Is Still Missing

| Category | Status | Missing Scope |
| :--- | :--- | :--- |
| **Duskhollow Keep (`#374`, `#375`, `#379`–`#383`)** | Built (`0.370`), polish open | Visual/torch-glare tuning (`#374`), Keep III bell sightline & broken-glass silhouette (`#382`), native GPU visual pass on Keep IV/sluice (`#380`/`#383`), bespoke boss/knight meshes (`#375`), `destinations.json` GM-gate entries, and Ch. 03 population check. |
| **Veridia Signature Dungeon #3 (`#386`)** | **0% built** | **The Blighted Abbey of Saint Veyn** (Lv 22–34, *The Ashen Marches*, `[3950, 1900]`). |
| **Veridia Signature Dungeon #4 (`#387`)** | **0% built** | **Vault of the Pale Conclave** (Lv 42–52, *The Sundered Coast*, `[-2100, 1750]`). |
| **Veridia Wilderness Delves & Hollow Variety (`#427`)** | 8 Hollows + 3 Delves live | Variety pass on Starter Hollows (`#427`), **Suncoast Downs** (0 dungeons!), **Duskhollow Fen** side delve, **Ashen Marches** Lv 26–31 delve, and **Sundered Coast** Lv 35–41 delve (massive Lv 25–42 gap!). |
| **Off-Continent Signature Dungeons (6 of 10)** | **0% built** (lore + `bestiary.json` only) | *Sunken Forge of Bel-Khaz* (18–30), *Root-Maw Abyss* (25–38), *Cinderwick Under-Vaults* (28–40), *Ziggurat of the Shattered Fang* (35–48), *Hall of the Frost-Thane* (48–58), *Sky-Roost of Vaelryx* (52–60). |
| **Endgame Threshold (`data/endgame.json`)** | Data only | **The Outer Veils** (Lv 60+: 4 Elemental Veils & Nine Thrones via personal **Loom-Key**). |

### Design Principles Applied Throughout
1. **Every wing holds a Wonder off the shortest path:** Something memorable even if you retreat empty-handed.
2. **Architecture *is* the encounter mechanic:** Line-of-sight piers, broken galleries, flooded trenches, spinning rings, glass roofs, and timed vents replace flat tank-and-spank rooms.
3. **Cyclic, legible space:** Every signature dungeon uses early sightlines (`seen-goal` through bars/arches/balconies), meaningful loops, and earned `barred-return` shortcuts so returning players or recovering groups never trudge through dead linear tubes.
4. **Build shared systems once:** Each missing dungeon is designed so its new Engine/Solvane capabilities unlock 2–5 other dungeons (summarized in Part IV).

---

## Part I — The Two Missing Veridia Signature Dungeons

### 1. The Blighted Abbey of Saint Veyn (`#386`)
- **Region & Anchor:** *The Ashen Marches* (`[3950, 1900]`, `ground: "cut"`, `footprint_m: 40`) — reached past the *Iron Quarantine Wall* (`[2850, 850]`), *Ashbury*, and the *Blight-Edged Star-Circle*.
- **Level Band:** **Lv 22–34** (4 wings).
- **Theme & Mood:** *Corrupted Sanctity & Plague Alchemy.* Unlike Duskhollow Keep's wet, windswept gothic darkness, Saint Veyn is **chalk-pale abbey limestone choked with luminous fungal rot, copper stills, and blinding diagonal shafts of sickly amber daylight through shattered leaded glass**, transitioning downward into dripping wax and claustrophobic leper catacombs.

#### Cyclic Spatial Architecture

```mermaid
flowchart LR
    EXT["Approach: Ash-Pyre Road"] --> W1["Wing 1: Quarantine Cloister (22-26)"]
    W1 -->|"Grate: seen-goal into Nave Altar"| W3["Wing 3: Nave of Weeping Candles (27-32)"]
    W1 -->|"Open Cloister Arcade"| W2["Wing 2: Alchemical Greenhouses (25-29)"]
    W2 -->|"Boss: Corvus -> Cloister Dispense Key"| K1["Key Source: Censer-Seal"]
    K1 -.->|"Unlocks 1:1 Progress Door"| W3
    W3 -->|"Barred Return Lever -> Cloister Yard"| W1
    W3 -->|"Upper Triforium Gallery + Broken Drop"| W2
    W3 -->|"High Altar Trapdoor / Crypt Stairs"| W4["Wing 4: Leper Catacombs & Reliquary (30-34)"]
    W4 -->|"Drainage Postern Barred Return"| W1
```

#### Wing-by-Wing Design, Mechanics & Off-Path Wonders

1. **Wing 1 — The Quarantine Cloister & Ash-Pyre Yard (Lv 22–26)**
   - **Layout:** Open-sky monastic quadrangle framed by four vaulted cloister arcades (`Architecture::pointed` + `vault`), centered around a sunken stone pyre-pit of smoldering iron plague-braziers (`LocalFog::bank` grey-amber smoke rising into the sky — visible as a landmark from Ashbury).
   - **First Sightline:** Straight across the central pyre-pit, an iron-grilled rose window and sealed chancel portcullis (`Mechanism::grate`) let arriving players glimpse the **hundreds of flickering candles** inside the Nave of Weeping Candles — establishing the goal immediately while forcing entry through the side Dispensary wing.
   - **Spatial Twist — Smoke-Wind Lanes:** Shifting ash-pyre smoke plumes (`HazardZone` cough/haze lanes) drift across the yard; hugging the covered cloister arcades keeps vision crisp and avoids patrolling `ash_hound` packs and `plague_doctor_acolyte` pairs.
   - **Off-Path Wonder — *The Unblighted Lilac*:** Behind a collapsed cloister garden wall (`#385` broken parapet jump/walk), a single untouched silver-white lilac tree blooms inside a ring of clean spring water (`ShallowPool` + `DaylightShaft` + `Motes`), untouched by the blight that killed everything else in the yard.

2. **Wing 2 — The Alchemical Greenhouses & Dispensary (Lv 25–29)**
   - **Layout:** Twin vaulted iron-and-glass conservatory aisles (`glazing` kit — see Part IV) linked by a raised copper-pipe catwalk (`BuiltCover` upper storey) over sunken distillation vats filled with glowing pale-green ichor.
   - **Spatial Twist — Shattered Glass Acoustics & Vat Sluice:** Stepping through dense shattered conservatory panes creates audible crunch cues that can alert nearby `alchemical_ooze` blobs; an optional side valve drains one boiling copper vat to expose a hidden apothecary strongbox (`Mechanism::chest`) and an alternate flanking ledge above Corvus's lab.
   - **Boss 1 — Apothecary-General Corvus (Lv 28 veteran, `order_of_the_weeping_censer`):**
     - **Arena:** Circular central conservatory rotunda ringed by 4 brass distillation columns and a raised outer catwalk.
     - **Mechanic (`Blight-Mist Censer`, 1.5 s cast / 18 s cd):** Corvus swings his bronze censer to lay **persistent billowing blight-mist pools** across the floor (new dynamic ground-hazard pool system). Staying mobile around the rotunda—or pulling him between the dry stone ribs—keeps safe floor open.
     - **Progression & Loot:** Defeating Corvus unlocks the **Censer-Seal Key Source** (`progress_door` into the Nave) and drops *Beaked Mask of the Apothecary* (disease-ward bias) + *Vial of Pale Ichors*.
   - **Off-Path Wonder — *The Weeping Alembic*:** In a collapsed side potting-cell reachable via the upper catwalk, a giant cracked glass still drips luminous turquoise essence onto a bed of crystalline white fungi (`Crystals` + `WallProps` + `Sound` slow glass chime).

3. **Wing 3 — The Nave of Weeping Candles (Lv 27–32)**
   - **Layout:** Solvane's signature cathedral interior — tall `Architecture::vault` bays flanked by cracked marble pews, towering lancet windows pouring **angled shafts of sickly amber fog** (`DaylightShaft` for built windows) onto wet black stone, and an accessible **upper Triforium Gallery** (`Architecture::stair`) wrapping the north aisle (giving a scouting view over the pews and a `barred-return` door straight back to the Cloister!).
   - **Ecology:** `crypt_cleric` choir-groups chanting between pews, drifting `bone-censer` patrol hazards (slow swinging ember-incense plumes), and lumbering `blight_hulk` penitents.
   - **Boss 2 — The Blight-Swollen Matron (Lv 31 veteran, Infirmary Transept):**
     - **Arena:** Broad south transept surrounded by ruined infirmary alcoves and stone confessional booths.
     - **Mechanic (`Plague Burst`, 2.0 s cast / 20 s cd + Frantic Acolyte Adds):** Stacks a cleansable disease twice while **frantic `plague_doctor_acolyte` adds** rush out of side alcoves carrying healing/buffing phials (uses the new canonical Boss-Add Spawner seam — intercepting or CC-ing acolytes before they reach her stops her from empowering the next burst!).
     - **Loot:** *Girdle of Enduring Flesh* + *Purified Ash-Vials*.
   - **Off-Path Wonder — *The Wax-Drowned Choir*:** Up in the broken organ loft off the Triforium Gallery, centuries of melted beeswax have encased an entire row of choir stalls and brass organ pipes into glowing amber stalactites that hum softly in the draft (`WallProps` + `Motes` + `Sound`).

4. **Wing 4 — The Leper Catacombs & Reliquary (Lv 30–34)**
   - **Layout:** Hybrid built-to-carved transition (`#378` crypt flange into carved `Warren` + stone burial niches) descending beneath the high altar. Tight arched passages open into a circular stone Reliquary rotunda ringed by bone niches and a central purification brazier.
   - **Boss 3 — Abbot Veyn the Undying (Lv 34 boss, lich):**
     - **Arena:** Vaulted subterranean Reliquary with **four ancient Aurelia purification braziers** around the perimeter (1 starts lit; players/party can touch/interact to re-kindle extinguished braziers if they want a cleansed safe pocket, or fight raw!).
     - **Mechanics:**
       - `False Prayer` (2.5 s cast / 30 s cd): **Hard-interrupt check** — Veyn raises his crozier in a blasphemous golden-violet halo; failing to interrupt heals him and spawns a blight wave.
       - `Necrotic Plague` (2.0 s cast / 16 s cd): Heavy necrotic DoT mitigated by Aurelia's lit purification braziers or class cleanses.
     - **Rewards & Return:** *Saint Veyn's Purifying Lantern* & *Crozier of the Ashen Mercy*; behind the altar sits a **drainage postern barred-return** surfacing directly into the outer Ash-Pyre hillside for a 15-second exit.
   - **Off-Path Wonder — *The Apothecary's Last Confession*:** A sealed side cell (opened via a small hidden wall-switch in the catacomb loop) containing the preserved, untouched study of the one monk who refused Morvath's bargain—glowing golden Aurelia script on clean stone (`WallMurals` warm gold + `DaylightShaft` hairline vent from the courtyard above).

#### Quests, Factions & Implementation Prerequisites (`#386`)
- **Quest Line (3–4 steps in `data/world/veridia/quests.json`):** Given by *Quarantine Wardens* at the Iron Quarantine Wall & *Ashbury* healers (1. Scout the Pyre Yard & recover ward-seals; 2. Slay Corvus & breach the Nave; 3. Silence the Matron's bell-ward; 4. End Abbot Veyn & recover Saint Veyn's Lantern).
- **Faction Tuning:** Slaying `order_of_the_weeping_censer` raises `quarantine_wardens`, `order_of_the_silver_beak`, `order_of_the_dawnwarden`, and Hearthkeepers.
- **New Capabilities Needed:** (1) Glazed/shattered gothic window & conservatory roof panels + built-window volumetric sun-shafts; (2) Dynamic boss-placed ground hazard pools (`Blight-Mist Censer`); (3) Canonical boss-add spawner (`Matron`'s acolytes); (4) AssetGenerator monastic/apothecary prop batch (pews, bronze censers, glass alembics/copper stills, melted wax-candle clusters, iron quarantine barricades) + 5–8 Blighted Abbey creature models/variants.

---

### 2. Vault of the Pale Conclave (`#387`)
- **Region & Anchor:** *The Sundered Coast & Shattered Shoals* (`[-2100, 1750]`, `ground: "offshore"`, `footprint_m: 40`) — offshore beyond *Sheared Spire* and *Siren's Arch*.
- **Level Band:** **Lv 42–52** (4 wings — Veridia's pinnacle dungeon & **Veil-Seal #3** for the Lv 60 Outer Veils Loom-Key!).
- **Theme & Mood:** *Frozen Cataclysm Beneath the Sea.* High-craft Silver Concord alabaster & veined marble (`FacadeLayer::Marble`), sapphire ley-lines, **sheared geometry frozen mid-collapse**, and an unforgettable **submerged-to-dry arcane pressure dome** where dark turquoise ocean depths and gigantic silhouetted sea-leviathans drift silently outside the glass-like force barrier while star-ash snows gently inside.

#### Cyclic Spatial Architecture

```mermaid
flowchart LR
    EXT["Approach: Tidal Causeway / Skiff"] --> W1["Wing 1: Drowned Seawall & Air-Lock (42-45)"]
    W1 -->|"Solid-Water Membrane Transition"| VEST["Dry Pressure Vestibule"]
    VEST -->|"Seen-Goal: Transparent Floor / Dome into Astrolabe"| W4["Wing 4: Astrolabe Chamber (49-52)"]
    VEST --> W2["Wing 2: Hall of Fractured Mirrors (44-48)"]
    W2 -->|"Boss: Seraphine -> Mirror Prism Key"| K2["Key Source: Concord Prism"]
    W2 -->|"Vertical Lift / Spiral Stair"| W3["Wing 3: Ley-Siphon Conservatory (46-50)"]
    W3 -->|"Boss: Star-Ash Titan -> Siphon Conduit Stabilized"| K3["Key Source: Siphon Conduit"]
    K2 -.->|"Opens North Seal"| W4
    K3 -.->|"Activates Bridge"| W4
    W4 -->|"Arcane Return Way-Pad -> Seawall Vestibule"| VEST
```

#### Wing-by-Wing Design, Mechanics & Off-Path Wonders

1. **Wing 1 — The Drowned Seawall & Air-Lock Vestibule (Lv 42–45)**
   - **Approach & Entry:** A shattered marble seawall rises out of the Sundered Coast surf; players wade/swim down a submerged colonnade (reachable within 15 s of `breath_s: 30` — no mandatory underwater gear wall!) directly into a **shimmering vertical solid-water membrane**. Stepping through transitions instantly from swimming in murky turquoise surf to standing dry on veined marble inside a creaking pressure-locked vestibule!
   - **First Sightline (`seen-goal`):** Beneath a circular **arcane glass oculus in the vestibule floor**, players look straight down 25 metres into the **spinning silver Astrolabe Chamber** far below—immediately understanding the entire sunken sanctuary's vertical geometry before descending!
   - **Ecology:** Coral-crusted `ley-sentinels` and `conclave_ritualist` patrols stabilizing leaking pressure-wards.
   - **Off-Path Wonder — *The Abyssal Shadow*:** Down a dead-end sea-viewing arcade (`barred` glass parapet looking straight out into the ocean), every ~45 seconds the colossal silhouette of an **abyssal sea-leviathan** glides slowly past the pressure-dome wall, darkening the marble floor and vibrating the stonework with a deep sub-bass whale/hydrostatic rumble (`Sound` + animated silhouette beyond the dome).

2. **Wing 2 — The Hall of Fractured Mirrors (Lv 44–48)**
   - **Layout:** Long palatial gallery of veined white marble (`FacadeLayer::Marble`), tall silver-framed Concord scrying-mirrors (building directly on PR `#415`'s reflective mirror shader!), and a parallel **Behind-the-Glass Service Corridor** accessed through one shattered mirror frame—giving clever players a flanking loop and `barred-return` shortcut!
   - **Spatial Twist — Scrying Reflections:** Certain intact mirrors reveal hidden `mirror_wraith` ambushes or show the true safe doorway when paired corridors look identical; `astral_sphinx` veterans guard key intersections and reward solo split-pulling or crowd control.
   - **Boss 1 — Arch-Librarian Seraphine (Lv 47 veteran, `shattered_conclave`):**
     - **Arena:** Octagonal Mirror Rotunda ringed by 6 tall Concord mirrors.
     - **Mechanic (`Mirror Volley`, 2.0 s cast / 14 s cd + 3-Way Mirror Split):** Seraphine splits into **three mirror-images** (1 real casting a subtle violet star-ash glint, 2 reflections casting synchronized `Mirror Volley` bolts—uses the Boss-Add Spawner + PR `#415` mirror visuals). Destroying or interrupting the real image shatters the clones and drops her guard; hiding behind the rotunda's veined pillars blocks volley lines.
     - **Progression & Loot:** Unlocks the **Concord Prism** (`progress_door` seal) + drops *Mirror-Glass Focus Orb* and *Robes of the Silver Concord*.
   - **Off-Path Wonder — *The Unbroken Reflection*:** In a quiet side scriptorium behind the shattered mirror corridor, one intact floor-to-ceiling mirror reflects the chamber *as it looked six centuries ago before the Sundering*—sunlit, dry, warm gold, with unshattered moons visible through an open terrace window (`CustomMaterial` / curated scene vignette).

3. **Wing 3 — The Ley-Siphon Conservatory (Lv 46–50)**
   - **Layout:** Dramatic **vertical cylindrical reactor shaft** (`28 m` tall!) crossed by glowing sapphire `fx_lines` ley-arcs, spiral stone walkways (`Architecture::stair`), and **hovering sheared alabaster platforms** (slow rhythmic kinematic lift/bridge segments + solid leapable gaps with safe drop-down recovery stairs so nobody gets stranded!).
   - **Ecology:** Patrolling `star_ash_golem` constructs and `conclave_archmage` wardens channeling energy from the perimeter coils.
   - **Boss 2 — The Star-Ash Titan (Lv 50 veteran, `construct`):**
     - **Arena:** Broad circular central reactor floor ringed by 3 sapphire ley-pylons and low stepped alabaster shields.
     - **Mechanic (`Lunar Shell` ↔ `Gravity Well`, alternating 30 s phases):**
       - *Phase A (`Lunar Shell`):* Titan sheaths itself in crystalline star-ash (**magic-immune**; physical/melee & positional kiting shine while casters handle ley-sparks or support).
       - *Phase B (`Gravity Well`, 2.0 s cast):* Titan pulls all nearby fighters toward the core before discharging a lunar shockwave—players break the pull by sprinting behind the stepped alabaster pylons or timing movement cooldowns.
     - **Progression & Loot:** Stabilizes the **Siphon Conduit** (extending the glowing sapphire light-bridge into the Astrolabe Chamber) + drops *Crystalline Pauldrons of the Moon*.
   - **Off-Path Wonder — *The Suspended Drop*:** In an upper conservatory alcove overlooking the shaft, a massive surge of ocean water that burst in during the Sundering hangs **frozen mid-splash in mid-air**, sparkling with suspended star-ash and refracting sapphire light (`organic.sculpt` translucent water-burst mesh + `Motes` + `DaylightShaft`-style beam).

4. **Wing 4 — The Astrolabe Chamber of the Sundering (Lv 49–52)**
   - **Layout:** Colossal **hemispherical underwater observatory dome** (`24 m` diameter) beneath the Sundered Sea. Outside the straining arcane dome: dark pelagic ocean & drifting leviathan silhouettes. Inside: wet veined marble floor, star-ash drifting upward in slow reverse-snow, and a **towering spinning silver-and-gold mechanical orrery** of Solvane and the shattered Pale Crown rotating slowly overhead (`prop.assembly` rigid `spin` rig!).
   - **Boss 3 — Magister Malveron, First of the Conclave (Lv 52 boss, lich):**
     - **Arena:** Concentric brass-inlaid floor rings around the suspended orrery core (the orrery's rotating planetary arms cast moving geometric shadows and provide dynamic sightline cover!).
     - **Mechanics:**
       - `Temporal Freeze` (2.5 s cast / 28 s cd): Telegraphed concentric time-dilation rings freeze caught players in place; stepping into the clean outer/inner brass ring avoids the lock.
       - `Lunar Fire` (2.0 s cast / 10 s cd): High-damage pale-violet star-fire barrages rewarding interrupt rotation and orrery-pillar cover.
     - **Rewards, Endgame Key & Return:** Drops *Staff of the Pale Crown*, *Silver Concord Star-Shards* (Lv 50 Epic Relic reagent), and the **Astrolabe Key of the Outer Veils** → forges **Seal of the Astrolabe (`seal_of_the_conclave`)**, 1 of 4 Sovereign Seals for the Lv 60 **Loom-Key**! An **Arcane Return Pad** (one-way shortcut unlocked after Malveron falls) returns the party straight to the Drowned Seawall vestibule.
   - **Off-Path Wonder — *The Whole Moon*:** Behind the Astrolabe's outer observation ring sits a small pedestal holding a fist-sized miniature projection of the **Pale Crown completely whole and unshattered**, slowly turning to a hushed harmonic chord (`WallMurals` + `Jellies`/orb light + `Sound`).

#### Quests, Factions & Implementation Prerequisites (`#387`)
- **Quest Line:** Anchored at the *Arcane Scholars of Mirelle* cliffside expedition camp overlooking the Sundered Coast (investigate the Tidal Causeway → recover Seraphine's Concord Prism → break the Star-Ash Titan's siphon → defeat Malveron & claim the Seal of the Astrolabe).
- **New Capabilities Needed:** (1) **Engine Submerged-to-Dry Air-Lock Membrane & Underwater Dome boundary** (first-class general Engine feature — cleanly separates outer underwater rendering/swimming from dry interior air without water-plane clipping); (2) **Boss-Add Spawner** (Seraphine's 3-way mirror split); (3) **Boss Phase/Immunity State Machine** (`Lunar Shell` ↔ `Gravity Well` pull); (4) **Rigid-Bone Rotating Orrery / Kinematic Hover Platforms**; (5) AssetGenerator Silver Concord marble/mirror/astrolabe prop kit + 6 Conclave creature looks.

---

## Part II — Veridia Wilderness Delve Coverage & Starter Hollow Variety

### A. Starter Hollow Variety Pass (`#427` — Already Open)
Before scaling delves further, 4 lightweight changes in `areas/src/dungeon/hollows.rs` and `game/src/encounters/hollows.rs` break the "uniform 31 m lattice with identical center packs" feel:
1. **Asymmetric Chamber Rhythm:** Mix tight `5.5 m` choke-antechamber rooms, medium `8.5 m` galleries, and one hero `11–13 m` vaulted cavern instead of uniform ~9 m domes on a 31 m grid; vary tunnel lengths (`18–38 m`) and introduce `±2.5 m` floor elevation steps between chambers.
2. **Quiet Storytelling Rooms:** Leave at least 1 non-boss chamber per hollow **free of combat** (containing environmental storytelling — collapsed miner's cart, old camp bedroll, or a sightline into the Wonder) to create genuine tension/release pacing.
3. **Bypassable & Asymmetric Encounters:** Replace centered 1–2 mob packs with wall-alcove ambushers, sleeping beasts on a side ledge (walkable around along the far wall), or a slow looping patrol across two linked chambers.
4. **Same-Theme Differentiation:** Give paired themes contrasting structural silhouettes (e.g., *Silkroot Grotto* = wide low-lit forest-root dome vs. *Emberweb Rift* = narrow, steep, smoking volcanic cleft).

### B. Four New Veridia Cyclic Delves Closing Every Biome & Level Gap (Lv 6–41)
All 4 build directly on our merged **`#385` `DelvePlan` + `#377` `Mechanism` + `#384` `Wonders` + `#380` `Sluice`** seams with **ZERO Engine changes**:

| # | Delve Name (`id`) | Veridia Region & Gap Filled | Band | Cyclic Beats & Signature Hook | Ecology (Existing Bestiary) | Bespoke Wonder |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1** | **Old Mariner's Barrow** (`old_mariners_barrow_delve`) | **Suncoast Downs** (`[550, 1000]`) — *fills the ONLY starter region with 0 dungeons!* | **Lv 6–9** | `seen-goal` through rusted iron ship-grate, `lock-key` (Mariner's Brass Key), `barred-return` tomb slab. Salt-spray chalk barrow with timber ship-ribs bracing the ceiling. | `barrow_skeleton`, `grave_wisp`, `cliff_harpy` (outside), Lv 9 *Bosun Haldrick* (`burial_guard` chassis). | *The Keel-Roof Shrine* — inverted driftwood longboat hull wedged into the barrow vault beneath a chalk skylight (`DaylightShaft` + `Sound(wonder_bell)`). |
| **2** | **The Drowned Chapelry** (`fen_drowned_chapelry`) | **Duskhollow Fen** (near *Vane's Crossing*) — *side delve echoing the Keep's themes* | **Lv 17–21** | `gallery` (collapsed bell-loft), mini-sluice drain (`#380` `Cycle` lowering waist-deep mire water to reveal a flooded crypt reliquary), `barred-return` lychgate. | `bog_skeleton`, `mist_wraith`, `murkwatcher`, `mire_croc`, Lv 21 *Chaplain Oren*. | *The Peat-Lantern Font* — sunken baptismal basin glowing with rising fen-wisps & drowned silver lilies (`ShallowPool` + `Wisps` + `Mist`). |
| **3** | **The Pyre-Kiln Ossuary** (`ashen_pyre_kiln`) | **The Ashen Marches** — *bridges Ash-Censer (20–24) into upper Abbey (26–34)* | **Lv 26–31** | `drop-in` (`4.2 m` ash-chute lip), twin `HazardZone` quarantine kilns (timed glowing draft vents with dry alcoves), `gallery` overlook, `barred-return` flue gate. | `ash_hound`, `plague_doctor_acolyte`, `blight_hulk`, `crypt_cleric`, Lv 30 *Kiln-Master Drel*. | *The Vitrified Choir* — ash-heat fused an entire alcove of bone & stone into iridescent black volcanic glass (`Crystals` + `ThermalVent` harmless + `Motes`). |
| **4** | **Siren's Tide-Vault** (`sundered_tide_vault`) | **Sundered Coast & Shattered Shoals** (near *Siren's Arch*) — *closes the massive Lv 25–42 Veridia gap & previews Conclave mechanics!* | **Lv 35–41** | `seen-key` behind Concord marble grille, optional flooded tidal passage (`SumpZone` + swim-out), `gallery` over drowned mosaic cistern, `lock-key` + `barred-return`. | `conclave_ritualist`, `mirror_wraith`, `tidal_elemental` / `murkwatcher`, Lv 40 *Tide-Cantor Lyra*. | *The Singing Tide-Organ* — sea-carved Concord flutes in the cliff wall that play haunting low harmonies as waves pulse through the sump (`WallMurals` + `ShallowPool` + `Sound`). |

---

## Part III — The Six Off-Continent Signature Dungeons (Continents II–IV, Lv 18–60) & Outer Veils

Designing these six ahead of their continents lets Astra spot shared Engine/Solvane systems *now* rather than refactoring later.

### 3. The Sunken Forge of Bel-Khaz (Lv 18–30 · Emerald Reach — *Ironspine Highlands*)
- **Core Fantasy:** *Industrial Dwarven Geothermal Foundry Gone Wild.* Blinding orange magma up-lighting colliding with turquoise glacial meltwater cascades, swirling volumetric steam, and colossal slow-turning bronze gears.
- **4 Wings & Cyclic Hooks:**
  1. *Upper Ore-Hoist & Slag Tunnels (18–22):* Mine-rail viaducts overlooking the Great Crucible below (`seen-goal` right from the entry bridge!) + `barred-return` hoist cage unlocked from Wing 3.
  2. *The Clockwork Sluice-Gates (21–25):* **Signature Spatial Mechanic — Interactive Steam-Vent Corridors:** Pullable brass pressure levers (`#377` `Mechanism`) trigger timed superheated steam-walls (`HazardZone`) that players can use **tactically to sever pursuing `goblin_scrap_crew` / `steam_sapper` trains** or time their sprint across!
  3. *The Great Crucible Floor (24–28):* Catwalks & poured-slag canals; cooling a slag trough with glacial meltwater (`#380` sluice variant) forms a walkable basalt crust bridge to a hidden dwarven cache.
  4. *The Magma-Heart Foundry (27–30):* Suspended central star-iron anvil over open molten rock.
- **Bosses & Spatial Fights:**
  - *Foreman Rust-Spanner* (Lv 23, Control Room): `Steam-Lance` line telegraph + clockwork hound add; drops *Sluice-Key* & *Brass Pressure-Gauntlets*.
  - *Furnace-Four Slag Colossus* (Lv 27, Crucible): `Molten Slam` + **50% HP plate-shed** (-30% armor, +20% haste, spawns cooled ember adds).
  - *Runesmith Thorek Ash-Beard* (Lv 30, Magma-Heart): `Seismic Fire-Wave` radiating across the anvil bridge (jump/step onto cooled perimeter ribs); yields *Bel-Khaz War-Hammer*, *Scroll of Star-Iron Tempering*, and **Endgame Seal #1 (`seal_of_the_forge`)**.
- **Signature Wonders (1/wing):** *The Quench-Fall* (glacial waterfall hitting lava in permanent rainbow steam), *The Unstruck Bell-Mold* (glowing gold-veined bronze casting pit), *The Whispering Bellows*, *Thorek's Cooling Crucible*.

### 4. The Root-Maw Abyss (Lv 25–38 · Emerald Reach / Under-Roots Border — *Chasm of Falling Roots*)
- **Core Fantasy:** *250-Metre Vertical Descent from Sunlit Sylvan Canopy into Bioluinescent Under-Roots.* Doubles as a **live vertical zone connector** exiting directly into *Deep Basalt Caverns*!
- **4 Wings & Cyclic Hooks:**
  1. *The Hanging Root-Bridges (25–29):* Braided colossal redwood root-spans (`fx_roots` scaled monumental) crossing a misty 250 m sinkhole; knockback-aware positioning & fallen-canopy shortcut vine-ladders (`Character::climbs`).
  2. *The Sap-Weeping Gallery (28–33):* Ringed limestone cliff ledges bleeding amber sap on the Sylvan side and violet shadow-veins where **House Drath** built a sleek obsidian outpost balcony overlooking the chasm.
  3. *The Spore-Choked Throat (31–36):* Vertical spiral of giant bioluminescent shelf-fungi platforms (`prop_shelf_fungi` macro-scale) descending through drifting spore-mist (`LocalFog`) with optional `drop-in` shortcuts onto springy mushroom caps.
  4. *The Abyssal Maw Floor (34–38):* Flooded black-water basin beneath 200 m waterfalls, opening into the Under-Roots road.
- **Dual-Faction Twist:** Slaying `house_drath` raises Sylvan `singers_of_the_deep_root` / `high_council_of_sylvaris`; aiding rival Umbral houses shifts standing with `shadow_houses_of_nyx_vael`!
- **Bosses:** *Thorn-Warden Briarsong* (Lv 31 — `Living Roots` snare+thorns), *Arch-Weaver Vexis of House Drath* (Lv 35 — `Drath Dominion` party-charm / solo hold on the obsidian balcony), *The Mycelial Leviathan* (Lv 38 — `Spore Cloud` + tendril adds in the flooded basin; drops *Tears of the Deep Root*).
- **Signature Wonders:** *The Sky-Eye Shaft* (looking 250 m straight up to a coin-sized sunlit forest crown), *The Amber Heart-Tap*, *The Drath Loom-Balcony*, *The Black Mirror Basin*.

### 5. Cinderwick Under-Vaults (Lv 28–40 · Ashen Archipelago — *Cinderwick ↔ Emerald Reef*)
- **Core Fantasy:** *Clockwork Sewers + Hidden Pirate Drydock.* **Two live zone entrances** (city sewer-grates in Cinderwick ↔ sea-gate in Emerald Reef), turning the dungeon into a genuine smuggler shortcut across the island!
- **4 Wings & Cyclic Hooks:**
  1. *The Soot-Choked Bilge Sewers (28–32):* Brick aqueducts, leaking brass steam-pipes, and iron street-grates letting city lantern-light & rain drip from Cinderwick above.
  2. *The Spinning Gear-Works (31–36):* Vertical chamber of tidal-driven Silver Concord bronze cogs (`Body::kinematic` rotating timing bridges & ward-turrets); aligning two gear-locks opens the floodgate shortcut to the Treasury.
  3. *The Smugglers' Drydock Cove (33–38):* Volcanic blowhole sunbeam lighting a **beached multi-deck corsair brigantine** floating in glowing turquoise tidewater, complete with climbable rigging & periodic surfacing kraken tentacles!
  4. *The Governor's Drowned Treasury (36–40):* Submerged vault reached through **underwater air-pocket chambers** (reusing Engine's `#387` air-lock/dome boundary!).
- **Faction Choice:** Smuggled trade ledgers looted inside can be turned in to **either** `cinderwick_trade_cartels` or `valenport_admiralty`.
- **Bosses:** *Bilge-Baron Skrixx* (Lv 34, Brigantine Deck — `Swivel-Cannon` cone telegraph across ship decks), *The Tide-Clock Automaton* (Lv 37, Gear-Works — `Gear-Shift Ward` **6 s spell-reflection cycle**), *Captain Marlowe the Drowned* (Lv 40, Treasury — `Twin Cutlass Flurry` + `Ghostly Broadside` across the flooded vault).
- **Signature Wonders:** *The Blowhole Sun-Mast*, *The Eternal Tidal Escapement*, *The Kraken's Barnacle Bell*, *The Sunken Sovereign Ledger*.

### 6. Ziggurat of the Shattered Fang (Lv 35–48 · Ashen Archipelago — *Veil-Scarred Basin*)
- **Core Fantasy:** *Monsoon-Drenched Basalt Step-Pyramid Beneath an Open-Air Emerald Veil-Tear.* Reverses the underground dungeon trope: players **ascend** through cascading waterfalls and dragon-head sluices toward an open tropical storm summit crackling with green planar lightning!
- **4 Wings & Cyclic Hooks:**
  1. *Waterfall Forecourt & Serpent Steps (35–40):* Slick black basalt plazas, cascading dragon-head sluices, jungle ambush ledges, and an exterior stone serpent-tail stair (`barred-return` from Wing 3).
  2. *The Drowned Sluice-Temples (38–43):* Moss-choked interior water-temples where waterfalls roar through carved serpent jaws; diverting one jaw-sluice (`#380` `Water` solver) reveals Kaelor's hidden vault.
  3. *The Hall of Shed Scales (41–46):* Pillared inner sanctum lit by emerald fire-braziers and glowing sacrificial pools.
  4. *The Open-Air Rift-Altar Summit (45–48):* Stepped pyramid apex open to torrential tropical rain (`WeatherSystem` emerald storm spot + `Lightning` green-tinted flashes!).
- **Bosses:** *High Hierophant Ssketh* (Lv 43 — `Venom Pool` dynamic poison pools + giant temple cobra adds), *Kaelor the Rift-Scarred* (Lv 45 — interruptible `Veil-Lightning` + <35% HP enrage), *Azzaroth, Echo of the Shattered Fang* (Lv 48 — `Emerald Storm` summit fight; yields **Endgame Seal #2 `seal_of_the_fang`**).
- **Signature Wonders:** *The Emerald Curtain Fall*, *The Jade Serpent-Heart*, *The Molted Skin Reliquary*, *The Crack in the Rain*.

### 7. Hall of the Frost-Thane (Lv 48–58 · Frozen Crown — *The Sundered Fjord*)
- **Core Fantasy:** *Titanic 12-Metre Giantkin Fortress + Elder War Faction-Flip Hub.*
- **Two Unforgettable Twists:**
  1. **Monumental Scale (`12 m` Giant Architecture):** Steps are waist-high (`Character::climbs` / rubble side-ramps for human-sized players!), banisters tower overhead, and roaring iron furnace-braziers cast 8 m Stoneborn silhouettes through blowing spindrift across the aurora-lit fjord.
  2. **Dynamic Elder War Attitude:** Players aligned with `stoneborn_thanes` walk the entire Hall **peacefully as a quest & Giant-forged crafting hub**; `scalebound_broods` allies storm it as a 4-wing raid dungeon!
- **4 Wings:** *Brazier Ramparts & Gate of Skulls* (48–52) → *Great Mead-Hall of the Jotun* (50–55, piped volcanic steam & fossilized dragon skulls) → *Rune-Anvil Barracks & Foundry* (52–56) → *Throne of the Frost-Thane* (55–58).
- **Bosses:** *War-Smith Hrungnir* (Lv 54 — `Superheated Floor` dynamic lava-iron panels + rune-golem adds), *Jarlkona Skadi the Glacier-Breaker* (Lv 56 — `Chain-Blizzard` + twin dire polar war-bears), *King Torvald, The Frost-Thane* (Lv 58 **Sovereign**, 12 m giant — `Glacial Sweep` + `Avalanche Stomp`; yields **Endgame Seal #4 `seal_of_the_crown`, Scalebound path**).
- **Signature Wonders:** *The Dragon-Rib Chandelier*, *The Steam-Carved Ice Organ*, *The Uncooled Rune-Hearth*, *The Fjord-Edge Crown Balcony*.

### 8. Sky-Roost of Vaelryx (Lv 52–60 · Frozen Crown — *The Aurora Peaks & Crown-Rim*)
- **Core Fantasy:** *Open-Sky Alpine Dragon Citadel Above a Bottomless Cloud Sea — Elder War Mirror of the Frost-Thane.*
- **Two Unforgettable Twists:**
  1. **Open-Sky Altitude & Subsurface Glacial Ice:** Basalt wind-bridges span a luminous sea of clouds (`LocalFog` cloud deck below) under emerald auroras and the full shattered Pale Crown arching overhead; wind-buffet gusts demand footing behind carved ice fins.
  2. **Elder War Mirror Hub:** `scalebound_broods` allies ascend peacefully for dragon-pact quests & endgame Veil attunement; `stoneborn_thanes` allies storm the citadel!
- **4 Wings:** *Wind-Bridge Ascent & Wyvern Aerie* (52–56) → *Gallery of Fallen Titans* (54–58, ice colonnade + planar doorway) → *Hoard-Caverns of Frozen Gold* (56–59, geothermal caves of melted Concord gold encased in clear ice) → *Crown-Rim Perch of Vaelryx* (58–60, circular open-sky crater + summit **Shimmering Veil-Gate**).
- **Bosses:** *Aurelion the Cinder-Wing* (Lv 57 — `Gold-Flame Breath` + `Cave-In Tremor`), *Kaelithra, Warden of the Veil-Gate* (Lv 58 — `Chain-Lightning Arc` + planar elemental adds; yields **Endgame Seal #4 `seal_of_the_crown`, Stoneborn path**), *Vaelryx the Pale-Crowned* (Lv 60 **Sovereign Elder Dragon** — **directional front `Tempest Breath` / rear `Tail Swipe` / `Wing Buffet` + 15 s airborne half-damage phase with wyrm adds**; drops *Essence of the First Sculpting* & opens the Veil-Gate).
- **Signature Wonders:** *The Cloud-Sea Arch*, *The Frozen Gold Cascade*, *The Aurora Prism Gallery*, *The Threshold of the Nine Thrones*.

### 9. Endgame Pinnacle Threshold — The Outer Veils (Lv 60+, `data/endgame.json`)
Once a player forges their personal **Loom-Key** from the 4 Sovereign Veil-Seals (*Forge*, *Fang*, *Astrolabe*, *Crown*), the **Shimmering Veil-Gate** atop Sky-Roost opens into the post-60 planar wings:
- **Four Elemental Veils (*Flame, Tide, Gale, Stone*):** Built as high-contrast planar variations reusing all our previous dungeon tech—magma bridges (Bel-Khaz), submerged pressure-domes (Conclave), open-sky wind-arches (Sky-Roost), and titanic monolith geometry (Frost-Thane)—each testing mastery of its element before unlocking the **Dominions of the Nine Thrones**.

---

## Part IV — Shared Cross-Dungeon Capabilities & Recommended Roadmap for Astra 6.3

Instead of building one-off code per dungeon, **six general capabilities** unlock virtually every remaining dungeon in the game:

| # | Shared Capability | Repo / Seam | Dungeons Unlocked | Notes |
| :--- | :--- | :--- | :--- | :--- |
| **1** | **Canonical Boss-Add Spawner & Leash Seam** | `Solvane` (`rules` + `game/src/host.rs`) | **Abbey** (Matron), **Conclave** (Seraphine split), **Bel-Khaz** (Rust-Spanner, Slag Colossus), **Root-Maw** (Leviathan), **Ziggurat** (Ssketh), **Frost-Thane** (Hrungnir, Skadi), **Sky-Roost** (Kaelithra, Vaelryx) | Resolves **9+ `unsupported` notes** already sitting in `data/bestiary.json` in one clean seam! |
| **2** | **Dynamic Combat Ground Hazard Pools** | `Solvane` (`host_mechanisms.rs` / `HazardZone` extension) | **Abbey** (Corvus `Blight-Mist Censer`), **Ziggurat** (Ssketh `Venom Pool`), **Frost-Thane** (Hrungnir `Superheated Floor`) | Extends `#385`'s authoritative site-scoped `HazardZone` to support timed combat-spawned floor pools synced to late joiners. |
| **3** | **Glazed / Fractured Gothic Glass & Built-Window Sun-Shafts** | `Engine` (`masonry` + `DaylightShaft` generalization) + `AssetGenerator` | **Keep III** polish (`#382` teeth-glass fix), **Abbey** (`#386` Greenhouses + Nave of Weeping Candles), **Frost-Thane** (ice windows) | Replaces alternating triangle shards with authentic fractured leaded-glass frames + angled interior `LocalFog::haze` sunbeams through masonry lancets. |
| **4** | **Submerged-to-Dry Arcane Air-Lock Membrane & Underwater Dome** | `Engine` (`water` + `physics_character` + `render`) | **Vault of the Pale Conclave** (`#387`), **Cinderwick Under-Vaults** (Drowned Treasury), **Outer Veils** (Veil of Tide) | First-class general Engine boundary allowing seamless swim-to-dry crossing & viewing dark ocean silhouettes outside a dry translucent dome without water-plane clipping. |
| **5** | **Kinematic Moving Platforms & Rotating Mechanical Rigs** | `Engine` (`Body::kinematic` carry + rigid `spin` rig) + `Solvane` host clock | **Vault of the Pale Conclave** (Astrolabe Orrery + hover platforms), **Cinderwick** (Spinning Gear-Works), **Bel-Khaz** (Hoist & Sluice-Gates) | Drives moving bridges & rotating rings from the same deterministic host clock used by `#380` sluices & `#385` hazards. |
| **6** | **Faction-Gated Dungeon Attitude & Dual-Entrance Zone Links** | `Solvane` (`host_factions.rs` + `areas/src/dungeon.rs`) | **Keep** (Morvath courtyard stealth), **Root-Maw Abyss** (surface ↔ Under-Roots), **Cinderwick** (sewer ↔ sea-gate), **Frost-Thane & Sky-Roost** (Elder War mirror hubs) | Lets a single dungeon seamlessly behave as a hostile raid or peaceful allied hub based on faction standing, and exit into a second biome/zone. |

*(Additional small combat stats already flagged `unsupported` in `data/bestiary.json`: **Spell Reflection** for Tide-Clock Automaton, **Boss Phase / Immunity State Machine** for Star-Ash Titan's `Lunar Shell` ↔ `Gravity Well`, and **Directional Front/Rear Boss Facing + Airborne Phase** for Vaelryx.)*

---

### Suggested Execution Order for the Coordinator

1. **Immediate Quick Polish & Closure (Veridia Foundation Complete):**
   - Close out Duskhollow Keep's open visual/lighting/art QA items (`#374`, `#375`, `#379`–`#383`), add Duskhollow Keep & the 3 `#385` delves to `data/world/veridia/destinations.json`, and run the `#427` Starter Hollow variety pass.
2. **Next Veridia Delve Wave (Zero Engine Changes, High Playability Value):**
   - Ship the 4 missing Veridia delves (*Old Mariner's Barrow* Lv 6–9, *Drowned Chapelry* Lv 17–21, *Pyre-Kiln Ossuary* Lv 26–31, *Siren's Tide-Vault* Lv 35–41) on our proven `#385` cyclic delve core so **every Veridia biome & every level band from Lv 3 to Lv 42 has playable dungeon content**.
3. **Veridia Signature Dungeon #3 — The Blighted Abbey of Saint Veyn (`#386`, Lv 22–34):**
   - Unlocks Shared Capabilities **#1 (Boss Adds)**, **#2 (Dynamic Combat Ground Hazards)**, and **#3 (Fractured Glass & Built-Window Sun-Shafts — immediately improving Keep III too!)**.
   - Natural 4-PR vertical slice (same proven cadence as Duskhollow Keep):
     - *Prep:* Step-0 concepts + AssetGenerator monastic/apothecary kit + Abbey creature looks.
     - *Abbey I:* Quarantine Cloister + Ash-Pyre Yard + `seen-goal` Nave view + *Unblighted Lilac*.
     - *Abbey II:* Alchemical Greenhouses + Corvus (`Blight-Mist Censer` ground pools) + *Weeping Alembic*.
     - *Abbey III & IV:* Nave of Weeping Candles (Matron + acolyte adds) + Leper Catacombs (Abbot Veyn + purification braziers + drainage postern shortcut).
4. **Veridia Signature Dungeon #4 — Vault of the Pale Conclave (`#387`, Lv 42–52):**
   - Unlocks Shared Capabilities **#4 (Submerged Air-Lock & Underwater Dome)**, **#5 (Rotating Orrery / Kinematic Platforms)**, and **Boss Phase/Immunity + Mirror-Split** — completing **100% of Veridia's signature dungeons** and establishing the first Sovereign Veil-Seal loop!
5. **Continents II–IV Signature Dungeons (6 Dungeons) → Outer Veils (Lv 60+):**
   - Each continent brings its paired dungeons using the 6 already-proven shared capabilities (Emerald Reach: *Bel-Khaz* + *Root-Maw*; Ashen Archipelago: *Cinderwick* + *Ziggurat*; Frozen Crown: *Frost-Thane* + *Sky-Roost* → *Outer Veils*).
