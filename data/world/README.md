# The world's macro maps

One file per continent, `data/world/<continent>/map.json`, says where things are: the coast, the
regions, ridges, rivers, lakes, roads with every bridge, and the places (towns, villages, dungeons,
Way-Spires, Star-Circles, landmarks, hand areas, camps). The `areas` crate reads it
(`solvane_areas::world::WorldMap`); biome recipes, POI recipes and hand areas (`data/areas/`) fill
the land in. How the world is built, step by step: the world plan (W0 to W7, project Claude Doc
"Building Veridia").

**Frame:** metres in Engine's frame, x east, z south (north is -z), y up. The origin is the centre
of the Suncoast patch, so `data/areas/maps/suncoast_patch.json` keeps its own coordinates.

| Part | Holds |
| --- | --- |
| `coast`, `islands` | The coastline as rings, land inside. |
| `regions` | One per bestiary zone (same id and levels): outline (sea included), biome, base height and relief, cliffs, map colour, whether it is in the alpha. |
| `land` | How heights blend across region borders and fall to the sea. |
| `ridges` | Lines of high ground: height and half width. |
| `rivers` | Source to mouth: width, depth, valley width. |
| `lakes` | Outline, surface level, depth, island, the rivers that feed and drain it. |
| `roads` | Line, class (causeway, road, track), width, surface, and every river crossing (bridge or ford). |
| `maps` | Authored maps inside the continent (the Suncoast patch). |
| `places` | Id, name, kind, region, where, footprint radius, ground rule (pad, raise, cut, keep, offshore), and for settlements size, culture and optionally `wall` (`kind` palisade or stone, `height_m`, `towers_every_m`), `districts` (quarters of other peoples: `culture`, `bearing_deg` from the centre, 0 north, 90 east, `spread_deg` half the wedge, `from` as a share of the footprint) and `harbour` (`at` a shore point, `out` the unit way out to sea). Engine's town planner reads these: footprint = town radius, size capital 4, town 3, village 2, hamlet 1, waystation 0. |

**Rules** (`areas/tests/world.rs`, on every push): the frame is x east, z south; ids are unique;
every region is a bestiary zone with its levels; every place stands on land in its own region
(unless offshore) and no two footprints overlap; lakes lie on land; rivers rise on land and end
at the sea, a lake or another river; every road crossing a river does so on a listed bridge or
ford; every settlement is on a road and all of them are on one network; every alpha region has a
settlement; walls are palisade or stone; a harbour lies on the shore inside its footprint and faces the sea; the Suncoast patch is Suncoast land.

**The land** (world plan W1, `solvane_areas::continent::Continent`): the map baked at load (8 m
rasters, about half a second) into heights, water and region weights, in layers applied in a fixed
order: region shape (base and relief blended over `blend_m`, plus ridges, easing into the Suncoast
patch's own land within 400 m of it), the coast, river valleys, lakes (bed and lip), pads under
settlements, roads (graded to 8% causeway, 12% road, 18% track, level across, an earthen causeway
where a road runs over a lake), and river channels (shallow at a ford, a stone bridge where the map
says bridge). Inside the patch the land is the patch's own, unchanged. A lake's `level_m` is what its
land allows (a little under the lowest ground round it); when you move land or lakes, run
`cargo run --release -p solvane_areas --example continent` and copy the levels it prints. Each
region's `look` (green, dry, wild, trees, tree, rocks) is a placeholder until it has its biome recipe
(W2). Rules (`areas/tests/continent.rs`, baked at 32 m): lakes sit in their land and hold their
water, rivers only run downhill and hold water, roads keep their grades and stay dry, bridges are
over their rivers, the patch is set in unchanged without a step, region and paint weights add up,
places are dry, and one can walk the roads from Valenport to Grom-Vash. The same example writes a
shaded picture, `target/continent/veridia.ppm`; `calibration/continent` flies it in Engine.

**Where characters are put down** (two more files beside the map, read by
`solvane_areas::destinations`; the game works a spot out in `game/src/gate.rs`):

- `starts.json` gives every people in `races.json` a regional `Spot` in a built town. Set
  `default_from` to a people’s ID to use that spot for every new character. Veridia uses the
  goblin market in Cinderwick. Regional destinations remain available to route tests.
- `destinations.json`: the GM gate's list, the places that are **ready to test**, under headings.
  **Add a line when something new can be looked at on main** (a town, an open house, a dungeon room,
  a camp, a herd, a landmark) and take it out when it is gone. The game adds some by itself
  (`gate.rs` `with_found`): every built dungeon's `entrances` and its boss rooms, every hollow,
  delve and pocket, and every map place no line names yet; a line here wins over a found one of
  the same id (or, for a room, the same camp). A line is `id`, `name`, `group` and
  `where`, a `Spot`:

| `where` | Stands |
| --- | --- |
| `{"place": "<town>", "spot": "market"}` | Where a road comes into the town's market, looking at it. Other spots: `gate` (on a road outside the wall, looking back at the gate), `inn`, `temple`, `smithy`, `bakery`, `hall` (7 m before that open house's door, facing it). |
| `{"place": "<place id>", "back_m": 40}` | 40 m before any other place of the map, looking at it. |
| `{"camp": "<camp id>", "back_m": 30}` | Before a mob camp of `encounters.json` (with no `yaw_deg`: from the first side with a floor). |
| `{"wildlife": "<kind>", "place": "<place id>"}` | Before the nearest group of that kind of `wildlife.json` within 1.5 km of the place (or of `at`). |
| `{"at": [x, z], "y": 12.5}` | A bare point; `y` only under the land (a cave floor). |

  `yaw_deg` is the way one faces on arrival (0 south, 90 east, 180 north, 270 west; north when left
  out), and so the side one comes from: yaw 90 stands west of the thing. Tests: `areas/tests/destinations.rs`
  (on every push: the map knows every place, ids once, headings known) and `game/src/gate.rs` (camps
  and kinds exist, starts are built towns; slow, by hand: every destination resolves to open ground).
  A destination the running game cannot work out shows in the Gate's list as not ready, with the reason.

**Seeing it:** `python tools/world_map.py veridia target/world_map/veridia.html` draws the map with
layers to switch (regions, coast, ridges, lakes, rivers, roads and bridges, footprints, places,
grid, level bands, names); hover anything for its data.

**Where it came from:** layout sketch v2 (reviewed by Arnd, 2026-12-07, with the GPT Image 2.6
atlas he picked and ten region maps painted over this layout); the sketch tools and pictures are in
the project files, `world/veridia/maps/`. Edit this file from now on, not the sketch. Lake names
and some place names are proposals.
