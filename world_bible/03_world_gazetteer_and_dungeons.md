# World Bible — Chapter 3: World Gazetteer & Open Dungeons

> [!NOTE]
> **Document Scope & Design Philosophy:** This chapter defines the macro geography, intercontinental travel networks, **30 playable zones**, **10 canonical open dungeons**, and the **Level 1–60 progression flow** of **Solvane** (single-player with optional 1–4 player co-op; not an MMO). Every region, creature ecology, and delve is authored for Solvane's engine and its visual rules ([Chapter 05](./05_visual_art_and_engine_direction.md): weather, physically based lighting, streamed long draw distances, and dramatic verticality) while honoring the classic *EverQuest* spirit of vast scale, genuine travel time, faction consequence, mythic monsters, and living multi-camp open dungeons.

---

## 1. Macro Geography & World Travel Network

Six centuries after the **Moon-Sundering** shattered Solvane's second moon into **The Pale Crown** and drowned the central heart of the Silver Concord beneath the **Sundered Sea**, the mortal world is divided into **four major landmasses** (plus the vast subterranean **Under-Roots** beneath the Emerald Reach).

Civilization does not blanket Solvane. Its **ten capital cities**—anchoring the ten playable races, alongside the human frontier bastion of **Oakhaven**—stand as fortified lights surrounded by untamed wilderness, sunken Age II wonders, roaming mythic beasts, and widening planar **Veil-Tears**.

### 1.1 Intercontinental Travel Topology

```mermaid
flowchart TB
    subgraph FC["THE FROZEN CROWN (Far North)"]
        direction LR
        KRAG["Kraghold & South Rim Fjord<br/>(Giantkin Capital | Docks)"]
        SVV["The Steam-Vent Valleys<br/>(Druid Star-Circle)"]
        GSP["The Glacial Spine<br/>(Wizard Way-Spire)"]
        SFJ["The Sundered Fjord<br/>(Hall of the Frost-Thane)"]
        APK["The Aurora Peaks<br/>(Sky-Roost of Vaelryx)"]
        KRAG == "Rune-Road" ==> SVV
        SVV == "Rune-Road" ==> GSP
        GSP == "Ice Passes" ==> SFJ
        SFJ == "Crown Ascent" ==> APK
    end

    subgraph VER["VERIDIA — THE SUN-LIT HEARTLAND (West-Central)"]
        direction LR
        VAL["Valenport<br/>(Human Capital | Docks)"]
        BRM["Brambleford Vale<br/>(Halfling Capital | Star-Circle)"]
        OAK["Oakhaven<br/>(Human Frontier | Gnollcrag)"]
        AMB["The Amber Riverlands<br/>(Crossroads | Way-Spire)"]
        ASHM["The Ashen Marches<br/>(Blighted Abbey | Star-Circle)"]
        EBS["Eastern Bloodsteppe<br/>(Way-Spire)"]
        GRV["Grom-Vash & The Red Crags<br/>(Orc Capital)"]
        SCO["The Sundered Coast<br/>(Vault of the Pale Conclave)"]
        VAL == "King's Causeway" ==> AMB
        BRM == "Shire Road" ==> AMB
        OAK == "Pineward Track" ==> AMB
        AMB == "Fen & Blight Roads" ==> ASHM
        AMB == "Steppe Highway" ==> EBS
        EBS == "Crag Road" ==> GRV
        VAL == "Coastal Spur" ==> SCO
    end

    subgraph EMR["THE EMERALD REACH & UNDER-ROOTS (East)"]
        direction LR
        SYL["Sylvaris<br/>(Elf Capital | Docks)"]
        VLR["Vael-Root<br/>(Sylvan Capital | Star-Circle)"]
        WDW["The Whispering Deepwood<br/>(Wizard Way-Spire)"]
        KHZ["Khaz-Dûrn & Ironspine<br/>(Dwarf Capital | Sunken Forge)"]
        CFR["Chasm of Falling Roots<br/>(Root-Maw Abyss)"]
        NYX["Nyx-Vael & Under-Roots<br/>(Umbral Capital | Abyssal Caverns)"]
        SYL == "Silver-Bark Road" ==> WDW
        VLR == "Canopy Bridges" ==> WDW
        WDW == "Forge Highway" ==> KHZ
        WDW == "Root Descent" ==> CFR
        CFR == "Chasm Winches" ==> NYX
    end

    subgraph ARC["THE ASHEN ARCHIPELAGO & VERDANT RIM (South)"]
        direction LR
        CND["Cinderwick<br/>(Goblin Capital | Docks | Under-Vaults)"]
        SLK["Solkara<br/>(Drakeborn Capital | Docks)"]
        VRJ["Verdant Rim Jungles<br/>(Druid Star-Circle)"]
        SGC["Soot-Glass Caldera<br/>(Wizard Way-Spire)"]
        VSB["Veil-Scarred Basin<br/>(Ziggurat of the Shattered Fang)"]
        CND -. "Caldera Ferry" .-> SLK
        SLK == "Rim Causeway" ==> VRJ
        VRJ == "Basalt Trail" ==> SGC
        VRJ == "Temple Track" ==> VSB
    end

    %% Galleon Sea Routes
    KRAG <== "Galleon: Frostbite Line" ==> VAL
    KRAG <== "Galleon: Northern Timber Line" ==> SYL
    VAL <== "Galleon: Sundered Sea Line" ==> SYL
    VAL <== "Galleon: Ash-Trade Line" ==> CND
    SYL <== "Galleon: Emerald Strait Line" ==> SLK

    %% Wizard Way-Spire Network
    AMB <-. "Way-Spire" .-> WDW
    AMB <-. "Way-Spire" .-> SGC
    EBS <-. "Way-Spire" .-> GSP
    WDW <-. "Way-Spire" .-> SGC

    %% Druid Star-Circle Network
    BRM <-. "Star-Circle" .-> VLR
    ASHM <-. "Star-Circle" .-> VRJ
    VLR <-. "Star-Circle" .-> SVV
```

### 1.2 The Four Pillars of Travel

1. **Galleon Sea Routes (Physical Scheduled Voyages):**
   - Towering ocean-going timber galleons, elven swan-prow vessels, and Goblin-retrofitted steam-brigs ply five major sea lanes across the **Sundered Sea**, **Emerald Strait**, **Ashen Crossing**, and **Frostbite Sound**.
   - Ships operate on live schedules (roughly every 12–18 minutes). Players physically board the rolling decks, trade stories beneath the silver reflection of **The Pale Crown**, spot surfacing **sea-serpents** and distant **leviathan whales**, and occasionally defend the railings from diving **storm-drakes**, **siren flights**, or Red-Sail Corsair skiffs.
   - **Major Deepwater Ports:** **Valenport** (Veridia), **Sylvaris** (Emerald Reach), **Cinderwick** (Ashen Archipelago), **Solkara** (Verdant Rim), and **Kraghold** (Frozen Crown).
2. **The Wizard Way-Spire Network (Arcane Ley-Line Rings):**
   - Erected during **Age II (The Silver Concord)**, these monumental carved-marble obelisk rings hum with pale sapphire ley-energy. Five primary spires have been re-ignited in the Frontier Age: **The Amber Riverlands** (Veridia), **The Eastern Bloodsteppe** (Veridia), **The Whispering Deepwood** (Emerald Reach), **The Soot-Glass Caldera** (Ashen Archipelago), and **The Glacial Spine** (Frozen Crown).
   - Wizards master group-teleportation spells anchored to each Spire and can carry their whole party. Travelers without a Wizard may also purchase costly single-use *Spire-Stones* from the **Way-Spire Keepers**—provided their faction standing permits passage.
   - A sixth Spire along **The Sundered Coast** stands sheared in half from the Moon-Sundering, crackling with wild star-ash arcs that shatter careless teleport spells.
3. **The Druid Star-Circle Network (Primal Megalith Rings):**
   - Moss-draped basalt henges aligned to the stars and **Sylvara** / **Mirelle**, always set in untamed wilderness clearings rather than walled cities: **Brambleford Vale** (Veridia), **The Ashen Marches** (Veridia), **Vael-Root** (Emerald Reach), **The Verdant Rim Jungles** (Ashen Archipelago), and **The Steam-Vent Valleys** (Frozen Crown).
   - Druids channel Star-Circle portals for parties, offering rapid access to wild hunting grounds and mid-to-late dungeons far from coastal ports.
4. **Mounted Overland Highways (Cobblestone Frontier Arteries):**
   - Following ancient Silver Concord stonework, Veridia's **King's Causeway**, the **Pineward Track**, the Emerald Reach's **Silver-Bark Road**, the **Rim Causeway**, and the northern **Rune-Road** connect capitals to frontier outposts.
   - **Horses** (bay chargers, armored destriers, dapple coursers, draught horses, and sturdy Halfling/Dwarf ponies) form the backbone of continental travel—complemented by iconic regional mounts earned through faction and reputation: **great tusked war-boars** of Grom-Vash, **silver-antlered forest stags** of Vael-Root, **armored mountain rams** of Khaz-Dûrn, **bioluminescent cavern-striders** of Nyx-Vael, **brass clockwork steam-striders** of Cinderwick, **crested ember-runners** of Solkara, and **shaggy frost-chargers** bred in Kraghold.
   - Highways remain dangerous after sunset: watchtower patrols pull back inside warm brazier light, bandits string tripwires across mist-shrouded bridges, and nocturnal terrors—from roaming **hill giants** to swooping **griffins** and **wraiths**—make night riding a genuine thrill.

---

## 2. Zone-by-Zone Gazetteer (30 Named Zones)

All **10 playable races** begin in a curated Level 1–10 homeland ecosystem with immediate access to trainers, guild halls, faction quests, and adjacent starter wilderness before converging onto continental highways and classic open dungeons.

---

### Continent I: Veridia — *The Sun-Lit Heartland* (10 Zones)

Veridia is Solvane's broadest temperate landmass: sun-warmed limestone ports in the west, misty pine highlands and rolling Halfling shires in the center, haunted peat fens and quarantined birch woods to the south, and sun-baked crimson badlands in the east.

![Veridia — The Sun-Lit Heartland overlooking Valenport and the coastal downs](./art/03_veridia_heartland_vista.jpg)

#### 1. Valenport & The Harbor Wards
* **Level Band:** Lv 1–5 *(Human Coastal Capital)*
* **Biome & Visual Signature:** Tiered white-limestone harbor citadel terraced above a misty turquoise bay. Warm amber harbor lanterns reflect off rain-slicked cobblestones at twilight beneath the sweeping silver arc of the Pale Crown. Towering wooden shipyard cranes, vaulted merchant arcades, and the golden-domed Dawnwarden Basilica dominate the skyline.
* **Key Landmarks:** The Grand Sea-Wall & Lighthouse of Solarius; The Dawnwarden Basilica (Paladin/Cleric bastion); The Exchange Wharf (galleon berths); The Undercroft Cisterns (smuggler/shadowknight whispers and Lv 1–4 sewer-slime, giant rat, and cellar-skeleton training).
* **Resident Factions & Threats:** **The Valenport Admiralty** & **Order of the Dawnwarden** (Bastion Accord—hostile to undisguised Umbrals, Orcs, and overt Shadow Pact followers). Local threats are limited to dockside cutpurses, giant wharf-rats, cellar oozes, and restless skeletons in sealed aqueduct drains.
* **Connections:** East to *Suncoast Downs*; Southeast coastal spur to *The Sundered Coast*; Galleon Docks to *Sylvaris*, *Cinderwick*, and *Kraghold*.

#### 2. Suncoast Downs
* **Level Band:** Lv 1–10 *(Human Coastal Starter)*
* **Biome & Visual Signature:** Sweeping golden barley terraces, windswept chalk sea-cliffs, cypress groves, and ivy-choked arches of a broken Silver Concord marble aqueduct. Warm sun-lit afternoons give way to silver-blue moonlit nights where cliff fog rolls inland and ancient stone barrows begin to whisper.
* **Key Landmarks:** The Broken Aqueduct; Millwright's Crossing (coach inn & horse stable); Beacon Hill Watchtower; The Old Mariner's Barrow (Lv 6–9 skeleton & grave-wisp camp); Sea-Cliff Roosts.
* **Resident Factions & Threats:** **Valenport Yeomanry** patrols the cobbles. Wild wolves, coastal harpies nesting on chalk ledges, Cliff-Bandit highwaymen, willful arcane wisps along the aqueduct ruins, and risen ivory-boned skeletons emerging from ancient barrows after sunset.
* **Connections:** West to *Valenport*; North to *Oakhaven & The Pineward March*; East to *The Amber Riverlands*; South to *The Sundered Coast*.

