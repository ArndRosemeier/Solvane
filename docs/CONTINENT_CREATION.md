# Building a playable continent

Start with a journey someone can finish alone. **Arrive, find work, leave town,
see something worth pursuing, survive a setback and get home.** Build this
journey across one piece of the continent before repeating it along the coast.
It exposes missing travel, progression and streaming work while the map is
still cheap to move.

This guide records what we learned building Cinderwick and the Outer Isle
through Solvane 0.494. Use [Expansion](EXPANSION.md) for data examples and
planned regions, the [scene quality bar](SCENE_QUALITY.md) for art review and
[Testing](TESTING.md) for run instructions. The [world bible](../world_bible/README.md)
sets the fiction. The files under `data/` set the playable rules.

## 1. Decide what the word continent means

| Intended change | Where it belongs | What proves it works |
| --- | --- | --- |
| A new region or island someone can visit from the current game | Extend [Veridia's map](../data/world/veridia/map.json) on the existing grid. A region can name a different bestiary homeland in its `continent` field. | A new character and an existing visitor can reach it, save there and get back. |
| An independent terrain draft | Give the patch its own `continent`. Its lower-case form selects `data/world/<id>/map.json`. The map ID must match. | A fixture loads that patch, checks the map and builds its own terrain and dungeon cuts. |
| A second independently playable map | First implement map selection, map-qualified destinations, transfer and restore. See [the shared work](EXPANSION.md#shared-work). | Two maps can share a node name without ambiguity. Failed loads, expiry, split parties and rejoin leave players on safe ground with a way home. |

**The Outer Isle is the first case.** It belongs to the Ashen Archipelago
and streams on Veridia's grid. The game still boots `suncoast_patch` in
[land.rs](../game/src/land.rs). A new folder or a change to a region's
homeland cannot switch the world beneath a player. Preserve the patch's
original spelling in saves. Keep existing world origins, place IDs and camp
save keys stable as the coastline grows.

For an independent draft, exercise `WorldMap::load` **and** `map.problems()`
in the fixture. Then call `land::game_continent` with that patch. It selects
dungeons through `Warren::for_continent`. A draft may omit its own dungeon
books. Test that missing books leave the draft empty, malformed books fail
and no Veridia dungeon appears by accident.

## 2. Draw the first journey

Write a short brief on the issue before assigning files. Give one person
ownership of the map coordinates, IDs and integration checks. Art, quests and
encounters can then use the same named places in parallel.

| Question for the brief | Outer Isle answer |
| --- | --- |
| What identifies this country before the HUD names it? | A broken volcanic rim behind copper roofs, steam and the long arches over the bay. |
| How do I arrive and return? | Everyone starts at the auction. The Circle of Nations leads to the big cities and back. Take the Concord Span south for Solkara on foot. |
| Why do I leave the safe streets? | A salvage badge has two owners. The dispute sends me to the beach and eventually to the abandoned works. |
| What can I choose? | Take a fixed wage or share with the crew. Hunt drakes off the main route. Later decide what to do with the crew's names. |
| What draws me off the road? | The ring and the lit stair share the ninth pier. The road stays open even if nobody ever turns the dial. |
| What proves the journey is complete? | A solo player can reach Old Overtime, operate the gate and return to Boro for a personal ending. A small party can finish together. |

For a whole continent, draw the connections between regions first. Give
each branch a reason to exist, a visible destination and a fallback if a
gate is unavailable. Build one complete branch, then a second that challenges
a different assumption. A canopy town above a road tests floor selection.
An island across a strait tests public travel. Before filling in the rest,
walk the boundary both ways and check weather, encounter levels, music,
map labels and the last safe place to turn back.

Make concept views from the description before laying out geometry. Include
an ordinary approach, the skyline from town and the view back from the
destination. Write down what each picture teaches about scale, direction and
construction. Compare with the [Outer Isle concepts](../calibration/outer_isle/concept/README.md).

![Cinderwick harbour with the caldera behind it and the Concord Span crossing the bay](../calibration/outer_isle/reference/harbour.png)

*Art target, painted over a game frame. The bridge gives the player a bearing.
The harbour needs a street to the quay, a solid deck and a readable limit to
the crossing. The picture alone proves none of those.*

## 3. Build in an order that catches expensive mistakes early

### Coast, water and elevation

1. Keep the existing `coast`. Append disconnected outlines to `islands` and
   extend the bounds. Use metres, X east and Z south. Use `WorldMap::landmass`
   for connectivity and, inside the areas crate, `WorldMap::shorelines` for shoreline work. Check every
   inhabited landmass for a return route.
2. Place the catchment, passes, river mouths and harbour before levelling
   building plots. Follow water downhill to its outlet and inspect the map
   at the mouth. A circular town pad can bury a quay. Cinderwick keeps the
   natural grade down to the sea.
3. Author terrain in `biomes/<biome>.json` and life in `regions/<region>.json`
   under the world directory. Check both resolve. A missing biome recipe can
   fall back silently. Inspect the [island biome](../data/world/veridia/biomes/cinderwick_the_brass_quays.json)
   alongside its [population](../data/world/veridia/regions/cinderwick_the_brass_quays.json).
4. Decide what the water must do. A river needs a continuous bed and banks
   through the road cuts. Use `Continent::bake_rivers` and `RiverNear::profile`
   for its channel and bridge clearances. A puzzle that depends on flooding
   needs a bounded source, drain, overflow and reset test. A scenic bath can
   keep its water within the model.

At **Penny Springs**, painted surfaces and striped spills looked solid. Now one animated water material shades the depth of the pools. Three
falling sheets follow arcs into lower basins, and droplets share their flight.
The shader bends straight crests and carries froth down steep faces.
No water enters the terrain solver. Use this for visible circulation. A
swimmable pool would also need gameplay water and entry and exit checks.
See [the spring recipe](../game/src/towns/landmarks/cinderwick/trail/springs.rs).

### Roads, buildings and travel

- A map road is drawn as straight runs between corners; give it `wind_m`
  (the most it may wander off the drawn line, about 40 for a track) and it
  is laid with its corners rounded into curves and a gentle wander that
  keeps to the low ground (`areas::world::winding`, done as the continent
  is made). It keeps to its drawn line at its ends, bridges and fords,
  junctions, places (out to 1.15 times a footprint, where towns read their
  gates; 250 m past a cut site such as a dungeon yard), beside rivers, lakes
  and the coast, and inside ground laid out for the drawn road: the
  hand-built patch (and 150 m round it), canopy towns' approaches and
  district country. Every Veridia road winds (40, built flagstone roads
  20) except a few laid as built or drawn bend by bend (`wind_m` 0: the
  Ember Stair, Bath Walk and the Outer Isle's tracks). Draw a new road
  with `wind_m` too, and re-bake the atlas after changing any.
- Connect intersecting roads with an identical vertex so the grade is
  shared. Use the actual gate, door or quay as the last waypoint. Walk from
  outside the wall to the market and back. Check the reverse view from the
  water, where a missing stair or an open side of a promenade is easy to see.
- Fit NPC posts and patrols against finished solids, stair levels and door
  swings. Check the occupied floor and conversation distance. A guard who
  can reach a point on the plan can still spend the night walking into a wall.
- Make the same geometry supply rendering and movement. For example,
  [Concord](../game/src/towns/landmarks/concord.rs) uses one bridge profile
  for the deck, collision and restored feet. Verify both directions, a swimmer below
  and a reload on the stair. Give each shore a view of the opposite skyline
  without spawning the same bridge twice.
- Give an inhabited island a gate at the Circle of Nations, or a keeper on each
  side with a free way (`gate.to`). Let `Host::validate_keepers` check that
  every island is reached. Test who opens it, a follower, an expired opening and the return trip. A visit
  by gate grants no personal spell attunement. Put each neutral keeper
  at an exterior Way-Spire. Test the landing, walk to the keeper and return
  gate with the local watch set to attack on sight. Keep the whole path beyond
  guard range. See [public gates](EXPANSION.md#public-gates).

### Connecting a capital to its market

Read [How the peoples of Solvane build](CULTURAL_ARCHITECTURE.md) before choosing a street profile.

Keep the existing market ID for travel, residents and saves. A second
district can have its own display name. Nyx-Vael, for example, belongs to
`morrow` and starts south of Morrow Post. Use `SOLVANE_START=morrow:market`
to walk down from the post or `SOLVANE_START=morrow:venue:sireth` to arrive
at the Listening Gallery.

Choose one foundation on the settlement in `data/world/veridia/map.json`.

- Use `canopy` when two streets can cross at different heights. The Engine
  crossing supplies both the drawn walks and the headless plan.
- Use `hold` for one continuous floor rising or descending from the market.
  Set `facing`, `approach_m` (distance to the foot of the ramp) and `rise_m`.
  [Hold](../areas/src/continent/holds.rs) grades the ground and defines each
  street in local metres. The ramp begins at zero, with +Z into the district.
  Local +X points east on a southbound approach. Join streets at identical
  points and leave the market side of the ramp clear so followers can exit.
  The town worker builds the [architecture](../game/src/towns/landmarks/holds.rs)
  and its solids in that same frame. Give each new culture its own plan.
  For cut stone, use the [stonework workshop](../game/src/towns/landmarks/stonework.rs).
  Give it the local palette and place piers, arches, arcades, banners and
  [actor statues](../tools/statues/README.md) in metres facing local -Z.
  Install once per frame of reference to share materials and distance levels.
  Keep collision on the structural volumes and leave the clear span open.
  Where the building meets a cliff, use the [fractured slab](../game/src/land/fracture.rs)
  shared with the river gorges. Give each slab a bedding direction and
  texture scale, then call `apply_uv` on the batch. The [Ironspine example](../game/src/towns/landmarks/holds/forge/mountain.rs)
  seats the spurs on a sealed vault, keeps the gallery clear and roots
  spruce on the actual cap faces. `Art::plant` shares a model and distance
  levels across the stand. Supply local positions and tree heights in metres.
  For buried halls, pass the outer rock mesh to
  [seal_vault](../game/src/towns/landmarks/holds/vault.rs) once. It closes
  the roof and carries the fractures onto the underside. Keep the ceiling
  clear of the street silhouette. In [Nyx-Vael](../game/src/towns/landmarks/holds/underroots.rs)
  the taproots frame the eclipse from either end of the procession. Violet
  marks the Listening Gallery and amber marks the Sealed Court. Check both
  branches at eye level, including the return from the Court of the Last Lamp.
  The [inlay](../game/src/towns/landmarks/holds/inlay.rs) follows the street
  graph. A landing covers each junction past the ramp. Leave ten metres
  between junctions to keep adjacent crests clear. Service signs use
  the venue kind and face the same direction as the keeper.
  Send coloured lamps through the town's fixture list. Use sheltered
  exposure under a vault so daylight outside leaves those lamps lit.
  Both exposures still sleep with distance and unload with their town.

Name each service once in `venues`. A keeper uses `post: "venue:<id>"`.
In a hold, author the position and facing locally, with Y relative to the
floor. In a canopy, use offsets from the grove origin. Map pins, travel
and conversation positions use that address. Put an approach landmark
in common knowledge and give a market resident directions. Rebuild the atlas
and manual. Exercise the arrival, the service and the return to market with
`from_market_to_every_hold_and_back` or
`canopy_towns_keep_the_upper_floor_and_release_the_river`.

### Starter life and the route inland

**Preserve the old region’s sampling bounds when extending the map.**
[region_samples](../areas/src/places.rs) draws seeded positions inside the
bounding box of the region outline. Even moving a point out at sea can move
the camps on land. When Solkara joined the map, shrinking Cinderwick’s
southern bound from 4512 to 4480 left the Bell Thief without a harpy roost
at the game’s 8 m resolution. The coarser 16 m check passed. Run
`all_rare_hosts_survive_on_the_native_terrain` on the combined world before
baking the atlas. Check the old island’s starter route as well as the new one.

Design for one player, then check a companion and a small group. Keep
residents at useful posts. Give the place motion through working machinery,
weather, surf, animals and light. The port needs neither a simulated economy
nor a crowd of other players to feel inhabited.

| Stage | What to place and test | Outer Isle example |
| --- | --- | --- |
| First minutes | A safe start and bind, guards who tolerate the intended starters, a buyer, affordable supplies, trainers and recruitment | Goblin market, five training posts and the first salvage choice |
| First excursions | A readable first pull, loot worth selling and two distinct [starter hollows](HOLLOWS.md) with different approaches | West to the beach and Boiler Sink, east to the Lost Assay |
| Into the region | A landmark visible before its turn, side discoveries and a route back without a spell | Runner's Cut to Contraband Cove, then Brine Run past Penny Springs |
| A longer trip | A place to turn back, an optional hunt and a dungeon that a solo player can operate | At Last Shift Works take Slag Road to the nest or Shift Path to the Dynamo |
| Return | Shared physical changes, personal rewards and choices, useful dialogue for a returning character | The party opens one iron gate. Each player resolves the story of the spoon. |

Use [starter rings](../data/world/veridia/starter_rings.json) for the first
fights, region recipes for the wider population and `at_places[].offset_m`
for groups tied to a landmark. Offsets run east and south from its pin.
Reserve these before filling the rings. Keep arrival points, roads and the
view of the objective clear. Give a required hunt an isolated target at noon
and midnight. Let density and difficulty vary elsewhere. A quiet overlook
makes a crowded nest easier to read.

Use [starts](../data/world/veridia/starts.json), [quests and posts](../data/world/veridia/quests.json),
[hollows](../data/world/veridia/hollows.json) and [delves](../data/world/veridia/delves.json)
as the worked data. Trace each clue from the giver to the named fork, actual
target and turn-in. The quest's suggested level and the minimum level to
accept it can differ. Count mutually exclusive choices once when estimating
a player's progression. Check a full bag, a death, a late join and a reload
between the shared lever and personal reward.

At a coastal town, the `harbour` post follows the town end of the planned
quay ramp. Erel at Moon-Tide Harbor is the example. Check the conversation
space on the real town plan. A service desk or shop needs a Talk button
even when the person only answers a question in someone else’s quest.
`QuestBook::has_talk` covers those speakers, while `gives_quests` controls
the map marker. Exercise both sides of a choice through the same desks a
player will visit.

## 4. Give the place a recognisable face

| What failed in play | What to change | Where to judge it |
| --- | --- | --- |
| Rounded crags and rock shoulders | Use the shared planes in `areas/src/continent/bedrock.rs` for exposed rock. Keep the smooth noise for softer ground. The `crags_m` recipe controls height and scale. The terrain worker in `game/src/land/outcrops.rs` adds solid slabs beyond that height on steep ground. It shares `fracture::split` with the Ironspine. Keep routes clear when changing the size of the outcrops. The shared granite beds live in `data/looks/ground_tiling.json`. | Survey the skyline, the near face and the road grade. Include the cliff pass in previews. |
| Round heightmap hills, rock only painted on (Arnd, 2026-12-20) | Give the region a `relief.rugged` recipe (`areas/src/continent/rugged.rs`): where the broad land is steeper than `slope[0]`, or on a map ridge's crest (`ridges`), rock breaks through as crag planes (`crag_m`) and bedded ledges (`bed_m`, `hard`, `strike_deg`, `dip`) whose risers are steep enough for Engine's cliff faces. `slabs` lays solid plates of the hard bed jutting from the ledges' lips (`game/src/land/ledge_slabs.rs`). Few hard beds and a real dip, or the hillsides read as rice terraces from above. Round hills are the exception: aim for rock on well over half of the hilly ground (`share` about 0.85, `slope[0]` under 0.2). The rock keeps off places and placed things by itself (`rock_room`); woods thin out over rockiness 0.4 to 0.9 (`BARE_ROCK` in game/src/land.rs) so the rock shows from afar, and ledges stop on land already steeper than about 1 (crags alone there); a region with a `district` keeps a light recipe, since the district is its rock and mouths and ways up need even ground. Buttes keep most of their rise as cliff (`cliff` about 0.8) over a narrow apron. | From 30-40 m above a hillside, and on foot under a ledge |
| A repeating rock stamp covered the mountain | Break the silhouette into unequal peaks, ribs and gullies. Carry the fracture pattern into the material. Keep strata quiet enough that they do not form new stripes. | From the market, across the valley and close to a face |
| Green detail disappeared at a distance | Let `ground.slope_cover` feed both distant moss and nearby brush. Reserve bare hot rock, sheer faces and the waterline. | Walk through the change in detail, then look back |
| Stalls and machinery looked unused | Identify the job. Give a hoist a load path, a winch bearings, a stall tied fabric and partly unpacked stock. Let ivy and damp collect where they could grow. | Eye height beside a stall, behind the building and from the road |
| The local predator looked borrowed | Invest in one distinctive silhouette. Reuse its rig and recolour when the anatomy fits. Check gait, attack timing, death, distant meshes and target portraits. | Slag Tooth's adult Slag-wing beside the existing hatchling, then in motion |
| An attractive view concealed broken play | Check the physical route, doors, collision, overhead clearance, vegetation cuts and camera transition together. | Approach and exit on foot, including the first frame after a portal |

Spend the shared budget deliberately. A texture at another tile pitch can
consume another ground layer. Check the **whole** palette with cave walls and
floors included against the current limit of 64. Fitting Cinderwick's basalt involved
sharing a granite scale in the Ashen Marches. Flag cross-region adjustments
on the issue and inspect the other region too.

Prepare distant landmarks on a worker. For a town-linked site, use
`Art::outpost` for its own navigation grid and keep it inside the town's
streaming radius. Feed prepared pieces through `Art::spawn_some`. Approach,
leave and revisit. Watch for missing solids, accumulating emitters or new
materials on each visit. Reuse Engine's material paths. Record a general
renderer limitation in Engine when the shared path cannot express the look.

## 5. Prove the route at three scales

Run commands at the repository root. Follow [the test rules](../AGENTS.md)
and [PC and capture guide](TESTING.md) for approvals, locks, isolated saves
and mute. The real-map and native steps below are separate from the fast tests.

**Data.** Start with `cargo test --locked -p solvane_areas --test world --test destinations`.
These tests cover the existing world. Give any new map its own fixture. Check
the region and bestiary IDs, place references, town palettes, road joins,
public connectivity, unique camp IDs and landing floors. Add a fast boundary
test for each new shared rule.

**Actual ground.** With approval, use the relevant commands below.

```sh
cargo run --release -p solvane_areas --example continent -- veridia 8
python tools/fast_tests.py --isle
cargo run --release -p solvane_game --example atlas -- --preview
```

- The first command accepts a map ID and cell size. It writes a shaded
  height study to `target/continent/`. It uses the first patch and
  `Continent::new`. It omits the live recipes and dungeon cuts.
- The second runs the [Outer Isle checks](../tools/fast_tests.py), including
  ignored tests. Adapt [the real-map walk](../game/tests/world_life.rs)
  for each new route. It samples road centres at most one metre apart,
  checks dry ground and steps below 0.45 m, finds levels 1–15 and checks
  three solo hunts. Those numbers describe this island. Also check the
  edges of roads, player-width clearance and the last steps into buildings.
- The atlas command **rewrites tracked Veridia tiles**, even with
  `--preview`. Use a clean worktree. Rebake after changing `map.json`,
  `knowledge.json` or `data/looks/atlas.json`. Review the painted and ink
  previews in `target/atlas/`, then include `assets/map/veridia/` in the
  change. The [baker](../game/examples/atlas.rs) currently selects Veridia
  and Suncoast explicitly.

**Player view.** Make a paint-over of the blockout from the same camera.
Keep its prompt and source frame with the references. Include ordinary
walking views. Match a [reference camera](../calibration/outer_isle/reference/README.md)
and the return view. Set the player near the camera so the right terrain
streams. Compare the first frame after arrival and the settled view. For
the existing passage demo, leave `SOLVANE_START` unset, use a throwaway
`SOLVANE_SAVES`, allow 960 frames and check `portal_step` reaches 3,
payment and movement on the far floor. Test the reverse trip separately.

Keep camera, time and weather fixed for comparisons. Record a second walk
without screenshot reads for timings. Inspect `hitch.log` after loading.
A passing capture can still hitch. Separate loading, camera jumps and
ordinary movement before drawing a performance conclusion.

## Handoff for the next region

Copy this into the issue and fill it in. Mark a draft, a blocked route
and a playable destination separately.

- **Scope** — owner, repo, branch, base, paths, shared files and dependencies
- **Promise** — the memorable view, ordinary approach and playable boundary
- **Journey** — arrival, services, first fight, choice, optional detour, return
- **Evidence** — fixture and seed, checks and results, camera settings,
  matched comparisons, frame-time observations and known gaps
- **Release** — commit or PR, one concrete next action and scopes released
