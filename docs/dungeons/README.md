# Dungeons beyond the starter hollows

**Before you change a dungeon, read [the principles of dungeon construction](PRINCIPLES.md)** (Arnd, 2026-12-30), with
[the smuggler den](smuggler-den-example.md) as the worked example. Which dungeon is next, and who has it: [the queue](QUEUE.md). Where an older page here says otherwise, for example
that patrols turn before they reach another group, the principles are the aim and the older page is how it works today.

[Playable work and open questions](https://github.com/ArndRosemeier/Solvane/issues/372) · [Claude's proposals](missing-dungeons-ideas-claude-opus-5.5.md) · [Neon's proposals](../dungeon_ideas_neon_gemini.md)

The two proposals are snapshots. Check the world and encounter data before adopting names, levels, locations or drops. In particular, the starter routes changed in [0.383](https://github.com/ArndRosemeier/Solvane/pull/436).

[Cinderwick Underways](underways.md) · [Entrances and playable routes](underways-survey.md) · [Test walk](../TESTING.md#underways-walk)

## Vertical routes

Read [Vertical dungeon design and the Bel-Khaz freight lift](verticality.md) alongside the individual drafts. It records the direction for all seven sites, the first mechanical prototype and the limits on magical travel.

Start with the [Bel-Khaz implementation plan](bel-khaz-implementation.md) for the moving-deck test, two-stop freight circuit, party travel and four-wing build order.

## Patrols

Arnd (2026-12-20): most mobs in a dungeon can stand at their posts, but a few patrols keep a place lively and make players watch where they go.

- **Starter hollows.** A hollow's roaming pack walks out of its room along the tunnel it came in by, and back. A hollow whose plan has no roaming pack sends its first ward walking instead. 11 of the 12 hollows have a walker by this rule. [Silkroot Grotto](silkroot_grotto.md) is laid out by hand and has a pair of its own.
- **Delves.** Up to two packs per delve (`DELVE_WALKS`) walk an open passage to the doorway of the next room and back. The entrance, the overlook, rest rooms and the exit stay clear, and a walk turns short of a hazard or a sump.
- **The walk** (`encounters/hollows/corridor.rs`). The walkers go in single file, 2.2 m apart. A walk is made only where the carve gives floor, head room and room for the body at every step (tried every 0.8 m), both ways and for each walker. It turns before its pull could reach another group (`link_radius` + 3.2 m), so every pull is still one the player chooses. A shorter walk (under 8 m) stays a post.
- **The Ziggurat and the Vault.** Each has two patrols in `data/encounters/<place>.json`. Each pair walks the middle of a passage between two boss rooms and turns before either chamber.
- **The Frost-Thane's hall and the Sky-Roost.** Three patrols and one, written with their floors in the same file: on the wall walk, on the ways from the mead hall and from the forge to the Oath Table, and between the Gallery and the Winter Eye. The honour guard of the Roost goes its rounds as a [crew](crews.md).

The slow `cave_walkers_go_out_and_back_on_the_carved_floor` (`game/tests/camp_life.rs`) sends every one of them out and back on the carved floor.

## Doors, levers and notes

Neighbouring doors differ in how they open or what they are made of, and none says what another says: [how to write one](doors.md). A room behind a false wall: [secrets](secrets.md).

## Checks after moving things

After moving a room, a prop, a camp or a fixture run these slow tests, each with `DUNGEON=<id>` for one place:

- `walk_authored_wings`: every room and passage keeps 8 m of rock over it, and all routes and entrances can be walked. The Sheared Spire's crawlway was open to the sky for want of this run.
- `nothing_stands_in_an_altar_or_a_chest`: no prop and no creature stands in one. It prints how far to move the altar or the chest.
- `what_stands_in_a_dungeon_stands_on_all_of_its_foot`: no prop has air under an edge of its foot. A new or remade prop is measured first: `python3 tools/prop_feet.py`.
- `dungeon_camps_stand_on_floors` and `dungeon_dressing_finds_its_floors`.

## The Frozen Crown

[The Hall of the Frost-Thane and the Sky-Roost of Vaelryx](frozen-crown.md): twelve rooms each, two wings of the same old war, and how to build rooms under the open sky.

## Sylvaris · The Eclipsed Spires

[Refined city design](sylvaris.md) · [Neon’s original proposal](sylvaris-plan-neon.md)

The proposed level 5–40 city dungeon uses glowing Ascension Wells to connect districts. Ground guards signal the danger above. The ride and landings are combat-free.

## The red steppe · two small places

[Redstinger's Hollows and the Caravan Pool Grotto](red-steppe-delves.md), a scorpion warren (7–10) and the spring under an oasis (17–21). The [Grotto](caravan_pool_grotto.md) was made anew.

## Under the fen · two small places

[Sunken Vane's Crossing and the Drowning Sink](fen-delves.md), a street the peat has closed over (18–22) and a sinkhole with a mere under the mere (20–24).

## A crypt, a barrow and a dig

[The Pyre-Field Catacombs, the Star-Circle Barrow and Mirelle's Flooded Dig](east-delves.md), levels 26–30, 28–32 and 42–46. The first was [reworked on 2026-12-31](pyre_field_catacombs.md).

## The Sundered Coast · two wrecks

[The *Silver Sovereign*](silver-sovereign.md), a galleon inside a reef, levels 34–40. [The Sheared Spire](sheared-spire.md), a tower and the half of it that fell, levels 38–44.

## The Hollow Sun

An observatory cut into the downs west of Brambleford. Ask Ludo Tongs at the smithy about **brass** for a short first trip. The first gear should be obtainable at level 5, with a way out before meeting a veteran. His later errands are optional. A group can go straight to the Watch Gate or the depths.

| Wing | Levels | Landmark and route | Named encounter |
| --- | --- | --- | --- |
| The Pickers’ Arcade | 5–9 | Amber gate at (-160, -1050). Keep west for the apprentice sun or turn south into the scrap loft. | Nix the Sunpicker, 8 |
| Court of the Second Hour | 10–13 | Turquoise gate at (-160, -1300). The crossing links the first two districts. | Meret of the Last Watch, 13 |
| The Water Clock | 13–17 | Look down from the High Walk or enter at floor level from the crossing or Caged Dawn. | Nineweight, 17 |
| The Burnt Ephemeris | 18–21 | Enter via the sluice or the toll. The scriptorium leads to Last Light. The flue below the stacks leads to Nightfall. | Archivist Ved, 21 |
| Engine of the Eclipse | 22–25 | From Nightfall, take the windlass or the longer route through Equinox to Corona. Follow the arches east to the Black Sun. | Solenne the Unsetting, 25 |

It was made anew in 2026. How it plays and what is hidden: [the upper two wings](hollow-sun-upper.md), [the lower three](hollow-sun-lower.md).

The two gates lead into a single network of 54 rooms and 74 internal passages with many loops, about 7 km in all. The deepest routes fold under the clock and return to the same axis as the apprentice sun.

![Upper workings and deep passages at the same scale](hollow-sun.png)

The two plans show sampled cave openings grouped by wing. They share the same coordinates. A and B connect the plans. See [the excavation recipe](excavation.md) to reuse the geometry in smaller delves.

### Authoring more entrances

For short descents through town paving or a building, use `town_entries` as in the [Cinderwick Underways](underways-survey.md). Each opening has its own discovery pin and ladder. The surveyed cuts preserve the surrounding streets. The daylight tunnel rules below apply to outdoor mouths.

Declare `entrances` in the dungeon file. Each entry names a daylight tunnel and a display name. Run the first flat segment inward from 3 m behind the threshold. Start with at least 5 m of level floor. The first threshold coincides with the site's yard and keeps the dungeon ID. Later thresholds use the tunnel IDs as permanent keys for map discovery and travel. Leave at least 128 m between thresholds so the terrain shoulders do not overlap.

Keep layout and wing membership in `data/dungeons/`, encounters in `data/encounters/<place>.json`, and the set of chamber fittings and camera views in `data/looks/dungeons/`. In long level arcades the first and last spans belong to their rooms. Only internal spans receive ribs. Rotate fittings with `yaw_deg` to leave the approach paths open. The [calibration notes](../../calibration/hollow_sun/reference/README.md) cover visual review.

Run `cargo test -p solvane_game --lib dungeon::landmarks:: -- --include-ignored` for camp and relic coverage, both approaches, every metre along the tunnels, and clearance against the actual placed props.

## Old Mariner's Barrow

Both proposals bring the player to a ship burial in the Suncoast Downs between the starter caves and Gnollcrag. The tomb is a short solo expedition for levels 6-9. The field and interior share a site. See the [four concept views](../../calibration/old_mariners_barrow/concept/README.md) and [paint-over](../../calibration/old_mariners_barrow/reference/README.md).

**The promise at the door.** You see a high wooden prow and three lamps through a grille. By the time you stand beside those lamps you should recognize the doorway from the other side. Claude's ship with lit ribs supplies a destination. Neon's grille and barred return let you measure the journey against it.

1. From the cairn, head north toward the light at the cut into the third mound (`540, 970`). Keep the two other mounds intact. Leave the first landing quiet so you can look through the bars before anything pulls.
2. At the fork, choose the dry chalk shelf or the lower passage. Each has one captain with his crew. At night a grave-wisp can draw you off the shelf toward an optional find. Never put a required key on a night spawn. Who lies where, and what is hidden: [the barrow's own page](old_mariners_barrow.md).
3. Rejoin at the boarding stair. Face a distinct tomb keeper here, Bosun Haldrick. Keep a clear retreat down the steps. On the deck, a lever within reach opens the grille from the far side. Put the reward beside the lamps, out of reach from the entrance. Leave the long route open too.

## Placement and checks

- The [map](../../data/world/veridia/map.json) landmark and [field](../../data/world/veridia/pockets.json) both center on `[550, 1000]`. That is the cairn. The third mound provides the cover needed by the ship. The original surveyed positions are in the ignored barrow_survey test. Preserve discovery, grass cover, the cairn and the surface path. A blanket exclusion or a second entrance through the cairn would destroy the site.
- Keep [Sir Aldric](../../data/world/veridia/rares.json) in his outdoor camp. The [grave-wisp](../../data/bestiary.json) is nocturnal. Bosun Haldrick guarantees gear and offers Haldrick's Tide Ring on the first kill. The shared reliquary contains the Mariner's Sounding Lead. Keep mandatory progress independent of time and rare rolls.
- Extend the existing [delve planner](../../areas/src/dungeon/delves.rs) for the ship burial. ShipBurial anchors the hull to the goal chamber. Give the carved space, fixtures, camps, collision and minimap one shared plan. Reuse the host's barred return and shared loot handling. Prepare the hull off the frame thread.
- Prove that a player cannot take the reward or release the return through the bars. Walk both paths in both directions, including after a wipe. Check floor support, camera clearance beneath ribs, a second player joining late, and save and reload before and after the lever. Compare the four camera views against paint-overs before judging the art.

## Thornwall Estate

The haunted garden estate west of the Wayfarer's Rest (levels 12-20) has its grounds, camps, Captain Rook and both Wonders built. See [thornwall.md](thornwall.md) for the plan, what is still to build, and how to shoot it.

## After the ship

[Saint Veyn's route study](saint-veyn.md) follows Blight Road to the gate. It covers the four wings, a measured first circuit through the quarantine cloister, the concept views and the missing gameplay support. The next step is a walkable blockout.

## Vault of the Pale Conclave

The drowned academy off the Sundered Coast (levels 42-52) is built: a seawall and moon-lit air-lock, 17 passages between 12 rooms, and four wings that keep the sea behind glass. It was [reworked on 2026-12-31](vault_of_the_pale_conclave.md): living mirrors, hidden rooms, a proctors' round.

| Wing | Levels | Rooms | Principal |
| --- | --- | --- | --- |
| The Drowned Seawall and Air-Lock Vestibule | 42-45 | seawall, vestibule, index | |
| The Hall of Fractured Mirrors | 44-48 | mirrors, scriptorium, stacks with the reading dais | Arch-Librarian Seraphine, 47 |
| The Ley-Siphon Conservatory | 46-50 | conservatory with two ledges, siphon works | the Titan, 50 |
| The Astrolabe Chamber of the Sundering | 49-52 | meridian, lens vault, astrolabe | Malveron, 52 |

Six rare hunts (44 to 51) carry seeded items. A winch below opens the barred way straight back up. The room art is `game/src/dungeon/landmarks/conclave/`, its painted targets are in [calibration](../../calibration/pale_conclave/reference/README.md). The principals have models of their own (`creature_conclave_librarian`, `creature_star_ash_titan`, `creature_conclave_magister`) and raise their arms while they cast. Astral sphinxes guard the index's star stair and the meridian, where the rare Silent Meridian is one of gold. The scholars' camp on the cliff has the quest giver, a quartermaster and a grave-keeper, open to every people.

## The four expeditions

All four sites are open without the quest. Each has a loop through two branches and a final approach. A party can split its visits across sessions. Take the relevant commission before fighting for quest credit. The three principal kills count in any order. The outdoor hunts award extra XP up to hand-in.

| Commission | Where to ask | Mouth (east, south) | Branches and finale |
| --- | --- | --- | --- |
| The Empty Skin | Kett Shard in Verdant Landing, **scales** | Shattered Fang (3830, 7080) | North to Ssketh (43), south to Kaelor (45). Ascend the Split Stair to Azzaroth (48). Vorak (44) hunts south of the approach. |
| The Errant Star | Ysolde Varre in Valenport, **astrolabe** | Pale Conclave air-lock (−2070, 1630) | From the index take the north passage to Seraphine (47) or the south to the Titan (50). Meet at the meridian and head east to Malveron (52). The survey offshore has its own discovery. |
| The Fourth Place | Varr Coal in The Last Fire, **supper** | Frost-Thane (4630, −6410) | North to Hrungnir (54), south-east to Skadi (56). Turn south-east at the oath table for Torvald (58). Brakk (52) grazes west of the gate. |
| A Kettle for the Sky | Niva Rime in Kraghold, **whistle** | Sky-Roost (2360, −7152) | West to Aurelion (57), east to Kaelithra (58). Climb north from the winter eye to Vaelryx (60). |

These are encounters and ordinary commissions. The Class Relic crafting stages, faction requirements and Veil-Seal turn-ins are separate progression systems. Brakk has a mammoth rig. The [Shattered Fang creatures](../../game/assets/creatures/README.md#relic-expeditions) share a bronze crest and scale patterns. Ssketh and the priestess travel on articulated tails and the spear-guard walks on two legs. Other encounters still reuse models, including the Frost-Thane giants and the Sky-Roost drakes. The fights use the existing combat sheets. The limitations recorded in the bestiary, including simulated mirror images and missing airborne reinforcements, still apply.

Run the room calibration with `WARREN_ID=ziggurat_of_the_shattered_fang GNOLL_VIEW=rift_altar cargo run -p gnollcrag`. Other final views are `astrolabe`, `throne` and `crown_rim`. The calibration shows the environment without combatants.

## Build plans for the remaining signature dungeons (`neon`)

Dedicated architecture, encounter, loot, and phased build plans for the three unbuilt canonical dungeons and full upgrades for the four expedition stubs:

| Dungeon | Levels | Region | Current State | Build Plan |
| --- | --- | --- | --- | --- |
| The Sunken Forge of Bel-Khaz | 18–30 | Ironspine Highlands (Emerald Reach) | Built, reworked 2026-12-31 (`seal_of_the_forge`) | [sunken_forge_of_bel_khaz.md](sunken_forge_of_bel_khaz.md) |
| The Root-Maw Abyss | 25–38 (+40) | Chasm of Falling Roots (Emerald Reach) | Unbuilt | [root-maw-abyss-plan-neon.md](root-maw-abyss-plan-neon.md) |
| Cinderwick Under-Vaults | 28–40 | Cinderwick / Emerald Reef (Ashen Archipelago) | Unbuilt | [cinderwick-under-vaults-plan-neon.md](cinderwick-under-vaults-plan-neon.md) |
| Ziggurat of the Shattered Fang | 35–48 | Veil-Scarred Basin (Ashen Archipelago) | 13-piece stub (`seal_of_the_fang`) | [ziggurat-of-the-shattered-fang-plan-neon.md](ziggurat-of-the-shattered-fang-plan-neon.md) |
| Vault of the Pale Conclave | 42–52 | Sundered Coast (Veridia) | Built (`seal_of_the_conclave`) | [vault-of-the-pale-conclave-plan-neon.md](vault-of-the-pale-conclave-plan-neon.md) |
| Hall of the Frost-Thane | 48–58 | Sundered Fjord (Frozen Crown) | 13-piece stub (`seal_of_the_crown`) | [hall-of-the-frost-thane-plan-neon.md](hall-of-the-frost-thane-plan-neon.md) |
| Sky-Roost of Vaelryx | 52–60 | Aurora Peaks & Crown-Rim (Frozen Crown) | 13-piece stub (Lv 60 Sovereign) | [sky-roost-of-vaelryx-plan-neon.md](sky-roost-of-vaelryx-plan-neon.md) |
