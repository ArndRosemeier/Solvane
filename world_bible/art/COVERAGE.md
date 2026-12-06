# Picture coverage: what the World Bible shows, and what it still only describes

Audit of World Bible v1.2 (chapters 01–06) against the nine plates in this folder, 2026-12-05.
Updated 2026-12-06 (0.022): 13 creature sheets for Veridia in [`creatures/`](./creatures/).
Solvane's rule is that everything visual has a picture before it is built. This file lists what
has none, in the order it should get one.

## The short version

- **The bible names about 250 visual things; 9 pictures cover parts of about 25 of them.** Every
  one of the 9 is a mood painting. **Until 0.022 there was no measurable sheet anywhere**: no
  turnaround, no height chart with a grid, no swatch card, no map, no view from the game camera.
  Creature sheets now exist; the rest still does not.
- **Creatures are the largest gap.** Of roughly 40 creature designs that need a new rig (no
  Actors body to start from), one has a picture (an unnamed dragon in plate 06). AssetGenerator
  has 15 creatures today, none of them made for Solvane. For creatures a front/side/back sheet is
  not only a reference: it is the input AssetGenerator's `tools/fal3d.py` turns into a mesh.
  **0.022 adds 13 sheets for Veridia's creatures** (gnolls, the slice's small and wild threats, Duskhollow's spectres and
  gargoyle, the Blight stages): see "Creature sheets" below.
- **Peoples come from Actors for now** (Arnd, 2026-12-05). Their canonical pictures should be
  renders of the Actors characters themselves, which makes them reachable by construction. Plate
  08 then stays a mood piece; where it disagrees with Actors (below), Actors wins.
- **Drift has already started.** The Pale Crown is drawn three different ways, the intact moon
  Vespera is in no picture at all, and the one Veil-Tear picture breaks the chapter 05 rule for
  Veil-Tears. Details in "Drift found in the existing plates".
- **Style:** all 9 plates are photoreal offline renders. The plate 07 calibration
  (`calibration/plate07`) shows how far Engine is from them today. New sheets should be made so
  that Engine and AssetGenerator can reach them: see "How the new pictures should be made".

## What counts as covered

| Level | Meaning |
| --- | --- |
| **None** | Only words. |
| **Mood** | It appears in a painting, but you cannot measure it: no scale, angle, colour values or other views. |
| **Sheet** | A picture you can check a build against: turnaround (front, side, back) on a neutral background, height chart with a metre grid, colour swatches with hex values, top-down map with a scale bar, side section, or a view from the game camera. |
| **Canonical** | A sheet that the owning chapter links as the reference, so any build that differs is wrong. |

Before 0.022 nothing was above **Mood**. The 13 creature sheets in `creatures/` are the first at **Sheet** level: a 0.5 m grid measured from a 1.80 m human silhouette, colour swatches with hex values, and turnarounds for the creatures that need a rig first.

## Drift found in the existing plates

These are places where the pictures already disagree with each other or with the text. Without
a canonical sheet, each build would pick one at random.

