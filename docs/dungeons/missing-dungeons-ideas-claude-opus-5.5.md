# Solvane missing dungeons ideas (Claude Opus 5.5)

2026-12-13 · for Arnd and the dungeon coordinator. Live doc: https://claude.ai/artifact/FQauYqChfJKoyD4CR42Dfj

## Purpose

This doc gives a ready-to-brief design for each of the 8 signature dungeons the world bible plans but the game does not have yet, plus 5 new major dungeons and 16 delves proposed for Veridia, so a coordinator can turn each into GitHub issues. It is a design brief, not a spec: numbers are starting points, and every dungeon still needs concept views and paint-over references before it is built (Solvane AGENTS.md, "Never design a 3D scene without a reference").

Each dungeon section has the same parts: where it is, theme and story tie-in, layout and set pieces, mobs and bosses, level range, loot, Engine kit needs, mood and lighting, and wonders. Creatures marked *modelled* already exist in AssetGenerator, WildMesh3D or Actors; the rest need new models.

Rules that bind every dungeon here (Arnd's standing decisions): one seamless world with no zone lines, so entrances are see-through portal doorways; mobs do not scale with party size; nothing is smooth (rock, walls and floors carry chips, cracks, joints and clutter); no heavy work on the main thread (prepare on a worker, hand over a few pieces a frame); every standing NPC has a function; and the game is for 1 to 4 players, not an MMO.

## What exists and what is missing

Two signature dungeons are playable and eight are missing. Six of the eight lie on continents that have no land yet. Veridia also lacks the extra major dungeons Arnd asked for on 2026-12-11 (a partly ruined castle, a garden ruin with an underground like EverQuest's Unrest, and his own ideas), and it has 3 of the roughly 8 delves per region he wanted. The state below is Solvane 0.379 (main, 2026-12-13), checked against `data/bestiary.json`, `data/world/veridia/*.json`, the changelog and roadmap issue [#372](https://github.com/ArndRosemeier/Solvane/issues/372).

| Place | Kind | Levels | State |
| --- | --- | --- | --- |
| Gnollcrag Warrens | Signature, carved cave | 8–16 | Playable (Oakhaven) |
| Duskhollow Keep and Flooded Ossuary | Signature, built manor and crypt | 15–26 | Playable; wings still being checked in #379 to #383 |
| 8 Starter Hollows | Seeded small dungeons, 2 per start town | 3–6 | Playable, each with a Wonder |
| Weir-Sluice Cistern, Shattered Sump of Korrath, Ash-Censer Reliquary | Cyclic delves | 9–24 | Playable |
| 39 pockets | Outdoor points of interest | various | Playable (neon owns them) |
| Blighted Abbey of Saint Veyn | Signature, Ashen Marches | 22–34 | **Missing**; map place and bosses exist; milestone #386 |
| Vault of the Pale Conclave | Signature, Sundered Coast | 42–52 | **Missing**; map place and bosses exist; milestone #387 |
| Sunken Forge of Bel-Khaz | Signature, Ironspine Highlands | 18–30 | **Missing**; no continent yet |
| Root-Maw Abyss | Signature, Chasm of Falling Roots | 25–38 | **Missing**; no continent yet |
| Cinderwick Under-Vaults | Signature, Ashen Archipelago | 28–40 | **Missing**; no continent yet |
| Ziggurat of the Shattered Fang | Signature, Veil-Scarred Basin | 35–48 | **Missing**; no continent yet |
| Hall of the Frost-Thane | Signature, Sundered Fjord | 48–58 | **Missing**; no continent yet |
| Sky-Roost of Vaelryx | Signature, Aurora Peaks | 52–60 | **Missing**; no continent yet |

The bible names more underground places in Veridia that have no interior yet: the Undercroft Cisterns under Valenport, the inside of the Old Mariner's Barrow, the Sunken Village of Vane's Crossing, the Pyre-Fields of Ashbury, the Wreck of the *Silver Sovereign*, the Sheared Spire and Siren's Arch. This doc turns some into new majors and the rest into delves.

Veridia also has a level hole: after the Abbey (to 34) the only content until the Vault (42) is the Sundered Coast's open land. Two of the new majors below fill 34 to 44.

## Shared kit: what exists and what to add

Most dungeons below can be built from parts that already exist; nine general features are missing, and each serves at least two dungeons. Build each one once in Engine (or Solvane's `areas` crate), never as a single-dungeon workaround (Solvane AGENTS.md).

**Already there:** Engine architecture kit (`Architecture::pointed`, `vault`, `stair`, `slab`, `Masonry`, from Engine #399), rooms and openings, `RainBreach`, `BuiltCover` floors for walkers, the Warren voxel carve, `Mechanism::grate`, `key_source` and `progress_door`, the sluice flood clock, the cyclic delve planner and validator, the seven dungeon fittings (cell door, portcullis, grate, grille, strongbox, altar, reliquary), webs, the Wonders kit (living lights, veins, geodes, crystal clusters), local fog, light shafts, swimming, climbing, see-through doorways and water level per point.

| Missing feature | What it does | Dungeons that need it |
| --- | --- | --- |
| Rope and plank bridges | Sagging walkable spans with railings, sway and solids; also the Gnollcrag rope bridge the bible promised | Root-Maw, Sky-Roost, Gnollcrag, Thornwall Estate |
| Moving platforms and gears | Kinematic floors that carry walkers and mobs on a timed cycle, with `BuiltCover` that moves | Cinderwick, Bel-Khaz, Vault (floating alabaster) |
| Hazard surfaces | Lava, slag, blight-mist and scalding steam as one data-driven surface: look, light, damage by `HazardPhase` | Bel-Khaz, Abbey, Ziggurat, Cinderwick |
| Water seen from inside a dome | A dry room inside water: the sea outside drawn through glass, caustics, a walkable membrane | Vault, Cinderwick treasury, Wreck of the *Silver Sovereign* |
| Giant-scale building | The architecture kit at 2 to 3 times scale (steps waist-high, doors 8 m) with human-scale routes cut in | Hall of the Frost-Thane, Sky-Roost, Sheared Spire |
| Flying mobs | Mobs that path in 3D air, land on perches and take off: wyverns, harpies, phoenixes, gargoyles | Sky-Roost, Root-Maw, Sheared Spire, Keep |
| Glass and garden interiors | Greenhouses with broken panes, overgrown beds, hedges and climbing plants indoors | Abbey, Thornwall Estate |
| Candle masses | Hundreds of small flames as one cheap instanced light field with a few real lamps | Abbey nave, Keep, Vault |
| Faction-peaceful dungeons | A whole dungeon turns friendly by standing: guards ignore you, vendors and quest givers appear | Frost-Thane, Sky-Roost, Keep courtyard (Followers of Morvath) |

Lighting rule for every dungeon: the #374 audit found game caves about 5 stops brighter than their targets. Plan each dungeon as dark with pools: short fire reach, eye compensation stopped down, no outdoor grade under rock. The Wonders only work against that dark.

## Veridia: the two missing signature dungeons

Both have a map place, a bestiary entry with wings and three named bosses, and a milestone issue. The ideas below add layout, set pieces and one mechanic per wing to what chapter 03 already says, so the wing issues can be written from them.

### 1. The Blighted Abbey of Saint Veyn (Lv 22–34)

- **Where:** The Ashen Marches, map place `blighted_abbey_of_saint_veyn` at \[3950, 1900\]. Approach along the Iron Quarantine Wall; the Quarantine Wardens' gate camp is the bind point and quest hub, 150 to 200 m from the abbey gate.
- **Story tie-in:** The Ash-Censer Reliquary delve (Lv 20–24) is where the Order of the Weeping Censer first met. Its boss drops a censer chain stamped with the abbey seal, which starts the Abbey quest. Abbot Veyn learned Morvath's necrotic alchemy from the same Hollow Pact that bound Baron Vane, so the Keep's *Tome of the Hollow Pact* opens one optional dialogue with Veyn.
- **Contrast to keep:** above ground it is sunlit, ash-dusted and quiet; below it is wet, warm and rotten. Every wing goes one step from the first toward the second.

**Layout and set pieces**

1. **Quarantine Cloister and Ash-Pyre Yard (22–26).** A square cloister arcade around a courtyard of iron plague-braziers, with the abbey church on the north side and the bell-tower above. *Mechanic: fire burns the mist.* Blight-mist pools in the arcades and lowers healing taken; lighting a pyre brazier (interact, 3 s) clears a 12 m circle for 5 minutes. A pulled acolyte can relight the mist by tipping a censer. *Seen goal:* through the iron screen of the church you see the candle-filled nave and Veyn's sun-staff on the high altar.
2. **Alchemical Greenhouses and Dispensary (25–29).** Three long glasshouses stepping down the hillside, broken panes, fungal beds glowing pale green, copper stills. *Mechanic: spore-bloom cycle.* The big shelf-fungi exhale every 40 s (shared host clock, like the sluice); a pull timed between blooms is clean, a fight caught in one gets a stacking blight. Corvus fights in the middle glasshouse; his censer leaves floor mist that the party has to keep moving out of, and the glass walls give sight lines for ranged pulls from outside.
3. **The Nave of Weeping Candles (27–32).** A tall cathedral with collapsed lancet windows; diagonal shafts of amber fog light the ash motes. Hundreds of candles drip on cracked pews. *Mechanic: candlelight is sanctuary.* Blighted penitents will not step into a lit candle pool; snuffing pools (acolytes do it) opens new paths for them. The Blight-Swollen Matron sits in the infirmary transept; her fight tests cleansing: each acolyte she spawns relights or snuffs pools. *Shortcut:* the rood-screen gate lifts from the nave side and drops you back in the cloister.
4. **Leper Catacombs and Reliquary (30–34).** Low barrel-vaulted cells under the high altar, warm, dripping, roots and fungus through the joints. *Mechanic: false mercy.* Abbot Veyn's healing prayer heals players too, but adds a blight stack; a consecrated font in the reliquary removes stacks, so the fight moves between the altar and the font. *Return:* the abbot's private stair climbs to the bell-tower roof, a view over the whole Marches, and a bell-rope slide back down into the yard.

- **Mobs:** plague doctor acolytes, blight hulks, alchemical oozes, crypt clerics, ash hounds (all in the bestiary, models needed). Reuse modelled ones: stone gargoyle recoloured as ash-gargoyles on the burned tower, roadside skeletons as dead villagers, murk slime recoloured as blight slime, haunted tome recoloured as floating bone-censers, cursed bat swarms in the tower.
- **Bosses:** Apothecary-General Corvus (Lv 28, greenhouse), the Blight-Swollen Matron (Lv 31, infirmary transept), Abbot Veyn the Undying (Lv 34, reliquary). Add a roaming rare: *Sister Cendra*, a fallen choir-cleric who walks the nave aisles singing, whom players can spare (talk) for a quest instead of killing.
- **Loot:** apothecary, blight and consecrated procedural bias; Seeded Relics from chapter 03 (*Beaked Mask of the Apothecary*, *Girdle of Enduring Flesh*, *Saint Veyn's Purifying Lantern*). *Purified Ash-Vials* as a reagent and a cure consumable. Lantern idea: *Saint Veyn's Purifying Lantern* works as a belt lantern that lowers blight stacks nearby.
- **Factions:** kills raise Quarantine Wardens, Aurelia's Hearthkeepers and Solarius; lower the Order of the Weeping Censer.
- **Wonders:** *The Fungal Glasshouse* (existing kind `fungal_hall`, its glow seen through broken glass at night); *The Saint's Window*, a new kind: one surviving stained-glass window that throws coloured light across the ash motes for an hour after sunrise.
- **Engine and kit:** glass and garden interiors, candle masses, hazard surfaces (blight-mist), shared bloom clock (reuse the sluice clock), light shafts through windows. Everything else is in the architecture kit.
- **Mood and light:** pale amber day outside, smoke from the pyres, silver ash falling; inside the nave warm candle pools on black wet stone with long dark between them. Catacombs: green-tinged fungal glow as the only fill light. Sound: one distant warning bell, dripping, slow choir that cuts out when combat starts.

### 2. Vault of the Pale Conclave (Lv 42–52)

- **Where:** off the Sundered Coast, map place `vault_of_the_pale_conclave` at \[-2100, 1750\], under the sea. The Arcane Scholars of Mirelle keep a cliff-top expedition camp (bind point, quest hub) above the Tidal Causeway; at low tide the causeway reaches a ruined seawall tower whose stair goes down to the air-lock.
- **Story tie-in:** this is where the Moon-Sundering was cast. It answers the world's biggest question and hands out the *Astrolabe Key of the Outer Veils*, the attunement for the endgame. Seeds earlier: the Ash-Censer Reliquary's *Pale Astrolabe Nave* Wonder and the Ash Vault's *Concord Astrolabe* both show the same orrery, smaller and broken, so players recognise it here.
- **Feeling:** a palace frozen at the moment of catastrophe. Water held back by failing magic; things hang in the air where they were thrown.

**Layout and set pieces**

1. **Drowned Seawall and Air-Lock Vestibule (42–45).** Swim (or walk the causeway at low tide) along a sunken marble colonnade, then step through a wall of standing water into dry, creaking halls. *Mechanic: the membrane.* Crossing it is a moment: sound changes, water drips off, the sea is now a wall you look into. Coral-crusted ley-sentinels guard both sides. *Seen goal:* from the vestibule, a long glass corridor shows the astrolabe dome glowing far below.
2. **Hall of Fractured Mirrors (44–48).** A long gallery of shattered scrying mirrors. *Mechanic: reflections are doors and dangers.* Mirror-wraiths step out of intact mirrors; breaking a mirror (it has health) stops its spawns but releases a burst of arcane damage around it. Arch-Librarian Seraphine splits into three images; only the one with a real reflection in the floor water can be hurt, which teaches players to read the floor.
3. **Ley-Siphon Conservatory (46–50).** A tall cylinder crossed by sapphire ley-arcs, with broken alabaster platforms drifting round its walls. *Mechanic: moving platforms.* The party rides drifting platforms up and down between galleries; star-ash constructs patrol the rings. The Star-Ash Titan fights on the lowest floor; its gravity-well phase pulls players toward the core, its magic-immune phase pushes the party onto weapons and pets.
4. **Astrolabe Chamber of the Sundering (49–52).** A domed observatory under the sea floor: a translucent dome with sea-leviathans drifting past outside, a floating silver orrery of Solvane and the shattered Pale Crown over raw planar light. Magister Malveron fights here; his time-freeze stops one player in place for 4 s while the rest of the room keeps moving. *Return:* when he falls, the orrery aligns and opens a see-through doorway straight to the cliff camp, a permanent way back.

- **Mobs:** conclave archmages and ritualists, mirror-wraiths, star-ash golems, astral sphinxes (bestiary entries, models needed). Reuse: crag griffin silhouettes as distant shapes outside the dome; mist wraith recoloured violet as unstable arcane phantoms; ivory skeleton regilded as gilded Concord sentinels.
- **Bosses:** Arch-Librarian Seraphine (Lv 47), the Star-Ash Titan (Lv 50), Magister Malveron (Lv 52). Optional: *the Last Apprentice*, a living Human trapped in a time-frozen side room for 600 years. Freeing her is a quest, and she becomes a vendor at the cliff camp.
- **Loot:** arcane, lunar-crystal and astral procedural bias; *Silver Concord Star-Shards* for Level 50 Epic Soulbound Relics; the chapter 03 Seeded Relics (*Mirror-Glass Focus Orb*, *Crystalline Pauldrons of the Moon*, *Staff of the Pale Crown*).
- **Factions:** Arcane Scholars of Mirelle and the Way-Spire Keepers gain; rogue Shadow Pact treasure-hunters (camped in the vestibule) lose.
- **Wonders:** *The Held Sea* (looking up from the vestibule at water hanging above the glass with fish and light shafts), and *Frozen Moment*: a room where a dinner, a falling vase and an archmage's thrown cup still hang in the air.
- **Engine and kit:** water seen from inside a dome (the main new feature; #387 asks for a feasibility study first), moving platforms, hanging objects (static meshes placed mid-air, cheap), reflections in standing water, portal doorway for the return. Swimming exists.
- **Mood and light:** deep turquoise outside, pale violet lunar light inside, gold leaf and white marble. Calm and very quiet; the only loud thing is the creaking of the dome.

## Veridia: five new major dungeons

Arnd asked on 2026-12-11 for more major dungeons of several kinds, not only holes in rock: a partly ruined castle (Duskhollow Keep covers it), a ruin with gardens and an underground like EverQuest's Unrest, and ideas of our own. These five are new proposals, not in the bible yet; each needs Arnd's yes and a map place before it is built. They are picked to give a different kind of place each time and to fill level holes: 2–7 in the capital, 12–20 between Gnollcrag and the Keep, an orc-side 18–24, and 34–44 before the Vault.

### 3. Thornwall Estate (Lv 12–20) — the garden ruin

- **Where:** The Amber Riverlands, on a terrace above the Valen 1 to 2 km upstream of Wayfarer's Rest, visible from the King's Causeway as a line of dark cypress and a broken glass dome.
- **Story:** a Silver Concord merchant-prince's summer villa, later owned by the Thornwall family, who grew rich on Red-Briar smuggling. The last Lady Thornwall, a hedge-witch, tried to make the gardens grow forever and bound the estate to the briar. The family died in the house; the Red-Briar gang moved into the stables and outbuildings and does not go past the hedge maze. Ties to the Red-Briar Bandit Fort pocket (13–18) and to the Red-Briar hedge witch already in the bestiary.

**Layout and set pieces (outside to inside to under, like Unrest)**

1. **Gatehouse, stables and kitchen garden (12–14).** Red-Briar highwaymen and bowmen camp in the outbuildings; a broken iron gate opens on long walled gardens. *Seen goal:* the domed orangery at the end of a 200 m allee of overgrown topiary.
2. **The hedge maze and fountain court (13–16).** A real hedge maze 3 m high with gaps the briar has closed; briar spriggans and forest sprites roam it; the centre is a dry fountain with a bronze statue of Lady Thornwall. *Mechanic: the briar moves.* Every few minutes (host clock) two hedge gaps close and two open, so the route changes; the map remembers the last layout seen. Uses the Hedge feature (`hedge_model`, Engine 0.256) for the walls.
3. **The manor (14–18).** Three storeys, the east wing collapsed so you see rooms open to the sky. Ghosts of the family replay a dinner in the hall (the Keep's spectral toast trick reused); restless servants in the corridors; a library with a hidden stair. Stairs, balconies and a drop through the broken floor down to the cellars as a quick way in for brave players.
4. **The orangery (16–18).** A glass dome full of citrus trees grown into a single knotted mass; giant thorn boars and a forest spider nest in the canopy. Boss here.
5. **Wine cellars, root cellars and the family crypt (17–20).** Under the house: barrel vaults, roots breaking through the masonry, then the crypt where Lady Thornwall's heart grows into the taproot of the whole garden. *Return:* a gardener's tunnel comes up inside the maze centre, beside the fountain.

- **Mobs (mostly existing):** Red-Briar highwayman, bowman, hedge witch, captain; briar spriggan, forest sprite, giant thorn boar, forest spider, highland spirit (as household ghosts), ivory skeleton (servants), bog-stained skeleton (crypt), cave cricket and rats in the cellars.
- **Bosses:** *Captain Rook Thornwall* (Lv 15, stables; Red-Briar captain recoloured, a disowned son), *The Gardener* (Lv 18, orangery; a giant briar spriggan grown into the trees), *Lady Maribel Thornwall* (Lv 20, crypt; hedge-witch ghost whose roots come up through the floor and whose rose petals mark where they will strike).
- **Loot:** garden and briar bias; Seeded Relic ideas: *Thornwall Pruning-Hook* (polearm), *Maribel's Rose Signet* (healer ring), *Orangery Keys* (opens a locked garden shed with a rare seed vendor's stock as a later crafting hook).
- **Wonders:** *The Orangery at Dusk* (sunset through cracked glass onto hanging fruit, with fireflies from `critters`); *The Singing Fountain* (the statue sings when the party stands in the maze centre at night).
- **Engine and kit:** hedges exist; needs glass and garden interiors, a moving-hedge mechanism (reuse `Mechanism` doors with a hedge look), ruined building pieces from the architecture kit, roots through masonry (veins kit drawn as roots).
- **Mood and light:** golden late afternoon in the gardens, long cypress shadows, fallen petals; inside the house dust in light shafts; cellars lit only by a few bandit lanterns and the faint pink glow of the crypt roots.

### 4. The Quarry of Ur-Korrath (Lv 18–24) — the open pit

- **Where:** The Eastern Bloodsteppe, beside Bone-Cairn Ridge and 1 to 2 km from the Shattered Pillar of Korrath. Orc and Umbral characters have no dungeon between Gnollcrag and the Abbey on their side of the map; this is theirs, reachable from Grom-Vash in a few minutes' ride.
- **Story:** the Age I pit where the Stoneborn giants cut the cyclopean monoliths that stand across the steppe. A half-cut monolith still lies in the bottom. Cyclops brutes (degenerate giant-kin) now mine it for the Blood-Fang Exiles, who sell the stone; basilisks nest in the cool lower galleries. Seeds the giants of the Frozen Crown 30 levels early. The Korrath sump delve (14–17) is the old drainage tunnel under the pit, and its Fire-Well Wonder glows up through a grate in the pit floor.

**Layout and set pieces (a descent in the open, then under)**

1. **The rim and the ramp road (18–20).** Blood-Fang raiders and bowmen guard cranes and a switchback ramp road cut into the pit wall. *Seen goal:* from the rim, the whole pit drops away 80 m to the half-cut monolith, with a cave mouth behind it.
2. **The terraces (19–22).** Five working terraces stepping down, each 8 to 12 m high, with scaffolds, ladders, ropes and hoists. *Mechanic: the hoists.* Pulled loads of stone are a fast way down (stand on the platform, pull the lever) and a weapon: cutting a rope drops a block on the terrace below, killing or scattering a camp. Cyclops brutes work here.
3. **The monolith floor (21–23).** The pit bottom, open to the sky, the 40 m half-cut monolith lying in its bed. Manticores circle overhead and land on the monolith. Boss fight on top of the monolith.
4. **The cutters' galleries (22–24).** Square-cut Age I galleries running under the steppe, cool and dark, full of basilisks and of petrified statues (some of earlier adventurers, with readable notes). *Mechanic: petrify gaze.* A basilisk's gaze builds a stone stack while you face it; turning away or breaking line of sight behind a pillar clears it. *Return:* a giant-scale stair (steps 1 m high, with a cut-in human stair beside it) climbs straight back to the rim.

- **Mobs (mostly existing):** Blood-Fang raider, bowman, bonecaller, warlord; cyclops brute, stone basilisk, manticore, honey badger, dust devil (on the rim), steppe lion; hyenas recoloured as quarry dogs.
- **Bosses:** *Overseer Gruul Twice-Branded* (Lv 20, Blood-Fang warlord on the crane platform), *Old One-Eye* (Lv 23, an old cyclops on the monolith who throws stone blocks), *The Grey Gaze* (Lv 24, existing named basilisk moved into the galleries, or a new elder basilisk).
- **Loot:** stone and steppe bias; *Monolith Chips* reagent; Seeded Relic ideas: *One-Eye's Quarry Maul*, *Gorget of the Unblinking* (petrify resistance).
- **Factions:** Iron-Tusk Clans gain, Blood-Fang Exiles lose (the orc start town's quest giver sends you).
- **Wonders:** *The Waking Monolith* (on a clear night, Age I runes on the monolith glow one by one to the Pale Crown); the Fire-Well glow seen up through the grate.
- **Engine and kit:** mesas and strata land exist (Engine 0.203); needs a pit cut into the land by data (a stepped landform), giant-scale stairs, hoist platforms (moving platforms), rope-cut falling blocks (a dynamic body on a trigger), flying mobs for manticores.
- **Mood and light:** hot, white noon light, red dust, hard shadows on the terraces; the galleries are cold blue with a single shaft of sun from a cut in the roof.

### 5. The Undercroft Cisterns of Valenport (Lv 2–7) — the city underworld

- **Where:** under Valenport, entered from three places: a dock drain, a grate in the Exchange Wharf and a cellar door behind the Dusk Lodge hall master (the bible already places smugglers and Shadowknight whispers here).
- **Story:** Concord-era rainwater cisterns under the harbour city, now smugglers' roads. The cellar-skeletons are the city's first dead, sealed in when the Basilica was built over their ossuary.
- **Layout:** a brick sewer ring (rats, oozes) round four vaulted cisterns; a smugglers' wharf in the largest (Cliff-Bandit footpads, a fence who is a vendor if you are friendly); a sealed ossuary under the Basilica (drain skeletons, restless bones). *Mechanic: the tide gate.* At high tide (shared host clock) the lower ring floods knee-deep and the smugglers' boats can row out; at low tide a dry shortcut to the sea opens.
- **Bosses (existing):** *King Gnawbone* (Lv 5, rat king), *Lady Morren* (Lv 7, smugglers' boss), plus *the First Warden* (Lv 7, a skeleton in Concord armour in the ossuary).
- **Why:** every EverQuest city had its sewer; it gives the human capital a dungeon on day one and is the gentlest place to learn pulling, doors and keys. Shadowknights and necromancers get their guild quest down here.
- **Kit:** the hollow carve and the cyclic delve planner suffice; water level per point for the tide; the city's own cellar door mechanism.
- **Mood:** wet brick, lamp pools from smugglers' lanterns, a shaft of daylight through each street grate with feet passing above.

### 6. The Wreck of the *Silver Sovereign* (Lv 34–40) — the tidal wreck

- **Where:** The Sundered Coast, on the tidal flats below Siren's Arch (both are bible landmarks), 1 to 2 km from the Mirelle scholars' camp. Bridges the hole after the Abbey.
- **Story:** the Concord treasure galleon that carried the Conclave's star-shards to the Vault, thrown onto the reef by the Sundering's tsunami and broken in three. Its cargo is why the Vault can be found at all: the captain's log in the stern gives the air-lock's tide timing, which is the Vault's key quest.

**Layout and set pieces**

1. **The tidal flats (34–36).** Bow, midships and stern lie 60 to 100 m apart on a reef, with star-ash glowing violet in the wet sand at night. Giant shore crabs, sea-drakes on the rocks, rogue Shadow Pact treasure-hunters with a dig camp.
2. **The bow and Siren's Arch (35–38).** The bow is jammed into a sea cave under the arch. Sirens sit on the arch and in the cave. *Mechanic: the song.* A siren's song draws players toward the water each second they stand in its sound; earplugs (a consumable from the scholars) or a bard's counter-song stop it.
3. **Midships (36–39).** Three decks tilted at 25 degrees, half full of water, cargo holds of rotted crates and Concord chests. Drowned sailors and barnacled Concord sentinels.
4. **The stern and captain's cabin (38–40).** Upside down, the cabin's floor is its ceiling; the captain's ghost and his kraken-bound bargain. Boss here.

- **Mechanic for the whole dungeon: the tide.** A real tide on a shared host clock (about 12 minutes from low to high). At low tide you walk between the pieces; at high tide the flats flood, the lower decks fill, swimmers can reach the stern's sea-door shortcut, and kraken-spawn come up the channels. Players plan runs around it; nobody is ever trapped, because each piece keeps a dry deck.
- **Mobs:** shore crab (recoloured giant), crag griffin (on the arch), drowned pirate and tidal elemental (bestiary entries from Cinderwick, models shared later), ivory skeleton regilded as Concord sentinels, sirens (MetaHuman humanoid mobs with a fish-scale look), murkwatcher recoloured as kraken-spawn.
- **Bosses:** *Mother of the Arch* (Lv 37, siren matriarch), *Bosun Hale Grey-Lung* (Lv 38, drowned boatswain with an anchor), *Captain Aurel Severin* (Lv 40, the ghost captain whose fight calls kraken arms through the hull).
- **Loot:** sea and Concord bias; the *Captain's Log* (Vault key quest); Seeded Relic ideas: *Severin's Tide-Compass* (shows tide time), *Siren-Scale Mantle* (resist charm).
- **Wonders:** *The Star-Ash Shallows* (glowing sand and tide pools at night; existing `mirror_pool` look adapted); *The Upturned Cabin* (candles still burning, upside down, wax dripping up).
- **Kit:** swimming and water levels exist; needs a tide clock driving water level and spawns, tilted interiors (architecture kit pieces rotated, with `BuiltCover` that follows the tilt), wreck props from AssetGenerator (`prop.boat` exists for small boats; a broken galleon hull is new).
- **Mood:** grey-green storm light by day, violet glow on the flats at night, constant surf; inside the hull green water light through gaps and the creak of timber.

### 7. The Sheared Spire (Lv 38–44) — the broken tower

- **Where:** The Sundered Coast, the bible's Sheared Spire: half a Way-Spire cut clean by the tsunami, still sparking against storm clouds on a sea stack. Reached by a causeway of fallen columns.
- **Story:** the Way-Spire Keepers' coastal tower, broken when the Conclave pulled the moon's light through the Way-Spire network. Its surviving half still channels wild ley power; star-ash constructs and planar things leak through. The Keepers want it shut, the Mirelle scholars want it studied. A stepping stone to the Vault: it teaches floating platforms and gravity before the Vault asks for them.
- **Layout:** a climb, not a descent. (1) The column causeway and the drowned base (38–40), arcane phantoms and sea-drakes. (2) The cut floors (39–42): each floor ends in open air where the tower was sheared; walk round the broken edge in the wind. (3) The gravity rooms (41–43): where the ley-core leaks, gravity tilts by 30 to 90 degrees in parts of the room, so players walk on a wall for a stretch. (4) The open top (43–44): a broken platform at 120 m in a lightning storm, the ley-core floating above it. *Return:* a controlled fall: the core's lift carries players gently down the open shaft to the base.
- **Mobs:** arcane phantoms (mist wraith recoloured), star-ash golems, astral sphinxes (shared with the Vault), crag griffins and sea-drakes as flyers, ivory skeletons as dead Keepers.
- **Bosses:** *Keeper-Prime Ostra* (Lv 41, the last Keeper, bound into the tower's wards), *The Unmoored Core* (Lv 44, the ley-core itself as a crystalline elemental that throws gravity wells).
- **Loot:** ley and storm bias; *Way-Spire Fragments* that unlock a Way-Spire travel node here once the core is calmed.
- **Wonders:** *The Cut* (standing at the sheared edge, the other half of the spire visible underwater below); *Lightning in the Core*.
- **Kit:** giant-scale and vertical architecture, local gravity volumes (new; a character with a changed up vector), flying mobs, wind and lightning from the weather spots that the Keep already uses (`weather.json` spots).
- **Mood:** storm, rain blown sideways, violet-white sparks, the sea far below.

## Veridia: sixteen new delves

Arnd wants many smaller places between pockets and full dungeons (little caves, filled ravines; 1 to 3 camps, 5 to 15 minutes, each with a Wonder), about 8 per region; Veridia has 3. These 16 bring every region to at least two, mostly at bible landmarks that have no interior yet. Most can come out of the existing cyclic delve planner with a new theme; the ones marked *hand* need a hand-laid layout. Bosses in italics already exist in the bestiary as named mobs of that region, so they get a home instead of a new model.

| Delve | Region | Lv | Kind | Hook and boss | Wonder |
| --- | --- | --- | --- | --- | --- |
| Old Mariner's Barrow | Suncoast Downs | 6–9 | Barrow, *hand* | Inside the bible barrow whose field is already a pocket; ship-burial chamber with a stone longship; *Sir Aldric the Unburied* (Lv 10) | Lamps lit in the stone ship's hull at night |
| Sea-Cliff Roosts | Suncoast Downs | 7–10 | Cliff caves | Harpy caves in the chalk cliff, ledges over the surf; *harpy matriarch* | `daylight_grotto`: surf light on a cave roof |
| Barrow-Hill | Brambleford Vale | 6–9 | Barrow | The overgrown barrow the bog skeletons crawl out of; *Silent Moll* (Lv 8) | `root_cathedral` under the hill's oak |
| The Mill-Race | Brambleford Vale | 5–8 | Water tunnels | Under the Great Mill: wheel pit, sluices, snapping turtles; *Keel Nine-Nails* (Lv 6) | The great wheel turning in the dark, lit by gaps |
| Split-Tooth Ravine | Oakhaven | 9–12 | Filled ravine, *hand* | A deep ravine roofed by fallen pines and silk; giant spiders; *Widow Nettlecoil* (Lv 10) | `silk_canopy` with dew in morning light |
| Griffin Shelf | Oakhaven | 11–14 | Crag caves | Young griffins' nest caves high on the limestone tooth, reached by climbing; new named griffin hen | View over the whole Pineward from the nest |
| Mist Ferry Cellars | Amber Riverlands | 13–16 | Flooded house | The ferry-house sank into the bank; mist wraiths at night; *Amber-Eye* (Lv 16) | `wisp_water` in the drowned ferry hall |
| Crocodile Bend Sinkhole | Amber Riverlands | 14–17 | River cave | A sinkhole where the Valen bend runs underground; *Gnarljaw* (Lv 18) | Light through the river from below |
| The Ash-Well Cisterns | Grom-Vash | 5–9 | City cistern | Bible landmark under Grom-Vash; scorpions and hyenas in the dry wells; *Cackling Mazra* (Lv 10) | `cinder_vent` warming the cistern |
| Redstinger's Hollows | Grom-Vash | 7–10 | Sand caves | Scorpion burrows under the Red-Scrub Flats; *Redstinger* (Lv 8) | Glittering mica sand falling in a light shaft |
| Caravan Pool Grotto | Eastern Bloodsteppe | 17–20 | Oasis cave | The spring under the Nomad Oasis, held by Blood-Fang; *Scarmane* (Lv 21) | Blue spring pool with fish in the desert |
| Vane's Crossing | Duskhollow Fen | 18–22 | Drowned village, *hand* | The bible's sunken village: walk the roofs, wade the lanes, dive into houses; Vane's cursed villagers; new *Reeve Hollis* | A church bell under the water that tolls by itself |
| The Drowning Sink | Duskhollow Fen | 20–24 | Sinkhole cave | The sink under the Black Mere; marsh lights and murk slimes; new *marsh-troll* boss | `glow_jellies` drifting in a flooded dome |
| Pyre-Field Catacombs | Ashen Marches | 26–30 | Village crypt | Under Ashbury's burned chapel; ash hounds and blight dead; new *Sexton Grieve* | Ash falling through a burned floor onto old bones |
| Star-Circle Barrow | Ashen Marches | 28–32 | Druid barrow | Under the Blight-Edged Star-Circle, where the rot started; corrupted bark-wardens (shared with Root-Maw) | `living_veins` of sap fighting the rot |
| Mirelle's Flooded Dig | Sundered Coast | 42–46 | Excavation | The scholars' dig into the toppled Concord columns, flooded by a breach; star-ash constructs | `concord_murals` uncovered under the sea wall |

Good delve practice from the three that exist: one visible goal, one key, one shortcut back, a party that cannot get stranded, and a Wonder in the climax room. The planner's six beats (`seen-goal`, `seen-key`, `lock-key`, `barred-return`, `drop-in`, `gallery`) cover all of these.

## Other continents: six signature dungeons

These six need their continent's land, regions and towns first, so they are later work; the ideas are here so the land can be laid out with the dungeon's approach in mind. Bestiary entries and named bosses exist for all six; almost no models do. Each gets one mechanic per wing, like the Veridia dungeons.

### 8. The Sunken Forge of Bel-Khaz (Lv 18–30) — Ironspine Highlands

- **Approach:** from Khaz-Dûrn up a snow road to a dwarf gate half buried in scree; a goblin scrap camp sits in the gateway. The dungeon is a vertical shaft round a colossal crucible, with glacial meltwater coming in at the top and magma at the bottom.
- **Wings and mechanics:** (1) *Ore-Hoist and Slag Tunnels* (18–22): mine-cart rails; *mechanic:* ride a cart down a run (a moving platform on rails) past camps, or walk the long way. (2) *Clockwork Sluice-Gates* (21–25): *mechanic:* steam vents on a timer that the party can trigger with valves to block a chasing train; Foreman Rust-Spanner's control room holds the Sluice-Key. (3) *Great Crucible Floor* (24–28): catwalks over slag canals; *mechanic:* opening the sluice floods a canal with meltwater, which crusts the slag and makes a new path (and steam clouds that break line of sight); the Slag Colossus sheds burning plates that cool into adds. (4) *Magma-Heart Foundry* (27–30): Runesmith Thorek's anvil over a lava pool; each hammer blow sends a fire wave across the floor ring by ring. *Return:* the restored hoist lifts the party back to the gate.
- **Mobs:** goblin scrap crew (modelled), steam sapper, slag golem, young lava drake, flame elemental, Bel-Khaz dead; reuse rock hounds and cave crickets as forge vermin, cavern rats.
- **Loot and faction:** *Bel-Khaz Tempered Ore* for masterwork smithing; Khaz-Dûrn standing; Seeded Relics from chapter 03.
- **Wonder:** *The Turning Gears* (the great bronze gears visible through steam where melt and magma meet); *The Singing Seam* kind reused for a star-metal vein.
- **Kit:** hazard surfaces (slag, lava, steam), moving platforms on rails, flowing-water levels that change by mechanism (sluice clock), big gear props (AssetGenerator `rig` with `spin`).
- **Mood:** orange up-light from magma against turquoise meltwater, steam everywhere, deep hammering that never stops.

### 9. The Root-Maw Abyss (Lv 25–38) — Chasm of Falling Roots

- **Approach:** in Vael-Root's forest the ground opens into a 300 m sinkhole crossed by redwood taproots. Sylvan wardens keep a last outpost on the rim.
- **Wings and mechanics:** (1) *Hanging Root-Bridges* (25–29): plank and rope walkways between roots; *mechanic:* knock-back near an edge means a fall to the next level (never death on the first fall: nets of root catch you one tier down, an EQ-style "oops" shortcut). (2) *Sap-Weeping Gallery* (28–33): rings cut in the cliff where amber sap and violet shadow-veins bleed; *mechanic:* shadow-sap pools turn mobs that stand in them stronger, so pull them off the pools; Thorn-Warden Briarsong. (3) *Spore-Choked Throat* (31–36): a spiral down glowing shelf-fungi; *mechanic:* fungi bounce you down a level (a quick way down, one-way); mind-leeches charm the last party member in line. Arch-Weaver Vexis on the obsidian balcony. (4) *Abyssal Maw Floor* (34–38): black water under waterfalls, the Mycelial Leviathan coiled round the deepest taproot; continues into the Deep Basalt Caverns as a link between zones.
- **Mobs:** bark warden, Drath shadow-binder and assassin, mind leech, crystal spider, spore-maw myconid; reuse forest spiders and tunnel weavers recoloured as crystal spiders, lumen slimes, glow jellies as harmless life.
- **Loot and faction:** *Tears of the Deep Root* (druid and Sylvan relic reagent); Vael-Root and Sylvaris gain, House Drath loses; rival Umbral houses as an alternative side.
- **Wonder:** *The Falling Roots* (looking straight down the shaft at glowing fungus 300 m below); `living_veins` and `fungal_hall` kinds at scale.
- **Kit:** rope and plank bridges, flying mobs (cavern drakes), huge vertical carve (the Warren carve at 300 m depth with streaming), catch-nets as safe fall volumes.
- **Mood:** green daylight from the top fading to amber sap glow and violet veins; mist; distant waterfalls.

### 10. Cinderwick Under-Vaults (Lv 28–40) — Ashen Archipelago

- **Approach:** two doors as the bible says: a sewer grate in goblin Cinderwick and a sea-gate in the Emerald Reef cliffs. Both are see-through doorways; a party can enter from both and meet in the middle.
- **Wings and mechanics:** (1) *Soot-Choked Bilge Sewers* (28–32): brick aqueducts and leaking steam-pipes; *mechanic:* turn pipe valves to vent steam onto a camp or clear a passage. (2) *Spinning Gear-Works* (31–36): a vertical room of rotating Concord cogs; *mechanic:* cog teeth are moving platforms on a tidal cycle; ward-turrets reset the cycle if not shut down. The Tide-Clock Automaton reflects spells during its gear shifts. (3) *Smugglers' Drydock Cove* (33–38): a beached corsair brigantine as a multi-deck bandit fort under a volcanic blowhole; Bilge-Baron Skrixx on his swivel cannon (his cannon can be turned on his own crew). (4) *Governor's Drowned Treasury* (36–40): flooded vaults with air pockets; *mechanic:* breath and air pockets (swimming exists); Captain Marlowe's ghostly broadsides.
- **Mobs:** Red-Sail cutthroat, clockwork arachnid, tidal elemental, drowned pirate; goblin scrap crew recoloured as cartel tinkers; shore crabs; murkwatcher as trench-kraken.
- **Loot and faction:** tinker schematics; black-market ledgers turned in to the Cinderwick Cartels or the Valenport Admiralty (a real choice).
- **Wonder:** *The Blowhole Ship* (sunbeam through the cave roof onto the ship's lantern-strung rigging, the bible's set piece).
- **Kit:** moving platforms (gears), water seen from inside (treasury), two entrances to one dungeon, wreck props shared with the *Silver Sovereign*.
- **Mood:** brass and soot, turquoise water glow, hissing pipes, lantern strings; the treasury is cold blue and silent.

### 11. Ziggurat of the Shattered Fang (Lv 35–48) — Veil-Scarred Basin

- **Approach:** through jungle to a basalt ziggurat draped in waterfalls, with an emerald Veil-Tear in the sky straight above it, visible from far across the basin. Drakeborn mercenary camp from Solkara at the jungle edge.
- **Wings and mechanics:** (1) *Waterfall Forecourt and Serpent Steps* (35–40): open plazas and jungle ambushes; *mechanic:* basilisk petrify gaze (shared with Ur-Korrath, so players already know it). (2) *Drowned Sluice-Temples* (38–43): corridors where waterfalls pour through serpent jaws; *mechanic:* turning dragon-head sluices redirects waterfalls, which opens dry passages and floods others (water level per point plus mechanisms); Kaelor in the sluice vault. (3) *Hall of Shed Scales* (41–46): green fire braziers and sacrificial pools; *mechanic:* poison stacks that only the pools' antidote herbs or cures remove; Hierophant Ssketh with temple cobras. (4) *Rift-Altar Summit* (45–48): the top platform in a tropical storm under the Veil-Tear; Azzaroth descends in phases, and lightning strikes where green marks appear.
- **Mobs:** Scale-Kin spear guard, naga priestess, emerald basilisk, temple cobra, jade serpent construct, Veil-spawn; badlands basilisk (modelled) recoloured emerald; mire alligators in the sluices.
- **Loot and faction:** Solkara standing; *Veil-Touched Fang Shards* for Lv 45+ relic quests; scale-forged imbuement vessels.
- **Wonder:** *The Tear Overhead* (green lightning across the waterfalls from the summit); a hidden *jade garden* in a sluice vault.
- **Kit:** waterfalls redirected by mechanism, hazard surfaces (Veil-fire), rain and lightning (weather spots), outdoor-to-indoor-to-summit transitions, a sky Veil-Tear effect (rift effect exists from the magic-planes work).
- **Mood:** wet black basalt, emerald fire and lightning, warm rain, roaring water.

### 12. Hall of the Frost-Thane (Lv 48–58) — Sundered Fjord

- **Approach:** along the fjord to a fortress carved into the glacier wall, its furnace-braziers visible for kilometres at dusk. Players allied with the Stoneborn walk in through the front gate peacefully.
- **Wings and mechanics:** (1) *Brazier Ramparts and Gate of Skulls* (48–52): giant-scale walls; *mechanic:* scale itself: steps waist-high, human-sized side routes, giants that step over walls you must walk round. (2) *Great Mead-Hall of the Jotun* (50–55): a feast hall heated by piped steam; *mechanic:* feasting giants are neutral until the hall's horn is blown (by a careless pull or a patrol) and then the whole hall wakes, an EQ-style social aggro lesson; Jarlkona Skadi and her war-bears. (3) *Rune-Anvil Barracks and Foundry* (52–56): *mechanic:* glacier golems wake when runes on the floor are stepped on; War-Smith Hrungnir superheats the anvil floor in rings. (4) *Throne of the Frost-Thane* (55–58): King Torvald in an obsidian and ice cavern; cleave arcs telegraphed on the floor, blizzard phases that drop visibility.
- **Faction reality:** with Stoneborn standing the whole hall is friendly: quest givers, a giant smith vendor, imbuement quests. With Scalebound standing it is a dungeon. This is the faction-peaceful dungeon feature in its full form.
- **Mobs:** frost giant, obsidian berserker, polar war bear, frost troll, glacier golem, blizzard elemental; shaggy mammoth (bestiary) as war-mammoths; hill giant (modelled) as a scale reference and recolour base for young giants.
- **Loot:** glacial-iron procedural arms; *Rune-Etched Giant Armor* vessels; *Torvald's Severed Helm* for the Scalebound epic.
- **Wonder:** *The Fossil Hall* (dragon skulls the size of houses hung from the mead-hall roof); *The Aurora Gate* (aurora seen through the hall's ice windows).
- **Kit:** giant-scale building, faction-peaceful dungeon, snow and blizzard weather spots, steam pipes (hazard surfaces), big creatures (Engine handles size; animation and navigation for 8 to 12 m mobs need checking).
- **Mood:** orange fire against blue ice, blowing spindrift, enormous silhouettes, deep drums.

### 13. Sky-Roost of Vaelryx (Lv 52–60) — Aurora Peaks

- **Approach:** the highest summits, reached by wind-bridges of basalt and ice over a cloud sea. Scalebound allies are received as guests; Stoneborn allies attack.
- **Wings and mechanics:** (1) *Wind-Bridge Ascent and Wyvern Aerie* (52–56): *mechanic:* wind gusts on a cycle push players across the bridges; crouching or standing behind wind-stones holds you. (2) *Gallery of Fallen Titans* (54–58): petrified giant war-banners and a planar doorway; Kaelithra, the storm dragon guarding the Veil-Gate, calls elemental adds through it. (3) *Hoard-Caverns of Frozen Gold* (56–59): geothermal caves full of melted Concord gold; *mechanic:* treading on the hoard wakes hoard-wraiths and makes noise that draws drakes; Aurelion the Cinder-Wing and cave-in tremors. (4) *Crown-Rim Perch* (58–60): a circular ice crater open to the Pale Crown and auroras; Vaelryx fights in the air and on the rim in phases (wind buffets, glacial breath, star-ash meteors).
- **Mobs:** frost drake, honor guard (Drakeborn), crystal wyrm, star-ash phoenix, Veil-herald; crag griffins as wild flyers; canyon drake hatchling recoloured as frost hatchlings.
- **Loot:** pinnacle dragon-scale procedural loot; *Veil-Touched Dragon-Tear* and *Essence of the First Sculpting*; Seeded Relics from chapter 03.
- **Wonder:** *Under the Crown* (the whole arc of the Pale Crown with auroras from the perch); *The Cloud Sea* from the highest bridge at sunrise.
- **Kit:** flying mobs and a flying boss (the biggest open feature), rope and stone bridges, wind volumes that push characters, giant-scale caverns, faction-peaceful dungeon, night sky and auroras (night sky work exists; auroras are new).
- **Mood:** thin cold air, blinding snow light by day, auroras and the Pale Crown by night, wind that never stops.

## Suggested order and open questions

Recommended order: finish the Keep, then add cheap delves while the garden ruin and the Abbey are designed, then fill Veridia's levels before the Vault, and leave the other continents until they have land. Each step reuses the kit the step before proved.

1. Finish Duskhollow Keep (#379 to #383) and write the "dungeon bar" from it: route, discoveries, recovery, return, laptop frame rate.
2. Undercroft Cisterns and the first eight delves (two per start region: Old Mariner's Barrow, Barrow-Hill, Split-Tooth Ravine, Ash-Well Cisterns and their pairs). Mostly existing planner, creatures and named bosses.
3. Thornwall Estate, the garden ruin. Arnd's agreed order of 2026-12-11 was Keep, then an Unrest-like garden ruin, then the Abbey. It builds glass and garden interiors, which the Abbey then reuses.
4. Blighted Abbey (#386), adding candle masses and blight-mist. Then the Quarry of Ur-Korrath, with the remaining Veridia delves alongside; the quarry adds moving platforms and flying mobs.
5. Wreck of the *Silver Sovereign* and the Sheared Spire: tide, tilted interiors, local gravity, a step up toward the Vault.
6. Vault of the Pale Conclave (#387), after its dome feasibility study.
7. The other continents' six signature dungeons, each after its land.

**Open questions for Arnd** (the five new majors and sixteen delves are proposals until he says yes):

- Are the five new majors wanted, and do their places on the map work (Thornwall upstream of Wayfarer's Rest, Ur-Korrath by Bone-Cairn Ridge, both new sites on the Sundered Coast)?
- Should the new majors go into the bible's chapter 03 as dungeons 11 to 15, or stay "lesser dungeons" below the ten signature ones?
- The 2026-12-11 dungeon questions are still unanswered: alpha scope (Keep after alpha?), respawn times (15 to 20 minutes for camps, about 1 hour for bosses), and a bind shrine near each door.
- Flying mobs are needed by four places; is Engine work on 3D air pathing approved, or should flyers land and fight on the ground for now?
- Shared host clocks drive the spore blooms, tides and moving hedges. Should a party member alone ever be able to stop such a clock (a lever), or are they always world-wide?
