# Spec: pockets and life in Veridia

Dec 10, 2026 · Arnd · Companion to the "Populating Veridia" plan (a Claude Doc). Copied into the repo on 2026-12-11 from the Claude Doc "Spec: pockets and life in Veridia" so that outside agents can read it; the Doc stays the original, and this copy is updated when it changes.

## 1. Purpose, scope and terms

This spec says exactly how Veridia's open land gets its small places and the life in them: which pockets exist, where each may appear, how many per region, which creatures and factions use which, and how the planner places it all so that it looks natural, never like a grid. It is a specification only. Nothing is built until Arnd agrees.

**Scope.** The seven alpha regions (Valenport surroundings, Suncoast Downs, Brambleford Vale, Oakhaven and the Pineward March, the Amber Riverlands, Grom-Vash and the Red Crags, the Eastern Bloodsteppe). Duskhollow Fen is included where its data exists, because the regions thread is building it now. Towns, dungeons and hand areas keep their own rules.

**Decided so far (Arnd, 10 Dec)**

- Many more mobs, and much more variety: from our peoples and factions, from recolours, and from new base mobs (under $1 each).
- Natural, never evenly spaced: life gathers where the land invites it, with quiet stretches between.
- Pockets and camps are planned together. Pockets are the hiding places, for example a small grove in mostly flat land.
- Planning only for now: no code.

### Terms

| Term | Meaning |
| --- | --- |
| **Pocket** | A small place shaped into the land, 6–60 m across: its own ground, plants, props, sometimes a terrain shape. |
| **Story pocket** | A named pocket with lore and discovery XP (the 14 on main, e.g. the Crown-Scar). Few, placed with care. |
| **Habitat pocket** | An unnamed pocket that gives life a place to be: grove, thicket, outcrop, gully, pond. Many, placed by recipe. |
| **Feature** | Something the land already has that life uses: water, wood edge, road, cliff foot, farmland, town. |
| **Kind** | One bestiary creature or faction rank (e.g. `razorback_boar`, a Cliff-Bandit archer). |
| **Group** | What the planner places: one to a dozen mobs that live together (a sounder, a pack, a camp, a pair). |
| **Home** | A group's place: a pocket, a feature or open land. |
| **Range** | The area a group walks: its home, its trail to water or prey, its round. |
| **Territory** | The distance a group keeps from groups of its own kind. |
| **Suitability** | A number 0–1 per point for one kind: how much it wants to be there. |
| **Trail** | A path a group walks between its home and what it needs. |

## 2. Habitat pocket catalogue

Eighteen kinds. Each is a recipe: a shape, a terrain change, what grows and lies in it, and rules for where it may appear. The size is the footprint radius. Every placed pocket varies its size, outline (ragged, never a circle), turn and contents by its own seed, so no two look alike.

### Rules for all habitat pockets

- **Keep out of:** towns and their farmland plus 60 m, roads plus 8 m (except kinds that say *by road*), rivers and lakes (except water kinds), story pockets plus 30 m, hand areas and dungeon mouths plus 40 m.
- **Ground:** dry under the whole footprint (`water_level` below ground), except water kinds.
- **No overlap:** two pockets keep at least the larger radius plus 10 m apart, except where a kind says it *clusters*.
- **Seen from the road:** about a third of each region's pockets lie within 150 m of a road, so travellers see them. The rest lie further out for those who explore.
- **Terrain shapes** use the shapes pockets already have (`bowl`, `pad`, `terrace`, `none`). Two new ones are needed: `mound` (a raised hump, for tors and barrows) and `cut` (a long trough, for gullies and dry washes).

### The catalogue

