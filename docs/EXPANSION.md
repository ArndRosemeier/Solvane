# Building beyond Veridia

Start with [Building a playable continent](CONTINENT_CREATION.md) for the
build order, lessons from the Outer Isle and checks before opening a route.

## What an author can use today

All surface regions in the bestiary share the streamed Veridia grid.
Cinderwick and Solkara retain their starting markets. Existing characters
keep their positions and visited map cells. Ships remain scenery.

### Getting there and home

| Departure | Keeper beside the Way-Spire | Public destinations |
| --- | --- | --- |
| South of Valenport | Darra Coil | Cinderwick, Kraghold, Sylvaris, Verdant Rim |
| West of Cinderwick | Ell Quayside | Valenport, Solkara, Kraghold |
| West of Solkara | Tessar the Far-Sighted | Cinderwick, Verdant Rim, Sylvaris |
| West of Kraghold | Siv Horn | Valenport (free), Cinderwick |
| South of Sylvaris | Oris Reed | Valenport (free), Solkara |
| West of Verdant Landing | Tal Glass | Valenport (free), Solkara |

### Three journeys from the new landings

* **Frozen Crown** — Walk east to Kraghold and ask Tor Skell about a
  **bowl**. The Supper Road skirts the inner fjord to Sulfur Basin. At the
  head of the fjord, the Rune-Road leads up to the Last Fire. Its western
  fork climbs to the Last Table.
* **Emerald Reach** — Walk north to Sylvaris market. The harbour street
  runs west to Moon-Tide Harbor and its piers. Public crossings use the
  Way-Spire south of town. Ask Eilin Silver about the wooden **fish**.
  Follow Silver-Bark Road to the Watch-Tree, descend to Morrow Post
  and return west along Wooden Fish Road. The Golden Spiral
  and Ironspine pass are longer loops through Vael-Root and Khaz-Dûrn.
* **Ashen Archipelago** — Walk east to Verdant Landing and ask Kett Shard
  about a **shard**. Follow Glass Road around the caldera, then turn north
  at the Third Fire. Return from Auntie’s Acre along Pilots’ Way.

These are exploration routes with vendors and a first local story.
The region files define level anchors for the map. Wild encounter plans,
starter services and the underground descent still need their own passes.
Keep the arrival paths clear as those populations come online. Run
`python3 tools/fast_tests.py --isle` for the landing and road checks.

### Crossing the Concord Span

You can also cross for free. From Cinderwick take Concord Rise east and turn
south onto the 680 m span. The road goes straight across. At the bronze ring,
the lamp opposite marks an optional descent into the pier. Take the five
flights down to the sea window and use the dial. Return the same way.
The Ember Stair and Bath Walk both lead from Solkara Landing to the market.
Follow the same road north for the crossing back to Cinderwick.

### A witness in Solkara

Ask Irrai at the market about the **loser**. Rath Three-Knots waits by the
smithy. The first job stays in town and pays enough to start travelling.
The low sight is a separate investigation. If a friend already turned it,
visit the dial yourself to read it. Looking down from the bridge earns no credit.

Ask Rath about his **frame**. Find a glasswing beyond the western spire and
take the sight to the Sun-Terrace. Irrai offers a choice of who should keep
the testimony. Both paths leave the east road open. The Salt Loom and the
Blind Mint are the two starter hollows. Follow the Rim Causeway to Watch-Camp
Ember, then turn south at the camp for the Ash Gate and the Sunken Lens.
Saar the Lamplighter guards the mirror vault.

Keep towns functional. Give each resident a service, conversation, guard post
or companion role. Players can count on finding them. Use working machinery,
weather, surf and lighting to give a port movement. No simulated population,
background economy or NPC daily schedules are needed.

### Playing beyond the Brass Quays

Ask Rissa Brass at the Cinderwick market about the **ledger**. Boro Rivet
by the smithy has work **inland**. Both leads remain available to returning
characters. Their jobs take in Boiler Sink and the Lost Assay, the smugglers
at Contraband Cove, the pipes at Penny Springs and the night shift at Last
Shift Works. Follow the road east to Slag Tooth for a separate hunt.

