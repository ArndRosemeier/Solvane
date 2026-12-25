# Chapter 4: Living Bestiary, Major Threats & Core Systems

> *"A lone blade can clear a road of wolves. It takes a shield, a song, a prayer, and a lantern to survive the night when the Pale Crown sheds its ash—and either a tight-knit band of allies or a battle-forged legend to face what nests above the clouds."*
> — **Marshal Veren Kael**, Garrison Captain of the Valenport Frontier Watch, 612 AS

---

## Design North Star & Production Asset Philosophy

**Solvane** (Year **612 AS**) is built on a deliberate marriage of **classic *EverQuest* danger, preparation, and mythic wonder** with **grounded, physical presence** (on Arnd's own engine, [Chapter 05](./05_visual_art_and_engine_direction.md)) and **modern player respect**. The world is **Solo & Small-Group First (1–4 players)** with fixed monster levels: it never scales down so an unprepared adventurer can sprint through an ancient barrow on autopilot, yet **everything in Solvane is soloable in principle**—harder dungeons and apex halls are tuned for 2–4 player small groups at-level, or determined solo heroes returning **+3–6 levels higher** with strong **Loom-Forged procedural gear** and consumables (see [Chapter 06](./06_classes_abilities_and_procedural_loot.md)). Solvane is single-player with optional 1–4 player co-op; there are no raids.

Just as importantly, **Solvane's bestiary and systems dream at full EverQuest-caliber high-fantasy scale**—spanning Elder Dragons, wyverns, griffins, spectral wraiths, arcane golems, goblin clockwork juggernauts, abyssal fungal horrors, sea serpents, and exotic racial mounts—while strategically accelerating vertical-slice production by reusing **`ArndRosemeier/Actors`** wherever its procedural pipeline shines.

Throughout this chapter, every creature family and mount carries an explicit **Asset Production Tag** so art, engineering, and encounter teams stay aligned:
- **`[Actors Ready]`** — Directly reusable today from `ArndRosemeier/Actors` (all 10 playable races, `skeletal.ts` across 7 bone palettes, `deform("giant")` up to `24×`, 9 ridable `horse.ts` presets + tack, 7 procedural animal species, 100 WildMesh3D fauna, and medieval/fantasy wardrobe).
- **`[Actors Extension]`** — Targeted extension on existing `Actors` pipelines (e.g., the planned `deform("blight")` plague-twisted recipe noted in `deformRecipe.ts`, or armored/saddle-rigged `deform("giant")` mounts).
- **`[New Bespoke Rig]`** — Original high-fantasy creature/mount rig, animation set, and VFX, built in AssetGenerator (rigged `.glb`) and played in the Engine, to build from scratch so Solvane is never visually capped by existing libraries.

---

# Part I: Living Bestiary & Threat Families

## 4.1 Frontier Fauna, Mythic Wildlife & Regional Mounts

> **Data (0.024):** `data/mobs.json` owns the families and their named mechanics with numbers and cooldowns (Pounce, Maul, Death Roll, Petrifying Gaze, Web-Snare, Confusion Spores, Ritual Escalation and more), their immunities, resists and weaknesses (AI-08, AI-10); `data/bestiary.json` places them. What the 1v1 simulator cannot model (pack aggro, facing, adds) is listed on each family as `unsupported`.

Solvane's wilderness is a living, layered ecosystem—from grounded wolves and mammoths stalking frontier pastures to high-fantasy alpine griffins, petrifying basilisks, and abyssal sea serpents prowling trade lanes.

### A. Grounded Frontier Ecosystems (`[Actors Ready]`)

| Ecological Guild | Canonical Species & Regional Variants | `Actors` Asset Source | Ecological & Combat Behavior |
|---|---|---|---|
| **Wild Canids & Pack Hunters** | Grey Timber Wolves, Red & Ash-Tailed Foxes, Frontier Feral Hounds, War-Bloodhounds, Hyena-Hounds | `[Actors Ready]` Procedural `breeds.ts` (15 presets: Grey Wolf, Red Fox, Wolfdog, Husky) + `wildmesh3d.json` (Wolf, Fox, Hyena, Doberman) | Hunt in coordinated packs of 3–5. Alphas howl for backup; flanking wolves inflict *Hamstring* bleed. Rangers & Shamans may tame/summon kin. |
| **Ursines & Heavy Omnivores** | Highland Brown Bears, Duskwood Black Bears, Glacial Polar Bears, Razorback Wild Boars, Crag Warthogs | `[Actors Ready]` `wildmesh3d.json` (Brown/Black/Polar Bear, Wild Boar, Warthog, Honey Badger) | Territorial soloists or sow-with-cubs pairs. Bears telegraph standing *Maul* stuns; Boars execute straight-line *Tusk Charge* knockdowns. |
| **Stalkers & Great Cats** | Crownlands Puma, Duskwood Lynx, Sunsteppe Lion & Lioness, Canopy Leopard & Jaguar, Frost-Tiger | `[Actors Ready]` `wildmesh3d.json` (Lion, Tiger, Leopard, Jaguar, Puma, Lynx) | True brush-and-ledge stealth ambushes. High opening *Pounce* burst followed by fragile defense once exposed by Rangers or pinned with Root/Snare. |
| **Herding Ungulates & Megafauna** | Sika/Fallow/Red/Roe/White-Tailed Deer, Great Elk, Tundra Moose, Reindeer, Highland Buffalo, Bighorn Sheep, Mountain Goats, Shaggy Mammoths, Steppe Rhinos, Desert Camels | `[Actors Ready]` Procedural `deer.ts` (6) & `cow.ts` (8, incl. Highland cattle w/ bells) + `wildmesh3d.json` (Elk, Moose, Buffalo, Mammoth, Rhino, Camel) via `CrowdFigures.addLibrary` | Migrating herds flee predators; Elk stags and Highland bulls defend mates. **Mammoths** and **Rhinos** stay neutral until provoked or rallied by Stoneborn Giants, unleashing massive AoE *Trample*. |
| **Serpents, Marsh & River Reptiles** | Mire Alligators, Ziggurat Scale-Crocodiles, Root-Maw Anacondas, Fang-Temple King Cobras, Iron-Shell Tortoises | `[Actors Ready]` `wildmesh3d.json` (Alligator, Crocodile, Anaconda, King Cobra, Tortoise) | Amphibious ambushers. Crocodiles perform *Death Roll* (movement lock); Cobras spit blinding venom; Anacondas constrict casters to break channels. |
| **Avian & Coastal Life** | Pale-Crown Crows (omen flocks), Crag Eagles, Buzzards, Pheasants, Coastal Crabs, Reef Sharks, River Trout & Deepwater Tuna | `[Actors Ready]` `chicken.ts` (8) + `wildmesh3d.json` (15 birds, 4 fish, 2 crustaceans) | Crows circle dynamically above unrecovered player corpses, Blight blooms, and Hollowed ambushes—acting as diegetic danger tells. |

### B. Mythic High-Fantasy Wildlife (`[New Bespoke Rig]`)

Beyond realistic fauna, Solvane's untamed peaks, badlands, and deep seas teem with classic EverQuest-scale mythical creatures that make every overland crossing feel magical and perilous:

| Mythic Beast | Production Tag | Habitats | Signature Mechanics & Ecological Role |
|---|---|---|---|
| **Alpine Griffins & Cliff-Gryphs** | `[New Bespoke Rig]` | High crags above Valenport, approaches to **Sky-Roost of Vaelryx** | Lion-bodied, eagle-winged apex hunters that swoop from thermal updrafts to snatch highland rams—and careless solo travelers! Telegraphed *Dive-Rake* bleed and *Gale-Wing* knockback; coveted eggs/feathers for Fletching and rare gliding mounts. |
| **Crag Wyverns** | `[New Bespoke Rig]` | Volcanic ridges & outer ledges of **Sky-Roost of Vaelryx** | Two-legged, barbed-tail lesser cousins of the Scalebound Dragons. Hunt in screeching pairs, spitting caustic acid and stinging melee targets with venomous *Wyvern-Barb* tails. |
| **Badlands Basilisks & Stone-Gaze Lizards** | `[New Bespoke Rig]` | Arid mesa canyons approaching **Ziggurat of the Shattered Fang** | Eight-legged armored drake-lizards whose glowing ocular frills channel *Petrifying Gaze*—forcing players to turn away (facing check!) or rely on Cleric/Shaman *Unstone* cleanses. |
| **Dusk-Manticores & Gorge Harpies** | `[New Bespoke Rig]` | Ruined viaducts, mountain passes, borderland badlands | Manticores volley venomous tail-quills at ranged casters; Harpy covens weave discordant *Siren-Shriek* charms/fears, rewarding Bard counter-songs and disciplined line-of-sight pulls. |
| **Abyssal Sea Serpents & Reef Krakens** | `[New Bespoke Rig]` | Deep shipping lanes outside **Valenport**, sunken coastal reefs | Multi-segmented leviathans and tentacled terrors that occasionally breach beside scheduled **Valenport Galleons**, triggering dynamic deck-defense encounters and high-level coastal boss hunts (1–4 players, or solo mastery at +3–6 levels). |

*Concept sheets:* [Suncoast cliff harpy](./art/creatures/c06_coastal_harpy.jpg) (the coastal harpies of Suncoast Downs, Lv 1–10, Chapter 03), [young crag griffin and the adult](./art/creatures/c09_crag_griffin.jpg) (Pineward March young; the adult, also the Tamed Alpine Griffin mount, stands **1.6 m at the shoulder**, a war-charger's height; the sheet draws it smaller, at 1.25 m).

---

### C. Ridable Mounts: Overland Horses & Exotic Regional Steeds

Solvane uses a two-tier mount philosophy: **Horses (`[Actors Ready]`)** provide immediate, richly tacked overland travel across all provinces on Day 1, while **Exotic Regional & Racial Mounts (`[Actors Extension]` & `[New Bespoke Rig]`)** serve as iconic cultural milestones, reputation rewards, and faction badges.

#### Tier 1–2: Solvane Horse Breeds (`[Actors Ready]` — `packages/animal/src/horse.ts`)
Built directly on `horse.ts` (**9 presets**, modular tack `saddlecloth`, `saddle`, `stirrups`, `bridle`, `bit`, `saddle` bone, and `Mount`/`RIDE` pose):
- **Greenhill Cob** (`Pony chestnut`): Halfling & Goblin borderlands starter mount (twice normal running speed, sustained for the whole journey).
- **Valenport Courser** (`Bay` / `Chestnut`): Standard central-province road horse (+50% speed, balanced saddlebags).
- **Sunsteppe Windrunner** (`Arabian grey` / `Palomino` / `Buckskin`): Fastest road/plain sprinter (+65% speed, lighter poise).
- **Crownlands War-Charger** (`Black` / `Dapple grey`): Heavy knightly barding (+60% speed, high daze/dismount resistance).
- **Ironcrag Heavy Draught** (`Draught bay roan`): Massive carrying capacity (+48% speed, built for Dwarven plate and Orcish warriors).

#### Tier 2–3: Exotic Cultural & Endgame Mounts
| Exotic Mount | Production Tag | Cultural / Regional Origin | Gameplay Flavor & Scale Note |
|---|---|---|---|
| **Mountain-Bred Giant War-Draught** | `[Actors Extension]` (`horse.ts` Draught + `deform("giant", 1.55×)`) | **Giantkin** (`2.60–3.20 m`) & highland clans | Preserves physical scale plausibility for towering Giantkin riders; complemented by Giantkin innate overland *Striding March*. |
| **Blood-Tusk War-Boar** | `[Actors Extension]` / `[New Bespoke Rig]` (armored giant boar) | **Orc** war-clans & frontier raiders | Medium-fast (+52%), ferocious stamina over rough terrain, high poise against ambush daze. |
| **Ironcrag Giant Ram** | `[New Bespoke Rig]` | **Dwarf** mountain holds & **The Sunken Forge** approaches | Sure-footed on steep mountain trails (+55%), drastically reduced slope slowdown and fall damage. |
| **Heartwood Crown-Stag** | `[New Bespoke Rig]` (antlered royal stag) | **Sylvan** & **Elf** deep-canopy groves | Graceful forest sprinter (+62%), passes cleanly through dense brush and marsh edges. |
| **Scale-Runner Drake-Steed** | `[New Bespoke Rig]` (wingless raptorial drake) | **Drakeborn** volcanic highlands & **Ziggurat** exiles | Fast, heat-hardened desert/crag charger (+64%) with glowing ember eyes and horned bridle. |
| **Cinderwick Clockwork Strider** | `[New Bespoke Rig]` (brass-and-steam walker) | **Goblin** Tinkering Guild of **Cinderwick** | Audible ticking steam-stride (+58%), built-in headlamp beam for dark roads, never tires (runs on cheap coal/oil charges). |
| **Dusk-Stalker Shadow-Panther** | `[Actors Extension]` / `[New Bespoke Rig]` (saddled giant panther) | **Umbral** subterranean houses | Low-profile silent stride (+60%), reduced nocturnal aggro radius while riding at night. |
| **Frost-Tusked War-Mammoth** | `[Actors Extension]` (`wildmesh3d` Mammoth + howdah/saddle) | **Hall of the Frost-Thane** revered Giantkin / Stoneborn allies | Colossal multi-passenger prestige mount (+45% speed, 2-seat howdah, immune to daze). |
| **Tamed Alpine Griffin** | `[New Bespoke Rig]` | Pinnacle overland / **Sky-Roost** prestige questline | **Grounded Runner + Cliff-Glider (+65% ground / controlled high-altitude glide).** Solvane deliberately **forbids infinite free-flight** so terrain, mountain passes, and Way-Spires stay meaningful while letting Griffin riders leap off peaks over exhilarating streamed vistas! |

---

## 4.2 The Hollowed Dead & Spectral Haunts

Beneath the **Pale Crown**, death rarely rests cleanly. Solvane's undead split into two chillingly distinct branches: physical **Skeletal Legions (`[Actors Ready]`)** bound to armor and bone, and **Incorporeal Spectral Undead (`[New Bespoke Rig]`)** that demand magical steel and sacred wards.

### A. Procedural Skeletal Legions (`[Actors Ready]` — `packages/human/src/skeletal.ts`)
Leveraging `skeletal.ts` atop the exact **10-race rig**, Solvane's Hollowed Dead never collapse into generic human skeletons. Soft flesh strips away, yet racial stature, weaponry, and medieval/fantasy armor remain hauntingly intact:
- **Dwarf Skeletons** (`1.25–1.45 m`, high `robust`): Wide, barrel-ribbed shield-walls with square skulls clad in rusted `med-man-at-arms` mail.
- **Orc Skeletons** (`1.80–2.10 m`): Unmistakable **curving lower tusks** jutting from heavy jaws (`jaw: true`), draped in `warlord` harnesses.
- **Drakeborn Skeletons** (`1.80–2.05 m`): Preserve their **swept, ram, straight, or crown horns** and long reptilian skull silhouettes under `dragon-helmet` plates.
- **Giantkin Skeletons** (`2.60–3.20 m`, or taller via `deform("giant")`): Towering ossuary colossi whose ribcages rattle like iron cages.
- **Elf & Umbral Skeletons** (`1.65–2.00 m`, gracile `robust`): Swift skeletal bowmen (`med-archer`) and necromantic magisters (`wizard`/`priestess` robes).
- **Goblin & Halfling Skeletons** (`0.85–1.15 m`): Scuttling tunnel swarms differentiated by `wear`, `missing` teeth/digits, and unhinged jaws.

#### All Seven Canonical Skeletal Palettes (`SKELETAL_PALETTES`)

| Palette ID | Visual Signature (Bone / Glow) | In-World Lineage | Primary Dungeons & Zones | Combat Role & Counterplay |
|---|---|---|---|---|
| **`ivory`** | Old ivory `#e3d6b8` / Ice-blue `#7fd8ff` | **The Restless Ivory** — Recently fallen frontier soldiers & settlers raised on Star-Ash nights. | Frontier graveyards, nocturnal roads, **Duskhollow Keep** courtyards. | Baseline melee/archer undead. Weak to Blunt (+20% crush) and Cleric/Paladin *Turn Undead*. |
| **`bleached`** | Sun-bleached `#f1ece0` / Cyan `#9ff2ff` (chalky dry) | **Salt- & Sun-Bleached Dead** — Desiccated legionnaires of arid steppes & bone-shoals. | Badlands ruins, coastal wrecks, outer **Ziggurat of the Shattered Fang**. | Immune to bleed/poison; brittle bones shatter under Monk/Warrior blunt strikes into blinding *Bone-Dust*. |
| **`crypt`** | Weathered `#b9ab8a` / Necro-green `#7dff8a` | **Crypt-Bound Rotguard** — Disciplined soldiers embalmed and raised by Conclave necromancers. | **Duskhollow Keep**, **Cinderwick Under-Vaults**, ancient barrows. | Armored shield infantry inflicting *Crypt Rot* (healing reduction); demands disease cures and undead control. |
| **`bog`** | Dark peat `#8a7552` / Amber `#ffb347` (heavily weathered) | **Mire-Stained Drowned** — Peat-preserved war dead rising silently from black fens. | **The Root-Maw Abyss**, marshland ruins. | Water/mud ambushers casting *Mire Grasp* (root/snare) and *Bog Miasma* poison; vulnerable to Fire. |
| **`charred`** | Burnt charcoal `#3d3530` / Fiery orange `#ff5a1f` (very worn) | **Cinder-Revenants** — Forge-defenders and crater dead fused by volcanic fire or Star-Ash blasts. | **The Sunken Forge of Bel-Khaz**, scorched ash-craters. | Fire-immune Dwarven/Drakeborn bruisers emitting heat pulses and exploding in *Cinder Burst* on death. |
| **`lich`** | Pale `#cfc8bb` / Arcane violet `#a77bff` + **Glowing Rib-Cage `heart` Light** | **Pale-Heart Liches** — Sorcerers whose phylactery soul-spark burns visibly inside their sternum. | **Duskhollow Keep** sanctum, **Vault of the Pale Conclave**. | Apex undead casters immune to mundane Mez. **Core Mechanic:** When the ribcage `heart` flares, interrupts or *Smite Undead* stagger the Lich and shatter its arcane shield. |
| **`gilded`** | Polished gold `#c9a24a` / Warm gold `#fff1c4` | **The Gilded Ossuary** — Pre-Sundering royal honor guards lacquered in alchemical gold. | **Ziggurat of the Shattered Fang**, **Vault of the Pale Conclave**. | Elite armored wardens & mini-bosses with massive Spell Resistance (requiring Shaman *Malo* / Enchanter *Tash*). |

### B. Spectral & Incorporeal Undead (`[New Bespoke Rig]`)
To deliver the classic EverQuest chills of haunted keeps—where mundane iron passes harmlessly through mist—Solvane pairs skeletal legions with bespoke spectral entities:
- **Spectral Wraiths & Dread Shades** (`[New Bespoke Rig]`): Flowing translucent cloth-and-smoke silhouettes with hollow glowing eyes drifting through **Duskhollow Keep** and **Vault of the Pale Conclave**. **Magic/Silver Threshold:** Immune to non-magical mundane weapons, making silvered Dwarven blades, Magician conjured weapons, and Enchanter *Enchant Weapon* thrilling early-to-mid milestones!
- **Pale-Crown Banshees** (`[New Bespoke Rig]`): Floating spectral weepers whose telegraphed *Keening Wail* inflicts AoE mana-burn and silence unless interrupted by Monk kicks, Paladin stuns, or Rogue gouges.
- *Concept sheet:* [wraith, Pale-Crown banshee and blood-wraith](./art/creatures/c11_duskhollow_spectres.jpg) at true size (Duskhollow Keep).
- **Bone-Amalgam Colossi** (`[New Bespoke Rig]`): Multi-limbed ossuary constructs stitched from dozens of battlefield skeletons by Conclave High Liches, serving as dungeon wing bosses.

---

## 4.3 The Ashen Blight & The Order of the Silver Beak

The **Ashen Blight** is Solvane's creeping biological horror—born from prolonged inhalation of drifting **Star-Ash** shed by the **Pale Crown**. Where necromancy strips flesh away, the Blight warps living bodies while their hearts still hammer.

![The Order of the Silver Beak confronting the Ashen Blight and Hollowed Dead](./art/09_ashen_blight_wardens.jpg)

### Pathology & The Plague-Twisted Deform (`[Actors Extension]` — `deform("blight")`)
Directly extending the planned recipe hook in `packages/core/src/deformRecipe.ts` (*"More recipes (the plague's twisted bodies) follow"*), Blight infection manifests across four escalating stages:
1. **Stage I — Ash-Cough (*Incubation*):** Pale chalk-dust around nostrils and nails; grey subdermal veining. Curable via Order of the Silver Beak tonics or Cleric/Druid/Shaman cleanses.
2. **Stage II — Cinder-Crust (*Symptomatic*):** Calcified ash-plates erupt across shoulders and forearms; dull amber-grey eye haze. *Ash-Touched* victims drop choking ash-clouds when struck.
3. **Stage III — The Twisting (*`deform("blight")` Active*):** Asymmetric spinal hunch, one hypertrophied calcified claw-arm, slack jaw, glowing ash-fissures splitting the skin, and an erratic lurching sprint. **Blight-Twisted Hulks** and **Ash-Hounds** anchor **The Blighted Abbey of Saint Veyn**.
4. **Stage IV — Star-Ash Bloom (*`[New Bespoke Rig]` Terminal Hive*):** The host petrifies into a towering, pulsing crystalline ash-spire that periodically detonates **Spore-Ash Squalls**, empowering Blighted mobs and draining unwarded stamina/mana until burned down by DPS.

*Concept sheet:* [the four stages on one body](./art/creatures/c13_blight_stages.jpg). Hulks, ash-hounds and Ascended Blight-Knights have no picture yet.

**Tactical Counterplay:** **Silver-Moss Draughts** (Alchemy), **Clockwork Rebreathers** (Goblin Tinkering), and **Shaman/Cleric Disease Wards** counter *Ash-Choke* stacking—rewarding smart dungeon preparation.

### The Order of the Silver Beak (`[Actors Ready]` — `med-plague-doctor`)
Clad in the unmistakable **`med-plague-doctor`** kit (beaked silver-and-leather respirator mask packed with alpine moss, wide waxed hat, heavy dark coat, apothecary belts, and `costume.ts` capes), the Order has fractured into two rival factions by 612 AS:
- **The Lantern Chirurgeons (Mercy Wing — Allies):** Stationed in lazarettes outside **Valenport** and **Cinderwick**. Neutral healers across all 10 races, Alchemy masters, and questgivers paying bounties for Star-Ash samples and mercy-kills of Stage III Twisted victims. Identified by clean oiled coats, brass-trimmed silver beaks, and warm amber belt lanterns.
- **The Cinder Purifiers (Radical Zealots — Antagonists):** Occupying **The Blighted Abbey of Saint Veyn**. Clad in soot-blackened coats, tarnished iron beaks etched with Pale Crown sigils, and swinging censers of green-gold alchemical fire. Believing Star-Ash is a sacred forge, they torch infected border villages and cultivate conscious Stage III **Ascended Blight-Knights**—fighting with *Cauterizing Grenades* (ground fire DoTs), *Leech-Gas* (mana drain), and expendable Twisted Penitents.

---

## 4.4 Humanoid, Beastmen, Fungal & Construct Antagonists

Civilization in Solvane is a constellation of lantern-lit cities ringed by cunning, organized enemies who pull reinforcements, lay traps, and master forbidden craft.

### 1. Gnoll Packs & Beastmen Tribes (`[New Bespoke Rig]` + `[Actors Ready]` Canids)
- **Gnoll Packs (*Gnollcrag Warrens*):** Bespoke hunched, digitigrade hyena-snouted beastmen—Solvane's iconic early-to-mid dungeon rite of passage (heir to Blackburrow)—flanked by `wildmesh3d` War-Hyenas and rabid Grey Wolves (the Redjaws' beasts have these two names everywhere).
  - *Signature Mechanics:* Linked pack aggro; **Runner Reflex** (at 20% HP, wounded Gnoll Scouts howl and bolt down tunnels to fetch 4–6 allies—teaching every new group the gospel of **Snare** and **Root**); **Bone-Cackler Shamans** casting heals and slows; **War-Chief Ironmaw** (with Fang-Caller Grizzak and Master Brewer Snarltooth, [Chapter 03](./03_world_gazetteer_and_dungeons.md) dungeon 1).
  - *Concept sheets:* [scout turnaround](./art/creatures/c01_gnoll_scout_turnaround.jpg) (the gnoll base body), [the five ranks](./art/creatures/c02_gnoll_ranks.jpg), [the three named gnolls](./art/creatures/c03_gnoll_bosses.jpg). Look: spotted dun hyena fur, a dark mane, and the **Redjaw** clan mark, a rust-red stained muzzle.
- **Tunnel-Kobolds & Crag-Minotaurs (`[New Bespoke Rig]`):** Candle-helmeted reptilian-canine Kobold miners skittering through borderland silver mines, and towering bull-headed **Crag-Minotaurs** guarding ruined highland labyrinths with massive knockback *Gore-Charges*.

### 2. The Shattered Conclave (`[Actors Ready]` 10 Races + Fantasy Wardrobe)
- **Identity:** Multi-racial apocalyptic cult uniting rogue **Umbral** mind-benders, fallen **Elf/Human** arcanists, exiled **Dwarf** rune-breakers, and zealots across all 10 races in `wizard`, `witch`, `priestess`, and `warlord` kits masked with Pale Crown emblems (`costume.ts`/`emblem.ts`).
- **Habitats & Tactics:** Anchor **Vault of the Pale Conclave**, hidden cells inside **Cinderwick Under-Vaults**, and **Duskhollow Keep**. Combine *Silence* hexes, *Charm*, and **15-second Ritual Escalations**—if a Ritualist finishes chanting un-interrupted, a live Veil-Tear rips open mid-pull.

### 3. Scale-Kin Guardians & Temple Serpents (`[Actors Ready]` Drakeborn + `[New Bespoke Rig]` Naga)
- **Identity:** Fanatical primordial **Drakeborn** (`scales`, `crown`/`swept` horns, dorsal `crest`, `dragon-helmet` & antique `hoplite` bronze armor) allied with bespoke **Serpent-Tailed Naga Priestesses (`[New Bespoke Rig]`)**, **`gilded`** skeletons, and giant `wildmesh3d` **King Cobras, Anacondas, and Crocodiles** inside **Ziggurat of the Shattered Fang**.
- **Tactics:** Poison-and-fire resist checks, destructible *Venom Totems*, and deadly *Tail-Sweep* knockbacks off stepped pyramid ledges.

### 4. Fungal, Botanical & Under-Roots Horrors (`[New Bespoke Rig]` — *The Root-Maw Abyss*)
To ensure Solvane's subterranean jungle feels deeply alien and wondrous, **The Root-Maw Abyss** introduces an original high-fantasy botanical and chitinous ecology alongside `bog` undead and giant reptiles:
- **Spore-Maw Myconids & Cap-Brutes (`[New Bespoke Rig]`):** Bioluminescent fungal humanoids dispersing hallucinogenic *Confusion Spores* (scrambled movement / minor Mez) and healing fungal rings.
- **Blight-Strangled Treants & Thorn-Hulks (`[New Bespoke Rig]`):** Ancient corrupted forest guardians rooted in Star-Ash runoff—heavy bark-armor melee titans vulnerable to Fire and Axes, snapping entangling roots beneath backline healers.
- **Abyssal Chitin-Stalkers & Giant Spiders (`[New Bespoke Rig]`):** Ceiling-dropping web-spinners applying stacking *Paralytic Venom* and *Web-Snare*, rewarding vigilant upward camera awareness and poison cures.

### 5. Arcane Golems & Cinderwick Clockwork Constructs (`[New Bespoke Rig]`)
*(Distinct from `Actors`' sci-fi robots—built specifically in high-fantasy runic stone and brass-and-steam clockwork aesthetics.)*
- **Runic Obsidian & Forge-Iron Golems (`[New Bespoke Rig]`):** Tireless guardians of **The Sunken Forge of Bel-Khaz** and **Vault of the Pale Conclave**. Completely immune to Mez, Charm, Poison, Disease, and Bleed; cycle periodic *Spell-Reflection Wards* (forcing Wizards to hold nukes while Warriors and Monks hammer through stone plating).
- **Goblin Clockwork Automata & Steam-Juggernauts (`[New Bespoke Rig]`):** Rogue brass-and-boiler walkers, spring-loaded sapper-spiders, and gear-driven flame-turrets built by the **Cinderwick Sapper-Syndicate** inside **Cinderwick Under-Vaults**. Vulnerable to Lightning/Water magic and Rogue *Disable Mechanism* sabotage.

### 6. Renegade Warbands & Raiders (`[Actors Ready]`)
- **Blood-Tusk Orc Marauders** (`markChance: 0.70`, `warpaint_mask`, `warlord`/`viking` gear with group *War-Chant* haste buffs), **Cinderwick Goblin Sappers** (flash-smoke bombs & proximity mines), **Umbral Dusk-Blades** (`ninja`/cowl assassins), and frontier highwaymen (`med-archer`, `med-man-at-arms`).

### 7. Veridia's Lesser Threats (named in Chapter 03, no family above)
Chapter 03 puts these in Veridia's first zones and dungeons. They had no bestiary entry; the sheets are their first picture and their first size. Mechanics are still open (`systems/GAPS.md`).

| Threat | Where (Chapter 03) | Production Tag | Concept sheet |
|---|---|---|---|
| **Cellar oozes, cistern-oozes, vat-slimes** | Valenport Undercroft (Lv 1–4), Gnollcrag Flooded Cistern, Snarltooth's vats | `[New Bespoke Rig]` (AssetGenerator `creature_murk_slime` / `creature_lumen_slime` as a start) | [c04](./art/creatures/c04_cistern_oozes.jpg): murky, milky and amber jelly with what they swallowed inside; never toxic green |
| **Giant wharf-rats, giant cavern rats** | Valenport (Lv 1–5), Gnollcrag Warrens | `[Actors Ready]` if a WildMesh3D rat exists, else AssetGenerator `creature_quarry_rat` | [c05](./art/creatures/c05_giant_rats.jpg) |
| **Briar-spriggans** | Brambleford Vale, Briar-Hollow Thicket (Lv 5–10) | `[New Bespoke Rig]` | [c07](./art/creatures/c07_briar_spriggan.jpg): bramble-cane body, blackthorn mask face, leaf-and-blackberry crown |
| **Giant forest spiders** | Pineward March (Lv 1–12) | `[New Bespoke Rig]` (AssetGenerator `crawler_spider_wolf` as a start) | [c08](./art/creatures/c08_forest_spider.jpg): pine-bark camouflage hunting spider; the Root-Maw chitin-stalkers (§4.4.4) are a different, larger family |
| **Grave-wisps, aqueduct wisps, restless highland spirits** | Suncoast Downs barrows and Broken Aqueduct (Lv 1–10), Pineward March | `[New Bespoke Rig]` + Engine see-through custom material | [c10](./art/creatures/c10_wisps_spirits.jpg): faint, mostly transparent, they bend light more than they shine (Chapter 05 §4.7.1) |
| **Stone gargoyles** | Duskhollow Keep gatehouse (Lv 15–18) | `[New Bespoke Rig]` | [c12](./art/creatures/c12_gargoyle.jpg): rain-stained Age II slate and limestone, crouched as a statue until it wakes |
| **Blood-wraiths** | Duskhollow Keep ossuary (Lv 22–26) | `[New Bespoke Rig]` (shares the wraith rig, §4.2 B) | [c11](./art/creatures/c11_duskhollow_spectres.jpg) |

---

## 4.5 Apex Titans, Elder Dragons & Veil-Tear Outsiders

At the zenith of Solvane's threat hierarchy stand colossi and extraplanar powers that shake the terrain, warp the sky, and challenge tight-knit **2–4 player small groups** at-level—or veteran **solo legends** returning **+3–6 levels higher** with pinnacle Loom-Forged procedural gear, resist tonics, and mastery of their full class kit.

### 1. Giant-Deformed Primeval Beasts (`[Actors Ready]` — `deform("giant")`)
Applying `deform("giant")` (`2.6×` dungeon elites up to `6×–12×` overland world-bosses and mythic `18×–24×` Leviathans) transforms familiar fauna via **square-cube biology** (thickened pillar legs `1.32`, massive paws `1.40`, heavy neck `1.28`, scarred weathered pelts, and earth-shaking slowed gait `rate = 1 / sqrt(scale)`):
- ***Old Ironhide* (`3.5×` Grizzly Bear):** Northern timberland terror audible half a kilometer away via snapping pines.
- ***Tusk-Mother Brakk* (`4.0×` Primeval Mammoth):** Glacial matriarch striding outside **Hall of the Frost-Thane** with a full herd escort.
- ***The Root-Maw Sovereign* (`6.0×` Dread Anaconda):** Coiled apex predator shattering flooded stone pillars in **The Root-Maw Abyss**.
- ***Gorge-King Vorak* (`3.0×` Apex Crocodile):** Stalking drowned bridges beneath **Ziggurat of the Shattered Fang**.

### 2. Stoneborn Giants (Frost & Obsidian) (`[Actors Ready]` + `[Actors Extension]`)
- **Identity:** The primordial `6 m` to `12 m` ancestors of playable **Giantkin** (`giantkin` layered with `deform("giant")` at about `2.3×–3.8×`, matching [Chapter 03](./03_world_gazetteer_and_dungeons.md)'s Hall of the Frost-Thane; amplified glossy mineral `crystals`, braided snow-white beards, and scaled Nordic `viking` fur-and-iron warplate).
- **Frost-Born (*Hall of the Frost-Thane*):** Glacial colossi commanding giant Mammoths and Polar Bears, locked in an ancient blood-feud with the Scalebound Dragons. Tuned as a **Small-Group (2–4) / Solo-Mastery Pinnacle (+3–6 levels)** hall.
- **Obsidian-Born (*Cinder Ridges / Bel-Khaz*):** Magma-fissured basalt titans contesting deep volcanic forges.
- **Tactics:** Monumental *Glacial Sweep* cleave arcs, boulder throws punishing sloppy spacing, and telegraphed *Avalanche Stomp* shockwaves synced to their slow `1 / sqrt(scale)` footfalls.

### 3. Scalebound Elder Dragons (`[New Bespoke Rig]` — *Sky-Roost of Vaelryx*)
- **Identity:** Full bespoke, articulated, multi-winged **Elder Dragons**—ancient sovereigns of sky and ley-line led by **Vaelryx the Pale-Crowned**, perched atop the storm-wracked spires of **Sky-Roost of Vaelryx**.
- **Classic EQ Dragon Encounter Grammar (Small-Group & Solo-Mastery Pinnacle):**
  - *Draconic Fear Aura:* Periodic encounter-wide dread requiring Cleric/Paladin/Bard *Courage* wards, personal resist tonics/procedural Magic Resist affixes, or timed self-cleanses.
  - *Sacred Positional Discipline:* **Front** = lethal *Tempest Breath Cone* (resist check + defensive cooldowns); **Rear** = punishing *Tail Swipe* stun/knockback; **Flanks** = the melee sweet spot.
  - *Wing Buffet & Aerial Strafes:* Knockbacks near cliff edges; dragons fight with their feet on the ground and fly only to get somewhere (Arnd, 2026-12-25): at half health Vaelryx sweeps over her foes and lands behind them, while small groups or solo heroes duck behind shattered spires while burning down swooping **Wyverns** and **Drakeborn Wyrm-Guard**.
  - *The Giant vs. Dragon Blood-Feud:* Echoing Velious's iconic faction war, allying with **Hall of the Frost-Thane** makes you Kill-on-Sight to the **Scalebound Broods** (and vice versa)—unlocking mutually exclusive Seeded Epic armor templates, draconic/giantish languages, and lair shortcuts.

### 4. Veil-Tear Planar Outsiders (`[New Bespoke Rig]`)
Ragged **Veil-Tears** beneath the Pale Crown bleed non-mortal realities into Solvane:
- **Primordial Elementals (`[New Bespoke Rig]`):** Floating, coalesced embodiments of **Cinder-Flame** (**Bel-Khaz**), **Living Mire & Thorn** (**Root-Maw Abyss**), **Glacial Gale** (**Frost-Thane**), and **Star-Ash Tempest** (**Sky-Roost**).
- **Outer Veil Horrors (`[New Bespoke Rig]`):** Mind-bending, multi-limbed starlight-and-void entities (*Veil-Weavers*, *Fracture-Stalkers*, *Pale-Crown Seraphim*) anchoring **Vault of the Pale Conclave** and the endgame **Outer Veil** planes (tuned for **2–4 player small groups** at-level or **solo-mastery heroes** who out-level them or, at the cap, use Heroic Over-Power gear)—testing sanity/mana preservation, dispel coordination, and planar resist attunement.

---

## 4.6 Signature Dungeon Threat Matrix & Production Asset Roadmap

### All 10 Canonical Signature Dungeons
All 10 dungeons are **classic labyrinths that are part of the open world** (levels and order owned by [Chapter 03](./03_world_gazetteer_and_dungeons.md)), designed **Solo & Small-Group First (1–4 players)** with fixed monster levels—never level-scaled down, yet **every dungeon is soloable in principle** by returning **+3–6 levels higher** with strong **Loom-Forged procedural gear** and consumables:

| # | Signature Dungeon | Level | Target Scale (v1.0) | Dominant Threats | Asset Mix (`Actors` vs. Bespoke) | Iconic Mechanical Signature |
|---|---|---|---|---|---|---|
| 1 | **Gnollcrag Warrens** | 8–16 | 1–4 Players (Solo-Capable +3–6 lvls) | Gnoll Packs, War-Hyenas, rabid Grey Wolves | `[New Bespoke Rig]` Gnolls + `[Actors Ready]` Hyenas/Wolves | Multi-tier burrows; fleeing runners teach **Snare/Root** & camp-splitting. |
| 2 | **Duskhollow Keep** | 15–26 | 1–4 Players (Solo-Capable +3–6 lvls) | Hollowed Dead (`ivory`/`crypt`/`lich`), Spectral Wraiths, Conclave scouts | `[Actors Ready]` `skeletal.ts` + `[New Bespoke Rig]` Wraiths/Banshees | **Day/Night Shift** + **Magic Weapon Threshold** for spectral halls. |
| 3 | **The Sunken Forge of Bel-Khaz** | 18–30 | 1–4 Players (Solo-Capable +3–6 lvls) | `charred` Dwarven/Drakeborn dead, Runic Forge Golems, Cinder Elementals | `[Actors Ready]` `skeletal.ts` (`charred`) + `[New Bespoke Rig]` Golems/Elementals | High Fire Resist; spell-reflecting golems, exploding Cinder-Revenants, deep-iron blueprints. |
| 4 | **The Blighted Abbey of Saint Veyn** | 22–34 | 1–4 Players (Solo-Capable +3–6 lvls) | Ashen Blight Hosts (Stages II–IV), Cinder Purifier Zealots | `[Actors Ready]` `med-plague-doctor` + `[Actors Extension]` `deform("blight")` + `[New Bespoke Rig]` Ash-Blooms | Disease/contagion wards, Silver-Moss tonics, burning Stage IV Ash-Hives mid-fight. |
| 5 | **The Root-Maw Abyss** | 25–38 | 1–4 Players (Solo-Capable +3–6 lvls) | `bog` dead, Myconids, Blighted Treants, Giant Spiders & Anacondas/Crocs | `[Actors Ready]` `bog`/Reptiles (`deform("giant")`) + `[New Bespoke Rig]` Fungal/Botanical Horrors | Flooded fungal canyon; ceiling spider ambushes, spore-confusion, Mire snares. |
| 6 | **Cinderwick Under-Vaults** | 28–40 | 1–4 Players (Solo-Capable +3–6 lvls) | Goblin Sappers, Clockwork Automata, Conclave cells, `crypt` dead, Giant Rats | `[Actors Ready]` Goblins/Rats + `[New Bespoke Rig]` Clockwork Constructs | Pitch-black aqueducts (**Infravision/Lanterns**), Rogue trap disarming, steam-turrets. |
| 7 | **Ziggurat of the Shattered Fang** | 35–48 | 1–4 Players (Solo-Capable +3–6 lvls) | Scale-Kin Drakeborn, Naga Priestesses, `bleached`/`gilded` dead, Basilisks & Giant Cobras | `[Actors Ready]` Drakeborn/`gilded`/Cobras + `[New Bespoke Rig]` Naga/Basilisks | Vertical pyramid; *Petrifying Gaze* facing checks, Spell-Resist `gilded` wardens, Venom Totems. |
| 8 | **Vault of the Pale Conclave** | 42–52 | 1–4 Players (Solo-Capable +3–6 lvls) | Shattered Conclave Magisters, `lich` Lords, Bone-Colossi, Outer Veil Horrors | `[Actors Ready]` 10-race cultists/`lich` + `[New Bespoke Rig]` Bone-Colossi/Veil Horrors | 15s ritual interrupts, Lich ribcage `heart` phases, strict **Mez/Charm**, Veil-Seals. |
| 9 | **Hall of the Frost-Thane** | 48–58 | Small-Group (2–4) / Solo-Mastery Pinnacle (Lv 60 + Heroic Over-Power) | Stoneborn Frost Giants, Giant Mammoths/Polar Bears, Glacial Elementals | `[Actors Ready]` `giantkin`+`deform("giant")`/Mammoths + `[New Bespoke Rig]` Glacial Elementals | Colossal architecture; slow telegraphed titan sweeps, Cold Resist, Giant-vs-Dragon fulcrum. |
| 10 | **Sky-Roost of Vaelryx** | 52–60 | Small-Group (2–4) / Solo-Mastery Pinnacle (Lv 60 + Heroic Over-Power) | Elder Dragon **Vaelryx**, Wyverns, Griffins, Drakeborn Guard, Tempest Elementals | `[New Bespoke Rig]` Elder Dragon/Wyverns/Griffins + `[Actors Ready]` Drakeborn Guard | Pinnacle dragon encounter: Fear Aura, Breath/Tail positioning, aerial spire-cover, Outer Veil Seal. |

### Production Asset Roadmap Summary (Day-1 Velocity vs. Full High-Fantasy Ceiling)
| Tier | Production Scope | Immediate Deliverables |
|---|---|---|
| **Wave 1 — `[Actors Ready]` (Day-1 Playable Vertical Slice)** | Zero new base rigs needed; direct `ArndRosemeier/Actors` integration | All 10 playable races & mixed heritage, all 7 `skeletal.ts` undead palettes, `deform("giant")` apex wildlife & Stoneborn Giants, 9 `horse.ts` mounts + tack, 100 WildMesh3D fauna, Plague Doctors (`med-plague-doctor`), Conclave cultists, and medieval/fantasy NPCs. |
| **Wave 2 — `[Actors Extension]` (Early Alpha Polish)** | Targeted procedural deform & harness extensions | `deform("blight")` plague-twisted humanoid/beast deform recipe, Giantkin scaled War-Draughts, saddled War-Boars, Shadow-Panthers, and War-Mammoth howdahs. |
| **Wave 3 — `[New Bespoke Rig]` (Signature High-Fantasy Pillars)** | Dedicated creature & mount rig pipeline (AssetGenerator rigs → `.glb` → Engine) | **Tier A (Core Dungeons):** Gnolls, Spectral Wraiths/Banshees, Goblin Clockwork Automata, Runic Golems, Fungal/Treant/Spider Abyss horrors, Naga & Basilisks.<br>**Tier B (Mythic & Endgame):** Scalebound Elder Dragons (**Vaelryx**), Wyverns, Alpine Griffins, Sea Serpents/Krakens, Primordial Elementals, Outer Veil Horrors, and Exotic Racial Mounts (Giant Rams, Crown-Stags, Drake-Steeds, Clockwork Striders). |

---

# Part II: Classic EverQuest Gameplay Pillars Reimagined for Modern Players

Classic *EverQuest* forged lifelong friendships because Solvane's forebear demanded **cooperation, preparation, and presence**. Its friction only soured when artificial waiting or cruel griefing wasted an evening. Solvane preserves the **emotional stakes and social magic** while modernizing every painful edge.

---

## 4.7 Solo-Viable & Small-Group (1–4 Player) Combat & The Role Trinity+

Solvane honors the tactical thrill of classic *EverQuest* without ever locking solo adventurers out of the world. **Every one of the 14 classes is fully solo-viable** across open zones and dungeon outer wings through self-sustain loops, consumables, campfires, and **Loom-Forged procedural gear**—and **every encounter in v1.0 is soloable in principle** by out-leveling it by **+3–6 levels**. At the same time, **2–4 player small groups** unlock the exhilarating at-level synergy of the **Trinity+**: **Tank**, **Healer**, **Damage**, and **Control & Support**. *(For full 14-class ability kits, solo sustain rotations, cooldowns, and small-group synergy rules, see [Chapter 06: Classes, Abilities & Procedural Loot](./06_classes_abilities_and_procedural_loot.md).)*

### The 14-Class Role Architecture

| Class | Primary Role | Secondary / Iconic Utility | Signature Solo & Small-Group Contribution |
|---|---|---|---|
| **Warrior** | Main Tank (Mitigation) | Sustained Melee DPS | Unmatched physical durability, *Defensive Stance* cooldowns, *Provoke* snap-aggro, apex boss anchor & self-reliant solo bruiser. |
| **Paladin** | Tank (Stun / Undead) | Off-Healer / Buffer | *Lay on Hands* emergency save, caster stun-locks, *Slay Undead* sovereign in Duskhollow Keep, Fear-ward *Courage*, Resurrection. |
| **Shadowknight** | Tank (Snap-Aggro / Puller) | Snare / DoT / Off-Control | Instant threat lock via *Disease/Darkness*, **Snare** for runners, **Feign Death** split-pulling, Life-Tap sustain. |
| **Cleric** | Main Healer | Buffer / Undead Control | Premier healing efficiency (high-throughput single-target heals & reactive wards), top **HP/Armor buffs**, *Pacify* camp-pacification, radiant undead smiting for solo delves, **96% XP-Recovery Resurrection**. |
| **Druid** | Healer / Support | Snare / Root / Magic Transit | Versatile regen & poison/blight cures, **Star-Circle solo & small-group teleportation**, *Harmony* outdoor pulling, **Snare/Root**, campfire & weather mastery. |
| **Shaman** | Support / Debuffer | Healer / Stat Buffer | Premier **Enemy Slow** (cuts swing and cast speed by 35%, rising to 55% by Lv 56), *Malo* resist debuffs, **Haste & Stat buffs**, *Cannibalize* mana loop, Alchemy/plague mastery. |
| **Ranger** | Sustained DPS (Ranged/Melee) | Tracker / Puller / Snare | **Tracking** (locates named bosses & stealthed predators zone-wide), **Snare** & *Harmony*, emergency off-tank peel, campfire bonuses. |
| **Rogue** | Burst Melee DPS | Scout / Trap & Lock Master | Devastating positional *Backstab* & venoms, **Stealth scouting**, disarming clockwork traps/locks in Cinderwick Under-Vaults, *Evade* threat drops, corpse-dragging. |
| **Monk** | Melee DPS / Master Puller | Off-Tank / Interrupt | **Feign Death** camp-splitting maestro, crushing blunt damage (shatters `ivory`/`bleached` skeletons & stone golems), *Mend* self-heal, caster-interrupt kicks. |
| **Bard** | **Control & Support (Hybrid)** | Puller / Mana-Stamina Engine | **Dynamic Song Weaving** (run speed, mana/stamina regen, haste, resist songs, AoE *Mez* & *Charm*), unmatched solo kiter & party glue. |
| **Wizard** | Burst Magical DPS | Root / **Way-Spire Transit** | Unrivaled elemental nukes (Fire/Ice/Magic) to burst runners & boss phases, *Concussion* threat drop, **Way-Spire solo & small-group (1–4) teleportation**. |
| **Magician** | Sustained Magical DPS | Summoner / Utility | **Elemental Pets** (Earth root-tank, Fire nuke, Air stun, Water DPS), *Call of the Hero* (in-dungeon party summons), conjured magic weapons/arrows/focus items. |
| **Enchanter** | **Master Crowd Control** | Mana Regen / Haste / Debuff | **Mez** (long crowd lock), **Charm** (high-risk monster enslavement), **Clarity** (mana regen), premier **Haste**, *Tash* magic-resist debuff, *Enchant Weapon*, *Lull*. |
| **Necromancer** | DoT / Undead Specialist | **Corpse Summoner** / Mana Battery | Premier Damage-over-Time, *Undead Mez/Charm*, **Feign Death**, *Twitch* mana transfers to healers, **`Summon Remains`** corpse recovery from dangerous boss rooms. |

### Core Combat Pillars
1. **Aggro & Threat Discipline:** Enemies track a real hate table driven by damage, healing, debuffs, and proximity. Modern clarity comes through **Target-of-Target portraits** and **diegetic tells** (subtle pulsing crimson rim on the nameplate + guttural audio bark when threat nears a flip)—letting DPS throttle or pop *Evade*/*Concussion*/*Feign Death* by feel instead of staring at spreadsheets.
2. **Pulling & Camp-Splitting:** Dungeon rooms hold linked packs of 2–5 dangerous enemies. Skilled pullers—solo or in 2–4 player parties—use **Feign Death** splitting (Monk/SK/Necro), **Lull** (Cleric/Enchanter/Paladin), **Harmony** (Druid/Ranger), and **Line-of-Sight cornering** to isolate casters.
   - *Sanctuary Leash:* Fleeing trains remain electric inside dungeons, but crossing a **Zone Sanctuary Threshold** triggers a 6-second ward-leash resetting mobs to their patrol anchors, so a successful escape really ends the chase.
3. **Crowd Control (Mez, Root, Snare, Charm):**
   - **Mez:** Locks an add for 30 s (Enchanter *Mesmerize*; the Bard's AoE *Lullaby* holds 12 s); breaks on *any* damage; Bosses and Sovereigns are immune. A glowing spiral rune halo + crystalline chime clearly signals DPS to hold AoE.
   - **Root:** Pins melee threats while casters step back (15% chance to break on each direct hit; damage over time never breaks it).
   - **Snare:** Halves movement speed—sacred insurance against runners in **Gnollcrag Warrens** and **Duskhollow Keep**.
   - **Charm:** Enslaves dungeon elites for massive DPS, offset by tense surprise breaks demanding instant Re-Mez/Root reflexes.
4. **Magic & Silver Weapon Thresholds:** Certain high-fantasy threats (**Spectral Wraiths**, **Banshees**, **Planar Outsiders**) ignore mundane iron—making early **Loom-Forged enchanted procedural weapons** (see [Chapter 06](./06_classes_abilities_and_procedural_loot.md)), Dwarven silvered blades, Magician summoned weapons, and Enchanter *Enchant Weapon* unforgettable power milestones.
5. **Resource Pacing & Campfire Downtime:** Mana and Endurance require thoughtful budgeting, but Solvane replaces 8-minute spellbook-staring with **Tactical Campfires (30–60s Recovery)**. Pitching a **Campfire** (a flickering fire lamp with smoke particles) out of combat multiplies HP/Mana/Endurance regen by **4×**, amplifies Bard songs and *Clarity*, activates cooked food buffs, and creates warm solo or co-op breathers between intense pulls.

---

## 4.8 Day/Night, Weather & Vision Mechanics

Powered by the Engine's dynamic GI, lamps and weather, darkness and climate are **tactile gameplay layers**, not visual filters.

![Torchlit Dungeon Delve — Real darkness, dynamic firelight, and small-group tactics](./art/07_torchlit_dungeon_delve.jpg)

### Real Darkness & Dynamic Light Sources
- Moonless nights, dense canopies (**The Root-Maw Abyss**), and lightless aqueducts (**Cinderwick Under-Vaults**) drop to genuine gloom where unlit enemies vanish past 8 meters.
- Adventurers counter night with **Off-Hand Torches** (bright, warms against cold, occupies off-hand), **Belt-Clipped Oil Lanterns** (crafted via Tinkering/Smithing; hands-free, burns lamp oil), **Arcane Lightstones**, and **Glowing Enchants**.
- *Stealth vs. Flame:* Active firelight expands enemy night-detection radius; Rogues, Rangers, and Umbrals douse lanterns before creeping past sentries.

### Racial Vision Matrix (Anchored in `Actors` Physiology; race assignments owned by [Chapter 02](./02_peoples_classes_and_factions.md))

| Vision Tier | Playable Races | `Actors` Visual Basis | Night & Dungeon Experience |
|---|---|---|---|
| **Normal Vision** | **Human** | `eyeGlow: 0`, surface eyes | True color by day; genuine pitch darkness at night/underground. Depend on lanterns, torches, lightstones, or vision elixirs. |
| **Low-Light (Twilight) Vision** | **Elf**, **Sylvan**, **Halfling** | Subtle `eyeGlow` (`0–0.45`), starlight/forest/hearth heritage | Moonlit wilds and dim ruins remain crisp in cool silver-indigo tones; only sealed subterranean vaults require a flame. |
| **Infravision (Thermal Sight)** | **Dwarf**, **Orc**, **Goblin**, **Drakeborn**, **Giantkin** | Subterranean delvers & ember/amber glowing eyes (`0.05–0.55`) | Warm-blooded living foes glow in amber-crimson heat silhouettes through total darkness. **Lore Twist:** Cold-blooded reptiles, Stone Golems, and **The Hollowed Dead** (save fiery `charred` dead and `lich` hearts) read faint/cold—so Dwarves, Orcs and Giantkin still carry lanterns into crypts! |
| **Ultravision (Shadow-Sight)** | **Umbral** | Brightest `eyeGlow` (`0.55–1.0`) & luminous `veins` | Crystal-clear monochrome violet-silver sight in absolute blackness, spotting cold undead and distant ledges effortlessly. Mild midday desert glare (mitigated by hoods or alchemy eye-drops). |

### Nocturnal Spawns & Star-Ash Squalls
- **Dusk-Shift World:** At nightfall, road guards retreat to lantern waystations; bandits yield **Duskhollow Keep's** courtyards to **`ivory`/`crypt`** dead and **Spectral Wraiths**; nocturnal big cats and rare bosses spawn exclusively under the stars.
- **Star-Ash Squalls:** Periodic regional storms when the **Pale Crown** flares. Visibility drops into silver-grey haze, undead and Blighted threats gain +15% ferocity, unwarded travelers slowly stack *Ash-Choke* unless shielded by campfires/rebreathers/wards—and precious **Condensed Star-Ash Motes** fall on high ridges for daring Spell Research and Alchemy harvesters.

---

## 4.9 Travel, Mounts & World Scale

> **Data (0.024):** `data/world.json` owns travel, mounts, bind rules, the clock, falls, exposure and size (WLD-01..12, CLS-10). One seamless world: each continent is one streamed landmass, the 30 zones are named regions without zone lines. Both bind rules hold: pure casters bind themselves anywhere outside dungeons; Clerics, Druids, Shamans and Wizards also bind others at temples, shrines and Way-Spires.

Solvane rejects instant click-anywhere map teleportation because **geography creates adventure, regional economies, and memorable journeys**.

1. **Overland Mounts (`horse.ts` & Exotic Regional Steeds):** Physical mounts power cross-province road travel with terrain affinities, upgradeable tack/saddlebags, and automatic **Hitch-Post Stabling** outside tight dungeon entrances.
2. **Scheduled Valenport Galleons & Coastal Ferries:** Real-time ships sail between **Valenport**, island outposts, and frost-harbors on live schedules of **roughly 12–18 minutes** ([Chapter 03 §1.2](./03_world_gazetteer_and_dungeons.md)). Passengers fish off the stern, trade stories, and occasionally repel **Abyssal Sea Serpents** or boarding raiders mid-voyage.
   - *Modern QoL — Harbor Schedules & Catch-Up Skiff:* Dockside bell-boards show exact countdowns, and a paid **Harbor Skiff** lets latecomers catch a departing galleon for up to 60 seconds—so a missed boat never costs a long wait without sacrificing physical voyages.
3. **Wizard Way-Spires & Druid Star-Circles:** **Wizards** (via ancient arcane Way-Spires) and **Druids** (via wilderness Star-Circles) teleport themselves and full **1–4 player parties** across Solvane after physically attuning each node. A party without a Wizard or Druid can hire NPC **Way-Spire Keepers** or buy single-use *Spire-Stones*, at a price and only with good faction standing.
4. **Bind Points (Soul-Anchors):** Pure casters (**Cleric, Druid, Shaman, Wizard, Magician, Enchanter, Necromancer**) may bind in safe wilderness clearings; melee and hybrids bind at towns, inns, and frontier shrines.

---

## 4.10 Death, Stakes & Corpse Recovery

Death triggers real adrenaline—making every clutch heal, Monk Feign-Death, and desperate sprint for the exit unforgettable—**with zero permanent item deletion, zero mandatory group-rescue blockers for solo players, and zero 2 AM soft-locks**.

### The Soul-Tether & Echo-Gravestone System
- **On Death:**
  1. Your fallen body remains in-world as a **Soul-Bound Corpse / Gravestone Marker** (with a pale-blue spirit wisp visible to you and your party; Crows circle overhead outdoors).
  2. You may wait at your body for up to 5 minutes (for a resurrection or a Rogue's drag) or release at once; solo players get the release prompt immediately. On release you awaken at your **Bind Point** wearing **all equipped gear**—**no naked corpse-run punishment and zero permanent gear loss**.
  3. Your spirit is **Tether-Fractured**: equipped stats suffer a **-20% Echo Penalty**, you accrue a recoverable **Ashen XP Debt** (absorbed gradually from future kills—you can **never de-level**), and unbanked loose coin stays on your corpse.
- **Four Paths to Recovery (Solo-Clean First, Co-Op Rewarded):**
  1. **Solo & Party Corpse Walk-Back (Primary Path):** Because you keep all equipped gear, a solo adventurer can cleanly fight, sneak, or kite back to touch their Echo-Gravestone—clearing the -20% Echo Penalty, reclaiming loose coin, and erasing **50% of Ashen XP Debt** without ever needing another player's rescue.
  2. **Sanctuary Reclamation (Solo Safety Net):** If your Echo-Gravestone rests deep inside a lethal boss hall, you can immediately recall your tether for a temple tithe to a **Grave-Keeper** in Valenport or Cinderwick (or automatically after a long rest at an inn)—clearing the Echo Penalty and recovering your coin cleanly while keeping Ashen XP Debt.
  3. **Cleric / Paladin Resurrection (Helpful Co-Op Boost):** In 2–4 player parties or friendly overland rescues, Resurrection restores you directly at your dungeon corpse with zero Echo Penalty and recovers **85–96% of Ashen XP Debt** (Paladin *Oath of Revival* `85%`, Cleric *Reviviscence* `96%`, Chapter 06)—keeping Clerics and Paladins beloved co-op saviors rather than solo gates.
  4. **Necromancer `Summon Remains` (Co-Op & Solo Convenience):** Spends a Coffin-Shard to pull your own or a 1–4 player party's gravestones from anywhere in the same dungeon (or within 1 km in the open) to the Necromancer's feet, safely out of a dangerous boss lair (**Sky-Roost of Vaelryx**, **Vault of the Pale Conclave**) for immediate recovery and Resurrection.

---

> **Data (0.009):** `data/death.json` owns the numbers (Ashen XP Debt 10% of a level per death, capped at one level, half of each XP gain pays it off; one gravestone per character, a second death merges the first into it; a resurrection on a gravestone works any time and brings a released player back to it). See `systems/WORLD.md`.

---

## 4.11 Economy, Tradeskills & Gathering

Trade in Solvane is **physical, regional, and artisan-driven**—what a market sells depends on where it stands—and **never bottlenecked by static boss-camping drop tables**.

### Merchants, Quartermasters & Procedural Loot Synergy
- **Valenport Grand Wharf Market** (maritime luxury, armor, exotic mounts, biome-biased **Loom-Forged procedural gear** & reforging essences) and **Cinderwick Brass-Market** (tinkered gadgets, alchemy tonics, ore, spell inks) are Solvane's great trading hubs. Their NPC merchants restock by region every Solvanic day (72 real minutes; no seasons in v1), so what you can buy depends on where you stand. Prices, coin and inventory: `data/economy.json`, `systems/WORLD.md`.
- **No player-to-player market:** Solvane is not an MMO, so there are no player stalls or auction houses. In co-op, party members trade and share drops directly.
- **Loom-Forged Procedural Loot, Salvage & Reforging (`Chapter 06`):** Every piece of equipment found across Solvane is generated by the **Loom-Forged Procedural Loot Engine** ([Chapter 06: Classes, Abilities & Procedural Loot](./06_classes_abilities_and_procedural_loot.md)) across 5 rarity tiers (*Common → Mythic/Star-Forged*) with biome- and faction-biased affixes and procedural aspects. Excess drops **salvage directly into regional essences, aspect shards, and temper-metals** that plug into every tradeskill below—allowing artisans to craft targeted bases, lock desirable affixes, and reforge procedural aspects rather than endlessly camping a single static boss spawn.

### Core Tradeskills & World Synergies

> **Data (0.024):** `data/crafting.json` owns the tradeskills (CRF-01..05): Smithing, Alchemy, Poisoncraft, Tinkering, Scribing, Fletching, Tailoring (with leather and tack), Jewelcrafting, Cooking, and the gathering skills Mining, Herbalism, Skinning, Woodcraft and Fishing. Alchemy is open to everyone (Shamans start with it); Poisoncraft is Rogue-only (02's *Make Poison*); Tinkering needs a Goblin or Cinderwick sponsorship. Master rank (226–300) in at most two crafts at once.

| Tradeskill | Signature Crafts & Endgame Relevance | Racial & Regional Synergy |
|---|---|---|
| **Smithing & Metallurgy** | Masterwork plate/mail bases for procedural reforging, Dwarven deep-iron alloys, **Silvered Anti-Undead/Wraith blades**, heavy Horse barding, Epic Relic components. | **Dwarf** (*Bel-Khaz* deep-iron), **Drakeborn** (scale-forged fire-tempering), **Giantkin** (rune-etched heavy arms). |
| **Alchemy & Plague-Tonics** | **Silver-Moss Anti-Blight Draughts**, Infravision/Ultravision elixirs, mana/stamina brews, resist flasks (vital for solo +3–6 level apex clears), Rogue venoms. | **Order of the Silver Beak** (Valenport & Cinderwick), **Shaman** innate mastery, **Sylvan** botanical lore. |
| **Tinkering & Clockwork** | Belt-clipped **Oil Lanterns**, **Clockwork Rebreathers** (Star-Ash immunity), collapsible Camp-Stoves, Spyglasses, Mechanical Decoys, **Clockwork Strider** mount parts. | **Goblin** signature craft headquartered in **Cinderwick** (learnable by all races via Goblin Guild sponsorship). |
| **Spell Research & Scribe-Craft** | Rare level 30–60 grimoires, planar resist scrolls, procedural aspect-imprint runes, and Star-Ash inked spell upgrades unavailable from standard vendors. | **Wizard, Magician, Enchanter, Necromancer**; **Elf** & **Umbral** scriptoria; requires dungeon parchment & Star-Ash motes. |
| **Fletching & Bowcraft** | Heartwood longbows, composite recurves, **Griffin-Fletched** long-range arrows, **Silver-Tipped**, **Blunt-Head**, and **Barbed Snare** arrows. | **Elf** & **Sylvan** woodcraft; **Ranger** economic pillar. |
| **Tailoring, Leatherworking & Tack-Craft** | Deep backpacks, ranger leathers, `costume.ts` capes/masks, reforging-ready cloth/hide linings, and custom **Mount Tack** (`saddlecloth`, reinforced saddles, saddlebags, Exotic Mount harnesses). | **Halfling** & **Human** guilds; fueled by pelts/scales from Solvane's wildlife (Wolf, Bear, Mammoth, Basilisk, Wyvern, Crocodile). |
| **Gathering & Fieldcraft** | **Mining** (mountain veins & Bel-Khaz), **Herbalism** (Sylvan woods & Root-Maw), **Skinning**, **Woodcraft**, **Fishing** (Valenport coasts & galleon decks). | Connects solo/duo wilderness exploration directly into Cinderwick and Valenport trade. |

---

## 4.12 Soulbound Epic Relics & Planar Attunement

### Soulbound Class Epic Relics (Levels 45–60)
Every one of Solvane's **14 Classes** can embark on an unforgettable, multi-zone **Epic Questline**—intertwining faction diplomacy, tradeskill collaboration, hidden named encounters, signature dungeons, and a climactic **small-group (2–4) or solo-mastery (+3–6 levels) trial**. Its prize is a **Soulbound Epic Relic**: immediately recognizable by its bespoke silhouette and shader aura, carrying an iconic class-defining effect. Within the **Loom-Forged Procedural Loot Engine** ([Chapter 06](./06_classes_abilities_and_procedural_loot.md)), each Relic operates as a **Seeded Epic Archetype**—locking its signature silhouette and class-defining aspect while letting players tune secondary procedural affixes via endgame salvage and reforging so every hero's relic fits their exact solo or small-group build.

> **Data (0.024):** Where this table and 06 §3.7 differ in a number (Bard lute +40% here, +35% there; Wizard surge), 06 wins (NAM-04): it owns relics. Each class line has steps in `data/quests.json` relics.lines.

| Class | Soulbound Epic Relic | Visual Silhouette & Signature Effect |
|---|---|---|
| **Warrior** | ***Twin Blades of the Mountain-Heart*** | Paired granite-and-glacier longswords that fuse into a rune-etched greatsword; toggles massive threat-burst or apex mitigation stance. |
| **Paladin** | ***Dawnbreaker, Greatblade of the Unshattered*** | Flaming golden-white claymore trailing sun-motes; unleashes an AoE *Undead Bane* pulse and party Fear-purge. |
| **Shadowknight** | ***Mourning-Fang, Greatsword of Duskhollow*** | Obsidian-and-green-flame runeblade whispering with bound souls; drains enemy life to heal the Shadowknight and their 1–4 player party. |
| **Cleric** | ***Censer of the Unbroken Dawn*** | Swinging gold-and-alabaster relic censer shedding warm sanctuary light; **zero-mana, instant-cast 96% Resurrection** on a short cooldown. |
| **Druid** | ***Heartbranch of the First Canopy*** | Living seasonal-leaf crooked staff blooming in real time; calls a localized *Sun-Break* clearing Star-Ash Squalls and flooding allies with regen. |
| **Shaman** | ***Totem-Spear of the Spirit-Tusk*** | Carved mammoth-ivory spear wrapped in glowing amber spirit-beads; applies an unresistable AoE *Ancestral Slow* & blight/poison purge. |
| **Ranger** | ***Wind-String & Briar-Fang*** | Paired Sylvan heartwood longbow and living-thorn shortblade; arrows leave luminous wind-trails boosting party attack speed. |
| **Rogue** | ***Vein-Slicer of the Deep Umbral*** | Violet-veined crystalline dirk leaking shadow-mist; triggers a combat-resetting *Shadow-Step Backstab* with guaranteed lethal venom proc. |
| **Monk** | ***Wraps of the Still Tempest*** | Celestial silk hand-wraps crackling with blue-white kinetic lightning; grants hyper-haste flurry and an AoE shockwave interrupt. |
| **Bard** | ***Lute of the Singing Crown*** | Moon-silver lute whose chords project visible golden harmonic rings; amplifies all active songs by +35% and stacks an extra simultaneous melody. |
| **Wizard** | ***Spire-Rod of the Astral Fracture*** | Floating crystal shard orbiting a blackened iron staff; stores a free zero-threat *Cataclysmic Mana-Burst* and opens portable Way-Spire rifts. |
| **Magician** | ***Orb of the Four-Fold Crucible*** | Orbiting tetrahedron of flame, stone, frost, and gale; summons an **Elder Prismatic Elemental** uniting tanking, nuking, and party auras. |
| **Enchanter** | ***Scepter of the Mirror-Mind*** | Iridescent serpent-entwined glass staff bending light around the wielder; triggers an instant *Echo-Clarity* wave and stabilizes Charmed pets. |
| **Necromancer** | ***Scythe of the Pale Rib*** | Curved lich-bone scythe cradling a captive violet phylactery flame (`lich` heart VFX); raises slain foes as temporary skeletal thralls and halves `Summon Remains` cooldown. |

### Planar Attunement & The Outer Veils (Personal & Party Veil-Seals)
Beyond Solvane's mortal summits lie the shattered realms of the **Outer Veil**—elemental crucibles, astral shadow-spires, and the broken origin of the **Pale Crown**. In v1.0, Outer Veil expeditions are tuned for **2–4 player small groups** at-level or **solo-mastery heroes returning +3–6 levels higher** with Mythic/Star-Forged procedural gear and resist preparations *(at the level-60 cap, solo heroes close the gap with Heroic Over-Power gear, Chapter 06 §1.1)*.

> **Data (0.024):** `data/endgame.json`: the four seals forge the personal Loom-Key; any one sealed member anchors Tethered Companions, who get full loot, quest credit and seal progress (END-01, END-04). Relic questline steps per class are in `data/quests.json` relics.lines (QST-03).

- **Earned Progression via Sovereign Veil-Seals:** Rather than sterile gear-score gates, adventurers attune to the Outer Veil through cohesive narrative trials across Solvane's peak dungeons and lairs—forging **Four Sovereign Veil-Seals** from **The Sunken Forge of Bel-Khaz**, **Ziggurat of the Shattered Fang**, **Vault of the Pale Conclave**, and either **Hall of the Frost-Thane** or **Sky-Roost of Vaelryx**. Every trial is completable either in a 2–4 player party at-level or solo by out-leveling and preparing properly.
- **Personal & Party Veil-Seals (Zero Roster Friction):** Each adventurer unlocks their own permanent **Personal Veil-Seal** at their own pace—solo or with friends. Whenever delving as a 2–4 player party, **any single sealed party member** can anchor an Attunement Portal to bring unsealed companions inside as *Tethered Companions* (granting full boss participation, Loom-Forged procedural loot rolls, and quest credit toward forging their own Personal Veil-Seal)—preserving the prestige of attunement without ever locking friends out of an evening's adventure.