| # | Where | What disagrees | Fix |
| --- | --- | --- | --- |
| 1 | Plates 01, 07, 08 (and 02) | The Pale Crown is three different objects: in 01 and 07 a round moon with a comet-like debris trail through it; in 08 a cracked half-moon with a few chips and no ribbon at all. Chapter 01 §2.1 and chapter 05 §2.1 want a cracked Heart-Shard at the apex of a tilted ribbon that runs horizon to horizon. | P0 sky sheet (gap 1). |
| 2 | All plates | **Vespera**, the large intact pearl-gold moon with dark basalt seas (chapter 01 §2.1), is in no picture. The sky has two moons; every plate shows one. | P0 sky sheet (gap 1). |
| 3 | Plate 05 | The Veil-Tear is a bright green glowing rift spiralling out of the clouds. Chapter 05 §2.3 says Veil-Tears are optical ruptures (heat haze, lensing, dark storm silhouettes), "never opaque glowing portals", with bloom capped at 1.8× local exposure. | P1 Veil-Tear look card (gap 15). |
| 4 | Plate 08 | The Halfling has a child's face and proportions, and the Goblin's head is cartoon-large. Chapter 05 §1.5 rule 3 and §4.1 forbid both (`MAX_HEAD_SCALE = 1.10`, adults only). | Actors lineup render replaces plate 08 as the reference (gap 3). |
| 5 | Plate 08 | Measured in the image, the Giantkin is about 2.5× the Goblin and 1.4× the Human. The bible sells a 3.76× span (0.85 m Goblin to 3.20 m Giantkin); the plate shows the short end of the Giantkin band and the tall end of the Goblin band. | Same: lineup with a metre grid at minimum, typical and maximum height (gap 3). |
| 6 | Plate 03 | The standing stones (rough mossy monoliths, glowing cyan runes, a glowing ring on the ground) mix both travel networks: Star-Circles are "moss-draped basalt henges", Way-Spires are "carved-marble obelisk rings" humming "pale sapphire". Nobody can tell which one this is. | P1 sheets for both (gap 12). |
| 7 | Chapters 02, 03, 04 | Regional mounts have different names and animals per chapter: 02 says "ash-striders" and "woolly rams", 03 says "bioluminescent cavern-striders", "crested ember-runners", "shaggy frost-chargers", 04 says "Dusk-Stalker Shadow-Panther", "Scale-Runner Drake-Steed", "Ironcrag Giant Ram", "Frost-Tusked War-Mammoth". None is pictured. | P2 mount lineup (gap 21); chapter 04 owns bestiary, so its names should win. |
| 8 | Plate 09 | The caption promises "Stage III Blight-twisted horrors"; the plate shows plague doctors and skeletons, no living Blight victim. The four Blight stages (chapter 04 §4.3) have no picture. | P2 Blight stage sheet (gap 19). |
| 9 | Plate 06 | One dragon, unnamed, with no scale against anything. Three named Elder Dragons (Vaelryx, Aurelion, Kaelithra) and the Crag Wyvern must read as different animals. | P2 dragon sheet (gap 22). |
| 10 | Chapters 03, 04, 06 | Gnollcrag's war-chief was *Krag-Jaw* in 04 and *Ironmaw* in 03, 06 and `data/loot.json` (GAPS NAM-01). | **Resolved 0.022:** Ironmaw everywhere (03 owns the dungeons). |
| 11 | Chapters 03, 04 | The beasts the Redjaws keep have five names: "chained dire-hounds" and "rabid dire-wolves" (03), "hound-guards" (03, Grizzak), "War-Hyenas and Grey Wolves" (04 §4.4) and "War-Hyenas, Timber Wolves" (04 §4.6). | **Decided (Arnd, 0.037):** war-hyenas (the chained beasts at the palisade and Grizzak's hound-guards) plus rabid grey wolves; both Actors-ready. Chapters 03, 04 and `data/bestiary.json` (`war_hyena`, `grey_wolf`) use these names. |
| 12 | Chapters 03, 04 | Griffin size. 04 §4.1 C makes the Tamed Alpine Griffin a ridable mount, so the adult needs about a war-charger's 1.6 m at the shoulder. The sheet's adult came out at 1.25 m (1.80 m to the head) after three tries; the image model keeps it smaller. | **Decided (Arnd, 0.037):** 1.6 m at the shoulder. The sheet settles the look, the number the size; AssetGenerator's `creature_adult_griffin` is built to it. |
| 13 | This file | The P1 list below missed the Lv 1–12 threats Chapter 03 puts in Veridia's starting zones: coastal harpies, briar-spriggans, giant forest spiders, young griffins, grave-wisps, highland spirits. | **Fixed 0.022:** sheets c06–c10; listed under gap 6. |
| 14 | Chapters 03, 04 | Chapter 03 has stone gargoyles and blood-wraiths in Duskhollow Keep, and oozes, rats, spriggans and spiders in the starting zones; Chapter 04 had no entry for any of them. | **Fixed 0.022:** Chapter 04 §4.4.7 lists them with their sheets. |

## Coverage by area

| Area | What the bible names | Pictures today | Level |
| --- | --- | --- | --- |
| Sky | Sol, Vespera, Pale Crown at 4 latitudes, 5 times of day, Star-Ash fall, aurora, weather on 4 continents | 01, 02, 07, 08 (Pale Crown), 06 (aurora) | Mood, inconsistent |
| Light and materials | 4-tier light hierarchy with Kelvin values, 6 material classes dry and wet, 5 continent palettes and 11 capital palettes (about 40 hex colours) | 07 (torch and moon) | Mood |
| Peoples | 10 races, male and female, Crossbloods, skin and pattern ranges | 08 | Mood (Actors to supply sheets) |
| Classes and gear | 14 class silhouettes, 4 armour weights, about 10 cultural armour styles, 6 material tiers, 5 rarity looks, about 15 weapon and shield bases, 4 light sources, 6 class foci, 14 Soulbound Relics, faction heraldry | 07 and 08 show 5–6 unlabelled adventurers | Mood, unlabelled |
| Creatures | About 110 families or named individuals (table below) | 06 (one dragon), 07 (tiny ghosts), 09 (skeletons, plague doctors); 13 sheets in `creatures/` (0.022) | About 25 of 110: the Veridia ones at **Sheet**, the rest Mood or none |
| World | 4 continents + Under-Roots, 30 zones, 11 capitals, highways | 03, 04, 05, 06 (one vista per continent) | Mood; no world map, no zone map |
| Dungeons | 10 dungeons, each with 4 wings, a set-piece view and 3 named bosses | 05 (Ziggurat outside), 07 (a keep gate at night, probably Duskhollow) | Mood; no layout |
| Travel | 6 Way-Spires (one sheared), 5 Star-Circles, 3 ship types, wayposts | 03 (ambiguous stones) | Mood, ambiguous |
| Eras | 4 building languages (chapter 05 §5.1) | 02, 05, 06, 07 show some | Mood; no side-by-side |
| Outer Veils | 4 Elemental Veils, the Astral Shard, 9 Dominions | none | None |
| Props | Era props, plague braziers, bone totems, Venom Totems, Echo-Gravestones, siphon engines, crafting stations | 07, 09 show a few | Mood |
| VFX | 4 traditions, 4 Veils, Star-Ash, breath telegraphs, rarity glows, CC and heal cues, Lich heart | 02, 05, 09 show a few | Mood |
| UI and HUD | HUD frame, nameplates, 9 con tiers, 5 rarity colours, tooltip, 19-slot paperdoll, maps, compass, about 170 ability icons (12 per class), character creation | none | None |
| Camera | 38–45 mm third person at heights from 0.85 m to 3.20 m, first person, pulled-out view | none (all plates are cinematic) | None |

## Creature sheets (0.022)

Made with Meta Muse through OpenRouter, then measured: [`tools/creature_sheet.py`](../../tools/creature_sheet.py)
finds the black 1.80 m silhouette, draws a 0.5 m grid behind the figures and adds the caption and six
hex swatches. Prompts, sizes and bible references are in [`creatures/sheets.json`](./creatures/sheets.json),
so each sheet can be made again. The bible gave no sizes for any of these creatures; the sizes in
each caption are read off the grid (what was drawn), so they are proposals until the owning chapter
adopts them. None is **Canonical** yet.

| Sheet | Creatures | Where (level) | Notes |
| --- | --- | --- | --- |
| [c01](./creatures/c01_gnoll_scout_turnaround.jpg) | Redjaw gnoll scout, front, side, back | Gnollcrag 8–16 | The gnoll base body; also the picture for `fal3d.py`. Redjaw mark: rust-red stained muzzle |
| [c02](./creatures/c02_gnoll_ranks.jpg) | Pup, scout, scryer, elite guard, Bone-Cackler shaman | Gnollcrag 8–16 | Rank reads from silhouette: size, hood, armour, antler headdress |
| [c03](./creatures/c03_gnoll_bosses.jpg) | Fang-Caller Grizzak, Master Brewer Snarltooth, War-Chief Ironmaw | Gnollcrag 13–16 | Ironmaw's iron jaw-plate and the Silver Concord greatsword match 03 and 06 |
| [c04](./creatures/c04_cistern_oozes.jpg) | Cellar ooze, cistern ooze, vat-slime | Valenport 1–4, Gnollcrag 11–14 | Grey, milky and amber; no green, per 05 |
| [c05](./creatures/c05_giant_rats.jpg) | Giant wharf-rat, giant cavern rat | Valenport 1–5, Gnollcrag | |
| [c06](./creatures/c06_coastal_harpy.jpg) | Suncoast cliff harpy, front, side, back | Suncoast Downs 1–10 | Gull-and-eagle wings, feathered body |
| [c07](./creatures/c07_briar_spriggan.jpg) | Briar-spriggan, front, side, back | Brambleford Vale 5–10 | |
| [c08](./creatures/c08_forest_spider.jpg) | Giant Pineward forest spider, side and front | Pineward March 1–12 | |
| [c09](./creatures/c09_crag_griffin.jpg) | Young crag griffin, adult alpine griffin | Pineward March; Griffin Crags 28+ | Adult 1.6 m at the shoulder (drift 12; drawn smaller) |
| [c10](./creatures/c10_wisps_spirits.jpg) | Grave-wisp, aqueduct wisp, restless highland spirit | Suncoast Downs 1–10, Pineward March | Faint and see-through, per 05 §4.7.1 |
| [c11](./creatures/c11_duskhollow_spectres.jpg) | Spectral wraith, Pale-Crown banshee, blood-wraith | Duskhollow Keep 15–26 | |
| [c12](./creatures/c12_gargoyle.jpg) | Stone gargoyle, front (statue), side, back | Duskhollow Keep 15–18 | |
| [c13](./creatures/c13_blight_stages.jpg) | Ashen Blight stages I–IV on one man | Ashen Marches, Blighted Abbey 22–34 | Fixes part of drift 8; Stage III has a dim ember glow in its cracks (04 says "glowing ash-fissures"), no green |

## Creatures in detail

"Source" says where the model would come from: **Actors** (exists there), **AG** (an
AssetGenerator spec that could stand in, to check with `ag.py look`), or **new** (nothing yet).

### Actors-ready (a render gives the sheet)

| Family | Bible | Picture | Note |
| --- | --- | --- | --- |
| Canids, bears, great cats, ungulates, reptiles, birds and fish (6 guilds, about 40 species) | ch04 §4.1 A | none | Render a per-biome fauna lineup with a human for scale. AG `creature_feral_dog` fits Frontier Feral Hounds. |
| 5 horse breeds with tack | ch04 §4.1 C | none | One lineup with riders of 3 sizes (Goblin, Human, Giantkin on the Giant War-Draught). |
| 7 skeletal palettes × 10 race bodies | ch04 §4.2 A, ch05 §4.4 | 09 shows 3 palettes | One palette card (7 skulls side by side, eye glow values) plus a race skeleton lineup. |
| Order of the Silver Beak, 2 wings (Lantern Chirurgeons, Cinder Purifiers) | ch04 §4.3 | 09 (one wing, unclear which) | Turnaround of each wing side by side. |
| Shattered Conclave cultists, renegade warbands, Scale-Kin guardians | ch04 §4.4 | none | Costume sheets on Actors bodies, with the emblem. |
| Giant-deformed beasts: Old Ironhide, Tusk-Mother Brakk, Root-Maw Sovereign, Gorge-King Vorak | ch04 §4.5 | none | Scale chart: each next to a Human at its stated factor. |

### Need a new rig (no picture, the main gap)

| Family | Bible | First needed (dungeon, level) | Source |
| --- | --- | --- | --- |
| **Gnolls**: pup, scout, scryer, elite guard, Bone-Cackler shaman; War-Chief Ironmaw, Fang-Caller Grizzak, Master Brewer Snarltooth | ch03 dungeon 1, ch04 §4.4 | Gnollcrag Warrens, 8–16 | new |
| Cistern and cellar oozes, vat-slimes | ch03 Valenport, dungeon 1 | Valenport, 1–5 | AG `creature_murk_slime`, `creature_lumen_slime` |
| Giant wharf-rats, cavern rats | ch03 Valenport, dungeons 1 and 6 | Valenport, 1–5 | AG `creature_quarry_rat` |
| Spectral wraiths and dread shades | ch04 §4.2 B | Duskhollow Keep, 15–26 | new (07 shows tiny ghosts only) |
| Pale-Crown banshees | ch04 §4.2 B | Duskhollow Keep | new |
| Tunnel-kobolds, crag-minotaurs | ch04 §4.4 | borderland mines, highland ruins | new |
| Runic obsidian and forge-iron golems | ch04 §4.4 | Sunken Forge, 18–30 | new |
| Cinder elementals (and Living Mire, Glacial Gale, Star-Ash Tempest) | ch04 §4.5 | Sunken Forge onward | new |
| Blight stages I–IV, Blight-twisted hulks, ash-hounds, Stage IV Star-Ash Bloom, Ascended Blight-Knights | ch04 §4.3 | Blighted Abbey, 22–34 | Actors `deform("blight")` is only planned; AG `creature_crypt_husk` (biped with a limp) is a candidate for Stage III |
| Spore-Maw myconids and cap-brutes | ch04 §4.4 | Root-Maw Abyss, 25–38 | AG `creature_puffcap`, `creature_toadstool` are candidates |
| Blight-strangled treants and thorn-hulks | ch04 §4.4 | Root-Maw Abyss | new |
| Abyssal chitin-stalkers and giant spiders | ch04 §4.4 | Root-Maw Abyss | AG `crawler_spider_wolf`, `creature_gloom_crawler` are candidates |
| The Mycelial Leviathan | ch03 dungeon 5 | Root-Maw Abyss | new |
| Clockwork automata, steam-juggernauts, sapper-spiders, flame-turrets; the Tide-Clock Automaton | ch04 §4.4 | Cinderwick Under-Vaults, 28–40 | new |
| Serpent-tailed Naga priestesses | ch04 §4.4 | Ziggurat, 35–48 | new |
| Badlands basilisks | ch04 §4.1 B | Ziggurat approaches | new |
| Bone-amalgam colossi; the Star-Ash Titan | ch04 §4.2 B, ch03 dungeon 8 | Vault of the Pale Conclave, 42–52 | new |
| Outer Veil horrors: Veil-Weavers, Fracture-Stalkers, Pale-Crown Seraphim | ch04 §4.5 | Vault of the Pale Conclave, Outer Veils | new |
| Stoneborn Giants, frost-born and obsidian-born, 6–12 m | ch04 §4.5 | Hall of the Frost-Thane, 48–58 | Actors `giantkin` + `deform("giant")`; needs a scale sheet more than a design |
| Elder Dragons: Vaelryx, Aurelion, Kaelithra; Crag Wyverns | ch04 §4.5, ch03 dungeon 10 | Sky-Roost, 52–60 | new (06 shows one unnamed dragon) |
| Griffins, manticores, harpies, sea serpents, reef krakens | ch04 §4.1 B | overland, galleon routes | new |
| 9 exotic mounts (war-boar, giant ram, crown-stag, drake-steed, clockwork strider, shadow-panther, war-mammoth, tamed griffin, giant war-draught) | ch04 §4.1 C | reputation rewards | 3 are Actors extensions, 6 new |
| Class summons and forms: 4 Magician elementals, 3 Necromancer pets, 4 Druid forms, 2 Shaman spirits, 2 class steeds | ch02 §3 | class levels | mostly new |
| Planar natives (efreeti, djinn, thunder-rocs, coral sirens, seraphic lancers and others, about 15) | ch01 §4 | Outer Veils | new |
| 30 named dungeon bosses | ch03 §3 | per dungeon | about half are Actors bodies in costume, half new |

AG creatures with no bible entry yet: `creature_brine_eel`, `creature_cave_cricket`,
`crawler_scorpion`, `sculpt_cave_imp`, `sculpt_cave_toad`, `creature_murkwatcher`. They could
fill the Under-Roots' small ambient life, which the bible barely describes.

## Gap list, in priority order

Priority follows two questions: does it show up in every frame or every build (P0), and is it in
the first playable stretch of the game (P1)? Everything else waits for its level band.
P1 assumes the first slice is Veridia, levels 1–16 (Valenport, Oakhaven, Pineward March,
Gnollcrag Warrens), because plates 03 and 07 and the calibration scene already point there.
If Arnd picks a different first slice, P1 moves with it.

### P0: before more game code

1. **Sky sheet: Pale Crown and Vespera.** Heart-Shard and debris ribbon drawn from one geometry:
   ribbon tilt, apex height and width at the 4 latitudes (Veridia overhead, Emerald Reach high,
   Ashen Archipelago diagonal, Frozen Crown low), solar terminator on core and shards, the daytime
   ghost ribbon, Vespera's size and colour beside it, and the forbidden versions crossed out
   (Saturn ring, beams, neon). Fixes drift 1 and 2, and doubles as the spec for Engine's missing
   sky layer (chapter 05 §0).
2. **Look cards** (no painting needed, made from the numbers already in chapter 05):
   - Swatch cards for the 5 continent palettes and 11 capital palettes, hex printed under each.
   - Light hierarchy card: the 4 light tiers as Engine lamp renders on one grey wall, with Kelvin
     and emission values.
   - Material card: the 6 material classes as spheres, dry and wet, rendered in Engine.
   - Time-of-day strip: one fixed Veridia view at the 5 phases of chapter 05 §2.2.
3. **Peoples from Actors:** the 10 races male and female on a metre grid at minimum, typical
   and maximum height; turnarounds (front, side, back) for each; skin and pattern ranges per race.
   This becomes canonical and plate 08 becomes mood only (drift 4 and 5).
4. **Game-camera views:** what the player sees, not what a poster shows. Third person at 38–45 mm
   with the pivot at Goblin, Human and Giantkin height; first person; the pulled-out tactical view;
   one daylight and one night (torch) view each. Every plate today is a cinematic angle.

### P1: the first playable slice (Veridia, levels 1–16)

5. **Done 0.022 (c01–c03).** **Gnoll family sheet:** turnarounds of pup, scout, scryer, guard and shaman next to a Human,
   colour swatches, plus War-Chief Ironmaw, Grizzak and Snarltooth. The slice's signature enemy,
   with no picture and no rig. Doubles as the `fal3d.py` input.
6. **Slice fauna and small enemies:** wolves, war-hyenas, rats, oozes and `ivory`
   skeletons on one lineup at true size, Actors and AG renders where they exist. **0.022:** oozes
   and rats (c04, c05) and the starting zones' wild threats (harpy, spriggan, forest spider, young
   griffin, wisps and highland spirit: c06–c10) are done; wolves, hyenas and skeletons still want
   Actors renders.