#### 3. Brambleford Vale
* **Level Band:** Lv 1–10 *(Halfling Capital & Starter Shire)*
* **Biome & Visual Signature:** Sun-dappled emerald clover hills, babbling trout streams crossed by mossy stone footbridges, circular oak doors set into flower-roofed hill-manors, cider orchards, and cozy hearth-smoke curling into golden afternoon air.
* **Key Landmarks:** The Great Mill of Brambleford (civic council & bustling tavern hub); The Cider-Press Commons; The Whispering Meadow (active **Druid Star-Circle**); Briar-Hollow Thicket (Lv 5–10 mischievous forest sprites, goblin scavengers, and giant thorn-boars).
* **Resident Factions & Threats:** **The Shire-Wardens of Brambleford** (cheerful, fiercely capable Halfling rangers and constables; Bastion Accord). Threats include orchard-raiding giant boars, briar-spriggans, wandering Redjaw gnoll scouts, giant snapping turtles in the mill-pond, and bog-stained skeletons creeping from an overgrown barrow-hill at night.
* **Connections:** East to *The Amber Riverlands*; North to *Oakhaven & The Pineward March*; **Druid Star-Circle** to *Vael-Root*, *The Ashen Marches*, *The Verdant Rim Jungles*, and *The Steam-Vent Valleys*.

