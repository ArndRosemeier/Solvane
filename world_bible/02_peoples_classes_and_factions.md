# Chapter 2: Peoples, Classes, and Factions of Solvane

> *"Steel breaks, spells fade, and kings turn to dust—yet a dwarf remembers a debt for three centuries, an umbral remembers a slight for five, and a dragon remembers who slew its clutch until the glaciers melt."*
> — **Archivist Meren of Valenport**, *On the Bloodlines and Oaths of the Ten Peoples*

Solvane is not a world of interchangeable avatars walking through theme-park hubs. Who you are—your bloodline, your height and silhouette, the gods you kneel to, the guild that trained your hands, and the enemies your ancestors bled against—shapes how every gate guard looks at you, which alleys you can walk safely at night, and which companions you must trust with your life in the dark.

Every playable people described in this chapter builds upon the canonical anatomy, scale, procedural shader surfaces, and continuous mixed-heritage engine of `ArndRosemeier/Actors` as a **launchpad rather than a ceiling**—expanding freely into bespoke high-fantasy armor and robe silhouettes, specialized class summons and shapeshifts, iconic EverQuest-inspired solo-viable and small-group (1–4 player) synergy, a reactive faction web, and horizon hooks for future expansion cultures.

---

## 1. The Ten Peoples of Solvane

![The Ten Peoples of Solvane — Canonical Scale and Cultural Lineup](./art/08_ten_peoples_lineup.jpg)

### Quick Reference Roster

| # | People (`Actors` ID) | Alliance | Homeland & Capital | Adult Height | Scale / Head | Vision Tier | Favored Thrones |
|---|---|---|---|---|---|---|---|
| 1 | **Human** (`human`) | Bastion Accord | Veridia — **Valenport** & **Oakhaven** | `1.55–1.95 m` | `1.00` / `1.00` | Normal | Solarius, Aurelia, Mirelle *(all nine)* |
| 2 | **Elf** (`elf`) | Bastion Accord | Emerald Reach — **Sylvaris** | `1.70–2.00 m` | `1.02–1.08` / `0.98` | Low-Light (Star-Sight) | Solarius, Sylvara, Mirelle |
| 3 | **Dwarf** (`dwarf`) | Bastion Accord | Ironspine / Emerald Reach — **Khaz-Dûrn** | `1.25–1.45 m` | `0.80–0.86` / `1.08` | Infravision | Vaelor, Aurelia, Solarius |
| 4 | **Halfling** (`halfling`) | Bastion Accord / Verdant Bridge | Veridia — **Brambleford** | `0.95–1.15 m` | `0.64–0.70` / `1.08` | Low-Light (Hearth-Sight) | Aurelia, Mirelle, Sylvara |
| 5 | **Sylvan** (`sylvan`) | Verdant Compact | Emerald Reach Canopy — **Vael-Root** | `1.70–1.95 m` | `1.00–1.08` / `0.98` | Low-Light (Canopy-Sight) | Sylvara, Mirelle, Korrath |
| 6 | **Giantkin** (`giantkin`) | Verdant Compact / Independent | Frozen Crown South Rim — **Kraghold** | `2.60–3.20 m` | `1.45–1.70` / `0.90` | Infravision | Korrath, Vaelor, Malakor |
| 7 | **Orc** (`orc`) | Iron Horde | Veridia, The Red Crags — **Grom-Vash** | `1.80–2.10 m` | `1.05–1.12` / `1.00` | Infravision | Korrath, Malakor |
| 8 | **Goblin** (`goblin`) | Free Cartels | Ashen Archipelago Outer Isle — **Cinderwick** | `0.85–1.05 m` | `0.56–0.64` / `1.10` | Infravision | Mirelle, Nyssara, Malakor |
| 9 | **Drakeborn** (`drakeborn`) | Ashen Dominion | Ashen Archipelago — **Solkara** | `1.80–2.05 m` | `1.04–1.12` / `1.00` | Infravision (Thermal Slit) | Malakor, Solarius, Vaelor |
| 10 | **Umbral** (`umbral`) | Shadow Pact | Under-Roots beneath Emerald Reach — **Nyx-Vael** | `1.65–1.90 m` | `0.98–1.04` / `1.00` | Ultravision | Nyssara, Morvath, Malakor |

> **Canonical Proportions & Rendering Notes (`ArndRosemeier/Actors`)**
> - **Adult Proportions Rule**: All ten peoples use adult skeletal anatomy (`ADULT_MIN_AGE = 18`). Small peoples (`dwarf`, `halfling`, `goblin`) strictly cap head scale at `MAX_HEAD_SCALE = 1.10` so they read visually as compact, seasoned adults rather than children.
> - **Sex Dimorphism**: Across all ten races, female characters roll roughly `7%` shorter on average within each race's canonical `heightM` band while retaining full race-specific silhouettes and armor rigs.
> - **Seamless 3D Procedural Skins**: Bark grooves, Voronoi scales, glowing subdermal veins, mineral crystals, freckles, and warpaint are evaluated in 3D bind-pose space—eliminating UV seams across shoulders, necks, and limb joints even in close-up next-gen camera views.

---

### 1. Human (`human`)
> *"Adaptable and ambitious, humans settle every climate and trade with every people. What they lack in innate gifts they make up for with sheer versatility."*

- **Plural**: Humans · **Alliance**: Bastion Accord · **Homeland**: Veridia (**Valenport** & **Oakhaven**) · **Lifespan**: 70–95 years
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `1.55–1.95 m` (`scale: 1.00`, `headScale: 1.00`), spanning slender coastal couriers to broad-shouldered highland smiths.
  - **Skin, Hair & Eyes**: Full realistic spectrum from pale ivory to deep umber (`#f2ccb2` to `#422b1f`) rendered with fine pore detail, subsurface scattering, and optional freckle clusters. Hair spans pitch black, browns, blondes, platinum, and copper-auburn, greying naturally with age (`greying: 1.0`). Rounded ears; round-pupiled eyes in brown, hazel, green, blue, grey, and amber with no innate eye glow.
  - **Grooming & Marks**: Unmatched stylistic diversity—every haircut and male beard style (55% male bearded, from stubble to braided and forked beards; 0% female). Around 25% bear weathered scars, trade-guild tattoos, or regional warpaint.
- **Cultural Ethos**: Humans are the restless mortar of Solvane. Short-lived compared to Elves, Dwarves, and Drakeborn, they treat decades as precious currency—building sea-walls, chartering merchant leagues, drafting legal codes, and occasionally dabbling in forbidden shadow-lore in cellars beneath their own cathedrals. Their civic pride splits between **Valenport's** maritime ambition and **Oakhaven's** quiet agrarian stewardship.
- **Architecture & Capitals**:
  - **Valenport** rises in terraced limestone and salt-bleached timber above the Sapphire Bay—crowned by the sunlit Bastion Spire, ringed by bustling dry-docks, guild-halls, and a sprawling Undercroft cistern system where beggars, smugglers, and quiet Morvath cultists avoid the City Watch.
  - **Oakhaven** sits inland amid Veridia's golden meadows and ancient border-oaks: half-timbered granaries, stone watch-motes, hearth-shrines to Aurelia, and ranger lodges guarding the eastern frontier against the Bloodsteppe.
- **Starting Vision & Racial Perks**:
  - **Normal Vision**: Requires torches, lanterns, or light spells in deep caves and moonless nights—making light sources a genuine gameplay concern at low levels.
  - **Versatile Mettle** *(Passive)*: `+0.02` to every skill the class has (weapons, Spellcraft, utilities): a little better at everything their calling teaches.
  - **Trade-Tongue** *(Passive)*: `+50` baseline starting diplomacy bonus with neutral merchant guilds and `+5%` favorable vendor pricing.
  - **Rallying Breath** *(Active, 10m CD)*: Brief surge of stamina and willpower, restoring a small pool of endurance/mana in desperate pulls.
- **Naming Conventions**:
  - *Given Names*: Aldric, Rowan, Corvus, Bram, Cedric (m); Mara, Evelyn, Tessa, Lyra, Isolde (f); Wren, Arden (n).
  - *Surnames*: Trade, coastal, or terrain rooted—*Saltwind, Ashbrook, Ironhand, Thorne, Haverford, Valen*.
- **Favored Deities**: **Solarius** (Valenport knights & magistrates), **Aurelia** (Oakhaven hearths & clerics), **Mirelle** (sailors & wayfarers), **Vaelor** (guild-artisans)—though ambitious humans privately worship every one of the Nine Thrones, including **Morvath** in the Undercroft.