Shift Path leads beneath the aqueduct to the Drowned Dynamo (levels 10–15).
Follow the gallery to the trip lever. A solo player can operate it, and
its state is shared by the party. The vent and submerged paybox are optional.
Take the story of Old Overtime back to the market. Filing for back pay
and putting the crew's names in the galley are mutually exclusive endings.

### Building another such route

- Put the destination and road in the map. Give intersecting roads an
  identical vertex so the grade is shared. Check the actual ground at
  one-metre intervals, including the last stretch over the dungeon cut.
- Place groups around a landmark with `at_places[].offset_m` (east, south).
  The offset is measured from the pin. Leave the pin, approach and main
  sightline free. Keep a single opponent within reach by day and night
  for each required hunt. The planner reserves authored groups before
  it fills the starter rings.
- Prepare the scenery in `Art::outpost` so distant groups of solids have
  separate navigation grids. Keep the whole site inside the town's streaming
  radius. Place the player near each camera for the visual check because
  the player's position controls terrain residency.
- With approval, `python tools/fast_tests.py --isle` runs the focused
  real-map checks. See the [camera references](../calibration/outer_isle/reference/)
  and [visual quality guide](SCENE_QUALITY.md) for the comparison.

### Land

Give the patch an explicit `continent`. Its lower-case spelling selects
`data/world/<id>/map.json`. Use a single folder name made of ASCII letters,
digits, underscores or hyphens. The map id must agree with it. Preserve the
patch spelling for saves. Build live terrain through `land::game_continent`.

A draft can omit any of `dungeons/`, `hollows.json` and `delves.json` under
its own world directory. An invalid book, a duplicate dungeon id or a reference
to an absent place must fail. Veridia still requires its original books and
uses `data/dungeons/` for authored caves.

A map can include disconnected land. Keep its original coast, append closed
land outlines under `islands` and grow the bounds without moving the origin.
Use `WorldMap::landmass` for connectivity and `WorldMap::shorelines` for
terrain. Group roads on each landmass. Every inhabited island needs a working
public route to and from the mainland, possibly through other islands.
`Host::validate_passages` checks the network before play. The manual CI
selection `isle` checks the actual markets, bridge, starters and hollows.
Rebake the atlas after a map edit with
`cargo run --release -p solvane_game --example atlas`. The manual CI selection
`atlas` can do the same work in the cloud. It checks the tracked atlas first,
then publishes the regenerated `world-atlas` tiles for two days. Compare the
result, commit the tiles under `assets/map/veridia/` and rerun the tests.

### Green ledges

Use `ground.slope_cover` for moss under low shrubs. The material in `mat`
should name an existing set at the same tile pitch. `spread_m` sets the size
of broad patches and `share` their prevalence. `Continent::slope_cover` feeds
terrain paint and `Continent::brush_at` on the same coordinates. Keep the
near scatter ranges intact. Vertical faces and the waterline stay bare.
The island suite checks the palette with both cave layers included.

### Streets

In `map.json`, add a reusable palette to `town_palettes`. For example

```json
[{"id":"quay","paints":[[25,80,95],[149,75,44]],"arcades":0.5,"pointed":true}]
```

Set `"culture":"coastal","palette":"quay"` on a settlement or one of its
districts. The culture still determines the people and music. Palettes can
override RGB lists for stones, paints, timbers and washes, probabilities from
0 to 1 for arcades, balconies and spires, and the pointed, ashlar and copper_roofs flags.
Set `"wall_stairs": true` in a palette where tall door steps should run along the
house fronts to a landing at the door, not straight out into the lane (Valenport's
`harbour_wards`): a flight of five steps or more turns, shorter ones stay as they are.
Set "farmland" to false on a settlement to keep crop fields and farm tracks
out of its surroundings. The default keeps the farms.
Town planning and map validation both resolve these through `WorldMap::town_recipe`.

### Public gates

An illustrative entry for the `people` array of the map's `quests.json` follows.
Replace both fictional place ids with real places on that map.