7. **Gnollcrag Warrens layout:** top-down plan of the 4 wings with a scale bar, a side section
   of the spiral shaft (40 m light-shaft), and the set-piece view from chapter 03 (dungeon 1).
8. **Valenport and Oakhaven:** top-down town plans and a skyline silhouette each. Chapter 05 §3
   requires every capital to be identifiable by silhouette alone, so a **silhouette sheet of all
   11 capitals** belongs here too; it is cheap and settles their shapes early.
9. **Starting zone maps:** Valenport Harbor Wards, Suncoast Downs, Oakhaven and the Pineward March,
   top-down with roads, wayposts and level bands. Plus one **world map** of the 4 continents and
   sea lanes, since only a flowchart exists.
10. **HUD mock-up** in the game-camera view: frame (brushed iron, vellum, dark slate), nameplates,
    the 9 con colours, the 5 rarity colours, a tooltip, the compass. On screen every frame and
    has no picture at all.
11. **Class silhouette lineup:** the 14 classes on the Human body in Tier 1 gear, front and back,
    using the Actors wardrobe presets chapter 05 §4.6 names.
12. **Way-Spire and Star-Circle model sheets:** one each, side by side, to settle drift 6.
13. **Rarity ladder:** one sword and one chest piece in the 5 rarities with the emission budgets
    of chapter 05 §4.7.3 written on them.