| Kind | Size | Shape | Look (brief for neon) | May appear | Biomes |
| --- | --- | --- | --- | --- | --- |
| `copse` | 12–25 m | none | 5–15 trees of the biome close together, undergrowth, a few deadfalls; dark inside | open land at least 60 m from wood; slope < 0.3 | downs, vale, Amber, steppe (acacia), Crags (scrub oak) |
| `thicket` | 8–18 m | none | dense shrubs and brambles 1.5–3 m tall, one or two gaps to slip in; berries, a trodden hollow inside | wood edges, field margins (keeps 15 m off fields), stream banks | vale, downs, Pineward, Amber |
| `hedge_island` | 6–12 m | none | an old hedge corner or a lone hawthorn with a ring of brambles | farmland edges only (on hedge lines) | vale, downs, Amber |
| `tor` | 10–25 m | mound 2–6 m | a hump of weathered granite or chalk blocks with grass between; one high flat top | ridges and hill crests; slope 0.1–0.5 | downs (chalk), Pineward (granite), Crags (sandstone) |
| `outcrop` | 6–15 m | none | a few big rocks leaning together, a shaded gap under them | anywhere dry; more on slopes | all |
| `boulder_field` | 15–40 m | none | scattered boulders 0.5–2 m, scree, thin grass | cliff and slope feet; slope 0.15–0.6 | Pineward, Crags, steppe mesas |
| `gully` | 30–60 m long, 6–12 m wide | cut 2–4 m | a winding trough with steep earth sides, dry stony bed, a few bushes on the rim | slopes 0.1–0.4, running downhill | Crags, steppe, downs (as a chine near the cliffs) |
| `dry_wash` | 40–60 m long, 8–15 m wide | cut 1–2 m | a broad shallow sandy bed with pebbles and dead brush | flat and gentle ground in dry biomes | steppe, Crags |
| `pond` | 6–15 m | bowl 1–2 m | still water in the middle (the regions thread's pools), reeds, a trodden muddy edge | hollows, low ground, near streams; clusters 2–3 | all but steppe |
| `spring` | 4–8 m | bowl 0.5 m | a seep under rocks, wet green moss, a thin stream for 10–30 m | slope feet, under tors | downs, Pineward, Crags (rare), steppe (as a hidden waterhole) |
| `waterhole` | 10–20 m | bowl 1–1.5 m | muddy water, trampled bare ring, tracks, bones | flat steppe and Crags floors; at most one per 1.5 km² | steppe, Crags |
| `fallen_giant` | 15–30 m long | none | a huge fallen pine or oak, root plate standing up 3–4 m, a hollow under it | inside or at the edge of woods | Pineward, Amber, vale |
| `glade` | 15–30 m | none | a clearing inside a wood: sunlit grass, flowers, a stump or two | inside woods at least 40 m from the edge | Pineward, vale, Amber |
| `den` | 4–8 m | bowl 1 m | a dug hollow under roots or rocks, bones and fur, trodden earth | inside thickets, outcrops, fallen giants, gullies (always inside another pocket) | all |
| `wall_stub` | 8–20 m | none | a fragment of old Concord wall or a sheep fold, ivy, nettles | open land, often near old roads | downs, vale, Amber |
| `barrow` | 10–20 m | mound 2–3 m | a grassed burial mound, a dark doorway, standing stones | ridges and crests; clusters 2–4 | downs, vale, Pineward |
| `cairn` | 4–8 m | none | a stack of stones, bleached bones, a rag on a stick | Crags and steppe high ground, pass tops | Crags, steppe |
| `acacia_island` | 15–30 m | none | three to eight thorn-acacias with shade beneath, a termite mound, flattened grass | flat steppe at least 100 m from another island | steppe |

Concept views of every habitat pocket kind (Muse, from the briefs above; inspiration for neon's looks, not a spec):

![copse](pockets_life/p_copse.jpg) ![thicket](pockets_life/p_thicket.jpg) ![hedge island](pockets_life/p_hedge_island.jpg) ![tor](pockets_life/p_tor.jpg) ![outcrop](pockets_life/p_outcrop.jpg) ![boulder field](pockets_life/p_boulder_field.jpg)

![gully](pockets_life/p_gully.jpg) ![dry wash](pockets_life/p_dry_wash.jpg) ![pond](pockets_life/p_pond.jpg) ![spring](pockets_life/p_spring.jpg) ![waterhole](pockets_life/p_waterhole.jpg) ![fallen giant](pockets_life/p_fallen_giant.jpg)

![glade](pockets_life/p_glade.jpg) ![den](pockets_life/p_den.jpg) ![wall stub](pockets_life/p_wall_stub.jpg) ![barrow](pockets_life/p_barrow.jpg) ![cairn](pockets_life/p_cairn.jpg) ![acacia island](pockets_life/p_acacia_island.jpg)

### Camp stages

Four kinds exist mainly to hold camps. They are placed by the camp recipes (section 7, step 5), not by the pocket mix.

| Kind | Size | For |
| --- | --- | --- |
| `bivouac` | 12–20 m | gnoll and raider camps: the Engine camp plan (shelters, fire, totem), as today |
| `bandit_hide` | 10–18 m | a fire pit under a canvas, crates, a lookout tree; usually inside a copse, thicket or gully |
| `waycamp` | 8–12 m | a patrol's rest by a road: a fire ring, a lean-to, a banner of the faction |
| `watch_post` | 6–10 m | a wooden platform or stone heap with a view of a road or pass |

![bandit hide](pockets_life/c_bandit_hide.jpg) ![waycamp](pockets_life/c_waycamp.jpg) ![watch post](pockets_life/c_watch_post.jpg)

## 3. Story pockets

Story pockets stay hand-placed (a fixed `at`) and named. What changes: each one may name **who lives there** (its `life`, section 8). New ones are proposed so that every region has 4–6, each tied to the bible's threats for that zone.

### The 14 on main, with life added

| Pocket | Region | Life (proposed) |
| --- | --- | --- |
| The Crown-Scar | Pineward | night: 1–2 star-ash wisps over the shard; day: empty (a rest and a view) |
| Ochre Springs | Red Crags | dawn and dusk: warthogs and hyenas come to drink; noon: empty |
| The Pale-Rot Hollow | Pineward | forest spiders (2–3, webs between the trees), a red spider as its rare |
| The Sheared Ring | Suncoast | cliff harpies perch on the monoliths (2–4) |
| The Star-Glass Thicket | Bloodsteppe | quiet by day; night: a pair of glass-lit wisps |
| The Cinder Swath | Pineward | nothing living; crows (ambient) |
| Ambushed Oakhaven Cart | Pineward | Redjaw scouts (2–3) lurking in the thicket beside it, 60% of the time |
| Frontier Check-Line | Pineward | Oakhaven militia (2) holding it by day, Redjaws testing it at night (a war party clash) |
| Redjaw Pack Boundary | Pineward | a Redjaw watch (2) with a war hyena |
| Oakhaven Palisade Timber | Pineward | woodcutters (townsfolk, not mobs); none hostile |
| West Ridge Cordwood | Pineward | as above |
| Wayfarer's Cold Camp | Amber | 40%: Red-Briar highwaymen (2–3) resting; otherwise empty, a safe rest |
| Caravan Halt | Amber | 40%: orc outriders (2) resting; hostile or friendly by standing |
| Age II Column Drum | Valenport | empty |

### New story pockets (proposal)

Names follow the bible's landmarks. Each is a fixed place in the region, chosen on the map once the land of that region is final.

| Region | Story pocket | What it is | Life |
| --- | --- | --- | --- |
| Valenport | The Drain Mouth | an old aqueduct drain opening in a bank below the city | rats, cellar oozes, a drain skeleton at night |
| Valenport | Smugglers' Steps | cliff stairs down to a hidden cove | cutpurses and smugglers (3) |
| Suncoast | Old Mariner's Barrow field | three barrows round the hand area | ivory skeletons and grave-wisps after dusk |
| Suncoast | The Bandit's Chine | a steep coastal gully with a hide | Cliff-Bandit camp (4–6) with a lookout |
| Suncoast | Harpy Ledges | chalk ledges below the cliff top | a harpy roost (4–6) with a matriarch rare |
| Brambleford | Briar-Hollow Thicket (bible) | a big thicket with sprite rings | briar-spriggans, forest sprites, a thorn-boar rare |
| Brambleford | The Mill-Pond Reeds | the pond's reed margin | snapping turtles |
| Brambleford | Barrow-Hill | an overgrown barrow hill | bog-stained skeletons at night |
| Brambleford | Goblin Scrap Heap | rubbish dump in a gully | goblin scavengers (4–6) |
| Pineward | Split-Tooth Ravine (bible) | ravine with a griffin crag above | young griffins, a bear's den below |
| Pineward | Spider Hollow | dark fir hollow, webs | forest spiders and red spiders |
| Pineward | Highland Shrine | a stone shrine on a crest | restless highland spirits at night |
| Amber | Red-Briar Bandit Fort (bible) | the outdoor bandit fort, a big camp | Red-Briar highwaymen (12–16, ranks, a named captain) |
| Amber | Crocodile Bend | a muddy river bend | river crocodiles (2–3) |
| Amber | Giant's Path | trampled ground from the east hills | a roaming hill giant |
| Amber | Mist Ferry | a broken ferry landing | river mist-wraiths at night |
| Red Crags | Hyena Gulch (bible) | a gulch full of dens | hyena packs, a war-hyena matriarch rare |
| Red Crags | Red-Scrub Flats (bible) | scrub plain | scorpions, warthogs |
| Red Crags | Canyon Cairns | cairns on a ledge | sun-bleached skeletons |
| Red Crags | Drake Nest | a sunny ledge | canyon-drake hatchlings |
| Red Crags | Blood-Fang Outcamp | a raider camp in a side canyon (if Arnd wants it) | Blood-Fang raiders (4–6) |
| Bloodsteppe | Bone-Cairn Ridge (bible) | a ridge of cairns | stone basilisks, manticores, a cyclops |
| Bloodsteppe | Nomad Oasis outskirts | the waterhole by the oasis | lions at dusk, outriders on watch |
| Bloodsteppe | Dust-Devil Pan | a white salt flat | dust-devils |
| Bloodsteppe | The Contested Pillar | a ruined pillar both sides want | Iron Tusk outriders vs Blood-Fang exiles (war party place) |

Concept views of the new story pockets:

![drain mouth](pockets_life/s_drain_mouth.jpg) ![smugglers steps](pockets_life/s_smugglers_steps.jpg) ![bandits chine](pockets_life/s_bandits_chine.jpg) ![harpy ledges](pockets_life/s_harpy_ledges.jpg) ![mill pond reeds](pockets_life/s_mill_pond_reeds.jpg) ![goblin scrap](pockets_life/s_goblin_scrap.jpg)

![spider hollow](pockets_life/s_spider_hollow.jpg) ![highland shrine](pockets_life/s_highland_shrine.jpg) ![crocodile bend](pockets_life/s_crocodile_bend.jpg) ![giants path](pockets_life/s_giants_path.jpg) ![mist ferry](pockets_life/s_mist_ferry.jpg) ![canyon cairns](pockets_life/s_canyon_cairns.jpg)

![drake nest](pockets_life/s_drake_nest.jpg) ![bloodfang outcamp](pockets_life/s_bloodfang_outcamp.jpg) ![dust devil pan](pockets_life/s_dust_devil_pan.jpg) ![contested pillar](pockets_life/s_contested_pillar.jpg)

## 4. Pocket mix per region

Numbers are habitat pockets per km² of open land (the region minus towns, farmland and water). The planner draws the actual count for each kind from a range around these numbers, so regions differ from seed to seed but keep their character. In total about **20–30 habitat pockets per km²**, one every 200 m on average, but clumped (section 7). Over the alpha land that is about 600–800 pockets, of which perhaps 250 have someone living in them at a given time.

| Region | Area | Per km² | Mix (pockets per km²) | Character |
| --- | --- | --- | --- | --- |
| Valenport surroundings | 2.9 km² (about 1.5 open) | 15 | outcrop 4, thicket 3, wall\_stub 3, spring 2, pond 2, copse 1 | sparse; most life by the coast and the drains |
| Suncoast Downs | 4.6 km² | 25 | copse 5, thicket 4, tor 3, wall\_stub 3, barrow 2, gully (chine) 2, hedge\_island 2, spring 2, pond 1, outcrop 1 | open downs; copses and tors stand out from far, barrows on crests in clusters |
| Brambleford Vale | 3.4 km² | 28 | thicket 7, hedge\_island 5, copse 4, pond 4, glade 2, fallen\_giant 2, wall\_stub 2, barrow 1, outcrop 1 | small and close: brambles and hedges everywhere, ponds along the streams |
| Pineward March | 5.7 km² | 25 | glade 5, fallen\_giant 5, outcrop 4, boulder\_field 3, tor 3, thicket 2, spring 2, pond 1 | inside the woods: glades and fallen giants; on the crags: tors and boulder fields |
| Amber Riverlands | 5.0 km² | 22 | copse 4, thicket 4, pond 4 (oxbows, reed beds), hedge\_island 3, wall\_stub 3, fallen\_giant 2, glade 1, outcrop 1 | river meadows; life near water and the hedgerows |
| Red Crags | 3.9 km² | 25 | outcrop 6, gully 5, boulder\_field 4, cairn 3, dry\_wash 3, tor 2, waterhole 1, spring 1 | canyons and slopes: gullies and rocks, water rare and precious |
| Bloodsteppe | 3.9 km² | 18 | acacia\_island 5, dry\_wash 4, outcrop 3, cairn 2, boulder\_field 2 (mesa feet), waterhole 1, gully 1 | wide and open: few places, so each acacia island or waterhole matters |
| Duskhollow Fen (later) | 4.2 km² | 22 | pond (the bog pools) many, hummock copse 6, fallen\_giant 4, wall\_stub 4 (sunken manor), barrow 2, thicket 2 | maze of water and ridges; life on the hummocks |

`den` is not counted: 30–50% of thickets, outcrops, fallen giants, gullies and tors get a den inside, which is where predators live.

### How the regions thread's recipes hold this

Each biome file (`data/world/veridia/biomes/<biome>.json`) gets a `pockets` block: per kind a density per km², a size range and the biome's own look (which tree for a copse, which stone for a tor). The kinds and their looks come from neon; the regions thread sets the numbers per biome; the planner places them.

## 5. Life: how each kind chooses its place

Every kind gets a **habitat profile**: what it calls home, what it needs, what it fears, how it lives together and when it is out. The planner turns these into a suitability map and places groups where it is high.

### The habitat profile

| Field | Meaning | Example (razorback boar) |
| --- | --- | --- |
| `homes` | pocket kinds and features it lives in, each with a weight | thicket 1.0, copse 0.8, wood\_edge 0.6 |
| `needs` | what it visits, how far it will go, and when | water within 300 m at dawn and dusk; field margins at night |
| `avoids` | what keeps it away, and how far | towns 200 m, roads 40 m by day, gnoll camps 150 m |
| `open_land` | how much it tolerates open ground (0 = never, 1 = happy) | 0.2 |
| `slope` | the slope range it lives on | 0–0.35 |
| `group` | size and make-up | 3–6: one tusker, sows, 0–2 young (smaller variant) |
| `territory_m` | distance kept from groups of its own kind | 250 m |
| `range_m` | how far it wanders from home | 150 m |
| `active` | day, night, dawn and dusk, or always | dawn, dusk, night; rests by day |
| `way` | its behaviour pattern (table below) | herd |
| `hunts` / `hunted_by` | predator and prey links | hunted by wolves, lions, gnolls |

### Behaviour patterns

| Way | What you see | Typical kinds |
| --- | --- | --- |
| `loner` | one animal in its home or on its trail; a bear walking a slope | bear, lynx, puma, giant, basilisk |
| `pair` | two together, often a male and female | lions, griffins, scouts |
| `herd` | a group grazing or rooting that moves slowly across its range | boars, warthogs, deer, rats |
| `pack` | a hunting group on a round along its trails, faster than a herd | wolves, hyenas, Redjaw prowlers |
| `perch` | sits high (tor top, ledge, monolith) and swoops; flies between perches | harpies, griffins, gargoyles, drakes |
| `ambush` | hidden in a thicket, gully or under a fallen giant until you come close | spiders, crocodiles, bandits at a cart, scorpions under rocks |
| `den` | lives in a den, comes out at its time; cubs or eggs make it fiercer | bears, lynx, hyena matriarch |
| `camp` | a humanoid or gnoll camp in a stage pocket, with life spots and guards | gnolls, bandits, raiders, cultists |
| `patrol` | walks a set route between places, rests at waycamps | militia, yeomanry, outriders, Redjaw watch |
| `haunt` | appears after dark at a barrow, shrine or ruin, drifts slowly, gone by day | skeletons, wisps, spirits, mist-wraiths |

### Humanoids and factions

Humanoid groups follow the same profile, plus:

- **Faction** (from `factions.json`), which decides who they attack: the player by standing (Scowling attacks, Threatening warns), and other groups whose factions are enemies.
- **Stages:** camps need a stage pocket (`bivouac`, `bandit_hide`, `waycamp`, `watch_post`) or a story pocket that offers one.
- **Roads:** bandits want roads within 60–150 m and a pocket with cover from which to see them. Patrols walk roads and tracks between their faction's places. Outlaws avoid patrols' routes by 200 m.
- **Make-up:** a group is drawn from the faction's ranks (fighter, archer, caster, healer, leader) and from peoples by the faction's share (for example Red-Briar: humans 60%, half-elves 20%, orcs 10%, others 10%).

Concept views of the humanoid factions in the land:

![cliff bandits](pockets_life/f_cliff_bandits.jpg) ![red briar fort](pockets_life/f_red_briar_fort.jpg) ![yeomanry patrol](pockets_life/f_yeomanry_patrol.jpg) ![war party clash](pockets_life/f_war_party_clash.jpg) ![cutpurses](pockets_life/f_cutpurses.jpg)

### Relations between groups

- **Predators near prey.** A predator's suitability rises within its hunting range of its prey's groups (wolves within 400 m of boars and deer).
- **Prey away from predators.** Prey suitability drops within 150 m of a predator's den.
- **Animals away from camps.** Wild animals keep 150 m from gnoll, bandit and raider camps; scavengers (rats, hyenas, crows) come closer.
- **Enemies apart, but meeting.** Enemy faction groups keep 300 m between their homes, but their patrol routes are allowed to cross. That is where war party clashes happen.

## 6. Life per region

Per region: each kind, its levels, how it lives, where it calls home, the group size, about how many groups per km², and when it is out. Levels follow the level field (lowest at the town, rising outwards) and are clamped to the kind's own range. **Source** says where the model comes from: have, AG (waiting AssetGenerator model), WM (WildMesh3D to convert), new (new base), var (variant), MH (humanoid on MetaHuman). Groups per km² is the regional average; locally the clumping in section 7 decides.

### Valenport surroundings (Lv 1–5)

| Kind | Lv | Way | Homes | Group | /km² | Out | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| wharf rat | 1–5 | herd | wall\_stub, drain mouth, shore | 3–6 | 3 | always | AG |
| black-tail rat (bigger, dark) | 3–5 | herd | as above | 2–4 | 1 | night | var |
| bilge ooze | 2–6 | loner | pond, spring, drain mouth | 1–2 | 1.5 | always | have |
| feral dog | 2–5 | pack | thicket, wall\_stub | 2–4 | 1 | dusk, night | AG |
| dockside cutpurse | 2–5 | ambush | wall\_stub, smugglers' steps | 1–3 | 1 | always | MH |
| drain skeleton | 3–5 | haunt | drain mouth, wall\_stub | 1–2 | 0.5 | night | new |

### Suncoast Downs (Lv 1–10)

| Kind | Lv | Way | Homes | Group | /km² | Out | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| razorback boar | 1–6 | herd | thicket, copse | 3–6 | 2 | dawn, dusk, night | have |
| grey wolf | 3–8 | pack | copse den, tor | 3–5 | 1 | always | have |
| rabid wolf | 6–10 | loner | anywhere off road | 1 | 0.3 | night | var |
| cliff harpy | 4–10 | perch | sea cliff ledges, tor tops, the Sheared Ring | 2–4 | 1 | day | AG |
| harpy matriarch (rare) | 10 | perch | Harpy Ledges | 1 + roost | rare | day | var |
| Cliff-Bandit highwaymen | 5–10 | ambush, camp | copse or gully within 150 m of the coast road; Bandit's Chine | 2–6 | 0.8 | always | MH |
| Valenport yeomanry | 6–10 | patrol | roads, waycamps | 3–4 | 1 route | day | MH |
| Redjaw scouts | 8–10 | pack | tor, wall\_stub | 2–3 | 0.5 | always | have |
| ivory skeleton | 6–9 | haunt | barrow, wall\_stub | 2–4 | 1 | night | new |
| grave-wisp | 5–9 | haunt | barrow, Broken Aqueduct | 1–3 | 1 | night | new |
| crab | 1–3 | herd | shore below cliffs | 2–5 | shore only | always | WM |

### Brambleford Vale (Lv 1–10)

| Kind | Lv | Way | Homes | Group | /km² | Out | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| razorback boar | 1–6 | herd | thicket, hedge\_island | 3–6 | 2.5 | dawn, dusk, night | have |
| giant thorn-boar (rare) | 9–10 | loner | Briar-Hollow Thicket | 1 | rare | night | var |
| briar-spriggan | 5–10 | ambush | thicket, Briar-Hollow | 1–3 | 1.5 | always | AG |
| forest sprite | 5–9 | perch | glade, thicket | 2–4 | 1 | dusk | new |
| snapping turtle | 3–7 | ambush | pond | 1–2 | 1 (ponds) | day | new |
| goblin scavenger | 3–8 | camp | gully, Goblin Scrap Heap, wall\_stub | 3–6 | 0.5 | always | new |
| Redjaw scouts | 6–10 | pack | copse, tor on the north edge | 2–3 | 0.5 | always | have |
| bog-stained skeleton | 6–9 | haunt | barrow, Barrow-Hill | 2–3 | 0.5 | night | var |
| Shire-Wardens | 8–10 | patrol | lanes between farms | 2–3 | 1 route | day | MH |

### Oakhaven and the Pineward March (Lv 1–12)

| Kind | Lv | Way | Homes | Group | /km² | Out | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| grey timber wolf | 2–8 | pack | glade, fallen\_giant den | 3–5 | 1.5 | always | have |
| pine lynx | 3–9 | den, perch | outcrop, tor, fallen\_giant | 1 | 1 | dawn, dusk | have |
| highland brown bear | 6–12 | loner, den | fallen\_giant, boulder\_field | 1 (sow + 1–2 cubs 20%) | 0.6 | always | have |
| black bear | 4–10 | loner | glade, thicket | 1 | 0.6 | day | WM |
| forest spider | 3–10 | ambush | fallen\_giant, glade edge, Spider Hollow | 1–3 | 1.5 | always | AG |
| red spider | 8–12 | ambush | Spider Hollow, Pale-Rot Hollow | 1–2 | 0.4 | night | AG var |
| cave cricket | 1–4 | herd | boulder\_field, outcrop | 3–6 | 1 | night | AG |
| young griffin | 9–12 | perch | tor, Split-Tooth crag | 1–2 | 0.3 | day | AG |
| highland spirit | 7–12 | haunt | Highland Shrine, tor, Crown-Scar | 1–2 | 0.5 | night | AG |
| Redjaw raiders | 6–12 | camp, pack | bivouac, burned cart, boundary | 3–8 | 1 | always | have |
| Pineward Rangers / militia | 8–12 | patrol | Watch-Road, check-line | 2–4 | 1 route | day | MH |

### The Amber Riverlands (Lv 10–18)

| Kind | Lv | Way | Homes | Group | /km² | Out | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| razorback boar (old tuskers) | 10–13 | herd | thicket, copse | 3–5 | 1.5 | dawn, dusk | have var |
| river crocodile | 12–18 | ambush | river banks, pond (oxbows), Crocodile Bend | 1–2 | river only | always | WM |
| alligator | 10–15 | ambush | reedy pond | 1 | 0.5 | day | WM |
| murkwatcher | 13–18 | ambush | pond, reed bed | 1 | 0.5 | dusk, night | AG |
| Red-Briar highwaymen | 12–18 | camp, ambush | the Fort; copse or wall\_stub near the Causeway | 3–6 (fort 12–16) | 1 | always | MH |
| orc outriders | 13–18 | patrol | east roads, Caravan Halt | 3–4 | 1 route | always | MH |
| hill giant | 15–18 | loner | Giant's Path, tor | 1 | 0.2 | day | new |
| mist-wraith | 12–18 | haunt | river banks, Mist Ferry | 1–2 | 0.5 | night | AG |
| apex griffin (rare, Lv 28) | 28 | perch | Griffin Crags | 1 | rare | day | AG |

### Grom-Vash and the Red Crags (Lv 1–10)

| Kind | Lv | Way | Homes | Group | /km² | Out | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| crag warthog | 2–8 | herd | boulder\_field, dry\_wash | 3–6 | 2 | day | have |
| canyon scorpion | 1–6 | ambush | outcrop, boulder\_field, Red-Scrub Flats | 1–3 | 2 | night, dawn | new |
| giant scorpion | 6–10 | ambush | gully | 1 | 0.5 | night | var |
| war hyena / pack hyena | 3–9 | pack | gully den, Hyena Gulch | 3–6 | 1.5 | dusk, night | have |
| hyena matriarch (rare) | 10 | den | Hyena Gulch | 1 + pack | rare | night | var |
| canyon-drake hatchling | 5–10 | perch | sunny ledges, Drake Nest | 2–3 | 0.5 | day | new |
| sun-bleached skeleton | 4–9 | haunt | cairn, Canyon Cairns | 1–3 | 0.7 | night | var |
| Redjaw gnolls (incl. Duskfang clan) | 2–10 | camp, pack | bivouac, gully, tor | 3–8 | 1 | always | have, AG |
| Blood-Fang raiders (if wanted) | 4–10 | camp, patrol | Blood-Fang Outcamp, waycamps | 3–6 | 0.5 | always | MH |
| Iron Tusk outriders | 6–10 | patrol | roads out of the gates | 3–4 | 1 route | always | MH |

### The Eastern Bloodsteppe (Lv 10–22)

| Kind | Lv | Way | Homes | Group | /km² | Out | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| steppe lion and lioness | 10–22 | pair, pack | acacia\_island | pride 3–6 | 0.5 | dusk, night; shade by day | have |
| crownlands puma | 10–16 | loner | outcrop, mesa foot | 1 | 0.5 | dawn, dusk | have |
| hyena | 10–16 | pack | dry\_wash den | 3–6 | 1 | night | have var |
| honey badger | 10–14 | loner | dry\_wash, cairn | 1 | 0.5 | always | WM |
| stone basilisk | 16–22 | loner | boulder\_field, Bone-Cairn Ridge | 1 | 0.3 | day | new |
| manticore | 17–22 | perch | mesa ledges, Bone-Cairn Ridge | 1 | 0.2 | dusk | new |
| cyclops brute | 18–22 | loner | cairn, Bone-Cairn Ridge | 1 | 0.15 | day | new |
| dust-devil | 12–18 | loner (drifts) | Dust-Devil Pan, dry\_wash | 1–2 | 0.5 | day, wind | new (Engine fx) |
| Iron Tusk outriders | 12–20 | patrol | roads, Contested Pillar, oasis | 3–5 | 1 route | always | MH |
| Blood-Fang exiles | 12–20 | camp, patrol | bivouac, Contested Pillar | 4–6 | 0.7 | always | MH |
| Valenport bounty-hunters | 14–20 | patrol | west road | 2–3 | 0.3 | day | MH |

### Totals

About **8–10 groups per km² by day and 10–12 at night** across the alpha land, which gives 250–330 groups and 800–1,000 mobs. Each region has at least one night-only kind and at least one rare.

### The new base creatures

Concept views of the bases marked **new** above. Each becomes a concept sheet, then a fal model and a rigged AssetGenerator creature, as with the gnolls and harpies.

![canyon scorpion](pockets_life/m_canyon_scorpion.jpg) ![drake hatchling](pockets_life/m_drake_hatchling.jpg) ![basilisk](pockets_life/m_basilisk.jpg) ![manticore](pockets_life/m_manticore.jpg) ![cyclops](pockets_life/m_cyclops.jpg) ![hill giant](pockets_life/m_hill_giant.jpg)

![skeleton](pockets_life/m_skeleton.jpg) ![grave wisp](pockets_life/m_grave_wisp.jpg) ![snapping turtle](pockets_life/m_snapping_turtle.jpg) ![forest sprite](pockets_life/m_forest_sprite.jpg) ![goblin](pockets_life/m_goblin.jpg) ![dust devil](pockets_life/m_dust_devil.jpg)

## 7. Placement, step by step

One planner per continent, in `areas` (no Engine, no GPU), run once when the world loads, on a background thread. Same seed, same world: every co-op player gets the same plan. Each step only reads what earlier steps made.

### Step 1: the land layers (exist)

Height and slope, water level and pools, rivers and lakes, roads, towns and their farmland, tree cover and wood edges, region and biome per point, the level field. All of these are on `Continent` and `LifeData` today.

### Step 2: story pockets (exist, extended)

The hand-placed story pockets from `pockets.json` go in first. Each claims its footprint plus 30 m.

### Step 3: habitat pockets

For each region and each pocket kind of its biome:

1. **Fit map.** Score every point on a 4 m grid by the kind's rules (slope range, distance to wood edge or crest or water, inside or outside woods, kept-out zones). 0 where it may not appear.
2. **Clump field.** Multiply by a low-frequency noise (wavelength 300–600 m, seeded per region) that swings between 0.2 and 1.6. This makes rich and poor stretches, so pockets gather into neighbourhoods instead of spreading evenly.
3. **Draw.** Pick points with probability proportional to the score until the region's count for that kind is reached (count drawn from its density ±20%). Each pick blocks the larger radius plus 10 m around it.
4. **Clusters.** Kinds that cluster (ponds, barrows, cairns, acacia islands) place 1–3 extra ones within 30–80 m of each pick, if they fit.
5. **Dens.** Thickets, outcrops, fallen giants, gullies and tors each roll for a den inside.
6. **Shape.** Each pocket gets its own size in its range, an outline from noise, a yaw that follows the slope or the wood edge, and its seed.

Order of kinds: water kinds first (they anchor much of the life), then large ones (gullies, tors, boulder fields, copses), then small ones.

### Step 4: trails

For each region, the planner links water spots, homes and grazing with cheapest paths over the land (cost rises with slope, falls along wood edges and stream beds, and roads are crossed, not followed). Trails that many links share become **game trails**: they are drawn faintly (trodden grass) and life walks them. Fords and hedge gaps where trails meet are marked as **crossings**.

### Step 5: camps and patrols

Camp recipes come before loose animals, because animals avoid camps.

1. **Story camps.** Story pockets with a camp in their `life` get it (the Red-Briar fort, the Bandit's Chine).
2. **Faction camps.** For each faction with land in the region, its camp count is placed in stage pockets made for it: a `bivouac`, `bandit_hide` or `watch_post` placed inside or next to a fitting habitat pocket (a bandit hide inside a copse near a road). Enemy factions keep 300 m between camps.
3. **Patrol routes.** Each patrol faction gets routes along roads and tracks between its places (a town gate, waycamps, a watch post, a story pocket it holds). Routes of enemy factions are allowed to cross; the crossings are recorded as **clash points**.

### Step 6: animals and monsters

For each kind in the region's life table, in order: prey first, then predators, then haunts.

1. **Suitability.** For each candidate home (every pocket of a kind it likes, plus points on wood edges and open land with low weight) compute: home weight × needs met within range (water, prey) × (1 − fear) × level fit. Level fit is 1 where the level field matches the kind's range and falls to 0 two levels outside it.
2. **Draw with territories.** Pick homes by suitability. Each pick blocks `territory_m` for the same kind (and half of it for kinds of the same way and size). Herds may share a meadow; predators may not share a den.
3. **Count.** Stop at the region's groups per km² for that kind (±20%), or earlier when no home scores above 0.2. Better too few than in a silly place.
4. **Range.** Each group gets its range: home, its trail to water, a round for packs, perches for flyers.

### Step 7: time

Every group carries its `active` times. Night groups exist in the plan but only wake when the hour is right. Herds move to water at dawn and dusk along their trails. Predators rest at home at noon.

### Step 8: what the player sees

Nothing changes at runtime except what is awake: groups wake within 220 m as today, and far bodies (220–700 m) are drawn from the plan. Respawns come back to the same home, out of sight.

## 8. Data formats

All rules are data. Code only reads them. Missing or contradictory data is an error at load (no silent fallbacks).

### Pocket kinds: `data/world/pocket_kinds.json` (new, neon's look, shared)

```json
{
  "copse": {
    "story": false,
    "size_m": [12, 25],
    "terrain": { "kind": "none" },
    "look": "copse",
    "rules": {
      "slope": [0, 0.3],
      "wood_m": { "min": 60 },
      "road_m": { "min": 8 },
      "dry": true
    },
    "cluster": null,
    "den_chance": 0.0
  },
  "pond": {
    "story": false,
    "size_m": [6, 15],
    "terrain": { "kind": "bowl", "depth_m": [1, 2], "rim_m": 0.2 },
    "look": "pond",
    "rules": { "low_ground": true, "stream_m": { "max": 150 } },
    "cluster": { "extra": [1, 3], "within_m": [30, 80] },
    "den_chance": 0.0
  }
}
```

### Per biome: `pockets` in `data/world/veridia/biomes/<biome>.json` (regions thread's numbers)

```json
"pockets": {
  "copse":   { "per_km2": 5, "look": { "tree": "beech", "undergrowth": "hazel" } },
  "tor":     { "per_km2": 3, "look": { "stone": "chalk" } },
  "barrow":  { "per_km2": 2, "crest": true }
}
```

### Story pockets: `pockets.json` (exists) gets `life`

```json
{ "id": "gnollcrag_burned_cart", "...": "...",
  "life": [ { "recipe": "redjaw_lurkers", "chance": 0.6, "within_m": 40 } ] }
```

### Habitat profiles: `data/areas/habitats/<recipe>.json`

```json
{
  "razorback_boar": {
    "homes": { "thicket": 1.0, "copse": 0.8, "wood_edge": 0.6 },
    "needs": [ { "what": "water", "within_m": 300, "when": ["dawn", "dusk"] } ],
    "avoids": { "town": 200, "road_day": 40, "camp": 150 },
    "open_land": 0.2,
    "slope": [0, 0.35],
    "group": { "size": [3, 6], "lead": 1, "young": [0, 2] },
    "territory_m": 250,
    "range_m": 150,
    "active": ["dawn", "dusk", "night"],
    "way": "herd",
    "hunted_by": ["grey_wolf", "steppe_lion", "redjaw_scout"]
  }
}
```

### Per region: `data/world/veridia/regions/<region>.json` (exists) replaces `camps`

```json
"life": {
  "kinds": [
    { "kind": "razorback_boar", "per_km2": 2, "levels": [1, 6] },
    { "kind": "ivory_skeleton", "per_km2": 1, "levels": [6, 9] }
  ],
  "factions": [
    { "faction": "cliff_bandits", "camps": 3, "stage": "bandit_hide", "road_m": [60, 150] },
    { "faction": "valenport_yeomanry", "patrols": 1, "between": ["millwrights_crossing", "beacon_hill"] }
  ],
  "clump": { "wavelength_m": [300, 600], "swing": [0.2, 1.6] }
}
```

### Factions in the world: `factions.json` (exists) gets `field`

```json
{ "id": "cliff_bandits", "...": "...",
  "field": {
    "peoples": { "human": 0.6, "half_elf": 0.2, "orc": 0.1, "other": 0.1 },
    "ranks": ["cutthroat", "archer", "hedge_mage", "leader"],
    "outfit": "bandit_kit",
    "colours": ["#5a4a3a", "#7a2a20"]
  } }
```

The old `camps` block (count, gap\_m, spawns) and the 160 m cells go away once the new planner places the same and better.

## 9. Checks and acceptance

### Fast tests (tools/check.py, within the 2 minute budget)

- **Loads and fits.** Every pocket kind, habitat profile, region life table and faction field loads; every kind named exists in the bestiary with a model; every level range lies inside its region's band.
- **Rules hold.** On a small test continent: no pocket in water, on a road, in a town or on farmland; no two pockets overlap; no group's home lies where its profile forbids.
- **No grid.** The positions of each kind's homes are tested against even spacing: the spread of nearest-neighbour distances must be wide (coefficient of variation above 0.5) and no row or lattice may show in the angles between neighbours.
- **Deterministic.** The same seed gives the same plan, byte for byte.

### Slow tests (by hand)

- **Whole Veridia plan.** Counts per region within ±20% of the tables; each region has its night kind and its rare; planning time under 3 s on a background thread.
- **Walking rhythm.** Walk set routes (town to town on roads, and 10 random off-road lines per region) at walking speed, day and night. Measure time between sightings (within 150 m in view) and between fights. Pass: median gap between sightings under 45 s off road and under 90 s on road; no stretch of more than 3 minutes without a sighting; the gaps vary (no metronome).

### Looking at it

- **Map layers.** `tools/world_map.py --life` gets layers for pockets by kind, homes by kind with territories, trails, patrol routes and clash points, and a heat map per kind. We look at it before walking.
- **References.** Concept views first (this spec's images), then game shots at a watering hole, a copse on the downs, a gully in the Crags and a barrow at night, each painted over as a target.
- **PC runs.** Play through two regions on PyrionDesktop: `hitch.log` stays empty after loading; 40 full mobs and 150 far bodies hold the frame rate.

### Done means

Arnd walks from Millwright's Crossing to Brambleford and from Grom-Vash into the Bloodsteppe and sees life most of the time, in places that make sense, with quiet stretches between.

## 10. Ownership, order and open questions

### Who owns what

| Part | Owner |
| --- | --- |
| Pocket kinds and their looks (drawing them in Engine) | neon (outside agent), with the region thread's review |
| Pocket numbers per biome | regions thread ("Give Veridia's regions their own looks") |
| The planner (steps 3–7), habitat profiles, region life tables, camps, patrols | this thread |
| Factions acting (standing hostility, NPC vs NPC) | this thread, with the combat rules |
| New base creatures | a creatures thread (concept sheets, fal, rigging in AssetGenerator) |
| Humanoid mobs on MetaHumans | a separate thread, if Arnd agrees |
| Grom-Vash surroundings | orc city thread (keep 120 m off the town and its farmland) |

### Order of work

1. Agree this spec.
2. Planner steps 3–7 with the pocket kinds as plain placeholders that are drawn as markers only in a debug view, and the life we already have. Map layers and the no-grid and rhythm tests. *Result:* a natural spread you can see on the map.
3. Neon draws the habitat pocket kinds; the regions thread sets the numbers. *Result:* groves, tors, gullies and ponds in the land.
4. Waiting models (AG and WM) into the bestiary with habitat profiles.
5. Far bodies.
6. Humanoid factions, standing hostility, patrols and clashes.
7. New base creatures as they come in.
8. Story pockets with life, rares.

### Open questions for Arnd

1. **Blood-Fang orc raiders near Grom-Vash**, as orc starters' first humanoid enemies: yes or no?
2. **War parties:** only clash when their routes cross, or also take and hold places (the Contested Pillar changing hands)?
3. **Separate threads** for new base creatures and humanoid mobs?
4. **Rhythm targets:** a sighting every 45 s off road and every 90 s on road. Right, or busier?
5. **Far bodies** from 220 to 700 m: OK?