#### 4. Oakhaven & The Pineward March
* **Level Band:** Lv 1–12 *(Human Frontier Capital & Starter)*
* **Biome & Visual Signature:** Towering old-growth ponderosa pines, granite crags veiled in cold morning mist, rushing salmon rivers, and a timber-and-fieldstone frontier palisade town ringed by stump-strewn logging clearings. Crisp alpine sunlight, woodsmoke, and roaring watch-fires after dusk.
* **Key Landmarks:** Fort Oakhaven (frontier garrison, rangers' lodge, horse breeders); The Pineward Watch-Road; Split-Tooth Ravine; **Entrance to Gnollcrag Warrens (Lv 8–16)** hollowed into the northern limestone tooth.
* **Resident Factions & Threats:** **The Pineward Rangers** & **Oakhaven Militia** (pragmatic frontier defenders; neutral-friendly to Verdant Compact and Bastion Accord). Threats include Redjaw Gnoll raiding packs, grizzlies, timber wolves, giant forest spiders, crag-nesting young griffins, and restless highland spirits.
* **Connections:** South to *Suncoast Downs* and *Brambleford Vale*; Southeast to *The Amber Riverlands*; Dungeon entrance to **Gnollcrag Warrens**.

#### 5. The Amber Riverlands
* **Level Band:** Lv 10–18 *(Central Crossroads Hub)*
* **Biome & Visual Signature:** Broad sunlit alluvial valley bisected by the slow, amber-gold River Valen. Weeping willows line ferry docks, merchant caravans rumble along the **King's Causeway**, and a gleaming **Wizard Way-Spire** rises from a terraced river island visible for miles.
* **Key Landmarks:** Three-Arches Toll Bridge; The Wayfarer's Rest (crossroads merchant hub, binding point, and inn); **The Veridia West Way-Spire**; Red-Briar Bandit Fort (Lv 13–18 outdoor camp); **Thornwall Estate (Lv 12–20)**, a haunted garden ruin on the terrace between the King's Causeway and the Valen west of the Wayfarer's Rest; The Griffin Crags (iconic Lv 28+ rare roaming **Apex Griffin** hazard that teaches low-levels to keep their eyes on the sky!).
* **Resident Factions & Threats:** **The Merchant Guild of Veridia** & **Way-Spire Keepers** (strictly neutral trade enclave welcoming most non-hostile travelers). Threats include organized Red-Briar highwaymen, giant river crocodiles, wandering Orcish outriders from the east, roaming **hill giants** straying down from the eastern hills, and river mist-wraiths at night.
* **Connections:** West to *Suncoast Downs* and *Brambleford Vale*; Northwest to *Oakhaven*; South to *Duskhollow Fen*; East to *The Eastern Bloodsteppe*; **Wizard Way-Spire** network; the open grounds of **Thornwall Estate**.

#### 6. Grom-Vash & The Red Crags
* **Level Band:** Lv 1–10 *(Orc Capital & Starter)*
* **Biome & Visual Signature:** Arid rust-red sandstone canyons and sun-scorched scrubland crowned by **Grom-Vash**—a brutalist fortress of stacked basalt blocks, iron-bound war-banners, bronze braziers, and terraced bone-totem dueling pits carved into a crimson mesa. Blazing orange sunsets and crystalline desert-star nights.
* **Key Landmarks:** The Iron-Tusk Arena (warrior/shaman training pit); Hall of the Blood-Chant; The Ash-Well Cisterns; Hyena Gulch & Red-Scrub Flats (Lv 1–9 starter hunting grounds).
* **Resident Factions & Threats:** **The Iron-Tusk Clans** (proud, honor-bound Orcish war-clans loosely aligned with the Shadow Pact and fiercely wary of Valenport; respect strength above diplomacy). Starter threats include giant canyon scorpions, pack hyenas, tusked warthogs, canyon-drake hatchlings, rival exiled Blood-Fang raiders, and sun-bleached skeletons guarding ancient canyon cairns.
* **Connections:** West and South into *The Eastern Bloodsteppe*.

#### 7. The Eastern Bloodsteppe
* **Level Band:** Lv 10–22 *(Orcish Badlands & Contested Frontier)*
* **Biome & Visual Signature:** Vast wind-scoured red-ochre steppe broken by flat-topped mesas, dry arroyos, swirling dust devils, and cyclopean weathered stone monoliths left over from Age I. Sparse thorn-acacias cast razor-sharp shadows beneath a scorching sky.
* **Key Landmarks:** **The Bloodsteppe Way-Spire** (half-buried in red sand, patrolled by Orcish warlocks and neutral Keepers); The Shattered Pillar of Korrath; Nomad Caravan Oasis; Bone-Cairn Ridge (Lv 16–22 **stone basilisks**, **manticores**, and roving **cyclops** brutes).
* **Resident Factions & Threats:** **Iron-Tusk Outriders** clashing with hostile **Blood-Fang Exiles**. Threats include desert lions, petrifying mesa basilisks, scorpion-tailed manticores, dust-devils (air elementals), hill giants, and aggressive Valenport bounty-hunters.
* **Connections:** Northeast to *Grom-Vash & The Red Crags*; West to *The Amber Riverlands*; Southwest to *The Ashen Marches*; **Wizard Way-Spire** network.

#### 8. Duskhollow Fen
* **Level Band:** Lv 14–26 *(Rain-Slicked Haunted Barony)*
* **Biome & Visual Signature:** Perpetual overcast drizzle, ankle-deep dark peat bogs, gnarled bald-cypress trees dripping Spanish moss, and half-sunken stone manor walls. Dynamic rain-slicked reflections, rolling low-lying mist, and eerie pale green marsh-lights floating above sinkholes after nightfall.
* **Key Landmarks:** The Drowned Causeway; Hanging-Tree Crossroads (watch-camp of Dawnwarden witch-hunters); The Sunken Village of Vane's Crossing; **Crag Approach to Duskhollow Keep (Lv 15–26)** brooding above the bog.
* **Resident Factions & Threats:** **The Dawnwarden Inquisitors** (fortified northern camp). The fen teems with bog-rotted skeletons, marsh-trolls, venomous swamp hydras (young), will-o'-the-wisps, spectral warhounds, and cursed knights loyal to the dead Baron Vane.
* **Connections:** North to *The Amber Riverlands*; East to *The Ashen Marches*; West to *The Sundered Coast*; Dungeon entrance to **Duskhollow Keep**.

#### 9. The Ashen Marches
* **Level Band:** Lv 20–34 *(Quarantined Blighted Heartland)*
* **Biome & Visual Signature:** Once-fertile silver-birch forests now dusted in pale lunar star-ash and soot from smoking quarantine pyres. Sickly amber fog clings to hollow trunks, warning bells toll from iron-barred roadblocks, and dark-coated **Plague Doctors** in bronze-beaked masks patrol silent villages.
* **Key Landmarks:** The Iron Quarantine Wall (manned by Valenport quarantine knights & neutral apothecaries); The Pyre-Fields of Ashbury; **The Blight-Edged Star-Circle** (tended by desperate Druids fighting the rot); **Gates of The Blighted Abbey of Saint Veyn (Lv 22–34)**.
* **Resident Factions & Threats:** **The Quarantine Wardens** vs. **The Order of the Weeping Censer** (corrupted Plague Doctors). Threats include blight-twisted dire beasts, shambling spore-abominations, ash-gargoyles perched on burned bell-towers, frantic cultist apothecaries, crypt undead, and volatile star-ash wraiths.
* **Connections:** West to *Duskhollow Fen*; North to *The Eastern Bloodsteppe*; **Druid Star-Circle** network; Dungeon entrance to **The Blighted Abbey of Saint Veyn**.

#### 10. The Sundered Coast & Shattered Shoals
* **Level Band:** Lv 36–50 *(Cataclysm Sea-Cliff & Reef Zone)*
* **Biome & Visual Signature:** Dramatic basalt and white-marble sea-cliffs sheared clean by the Moon-Sundering tsunami. Colossal toppled Silver Concord columns jut from violent turquoise surf, half a shattered Way-Spire sparks erratically against storm clouds, and fallen star-ash glows pale violet along wet tidal flats at night.
* **Key Landmarks:** The Sheared Spire (inactive arcane hazard); Wreck of the *Silver Sovereign*; Siren's Arch; The Tidal Causeway (accessible at low tide or via water-breathing/skiff); **Submerged Air-Lock Entry to Vault of the Pale Conclave (Lv 42–52)**.
* **Resident Factions & Threats:** **Arcane Scholars of Mirelle** (cliffside expedition camp). Threats include storm-tossed sea elementals, coral-armored **kraken-spawn**, **siren songstresses**, coastal **sea-drakes**, gilded Silver Concord skeletal sentinels, and rogue Shadow Pact treasure-hunters.
* **Connections:** North to *Valenport* and *Suncoast Downs*; East to *Duskhollow Fen*; Dungeon entrance to **Vault of the Pale Conclave**.

---

### Continent II: The Emerald Reach & The Under-Roots (9 Zones)

The Emerald Reach is Solvane's supreme showcase of **seamless vertical world design**: gleaming alabaster coastal spires and 100-meter cathedral redwoods bathed in golden volumetric sunbeams above, iron-rich dwarven peaks to the northeast, and a breathtaking subterranean abyss of glowing fungal seas, alien cavern horrors, and obsidian Umbral cities hundreds of meters below.

![The Emerald Reach plunging vertically into the bioluminescent Under-Roots](./art/04_emerald_reach_underroots.jpg)

#### 11. Sylvaris & The Alabaster Spires
* **Level Band:** Lv 1–8 *(Elf Capital & Harbor-Spire)*
* **Biome & Visual Signature:** Graceful, fluted white-marble towers grown organically alongside colossal silver-barked elven trees overlooking an emerald cliff-bay. Delicate vaulted bridges, stained-glass observatories, manicured coastal glades, and high-masted swan-prow galleons anchored beneath waterfalls.
* **Key Landmarks:** The Spire of the Star-Weaver (Enchanter/Wizard/Ranger academy); The Moon-Tide Harbor (galleon docks); The Silver-Bark Terrace; Glade of Fallen Leaves (Lv 1–8 starter wilds with rogue fey-sprites, forest lynxes, crystal-winged pixie tricksters, and ruined pavilion skeletons).
* **Resident Factions & Threats:** **The High Council of Sylvaris** (Bastion Accord—aloof, deeply distrustful of Umbrals, Orcs, and Goblins; openly welcoming to Elves, Sylvans, Humans, and Dwarves). Starter threats include corrupted fey-wisps, wild forest cats, enchanted thorn-vines, and coastal poachers.
* **Connections:** East to *The Whispering Deepwood*; North canopy road to *Vael-Root*; Galleon Docks to *Valenport*, *Solkara*, and *Kraghold*.

#### 12. Vael-Root & The Golden Canopy
* **Level Band:** Lv 1–10 *(Sylvan Capital & Starter Canopy)*
* **Biome & Visual Signature:** A living city woven directly into the colossal upper crowns of cathedral redwoods 60–90 meters above the forest floor. Golden volumetric sunbeams pierce emerald and autumn-amber foliage, suspended rope-and-living-root walkways sway gently, and sap-glowing lanterns illuminate bark-carved pavilions.
* **Key Landmarks:** The Heart-Bough Sanctuary (shrine of **Sylvara**); The Seasonal Loom (Sylvan Druid/Ranger trainers); **The Canopy Star-Circle** (grown atop a flattened ancient redwood crown); Lower Bough Trails (Lv 1–10 canopy hornets, mossy bark-crawlers, wild forest bucks, and sap-leeching fey-moths).
* **Resident Factions & Threats:** **The Singers of the Deep Root** (Verdant Compact—peaceful guardians of the canopy who fiercely oppose reckless fire-magic, logging, and Under-Roots corruption). Threats include canopy-stalking shadow-pumas, web-spinning bough-spiders, and blighted dryad-kin.
* **Connections:** South/Downward spiral ramps to *The Whispering Deepwood*; West canopy bridge to *Sylvaris*; **Druid Star-Circle** network.

#### 13. The Whispering Deepwood
* **Level Band:** Lv 8–18 *(Ancient Forest Floor Crossroads)*
* **Biome & Visual Signature:** Cathedral-dim forest floor beneath miles of interlocking redwood boughs. Giant ferns, moss-carpeted Silver Concord stone shrines, emerald shafts of noon sunlight, crystal cascades, and drifting golden pollen. At night, bioluminescent moss faintly lights the trails while ancient shadows stir.
* **Key Landmarks:** **The Deepwood Way-Spire** (ancient overgrown stone ring in a sun-dappled clearing); The Moss-Pavilion of Mirelle; Ranger's Watch-Tree (crossroads camp); The Dryad's Pool.
* **Resident Factions & Threats:** **Wardens of the Reach** (joint Elf/Sylvan patrols). Threats include black bears, forest panthers, rogue Goblin timber-scavengers, territorial **unicorn-stags** (sacred—slaying ruins Sylvara faction!), **corrupted treants**, **woodland dryads**, and giant stag-beetles.
* **Connections:** West to *Sylvaris*; Upward/North to *Vael-Root*; Northeast to *Khaz-Dûrn & The Ironspine Gate*; South to *The Chasm of Falling Roots*; **Wizard Way-Spire** network.

#### 14. Khaz-Dûrn & The Ironspine Gate
* **Level Band:** Lv 1–10 *(Dwarf Capital & Mountain Starter)*
* **Biome & Visual Signature:** Monumental geometric granite bastions hewn directly into the flank of Mount Ironspine. Colossal bronze braziers flank hammer-carved gates, meltwater waterfalls power roaring forge-wheels, and alpine meadows of purple heather and hardy pine stretch below snowy summits.
* **Key Landmarks:** The Great Gate of Khaz-Dûrn; The Anvil-Square & Ale-Vaults (blacksmithing, warrior/cleric/paladin halls); The Geothermal Smeltery; Goat-Crag Meadows (Lv 1–10 starter slopes with crag-wolves, giant alpine badgers, wild mountain rams, and scouting goblin sappers).
* **Resident Factions & Threats:** **The High Thanes of Khaz-Dûrn** (Bastion Accord—staunch allies of Valenport and Sylvaris, bitter enemies of Orcs, Goblins, and Umbrals). Starter threats include tunneling **kobold-kin** scavengers, snow-wolves, aggressive rock-elemental pebbles, and goblin miners.
* **Connections:** Southwest downhill road to *The Whispering Deepwood*; East mountain pass to *The Ironspine Highlands*.

#### 15. The Ironspine Highlands
* **Level Band:** Lv 14–28 *(Dwarven Mountain Frontier)*
* **Biome & Visual Signature:** Dramatic alpine switchbacks, stone-arch bridges spanning dizzying river gorges, abandoned dwarven ore-hoists, slate scree slopes, and roaring glacial cascades. Crisp high-altitude lighting with sudden snow squalls rolling off the Ironspine peaks.
* **Key Landmarks:** Stone-Bridge Garrison (Dwarven outpost); The Old Quarry Tramway; Red-Crag Raider Camp (Lv 16–22 Orcish & Goblin war-party stronghold); **Collapsed Foundry Shafts to The Sunken Forge of Bel-Khaz (Lv 18–30)**.
* **Resident Factions & Threats:** **The Ironspine Delvers** (Dwarven prospectors and engineers). Threats include mountain **wyverns**, stone **gargoyles**, hostile Goblin scrap-gangs, Orcish mountain raiders, **crag-trolls**, and rogue granite elementals.
* **Connections:** West to *Khaz-Dûrn & The Ironspine Gate*; South high trail to *The Chasm of Falling Roots*; Dungeon entrance to **The Sunken Forge of Bel-Khaz**.

#### 16. The Chasm of Falling Roots
* **Level Band:** Lv 22–36 *(Vertical Surface-to-Under-Roots Threshold)*
* **Biome & Visual Signature:** One of Solvane's signature landmarks: a staggering 400-meter-deep limestone sinkhole where titanic redwood roots plunge past cascading waterfalls out of warm golden daylight into cold teal bioluminescent subterranean fog. Hanging timber winch-lifts and carved spiral cliff-paths wind down the sheer rock walls.
* **Key Landmarks:** Canopy-Rim Lookout (Elf/Sylvan watch-post guarding against Under-Roots incursions); The Three Cascading Falls; The Winch-Lift Landings; **Yawning Gorge into The Root-Maw Abyss (Lv 25–38)**.
* **Resident Factions & Threats:** **The Rim-Watch** (surface wardens) clashing constantly with **House Drath Shadow-Scouts** (Umbral raiders ascending from below). Threats include cliff-nesting **giant rocs**, hanging root-tendril horrors, vampiric cavern-bats, Umbral shadow-assassins, and luminous web-lurkers.
* **Connections:** North to *The Whispering Deepwood*; Northeast to *The Ironspine Highlands*; Bottom Descent to *The Luminous Mycelium Sea*; Dungeon entrance to **The Root-Maw Abyss**.

#### 17. Nyx-Vael & The Obsidian Terraces
* **Level Band:** Lv 1–10 *(Umbral Capital & Under-Roots Starter)*
* **Biome & Visual Signature:** A breathtaking subterranean metropolis of razor-sharp obsidian spires and terraced basalt bridges rising over a pitch-black abyss. Illuminated entirely by glowing amethyst shadow-vein braziers, drifting cyan fungal spores, and pale subdermal luminescence—casting razor-sharp violet and teal silhouettes through deep cavern mist.
* **Key Landmarks:** The Spire of Nyssara (Shadowknight/Rogue/Necromancer/Enchanter sanctums); The Obsidian Bazaar; The Fungal Terraces (Umbral farms); The Whispering Tunnels (Lv 1–10 starter caves with blind cave-stalkers, bioluminescent tunnel-beetles, rebellious shadow-thralls, and animated tomb-skeletons).
* **Resident Factions & Threats:** **The Shadow Houses of Nyx-Vael** (core pillar of the Shadow Pact—utterly hostile to surface Bastion Accord races unless disguised or deeply redeemed; fractious noble houses vying for favor under **Nyssara** and **Malakor**). Starter threats include venomous cave-wyrms, fungal oozes, and rival house cutthroats.
* **Connections:** North cavern highway to *The Luminous Mycelium Sea*; East deep rift to *The Deep Basalt Caverns*.

#### 18. The Luminous Mycelium Sea
* **Level Band:** Lv 12–26 *(Subterranean Fungal Cavern)*
* **Biome & Visual Signature:** A vast vaulted cavern miles wide containing a mirror-still subterranean sea surrounded by 30-meter-tall glowing teal and violet mushroom forests. Phosphorescent algae ripples beneath flat-bottomed obsidian skiffs, and ancient stone causeways link fungal islands.
* **Key Landmarks:** Port Shimmer-Cap (Umbral skiff docks & neutral black-market smuggler cove); The Hanging Stalactite Bridge; Sunken Temple of the Hollow King (Lv 18–25 necromantic cultists & spectral knights); Ascent Cavern toward *The Chasm of Falling Roots*.
* **Resident Factions & Threats:** **The Ferrymen of the Dark Sea** (neutral-evil smugglers who trade quietly with Cinderwick Goblins). Threats include translucent **crystal-shelled cave-crabs**, blind **abyssal hydras**, psychic **spore-drifters**, roaming Umbral slavers, and prowling **shadow-panthers** (displacer-like cavern stalkers).
* **Connections:** South to *Nyx-Vael & The Obsidian Terraces*; Upward/North to *The Chasm of Falling Roots*; East to *The Deep Basalt Caverns*.

#### 19. The Deep Basalt Caverns
* **Level Band:** Lv 26–40 *(Deep Under-Roots Geothermal Wilds)*
* **Biome & Visual Signature:** Crushing geological scale where subterranean lava rivers slash glowing orange scars across wet black basalt columns. Steam vents hiss into cavernous vaults, and forgotten Age II Dwarven and Silver Concord bunkers lie half-melted in hardened magma flows.
* **Key Landmarks:** The Magma-Span Bridge; Vault of the Buried Hammer (ancient Age II ruin); The Brimstone Fissures; Lower Back-Tunnel Exit from **The Root-Maw Abyss**; The Smugglers' Sea-Cave (secret high-level underwater tunnel rumored to surface near the Sundered Sea).
* **Resident Factions & Threats:** **Exiled Umbral Warlocks** and **Deep-Earth Cultists of Malakor**. Threats include magma elementals, tunneling **obsidian sand-wurms**, ash-charred skeletal vault guardians, **deep-earth gorgons**, lava-drakes, and banished Stoneborn outcasts.
* **Connections:** West to *The Luminous Mycelium Sea* and *Nyx-Vael*; Vertical shaft to **The Root-Maw Abyss**.

---

### Continent III: The Ashen Archipelago & Verdant Rim (6 Zones)

A fractured volcanic island chain and lush tropical rim south of the Sundered Sea, defined by stark visual contrast: wet black basalt, smoking caldera peaks, roaring jungle waterfalls, steam-belching Goblin ingenuity, proud Drakeborn sandstone citadels, and sunken reptilian ruins beneath emerald planar rifts.

![The Ashen Archipelago & Verdant Rim beneath a smoking caldera and Veil-Tear](./art/05_ashen_archipelago_ruins.jpg)

#### 20. Cinderwick & The Brass Quays
* **Level Band:** Lv 1–10 *(Goblin Capital & Starter Island)*
* **Biome & Visual Signature:** A glorious, chaotic vertical port city wedged into the amphitheater of a smoking volcanic caldera. Riveted brass steam-pipes, creaking rope-lifts, rickety multi-story workshops hanging over boiling tidepools, amber alchemical streetlamps, and soot-stained sails crowding the docks.
* **Key Landmarks:** The Great Steam-Crane & Brass Quays (major intercontinental galleon hub); The Tinker's Guildhall & Boom-Yard; Salvage Beach & Basalt Tidepools (Lv 1–10 starter hunting: armored volcanic crabs, runaway clockwork clankers, ash-iguanas, and beach-combing corsairs); **Sealed Sewer Grates to Cinderwick Under-Vaults (Lv 28–40)**.
* **Resident Factions & Threats:** **The Cinderwick Trade Cartels** (profit-driven Goblin syndicates—pragmatically neutral, willing to sell weapons and passage to *anyone* whose coin doesn't melt, including Umbrals and Orcs, though rival cartels wage constant street-level sabotage).
* **Connections:** Caldera Ferry to *Solkara & The Ember Terraces*; Galleon Docks to *Valenport*; Hidden underwater/sewer entries to **Cinderwick Under-Vaults**.

#### 21. Solkara & The Ember Terraces
* **Level Band:** Lv 1–10 *(Drakeborn Capital & Starter Rim)*
* **Biome & Visual Signature:** Monumental stepped plazas of crimson sandstone and polished black basalt climbing a coastal volcano ridge. Broad sun-warmed dueling courts, open-air fire-braziers roaring with draconic flame, bronze dragon-head fountains, and emerald jungle fronds cascading over golden-lit cliff terraces.
* **Key Landmarks:** The Spire of the First Flame (Drakeborn warrior, fire-caller/wizard, and paladin halls); The Scale-Court Harbor (galleon pier); The Sun-Terrace Proving Grounds; Jungle Verge & Warm-Spring Cliffs (Lv 1–10 starter hunting: crested jungle raptors, giant cobras, ember-salamanders, and aggressive Scale-Kin scavengers).
* **Resident Factions & Threats:** **The Ember-Blood Houses of Solkara** (proud, disciplined Drakeborn descendants who reject the fanatical Scale-Kin cults; respectful of honor and martial prowess, neutral-cordial with both Bastion Accord and Verdant Compact).
* **Connections:** Inland via the Rim Causeway to *The Verdant Rim Jungles*; Caldera Ferry to *Cinderwick*; Galleon Docks to *Sylvaris*.

#### 22. The Verdant Rim Jungles
* **Level Band:** Lv 10–24 *(Tropical Rain-Forest Frontier)*
* **Biome & Visual Signature:** Steaming emerald rainforest draping steep volcanic valleys. Monsoon showers drench giant broad-leaf ferns, mossy draconic statues peer through hanging lianas, and luminous tropical birds burst from sunlit canopy gaps above rushing turquoise rivers.
* **Key Landmarks:** **The Caldera-Lip Star-Circle** (overgrown Druid stone ring overlooking the steaming jungle canopy); The Sunken Aqueduct Falls; Watch-Camp Ember (Drakeborn forward garrison); Temple of the Coiled Vine (Lv 16–24 outdoor Scale-Kin ruin).
* **Resident Factions & Threats:** **Drakeborn Rim-Rangers** patrolling the Rim Causeway. Threats include **feathered jungle wyverns**, giant anacondas, venomous **thorn-shamblers** (carnivorous plant horrors), river crocodiles, and territorial **Scale-Kin** hunting bands using poisoned darts.
* **Connections:** Coast/West to *Solkara*; North to *The Soot-Glass Caldera*; East to *The Emerald Reef & Sea-Cliffs*; South into *The Veil-Scarred Basin*; **Druid Star-Circle** network.

#### 23. The Soot-Glass Caldera
* **Level Band:** Lv 20–34 *(Active Volcanic Wastes)*
* **Biome & Visual Signature:** Stark alien beauty: shimmering black obsidian sandfields, jagged basalt spires, billowing yellow sulfur fumaroles, glowing lava-tubes, and perpetual warm ash-haze glowing blood-orange at sunset.
* **Key Landmarks:** **The Caldera Way-Spire** (perched atop three hexagonal basalt pillars bridged by Goblin iron walkways); Drill-Site Nine (Goblin cartel geothermal mining camp constantly under elemental siege); The Glass-Lava Lake; Scorched Obsidian Ruins (Lv 26–34 ash-charred skeletons & cinder-drakes).
* **Resident Factions & Threats:** **Cinderwick Prospectors** & **Way-Spire Keepers**. Threats include **cinder-phoenixes**, magma and flame elementals, **obsidian golems**, ash-winged wyverns, rogue Goblin demolitions gangs, and fire-maddened elementalists.
* **Connections:** South to *The Verdant Rim Jungles*; East coast trail to *The Emerald Reef & Sea-Cliffs*; **Wizard Way-Spire** network.

#### 24. The Emerald Reef & Sea-Cliffs
* **Level Band:** Lv 26–38 *(Cliffside Arcane Ruins & Corsair Coves)*
* **Biome & Visual Signature:** Sheer 150-meter volcanic sea-cliffs crowned by the shattered, ivy-draped towers of an Age II Silver Concord Arcane College. Far below, turquoise coral reefs, sun-bleached shipwrecks, and hidden sea-caves shelter pirate coves.
* **Key Landmarks:** The Ruined College of the Tide (Lv 28–36 arcane **spell-constructs**, skeletal arch-scholars, and bound **storm-djinn**); Cutthroat Cove (smuggler harbor); The Reef-Spire Lighthouse; **Tidal Sea-Gate to Cinderwick Under-Vaults (Lv 28–40)**.
* **Resident Factions & Threats:** **The Red-Sail Corsairs** (pirate faction hostile to lawful vessels, grudgingly tolerant of rogues and smugglers). Threats include **reef-leviathans**, cliff **harpies**, storm-hawks, corsair boarding crews, and unstable Silver Concord ward-golems.
* **Connections:** West to *The Verdant Rim Jungles* and *The Soot-Glass Caldera*; Sea-Gate entry to **Cinderwick Under-Vaults**.

#### 25. The Veil-Scarred Basin
* **Level Band:** Lv 34–48 *(Planar Jungle Heart)*
* **Biome & Visual Signature:** High-contrast volcanic rainforest basin dominated by an active overhead **Veil-Tear**—a jagged, shimmering emerald planar rift fracturing storm clouds and bathing wet dragon-carved basalt and plunging waterfalls in eerie green lightning. Constant tropical rain, rising volcanic ash haze, and floating planar embers.
* **Key Landmarks:** Forward Camp Solkara (besieged Drakeborn expedition trying to contain the rift); The Seven-Fanged Bridge; The Blood-Altar Terraces (Lv 36–44 Scale-Kin fanatic camps); **Waterfall Forecourt of the Ziggurat of the Shattered Fang (Lv 35–48)**.
* **Resident Factions & Threats:** **The Vanguard of Solkara** vs. **The Shattered Fang Cult** (fanatical Scale-Kin warlocks channeling Veil-Tear energy). Threats include planar-mutated **emerald basilisks**, **Veil-stalkers** (phasing planar predators), **rift-elementals**, Scale-Kin blood-priests, and corrupted jungle drakes.
* **Connections:** North to *The Verdant Rim Jungles*; Dungeon entrance to **Ziggurat of the Shattered Fang**.

---

### Continent IV: The Frozen Crown (5 Zones)

An awe-inspiring northern frontier of subsurface-lit glacial canyons, aurora-drenched skies, geothermal hot-spring oases, and storm-lashed fjords. Home to the mortal **Giantkin** along its livable South Rim—and the ancient, simmering battleground between the primordial **Stoneborn Giants** and **Scalebound Elder Dragons** across its brutal northern expanse.

![The Frozen Crown — Glacial fjords of the Elder War](./art/06_frozen_crown_elder_war.jpg)

#### 26. Kraghold & The South Rim Fjord
* **Level Band:** Lv 1–12 *(Giantkin Capital & Starter Fjord)*
* **Biome & Visual Signature:** A monumental timber-and-granite hall-city built to 3-meter Giantkin proportions overlooking a dramatic ice-free fjord fed by volcanic hot springs. Steam rises gently off black pebble beaches into crisp sub-arctic twilight, bronze whale-oil lamps glow beneath carved wolf-and-mountain lintels, and snow-dusted pines climb the fjord cliffs.
* **Key Landmarks:** The Great Hearth of Kraghold (Giantkin warrior, shaman, and ranger mead-hall); The Warm-Water Wharf (southern galleon terminus); The Standing Stones of Korrath; Fjord-Rim Tundra (Lv 1–12 starter hunting: frost-wolves, tundra elk, ice-bears, coastal walrus-bulls, and scavenging ice-goblin/orc reavers).
* **Resident Factions & Threats:** **The Hearth-Clans of Kraghold** (mortal Giantkin—proud, slow to anger, fiercely independent of the tyrannical primordial Stoneborn Giants; broadly neutral-friendly toward Verdant Compact and Bastion Accord visitors who show respect).
* **Connections:** North along the Rune-Road into *The Steam-Vent Valleys*; Galleon Docks to *Valenport* and *Sylvaris*.

#### 27. The Steam-Vent Valleys
* **Level Band:** Lv 12–28 *(Lower Basin)* & Lv 35–45 *(Northern Glacier Shelf)*
* **Biome & Visual Signature:** Surreal geothermal wonderland where boiling turquoise geysers and mineral terraces carve emerald-moss valleys directly out of surrounding ice fields. Thick warm mist meets freezing wind, creating shimmering ice-crystal trees and rainbow halos beneath northern sunbeams.
* **Key Landmarks:** **The Aurora Star-Circle** (Druid megaliths warmed by a natural hot spring); Mammoth Graveyard (Lv 15–24 **woolly mammoths**, **frost-trolls**, and scavenging snow-leopards); The Sulfur Basin Outpost (Kraghold hunters' camp); Ice-Fang Ridge (Lv 35–45 northern shelf patrolled by young **frost-drakes**, **snow-griffins**, and Stoneborn scouts).
* **Resident Factions & Threats:** **Kraghold Mammoth-Hunters** & **Northern Druids of Sylvara**. Threats scale geographically from southern tundra wolves, shaggy mammoths, and steam-oozes (Lv 12–28) to northern ice elementals, frost-wyverns, and hostile Stoneborn outriders (Lv 35–45).
* **Connections:** South to *Kraghold & The South Rim Fjord*; North through Ice-Fang Pass to *The Glacial Spine & Rune-Road*; **Druid Star-Circle** network.

#### 28. The Glacial Spine & Rune-Road
* **Level Band:** Lv 38–48 *(High-Level Ice Canyon)*
* **Biome & Visual Signature:** Sheer 200-meter walls of translucent sapphire glacial ice glowing with subsurface scattering, howling horizontal spindrift snow, and colossal half-buried Stoneborn runic way-markers guiding travelers north. At night, restrained emerald and violet auroras shimmer across the canyon walls.
* **Key Landmarks:** **The Frozen Crown Way-Spire** (sheltered in an ice-carved alcove kept thawed by arcane braziers); The Shattered Bridge of Age I (frozen relics of the First Sculpting); Skirmish Flats (dynamic roving patrols where Stoneborn Giant shock-troops and Scalebound Wyrm-flights battle in real time).
* **Resident Factions & Threats:** **Stoneborn Vanguard** vs. **Scalebound Wyrm-Scouts** (killing either faction visibly alters your standing with the other—the opening threshold of Solvane's endgame Elder War faction choice). Also haunted by **glacier-golems**, **ice-wraiths**, **dire polar bears**, and frozen ancient warriors encased in living rime.
* **Connections:** South to *The Steam-Vent Valleys*; North to *The Sundered Fjord*; **Wizard Way-Spire** network.

#### 29. The Sundered Fjord (Elder Battleground)
* **Level Band:** Lv 45–56 *(Endgame Staging Zone)*
* **Biome & Visual Signature:** The iconic panoramic battlefield of the Frozen Crown: a wind-scoured, aurora-lit glacial chasm dividing cyclopean runic **Stoneborn Giant** fortress walls—blazing with roaring furnace-braziers—on the western cliff from frost-scarred basalt roosts of the **Scalebound Dragons** on the eastern crags.
* **Key Landmarks:** The Giant's Causeway & Brazier-Gate (**direct approach to Hall of the Frost-Thane [Lv 48–58]**); The Dragon-Bone Glacier (site of an Age I colossus kill); Camp Star-Ash (neutral veteran expedition shelter); The Frozen Ascent Trail toward *The Aurora Peaks*.
* **Resident Factions & Threats:** **The Stoneborn Thanes** & **The Scalebound Broods** (endgame opposing Elder factions; players aligned with one may safely walk near their staging camps while assaulting the other). Constant high-level patrols of 6-meter Frost Giants, **mammoth-mounted Stoneborn war-riders**, **storm-drakes**, and **rimelight elementals**.
* **Connections:** South to *The Glacial Spine & Rune-Road*; Northeast high pass to *The Aurora Peaks & Crown-Rim*; Pinnacle Dungeon entrance to **Hall of the Frost-Thane**.

#### 30. The Aurora Peaks & Crown-Rim
* **Level Band:** Lv 50–60 *(Apex Alpine & Planar Threshold)*
* **Biome & Visual Signature:** The jagged roof of Solvane. Razor-thin ice bridges span bottomless cloud-filled chasms directly beneath the brightest, widest sweep of **The Pale Crown**. Falling star-ash glitters like diamond dust in the freezing gale, and thin silver-violet **Veil-Tears** crackle along obsidian summits, whispering of **The Outer Veils**.
* **Key Landmarks:** The Star-Ash Ridge (endgame Epic Relic harvest site); The Shimmering Veil-Gate (dormant planar portal leading to the level-60 Outer Veil pinnacle delves); **The Wind-Bridge Approach to Sky-Roost of Vaelryx (Lv 52–60)**.
* **Resident Factions & Threats:** **Scalebound Elder Broods** & loyal **Drakeborn Honor-Guard**, alongside hostile **planar Veil-heralds** leaking through the summit Veil-Tears, **crystal-winged wyrms**, storm-giants attempting to scale the peaks, and **star-ash phoenixes**.
* **Connections:** Southwest descent to *The Sundered Fjord*; Pinnacle Dungeon entrance to **Sky-Roost of Vaelryx**; Planar Threshold to **The Outer Veils (Lv 60, endgame)**.

---

### Quick Reference: Playable Race Starting Paths (Lv 1–10)

| # | Playable Race | Capital City | Starting Zone (Lv 1–10) | Continent | Primary Early Highway / Next Zone |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | **Human** | **Valenport** / **Oakhaven** | *Suncoast Downs* / *Pineward March* | Veridia | *The Amber Riverlands* / **Gnollcrag Warrens** |
| 2 | **Halfling** | **Brambleford** | *Brambleford Vale* | Veridia | *The Amber Riverlands* / **Gnollcrag Warrens** |
| 3 | **Orc** | **Grom-Vash** | *Grom-Vash & The Red Crags* | Veridia | *The Eastern Bloodsteppe* -> *Amber Riverlands* |
| 4 | **Elf** | **Sylvaris** | *Sylvaris & The Alabaster Spires* | Emerald Reach | *The Whispering Deepwood* |
| 5 | **Sylvan** | **Vael-Root** | *Vael-Root & The Golden Canopy* | Emerald Reach | *The Whispering Deepwood* |
| 6 | **Dwarf** | **Khaz-Dûrn** | *Khaz-Dûrn & The Ironspine Gate* | Emerald Reach | *The Ironspine Highlands* / **Sunken Forge** |
| 7 | **Umbral** | **Nyx-Vael** | *Nyx-Vael & The Obsidian Terraces* | Under-Roots | *The Luminous Mycelium Sea* -> **Root-Maw Abyss** |
| 8 | **Goblin** | **Cinderwick** | *Cinderwick & The Brass Quays* | Ashen Archipelago | Ferry to *Solkara* -> *Verdant Rim Jungles* |
| 9 | **Drakeborn** | **Solkara** | *Solkara & The Ember Terraces* | Ashen Archipelago | *The Verdant Rim Jungles* -> *Soot-Glass Caldera* |
| 10 | **Giantkin** | **Kraghold** | *Kraghold & The South Rim Fjord* | Frozen Crown | *Steam-Vent Valleys* or Galleon south to Veridia/Reach |

---

## 3. The Ten Signature Open Dungeons

> **Data (0.024):** `data/bestiary.json` owns every zone's band, every dungeon's wings, the creatures that live there (level, rank, faction, loot lineage) and the named bosses with their abilities and phases (CMB-22, AI-08, AI-11, AI-12). The last named of each dungeon is a Boss, the others Veterans; King Torvald and Vaelryx are Sovereigns.

Every dungeon below is **part of the open world** (no separate instance and no loading screen at the door), designed in the classic *EverQuest* tradition: multiple distinct camps operating simultaneously, vertical architecture with shortcuts and drop-downs, social aggro and crowd-control puzzles, meaningful faction shifts, and dramatic environmental storytelling.

> [!IMPORTANT]
> **Solo & Small-Group First (1–4 Players) + Procedural Loot:** Every dungeon and apex citadel in v1.0 is scaled for **2–4 player small groups at-level OR solo adventurers** (tackling outer camps at-level, and returning **~3–6 levels higher** with strong procedural gear, preparation, and class mastery to conquer deep wings and apex named bosses). There are **no mandatory 6-player fellowships and no raids**. Named bosses do not use rigid fixed drop tables: every boss draws from the **Loom-Forged Procedural Loot Engine** ([Chapter 06](./06_classes_abilities_and_procedural_loot.md)), awarding **biome-biased procedural treasures** alongside named **Seeded Relic Templates** (archetype blueprints with randomized procedural rolls) and faction/crafting reagents.

---

### 1. Gnollcrag Warrens
* **Level Band:** Lv 8–16 *(Solo at-level outer / +3–6 Lv deep; 1–4 Player Small-Group at-level)* | **Region:** Veridia (*Oakhaven & The Pineward March*)
* **Lore History:** Originally an Age II Silver Concord signal-tower and limestone water-cistern guarding the northern timber pass, the site was abandoned after the Moon-Sundering. Three generations ago, the savage **Redjaw Gnoll Pack** tunneled deep beneath the ruined watchtower, expanding its cisterns into a sprawling, reeking warren from which they raid Oakhaven's logging camps and Brambleford's northern orchards.
* **Architectural Layout & Vertical Wings:** Classic spiraling vertical pit-dungeon with several camps per level, built for a soloist or a 1–4 player party:
  1. *The Timber Palisade & Rope-Bridge (Lv 8–10):* Open-air crag entrance guarded by gnoll sentries and chained war-hyenas; iconic choke point for "TRAIN TO ZONE!" sprints.
  2. *The Spiral Watch-Shaft (Lv 10–12):* A descending circular stone ramp wrapping around a 40-meter central light-shaft, riddled with side-burrows and rope-ladders.
  3. *The Flooded Cistern & Brewer's Pit (Lv 11–14):* Half-submerged Age II aqueduct vaults where gnolls ferment foul pine-mash; features a jump-down shortcut into the water that bypasses upper patrols (at the risk of pulling the submerged tunnel).
  4. *The Deep Kennel & War-Chief's Hall (Lv 13–16):* Torchlit limestone cavern lined with bone totems, iron cages, and stolen Pineward armor racks.
* **Resident Ecology & Faction Drops:** Redjaw Gnolls (pups, scouts, scryers, elite guards, shamans), war-hyenas, rabid grey wolves, giant cavern rats, dripping cistern-oozes, and ancient ivory skeletons of fallen watchmen in sealed side-alcoves. Slaying Redjaws grants positive faction with **Oakhaven Militia**, **Pineward Rangers**, and **Brambleford Shire-Wardens**; Redjaw Fang reagents are stackable bounty turn-ins for early XP and procedural frontier starter gear.
* **Memorable Named Bosses & Camps:**
  * **Fang-Caller Grizzak** *(Watch-Shaft Shrine, Lv 13):* Gnoll spirit-shaman flanked by two war-hyena hound-guards who slows tanks and roots fleeing pullers; rewards pine-and-bone biome procedural loot and rolls the *Grizzak's Bone-Totem Staff* Seeded Relic Template.
  * **Master Brewer Snarltooth** *(Cistern Vats, Lv 14):* Boisterous brute who hurls blinding mash-kegs and summons vat-slimes; rewards alchemy-biased procedural treasures, rare fermenting recipes, and the *Stained Leather Brewer's Apron* Seeded Relic Template.
  * **War-Chief Ironmaw** *(Deep Hall Throne, Lv 16):* Massive scarred alpha wielding a stolen Silver Concord greatsword; triggers pack-howl adds if not pulled cleanly; rewards Concord-steel procedural arms and rolls the *Ironmaw's Jagged Greatsword* or *Redjaw War-Collar* Seeded Relic Templates.
* **Signature Visual & Lighting Set-Piece:** Standing halfway down the Spiral Watch-Shaft as volumetric afternoon sunbeams—or silver Pale Crown moonlight at night—pierce the mossy overhead collapse, cutting straight through drifting campfire smoke and glistening off wet limestone walls down into the dark flooded cistern below.

---

### 2. Duskhollow Keep
* **Level Band:** Lv 15–26 *(Solo at +3–6 Lv or skilled play; 1–4 Player Small-Group at-level)* | **Region:** Veridia (*Duskhollow Fen*)
* **Lore History:** During the Moon-Sundering, rising bog-waters threatened to swallow the hilltop barony of **House Vane**. Terrified of losing his lineage, **Baron Aldric Vane** made a desperate midnight compact with **Morvath (The Hollow King)**—preserving his stone keep above the rising fen at the cost of binding every soul inside its walls into eternal undeath. For six centuries, rain has poured over its slate roofs while spectral banquets replay inside.
* **Architectural Layout & Vertical Wings:** Classic sprawling gothic manor-and-crypt complex (5–8 active camps for soloists and 1–4 player groups):
  1. *Rain-Lashed Gatehouse & Courtyard (Lv 15–18):* Cobblestone approach with flickering iron braziers, ruined stables, waking stone **gargoyles**, and patrolling bog-stained skeletal men-at-arms; ideal entry camp for soloists and small parties learning undead lull/pacify pulling.
  2. *The Ruined Banquet Hall & Pantry (Lv 17–21):* Long candle-lit dining tables, collapsed mezzanine galleries, animated suits of rusted plate, and narrow servant corridors prone to roaming social pulls.
  3. *The Grand Library & Weeping Bell-Tower (Lv 20–24):* Vertical gothic tower with creaking oak staircases, shattered stained-glass windows, shrieking **banshees**, and floating haunted tomes.
  4. *Below Stairs (Lv 18–22):* The great kitchen, the servants’ hall and the wine cellar, reached from the eastern stair, with servants’ ways behind oak panels that rattle and fly open; behind the cellar the hidden rest of Baroness Maud, behind the scullery the way by which Wat Hollin got out.
  5. *The Flooded Ossuary Crypts (Lv 22–26):* Subterranean vaulted catacombs ankle-deep in black rainwater, packed with crypt skeletons, vampiric **blood-wraiths**, fleshless knights in blackened plate, and Baron Vane's sealed inner vault.
* **Resident Ecology & Faction Drops:** Undead nobles, men-at-arms, and plate-knights; animated stone gargoyles; weeping banshees and shadow-hounds; blood-wraiths; and swarms of cursed bats. Slaying House Vane undead raises standing with **The Dawnwarden Order** and **Valenport**, while lowering standing with secret **Followers of Morvath** (who can actually walk parts of the courtyard unmolested if aligned!).
* **Memorable Named Bosses & Camps:**
  * **Steward Malrik the Unfed** *(Banquet Hall, Lv 20):* Tall crypt-skeleton in tattered velvet noble mantle who animates ghostly silver knives across the feast table; rewards haunted-manor procedural treasures and rolls the *Silver Serving-Dirk* or *Signet of the Feast* Seeded Relic Templates.
  * **Lady Isolde of the Weeping Bell** *(Bell-Tower Belfry, Lv 23):* Translucent spectral noblewoman whose tolling bell pulses AoE fear across the stairwell; rewards spectral-attuned procedural gear and rolls the *Isolde's Moonstone Pendant* Seeded Relic Template (prized caster/healer charm).
  * **Baron Aldric Vane** *(Ossuary Vault, Lv 26):* Towering lich-lord in blackened plate armor with a pulsing violet soul-heart inside his rib cage; rewards ossuary-biased procedural arms and plate and rolls the *Vane's Moon-Touched Claymore* or *Tome of the Hollow Pact* Seeded Relic Templates.
* **Signature Visual & Lighting Set-Piece:** Approaching the ruined gothic gatehouse during a torrential Veridian night—real-time dynamic torchlight from a lone adventurer or 4-hero band glinting off wet steel pauldrons, rain-slicked cobbles, and crouching gargoyles while the Pale Crown breaks through storm clouds behind the silhouette of the Weeping Bell-Tower.

---

### 3. The Sunken Forge of Bel-Khaz
* **Level Band:** Lv 18–30 *(Solo at +3–6 Lv or skilled play; 1–4 Player Small-Group at-level)* | **Region:** Ironspine / Emerald Reach (*The Ironspine Highlands*)
* **Lore History:** In the golden twilight of the Silver Concord, **Clan Bel-Khaz** built the deepest geothermal foundry in the Ironspine Mountains, tempering star-metal weapons for Elves and Dwarves alike. When the Moon-Sundering shook the peaks, the foundry floor cracked open, flooding its lower tiers with both glacial meltwater and raw magma. Today, the scalding ruins are a chaotic three-way warzone between opportunistic Goblin tinker-scavengers, unbound fire/steam elementals, and ash-charred Dwarven revenant-smiths who never ceased hammering their glowing anvils.
* **Architectural Layout & Vertical Wings:** Industrial vertical mountain-delve built around a colossal central crucible shaft:
  1. *Upper Ore-Hoist & Slag Tunnels (Lv 18–22):* Rusted iron mine-cart tracks, timber scaffolding, and scree-choked galleries occupied by Goblin scrap-crews, rock-burrowers, and cave-bats.
  2. *The Clockwork Sluice-Gates (Lv 21–25):* Roaring water-wheel chambers and bronze pressure-valves where glacial rivers hiss into steam against hot basalt; features timed steam-vent hazards players can use to block pursuing trains.
  3. *The Great Crucible Floor (Lv 24–28):* Catwalks suspended above glowing slag canals linking four massive furnace chambers patrolled by **lava-drakes** and **runic iron-golems**.
  4. *The Magma-Heart Foundry (Lv 27–30):* Deepest vaulted hall ringed by runic granite pillars and a central anvil suspended over a molten lava pool.
* **Resident Ecology & Faction Drops:** Goblin tinker-scavengers and steam-sappers, molten slag-golems, dwarven rune-constructs, young lava-drakes, steam and flame elementals, and ash-charred Dwarven undead smiths whose sockets glow like furnace coals. Slaying Goblins and putting Bel-Khaz dead to rest earns major faction with **Khaz-Dûrn** and yields *Bel-Khaz Tempered Ore* reagents—essential for mid-game masterwork blacksmithing and procedural class armor imbuements.
* **Memorable Named Bosses & Camps:**
  * **Foreman Rust-Spanner** *(Sluice-Gate Control Room, Lv 23):* Maniacal Goblin engineer armed with a pressurized steam-lance and clockwork hound; yields the *Sluice-Key*, rewards clockwork-and-brass procedural gear, and rolls the *Brass Pressure-Gauntlets* Seeded Relic Template.
  * **Furnace-Four Slag Colossus** *(Great Crucible, Lv 27):* Massive molten-iron elemental that sheds cooling armor plates into smaller embers mid-fight; rewards magma-tempered procedural treasures and rolls the *Core of Unquenched Fire* Seeded Relic Template.
  * **Runesmith Thorek Ash-Beard** *(Magma-Heart Anvil, Lv 30):* Ash-charred Dwarven revenant still bound by oath to his colossal anvil, striking seismic fire-waves with every hammer blow; rewards star-iron procedural arms, *Scroll of Star-Iron Tempering* schematics, and rolls the *Bel-Khaz War-Hammer* Seeded Relic Template.
* **Signature Visual & Lighting Set-Piece:** Stepping onto the upper catwalks of the Great Crucible as blinding orange magma up-lighting collides with cold turquoise cascades of glacial meltwater, filling the cavernous dwarven hall with swirling volumetric steam clouds silhouetted against massive slowly turning bronze gears.

---

### 4. The Blighted Abbey of Saint Veyn
* **Level Band:** Lv 22–34 *(Solo at +3–6 Lv or skilled play; 1–4 Player Small-Group at-level)* | **Region:** Veridia (*The Ashen Marches*)
* **Lore History:** Founded as a serene sanctuary of **Aurelia** and **Solarius**, the Abbey of Saint Veyn opened its cloisters a century ago to frontier villagers stricken by a wasting malady sparked by drifting lunar star-ash—the **Ashen Blight**. As the contagion mutated victims into twisted horrors, **Abbot Veyn** and his desperate apothecaries sealed the gates and turned to forbidden necrotic alchemy whispered by **Morvath**. The quarantine held, but what survived inside is no longer holy.
* **Architectural Layout & Vertical Wings:** Haunting monastic complex blending sunlit ruin and subterranean rot:
  1. *The Quarantine Cloister & Ash-Pyre Yard (Lv 22–26):* Overgrown stone arcades surrounding a smoking central courtyard of iron plague-braziers, patrolled by beaked Plague Doctor acolytes and blight-twisted hounds.
  2. *The Alchemical Greenhouses & Dispensary (Lv 25–29):* Shattered glass conservatories choked with luminous pale fungi, glass alembics, crawling **alchemical oozes**, and bubbling copper stills.
  3. *The Nave of Weeping Candles (Lv 27–32):* Vaulted cathedral sanctuary where hundreds of melted wax candles drip onto cracked marble pews; home to fallen choir-clerics, floating **bone-censers**, and bloated blighted penitents.
  4. *The Sleepless Wards (Lv 28–32):* Whitewashed wards dug under the cloister, reached by an arch in the ossuary or, for whoever finds it, by the road the dead were carried out: rows of sheeted beds with a bell over each, night sisters and lay brothers on their rounds, standing censers that let out the blight, and the night bell of Mother Aldith.
  5. *The Leper Catacombs & Reliquary (Lv 30–34):* Cramped ossuary beneath the high altar where flesh-stitched **plague-abominations** guard Abbot Veyn's endless "cure."
* **Resident Ecology & Faction Drops:** **Order of the Weeping Censer** (hooded Plague Doctors in waxed dark coats and bronze-beaked masks), blight-twisted dire beasts, flesh-stitched plague-abominations, toxic alchemical slimes, haunted bone-censers, and fallen crypt clerics. Yields *Purified Ash-Vials* (curable disease/poison cleansing reagents) and raises faction with **Aurelia's Hearthkeepers**, **Solarius**, and **Valenport Quarantine Wardens**.
* **Memorable Named Bosses & Camps:**
  * **Apothecary-General Corvus** *(Alchemical Greenhouse, Lv 28):* Tall, methodical Plague Doctor wielding a swinging brass censer that coats the floor in lingering blight-mist; rewards apothecary-biased procedural gear and rolls the *Beaked Mask of the Apothecary* (disease-ward bias) or *Vial of Pale Ichors* Seeded Relic Templates.
  * **The Blight-Swollen Matron** *(Infirmary Nave, Lv 31):* Hulking, distorted plague-abomination guarded by frantic acolytes; tests disease-cleanse throughput via group healers or solo curative tinctures; rewards blight-forged procedural loot and rolls the *Girdle of Enduring Flesh* Seeded Relic Template.
  * **Mother Aldith of the Night Bell** *(The Night Office, Lv 32):* On duty since 571 AS; her bell gets the nearest patient up and fetches what is left of the night staff.
  * **Abbot Veyn the Undying** *(Reliquary Crypt, Lv 34):* Fallen lich-touched prelate wielding a cracked sun-staff corrupted by Morvath; alternates between false healing prayers and necrotic plagues; rewards consecrated/necrotic procedural treasures and rolls the *Saint Veyn's Purifying Lantern* or *Crozier of the Ashen Mercy* Seeded Relic Templates.
* **Signature Visual & Lighting Set-Piece:** The Nave of Weeping Candles—shafts of sickly pale-amber fog slicing diagonally through tall shattered lancet windows, illuminating drifting silver ash motes, towering beaked silhouettes moving slowly between pews, and hundreds of tiny flickering wax flames reflecting off wet black stone.

---

### 5. The Root-Maw Abyss
* **Level Band:** Lv 25–38 *(Solo at +3–6 Lv or skilled play; 1–4 Player Small-Group at-level)* | **Region:** Emerald Reach / Under-Roots Border (*The Chasm of Falling Roots*)
* **Lore History:** Where the deepest taproots of **Vael-Root's** primordial redwoods punched clean through the cavern roof of the Under-Roots, a living vertical frontier was born. Surface Sylvans once sang songs of peace along these root-bridges to keep the subterranean dark at bay—until **House Drath** of **Nyx-Vael** poisoned the lower sap-veins with captured shadow, twisting ancient root-wardens mad and waking eyeless horrors from the fungal deep.
* **Architectural Layout & Vertical Wings:** True 3D vertical mega-dungeon carved inside a living root-entangled sinkhole:
  1. *The Hanging Root-Bridges (Lv 25–29):* Interlaced wooden walkways and natural gnarled taproots suspended over a misty void; ranged casters, swooping **cavern-drakes**, and falling hazards reward careful positioning.
  2. *The Sap-Weeping Gallery (Lv 28–33):* Hollowed-out cavern rings carved into the limestone cliff wall where luminescent amber sap bleeds alongside glowing violet shadow-veins.
  3. *The Spore-Choked Throat (Lv 31–36):* Narrow vertical spiral where giant bioluminescent shelf-fungi form natural platforms descending past **crystal-spiders** and psychic **mind-leeches**.
  4. *The Abyssal Maw Floor (Lv 34–38):* Flooded black-water basin beneath plunging waterfalls, connecting out into the deeper *Basalt Caverns* for daring soloists and 1–4 player groups who fight all the way through.
* **Resident Ecology & Faction Drops:** Corrupted Sylvan bark-wardens (twisted autumn-black foliage and weeping shadow-sap), **House Drath** Umbral shadow-binders and assassins, giant translucent **crystal-spiders**, hovering psychic **mind-leeches**, subterranean shadow-drakes, and bioluminescent fungal lurkers. Offers dual faction hooks: slaying House Drath earns favor with **Vael-Root** and **Sylvaris**, while aiding rival Umbral houses against Drath earns underworld standing in **Nyx-Vael**.
* **Memorable Named Bosses & Camps:**
  * **Thorn-Warden Briarsong** *(Sap-Weeping Gallery, Lv 31):* Tall, tragic Sylvan druid driven mad by shadow-sap; snares challengers with animated living roots; rewards living-bark procedural gear and rolls the *Heartwood Bow of the Weeping Bough* Seeded Relic Template.
  * **Arch-Weaver Vexis of House Drath** *(Obsidian Balcony, Lv 35):* Gaunt Umbral enchanter-necromancer with blinding crimson eyes and glowing shadow-veins; charms party members if not interrupted; rewards shadow-vein procedural vestments and rolls the *Shadow-Vein Silk Robes* or *Drath Signet Ring* Seeded Relic Templates.
  * **The Mycelial Leviathan** *(Abyssal Maw Floor, Lv 38):* Colossal eyeless subterranean fungal horror coiled around the deepest redwood taproot, spewing spore-clouds and summoning tendrils; rewards abyssal-fungal procedural treasures and yields *Tears of the Deep Root* (key Druid/Sylvan Epic Relic reagent).
* **Signature Visual & Lighting Set-Piece:** Looking straight up from the Sap-Weeping Gallery: 250 meters of braided colossal redwood roots plunging from a tiny circle of golden sunlit canopy far overhead, transitioning seamlessly into glowing teal mushrooms, falling silver waterfalls, and an obsidian Umbral fortress balcony jutting out of the chasm shadow.

---

### 6. Cinderwick Under-Vaults
* **Level Band:** Lv 28–40 *(Solo at +3–6 Lv or skilled play; 1–4 Player Small-Group at-level)* | **Region:** Ashen Archipelago (*Cinderwick & The Brass Quays* / *Emerald Reef Sea-Gate*)
* **Lore History:** Long before Goblins built Cinderwick inside the smoking caldera, Silver Concord engineers bored tidal hydro-vaults beneath the island to cool arcane condensers. Over centuries, Goblin cartels bolted rickety steam-turbines onto the ancient bronze gears, while **Red-Sail Corsairs** and black-market smugglers turned the flooded lower cisterns into a lawless subterranean harbor—until an ancient tidal vault breached, waking Silver Concord bronze automatons, drowned pirate dead, and tentacled horrors slipping in from the volcanic sea-trenches.
* **Architectural Layout & Vertical Wings:** Interlocking flooded cisterns, spinning clockwork shafts, and secret smuggler tunnels with **two zone entrances** (Cinderwick sewer-grates and the Emerald Reef sea-gate):
  1. *The Soot-Choked Bilge Sewers (Lv 28–32):* Narrow brick aqueducts laced with leaking brass steam-pipes, patrolled by cutthroat smugglers and **oil-slicked clockwork arachnids**.
  2. *The Spinning Gear-Works (Lv 31–36):* Monumental vertical chamber of rotating Silver Concord bronze cogs powered by rushing tidal surges; requires timing bridges and neutralizing arcane ward-turrets.
  3. *The Smugglers' Drydock Cove (Lv 33–38):* A massive hidden sea-cave where a beached corsair brigantine serves as a multi-deck bandit fortress surrounded by surfacing **sea-kraken tentacles**.
  4. *The Governor's Drowned Treasury (Lv 36–40):* Flooded marble-and-basalt vault accessible via submerged air-pockets, housing ancient Silver Concord gold and drowned undead captains.
* **Resident Ecology & Faction Drops:** Rogue Goblin tinker-bandits and alchemists, Red-Sail Corsair cutthroats, Silver Concord bronze clockwork automatons and spider-drones, tidal elementals, trench-kraken spawn, and barnacle-encrusted undead pirates. Yields *Tinker's Brass Schematics*, Rogue lockpicking/poison crafting reagents, and black-market trade ledgers turnable to either **Cinderwick Cartels** or **Valenport Admiralty**.
* **Memorable Named Bosses & Camps:**
  * **Bilge-Baron Skrixx** *(Smugglers' Drydock Deck, Lv 34):* Cunning Goblin boss perched atop a steam-fired swivel-cannon; rewards tinker-and-corsair procedural gear and rolls the *Skrixx's Repeating Crossbow* or *Tinker's Goggles* Seeded Relic Templates.
  * **The Tide-Clock Automaton** *(Spinning Gear-Works Core, Lv 37):* 4-meter Age II ley-bronze guardian whose shield reflects spells during gear-shift cycles; rewards Concord-bronze procedural gear and rolls the *Bronze Ley-Core Buckler* Seeded Relic Template.
  * **Captain Marlowe the Drowned** *(Drowned Treasury, Lv 40):* Barnacle-crusted undead pirate lord dual-wielding rune-etched cutlasses while summoning ghostly broadside volleys; rewards sunken-treasury procedural loot and rolls the *Marlowe's Brass Sextant* or *Cutlass of the Sundered Tide* Seeded Relic Templates.
* **Signature Visual & Lighting Set-Piece:** The Smugglers' Drydock Cove—a sunbeam piercing a volcanic blowhole in the cave ceiling onto the wet, lantern-strung rigging of a stolen pirate ship, surrounded by glowing turquoise tidal water, hissing Goblin steam-pipes, and giant ancient bronze gears slowly churning in the dark cavern wall behind it.

---

### 7. Ziggurat of the Shattered Fang
* **Level Band:** Lv 35–48 *(Solo at +3–6 Lv or skilled play; 1–4 Player Small-Group at-level)* | **Region:** Ashen Archipelago (*The Veil-Scarred Basin*)
* **Lore History:** In Age I and II, a proud **Scale-Kin** serpent-empire ruled the southern jungles, worshipping echoes of the primordial **Scalebound**. When the Moon-Sundering tore open a lingering **Veil-Tear** directly above their grandest basalt temple, the empire collapsed into ruin. Today, fanatical Scale-Kin blood-priests have reclaimed the waterfall-draped ziggurat, channeling raw emerald Veil-fire to summon a planar draconic avatar—forcing the neighboring **Drakeborn** of Solkara to hire veteran adventurers to storm its terraces.
* **Architectural Layout & Vertical Wings:** Classic outdoor-to-indoor-to-summit temple crawl (evoking EQ's iconic *Old Sebilis* and *City of Mist*):
  1. *The Waterfall Forecourt & Serpent Steps (Lv 35–40):* Slick volcanic plazas flanked by towering dragon-head sluices, petrifying **emerald basilisks**, and open jungle ambushes.
  2. *The Drowned Sluice-Temples (Lv 38–43):* Submerged mossy inner corridors where temple waterfalls pour through carved serpent jaws, hiding secret treasure vaults, **animated jade serpent-constructs**, and venomous ambushers.
  3. *The Hall of Shed Scales (Lv 41–46):* Vast pillared inner sanctum glowing with green fire-braziers, sacrificial pools, and patrolling Scale-Kin honor-guards.
  4. *The Open-Air Rift-Altar Summit (Lv 45–48):* Topmost stepped pyramid platform exposed directly beneath the crackling emerald Veil-Tear in the sky.
* **Resident Ecology & Faction Drops:** Scale-Kin spear-guards, venom-shamans, and blood-priests; renegade Rift-touched Drakeborn exiles; emerald basilisks; jade serpent-constructs; planar emerald elementals and **Veil-spawn**; giant temple cobras. Slaying the cult grants major standing with **Solkara**, yields *Scale-Forged Ritual Armor* procedural imbuement vessels, and provides *Veil-Touched Fang Shards* needed for Level 45+ class Relic quests.
* **Memorable Named Bosses & Camps:**
  * **High Hierophant Ssketh** *(Hall of Shed Scales, Lv 43):* Master Scale-Kin venom-shaman guarded by giant temple cobras; stacks deadly area poisons requiring cures or antidotes; rewards venom-and-scale procedural gear and rolls the *Serpent-Fang Ritual Dagger* Seeded Relic Template.
  * **Kaelor the Rift-Scarred** *(Drowned Sluice Vault, Lv 45):* Towering obsidian-scaled Drakeborn warlord whose horns crackle with emerald Veil-lightning; tests high-tier defensive cooldown and interrupt discipline; rewards rift-touched procedural armor and rolls the *Rift-Scarred Greaves* or *Ember-Scale Cloak* Seeded Relic Templates.
  * **Azzaroth, Echo of the Shattered Fang** *(Rift-Altar Summit, Lv 48):* A terrifying semi-corporeal planar draconic manifestation descending from the Veil-Tear amid green lightning storms; rewards emerald-planar procedural treasures and rolls the *Heart of the Shattered Fang* or *Crown of Emerald Fire* Seeded Relic Templates.
* **Signature Visual & Lighting Set-Piece:** Emerging onto the Open-Air Rift-Altar Summit—wet black basalt dragon carvings gleaming under torrential tropical rain while a colossal emerald Veil-Tear fractures the storm clouds directly overhead, casting surreal green lightning across cascading temple waterfalls and distant smoking magma peaks.

---

### 8. Vault of the Pale Conclave
* **Level Band:** Lv 42–52 *(Solo at +3–6 Lv or skilled play; 1–4 Player Small-Group at-level)* | **Region:** Sundered Sea / Veridia Coast (*The Sundered Coast & Shattered Shoals*)
* **Lore History:** Six hundred years ago, the **Shattered Conclave**—the secret cabal of High Elf, Human, and Umbral archmages who triggered the **Moon-Sundering**—conducted their fatal lunar-siphoning ritual from this gleaming coastal sanctum. When the second moon shattered, the resulting tsunami plunged the entire citadel beneath the Sundered Sea. Preserved inside straining arcane air-domes, the Vault remains frozen at the moment of catastrophe: floating shards of lunar star-ash, sheared marble corridors, bound planar guardians, and gilded archmage liches still attempting to complete their apotheosis.
* **Architectural Layout & Vertical Wings:** High-magic underwater architectural wonder supporting 5–7 simultaneous solo veterans and 1–4 player groups:
  1. *The Drowned Seawall & Air-Lock Vestibule (Lv 42–45):* Submerged ruined marble colonnade leading through a shimmering barrier of solid water into dry, pressure-creaking halls guarded by **coral-crusted ley-sentinels**.
  2. *The Hall of Fractured Mirrors (Lv 44–48):* Palatial gallery where shattered Silver Concord scrying-glasses distort light and spawn **mirror-wraiths** and **astral sphinxes**; rewards sharp crowd control, reflection-timing, or solo split-pulling.
  3. *The Ley-Siphon Conservatory (Lv 46–50):* Vertical cylindrical reactor chamber crossed by glowing sapphire ley-arcs, hovering platforms of broken alabaster, and patrolling **star-ash constructs**.
  4. *The Astrolabe Chamber of the Sundering (Lv 49–52):* A colossal domed observatory beneath the ocean floor where a spinning silver model of Solvane and the shattered Pale Crown floats over raw planar energy.
* **Resident Ecology & Faction Drops:** Gilded and lich-bound Silver Concord archmages, **mirror-wraiths**, **astral sphinxes**, crystalline **star-ash golems**, unstable arcane phantoms, and captive planar binders. Yields *Silver Concord Star-Shards* (central reagent for Level 50 **Epic Soulbound Relics**) and reveals the deepest lore secrets connecting the Moon-Sundering to **The Outer Veils**.
* **Memorable Named Bosses & Camps:**
  * **Arch-Librarian Seraphine** *(Hall of Fractured Mirrors, Lv 47):* Gilded Elven lich who shatters into three mirror-images casting synchronized arcane bolts; rewards Silver Concord arcane procedural gear and rolls the *Mirror-Glass Focus Orb* or *Robes of the Silver Concord* Seeded Relic Templates.
  * **The Star-Ash Titan** *(Ley-Siphon Conservatory, Lv 50):* Crystalline lunar colossus radiating alternating magic-immune and gravity-well phases; rewards lunar-crystal procedural gear and rolls the *Crystalline Pauldrons of the Moon* Seeded Relic Template.
  * **Magister Malveron, First of the Conclave** *(Astrolabe Chamber, Lv 52):* The undying archmage-lich architect of the Sundering; manipulates gravity waves, temporal freezes, and lunar fire; yields the *Astrolabe Key of the Outer Veils* (attunement reagent), rewards high-tier astral procedural loot, and rolls the *Staff of the Pale Crown* Seeded Relic Template.
* **Signature Visual & Lighting Set-Piece:** The Astrolabe Chamber—standing beneath a translucent arcane pressure-dome where silhouetted **abyssal sea-leviathans** drift lazily through dark turquoise ocean depths outside, while inside, a towering floating silver-and-gold mechanical orrery bathes the marble floor in brilliant pale-violet lunar light and drifting star-ash.

---

### 9. Hall of the Frost-Thane
* **Level Band:** Lv 48–58 *(Solo at +3–6 Lv or at the cap with Heroic Over-Power / 2–4 Player Small-Group at-level)* | **Region:** Frozen Crown (*The Sundered Fjord*)
* **Lore History:** Carved straight into the western glacier wall during **Age I (The First Sculpting)**, the Hall of the Frost-Thane is the ancestral war-citadel of the primordial **Stoneborn Giants**. Here, 6-to-12-meter Frost and Obsidian Giants forge rune-carved titanic steel and plot the final extermination of the **Scalebound Dragons**. Unlike ordinary dungeons, **faction determines your reality here**: veteran players who hunt Scalebound Dragons across the Frozen Crown can earn Stoneborn alliance, walking these colossal halls peacefully to complete Giant-forged procedural armor imbuement quests—while allies of the Dragons storm the citadel in tight 2–4 player small-group expeditions (or as master solo champions returning 3–6 levels higher with strong procedural gear and frost preparation).
* **Architectural Layout & Vertical Wings:** Monumental cyclopean fortress built to titanic 12-meter scale (every stair step is waist-high to a Human):
  1. *The Brazier Ramparts & Gate of Skulls (Lv 48–52, Solo / Small-Group Entry):* Massive runic bastion walls lined with roaring furnace-braziers overlooking the Sundered Fjord; ideal for solo veterans or 2–4 player parties hunting Stoneborn faction drops or farming armor quest gems.
  2. *The Great Mead-Hall of the Jotun (Lv 50–55, Veteran Small-Group / Mastery Solo):* Colossal timber-and-granite feasting hall hung with fossilized dragon skulls and heated by rivers of piped volcanic steam.
  3. *The Rune-Anvil Barracks & Foundry (Lv 52–56, Deep Small-Group / Mastery Solo Wing):* Thundering titanic armory where Stoneborn war-smiths hammer glacier-iron plates alongside **runic ice-golems**.
  4. *The Throne of the Frost-Thane (Lv 55–58, Apex Small-Group / Solo-Mastery Encounter):* Vaulted obsidian-and-ice throne cavern. The throne is empty, and Skadi’s frost giants and Hrungnir’s obsidian berserkers fight over it.
  5. *The Long Stare (Lv 56–58):* The hall of ice below the throne, with a window over the fjord. The old thanes stand there frozen, and King Torvald stands among them and stares at the dragons. Seal hunters know a second way in, from the shore.
* **Resident Ecology & Faction Drops:** Primordial **Stoneborn** Frost Giants, Storm-Callers, and Obsidian Berserkers; armored **war-mammoths** and dire polar war-bears; savage **frost-troll** kennel-thralls; **runic glacier-golems**; and chained blizzard-elementals. Slaying Stoneborn raises **Scalebound Dragon** faction and yields *Rune-Etched Giant Armor* procedural imbuement vessels and *Frost-Thane's Trophy Heads* for draconic quest turn-ins.
* **Memorable Named Bosses & Camps:**
  * **War-Smith Hrungnir** *(Rune-Anvil Barracks, Lv 54):* 8-meter Obsidian Giant smith who superheats the anvil floor and awakens rune-golems; rewards glacial-iron procedural arms and armor and rolls the *Hrungnir's Runic Cleaver* Seeded Relic Template.
  * **Jarlkona Skadi the Glacier-Breaker** *(Great Mead-Hall, Lv 56):* Ancient Frost Giant storm-shaman commanding chain-blizzards and twin dire polar war-bears; rewards storm-and-frost procedural treasures and rolls the *Mantle of the Eternal Winter* Seeded Relic Template.
  * **King Torvald, The Frost-Thane** *(The Long Stare, Lv 58 Apex Boss):* 12-meter runic Stoneborn monarch wielding a glacier-forged greataxe; tuned for coordinated 2–4 player teams at-level (or solo adventurers at the Lv 60 cap with Heroic Over-Power gear, high frost resistance, consumables, and peak procedural gear), testing defensive timing, blizzard positioning, and cleave evasion; yields *Torvald's Severed Helm* (for Scalebound Epic turn-in), rewards apex Stoneborn procedural loot, and rolls the *Crown of the Frost-Thane* or *Titan-Forged Breastplate* Seeded Relic Templates.
* **Signature Visual & Lighting Set-Piece:** Crossing the colossal Brazier Ramparts at twilight—massive glowing orange iron furnace-braziers roaring against icy blue blowing spindrift, casting monumental silhouettes of 8-meter Stoneborn sentinels across runic walls while the misty chasm of the Sundered Fjord plunges away into aurora-tinted darkness below.

---

### 10. Sky-Roost of Vaelryx
* **Level Band:** Lv 52–60 *(Solo at the Lv 60 cap with Heroic Over-Power / 2–4 Player Small-Group Apex Pinnacle)* | **Region:** Frozen Crown (*The Aurora Peaks & Crown-Rim*)
* **Lore History:** Crowning the razor-thin highest summits of the Frozen Crown directly beneath the sweeping silver belt of **The Pale Crown**, the Sky-Roost of Vaelryx is the ancient aerie of the **Scalebound Elder Dragons**—surviving titans of **Age I** who still bear physical scars from both Stoneborn hammers and falling lunar fragments of the Moon-Sundering. Like the Hall of the Frost-Thane, the Sky-Roost honors the **Elder War Faction Choice**: Stoneborn allies assault the Roost in coordinated 2–4 player strike teams—or as peak-geared solo dragon-slayers returning with class mastery and resist preparation—to claim dragon-scale relics, while loyal Scalebound allies ascend its wind-bridges to receive ancient draconic procedural armor quests and unlock the sealed planar thresholds to **The Outer Veils**.
* **Architectural Layout & Vertical Wings:** Breathless open-sky alpine citadel linked by ice-carved bridges and magma-warmed basalt roost-caverns:
  1. *The Wind-Bridge Ascent & Wyvern Aerie (Lv 52–56, Solo / Small-Group Ascent):* Treacherous snow-lashed basalt spans arching over bottomless cloud seas, patrolled by proud **Drakeborn Honor-Guard** and fierce **crystal-winged frost-wyverns**.
  2. *The Gallery of Fallen Titans (Lv 54–58, Veteran Small-Group / Mastery Solo Wing):* Vast ice-pillared colonnade displaying petrified Stoneborn war-banners and a crackling planar doorway tethered to the Elemental Veils.
  3. *The Hoard-Caverns of Frozen Gold (Lv 56–59, Deep Small-Group / Mastery Solo Wing):* Geothermal caves glinting with mountains of melted Silver Concord coin, shattered Way-Spire crystals, and ancient relics guarded by senior broods and **hoard-wraiths**.
  4. *The Crown-Rim Perch of Vaelryx (Lv 58–60, Apex Small-Group / Solo-Mastery Pinnacle):* A colossal circular ice-and-basalt crater open directly to the night sky and aurora ribbons, where the Elder Dragon **Vaelryx** broods over Solvane.
* **Resident Ecology & Faction Drops:** **Scalebound** Frost, Storm, and Cinder Drakes; elite **Drakeborn Honor-Guard** knights and fire-callers; **crystal-winged wyrms**; **star-ash phoenixes**; planar **Veil-heralds**; and ancient Elder Dragons. Slaying Scalebound dragons raises **Stoneborn Giant** faction and rewards apex dragon-scale procedural loot via the **Loom-Forged Procedural Loot Engine**, *Elder Dragon-Scale Armor* imbuement vessels, and *Planar Attunement Shards*.
* **Memorable Named Bosses & Camps:**
  * **Aurelion the Cinder-Wing** *(Hoard-Caverns, Lv 57 Apex Boss):* Ancient molten-scaled elder brooding atop melted Silver Concord relics; alternates blinding gold-flame breath cones with cave-in tremors; rewards hoard-gold and fire-biased procedural treasures and rolls the *Aurelion's Scorched Scale Shield* or *Ring of the Molten Hoard* Seeded Relic Templates.
  * **Kaelithra, Warden of the Veil-Gate** *(Gallery of Fallen Titans, Lv 58 Apex Boss):* Silver-blue storm dragon guarding the summit Veil-Tear; summons chain-lightning arcs and planar elemental adds; yields the *Veil-Touched Dragon-Tear* (attunement key to Outer Veils pinnacle delves) alongside storm-planar procedural loot.
  * **Vaelryx the Pale-Crowned** *(Crown-Rim Perch, Lv 60 Apex Pinnacle Boss):* Colossal frost-scarred Elder Dragon whose wing-membranes bear glittering scars of embedded lunar star-ash from Age III; tuned for disciplined 2–4 player teams at-level or masterfully geared solo heroes prepared with frost and star-ash wards; features multi-phase aerial wind-buffets, glacial breath, star-ash meteor storms, and fear roars; yields *Essence of the First Sculpting*, rewards pinnacle draconic procedural loot, and rolls the *Fang of Vaelryx* or *Pale-Crowned Dragonscale Cloak* Seeded Relic Templates.
* **Signature Visual & Lighting Set-Piece:** Stepping onto the circular **Crown-Rim Perch** at the climax of an ascent—the entire curvature of **The Pale Crown** arching brilliantly overhead through swaying emerald auroras, blinding subsurface ice light radiating beneath the heroes' boots, and the monumental frost-scarred silhouette of **Vaelryx** unfurling wings wider than a galleon across the abyssal cloud-sea.

---

### 11. Thornwall Estate
* **Level Band:** Lv 12–20 *(Solo at-level grounds / +3–6 Lv house and cellars; one 1–4 Player Small-Group at-level)* | **Region:** Veridia (*The Amber Riverlands*)
* **Status:** Added 2026-12-14 (Arnd's approval on [#481](https://github.com/ArndRosemeier/Solvane/issues/481)). Not one of the ten signature dungeons of v1.0's original plan; the Amber Riverlands' own dungeon and the garden-and-house alternative to Duskhollow Keep at the same levels. Built for **one party at most, often a single player** (Solvane is not an MMO): its views show places, never other groups.
* **Lore History:** A Silver Concord merchant-prince's summer villa on the terrace above the Valen, later bought by the **Thornwalls**, who grew rich carrying Red-Briar contraband down the river. The last Lady, **Maribel Thornwall**, was a hedge-witch who tried to make her gardens grow for ever and bound the estate to the briar with her own heart. On the family's last evening the household died at table; the servants who knew too much were already in the cellar cells. The Red-Briar gang took the dry outbuildings. By day it goes up the terrace stair for what is left of the silver, and by night the household comes down it to lock the gate, so the two fight over the stair.
* **Architectural Layout & Vertical Wings:** One open estate behind a long garden wall, read from the King's Causeway as wall, house and broken glass dome. Outside to inside to under, in the manner of EverQuest's Unrest:
  1. *Gate Lodge, Stable Yard & Kitchen Garden (Lv 12–14):* Red-Briar squatters in the dry outbuildings, a cook fire, a broken cart and red rags tied on posts. The rags stop at the low wall: the bandits' line after dark. **Captain Rook Thornwall** (Lv 15), the disowned son, holds the coach house. The lane back to the causeway is the obvious retreat.
  2. *The Haunted Court (Lv 13–16):* The roofless servants' range, a steep little chapel whose bell lies in the grass, leaning graves and the dry fountain with the bronze Lady at the hub. Each building has its own outline, camp and patrol; a household ghost crosses between them now and then.
  3. *The House and the Glass (Lv 14–18):* Three storeys, the east wing fallen so upper rooms stand open to the sky. The ghosts replay the family's last evening from the servants' stair to the dining hall and the library. A side walk along the terrace leads to **The Gardener** (Lv 18) under the cracked orangery dome. The hedge maze is optional.
  4. *Below the House (Lv 17–20):* The wine cellar hides a prison of barred cells, rusted irons, a ghostly jailer and the names of the missing servants scratched in the plaster; dragging chains can be heard (and the cells glimpsed) through a floor grate in the kitchen. A hidden stair goes down from the library, a broken floor is the brave player's quick drop. Beyond the prison, roots have split the family crypt around **Lady Maribel Thornwall's** heart. A gardener's tunnel comes up at the fountain: the shortcut back. *As built (0.827, Lv 15–20):* the way in is the grate in the kitchen garden, over the wine cellar. A smugglers' landing on the river lies behind it, the jailer is **the Turnkey**, who walks his rounds through all the cellars with a lantern and has the key to the crypt on his belt, and the shortcut comes up in the dry well by the fountain.
* **Resident Ecology & Faction Drops:** Red-Briar highwaymen, bowmen, hedge-witches and their captain; briar spriggans and forest sprites in the gardens; giant thorn boars and forest spiders in the orangery; household ghosts (highland spirits) and restless servants (ivory skeletons); bog-stained skeletons, cellar rats and cave crickets below. Red-Briar kills raise standing with the **Merchant Guild of Veridia**; laying the household to rest raises the **Dawnwarden Order**.
* **Memorable Named Bosses & Camps:**
  * **Captain Rook Thornwall** *(Coach House, Lv 15):* Red-Briar captain and last living Thornwall, with two bowmen on the hayloft; rolls the *Thornwall Pruning-Hook* (polearm) Seeded Relic Template.
  * **The Gardener** *(Orangery, Lv 18):* A giant briar spriggan grown into the citrus trees; rolls the *Orangery Keys*, which open a locked garden shed with a rare seed vendor's stock (a later crafting hook).
  * **Lady Maribel Thornwall** *(Family Crypt, Lv 20 Boss):* Hedge-witch ghost whose roots come up through the floor where rose petals fall first; rolls *Maribel's Rose Signet* (healer ring).
* **Wonders:** **The Orangery at Dusk** (sunset through cracked glass onto hanging fruit, fireflies in the tangle) and **The Singing Fountain** (the bronze Lady sings when the party stands at the fountain at night).
* **Signature Visual & Lighting Set-Piece:** From the stable yard on a late afternoon, a pale figure crosses a tall upper window of the house; later the player stands in that broken room, the floor ending in splintered boards, and looks back over the yard, the gate and the lane they came in by.

---

## 4. Progression Flow (Lv 1 → 60)

Rather than funneling players down a single linear theme-park track, Solvane encourages organic cross-continental migration—whether adventuring **solo** or in a tight **2–4 player small group**. Players begin in their racial homeland, converge onto regional crossroads around Level 10–15, cross oceans by Galleon or Way-Spire during the mid-game dungeon golden age (Levels 18–45), and finally ascend the **Frozen Crown** and **Sundered Coast** to forge Epic Relics, choose sides in the Elder War, and pierce **The Outer Veils**.

| Level Band | Veridia Path (West-Central) | Emerald Reach & Under-Roots Path (East) | Ashen Archipelago Path (South) | Frozen Crown Path (North) | Signature Open Dungeons & Key Milestones |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Lv 1–5** | *Valenport*, *Suncoast Downs*, *Brambleford Vale*, *Oakhaven*, *Grom-Vash* | *Sylvaris*, *Vael-Root*, *Khaz-Dûrn*, *Nyx-Vael* | *Cinderwick*, *Solkara* | *Kraghold & South Rim Fjord* | **Racial Newbie Yards:** Core class spells, guild hall quests, torch/nightfall survival, initial faction identity. |
| **Lv 5–10** | Outer *Suncoast Downs*, *Brambleford*, *Pineward March*, *Red Crags* | *Whispering Deepwood* fringe, *Ironspine Gate*, *Nyx-Vael Tunnels* | *Cinderwick Tidepools*, *Solkara Jungle Verge* | *Kraghold Fjord-Rim Tundra* | **First Hunts (Solo / 1–4 Players):** Haunted barrows, outdoor bandit/gnoll camps, first procedural gear & crafting, travel prep. |
| **Lv 10–18** | *The Amber Riverlands*, *Eastern Bloodsteppe* | *The Whispering Deepwood*, *Luminous Mycelium Sea* | *The Verdant Rim Jungles* | *Steam-Vent Valleys* (Lower Basin) or Galleon south | **Dungeons:** **Gnollcrag Warrens (8–16)**, **Thornwall Estate (12–20)**<br>**Milestones:** First Galleon voyage; first mount (horse or racial mount); Wizard Way-Spire & Druid Star-Circle networks open up. |
| **Lv 18–26** | *Duskhollow Fen*, *Eastern Bloodsteppe* (deep) | *The Ironspine Highlands*, *Luminous Mycelium Sea* (deep) | *Verdant Rim* temples, *Soot-Glass Caldera* (fringe) | *Steam-Vent Valleys* (Mammoth Graveyard) | **Dungeons:** **Duskhollow Keep (15–26)**, **Sunken Forge of Bel-Khaz (18–30)**<br>**Milestones:** Full 1–4 player small-group synergy (or self-reliant solo dungeon loops), first faction-defining quests & procedural masterwork crafting. |
| **Lv 26–35** | *The Ashen Marches* | *Chasm of Falling Roots*, *Deep Basalt Caverns* (upper) | *The Soot-Glass Caldera*, *Emerald Reef & Sea-Cliffs* | Cross-continent dungeon migration | **Dungeons:** **Blighted Abbey of Saint Veyn (22–34)**, **Root-Maw Abyss (25–38)**, **Cinderwick Under-Vaults (28–40)**<br>**Milestones:** Mid-game golden age; multi-continent dungeon tours; early Epic Relic lore threads & biome-biased procedural treasure hunting. |
| **Lv 35–45** | *The Sundered Coast* (outer reefs) | *The Deep Basalt Caverns* | *Emerald Reef*, *The Veil-Scarred Basin* | *Steam-Vent Valleys* (Northern Shelf), *Glacial Spine* | **Dungeons:** **Ziggurat of the Shattered Fang (35–48)**<br>**Milestones:** Planar Veil-Tear encounters; first exposure to the Stoneborn vs. Scalebound Elder War along the Glacial Spine. |
| **Lv 45–52** | *The Sundered Coast & Shattered Shoals* | Deep Under-Roots Relic hunts | *Veil-Scarred Basin* (summit elites) | *Glacial Spine*, *The Sundered Fjord* (outer camps) | **Dungeon:** **Vault of the Pale Conclave (42–52)**<br>**Milestones:** **Epic Soulbound Relic** weapon quests; committing to **Stoneborn** or **Scalebound** faction (or remaining fiercely independent). |
| **Lv 52–60** | World-spanning Relic turn-ins | World-spanning Relic turn-ins | World-spanning Relic turn-ins | *The Sundered Fjord*, *The Aurora Peaks & Crown-Rim* | **Apex Citadels (1–4 Players / Solo Mastery):** **Hall of the Frost-Thane (48–58)**, **Sky-Roost of Vaelryx (52–60)**<br>**Milestones:** Small-group at-level or solo-mastery (+3–6 Lv / peak procedural gear) ascents, Elder Faction procedural armor imbuements & Seeded Relics, slaying King Torvald or Vaelryx. |
| **Lv 60 (Endgame)** | Active Veil-Tears across all continents | Ancient Under-Roots Vaults | *Veil-Scarred Basin* Rift Surge | *Aurora Peaks* **Shimmering Veil-Gate** | **The Outer Veils (Pinnacle Delves):** Planar attunement via the Astrolabe Key & Veil-Touched Dragon-Tear unlocks the **Elemental Veils** (Flame, Tide, Gale, Stone) and **Dominions of the Nine Thrones** for solo-mastery and 1–4 player expeditions. |