14. **Era kit sheet:** the 4 building languages of chapter 05 §5.1 side by side (wall, arch,
    stair, damage), since every zone mixes them.
15. **Veil-Tear look card:** a small frame strip in Engine style showing the approved optical
    version. Fixes drift 3 before a second picture copies plate 05.

### P2: levels 15–52, dungeon by dungeon

16. Duskhollow Keep: layout, wraith and banshee look cards, the 3 bosses. **0.022:** wraith,
    banshee, blood-wraith (c11) and gargoyle (c12) sheets done; layout and bosses open.
17. Sunken Forge of Bel-Khaz: layout, golems, cinder elemental, `charred` dead, 3 bosses.
18. Root-Maw Abyss: layout with its vertical light falloff, myconids, treants, spiders, the
    Mycelial Leviathan.
19. Blighted Abbey: the **Blight stage sheet** (stages I–IV done 0.022, c13) (one body through stages I–IV, then hulk,
    ash-hound and Bloom; drift 8), Cinder Purifiers, 3 bosses.
20. Cinderwick Under-Vaults, Ziggurat of the Shattered Fang, Vault of the Pale Conclave: layouts,
    clockwork family, Naga, basilisk, bone colossus, Veil horrors, bosses.
21. **Mount lineup** with riders: 5 horses and 9 exotic mounts at true scale, one name each
    (drift 7).