```json
{
  "id":"quay_wizard", "name":"Ell", "people":"human", "body":"f",
  "town":"example_quay", "post":"station:example_home_spire", "hail":"Where to?",
  "serves":"way_keeper",
  "passages":{"yaw_deg":90,"fares":[{"to":"example_way_spire","copper":12}]}
}
```

Give every public keeper a neutral station outside the watch. The `town`
selects the stream owner. The `station:` post names an actual local node.
Use `Person::station` and `station_spot` to resolve the post. Omit the
faction so even an enemy of the local watch can buy a return trip. Verify
the guard clearance along the walk from the exit to the desk in both directions.

Use `way_keeper` for Way-Spires or `circle_keeper` for Star-Circles. Reserve
a level, clear approach in the authored direction (0 faces +Z, 90 faces +X).
Walk the route in both directions before shipping a stop. A keeper needs at
least one destination and cannot double as a trader. Each destination
appears once. Paid fares have positive copper. Only an explicit
`"sponsored": true` with zero copper opens a free gate.
Only physical nodes in the corresponding network are eligible. Broken nodes
stay visible with a refusal. GM destinations are excluded.

The desk shows a fare adjusted by the normal trade rules. Selecting it asks
the host to open a gate. The host checks the keeper, reach, status, route,
occupancy and current price again before taking copper. The fare buys **one
public opening**, currently 30 seconds in `data/services.json`. Anyone there
can walk through during that time. The buyer needs no prior attunement and
the purchase itself grants none. Personal spells still require touching the
node. A player's choice of destination never supplies a transform.

## Draft work for later

These are unassigned drafts for discussion. The numbers below are local to
this document. They do not reserve work or authorize a Veridia retrofit.

### Shared work

1. **Register a second playable map.** Start with a tiny fixture with its own
   patch, weather, encounters, region, spawn, bind and save. Select it from
   character data and restore the correct map after relaunch or guest rejoin.
   Reject unknown ids and test two maps with an identically named node.
2. **Cross continents through a keeper.** After 1, qualify endpoints by map.
   Prepare the receiving map before committing payment. Test a failed load,
   an expiring opening, a late arrival, followers, split parties, disconnect
   and reconnect. A traveller must always have safe ground and a way home.
   Decide how the host handles players on different maps before enabling sales.
3. **Prove the seven street silhouettes.** Make reference views before geometry.
   Compare street-level views of each home, including ordinary side streets.
   Walk doors, steps, markets and keeper approaches with the shortest and
   tallest supported bodies. Check that the town is identifiable without a label.

### Continent drafts

4. **Emerald Reach.** Build the canopy walk and the descent to Nyx-Vael.
   Confirm NPC reach, maps and respawn select the right floor at every overlap.
5. **Ashen Archipelago.** Give the reef pilots a stake in the glass trade.
   Preserve the free return and the right to travel without taking a side.
6. **Frozen Crown.** Give the ascent from the fjord lit shelters and a
   visible approach to the steam vents. Follow the lights back to supper.

### First hours

Each draft needs a safe first fight and respawn, an affordable supply stop,
trainers and a recruitable companion. Give players two distinct starter hollows,
a route toward a shared delve and an optional hunting path through levels 1–15.
Test solo and with a small party. No objective should depend on strangers being
online. Each hook below should teach a useful action and allow a player to leave.

7. **Sylvaris.** Deliver a letter to a forbidden address. Let a player learn
   whose directions to trust by comparing two routes through the canopy.
8. **Vael-Root.** Help a vine bridge grow. Show the destination across the
   gap first and keep a walking route available while the bridge grows.
9. **Khaz-Dûrn.** Trace a missing nursery through a shift change. Use foundry
   sounds and a familiar object to lead the way back through a different hall.
10. **Nyx-Vael.** Follow bruised mushrooms below the city. Teach players to
    read a disturbed trail before asking them to find it under pressure.
11. **Cinderwick.** The Good Aunt's crew and their missing pay lead from
    the market to the Drowned Dynamo. See the playable route above.
12. **Solkara.** Follow the pilot’s unresolved third light beyond Watch-Camp
    Ember. The witness, glasswing, practice court and dial are playable.
13. **Kraghold.** Relight the fjord lamps. Make each new light reveal the next
    shelter and let the last one guide the player home for supper.