> **Data (0.024):** Renamed from *Second Wind* (the Warrior's Lv 20 ability keeps that name) and Umbral *Shadow-Step* became *Shade-Fade* (the Rogue keeps *Shadow-Step Pivot*), NAM-02. Every racial perk has numbers in `data/races.json`.

---

### 2. Elf (`elf`)
> *"Long-lived and graceful, elves remember the world before the cities. Keen senses and an old bond with the weave of magic make them peerless archers and enchanters."*

- **Plural**: Elves · **Alliance**: Bastion Accord · **Homeland**: Emerald Reach (**Sylvaris**) · **Lifespan**: 350–500 years
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `1.70–2.00 m` (`scale: 1.02–1.08`, `headScale: 0.98`). Tall, lithe, long-limbed, with elongated slender necks (`len 1.12, girth 0.92`), oval faces, high cheekbones, refined narrow jaws, and slightly larger upturned eyes.
  - **Ears**: Iconic long, sweeping **up-and-back pointed ears** (`earTip: 1.0`, `earSideways: 0.15`, `earPoint: 1.0`).
  - **Skin, Hair & Eyes**: Fair ivory, warm alabaster, pale moon-silver (`#d6dbeb`), olive, and sun-kissed bronze, with lighter accent highlights and delicate face tattoos (15% mark chance). Hair runs platinum, silver, spun gold, jet black, copper-auburn, and moonlit pale blue-silver—**greying almost imperceptibly (`greying: 0.15`)** over centuries. Nearly beardless (5% male, 0% female) with long, braided, or topknot styles. Round-pupiled sapphire, emerald, gold, violet, or silver-grey eyes carry a **faint innate arcane shimmer (`eyeGlow: 0–0.15`)**.
- **Cultural Ethos**: Elves view history as a single long tapestry they are still weaving. They prize poise, acoustic harmony, calligraphy, archery, and disciplined manipulation of the magical Weave. Though staunch founders of the Bastion Accord, elder Sylvaris houses retain a cool aristocratic distance from shorter-lived peoples—especially Humans who hurry and Dwarves who carve living stone without asking.
- **Architecture & Capital — Sylvaris**: Built where the Emerald Reach's ancient silver-barked canopy meets terraced white-marble cliffs. Sylvaris is a city of cantilevered alabaster bridges, spiral glass observatories, open-air amphitheaters, and moonlit reflecting pools tuned to amplify enchanter cantrips.
- **Starting Vision & Racial Perks**:
  - **Low-Light Vision (Star-Sight)**: Crisp moonlight and starlight clarity outdoors and in dim ruins; dark dungeons still demand light or Infravision.
  - **Weave-Attuned** *(Passive)*: `+5%` natural spell resistance against arcane and charm effects, and slightly faster out-of-combat mana meditation.
  - **Sylvaris Step** *(Active, 3m CD)*: Momentary grace that suppresses movement sound and softens fall damage from bridges and forest ledges.
  - **Keen Eye** *(Passive)*: Extended sight-detection radius against stealthing foes and slightly tighter archery dispersion.
- **Naming Conventions**:
  - *Given Names*: Caelen, Thalion, Aelindor, Faelar, Orion (m); Selene, Vaelia, Elowen, Liriel, Seren (f); Aeren, Lyr (n).
  - *House / Lineage Names*: Compound celestial or botanical epithets—*Starweaver, Moonspire, Dawnleaf, Silverglen, Quicksilver*.
- **Favored Deities**: **Solarius** (High-Spire Paladins & Clerics), **Sylvara** (Border-Archers & Druids), **Mirelle** (Star-Mages & Bards).

---

### 3. Dwarf (`dwarf`)
> *"Stout delvers of stone and metal. Dwarven clans measure wealth in craft and grudges alike; their smiths are legend and their stubbornness more so."*

- **Plural**: Dwarves · **Alliance**: Bastion Accord · **Homeland**: Ironspine / Emerald Reach (**Khaz-Dûrn**) · **Lifespan**: 220–320 years
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `1.25–1.45 m` (`scale: 0.80–0.86`, `headScale: 1.08`). Short, compact, heavy-boned, and densely muscled—short thick legs (`len 0.80, girth 1.14`), barrel chests, broad clavicles (`len 1.10`), square craniums, heavy jaws, broad prominent noses, and large forge-hardened hands (`len 1.05, girth 1.12`). Rounded ears.
  - **Skin, Hair & Eyes**: Ruddy fair, weathered peach, warm tan, bronze, and deep forge-umber, with frequent freckles. Hair in rich auburn-red, copper, dark brown, golden-brown, and charcoal black, greying cleanly with age (`greying: 1.0`). **Beards are a cultural cornerstone—97% of males and 12% of females wear beards**, heavily favoring long, braided, full, and forked styles paired with bushy or thick brows. Warm brown, steel-grey, blue, or forest-green eyes with no glow. Around 35% bear forge burns, battle scars, or clan face markings.
- **Cultural Ethos**: A dwarf's word is struck like hot steel—hard to shape, impossible to bend once cooled. Khaz-Dûrn society revolves around hereditary Guild-Clans (*Anvil, Deep-Vein, Ale-Barrel, Runestone*) and the **Ledger of Debts**, recording both favors owed and blood-grudges passed down for generations. Dwarves drink hard, sing bass harmonies that rattle stone mugs, and respect anyone who stands their ground in a shield wall.
- **Architecture & Capital — Khaz-Dûrn**: Hewn into the Ironspine foothills bordering the Emerald Reach. Colossal basalt gates lead into tiered subterranean halls lit by channeled magma-flues, bronze reflector mirrors, and glowing hearth-braziers—complete with terraced forge-foundries, waterwheel bellows, and vast barrel-vaulted taverns.
- **Starting Vision & Racial Perks**:
  - **Infravision**: Reads thermal gradients clearly in unlit caverns and midnight delves.
  - **Stone-Sense** *(Passive)*: Instinctive bearing underground (built-in subterranean compass clarity and elevated trap/seam awareness).
  - **Forge-Tempered** *(Passive)*: Innate resistance to poison, fire-scorch, and knockback/push effects; reduced encumbrance penalty when wearing heavy plate.
  - **Stout Resolve** *(Active, 5m CD)*: Shrugs off minor stagger/stun effects and bolsters physical poise for 6 seconds.
- **Naming Conventions**:
  - *Given Names*: Thorin, Brakka, Dain, Korin, Torvald, Murdin (m); Helga, Brena, Astrid, Dagna, Signy (f).
  - *Clan Names*: Material or deed-forged—*Ironvein, Stonehelm, Copperbeard, Deepdelver, Hammerfall, Coldanvil*.
- **Favored Deities**: **Vaelor** (patron of Khaz-Dûrn's Great Anvil), **Aurelia** (hearth-clerics & brewers), **Solarius** (oath-bound Paladins).

---

### 4. Halfling (`halfling`)
> *"Small, cheerful and far braver than they look. Halflings love good food and quiet hills, yet their luck and nimble fingers take them into every adventure."*

- **Plural**: Halflings · **Alliance**: Bastion Accord / Verdant Bridge · **Homeland**: Veridia (**Brambleford**) · **Lifespan**: 90–125 years
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `0.95–1.15 m` (`scale: 0.64–0.70`, `headScale: 1.08`). Small, sturdy, slightly plump, with round heads, full rosy cheeks, bright larger eyes, upturned button noses, nimble small hands, and **distinctively large, broad feet (`len 1.25, girth 1.15`)** built for silent travel across turf and bramble.
  - **Ears**: Mildly pointed, upright ears (`earTip: 0.4`, `earSideways: 0.1`).
  - **Skin, Hair & Eyes**: Warm fair to russet and sun-tanned tones with frequent freckles (`freckles` rate very high). Curly or tousled chestnut, sandy-brown, copper-red, and honey-blonde hair that greys with age. Clean-shaven or sporting jaunty **mutton chops** (15% male beard rate). Full warm human eye palette; low scarring (10% marks).
- **Cultural Ethos**: Halflings are the diplomatic hinge between the Bastion Accord's stone cities and the Verdant Compact's wild forests. Outsiders mistake their six daily meals, pipe-weed harvests, and tavern riddles for softness—until a Brambleford Sheriff steps into a troll's path with a short-spear and a grin, or a Halfling courier slips past three Orc war-camps without snapping a twig.
- **Architecture & Capital — Brambleford**: Nestled along a slow, willow-hung river bend in central Veridia. Earth-sheltered round-door hillside burrows with glazed terracotta chimneys sit alongside timber river-mills, hanging herb gardens, stone footbridges, and the sprawling open-air Harvest Market where Humans, Elves, and Sylvans trade without drawing steel.
- **Starting Vision & Racial Perks**:
  - **Low-Light Vision (Hearth-Sight)**: Sharp twilight and lantern-lit vision suited to moonlit orchards and shadowy alleys.
  - **Hearth-Stealth** *(Active, 1m CD)*: Natural ability to duck behind low cover and **Hide** (out of combat) even for non-Rogue classes; bonus stealth margin for Rogues and Rangers.
  - **Nimble Luck** *(Passive)*: Small passive bonus to dodge, trap-evasion, and critical-fail avoidance while crafting or picking locks.
  - **Sure-Footed** *(Passive)*: Barefoot/oversized-foot stability reduces snare severity slightly and improves footing on mud, slopes, and roots.
- **Naming Conventions**:
  - *Given Names*: Milo, Pippin, Tobias, Barnaby, Fenn (m); Rosie, Clover, Maisie, Briony, Nelly (f); Pip, Briar (n).
  - *Family Names*: Hearth, field, and stream inspired—*Thistleburr, Goodbarrel, Bramblefoot, Applebough, Quickbrook, Mossbank*.
- **Favored Deities**: **Aurelia** (hearth, harvest, and healing), **Mirelle** (luck, river-roads, and wanderers), **Sylvara** (Brambleford's druidic orchard-keepers).

---

### 5. Sylvan (`sylvan`)
> *"Folk of the old forests, sylvans have bark-patterned skin and hair of living leaves that turns with their seasons. They speak with trees and heal with sap and song."*

- **Plural**: Sylvans · **Alliance**: Verdant Compact · **Homeland**: Emerald Reach Canopy (**Vael-Root**) · **Lifespan**: 400–650 years (rooted elders may slumber for millennia)
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `1.70–1.95 m` (`scale: 1.00–1.08`, `headScale: 0.98`). Tall, lithe, plant-graceful, with elongated necks, long slender limbs, **branch-like long fingers (`len 1.12`)**, sculpted high cheekbones, and leaf-shaped pointed ears (`earTip: 0.6`, `earSideways: 0.3`).
  - **Bark Shader Skin**: Deeply textured **`bark` pattern (vertical ridged bark furrows, natural wood knots, matte roughness, and living green moss nestled in the grooves)** in oak-brown, pale birch, moss-green, cedar-redwood, lichen-grey, and heartwood-tan—occasionally accented with sap veins. Sylvans never bear human-style scars or warpaint (`markChance: 0`).
  - **Living-Leaf Hair & Luminous Eyes**: Crowns of **procedural living leaves (`leaves`)** sweeping back from the scalp in seasonal hues—summer forest green, pine olive, autumn burnt orange, deep crimson, golden yellow, or spring blossom pink—which **never grey with age (`greying: 0`)** and subtly shift with age, mood, or ritual season. Male sylvans may grow mossy/foliage beards (25%). Golden-amber, leaf-green, or sunlit-gold eyes shine with a **luminous sap-fey glow (`eyeGlow: 0.10–0.45`)**.
- **Cultural Ethos**: Sylvans remember when Solvane was a single unbroken greenwood. They measure time in canopy cycles—Budding, High-Leaf, Ember-Fall, and Deep-Slumber—and distrust smelters, clear-cutting, and necromantic rot above all else. Yet they are not passive mystics: their songs knit shattered bone, their ironbark monks shatter steel blades bare-handed, and their canopy wardens ambush trespassers from thirty meters overhead.
- **Architecture & Capital — Vael-Root**: A breathtaking vertical metropolis woven into three colossal, kilometer-wide World-Boughs in the Emerald Reach Canopy. Spiral root-stairs, tensioned vine-bridges, hollow living-heartwood sanctuaries, and sunlit moss terraces glow at night with hanging amber sap-lanterns. No axe or iron saw is permitted within the boughs.
- **Starting Vision & Racial Perks**:
  - **Low-Light Vision (Canopy-Sight)**: Sees cleanly through dense forest twilight and dappled shadow.
  - **Forest-Meld** *(Active, 2m CD)*: While standing still outdoors or near natural foliage, blends bark and leaf into surrounding flora, dropping non-combat aggro radius dramatically.
  - **Seasonal Sap-Mend** *(Active, 8m CD)*: Channels living sap through veins for a gentle health-over-time regeneration and minor disease/rot cleanse.
  - **Root-Stride** *(Passive)*: Unhindered movement through brush, briars, and natural root terrain; slight vulnerability to raw fire (`-5%` fire resist) offset by `+10%` poison/disease resist.
- **Naming Conventions**:
  - *Given Names*: Oaken, Briar, Sylas, Celyn, Thorne, Alder (m); Fern, Rowena, Yewra, Meadow, Liana, Willow (f); Ash, Birch, Moss (n).
  - *Season / Bough Epithets*: *of the Red Leaf, Spring-Song, Deep-Root, Birch-Mantle, Sun-Canopy*.
- **Favored Deities**: **Sylvara** (Supreme Mother of the Boughs), **Mirelle** (rain-cycles & wind-song), **Korrath** (wild predators & storm-growth).

---

### 6. Giantkin (`giantkin`)
> *"Towering folk with giant blood, slow to anger and terrible when roused. Their skin often bears the hue of the mountains they came from."*

- **Plural**: Giantkin · **Alliance**: Verdant Compact / Independent · **Homeland**: Frozen Crown South Rim (**Kraghold**) · **Lifespan**: 180–260 years
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `2.60–3.20 m` (`scale: 1.45–1.70`, `headScale: 0.90`). The tallest playable people in Solvane—monumentally broad, thick-necked, and heavily muscled, with **massive hands (`len 1.12, girth 1.12`)**, heavy square jaws, prominent brow ridges, broad noses, and a proportionally compact cranium that emphasizes titanic stature. Standard rounded ears.
  - **Mountain-Mineral Skin & Crystals**: Granite-grey, glacial slate-blue, highland bronze, snow-frost pale, dark basalt, weathered tan, and deep clay. Many display **faceted glossy mineral crystal patches (`crystals`)** emerging subtly along shoulders, forearms, or temples with faint crystalline glint, or bold tribal tattoos/scars (40% mark chance).
  - **Hair, Beards & Eyes**: Snow-white, stone-grey, rust-red, black, frost-blue, or copper hair worn wild, braided, or long; **80% of males wear heavy long, braided, or forked beards** under thick bushy brows. Glacial sky-blue, storm-grey, amber, or dark brown eyes with optional **faint frost/stone glow (`eyeGlow: 0–0.30`)**.
- **Cultural Ethos**: Giantkin are descendants of the elder mountain-titans who chose hearth and covenant over endless glacial war. Deliberate in speech, fiercely hospitable inside their great halls, and terrifying once provoked, they respect strength paired with restraint. Southern **Kraghold** maintains a wary alliance with the Verdant Compact and guards the mountain passes against the bitter **Kraghold Exiles** deeper on the Frozen Crown.
- **Architecture & Capital — Kraghold**: Carved directly into the wind-scoured southern basalt rim of the Frozen Crown. Cyclopean dry-stone ramparts sized for three-meter frames, mammoth-bone longhouses, roaring geothermal fire-pits, and towering rune-carved monoliths overlook the cloud-sea below. Every doorway in Kraghold dwarfs human-built architecture—and conversely, Giantkin must duck through tavern doors in Valenport or Brambleford!
- **Starting Vision & Racial Perks**:
  - **Infravision**: Cuts through blizzard whiteouts and dark glacial chasms.
  - **Avalanche Slam** *(Active, 30s CD)*: Heavy shoulder-charge or bare-palm slam that interrupts spellcasting and inflicts a brief micro-stun—even for classes without Bash.
  - **Titan Reach & Heft** *(Passive)*: Slightly longer melee reach, high frontal stun/knockback resistance (cannot be stunned from the front while upright), and a heavy frame.
  - **Mountain-Hide** *(Passive)*: `+10%` natural cold resistance and slightly higher base Stamina/HP scaling. *(Trade-off: Large collision profile requires crouching/ducking or Shrink spells in cramped underground tunnels!)*
- **Naming Conventions**:
  - *Given Names*: Brokk, Halvard, Torgrim, Skarn, Ulfgar, Orin (m); Freya, Astrid, Brynhild, Skadi, Runa (f); Crag, Rime (n).
  - *Peak / Stone Titles*: *Granite-Hand, Frost-Brow, Rim-Walker, Mammoth-Bane, Basalt-Heart, Cloud-Breaker*.
- **Favored Deities**: **Korrath** (Storms, Hunt & Strength), **Vaelor** (Stone-Carving & Oaths), and—among bitter Exiles—**Malakor** (Conquest).

---

### 7. Orc (`orc`)
> *"Fierce, proud and tribal, orcs value strength and honour above gold. Their war-chants carry for miles and their blood runs hot in battle."*

- **Plural**: Orcs · **Alliance**: Iron Horde · **Homeland**: Veridia, The Red Crags beyond the Eastern Bloodsteppe (**Grom-Vash**) · **Lifespan**: 60–80 years (few die in bed)
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `1.80–2.10 m` (`scale: 1.05–1.12`, `headScale: 1.00`). Tall, heavily muscled, V-shaped torsos, broad shoulders, short massive bull-necks (`len 0.85, girth 1.20`), heavy prognathous jaws, pronounced brow ridges, upturned flaring noses, and big heavy hands. Moderately pointed ears angled outward (`earTip: 0.35, earSideways: 0.40`).
  - **Signature Lower Tusks (`100%`)**: Every pureblood orc bears **twin upward-curving ivory lower tusks** rooted cleanly in the lower jaw, riding dynamically with battle-roars and speech.
  - **Skin, Hair, Warpaint & Eyes**: Unmistakably saturated **forest greens, moss greens, olives, deep pine, and ochre-olive**—never pale—frequently patterned with darker spots or ritual tattoos. Hair is jet black or dark brown (mohawks, topknots, braids, dreadlocks, shaved/bald); 35% male beards. **Highest mark rate of any people (`70%`)**: bold warpaint stripes, warpaint masks, tribal scars, and face tattoos. Blood-red, fierce amber, or burning yellow eyes show a **slight hot ember glow (`eyeGlow: 0–0.20`)**.
- **Cultural Ethos**: Orcs despise cowardice, usury, and hidden knives. In the Iron Horde, rank is proven in open duel, beast-hunt, or frontline charge; a defeated enemy who fought bravely is toasted around the bone-fire, while a merchant who lies about weights is dragged behind a war-boar. Their polyphonic **War-Chants**—sung in deep chest resonance across the steppe—both coordinate cavalry flanks and honor fallen clan-kin.
- **Architecture & Capital — Grom-Vash**: A sprawling fortified citadel of red sandstone, riveted iron palisades, mammoth-hide war-pavilions, and open-air dueling pits erected over the rusted basalt crags of the Eastern Bloodsteppe. Massive bronze war-drums ring its battlements, booming across the plains when a warband rides out.
- **Starting Vision & Racial Perks**:
  - **Infravision**: Sharp nocturnal predator vision across dark steppes and ruined forts.
  - **Blood-Chant** *(Active, 3m CD)*: Releases a guttural war-cry that boosts nearby party melee attack power slightly and builds immediate threat for frontline fighters.
  - **Tusk-Fury** *(Passive)*: Increased melee critical momentum when below 35% health ("hot blood in battle") and bonus natural Health Regeneration while resting.
  - **Iron-Steppe Endurance** *(Passive)*: Reduced stamina drain during sprints and prolonged combat.
- **Naming Conventions**:
  - *Given Names*: Grommash, Karg, Drok, Vashak, Thokk, Ruzgar (m); Shakra, Grisha, Vorra, Kaelga, Morka (f).
  - *Clan / Deed Names*: *Bloodtusk, Ironjaw, Redmane, Skullsplitter, Steppe-Howler, Ash-Breaker*.
- **Favored Deities**: **Korrath** (the Hunt, Blood-Honor, and Storms) and **Malakor** (Iron Conquest and War-Dominion).

---

### 8. Goblin (`goblin`)
> *"Wiry, clever and endlessly inventive, goblins scavenge, tinker and haggle. Big ears miss nothing; long noses smell every opportunity."*

- **Plural**: Goblins · **Alliance**: Free Cartels · **Homeland**: Ashen Archipelago Outer Isle (**Cinderwick**) · **Lifespan**: 45–65 years (shorter if testing unstable powder)
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `0.85–1.05 m` (`scale: 0.56–0.64`, `headScale: 1.10`). The smallest playable people—lean, wiry, scrappy, with **long nimble simian arms (`len 1.10`), grabby hands (`len 1.20`), and long agile fingers (`len 1.20`)** built for clockwork springs and lockpicks. Strongly inverted-triangular faces, pointed chins, wide thin-lipped grins, and **exaggerated long hooked noses** (`noseSize: 0.9, nose-point-down: 0.8`).
  - **Signature Bat-Like Ears**: **Huge, horizontally jutting pointed ears** (`earTip: 1.3`, `earSideways: 0.95`, `earSize: 0.9`) that twitch toward clinking coin or stealthing boots.
  - **Skin, Hair & Eyes**: Chartreuse-green, yellow-olive, greyish-sage, moss, and sallow ochre with frequent darker spots, stripes, or warpaint (40% marks). Hair is black, dark brown, rust-red, or off-white—males frequently bald, wild, or mohawked; rare scraggly goatees (10%). Bright **yellow, crimson-red, or fiery orange eyes** with **subtle-to-moderate glow (`eyeGlow: 0.05–0.35`)** and a **1-in-3 chance of vertical slit pupils**.
- **Cultural Ethos**: If it can be salvaged, auctioned, wired to a spring, or blown into smaller pieces for resale, a Cinderwick Cartel already holds a patent on it. Goblins have no patience for noble genealogy or ancient blood-feuds—coin is coin, whether minted in Valenport gold, Solkara obsidian-scrip, or Nyx-Vael shadow-silver. Their sheer utility as contraband brokers, engineers, and siege-sappers keeps every rival empire reluctantly doing business with them.
- **Architecture & Capital — Cinderwick**: A delirious vertical shantytown-meets-foundry bolted onto the volcanic sea-stacks of the Outer Isle in the Ashen Archipelago. Rope-pulley lifts, swaying driftwood piers, copper-pipe steam-stills, clockwork cranes, and neon-bright alchemical lantern markets crowd around the smoking **Grand Auction Pit**.
- **Starting Vision & Racial Perks**:
  - **Infravision**: Spots warm vents, hidden pockets, and cave ambushes in pitch darkness.
  - **Scavenge-Tinker** *(Passive)*: Exclusive access to basic Goblin Tinkering recipes (clockwork compasses, flash-spores, collapsible fishing kits, minor explosive lures) and `+5%` salvage yield from mechanical/construct loot.
  - **Sapper's Nose** *(Active, 2m CD)*: Sniffs out nearby hidden chests, harvestable ore/scrap nodes, and mechanical floor traps within a short radius.
  - **Quick-Haggle** *(Passive)*: Slightly better sell prices at neutral and Cartel vendors; faster crafting bench speed.
- **Naming Conventions**:
  - *Given Names*: Nix, Skrik, Zik, Vex, Grindle, Sprocket, Kriv (m); Jinx, Trixa, Razz, Pipka, Spark, Mizi (f).
  - *Cartel / Trade Surnames*: *Copperpinch, Cinderfuse, Geargrinder, Bilgewater, Ash-Haggler, Quickfuse*.
- **Favored Deities**: **Mirelle** (Luck, Sea-Routes & Windfalls), **Nyssara** (Secrets & Smuggling), **Malakor** (Explosive Ambition).

---

### 9. Drakeborn (`drakeborn`)
> *"Scaled descendants of dragon-blood, horned and tailed, with slit-pupiled eyes that glow like embers. Proud warriors and fire-callers."*

- **Plural**: Drakeborn · **Alliance**: Ashen Dominion · **Homeland**: Ashen Archipelago (**Solkara**) · **Lifespan**: 200–300 years
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `1.80–2.05 m` (`scale: 1.04–1.12`, `headScale: 1.00`). Tall, imposing, athletic-to-heavily muscled, with strong reptilian necks (`len 1.10, girth 1.08`), heavy brow ridges, high sharp cheekbones, flared reptilian nostrils, wide thin-lipped mouths, very small tucked ears (`earSize: -0.6`), and slightly elongated clawed-proportion hands.
  - **Full-Body Voronoi Scales (`100%`)**: Glossy 3D domed Voronoi scale plates across the entire body (finer across the face), paired with **lighter pale ventral belly scales** down the torso, rendered in **crimson, bronze, burnished gold, emerald, obsidian black, sapphire blue, bone-ivory, or rust-copper**. Always beardless (`0%`) with scaled brow ridges; heads are either smooth-scaled or crowned with a **procedural dorsal fin crest (`crest`)** along the skull midline (`greying: 0`).
  - **Horns (`100%`) & Reptile Tail (`100%`)**: Every pureblood Drakeborn grows dramatic horns (`swept`, ridged `ram`, `straight` spikes, or a regal `crown` of brow-spikes in ivory, dark horn, obsidian, or bone-tan) and a thick, tapering **6-bone scaly reptile tail** (`~62%` of body height) that sways naturally for martial balance.
  - **Ember Eyes**: Always **vertical `slit` pupils (`100%`)** with **glowing ember irises (`eyeGlow: 0.15–0.55`)** in ember-gold, molten orange, fire-crimson, emerald, or lightning-blue.
- **Cultural Ethos**: Drakeborn carry themselves as heirs to Solvane's oldest sovereign fire. Solkara society is stratified into noble Scale-Houses based on martial oath, arcane mastery, and bloodline purity rather than scale color alone—though Obsidian and Gold houses frequently vie for the Ash-Throne. They regard Humans as energetic upstarts, Dwarves as worthy rivals in metalcraft, and true Dragons on the Frozen Crown with a complex mix of reverence and jealous independence.
- **Architecture & Capital — Solkara**: A monumental volcanic citadel terraced into a dormant obsidian caldera in the heart of the Ashen Archipelago. Stepped basalt ziggurats inlaid with hammered bronze, open-sky flame braziers, lava-heated bathhouses, tiered gladiatorial proving-rings, and soaring dragon-wing aqueducts glow orange against tropical ash-clouds at dusk.
- **Starting Vision & Racial Perks**:
  - **Infravision (Thermal Slit-Sight)**: Crisp heat-vision through smoke, volcanic ash, and subterranean dark.
  - **Ember-Breath** *(Active, 90s CD)*: Unleashes a short frontal cone of scalding cinders/ash, dealing minor fire damage and briefly searing enemy armor.
  - **Scale-Ward** *(Passive)*: Natural Voronoi armor provides a modest innate Armor Class bonus (especially noticeable at low levels and for Monks/Casters) plus `+10%` fire resistance.
  - **Tail-Balance** *(Passive)*: Enhanced swimming speed and improved stability against knockdown/trip maneuvers.
- **Naming Conventions**:
  - *Given Names*: Kaelith, Vaelkor, Rhazek, Ignar, Dravok, Solen (m); Zirath, Sorya, Ashara, Vexis, Pyrrha (f); Cinder, Vael (n).
  - *House / Brood Names*: *of the Molten Crown, Ash-Scale, Emberclaw, Obsidian-Vane, Sun-Crest, Caldera-Born*.
- **Favored Deities**: **Malakor** (Imperial Fire & Dominion), **Solarius** (Sun-Flame & Martial Pride), **Vaelor** (Obsidian-Forge & Law).

---

### 10. Umbral (`umbral`)
> *"Pale dwellers of the underworld whose veins shimmer with captured shadow. Their glowing eyes pierce darkness and their whispers bend minds."*

- **Plural**: Umbrals · **Alliance**: Shadow Pact · **Homeland**: Under-Roots beneath Emerald Reach (**Nyx-Vael**) · **Lifespan**: 300–450 years
- **Physical Anatomy & Next-Gen Traits**:
  - **Height & Frame**: `1.65–1.90 m` (`scale: 0.98–1.04`, `headScale: 1.00`). Slender, gaunt, aristocratic build with elongated necks, hollow cheeks, **very prominent high cheekbones**, narrow noses, **long delicate fingers (`len 1.10`)**, and moderately pointed ears angled slightly outward (`earTip: 0.5, earSideways: 0.3`).
  - **Pale Shadow Skin & Glowing Veins**: Subterranean moon-grey, pale lavender, dusk-violet, deep plum-shadow, cold slate-blue, or charcoal-indigo skin—traced with **signature subdermal glowing `veins` (`sp_emit`)** branching beneath cheeks, neck, and forearms in bright **violet, electric cobalt, or blood-magenta** (augmented in 30% of individuals by delicate arcane face tattoos).
  - **Hair & Intensely Luminous Eyes**: Stark white, silver-grey, pitch black, dark violet, or midnight blue hair that **never greys (`greying: 0`)**, worn long, sleek, braided, or shaved/undercut; almost never bearded (8% male). Their eyes are the **brightest of all ten peoples (`eyeGlow: 0.55–1.0`)** in glowing amethyst, ghostly white, cold ice-cyan, or crimson, with **round, vertical-slit, or completely pupilless solid glowing orbs (`none`)**.
- **Cultural Ethos**: Centuries ago, when war and arcane schism drove their ancestors beneath the root-webs of the Emerald Reach, the Umbrals survived by binding ambient underworld shadow into their own bloodlines. Nyx-Vael is a society of quiet velvet politics, whispered bargains, lethal court etiquette, and cold intellectual brilliance. Umbrals despise crude brutality—preferring a single whispered enchantment or a perfectly timed dagger over an Orcish brawl—and nurse an ancient, icy blood-rivalry with the surface Elves of Sylvaris.
- **Architecture & Capital — Nyx-Vael**: Suspended inside a vast subterranean cavern where the colossal glowing tap-roots of the Emerald Reach pierce the ceiling like inverted cathedrals. Carved from polished purple-black slate and pale fungus-marble, Nyx-Vael's spire-bridges, velvet salon-houses, and silent canal-ways shimmer with bioluminescent violet lichens and floating crystal shadow-lanterns.
- **Starting Vision & Racial Perks**:
  - **Ultravision**: The finest natural sight in Solvane—sees near-daylight clarity in total subterranean blackness and detects faint magical auras around illusions and invisible foes at close range.
  - **Shade-Fade** *(Active, 2m CD)*: Melts briefly into dim light or cavern shadow, hiding from sight while stationary (and extending stealth range in darkness).
  - **Whispered Mind** *(Passive)*: `+5%` natural mental/charm resistance and slight bonus to Enchanting and Shadow-magic efficiency.
  - **Subterranean Blood** *(Lore Trade-off)*: Slight visual glare sensitivity in harsh midday desert/glacier sun (purely mild atmospheric tint unless wearing a cowl/hood; never cripples combat).
- **Naming Conventions**:
  - *Given Names*: Malrik, Vesper, Corvyn, Nyxar, Thalor, Silvanus (m); Lyraeth, Morwen, Vespera, Seraphine, Noctis, Calista (f); Shade, Valen (n).
  - *House / Veil Names*: *Duskweaver, Vel-Nyx, Shadeborn, Hollowspire, Nightvein, Whisperhold*.
- **Favored Deities**: **Nyssara** (Shadow, Secrets & Illusion), **Morvath** (Undeath & Entropy), **Malakor** (Cold Ambition).

---

## 2. Mixed Heritage (*Crossbloods & Wayfarers*)

In `ArndRosemeier/Actors`, mixed heritage is not limited to a single pre-baked "Half-Elf" slot: **any two of Solvane's ten peoples** can be blended continuously through `race`, `race2`, and a continuous heritage ratio `raceMix` (`0.0` to `1.0`). Solvane embraces this fully in both lore and gameplay.

### How Bloodlines Blend Visually (`raceshape.ts` & `parts.ts`)
- **Continuous Proportions (`lerp`)**: Height, limb thickness, shoulder breadth, jaw weight, nose bridge, ear sweep, and head scale interpolate smoothly across `raceMix`. A `0.50` Human-Giantkin (*Crag-Kin*) stands a formidable `2.20–2.45 m`, towering over Humans yet comfortably fitting through standard city gates; a `0.35` Elf-Halfling sits agile and compact with gently swept ears.
- **Probabilistic Trait Inheritance**: Discrete anatomical and shader features—Voronoi scales, bark furrows, living-leaf hair, glowing shadow veins, mineral crystal patches, lower tusks, horns, reptile tails, and slit or pupilless eyes—do **not** blur into mud; each feature inherits cleanly from one parent weighted by `raceMix`. As a result, two siblings of the same Crossblood parents can look vividly distinct:
  - One **Human–Orc** (*Iron-Blood*) may inherit muted olive skin and sharp cheekbones with no tusks; her brother may have bronze human skin, a heavy jaw, and unmistakable curving lower tusks.
  - A **Sylvan–Umbral** (*Dusk-Bough*) might bear pale birch-bark skin whose natural sap-grooves pulse softly with bioluminescent violet shadow-veins.
  - A **Drakeborn–Elf** (*Ash-Elven*) might carry slender grace, swept ivory horns, fine shimmering scales along the cheekbones and forearms, and glowing ember slit-eyes without a tail.

### Notable Vernacular Crossblood Lineages
| Common Name | Parentage | Cultural Reputation in Solvane |
|---|---|---|
| **Dusk-Walkers** *(Half-Elves)* | Human + Elf | Natural envoys, bards, and rangers bridging Valenport and Sylvaris; welcome in Veridia, pitied as "brief-lived" by elder Sylvaris purists. |
| **Iron-Bloods** *(Half-Orcs)* | Human + Orc | Born along the Oakhaven–Bloodsteppe frontier; prized as mercenaries, caravan guards, and border-scouts, though watched nervously by Valenport watchmen. |
| **Crag-Kin** | Human / Dwarf + Giantkin | Broad-shouldered, mineral-tinted titans who dominate high-altitude logging, bridge-building, and Khaz-Dûrn–Kraghold escort caravans. |
| **Root-Touched** | Elf / Halfling + Sylvan | Bark-freckled or autumn-haired wanderers who serve as ambassadors between Brambleford, Sylvaris, and the Vael-Root Canopy. |
| **Ash-Born** | Human / Goblin / Orc + Drakeborn | Horned or partially scaled coastal corsairs and fire-mages common around Cinderwick and Solkara's outer ports. |
| **Twilight-Kin** | Elf / Human + Umbral | Pale, violet-veined outcasts hunted by Sylvaris traditionalists and mistrusted in Nyx-Vael—often finding fierce solidarity in Valenport's Undercroft or Cinderwick. |

### Social Reception Across Solvane
- **Cosmopolitan Havens** (**Valenport, Brambleford, Cinderwick**): Crossbloods are everyday neighbors—shipwrights, merchants, innkeepers, and adventurers—earning a **`+50` Wayfarer Rapport** bonus with local merchant guilds.
- **Pragmatic Meritocracies** (**Grom-Vash, Kraghold, Vael-Root**): Bloodline matters less than deed. An Iron-Blood who wins in the Grom-Vash ring or a Root-Touched who hears the canopy-song earns swift respect.
- **Lineage-Strict Capitals** (**Sylvaris, Khaz-Dûrn, Solkara, Nyx-Vael**): Elder houses guard blood-purity fiercely. Crossbloods start with a **`-75` Lineage Suspicion** penalty inside conservative noble districts (even if half-blooded of that city's race!), making reputation quests and personal deeds especially meaningful.

### Mechanical Resolution at Character Creation
To keep gameplay crystal-clear while honoring continuous `raceMix`:
1. **Dominant Lineage (`raceMix` Resolution)**: Whichever parent holds the larger share (`raceMix < 0.50` → `race`; `raceMix > 0.50` → `race2`; at exact `0.50`, player chooses) supplies the character's **Vision Tier** and **Primary Active Racial Perk**.
2. **Wayfarer Heritage Perk**: Instead of the dominant parent's secondary passive, every Crossblood gains **Wayfarer's Adaptation** (`+5%` faction gain rate from turn-in quests and diplomacy, plus a mild inherited secondary trait from their second parent—e.g., `+5%` fire resist from Drakeborn blood or `+5%` cold resist from Giantkin blood).
3. **Chosen Upbringing (Starting Capital, Factions & Class Access)**: At creation, the player chooses **Upbringing** from either parent's homeland (or cosmopolitan **Valenport / Brambleford / Cinderwick** if playing an exile).
   - **Starting Capital & Base Faction Table**: Taken from the chosen Upbringing homeland, modified by Lineage Suspicion (if half-outsider in a strict city) and a softer hospitality buffer toward the second parent's people (`+100` toward the second parent's homeland, capping no higher than `Indifferently` if the two nations are at war).
   - **Class Eligibility**: Crossbloods may choose any class valid for their **Upbringing parent**, OR any class valid for their **second parent** provided it does not violate an absolute deity/order taboo (e.g., no Umbral-blooded Paladin of Solarius without a high-level redemption rite; no Sylvan-blooded Necromancer).

### Beyond the Ten: Uncharted Peoples & Non-Humanoid Allies *(Expansion Horizon)*
Solvane is deliberately larger than its ten launch capitals. Mariners, delving clans, and canopy scouts already trade rumors—and occasional emissaries—with ancient non-humanoid allies and distant cultures primed for future expansions (in the spirit of *Ruins of Kunark*, *Scars of Velious*, and *Shadows of Luclin*):

- **The Pelagians (Deep-Tide Coral-Kin)**: Bioluminescent, fin-crested reef dwellers living in sunken kelp-spires beneath the Sapphire Bay and the Ashen Trenches. Neutral pearl-traders with Cinderwick and Valenport sailors; fierce enemies of abyssal kraken cults.
- **The Sun-Crested Aarakin**: Proud, feathered avian sky-clans nesting along the unreachable upper needles of the Ironspine Peaks—distant cousins of Solarius's storm-heralds who trade rare sky-iron only with climbers who survive the ascent.
- **The Rime-Forged Ancients**: Silent, rune-animated crystalline and stone-and-bronze guardians slumbering inside the deepest chambers of the Stoneborn Rime-Vaults—relics of an older titan-age civilization predating even Khaz-Dûrn.
- **The Southern Beast-Clans**: Nomadic feline and lupine spirit-kin beyond Veridia's southern sea-mist, whispered by Oakhaven rangers and Sylvan druids to guard the primordial *First Star-Circle*.

---

## 3. The Fourteen Classes: Solo Viability & Small-Group (1–4 Player) Synergy

> **Data (0.024):** Out-of-combat class powers named here but missing from the 06 kits are class `utilities` in `data/classes/*.json` (CLS-04): Wizard *Translocate*, Druid *Tracking*, Magician conjured rations, Paladin and Shadowknight summoned steeds, Bard *Song of Diplomatic Grace*. *Make Poison* is the Rogue-only Poisoncraft tradeskill, *Jewelcraft Enchantment* is Jewelcrafting, *Turn Undead* is the Paladin's *Slay Undead*. Weight-reducing bags are out: there is no carry weight. Masteries (three per class, tiers at Lv 20/35/50, one active) are in the class files; skills in `data/progression.json`.

### The Solo-Viable & Small-Group (1–4 Player) Philosophy
Solvane is engineered around **rewarding solo mastery paired with electric small-group (2–4 player) synergy**, honoring the distinctive class identities of classic *EverQuest* without mandatory 6-player fellowships. Solvane is a single-player game with optional co-op for up to 4 players, not an MMO.

- **Every Class Solos With Identity:** All fourteen classes possess a complete, distinct, and deeply rewarding solo loop—capable of adventuring from level 1 to the level-60 cap, clearing wilderness camps and dungeon perimeters at-level, and returning **3–6 levels higher** (armed with strong procedural gear, preparation, and class mastery) to conquer deep dungeon wings and apex named bosses solo.
- **2–4 Player Synergy Multiplies Power:** Grouping is never forced, yet teaming up with one, two, or three companions transforms combat into high-craft tactical synergy—pairing a Warrior's iron frontline with a Shaman's Slow, an Enchanter's Mez/Clarity with a Wizard's burst, or a Monk's Feign-Death split-pulling with a Cleric's Complete Heal lets a tight 2–4 player band punch straight into deep dungeons and apex citadels **at-level**.
- **No Raids:** Every encounter in Solvane is built for solo adventurers and 1–4 player teams.
- **Full Kits & Procedural Loot Reference:** Complete level 1–60 ability kits, solo gameplay loops, duo/trio/quartet combo tables, and the **Loom-Forged Procedural Loot Engine** (which governs all drops alongside each class's quest-forged *Seeded Archetype* **Soulbound Relic**) are detailed in **Chapter 6 (`06_classes_abilities_and_procedural_loot.md`)**.

| Small-Group Pillar | Core Tactical Contribution (2–4 Players) | Primary Classes | Secondary / Solo-Overlap Specialists |
|---|---|---|---|
| **Frontline Tank & Bruiser** | Absorbs crushing boss damage, holds positioning & snap aggro; self-sustained solo brawling | **Warrior**, **Paladin**, **Shadowknight** | Monk *(avoidance off-tank)*, Magician/Necro *(pet tank)* |
| **Healer & Sustain** | Sustains allies, cures fatal diseases/poisons, resurrects fallen companions; solo smite/DoT loops | **Cleric**, **Druid**, **Shaman** | Paladin *(spot-heal & rez)*, Necromancer *(lifetap/twitch)* |
| **Crowd Control & Tempo** | Locks down extra pulls (`Mez`/`Charm`/`Root`), fuels mana, haste & resist chants | **Enchanter**, **Bard** | Wizard/Druid *(Root/Snare)*, Necromancer *(Undead Mez/Fear)* |
| **Puller & Scout** | Safely splits lethal multi-mob camps (`Feign Death`, `Pacify`, `Tracking`) solo or for small teams | **Monk**, **Bard**, **Ranger** | Shadowknight *(FD pull)*, Necromancer *(FD)*, Rogue *(stealth scout)* |
| **Sustained & Burst DPS** | Melts targets cleanly with kiting, poisons, pets, or tactical positioning | **Rogue**, **Wizard**, **Magician**, **Necromancer**, **Ranger**, **Monk** | Shadowknight, Druid, Bard, Warrior |
| **Travel & Logistics** | Overland portals, dungeon evac, corpse recovery, summoned supplies | **Wizard** *(Way-Spires)*, **Druid** *(Star-Circles)*, **Magician** *(Call of the Hero)*, **Necromancer** *(Corpse Summon)* | Rogue *(corpse drag/locks)*, Bard *(run speed)*, Cleric *(rez)* |

---

### 1. Warrior
- **Archetype & Role**: Premier Mitigation Tank · Physical Anchor · Frontline Bruiser
- **Lore Guilds**: *The Iron Vanguard* (Valenport), *Shieldbreakers of the Deep* (Khaz-Dûrn), *The Blood-Axe Hearth* (Grom-Vash), *Solkara Scale-Guard* (Solkara), *Rim-Wall Wardens* (Kraghold).
- **Signature Classic Abilities**:
  - **Taunt & Provoke**: Pure martial discipline that forces enraged foes back onto the Warrior's shield without relying on mana.
  - **Defensive Discipline ("Stonewall")**: Timed defensive cooldown slashing incoming physical damage dramatically during lethal boss enrages—anchoring 2–4 player boss pulls and daring solo mastery duels alike.
  - **Kick, Bash & Slam**: Interrupts enemy spellcasters and locks positioning; pairs with dual-wield threat weapons or tower-shield mitigation.
  - **Crippling Blow & Battle-Second Wind**: Unleashes devastating retaliatory strikes and gritty solo combat-recovery pacing when pushed to the brink.
- **Soulbound Relic** *(Seeded Archetype)*: ***Twin Blades of the Mountain-Heart*** — Paired granite-and-glacier longswords forged from Ironspine meteoric steel and Frost-Giant rune-iron that fuse into one rune-etched greatsword, shifting between apex mitigation stance and relentless dual-wield cleave. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 2. Paladin
- **Archetype & Role**: Defensive Hybrid Tank · Snap-Aggro Specialist · Undead Bane · Self-Sustaining Healer
- **Lore Guilds**: *Order of the Sun-Lance* (Valenport), *Silver Vigil of Sylvaris* (Sylvaris), *Anvil-Sworn Templars* (Khaz-Dûrn), *Sheriffs of the Golden Bramble* (Brambleford).
- **Signature Classic Abilities**:
  - **Lay on Hands**: Instant full-life rescue without a cooldown, paid with 60% of the Paladin's full mana, that turns hopeless dungeon scrapes into legendary saves.
  - **Flash of Light & Stun-Weaving**: Rapid divine stuns generate massive snap-aggro on incoming pulls and silence casting monsters.
  - **Ward & Slay Undead**: Smite-empowered strikes and aura shields that turn skeletal crypts and lich citadels into the Paladin's killing ground.
  - **Healing & Resurrection (High Level)**: Sustains solo attrition fights, backs up a primary healer in 2–4 player dives, and lifts fallen allies after the dust settles.
- **Soulbound Relic** *(Seeded Archetype)*: ***Dawnbreaker, Greatblade of the Unshattered*** — A flaming golden-white claymore blessed by Solarius's inner flame; it trails sun-motes, blazes brighter near undead and unleashes an AoE *Undead Bane* pulse with a party Fear-purge. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 3. Shadowknight
- **Archetype & Role**: Lifetap Hybrid Tank · Snap-Aggro Master · Feign-Death Puller · Solo Attrition Knight
- **Lore Guilds**: *Dread-Oath Vanguard* (Grom-Vash), *Obsidian Scale-Lords* (Solkara), *The Dusk-Reavers* (Nyx-Vael), *Frost-Sworn Huskarls* (Kraghold).
- **Signature Classic Abilities**:
  - **Harm Touch**: Massive, instantaneous shadow-strike on a long cooldown—feared in boss bursts, solo finishers, and duels.
  - **Disease Cloud & Terror**: Low-mana shadow hexes that lock threat instantly onto single or incoming targets better than any other tank.
  - **Lifetap & Leech Aura**: Drains enemy vitality directly into the Shadowknight's armor, powering fearless solo attrition and easing healer strain during 2–4 player fights.
  - **Feign Death & Minor Skeletal Minion**: Splits tough camps like a Monk when needed and commands a loyal bone-guard for extra DPS.
- **Soulbound Relic** *(Seeded Archetype)*: ***Mourning-Fang, Greatsword of Duskhollow*** — An obsidian-and-green-flame runeblade whispering with bound souls that drinks enemy life-force to heal the Shadowknight and their party. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 4. Cleric
- **Archetype & Role**: Premier Healer · Resurrection Master · HP/Armor Buffer · Armored Undead-Bane
- **Lore Guilds**: *Cathedral of the First Dawn* (Valenport), *Hearth-Keepers of Aurelia* (Oakhaven & Brambleford), *Vaelor's Forge-Clergy* (Khaz-Dûrn), *Sisters of the Silver Moon* (Sylvaris), *Veil-Priests of the Abyss* (Nyx-Vael).
- **Signature Classic Abilities**:
  - **Complete Heal (CH)**: Slow-cast, ultra-mana-efficient full restoration—the cornerstone of sustaining a tank through crushing boss blows in small groups, complemented by potent undead-smiting nukes and plate-armored ward sustain for solo delving.
  - **Reviviscence (96% XP Resurrection)**: Calls fallen comrades' souls back to their corpses while restoring lost experience.
  - **Symbol & Aegolism Buffs**: Massive maximum-HP and Armor Class blessings sought by every adventurer before entering a dungeon.
  - **Divine Aura (Invulnerability)**: Brief total immunity allowing a Cleric to survive broken trains or escape lethal aggro, plus **Pacify** for careful solo or small-group indoor pulls.
- **Soulbound Relic** *(Seeded Archetype)*: ***Censer of the Unbroken Dawn*** — A swinging gold-and-alabaster war-mace and reliquary censer (violet-flamed for Nyx-Vael Clerics) shedding warm sanctuary light, with a zero-mana, instant-cast 96% Resurrection on a short cooldown. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 5. Druid
- **Archetype & Role**: Versatile Wild Healer · Sustained DoT/Nuke & Kite DPS · **Star-Circle Porter** · Outdoor Utility
- **Lore Guilds**: *Circle of the Four Seasons* (Vael-Root), *Orchard-Keepers* (Brambleford), *Silver-Bough Druids* (Sylvaris).
- **Signature Classic Abilities**:
  - **Star-Circle Teleports & Group Succor (Evac)**: Transports solo travelers and 1–4 player parties across Solvane's ancient stone Star-Circles—and snaps doomed allies out of collapsing dungeons to the zone's safe entrance.
  - **Spirit of the Wolf (SoW)**: Iconic overland travel-speed blessing coveted by every foot-traveler in Solvane.
  - **Damage Shields (Thorns) & Regeneration**: Turns tanks (or solo animal-charm allies) into living bramble-walls while layering steady health recovery and outdoor animal **Charm** / **Harmony (Outdoor Lull)**.
  - **Tracking & Snare**: Hunts roaming named beasts and pins fleeing monsters before they fetch reinforcements—fueling classic solo snare-kiting and quad-kiting loops.
- **Soulbound Relic** *(Seeded Archetype)*: ***Heartbranch of the First Canopy*** — A living seasonal-leaf staff that blooms with spring petals, summer emerald, or autumn flame in real time; it calls a localized *Sun-Break* that clears Star-Ash Squalls and floods allies with regeneration. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 6. Shaman
- **Archetype & Role**: Premier Debuffer (Slow/Malo) · Stat Buffer · HoT Healer · Master Alchemist
- **Lore Guilds**: *Blood-Totem Seers* (Grom-Vash), *Stone-Speakers of the Rim* (Kraghold), *Ash-Blood Ancestors* (Solkara), *Root-Seers* (Vael-Root), *Cinder-Hex Apothecary* (Cinderwick).
- **Signature Classic Abilities**:
  - **Turgur's Lethargy & Malo**: Cuts an enemy's attack and casting speed by 35% (rising to 55% by Lv 56) while stripping magical resistances—turning lethal apex encounters manageable for both 2–4 player teams and prepared soloists.
  - **Cannibalize**: Converts the Shaman's own health into mana, paired with Regeneration buffs for near-endless solo and small-group dungeon stamina.
  - **Primal Stat Buffs & Spirit Wolf Companion**: Amplifies Strength alongside a loyal spectral wolf spirit.
  - **Alchemy**: Shamans start with Alchemy (every class may learn it, `data/crafting.json`) and brew battlefield potions (run speed, invisibility, resist brews, gate-elixirs, and shrink tonics for Giantkin allies!).
- **Soulbound Relic** *(Seeded Archetype)*: ***Totem-Spear of the Spirit-Tusk*** — A rune-etched mammoth-ivory spear wrapped in glowing amber spirit-beads and bound with an ancestral storm-spirit, applying an unresistable AoE *Ancestral Slow* and a blight/poison purge. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 7. Ranger
- **Archetype & Role**: Sustained Archery & Dual-Wield DPS · **Master Tracker** · Snare & Outdoor Crowd Control
- **Lore Guilds**: *Oakhaven Border-Rangers* (Oakhaven), *Whisper-Bow Wardens* (Sylvaris), *Canopy-Stalkers* (Vael-Root), *Crag-Trackers* (Kraghold), *Worg-Hunters* (Grom-Vash), *Bramble-Scouts* (Brambleford).
- **Signature Classic Abilities**:
  - **Master Tracking**: Unrivaled zone-wide directional radar that locates rare named monsters, quest NPCs, and prowling bosses long before anyone else sees them.
  - **Harmony of the Wild & Snare**: Safely peels single beasts from dense overland camps and prevents wounded prey from running into adjacent packs—excelling in both solo bow-kiting and small-group pulling.
  - **Trueshot & Weaponshield**: High-burst archery discipline and a brief 100%-parry emergency cooldown that lets a Ranger catch a loose boss for precious seconds.
  - **Camouflage & Call of Flame**: Blends seamlessly into wild terrain while weaving nature-imbued arrow volleys and twin blades.
- **Soulbound Relic** *(Seeded Archetype)*: ***Wind-String & Briar-Fang*** — A paired Sylvan heartwood longbow and living-thorn shortblade humming with Sylvara's gale; arrows leave luminous wind-trails that speed up the whole party's attacks. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 8. Rogue
- **Archetype & Role**: Premier Sustained Melee DPS · Lockpicker · Trap Disarmer · **Stealth Corpse-Recovery**
- **Lore Guilds**: *The Bilge-Knife Syndicate* (Valenport Undercroft), *Deep-Lock Delvers* (Khaz-Dûrn), *Quickfinger Guild* (Brambleford), *Cinderwick Sapper-Cutpurses* (Cinderwick), *House of the Velvet Blade* (Nyx-Vael).
- **Signature Classic Abilities**:
  - **Backstab, Feint & Evade**: Delivers devastating positional strikes from behind an enemy (or opens from stealth/stun-tricks when solo) while shedding threat via *Evade* so small-group tanks stay cleanly in control.
  - **Hide + Sneak (Silent Stealth)**: Moves unseen through deadly dungeons to scout boss rooms, bypass guards, and **drag fallen allies' corpses** out of lethal pits to a waiting Cleric.
  - **Pick Locks & Disarm Traps**: Unlocks sealed dungeon shortcuts, treasure vaults, and ancient dwarven doors no key can open.
  - **Make Poison**: Crafts bespoke blade venoms—crippling snares, caster-silencing toxins, and lethal sustained bleeds that make solo hit-and-evade duels deadly.
- **Soulbound Relic** *(Seeded Archetype)*: ***Vein-Slicer of the Deep Umbral*** — A violet-veined crystalline dirk that leaves no gleam in torchlight and leaks shadow-mist, triggering a combat-resetting *Shadow-Step Backstab* with a guaranteed lethal venom proc. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 9. Monk
- **Archetype & Role**: **Premier Dungeon Puller** · Martial Burst/Sustained DPS · Avoidance Off-Tank
- **Lore Guilds**: *Ashen-Fist Monastery* (Valenport), *Order of the Ironbark Bough* (Vael-Root), *Avalanche-Palm Ascetics* (Kraghold), *Obsidian-Claw Temple* (Solkara).
- **Signature Classic Abilities**:
  - **Feign Death (Split-Pulling)**: Drops instantly into a deathlike trance to wipe aggro—allowing a skilled Monk to pull a 5-mob room, shed four enemies, and isolate a single clean monster for solo defeat or a small-group camp!
  - **Mend**: Self-centered martial breathing technique restoring a chunk of health on demand without mana.
  - **Flying Kick, Dragon Punch & Eagle Strike**: High-tempo unarmed and staff/knuckle chains that shred armor while maintaining low weight (`Weight-Discipline` rewards light leather/cloth agility over bulky plate).
  - **Safe Fall & Voiddance**: Leaps off dizzying cliffs unharmed and briefly dodges/parries almost all incoming melee blows during crisis moments.
- **Soulbound Relic** *(Seeded Archetype)*: ***Wraps of the Still Tempest*** — Celestial silk fist-wraps crackling with blue-white kinetic lightning, granting a hyper-haste flurry and an AoE shockwave interrupt. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 10. Bard
- **Archetype & Role**: **Force-Multiplier Support (Song Weaving)** · Active CC & Kiting · Speed, Mana & Haste
- **Lore Guilds**: *The Gilded Lute College* (Valenport), *Choir of the Silver Spire* (Sylvaris), *Hearth-Fiddlers* (Brambleford), *Sap-Singers* (Vael-Root), *War-Chanters of the Great Drum* (Grom-Vash).
- **Signature Classic Abilities**:
  - **Song Weaving ("Twisting")**: Actively juggles 3–4 continuous rhythmic songs simultaneously—blending **Selo's Accelerando** (fastest overland run speed in Solvane), **Mana Pulse**, **Melee Haste**, **Health Regen**, and **Elemental Resist Chants**.
  - **Lullaby & Charm-Kiting**: Mesmerizes loose dungeon adds on the move, charms monsters to pit foes against each other solo or soak hits for allies, and uses instrument swaps (lute, drum, brass horn, wind-flute) to amplify specific song schools.
  - **Fading Memories**: Instant aggro-dump sprint allowing fearless solo scouting, charm-kiting resets, and emergency party recovery.
  - **All-Terrain Versatility**: Can run while casting every song—making the Bard an electrifying solo kiter and the beating heart of any 2–4 player dungeon crawl.
- **Soulbound Relic** *(Seeded Archetype)*: ***Lute of the Singing Crown*** — A moon-silver rapier-lute whose chords project visible golden harmonic rings, amplifying all active songs and weaving one extra simultaneous melody. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 11. Wizard
- **Archetype & Role**: Premier Arcane Burst DPS · **Way-Spire Teleporter** · Emergency Evac & Snare/Root
- **Lore Guilds**: *Arcane Spire of Valenport* (Valenport), *Astral Conclave* (Sylvaris), *Volcanic Fire-Callers* (Solkara), *Spark-Tower Guild* (Cinderwick), *Void-Spire Savants* (Nyx-Vael).
- **Signature Classic Abilities**:
  - **Way-Spire Portals & Translocate**: Opens arcane gates to Solvane's ancient monolith Way-Spires across every continent—and translocates single travelers straight to their bind cities.
  - **Ice Comet, Sunstrike & Harvest**: Unmatched single-target burst nukes capable of finishing enraged apex bosses—or obliterating solo snare-kited and quad-kited prey—balanced by careful aggro management and *Harvest* mana recovery.
  - **Evacuate (Exodus)**: Instant emergency teleport whisking a lone caster or dying 2–4 player party away from deep dungeons to safety.
  - **Snare, Root & Bind Affinity**: Controls battlefield spacing and anchors fellow adventurers' souls to distant outposts.
- **Soulbound Relic** *(Seeded Archetype)*: ***Spire-Rod of the Astral Fracture*** — A floating crystal shard orbiting a blackened iron ley-staff that stores a free, zero-threat *Cataclysmic Mana-Burst* and opens portable Way-Spire rifts. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 12. Magician
- **Archetype & Role**: Premier Elemental Summoner · Sustained Pet & Nuke DPS · **Logistics & Call of the Hero**
- **Lore Guilds**: *Conclave of the Four Elements* (Sylvaris), *Rune-Forge Conjurers* (Khaz-Dûrn), *Cinder-Clockwork Summoners* (Cinderwick), *Caldera Flame-Binders* (Solkara), *Gloom-Weavers* (Nyx-Vael).
- **Signature Classic Abilities**:
  - **Four Elemental Pets**: Calls specialized autonomous elementals—**Earth** (durable root-tank, ideal for solo dungeon pushes), **Water** (backstabbing DPS), **Fire** (damage-shield nuker), and **Air** (invisible stunning assassin)—equipped with summoned focus weapons.
  - **Call of the Hero (CotH)**: Summons group members directly across a cleared dungeon straight to the Magician's camp, saving hours of dangerous re-clearing!
  - **Modulation Rods & Summoned Supplies**: Conjures mana-restoring Mod-Rods for healers/casters, phantom throwing weapons, weight-reducing bags, food/water, and elemental damage shields.
  - **Malaise & Rain Spells**: Strips enemy elemental resistance and drops focused area storms on clustered packs.
- **Soulbound Relic** *(Seeded Archetype)*: ***Orb of the Four-Fold Crucible*** — An orbiting tetrahedron of flame, stone, frost, and gale that summons an **Elder Prismatic Elemental**, combining earth fortitude, fire wrath, air stuns, and water strike-speed. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 13. Enchanter
- **Archetype & Role**: **Premier Crowd Control (Mez/Charm)** · **Mana Clarity & Haste** · **Racial Illusions & Faction Diplomacy**
- **Lore Guilds**: *The Glass Mirror Salon* (Sylvaris), *Spore-Glamour Mystics* (Vael-Root), *Haggler-Hex Parlors* (Cinderwick), *Whisper-Lords of Nyx-Vael* (Nyx-Vael).
- **Signature Classic Abilities**:
  - **Mesmerize (Mez), AoE Stun & Charm**: Freezes extra pulled monsters harmlessly in place for clean one-by-one kills—or turns the dungeon's deadliest monster into a mind-bent ally dealing monstrous DPS for solo mastery or duo/trio clears (at heart-pounding risk when Charm breaks!).
  - **Clarity (Mana Regen) & Alacrity (Melee Haste)**: The two most-requested buffs in all of Solvane; an Enchanter doubles the pace of any small dungeon group.
  - **Racial Illusions & Alliance Diplomacy**: Transforms self (and later groupmates) into any of Solvane's ten peoples—shifting guards' reactions and allowing hated races to walk openly through rival capitals!
  - **Jewelcraft Enchantment**: Imbues raw silver, gold, platinum, and Frozen Crown gems with permanent arcane potency.
- **Soulbound Relic** *(Seeded Archetype)*: ***Scepter of the Mirror-Mind*** — An iridescent serpent-entwined glass scepter bending light around its wielder, triggering an instant *Echo-Clarity* wave and steadying the hold over charmed minds. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

### 14. Necromancer
- **Archetype & Role**: Premier Sustained DoT DPS · **Anatomical Skeletal Minions** · Mana Twitch & Corpse Summoning
- **Lore Guilds**: *The Undercroft Pale-Scholars* (Valenport/Oakhaven — secret/illegal), *Cinder-Bone Scrappers* (Cinderwick), *Ash-Lich Sanctum* (Solkara), *Ossuary Collegium* (Nyx-Vael).
- **Signature Classic Abilities**:
  - **Multi-Race Anatomical Skeletal Pets (`skeletal.ts`)**: Raises full articulated skeletal warriors and casters mirroring any fallen race's frame, horns, or tusks—progressing visually through `Actors`'s seven canonical bone palettes: *Ivory* and *Bleached* (novice), *Crypt* and *Bog* (journeyman), *Charred* (master), *Gilded* (ancient), and *Lich* (grandmaster with glowing violet rib-cage soul-heart!).
  - **Lich Form & Mana Twitch**: Trades slow health drain for immense self-mana regeneration—fueling relentless solo endurance and funneling spare mana directly into exhausted healers (*Twitch*) during marathon boss fights.
  - **Feign Death & Summon Corpse**: Splits camps solo, survives wipes, and summons unreachable player gravestones out of lava pits or boss lairs using Coffin-Shards.
  - **Fear-Kiting & Lifetap DoTs**: Stacks blistering shadow, poison, and disease curses while draining life back to stay standing.
- **Soulbound Relic** *(Seeded Archetype)*: ***Scythe of the Pale Rib*** — A curved lich-bone scythe cradling a captive violet phylactery flame that raises slain foes as temporary skeletal thralls and halves the `Summon Remains` cooldown. *(Canonical name and effect: [Chapter 04 §4.12](./04_bestiary_threats_and_systems.md); stats: Chapter 06 §3.7.)*

---

### Bespoke Class Silhouettes, Cultural Armor Archetypes & Unique Summons
While `Actors`'s foundational medieval and fantasy garments establish grounded cloth, mail, and plate baselines, Solvane's class gear and summoned companions push boldly into iconic, unmistakable high-fantasy next-gen silhouettes:

- **Cultural & Class Armor Archetypes**:
  - **Plate & Heavy Ward** (*Warriors, Paladins, Shadowknights, Clerics, Bards*): Ranges from Valenport sun-fluted tournament plate and Khaz-Dûrn rune-inlaid basalt-steel (with armored beard-clasps!) to Solkara volcanic obsidian-bronze laminar armor featuring articulated tail-guards and horn-open helms, Grom-Vash tusk-riveted iron-bone pauldrons, and Nyx-Vael spiked dusk-silver harness.
  - **Wild & Martial Gear** (*Rangers, Druids, Shamans, Rogues, Monks*): Living woven ironwood scales and moss-silk cloaks in Vael-Root; mammoth-fur and crystal-studded brigandine in Kraghold; brass-goggled alchemical bandoliers and sapper harnesses in Cinderwick; feathered canopy hoods, shadowed velvet stealth-leathers, and rune-wrapped monk gi silks that ripple cleanly in motion.
  - **Arcane & Sacred Vestments** (*Wizards, Magicians, Enchanters, Necromancers*): Layered astral-embroidered mantles with orbiting arcane crystal foci, volcanic magma-threaded fire-caller coats, iridescent fey-silk illusionist capes, and skeletal-filigree ossuary robes trailed by faint purple necromantic ember-motes.
- **Unique Class Summons, Shapeshifts & Mounts**:
  - **Magician Elementals**: Bespoke sculptural planar entities—cracking molten-basalt Earth Golems, swirling storm-cloaked Air Djinn, crystalline tidal Water Stalkers, and crown-horned Cinder-Lords.
  - **Necromancer Undead**: Extends beyond multi-race anatomical skeletons (`skeletal.ts`) into tattered spectral **Shadow-Wraiths**, gaunt **Skeletal Drake-Hounds**, and towering **Bone-Behemoths** fused from ancient crypt remains.
  - **Druid & Shaman Wild Forms**: Druids shift seamlessly into **Timber Wolf**, **Kraghold Frost-Bear**, **Canopy Great-Owl** (gliding), and living **Heartwood Treant** forms; Shamans call glowing **Ancestral Storm-Wolves** and **Spirit-Bears**.
  - **Class Steeds**: Beyond regional mounts (Veridia warhorses, Bloodsteppe war-boars, Ashen ash-striders, Kraghold woolly rams), high-level Paladins summon radiant **Sun-Barded Chargers** and Shadowknights manifest smoky **Obsidian Nightmare Steeds**.

---

## 4. Canonical Race × Class Availability Matrix

Every playable people offers **5 to 9 deeply thematic classes**, preserving strong world identity and alliance asymmetry while ensuring every group role is represented across Solvane.

| Race | WAR | PAL | SHD | CLR | DRU | SHM | RNG | ROG | MNK | BRD | WIZ | MAG | ENC | NEC | Total |
|---|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| **Human** | ✓ | ✓ | — | ✓ | — | — | ✓ | ✓ | ✓ | ✓ | ✓ | — | — | ✓* | **9** |
| **Elf** | — | ✓ | — | ✓ | ✓ | — | ✓ | — | — | ✓ | ✓ | ✓ | ✓ | — | **8** |
| **Dwarf** | ✓ | ✓ | — | ✓ | — | — | — | ✓ | — | — | — | ✓ | — | — | **5** |
| **Halfling** | ✓ | ✓ | — | ✓ | ✓ | — | ✓ | ✓ | — | ✓ | — | — | — | — | **7** |
| **Sylvan** | — | — | — | — | ✓ | ✓ | ✓ | — | ✓ | ✓ | — | — | ✓ | — | **6** |
| **Giantkin** | ✓ | — | ✓ | — | — | ✓ | ✓ | — | ✓ | — | — | — | — | — | **5** |
| **Orc** | ✓ | — | ✓ | — | — | ✓ | ✓ | — | — | ✓ | — | — | — | — | **5** |
| **Goblin** | ✓ | — | — | — | — | ✓ | — | ✓ | — | — | ✓ | ✓ | ✓ | ✓ | **7** |
| **Drakeborn** | ✓ | — | ✓ | — | — | ✓ | — | — | ✓ | — | ✓ | ✓ | — | ✓ | **7** |
| **Umbral** | — | — | ✓ | ✓ | — | — | — | ✓ | — | — | ✓ | ✓ | ✓ | ✓ | **7** |
| **Class Total** | **7** | **4** | **4** | **5** | **3** | **5** | **6** | **5** | **4** | **5** | **5** | **5** | **4** | **4** | **66** |

*\*Human Necromancers train secretly in Valenport's Undercroft and Oakhaven's outer crypts; they begin `Dubiously` to `Threateningly` regarded by Valenport's own Temple of Solarius and must walk their hometown carefully!*

### Lore Guardrails & Matrix Design Rationale
- **Sacred Asymmetry (Paladin vs. Shadowknight)**: **Paladins** belong strictly to the four **Bastion Accord** peoples (Human, Elf, Dwarf, Halfling), while **Shadowknights** mirror them cleanly across the **Iron Horde, Ashen Dominion, Shadow Pact, and Kraghold Exiles** (Orc, Drakeborn, Umbral, Giantkin). There are **no Umbral Paladins** and **no Dwarf Shadowknights**.
- **Absolute Botanical Taboo**: **Sylvans** recoil from undeath and heavy plate-forged war-craft—strictly **no Sylvan Necromancers, Shadowknights, or Rogues**. Instead, their `Actors` heritage (*"heal with sap and song"*) shines through Druids, Shamans, Bards, Rangers, Ironbark Monks, and Fey-Glamour Enchanters.
- **Faithful to `Actors` Lore**: Every signature line in `ArndRosemeier/Actors` maps straight onto the grid—Elves as *"peerless archers and enchanters"* (Ranger + Enchanter), Orcs whose *"war-chants carry for miles"* (Bard + Shaman, no sneaky Rogues or scholarly Wizards), Drakeborn as *"proud warriors and fire-callers"* (Warrior + Wizard + Magician + classic Ash-Monk/Necro), Umbrals whose *"whispers bend minds"* (Enchanter + Shadowknight + Necromancer), and Dwarves as *"delvers of stone and metal"* (including Forge/Earth Magicians).
- **Crossblood Breadth**: Players wishing to blend rare concepts—such as a Human-Sylvan Druid raised in Oakhaven or a Human-Umbral Enchanter—can naturally achieve them through **Mixed Heritage Upbringing**, without diluting the sharp identity of the ten core peoples.

---

## 5. The Living Faction Web & Standing Tiers

In Solvane, every guard, merchant, quest-giver, and dragon belongs to one or more overlapping factions. Killing a patrol, completing a delivery, worshipping a hated Throne, or wearing an Enchanter's illusion dynamically recalculates how the world treats you.

### The Nine-Tier Standing Ladder (`/consider`)

| Tier | Standing Name | Numeric Range | Inspect Message (`/consider`) | Guard, Vendor & Quest Behavior |
|---|---|---|---|---|
| **+4** | **Ally** | `+1100` and above | *"regards you as an Ally"* | Full trust; unlocks faction-capstone quests, pinnacle procedural armor imbuement turn-ins, maximum vendor discounts (`-15%`), and guard aid if you are attacked nearby. |
| **+3** | **Warmly** | `+750` to `+1099` | *"looks upon you Warmly"* | Deep respect; unlocks advanced guild quests, inner-sanctum banking, and strong vendor pricing (`-10%`). |
| **+2** | **Kindly** | `+500` to `+749` | *"looks upon you Kindly"* | Welcomed friend; unlocks mid-tier faction quests, guild trainers, and fair vendor pricing (`-5%`). |
| **+1** | **Amiably** | `+100` to `+499` | *"judges you Amiably"* | Standard citizen standing; unrestricted access to city gates, banks, normal merchants, and basic quests. |
| **0** | **Indifferently** | `-99` to `+99` | *"regards you Indifferently"* | Neutral tolerance; guards ignore you, standard merchants trade at base rates, and introductory reputation quests are offered. |
| **-1** | **Apprehensively** | `-499` to `-100` | *"looks at you Apprehensively"* | Watched closely; guards follow your steps with hands on hilts, vendors charge a `+15%` markup, and most non-reputation quests are locked. |
| **-2** | **Dubiously** | `-749` to `-500` | *"glares at you Dubiously"* | Distrusted outsider; most vendors refuse trade, trainers refuse instruction, and only outcast/redemption turn-ins or **Sneak/Illusion** tricks work. |
| **-3** | **Threateningly** | `-1099` to `-750` | *"glares at you Threateningly"* | One step from bloodshed; guards bark warnings to leave immediately (and aggro if you draw steel or cast spells); merchants slam shutters. |
| **-4** | **Scowling (KoS)** | `-1100` and below | *"scowls at you, ready to attack"* | **Kill-on-Sight.** City guards, loyal citizens, and faction patrols attack immediately on visual detection! |

---

### Default City Hostility Matrix (Base Racial Standing)

The matrix below shows the **baseline starting standing** for a neutral-deity member of each race approaching each capital's main guard faction (*before* class, deity, or Crossblood modifiers):

| Race \ Capital | Valenport / Oakhaven *(Human)* | Sylvaris *(Elf)* | Khaz-Dûrn *(Dwarf)* | Brambleford *(Halfling)* | Vael-Root *(Sylvan)* | Kraghold *(Giantkin)* | Grom-Vash *(Orc)* | Cinderwick *(Goblin)* | Solkara *(Drakeborn)* | Nyx-Vael *(Umbral)* |
|---|---|---|---|---|---|---|---|---|---|---|
| **Human** | **Warmly** | Amiably | Amiably | Warmly | Indif | Indif | **KoS** | Indif | Dubious | **KoS** |
| **Elf** | Amiably | **Warmly** | Indif | Warmly | Kindly | Indif | **KoS** | Appreh | Dubious | **KoS** |
| **Dwarf** | Amiably | Indif | **Warmly** | Amiably | Appreh | Indif | **KoS** | Indif | Appreh | **KoS** |
| **Halfling** | Warmly | Amiably | Amiably | **Warmly** | Kindly | Indif | Threat | Indif | Appreh | Threat |
| **Sylvan** | Indif | Kindly | Appreh | Kindly | **Warmly** | Amiably | Threat | Appreh | Dubious | **KoS** |
| **Giantkin** | Indif | Indif | Indif | Indif | Amiably | **Warmly** | Appreh | Indif | Dubious | Threat |
| **Orc** | **KoS** | **KoS** | **KoS** | Threat | Threat | Appreh | **Warmly** | Amiably | Indif | Appreh |
| **Goblin** | Appreh | Dubious | Appreh | Indif | Appreh | Indif | Amiably | **Warmly** | Indif | Indif |
| **Drakeborn** | Dubious | Dubious | Appreh | Appreh | Dubious | Dubious | Indif | Amiably | **Warmly** | Indif |
| **Umbral** | **KoS** | **KoS** | **KoS** | Threat | **KoS** | Threat | Appreh | Amiably | Indif | **Warmly** |

*(Abbreviations: `Indif` = Indifferently, `Appreh` = Apprehensively, `Dubious` = Dubiously, `Threat` = Threateningly, `KoS` = Scowling / Kill-on-Sight.)*

#### Deity & Class Modifiers (Stacking on Top of Race)
- **Light/Order Devotees** (*Paladins & Solarius Clerics*): `+150` in Valenport/Sylvaris/Khaz-Dûrn, but `-400` in Grom-Vash, Solkara, and Nyx-Vael (often pushing `Dubious` straight to `KoS`).
- **Shadow/Entropy Devotees** (*Necromancers, Shadowknights & Morvath/Nyssara Worshippers*): `-350` to `-600` with Bastion Accord temples and Vael-Root Wardens (e.g., a Human Necromancer drops to `Dubiously` in Valenport's Temple Quarter while remaining `Kindly` in the hidden Undercroft!).
- **Cinderwick Pragmatism**: The Free Cartels never drop below `Apprehensively` based on race or deity alone—only stealing from the Cartels or slaying Goblin merchants makes Cinderwick `KoS`.

---

### Working the Web: How Outcasts Earn Trust

Even a `Scowling (KoS)` reputation is **never permanent**. Solvane celebrates clever social engineering, classic dungeon-crawler tricks, and long-term reputation journeys:

1. **Enchanter Illusions & Diplomacy Magic**:
   - Casting *Illusion: Human*, *Illusion: Elf*, or *Illusion: Goblin* temporarily masks the caster's racial faction modifier—often flipping a `KoS` Umbral or Orc up to `Dubiously` or `Indifferently` (provided their chosen deity isn't actively flagged by Temple Inquisitors!).
   - Pairing an Illusion with Enchanter *Alliance / Collaboration* or Bard *Song of Diplomatic Grace* adds up to `+300` temporary standing, allowing outcasts to open banks, sell dungeon loot, or hand in starter reputation quests right under a captain's nose.
2. **Rogue Sneak & Behind-the-Counter Turn-Ins**:
   - In classic EverQuest fashion, a **Rogue** (or Halfling/Umbral with Stealth) who activates **Sneak** directly *behind* a `Dubious` or `Threateningly` merchant or quest-giver is temporarily treated as `Indifferently`—unlocking emergency purchases and crucial faction-rebuilding turn-ins!
3. **Repeatable Turn-Ins & Rival Culling**:
   - Every capital hosts border-captains or neutral emissaries outside the main gates (e.g., *Oakhaven Outpost* outside Valenport, *Cinderwick Docks*, *Kraghold South Gate*) who accept repeatable proof of service—such as **Bloodsteppe Raider Belts**, **Under-Root Rot-Caps**, **Pirate Navigation Charts**, or **Shattered Bone-Charms**.
   - Slaying a city's hated monsters (e.g., an Orc slaying marauding Gnolls and Plague-Cultists in Veridia) steadily ticks up Valenport Guard standing—slowly climbing from `KoS` → `Threateningly` → `Dubiously` → `Indifferently` → `Amiably` → `Ally`, until an Orc Warrior can drink freely in a Valenport tavern while stunned citizens stare!
4. **Faction Ripples**: Actions carry weight. Turning in trophies to **Wardens of Sylvaris** lowers standing with the **Nyx-Vael Shadow-Conclave**; raiding **Khaz-Dûrn** caravans thrills **Grom-Vash** warlords while blacklisting you across all Bastion banks.

> **Data (0.024):** `data/factions.json` diplomacy (FAC-05): Illusion and Alliance or the Bard song give +300 (until 0.063 the last 50 came from WIL; attributes no longer touch standing). It never lifts standing above Indifferently on its own.

---

### The Frozen Crown 3-Way Endgame Triangle

North of Kraghold, the rest of the **Frozen Crown** rises as a brutal, glacial high-level land of ice-cathedrals, geothermal rift-vaults, and volcanic wyrm-calderas. Here, every endgame solo adventurer and 1–4 player band confronts Solvane's signature **Three-Way Faction War**, inspired by classic *Scars of Velious* endgame politics *(all citadels and boss objectives are tuned for 2–4 player teams at-level or solo veterans who out-level them, or at the level cap make up the gap with Heroic Over-Power gear; see Chapter 06 §1.1)*:

```text
                       [ SCALEBOUND BROODS ]
                      (Glacial Wyrms & Drakes)
                         /                \
         Hated Rivals   /                  \   Ancient Blood-Feud
         (-2x standing)/                    \(-2x standing)
                      /                      \
       [ STONEBORN CLANS ] <=============> [ KRAGHOLD EXILES ]
    (Rime-Vault Frost-Dwarves)  Siege War   (Titan-Blooded Frost-Giants)
```

| Endgame Faction | Seat of Power | Who They Are | Core Rewards & Perks |
|---|---|---|---|
| **Scalebound Broods** | **The Glacial Caldera & Sky-Roost** | Ancient frost-wyrms, elder crystalline drakes, and draconic vanguard who claim the Frozen Crown as the First Clutch's birthright. *(Loosely respected by Solkara emissaries; despised by Giants & Dwarves.)* | **Wyrm-Forged Procedural Armor Imbuements** (caster/hybrid bias), primal frost/fire spell runes, Sky-Roost Way-Spire sanctuary, and dragon-blood mount barding. |
| **Rime-Vault Clans** | **The Rime-Vaults** | Isolated frost-dwarves, rune-smiths, and living-granite custodians—ancient kin of Khaz-Dûrn who guard sealed titan vaults beneath the glaciers. | **Masterwork Rune-Steel Procedural Armor Imbuements** (heavy tank/melee bias), siege-breaker Seeded Relic Templates, safe subterranean banking, and high-tier smithing/jewelcraft recipes. |
| **Stoneborn Thanes** | **Frost-Throne Citadel** | Fierce, uncompromising Giantkin warlords, storm-shamans, and true Frost-Giants (*deform-scaled titans*) cast north from Southern Kraghold for refusing peace with the south. | **Titan-Scale Procedural Armor Imbuements** (endurance/shaman/monk bias), Storm-Hammer Seeded Relics, Frost-Throne arena titles, and massive giant-crafted two-handers. |

#### Triangle Mechanics & Strategic Choices
- **Asymmetric Standing Math**: Every pinnacle boss slain or armor-gem quest completed for one faction awards **`+100`** to your chosen patron while inflicting **`-150` to `-200`** against the other two—forcing real commitment.
- **Starting Neutrality & Early Bias**: Most travelers arrive `Apprehensively` or `Indifferently` to all three, though **Dwarves** start slightly warmer (`Indifferently+`) with the **Rime-Vault Clans**, **Drakeborn** with the **Scalebound Broods**, and **Giantkin** with the **Stoneborn Thanes**.
- **Single-Champion Mastery vs. The Diplomat's Tightrope**:
  - Most veterans pledge to **one** power to hit `Ally` quickly, unlocking faction-biased procedural armor imbuements and Seeded Archetype relic commissions (combining Loom-Forged *Unadorned Armor Vessels* with rare *Glacial Gems* earned solo or in 2–4 player delves) and safe harbor inside their fortress.
  - Bold small-group bands and Enchanter-aided solo diplomats can carefully farm *neutral-enemy* threats (such as **Rime-Plague Undead** and **Void-Touched Ice-Horrors** prowling the Frozen Wastes) to maintain `Indifferently` or `Amiably` with **two** factions simultaneously—never quite earning the third's trust, yet enjoying rare dual-sanctuary access.
- **Betrayal & Redemption**: Nothing is locked forever. A lone champion or tight 4-player band that completes its **Stoneborn** pinnacle gear can deliberately betray the Rime-Vaults, cut down Frost-Giants in the siege-trenches, and spend weeks turning in giant-forged helms to win `Ally` with the **Scalebound Broods**—earning legendary respect across Solvane for walking out of the Glacial Caldera alive.


> **Data (0.024):** `data/factions.json` owns the triangle (FAC-03, FAC-04): **Scalebound Broods** (dragons), **Stoneborn Thanes** (the giants; the Kraghold Exiles are the Thanes' southern exiles, one faction) and **Rime-Vault Clans** (frost-dwarves). One rule for the math: a deed for one patron gives +100 to it, −200 to its sworn enemy and −150 to the third (`factions.json` triangle names who is whose sworn enemy); the diagram's “−2×” meant this ratio. The usual faction ripples do not apply inside the triangle. Starting standing comes from race, class and deity (`starting_standing`).