22. **Dragon and giant scale sheet:** Elder Dragons, wyvern, Stoneborn Giants and a Human on one
    grid (drift 9); then the Hall of the Frost-Thane and Sky-Roost layouts.
23. The remaining capitals (Brambleford, Grom-Vash, Sylvaris, Vael-Root, Khaz-Dûrn, Nyx-Vael,
    Solkara, Cinderwick, Kraghold): plans and the 30-zone maps band by band.
24. Mythic wildlife: griffin, manticore, harpy, sea serpent, kraken; ship types for the galleon
    routes.
25. Cultural armour styles (about 10) and the 6 material tiers on one piece each.

### P3: endgame

26. Outer Veils: the 4 Elemental Veils, the Astral Shard and the 9 Dominions, one key view and
    one map each.
27. The 14 Soulbound Relics, one sheet each.
28. Class summons and forms; planar natives.
29. Spell VFX per tradition and per Veil as frame strips with their glow numbers.
30. Ability icons (about 170), once the HUD sheet (gap 10) sets their style.

## How the new pictures should be made

The point of a picture is a target the build can actually hit. Three routes, in order of
preference:

1. **Render it from the real thing** when the asset exists: Actors characters, AssetGenerator
   specs (`ag.py look` already makes an inspection sheet) or an Engine scene. These are reachable
   by definition, and they stay true when the asset changes if they are re-rendered.
2. **Make it from the numbers** when the bible already holds them: swatch cards, height charts,
   light and material cards. No AI image needed, nothing to drift.
3. **Generate a concept sheet** only when nothing exists yet (most creatures, buildings, maps).
   Keep these about form, not rendering: neutral grey background, even light, orthographic-ish
   front, side and back, a metre grid and a Human silhouette for scale. Such a sheet is also the
   input `tools/fal3d.py` wants. Where a mood painting is still wanted, take it as a screenshot from
   an Engine calibration scene once the scene can carry it, not as a photoreal painting first.

Each sheet gets an entry here (Level: Sheet) and a link from the chapter that owns the subject;
it becomes **Canonical** when that chapter says so.
