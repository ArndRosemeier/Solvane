# Chapter 05: Visual Art & Engine Direction Bible — *The World of Solvane*

> **Document Owner:** Principal Art Director & Technical Visual Lead  
> **Canonical Era:** Age IV — The Frontier Age (Year **612 AS**, After Sundering)  
> **Target Rendering Tier:** Next-Gen Unreal-Engine-5-Class Real-Time PBR (Dynamic GI, Nanite-Grade Micro-Geometry, Volumetric Fog/Clouds, Physically Grounded Exposure)  
> **Character Technology Baseline:** [`ArndRosemeier/Actors`](https://github.com/ArndRosemeier/Actors) (starting head start for humanoid topology, Unreal-mannequin `game_engine` rig, 10-race proportions, and 3D bind-pose skin patterns — treated as a **modular foundation, not a hard ceiling**, with explicit AAA extension seams in Section 4.7)

---

## 1. Core Visual Pillars ("Grounded Next-Gen High Fantasy")

**Solvane** rejects both flat stylized cartooning and sterile hyper-modern grit. Its aesthetic mandate is **Grounded Next-Gen High Fantasy**: an ancient, weathered, physically believable world where magic, towering Elder Kin, and celestial scars exist inside real optics, real weight, and real atmospheric light. Every frame should feel like a living frontier you can smell—wet pine resin, sea salt on limestone, woodsmoke, forge ozone, and damp crypt stone—rather than an amusement park or a glowing mobile-game arena.

### 1.1 Photorealistic PBR Material Discipline
Every surface in Solvane is authored against physically measured albedo, roughness, and specular targets so dynamic lighting behaves consistently across biomes and times of day:

| Material Class | Linear Albedo Range (sRGB Approx.) | Roughness Range | Metallic | Key Authoring Rule |
| :--- | :--- | :--- | :--- | :--- |
| **Fresh Snow / Alabaster** | `0.72–0.85` (`#D8DEE4`–`#EAECEF`) | `0.45–0.75` (glaze crust `0.20`) | `0.0` | Never clip pure white (`#FFFFFF`); preserve micro-sparkle normal detail for Pale Crown moonlight. |
| **Weathered Limestone / Marble** | `0.42–0.65` (`#9E9688`–`#C9BEA9`) | `0.62–0.88` (wet: `0.18–0.32`) | `0.0` | Layer lichen, salt crust, and water-streak darkening in vertical crevices. |
| **Dark Basalt / Obsidian** | `0.04–0.14` (`#16181E`–`#363A42`) | Basalt `0.70–0.90`; Obsidian `0.12–0.28` | `0.0` | Never crush to `#000000`; rely on wet specular rim catch and oblique light to separate silhouettes. |
| **Living Bark / Aged Timber** | `0.08–0.24` (`#38291A`–`#70543B`) | `0.78–0.95` (rain-soaked: `0.35–0.50`) | `0.0` | Strong directional grain + cavity moss in ambient-occluded grooves. |
| **Forged Steel / Iron Plate** | `0.52–0.74` (edge wear), `0.18–0.35` (forged dark iron) | `0.22–0.48` (oiled/burnished); rust pits `0.75–0.92` | `0.88–0.96` (`0.0` in rust/grime) | Metalness must drop to `0.0` in oxidized crevices, soot, and mud splatters. |
| **Tanned Leather / Wool / Linen** | `0.06–0.32` (dyed wools up to `0.45`) | `0.68–0.92` (worn leather edges `0.42–0.55`) | `0.0` | Include sheen/fuzz micro-roughness on cloth and crease-cracking normal maps on leather. |

* **Dynamic Porosity & Wetness:** Rain, river spray, coastal mist, and subterranean condensation dynamically darken porous albedo (stone, dirt, wood, cloth) by `25–45%` while tightening roughness to `0.12–0.28` on smooth surfaces and spawning planar water ripples in cobblestone hollows.

### 1.2 Physically Plausible Lighting (Lumen-Style Dynamic GI)
* **Zero Fake Ambient Fill:** Outdoor nights and deep dungeon interiors must **never** be lifted with uniform grey-blue ambient light. Shadow density comes from real multi-bounce global illumination (Lumen-tier sky/surface bounce) and physically decaying local light sources.
* **True Chiaroscuro & Eye Adaptation:** Stepping from sunlit Veridian roads into a dungeon gatehouse or emerging from the Under-Roots into Emerald Reach sunlight triggers smooth, natural exposure adaptation (`1.2–2.5 s` transition). Dark spaces remain genuinely dark until pierced by torch, lantern, hearth, spell, or moonlight.
* **Shadow Fidelity:** Directional sun, Pale Crown moonlight, and primary dynamic torches cast crisp-to-penumbra shadows with contact micro-shadowing across armor plates, boots, cobblestones, and foliage.

### 1.3 Volumetric Atmosphere, Fog & Weather
* **Layered Aerial Perspective:** Large vistas rely on physically stratified height fog and Mie-scattering atmosphere so foreground silhouettes, mid-ground contested ruins, and distant coastal citadels separate cleanly across multi-kilometer draw distances.
* **Volumetric Light Shafts:** Sunbeams slicing through cathedral redwoods in the Emerald Reach, pale moonlight cutting through gothic arrow slits in Duskhollow Keep, and forge haze rising through Khaz-Dûrn shafts must react to real shadow casters and local particle density.
* **Living Wind Fields:** Global and localized wind vectors drive synchronized movement across tree canopies, tall frontier grass, rain streaks, hanging banners, torch smoke, and character capes (`Actors` cape bone chains).

### 1.4 Monumental Architectural Scale
* **True Verticality & Real-World Mass:** Ruins, bridges, aqueducts, cavern drops, and citadels are proportioned to dwarf mortal travelers. A Silver Concord Way-Spire, a cathedral redwood trunk, or a Stoneborn Giant gate should force players to tilt the camera upward.
* **Micro-Polygon Weathering:** Edges of dressed stone are chipped, stair treads are hollowed by centuries of boots, and mortar joints recede in true geometry—never flat-shaded boxes with painted brick wallpaper.

### 1.5 Visual Red Lines (Explicit Bans)
The following shortcuts are **strictly prohibited** across all environments, characters, VFX, and promotional renders:
1. **No "Mobile-Game Neon VFX":** No oversaturated cyan/magenta laser slashes, blinding bloom halos around routine swords, floating arcade damage rings, or glowing plastic trim on standard armor. Magic is rare, elemental, optical, and grounded in smoke, refraction, embers, frost, and sound.
2. **No "2D Diorama" or "Toybox Miniature" Shortcuts:** No shallow tilt-shift blur that makes landscapes look like tabletop models, no flat billboard cliffs, and no compressed miniature distances where cities sit 100 meters apart.
3. **No Cartoon/Chibi Proportions:** Small playable races (`dwarf`, `halfling`, `goblin`) strictly obey the `ArndRosemeier/Actors` adult-proportion law (`MAX_HEAD_SCALE = 1.10`) so they read as weathered, proportionate small adults—never cartoon mascots.
4. **No Plastic Specularity:** Skin, leather, stone, and fabric must never exhibit uniform glossy sheen. Specular highlights belong on wet surfaces, polished metal edges, eyes, Drakeborn scales, and Giantkin mineral facets.

---

## 2. Skyboxes, Time-of-Day & Weather Grammar

Solvane's sky is both an iconic visual signature and an active gameplay clock. Every outdoor zone shares a unified celestial rig so players can orient themselves by the sun, the shattered moon, and approaching weather fronts.

### 2.1 *The Pale Crown* — Canonical Celestial Specification
Six centuries ago during the **Moon-Sundering** (Year 0 AS), Solvane's smaller second moon was torn apart by the Shattered Conclave. Today, **The Pale Crown** anchors every outdoor night and twilight skybox across the world:

![The Pale Crown — Canonical tilted orbital perspective over twilight horizons](./art/01_pale_crown_horizon.jpg)

* **Geometry & Perspective:** Rendered in **true tilted orbital perspective**—a visibly fractured, cratered lunar core flanked by a sweeping, tapered ribbon of silver-white planetary debris fragments arching diagonally across the celestial dome. Major boulder-shards cluster near the core and thin into fine luminous dust tails along the orbital plane.
* **Physical Illumination:** Both the fractured core and every major debris cluster share a **consistent solar terminator** (directional phase shading from Solvane's sun). Shards in shadow fall cleanly into slate-grey earthshine; sunlit faces gleam pale alabaster-silver (`#DCE4F2`).
* **Continental Latitude Shift:** The orbital arc's elevation angle shifts realistically by continent: sweeping low and dramatic across Veridia's horizon, arching high through breaks in the Emerald Reach canopy, cutting diagonally above the Ashen Archipelago's volcanic plumes, and rising steeply across the aurora-veiled skies of the Frozen Crown.
* **Hard Visual Prohibitions:**
  * **NEVER** depict The Pale Crown as a flat, symmetrical Saturn-eclipse ring encircling a round orb.
  * **NEVER** add cartoonish radial god-rays, anime lens flares, or vertical laser beams firing out of the moon.
  * **NEVER** tint the moon neon purple or teal; its lunar regolith is strictly cool silver-ivory, altered only by natural atmospheric haze (warm amber near the horizon, crisp silver at zenith).

### 2.2 Time-of-Day Lighting & Color-Temperature Curve

| Phase | Sun / Moon Elevation | Key Light Kelvin | Sky Zenith / Horizon | Atmosphere & Gameplay Mood |
| :--- | :--- | :--- | :--- | :--- |
| **Dawn** | `-4°` to `+8°` | `3200K–3800K` | Slate indigo `#2D3B52` → apricot mist `#D99B66` | Cold valley ground-fog lifting; harbor lanterns dimming; sharp dewy highlights on grass and armor. |
| **Golden Hour (AM/PM)** | `+8°` to `+18°` | `3600K–4500K` | Cerulean `#4B6D91` → warm honey `#E6B87A` | Long dramatic raking shadows across masonry and bark; deep cool blue GI bounce (`7000K+`) in crevices. |
| **High Noon** | `+35°` to `+70°` | `5500K–6200K` | Clear steel-blue `#4E749E` → pale haze `#B8C7D4` | Neutral crisp visibility; relies on drifting cloud shadows, material roughness contrast, and architectural depth rather than heavy LUT grading. |
| **Blue Hour / Twilight** | `-2°` to `-8°` | `6500K–9000K` | Deep cobalt `#1A253B` → ember-copper rim `#8C513A` | **The Pale Crown** emerges clearly; city windows, waypost lanterns, and hearth braziers switch on and immediately claim focal hierarchy. |
| **Pitch-Dark Frontier Night** | Pale Crown key (`+15°`–`+55°`) | `6500K–8000K` | Midnight navy `#0B111C` → dark slate `#16202E` | Genuinely dark outside settlements. Unlit pine woods, fens, and ruins drop near black levels; moonlight cuts silver edges while torches dictate survival radius. |

### 2.3 Light-Source Hierarchy & Color-Temperature Budget
To prevent visual chaos during solo and small-group (1–4 player) dungeon delves—and future-expansion raids—all dynamic lights obey a strict four-tier color-temperature and intensity grammar:

1. **Mortal Firelight — Torches, Lanterns, Campfires & Braziers (`2400K–2800K`):**
   * Warm amber-orange (`#FF9E44` to `#FF7B29`), physically inverse-square attenuation.
   * Subtle organic flicker (combined low-frequency breeze sway + minor `±8%` intensity modulation; never rapid strobe).
   * Primary gameplay light source in night travel and dungeons: casts warm Lumen GI bounce off rain-slicked plate armor, faces, and wet cobbles, producing iconic warm-vs-cool contrast against `6500K–8000K` Pale Crown moonlight.
2. **Celestial Moonlight — *The Pale Crown* (`6500K–8000K`):**
   * Cool, desaturated silver-blue (`#B8CCE6`), directional shadows, low ambient fill.
   * Always yields locally to warm `2400K–2800K` torchlight pools so players feel sheltered inside campfire rings and watchtower light.
3. **Planar Anomalies — Restrained *Veil-Tear* Refraction:**
   * Veil-Tears are **optical ruptures in atmosphere**, never opaque glowing portals.
   * Rendered via localized heat-haze distortion, index-of-refraction lensing, fractured storm-cloud silhouettes, and restrained spectral edge dispersion (muted planar emerald `#3EB88A` or abyssal indigo `#4F5BD5` caustics reflected on wet stone).
   * Strict HDR bloom cap (`≤ 1.8×` local exposure ceiling) so Veil-Tears read as uncanny, physical atmospheric wounds.
4. **Subterranean Bioluminescence (The Under-Roots):**
   * Fungal seas and crystal seams emit soft, low-lux teal/cyan (`480–505 nm`, `#3AA8A0`) and muted spore-amber (`#C98C3E`) with tight falloff (`4–12 m`), illuminating damp cliff faces and fungal silhouettes without washing out deep-cavern blacks.

### 2.4 Weather Grammar & *Star-Ash* Events
* **Regional Weather Systems:** Dynamic precipitation shifts roughness, puddle accumulation, fog density, and ambient soundscapes across coastal squalls (Veridia), misty sun-showers (Emerald Reach), volcanic ash-haze and tropical monsoons (Ashen Archipelago), and horizontal blinding spindrift (Frozen Crown).
* **Signature Event — *Star-Ash* Fall:** Periodically on clear nights, fine dust from The Pale Crown's debris ring enters Solvane's upper atmosphere:
  * **Visual Signature:** A hushed, slow-drifting snowfall of pale silver-grey mineral ash. Only `0.5–1.5%` of falling particles catch tiny, fleeting specular/emissive glints (`#E8F0FF`) as they tumble through moonlight—never a fireworks shower or glittery blizzard.
  * **Surface Interaction:** Leaves a faint dusty silver patina (`roughness 0.85`, subtle micro-sparkle) across cloak shoulders, thatched roofs, and cobbles that vanishes after rain or dawn breeze.
  * **Gameplay Readability:** Signals heightened nocturnal peril—awakening dormant undead patrols, intensifying arcane ley-fluctuations, and drawing out planar scavengers.

---

## 3. Biome Color Scripts & Architectural Languages

Every continent—and every one of the 10 playable races' capital cities—must be identifiable from a single silhouette screenshot before a nameplate or map label ever appears.

### 3.1 Continent 1: Veridia — *The Sun-Lit Heartland*
* **Biome Palette:** Weathered Limestone `#C9BEA9`, Misty Pine `#3D5241`, Harvest Ochre `#B89352`, Rain-Slick Slate `#54616B`, Hearth Lantern `#E89A48`, Red-Ochre Crag `#8A4B34`, Fen Peat `#3B3A32`.
* **Environment Mood:** Vast temperate river basins, conifer highlands, rain-heavy misty fens, red-crag border steppes, and sundered southern coasts unified by long sightlines, winding cobblestone trade roads, and half-reclaimed Silver Concord stonework.

| Capital City | Race | Architectural Silhouette & Materials | Lighting & Atmospheric Cue |
| :--- | :--- | :--- | :--- |
| **Valenport** | Human | Monumental stepped coastal citadel and deepwater harbor. Salt-weathered limestone seawalls, repurposed Silver Concord arched aqueducts, slate-shingle guildhalls, wrought-iron harbor cranes, and timber merchant wharves. | Crisp sea-salt haze, high-contrast golden-hour reflections off wet quay cobbles, and dense clusters of warm `2600K` harbor lanterns piercing evening coastal fog. |
| **Oakhaven** | Human | Rugged northern frontier keep and timber-bastion town. Heavy mortared fieldstone curtain walls, dark pine-resin stained timber frames, steep snow-shedding cedar-shingle roofs, iron-bound palisades, and watchtower beacons. | Raking misty forest sunlight, drifting woodsmoke from stone chimneys, and high-visibility watchfire braziers (`2400K`) cutting through cold pine-valley fog. |
| **Brambleford** | Halfling | Pastoral riverside burgh and terraced hillside shire. Earth-bermed turf-and-moss roofs, warm kiln-fired terracotta brick chimneys, limewashed cob plaster, low arched stone river-bridges, round oak-framed leaded-glass windows, and thriving kitchen gardens. | Soft golden afternoon haze, warm `2400K` interior hearth-spill glowing through round leaded windows, and low brass post-lanterns flanking cobbled footpaths. |
| **Grom-Vash** | Orc | Brutalist war-citadel anchored into Veridia's eastern Red Crags. Colossal uncut iron-stone megaliths lashed with blackened forged chains, fire-hardened hardwood palisades, stretched beast-hide war-banners, wide terraced muster grounds, and iron-cage watchfires. | Harsh raking steppe-highland sunlight, windblown ochre dust plumes, and fierce crimson-orange war-bonfires (`2200K–2500K`) casting stark heroic shadows over massive stone totems at night. |

---

### 3.2 Continent 2A: The Emerald Reach — *Canopy & Coast*
* **Biome Palette:** Cathedral Redwood Bark `#5A3A28`, Sunlit Canopy Moss `#4A6B38`, Silver-Bark Birch `#C8C7BD`, Coastal Alabaster `#DCE0E6`, Volumetric Sunbeam Gold `#E8C478`, Cascading Waterfall Mist `#B9CED6`.
* **Environment Mood:** Vertical, awe-inspiring primordial forest where redwood trunks rival fortress towers, plunging waterfalls mist into sheer canyon rifts, and alabaster coastlines meet sunlit surf.

| Capital City | Race | Architectural Silhouette & Materials | Lighting & Atmospheric Cue |
| :--- | :--- | :--- | :--- |
| **Sylvaris** | Elf | Soaring coastal-and-canopy citadel of fluted alabaster, pale veined marble, and brushed silver-bronze filigree. Slender cantilevered sky-bridges, tall lancet arches, translucent mother-of-pearl skylights, and living silver-bark trees trained directly into courtyard colonnades. | Luminous reflected sky-bounce off pale marble by day; cool, sculptural `7200K` Pale Crown moonlight grazing fluted spires at night, accented by subtle silver-white moon-glass lanterns. |
| **Vael-Root** | Sylvan | Seamless **grown-architecture** suspended across cathedral redwoods—zero nails or cut-stone scars. Woven living heartwood terraces, braided living-root suspension bridges, moss-cushioned amphitheaters, and hollowed bough sanctuaries draped in seasonal canopy foliage. | Dramatic diagonal volumetric sunbeams slicing through misted canopy leaves; warm natural sap-amber bioluminescence (`2800K–3200K`) nestled softly inside bark hollows at night. |

---

### 3.3 Continent 2B: The Under-Roots — *Subterranean Depths*
* **Biome Palette:** Wet Abyssal Basalt `#1E2229`, Fractured Obsidian `#12131A`, Fungal Bioluminescent Teal `#3AA8A0`, Deep Magma Forge `#D95826`, Ironspine Granite `#4A4F57`, Umbral Shadow-Violet `#6F3CC4`.
* **Environment Mood:** Seamless vertical plunge from the Emerald Reach's roots and Ironspine peaks into colossal kilometer-wide caverns housing glowing fungal seas, subterranean rivers, volcanic fissure-forges, and pitch-black abyssal chasms.

| Capital City | Race | Architectural Silhouette & Materials | Lighting & Atmospheric Cue |
| :--- | :--- | :--- | :--- |
| **Khaz-Dûrn** | Dwarf | Monumental geometric mountain-root bastion carved directly into the Ironspine Gate from living granite and dark basalt. Massive chamfered octagon pillars, deep-chiselled angular relief friezes, riveted bronze floodgates, stone aqueducts channeling molten magma, and vaulted bridge-halls spanning subterranean gorges. | Intense `2200K–2600K` forge-fire and magma uplighting washing warm orange across chiseled granite soffits, balanced against cool damp slate shadows in the upper vaults. |
| **Nyx-Vael** | Umbral | Razor-edged abyssal spire-city sculpted from glossy fractured obsidian and veined dark slate clinging to subterranean cliffs above the Luminous Mycelium Sea. Dramatic negative space, needle-like gothic buttresses, suspended iron-chain walkways, and sheer vertical drops. | Restrained high-contrast chiaroscuro: deep cavern blacks framed by distant `490 nm` teal fungal sea bounce below and tightly focused `420–450 nm` violet-indigo crystal sconces along spire ledges. |

---

### 3.4 Continent 3: The Ashen Archipelago & Verdant Rim — *Ruins of the Fallen*
* **Biome Palette:** Wet Volcanic Basalt `#2C2B2E`, Jungle Canopy Jade `#2B5439`, Moss-Draped Sandstone `#8E8671`, Tarnished Steam-Brass `#9E7B42`, Volcanic Ash Haze `#7A7F82`, Caldera Magma Rim `#D44A1C`, Veil-Tear Emerald `#3EB88A`.
* **Environment Mood:** High-contrast tropical moisture, active volcanic calderas trailing grey ash clouds, steam-vented brass ports, waterfall-draped Scale-Kin ruins, and crackling atmospheric Veil-Tears lingering from the Sundering.

| Capital City | Race | Architectural Silhouette & Materials | Lighting & Atmospheric Cue |
| :--- | :--- | :--- | :--- |
| **Solkara** | Drakeborn | Monumental stepped volcanic-basalt ziggurats inlaid with hammered bronze and burnished gold solar glyphs across the Ember Terraces. Broad, low-gradient obsidian stairways sized for tailed/horned silhouettes, open-air caldera flame-braziers, terraced geothermal pools, and towering carved draconic reliefs draped in jungle vines. | Saturated humid sunlight piercing volcanic ash haze, wet glossy specular reflections across dark basalt steps, and roaring `2400K` oil-and-sulfur braziers blazing against tropical twilight storms. |
| **Cinderwick** | Goblin | Chaotic, ingenious vertical caldera-port and cliffside warrens bolted over the Brass Quays and ancient Silver Concord tidal hydro-vaults. Salvaged stone foundations stacked with riveted scrap-iron workshops, snaking copper steam-pipes, rickety rope-and-plank catwalks, spinning brass pressure valves, and soot-stained docks. | Patchwork oily rag-lanterns (`2300K`), pulsing furnace exhaust vents, hissing white geothermal steam plumes catching flickering sparks, and salty volcanic coal-haze. |

---

### 3.5 Continent 4: The Frozen Crown — *Land of the Elder Kin*
* **Biome Palette:** Subsurface Glacial Ice `#7FA9C4`, Wind-Scoured Snow `#DCE4EC`, Permafrost Granite `#3A414A`, Frost-Bitten Iron `#545E66`, Furnace Brazier Orange `#E06B24`, Restrained Aurora Teal `#4BA896`.
* **Environment Mood:** Severe, breathtaking arctic scale—wind-carved glacial fjords, steam-vented hot springs, subsurface-lit blue ice caves, and storm-lashed mountain ridges where Elder Dragons and Stoneborn Giants wage an ancient cold war.

| Capital City | Race | Architectural Silhouette & Materials | Lighting & Atmospheric Cue |
| :--- | :--- | :--- | :--- |
| **Kraghold** | Giantkin | Cyclopean megalithic fortress-hold guarding the South Rim Fjord, engineered for **`3.20 m+`** inhabitants. Six-meter dry-stone granite lintels, deep-chiselled runic monoliths, waist-high (to a human) grand stair risers paired with carved side-steps for mortal envoys, riveted iron wind-gates, and geothermal steam-heated stone flagstones. | Desaturated glacial blue-white twilight and restrained overhead aurora curtains (`480–520 nm`) violently contrasted by colossal `2300K` iron furnace-braziers venting shimmering heat haze into freezing spindrift. |

---

### 3.6 Visual Direction Matrix — The 10 Signature Dungeons
Each of Solvane's 10 canonical dungeons owns an unmistakable lighting hook, material palette, and historical era:

| # | Signature Dungeon | Region | Dominant Era | Key Material & Lighting Signature |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **Gnollcrag Warrens** | Veridia (*Pineward March*) | Silver Concord Ruin → Frontier | Spiraling limestone cisterns, rough timber scaffolding, smoke-blackened bone totems; flickering campfires (`2400K`) vs. misty skylight shafts. |
| 2 | **Duskhollow Keep** | Veridia (*Duskhollow Fen*) | Silver Concord → Cursed Gothic | Rain-slicked gothic limestone battlements, shattered stained glass, flooded ossuary vaults; Pale Crown silver beams (`7200K`) slicing wet dungeon halls. |
| 3 | **The Sunken Forge of Bel-Khaz** | Emerald Reach / Ironspine (*Ironspine Highlands*) | Silver Concord (Dwarven) | Half-flooded carved granite foundry, corroded bronze sluice-gears, quenched slag canals; steamy magma glow fighting cold glacial floodwater reflections. |
| 4 | **The Blighted Abbey of Saint Veyn** | Veridia (*The Ashen Marches*) | Silver Concord → Blighted | Cracked monastic marble, collapsed timber cloisters, creeping grey-ochre rot/fungal crust; smoking iron plague-braziers and overcast fog (zero neon green slime). |
| 5 | **The Root-Maw Abyss** | Emerald Reach / Under-Roots (*Chasm of Falling Roots*) | Primordial / Living Border | Titanic petrified redwood taproots plunging into wet abyssal basalt chasms; golden canopy light above fading vertically into `495 nm` teal fungal gloom below. |
| 6 | **Cinderwick Under-Vaults** | Ashen Archipelago (*Cinderwick & Brass Quays*) | Silver Concord Hydro-Vault + Goblin Retrofit | Flooded brick cisterns, pressurized copper boilers, spinning ancient bronze gears, soot-caked stonework; pulsing furnace vents and swinging caged work-lamps. |
| 7 | **Ziggurat of the Shattered Fang** | Ashen Archipelago (*Veil-Scarred Basin*) | Age I Scale-Kin | Waterfall-draped moss-choked stepped basalt ziggurat, sunken sacrificial pools, bronze serpent reliefs; humid sunbeams & fractured emerald Veil-Tear refraction. |
| 8 | **Vault of the Pale Conclave** | Veridia Coast / Sundered Sea (*Shattered Shoals*) | Age III Sundering Site | Drowned sheared white Silver Concord marble sealed inside straining arcane air-domes; crisp Star-Ash drift, pressurized water refraction, stark silver-indigo chiaroscuro. |
| 9 | **Hall of the Frost-Thane** | Frozen Crown (*The Sundered Fjord*) | Age I Stoneborn Giant | Colossal cyclopean runic granite halls built to 12-meter scale and encased in subsurface blue glacial ice; massive iron furnace-braziers steaming into freezing mist *(Small-Group / Solo-Mastery Pinnacle; multi-group raids deferred to future expansion)*. |
| 10 | **Sky-Roost of Vaelryx** | Frozen Crown (*Aurora Peaks & Crown-Rim*) | Age I Elder Dragon | Wind-scoured obsidian-and-glacier summit spires vitrified by ancient dragonfire, ice-carved bridges over cloud-seas; razor-sharp high-altitude light and aurora storms *(Small-Group / Solo-Mastery Pinnacle; multi-group raids deferred to future expansion)*. |

---

## 4. Character, Creature & Shader Bible (`ArndRosemeier/Actors` Baseline + AAA Extensions)

Solvane is designed first and foremost as a **true AAA next-gen high-fantasy MMORPG**. We reuse [`ArndRosemeier/Actors`](https://github.com/ArndRosemeier/Actors) as our **production baseline and engineering head start**—giving us immediate, battle-tested rigs, anatomical proportions, 3D bind-pose skin patterns, mixed-heritage blending, skeletal undead, medieval wardrobe presets, and ridable fauna—**NOT as a hard creative or technical ceiling**. Sections 4.1–4.6 map directly onto the `Actors` foundation, while **Section 4.7** defines the bespoke AAA pipeline extensions (custom non-humanoid creature rigs, planar/elemental shaders, legendary-tier gear VFX budgets, and future cosmetic/race seams) that elevate Solvane to full flagship fantasy scope.

### 4.1 Engine Pipeline & Anatomical Invariants
* **Unified Rig & Mesh Foundation:** Built on the CC0 MakeHuman/MPFB2 `hm08` base mesh bound to the Unreal-mannequin `game_engine` skeleton (`packages/human/src/races.ts`, `raceshape.ts`, `parts.ts`).
* **3D Bind-Pose Procedural Skin Patterns (`racepatterns.ts`):** All non-human skin features—Sylvan `bark`, Drakeborn `scales`, Umbral `veins`, Giantkin `crystals`, Orc/Goblin `spots`/`stripes`, and Human/Halfling `freckles`—evaluate in **3D bind-pose object space**. This guarantees **zero UV seams** across neck joins, shoulders, flanks, and limbs even under close-up cinematics.
* **Adult-Proportion Law:** Every playable race uses adult anatomy (`ADULT_MIN_AGE = 18`, `MAX_AGE = 90`). Head scaling for short races (`dwarf: 1.08`, `halfling: 1.08`, `goblin: 1.10`) is strictly capped at **`MAX_HEAD_SCALE = 1.10`** so small races read as rugged, mature adults—never bobbleheads or children. (`youth` `0..1` NPCs scale separately down to `0.56` with `head = 1.34` and anatomy disabled.)
* **Mixed Heritage (`raceMix` `0..1`):** Any two playable races can blend continuously. Morphs, heights, and bone proportions interpolate linearly, while shader patterns, horns, tusks, tails, and palettes inherit cleanly without broken UV transitions or mismatched skin roughness.

### 4.2 True Scale Contrast & Architectural Ergonomics
One of Solvane's signature next-gen visual thrills is **unapologetic, physically accurate racial scale contrast**. A **`0.85 m` Goblin** standing beside a **`3.20 m` Giantkin** creates a dramatic **`3.76×` vertical ratio** inside the same party frame—never normalized away into homogeneous human-height silhouettes.

| `RaceId` | Display Name | Adult Height (m) | Overall Scale | Head Scale | Signature Silhouette Anchor |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `goblin` | Goblin | **0.85–1.05 m** | `0.56–0.64` | `1.10` | Tiny wiry frame, long arms/fingers (`1.20`), huge horizontal bat-ears, long hooked nose |
| `halfling` | Halfling | **0.95–1.15 m** | `0.64–0.70` | `1.08` | Compact cozy frame, round cheeks, **oversized broad feet (`len 1.25, girth 1.15`)**, mild pointed ears |
| `dwarf` | Dwarf | **1.25–1.45 m** | `0.80–0.86` | `1.08` | Broad barrel torso, square cranium, big stout hands, dense braided beards (97% M / 12% F) |
| `human` | Human | **1.55–1.95 m** | `1.00` | `1.00` | Baseline versatile proportions, rounded ears, diverse realistic hair/beards |
| `umbral` | Umbral | **1.65–1.90 m** | `0.98–1.04` | `1.00` | Gaunt high-cheekbone build, long slender fingers (`1.10`), luminous eyes & subdermal shadow veins |
| `sylvan` | Sylvan | **1.70–1.95 m** | `1.00–1.08` | `0.98` | Tall lithe silhouette, long branch-like fingers (`1.12`), bark-furrowed skin, living-leaf hair |
| `elf` | Elf | **1.70–2.00 m** | `1.02–1.08` | `0.98` | Tall slender limbs, elongated neck (`1.12`), long sweeping up-and-back pointed ears |
| `drakeborn` | Drakeborn | **1.80–2.05 m** | `1.04–1.12` | `1.00` | Tall muscular scaled build, 100% horns, 100% 6-bone reptile tail, dorsal fin crest, slit ember eyes |
| `orc` | Orc | **1.80–2.10 m** | `1.05–1.12` | `1.00` | Massive V-shaped torso, thick bull-neck (`girth 1.20`), heavy prognathous jaw, 100% lower tusks |
| `giantkin` | Giantkin | **2.60–3.20 m** | `1.45–1.70` | `0.90` | Towering mountain-blooded colossus, proportionally small head (`0.90`), huge hands (`1.12`), crystal patches |

*(Female characters roll ~7% shorter within each race's canonical `heightM` band per `racelook.ts`.)*

* **World Clearance & Ergonomics:**
  * **Standard Cosmopolitan Portals (Valenport, Sylvaris, Dungeons):** Minimum `3.8 m` archway height so `3.20 m` Giantkin with helms clear cleanly without camera clipping.
  * **Small-Race Interiors (Brambleford, Cinderwick):** Feature charming `1.6–2.0 m` residential doors alongside wider public guild/tavern entrances (`3.6 m+`) so mixed-race parties remain functional while preserving architectural flavor.
  * **Giantkin Architecture (Kraghold, Hall of the Frost-Thane):** Scales doorways to `5.5–6.5 m` and places human-usable step-notches into monumental stair flights.
  * **Mounts (`packages/animal/src/horse.ts`):** Ridable horses scale organically with rider race (ponies/cobs for Halflings/Goblins, heavy draught chargers for Dwarves/Orcs/Drakeborn, towering war-steeds or `giant`-deformed mounts for Giantkin) using the `saddle` bone and `Mount`/`RIDE` rig pose.

### 4.3 Per-Race Shader & Material Specifications (All 10 Races)

#### 1. Human (`human`)
* **Skin Shader:** Un-recolored CC0 photographic skin spectrum (`#f2ccb2` to `#422b1f`) with multi-scale pore micro-normals, physically measured melanin-driven Subsurface Scattering (SSS), natural blush/vein/wrinkle layers, optional freckles, and normal greying (`greying: 1`).
* **Visual Role:** The photographic calibration baseline against which all nine fantasy races are light-tested in the studio look-dev gym.

#### 2. Elf (`elf`)
* **Skin & SSS:** Fair alabaster, golden bronze, olive, and moon-silver tones (`#f2d9c4` through `#d6dbeb`, `#8c664c`) with refined porcelain-to-warm SSS and minimal pore roughness (`0.42–0.52`). Very slow aging (`greying: 0.15`).
* **Silhouette & Eyes:** Elongated slender neck (`len 1.12`), high cheekbones, sweeping up-and-back pointed ears (`earTip 1.0, earSideways 0.15`) catching warm rim-light translucency. Eyes (`eyeGlow: 0–0.15`) feature crisp iris caustics with only a whisper of moonlight sheen—never glowing beacons.

#### 3. Dwarf (`dwarf`)
* **Skin & Wear:** Ruddy, weathered, forge-warmed skin (`#ebb899` to `#734c38`) with elevated roughness variation (`0.48–0.65`) for windburn, knuckles, and subtle forge soot around hands and brows. Battle/forge scars and clan tattoos (`markChance 0.35`).
* **Beard & Hair Shader:** Iconic heavy beards (97% male, 12% female; `long`, `braided`, `full`, `forked`) authored as dense, layered solid-mass locks with anisotropic strand specular highlights, woven leather ties, and brushed bronze/iron beard-clasps.

#### 4. Orc (`orc`)
* **Skin & SSS:** Unmistakably saturated forest, moss, olive, and grey-green skin (`#5c8538`, `#708a42`, `#667847`, `#4c6b33`, `#425c30`—**never pale**). **Critical Shader Rule:** Orc SSS scatter color must be **deep warm olive-ochre / desaturated blood-brown**, NEVER neon lime-green, so sunlight through ears and nostrils looks like dense living flesh.
* **Tusks & Warpaint:** Every pureblood Orc (`100%`) carries twin upward-curving ivory lower tusks (`tusks 0.6–1.0`, enamel roughness `0.24–0.36`, subtle yellowing toward the gumline, riding with lower-lip facial animation). Highest facial mark density (`markChance 0.70`) using dry, chalky mineral warpaint (`roughness 0.82–0.92`) layered over skin pores. Eyes (`eyeGlow: 0–0.20`) carry a faint fierce ember glint.

#### 5. Halfling (`halfling`)
* **Skin & Silhouette:** Warm fair-to-russet skin (`#f2ccb2` to `#8c6145`) with rich rosy cheek SSS, frequent nose/cheek freckles, tousled curly hair, and occasional muttonchops.
* **Signature Detail:** Oversized broad feet (`len 1.25, girth 1.15`) with toughened matte calloused soles (`roughness 0.78–0.88`) and fine hair/dirt-dusting detail when barefoot or wearing open frontier sandals.

#### 6. Goblin (`goblin`)
* **Skin & Ears:** Chartreuse, yellow-olive, sage, and sallow ochre skin (`#739947` to `#b2a866`) with mottled darker spots/stripes (`racepatterns.ts`) and slightly oily-to-grimy roughness variation (`0.42–0.68`). **Huge horizontally jutting bat-like ears (`earTip 1.3, earSideways 0.95`)** use high-transmission thin-cartilage SSS so campfire and sun backlighting glow warm ochre-red through the ear edges.
* **Silhouette & Eyes:** Inverted-triangular face, exaggerated long hooked nose, wiry long arms and grabby fingers (`len 1.20`). Eyes in yellow/crimson/amber (`eyeGlow 0.05–0.35`, 1/3 vertical `slit` pupils) glint sharply out of cavern shadows like nocturnal animal tapeta.

#### 7. Sylvan (`sylvan`) — *Bark Roughness & Seasonal Leaf Translucency*
* **Bark Skin Shader:** Full-body 3D bind-pose **`bark` pattern** (`strength 0.45–0.95`) in oak brown (`#70543b`), pale birch (`#ccc7ad`), moss (`#6b804c`), cedar (`#8f5738`), and heartwood tan (`#9e855c`).
  * **Roughness & Normal Separation:** Raised bark ridges are dry, fibrous, and deeply furrowed (`roughness 0.78–0.94`, strong micro-normal relief); recessed ambient-occluded grooves nestle velvety **moss patches** (`#4c6b2e`, `roughness 0.88–0.96` with subtle sheen/fuzz).
  * **SSS Discipline:** Unlike human flesh, woody bark suppresses deep red SSS (`SSS weight ≤ 0.12`), keeping thin pale-green/amber translucency strictly on leaf-shaped ear rims and knuckle joints.
* **Seasonal Living-Leaf Hair (`leaves` / `buildLeaves`):** Procedural layered leaf clusters sweeping back from the scalp, rendered with a **two-sided foliage translucency shader**:
  * Backlit canopy sunbeams transmit warm chlorophyll green (`#407326`), autumn burnt orange (`#bf661a`), crimson (`#992614`), golden yellow (`#cca633`), or spring blossom pink (`#e69eb8`) through leaf venation normal maps.
  * Never greys with age (`greying: 0`); foliage subtly sways with world wind vectors.
* **Eyes:** Warm golden-amber or leaf-green (`eyeGlow 0.10–0.45`) resembling sunlit tree sap. Zero human-style scars or warpaint (`markChance 0`).

#### 8. Drakeborn (`drakeborn`) — *Voronoi Scale Specularity & Ember-Slit Subsurface Eyes*
* **Voronoi Scale Shader:** 100% full-body 3D bind-pose **`scales`** (`strength 0.60–1.0`) across crimson, bronze, burnished gold, emerald, obsidian, sapphire, ivory, and rust palettes, automatically transitioning to finer interlocking scales on the face and broader, lighter **ventral belly plates** down the torso.
  * **Dual-Roughness Specularity:** Domed scale crowns carry polished keratin specularity (`roughness 0.25–0.42`, subtle clear-coat/anisotropic sheen catching firelight and sunlight), while recessed interstitial hide between scales stays matte and leathery (`roughness 0.75–0.85`). Zero fleshy red SSS on thick scales.
* **Horns, Crest & Tail:**
  * **100% Horned (`swept`, `ram`, `straight`, `crown`):** Carved longitudinal keratin growth rings (`roughness 0.45–0.60` at base, burnished `0.30` at worn tips) in ivory, dark horn, obsidian, or bone-tan.
  * **100% Reptile Tail (`tail_01`–`tail_06`):** Thick tapering 6-bone scaly tail (~62% body height) with inertial idle sway and cloth/cloak collision clearance.
  * **Head Silhouette:** Always beardless and eyebrowless (`scaled` brows); either bald or crowned with a tapering dorsal **fin `crest`** (`buildCrest`).
* **Ember-Slit Subsurface Eyes:** 100% vertical **`slit` pupils**. Built with a dual-layer eye shader: a crisp wet refractive cornea (`roughness 0.04`) over a recessed, parallax-shifted glowing ember iris (`eyeGlow 0.15–0.55` in ember gold `#d9a61f`, molten orange `#cc590f`, fire crimson `#b21a0d`, emerald, or ice-blue) so the glow feels trapped *deep inside the eye* like cooling coals under glass.

#### 9. Umbral (`umbral`) — *Subdermal Shadow-Vein Emission Budgets*
* **Skin & Silhouette:** Gaunt, aristocratic high-cheekbone build with hollow cheeks, long delicate fingers (`len 1.10`), and subterranean pale skin (`#d1d1db` moon-grey, `#b8a8cc` pale lavender, `#8c7a9e` dusk violet, `#594773` deep plum, `#b2c2db` slate-blue) using cool desaturated blue-violet SSS (`roughness 0.44–0.56`). Hair (`#ebebf2` stark white to `#09080a` pitch black/violet) never greys (`greying: 0`).
* **Subdermal Shadow-Veins (`veins`, strength `0.35–0.80`):**
  * **Depth Illusion:** Veins in violet (`#8c33d9`), electric cobalt (`#4066f2`), or crimson-magenta (`#d93366`) are composited *beneath* an epidermal opacity/parallax scatter mask so they visibly dim and blur through thicker dermis rather than looking like neon stripes painted onto the surface.
  * **Strict Emission Budget:** Vein emissive luminance is strictly capped at **`0.25–0.90×` pre-bloom threshold** in outdoor daylight (appearing as subtle bruised indigo/violet marbling) and scales gently via auto-exposure to softly legible bioluminescent filaments in Under-Roots darkness—**never** lighting up walls or triggering screen bloom.
* **Luminous Eyes (`eyeGlow 0.55–1.0`):** Brightest eye tier of all 10 races (`round`, solid pupilless `none`, or `slit` in amethyst, ghostly white, ice-cyan, or crimson). Emission is confined strictly to the sclera/iris mesh with a tight `≤ 3 cm` soft corneal halo—piercing darkness with haunting clarity without casting absurd "headlight cones."

#### 10. Giantkin (`giantkin`) — *Faceted Mineral Crystals & Monumental Mass*
* **Skin & Geological Roughness:** Towering `2.60–3.20 m` frame (`headScale 0.90`, massive hands `1.12`) in mountain-mineral hues—granite grey (`#94948f`), glacial slate-blue (`#808fa3`), highland bronze (`#997a61`), snow-frost pale (`#d1dbe6`), and dark basalt (`#6b6b6b`). Skin carries thick, weathered, stone-toughened roughness (`0.62–0.82`) with muted low-intensity SSS and heavy tribal scars/tattoos (`markChance 0.40`).
* **Faceted Mineral Crystal Patches (`crystals`):** Where crystal patches erupt along shoulders, forearms, brow ridges, or collarbones, the shader transitions sharply from matte skin to **low-roughness faceted mineral faces (`roughness 0.08–0.18`, crisp hard-edge normal maps)** that catch knife-edge sunlight/brazier specular glints and faint internal subsurface refraction/glint.
* **Hair & Eyes:** Thick snow-white, stone-grey, frost-blue, or rust-red hair and heavy beards (80% male); glacial sky-blue, storm-grey, or amber eyes with restrained cold shimmer (`eyeGlow 0–0.30`).

---

### 4.4 Undead Skeletons — All 7 Canonical Palettes (`skeletal.ts`)
Solvane's skeletal undead ride the **exact same `Actors` rig as any living race**—meaning an Orc skeleton retains its massive V-torso and tusks, a Drakeborn skeleton keeps its skull horns and tail vertebrae, a Giantkin skeleton towers at `3.0 m`, and every skeleton wears authentic lootable medieval/fantasy armor. Bone shaders layer `wear` (pitting/staining), `dryness`, `missing` teeth/ribs/jaw, and socket eye-lights:

| # | Palette ID | Display Name | Bone Albedo | Bone Surface & Roughness | Eye Socket Glow | Special Lighting / Lore Use |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | `ivory` | **Old Ivory** | `#e3d6b8` | Semi-matte aged bone (`0.55–0.68`), dark suture AO | `#7fd8ff` (ice-blue) | Standard frontier crypts, Duskhollow Keep guardians. |
| 2 | `bleached` | **Sun-Bleached** | `#f1ece0` | Chalky desiccated micro-cracks (`0.78–0.90`) | `#9ff2ff` (pale cyan) | Desert ruins, exposed highland barrows, windswept cliffs. |
| 3 | `crypt` | **Crypt** | `#b9ab8a` | Damp moss-tinged patina (`0.60–0.78`), wet crevices | `#7dff8a` (necromantic green) | Blighted Abbey, damp tombs, necromancer thralls (restrained low bloom). |
| 4 | `bog` | **Bog-Stained** | `#8a7552` | Dark peat-soaked heavy wear (`0.38–0.58` wet sheen) | `#ffb347` (marsh amber) | Rain-slicked Veridian fens, Root-Maw sinkholes, drowned baronies. |
| 5 | `charred` | **Charred** | `#3d3530` | Soot-blackened cracked bone (`0.82–0.95`), flaking ash | `#ff5a1f` (fiery ember) | Sunken Forge of Bel-Khaz, Ashen Archipelago caldera ruins. |
| 6 | `lich` | **Lich** | `#cfc8bb` | Pale etched arcane bone (`0.50–0.65`) | `#a77bff` (arcane violet) | **Rib-cage soul-heart light enabled** casting soft internal violet bounce across inner ribs; Vault of the Pale Conclave & master necromancers. |
| 7 | `gilded` | **Gilded** | `#c9a24a` | Gold-leaf / burnished metallic bone (`metallic 0.85`, `roughness 0.25–0.40`) | `#fff1c4` (warm gold) | Ancient Silver Concord reliquary lords, Scale-Kin royal tombs, apex pinnacle guardians. |

### 4.5 Giant Deform, Blight Hook & World Fauna
* **Giant Deform (`deformRecipe.ts` — `giant`):** Scales any humanoid or animal up to `2.6×` (`GIANT_SCALE`) or up to **`24×` (`MAX_GROWTH`)** for world colossi and Elder Beasts, applying square-cube limb thickening (`legs girth 1.32`, `feet 1.40`, `neck 1.28`), shrinking relative head scale (`0.88`), dulling/weathering hides with scars and greyed muzzles, and slowing animation playback physically (`rate = 1 / sqrt(scale)`) so giant footfalls carry unmistakable mass.
* **Plague / Blight-Twisted Deform Hook (`deformRecipe.ts` roadmap):** For corrupted zones like *The Blighted Abbey of Saint Veyn* and *The Root-Maw Abyss*, blight corruption is authored through **grounded organic decay**—asymmetric bone/joint swelling, desaturation, peeling bark/lichen lesions, weeping damp grime, and milky cataract eyes—explicitly rejecting cartoon toxic-slime green glows.
* **Fauna Shading (`packages/animal/` & WildMesh3D):** All parametric livestock, horses, wolves, deer, and 100 WildMesh3D library species (mammoths, bears, elk, boars, crocodiles, eagles) share the environment's wetness, snow-dusting, and fur/feather anisotropic roughness pipeline so wildlife blends seamlessly into every biome.

### 4.6 Medieval & Fantasy Armor Wear & Class Silhouette Readability
Grounded in `Actors`'s `ALLOW_PRESETS.fantasy` wardrobe (`medieval`, `nordic`, `antique`, `eastern`, `fantasy`, `MEDIEVAL_OUTFITS`, and procedural `costume.ts` capes/emblems), equipment progression must feel tactile, earned, and readable at a glance across all **14 playable classes**:

* **Four-Layer Wear Grammar:**
  1. **Base Craft:** Forged hammer-marks on plate, individually interlocking mail rings (baked normal + alpha depth), coarse-weave wool gambesons, and vegetable-tanned leather straps.
  2. **Edge Burnishing:** Exposed pauldrons, gauntlets, shield rims, and helm crests polish brighter (`roughness 0.22–0.32`, high metallic) from real use.
  3. **Crevice Oxidation & Soot:** Rivet recesses, chainmail overlaps, and under-arm joints accumulate matte dark oil, rust (`metallic 0.0`), and forge soot.
  4. **Biome Grounding:** Subtle vertical gradient masks apply dried mud, peat, road dust, or frost-rime onto boot cuffs and lower cloak hems (`0–35 cm` above ground).
* **14-Class Silhouette Readability Matrix:**

| Class Group | Classes | Primary Visual Silhouette & Wardrobe Anchors |
| :--- | :--- | :--- |
| **Heavy Martial & Knights** | **Warrior**, **Paladin**, **Shadowknight** | Fluted plate over mail (`med-plate-knight`), broad pauldrons, heraldic surcoats & standing-collar capes (`costume.ts`). Paladins wear bright burnished steel, clean tabards, and warm sun/hearth emblems; Shadowknights wear blackened/patinated iron, spiked or horned helms (`dark-horned-helmet`), tattered mantles, and restrained cold-violet/ember runes only on endgame blades. |
| **Divine & Primal Healers** | **Cleric**, **Druid**, **Shaman** | Clerics pair mail/plate mantles with liturgical vestments (`priestess`/`knight` hybrid) and censers/maces; Druids layer weathered moss-green wool, carved heartwood staves, and braided foliage/hide mantles; Shamans wear rugged highland/tribal furs, bone totems, woven fetishes, and painted leather (`viking`/`frontier` silhouettes). |
| **Scouts, Skirmishers & Hybrids** | **Ranger**, **Rogue**, **Monk**, **Bard** | Rangers wear layered forest-brown/green leather, weather-stained travel hoods (`ranger`), quivers, and bow silhouettes; Rogues keep tight dark-dyed matte silhouettes (no reflective mirror buckles), utility belts, and hooded cowls; Monks wear draped woven robes/wraps (`monk`) with exposed athletic stances and bare or taped hands; Bards wear tailored embroidered doublets (`med-noble`), asymmetrical shoulder cloaks, and slung wooden lutes/horns. |
| **Arcane Casters** | **Wizard**, **Magician**, **Enchanter**, **Necromancer** | Wizards wear structured celestial-trimmed scholar robes (`wizard`) with ley-compasses/staves; Magicians favor warm elemental-dyed mantles and brass-bound focusing foci; Enchanters wear sleek silver-threaded courtly silks (`elven-gown`/`med-noble`); Necromancers wear damp crypt-grey/charcoal hooded robes (`witch`/`med-plague-doctor` cues), bone charms, and weathered reliquary satchels. |

* **Progressive Material Prestige:** Low- and mid-tier frontier gear stays strictly grounded—craftsmanship reads through cleaner metallurgy, richer wool/silk dyes, embossed leather, gilded bronze trim, and rare beast-hide linings rather than glowing neon borders. Higher-tier planar and mythic gear steps upward through the strict **Legendary & Soulbound Glow Budget** defined in Section 4.7.3 below.

---

### 4.7 Extending Beyond `ArndRosemeier/Actors` — AAA Fantasy Pipeline Roadmap

`ArndRosemeier/Actors` accelerates Solvane's humanoid core, living fauna, skeletons, and baseline medieval wardrobe, **but it is strictly our starting floor—never our visual ceiling.** As a flagship UE5-tier high-fantasy MMORPG, Solvane builds four dedicated AAA visual extension pillars cleanly on top of the `Actors` foundation:

| Domain | What `Actors` Gives Us Day One (Head Start) | Where Solvane Extends to True AAA Fantasy Scope |
| :--- | :--- | :--- |
| **Creatures & Bosses** | 10-race humanoids, 7 skeletal palettes, `giant` & `blight` deforms, 7 procedural animals, 100 WildMesh3D fauna | **Bespoke non-humanoid rigs:** Elder Dragons, articulated Elemental Golems, Spectral Wraiths, Abyssal Leviathans, and Root-Maw Flora |
| **Shaders & Magic VFX** | 3D bind-pose skin patterns, hair/fur, basic eye glow, PBR medieval fabrics | **Planar & Elemental shader suites** (Four Elemental Veils, Four Traditions of Magic, Star-Ash refraction, dynamic armor frosting/charring) |
| **Gear & Weapons** | `MEDIEVAL_OUTFITS`, fantasy helms/robes, bone-chain capes, chest emblems | **Loom-Forged procedural & Mythic/Star-Forged armor sets**, articulated pauldrons/mantles, bespoke class **Soulbound Relics** with budgeted optical/elemental VFX |
| **Player Expression** | 10 base races, `raceMix` (`0..1`), horns/tusks/tails/leaves/crests, horses | **Sub-variant heritage traits**, planar-touched cosmetics, faction heraldry shaders, arcane prosthetics, and **exotic fantasy mounts** |

#### 4.7.1 Bespoke High-Fantasy Monster VFX & Custom Creature Rigs
Apex boss encounters, Outer Veil expeditions, and signature dungeon ecologies (tuned for 1–4 player small groups & solo-mastery pinnacles in v1.0; multi-group raids deferred to a future expansion) require custom skeletal rigs, multi-layer cloth/wing simulations, and bespoke shaders outside `Actors`'s humanoid/quadruped library:

* **Elder Dragons & Winged Wyrms (e.g., *Vaelryx* & the Scalebound):**
  * Multi-segment articulated spine, independent jaw/tongue/throat-sac rig, multi-jointed wing fingers with dynamic patagium (wing-membrane) cloth tension and **warm backlit subsurface translucency** across veined leathery wings.
  * Frost-scarred or magma-crusted ancient scales (`roughness 0.25–0.75` layered with battle-chipped horn plates, hanging icicles or cooling slag).
  * **Breath-Organ Telegraph:** Before unleashing dragonfire, frost-gale, or Star-Ash plasma, subdermal throat/chest vents glow sequentially (`1.5–2.5 s` anticipation), paired with localized heat-haze distortion or vapor condensation so solo heroes and 2–4 player parties read breath attacks optically without ground neon decals.
* **Articulated Golems, Colossi & Dwarven/Conclave Constructs:**
  * Rigid multi-part stone, oxidized bronze, or obsidian segments bound by **restrained ley-arcana or molten magma joints** (floating fracture-gap physics with subtle gyroscopic rune rings and cascading gravel/spark micro-particles when limbs strike the ground).
* **Spectral Wraiths, Shades & Planar Horrors:**
  * Hybrid rigs blending `Actors` skeletal inner cores with multi-layered tattered cloth simulation, Fresnel edge-dissolution shaders, background optical refraction (bending light behind the apparition rather than glowing like solid cyan cartoons), and localized light-sapping volumetric shadow wisps.
* **Abyssal & Canopy Flora/Fauna (Under-Roots & Root-Maw Abyss):**
  * Multi-tentacle fungal lurkers, vine-tethered predatory root-stalkers, subterranean bioluminescent leviathans (`485–505 nm` pulsing mantle chromatophores), and crystalline cave-drakes built on custom inverse-kinematics (IK) rigs that conform organically to cliff walls and cavern ceilings.

#### 4.7.2 Planar & Elemental Shaders (The Outer Veils & Four Traditions)
All spellcasting, planar bosses, and Outer Veil zones adhere to optically grounded shader rules mapped directly to Solvane's **Four Traditions of Magic** and **Four Elemental Veils**:

* **Veil of Flame / Fire-Calling:** Physically driven blackbody temperature gradients (`1800K` dark crust → `3200K` molten core → `5000K` white-hot ignition), billowing dark soot smoke occluding light, and refractive thermal heat-shimmer—never flat orange sprite spheres.
* **Veil of Tide / Storm-Weaving:** Real-time caustic projection, wet-surface darkening, foam crest translucency, and swirling barometric mist around Tide elementals and Korrath's shrines.
* **Veil of Gale / Sky-Magic:** Near-transparent air-shear refraction lenses, swept dust/leaf/snow entrainment particles, and razor-sharp atmospheric pressure rings.
* **Veil of Stone / Geomanic & Runic Craft:** Procedural fractured mineral strata, crystalline refraction facets, dust plumes, and deep matte terracotta/granite displacement.
* **Magic Tradition Visual Separation:**
  * **Divine Grace:** Warm solar gold (`3400K`) or judicial silver harmonics, crisp translucent geometric halos, subtle dust-mote updrafts.
  * **Primal Sap / Wild Weave:** Drifting golden pollen, bioluminescent sap filaments, rapid vine/moss surface creep, barometric ozone crackle.
  * **Ley-Arcana:** Crisp hairline silver-cobalt refractive geometry (`#8BB8F0`), localized gravitational lensing, metallic crystalline shimmer—strictly sharp and architectural.
  * **Shadow & Hollowing:** Light-absorbing dark mist, cold desaturated violet-indigo subdermal filaments (`#6F3CC4`), drifting ash soot, subtle spatial audio dampening.

#### 4.7.3 Legendary-Tier Armor, Weapon & Soulbound Relic Glow Budgets
True AAA MMORPG progression demands that a veteran hero returning from the *Sky-Roost of Vaelryx* or the *Vault of the Pale Conclave* looks unmistakably mythic—while staying 100% loyal to Solvane's grounded PBR lighting. All equipment obeys a **Four-Tier Visual & Emissive Budget** mapped directly onto the **5 Procedural Rarity Tiers** (*Common → Uncommon → Rare → Exquisite → Mythic/Star-Forged*) of the **Loom-Forged Procedural Loot Engine** defined in [Chapter 06: Classes, Abilities & Procedural Loot](./06_classes_abilities_and_procedural_loot.md):

| Gear Visual Tier (Ch. 06 Rarity Mapping) | Typical Provenance | Silhouette & Material Craft | Strict Emissive / VFX Budget |
| :--- | :--- | :--- | :--- |
| **Tier 1: Frontier & Mortal** (*Common / Uncommon*) | Starter quests, regional smiths, early procedural drops | Functional iron/steel, quilted gambesons, weathered hides, mud/soot wear (`Actors` baseline) | **`0.0` emissive / zero particles.** Realism and historical silhouette carry 100% of appeal. |
| **Tier 2: Masterwork & Faction** (*Rare*) | Capital guilds, biome-biased mid-tier dungeon drops (*Duskhollow*, *Sunken Forge*) | Fluted high-carbon steel, inlaid brass/silver scrollwork, embossed leather, richer dyed wool & faction heraldry | **`0.0–0.15×` pre-bloom sheen** strictly on enchanted gems or etched rune inlays; zero floating particle trails. |
| **Tier 3: Pinnacle & Planar** (*Exquisite & Seeded Boss Archetypes*) | High-end small-group / solo-mastery dungeons & Outer Veil encounters (*Hall of the Frost-Thane*, *Ziggurat*; future expansion raids) | Bespoke non-`Actors` sculpted silhouettes (articulated dragon-scale pauldrons, carved obsidian helms, flowing layered war-mantles) | **Localized micro-VFX only:** subtle frost vapor curling off glacier steel, cooling ember cracks inside dark iron, or quiet planar refraction inside blade fullers (`≤ 1.2×` HDR cap, max `12–20` subtle particles/sec). |
| **Tier 4: Mythic / Star-Forged & Soulbound Relics** (*Mythic/Star-Forged*) | Pinnacle **Mythic/Star-Forged** procedural rolls, class-defining epic questlines & apex Elder Kin encounters (*Sky-Roost of Vaelryx*, *Pale Conclave*) | Iconic, unmistakable class-tailored masterworks with unique shaders (star-forged Damascus steel, living heartwood staves that bud seasonally, fractured lunar-crystal foci) | **Budgeted Mythic Presence:** Capped at **`≤ 1.8×` HDR bloom ceiling** (never blows out player faces or obscures melee telegraphs). Effects are *physical and diegetic*—orbiting micro-flecks of Star-Ash, heat distortion shimmering above a molten edge, soft `2600K` or `6800K` local GI light illuminating the wielder's own gauntlets and nearby cobbles (`radius ≤ 2.5 m`). |

#### 4.7.4 Future Race, Sub-Variant & Cosmetic Extension Seams
The character pipeline is architected to expand cleanly beyond the launch 10-race `Actors` roster without refactoring core lighting or clothing pipelines:

* **Modular Heritage & Sub-Variant Extensions:** Support for additional procedural geometry attachments on the `game_engine` rig—including Sylvan seasonal **antler crowns** (leveraging/extending `Actors`'s `antler` horn slot) and living blossom vines, Elder-touched Drakeborn metallic wing-vestiges or crystalline spine ridges, Umbral floating shadow-mantles, and Giantkin rune-carved stone pauldrons.
* **Bespoke High-Fantasy Wardrobe & Heraldry Layer:** Multi-slot custom armor meshes seamlessly override or layer over `Actors` base garments, paired with a unified **Dynamic Faction Heraldry Shader** (applying guild crests, wear masks, and weave patterns onto surcoats, cloaks, and shields without duplicating textures).
* **Arcane & Battle Prosthetics:** Optional forged-brass Cinderwick clockwork limbs, Dwarven runic iron hands, or living Sylvan heartwood replacements sharing the exact same rig weighting and PBR wear rules.
* **Exotic Fantasy Mounts & Barding:** Extending beyond `Actors`'s procedural horses (`horse.ts`) to custom-rigged faction and pinnacle prestige mounts—armored Frontier war-chargers with cloth barding, Giantkin frost-mammoths and dire-elks, Orc war-boars/wargs, Drakeborn riding-drakes, and Goblin steam-striders—each calibrated to the height-adaptive rider scale pipeline.

---

## 5. Environmental Storytelling & Readability Checklist

Every zone and dungeon in Solvane is a playable historical palimpsest. Players should infer *who built a structure, how it fell, and who holds it now* simply by looking at masonry, damage geometry, and lighting—before opening a single quest log.

### 5.1 Visual Archaeology — Reading the Four Eras at a Glance

| Historical Era | Masonry & Structural Signature | Damage & Decay Signature | Prop & Material Tell |
| :--- | :--- | :--- | :--- |
| **Age I — Scale-Kin / Elder Dragon** | Stepped volcanic basalt/obsidian ziggurats, curved sweeping wing-archways, inlaid bronze astronomical glyphs. | Vitrified dragonfire-melted glass streaks, strangler-fig roots splitting blocks, drowned coastal steps. | Carved serpentine bas-reliefs, bronze incense basins, colossal rib-like obsidian columns. |
| **Age I — Stoneborn Giant** | Cyclopean unmortared dry-stone granite blocks (`3–5 m` courses), deep chisel-cut angular runes, titanic stair risers. | Glacial frost-wedging cracks, avalanche rubble, rusted chain-anchors the size of carts. | Colossal iron furnace-braziers, giant-scale weapons/anvils, geothermal steam grates. |
| **Age II — Silver Concord** | Precision-dressed pale limestone & fluted white marble, soaring arched aqueducts, geometric **Way-Spire** obelisk rings. | **Catastrophic diagonal Sundering shear-breaks** (clean snapped pillars/arches frozen mid-collapse), shattered inlaid silver ley-channels. | Dormant or flickering silver-alloy ley-conduits, eroded statues of the Nine Thrones, sunken mosaic plazas. |
| **Age IV — Frontier (Year 612 AS)** | Pragmatic patchwork: rough-mortared fieldstone, notched pine timber scaffolding, iron tie-rods bracing older Concord ruins. | Mud-churned wagon ruts, rain-stained canvas awnings, scorched bandit/gnoll raids. | Oil-lamp wayposts (`2600K`), fresh heraldic cloth banners, timber watchtowers, campfires, stacked supply barrels. |

### 5.2 Zone & Dungeon Readability QA Checklist
Before any environment blockout or lighting pass is signed off for production, level designers and environment artists must verify all eight criteria:

- [ ] **Three-Plane Vista Framing:** Every major zone arrival point frames a grounded foreground anchor (cobble road, ruin arch, canopy bough), a readable mid-ground objective (watchtower, fortress silhouette, dungeon mouth), and a distant horizon landmark (coastal citadel, mountain peak, or **The Pale Crown**).
- [ ] **Light-Guided Navigation (Breadcrumbs):** Critical paths, safe taverns, Way-Spires, and dungeon choke points pull the player's eye naturally using warm `2400K–2800K` lantern/brazier pools or directional skylight shafts—never floating glowing trail arrows.
- [ ] **Nightfall Playability Test:** Every outdoor zone is playtested at midnight under Pale Crown moonlight with zero UI gamma cheats: main trade roads remain legible via waypost lanterns, while off-road wilds require torches, party light, or racial dark-adaptation.
- [ ] **Silhouette Clarity Against Backgrounds:** Playable characters and hostile mobs never vanish into busy high-frequency foliage or noisy rock textures; mid-ground value separation and subtle rim-light preserve combat readability.
- [ ] **Scale-Reference Props:** Monumental ruins always include recognizable human-scale reference props nearby (a timber cart, a `1.8 m` camp tent, a watchpost lantern, or a carved side-stair) so massive scale reads immediately.
- [ ] **Faction & Danger Telegraphing:** Territory borders telegraph control organically—Valenport iron pennants and trimmed road hedges yield cleanly to splintered signposts, gnoll bone-cairns, scorched earth, or creeping abbey blight before lethal spawns appear.
- [ ] **Era Consistency:** No Silver Concord marble appears casually inside a primordial Stoneborn hall without an explicit lore-driven expedition camp or retrofit seam.
- [ ] **Combat VFX Legibility:** Small-group (1–4 player) spellcasting (fireballs, heals, crowd-control mez, shadows) remains transparent enough that solo heroes and melee tanks can always read boss wind-ups, ground footing, and aggro positioning.

### 5.3 UI, HUD & Camera Philosophy
Solvane's interface and camera exist to **amplify presence in the frontier**, never to bury the engine beneath spreadsheet clutter:

* **Camera Optics & Framing:**
  * Default third-person exploration camera uses a natural **`38–45 mm` equivalent focal length** (slight cinematic compression that preserves architectural monumentality without fisheye distortion), smoothly pullable out for tactical boss & small-group awareness and into first-person for classic EverQuest immersion.
  * **Height-Adaptive Camera Rig:** Dynamically adjusts camera pivot height, ground clearance, and shoulder offset across the full `0.85 m` Goblin to `3.20 m` Giantkin height span so Goblins feel genuinely close to towering grass and Giantkin look authentically down over companions' heads.
  * **Sharp Gameplay Optics:** Chromatic aberration is disabled during gameplay; subtle depth-of-field activates only during NPC dialogue focus or deliberate cinematic vistas.
* **Diegetic & Uncluttered HUD:**
  * Minimal classic RPG framing crafted in muted brushed iron, aged vellum, and translucent dark slate—receding quietly to the screen perimeter.
  * **Zero 3D World Pollution:** No oversized floating neon quest exclamation marks, glowing golden GPS ground-lines, or arcade floating damage-number explosions obscuring boss silhouettes. Wayfinding relies on landmarks, compass bearings, drawn parchment maps, road signposts, and diegetic cues (such as humming Way-Spires and watchfire smoke).
  * **Combat Clarity Without Blinding Glow:** Buffs, crowd-control states, and boss telegraphs communicate through crisp animation anticipation, grounded elemental cues (frost rime on armor, heat-shimmer, drifting dark smoke), distinct spatial audio, and clean, compact HUD indicators.

---

## 6. Audited Concept Art Reference Gallery

All nine canonical concept art plates are stored in [`./art/`](./art/) and serve as the locked visual north star for skyboxes, biomes, scale contrast, dynamic firelight, and enemy tone:

| Plate | File | Primary Visual Pillar / Reference Scope |
| :---: | :--- | :--- |
| **01** | [`01_pale_crown_horizon.jpg`](./art/01_pale_crown_horizon.jpg) | **The Pale Crown** — Canonical tilted orbital perspective, solar terminator shading, and twilight coastal atmosphere. |
| **02** | [`02_moon_sundering_cataclysm.jpg`](./art/02_moon_sundering_cataclysm.jpg) | **Age III: Moon-Sundering (Year 0 AS)** — Fracturing of Orelis, Way-Spire overload, and Star-Ash descent. |
| **03** | [`03_veridia_heartland_vista.jpg`](./art/03_veridia_heartland_vista.jpg) | **Continent I: Veridia** — Sun-lit limestone coast, rolling downs, pine highlands, and warm temperate PBR calibration. |
| **04** | [`04_emerald_reach_underroots.jpg`](./art/04_emerald_reach_underroots.jpg) | **Continent II: Emerald Reach & Under-Roots** — Seamless vertical descent from cathedral redwoods to bioluminescent fungal seas. |
| **05** | [`05_ashen_archipelago_ruins.jpg`](./art/05_ashen_archipelago_ruins.jpg) | **Continent III: Ashen Archipelago & Verdant Rim** — Volcanic caldera, jungle ziggurat ruins, and overhead emerald Veil-Tear. |
| **06** | [`06_frozen_crown_elder_war.jpg`](./art/06_frozen_crown_elder_war.jpg) | **Continent IV: The Frozen Crown** — Subsurface blue glacial fjords, aurora skies, and Elder Dragon vs. Stoneborn Giant scale. |
| **07** | [`07_torchlit_dungeon_delve.jpg`](./art/07_torchlit_dungeon_delve.jpg) | **Nocturnal & Dungeon Lighting** — True gloom, `2400K–2800K` handheld torchlight bounce, and 1–4 player dungeon delve readability. |
| **08** | [`08_ten_peoples_lineup.jpg`](./art/08_ten_peoples_lineup.jpg) | **The Ten Peoples of Solvane** — True scale contrast (`0.85 m` Goblin to `3.20 m` Giantkin), racial shaders, and cultural silhouettes. |
| **09** | [`09_ashen_blight_wardens.jpg`](./art/09_ashen_blight_wardens.jpg) | **Ashen Blight & Hollowed Dead** — Order of the Silver Beak plague-doctors confronting Stage III Blight-twisted horrors and skeletal dead. |

