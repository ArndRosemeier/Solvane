# How the peoples of Solvane build

Use this guide with the [peoples of Solvane](../world_bible/02_peoples_classes_and_factions.md)
and [scene review](SCENE_QUALITY.md). Identify the builder from the way a street
takes a load, admits light and meets the land. Cover the signs and imagine the
street in greyscale. A traveller should still be able to give directions.

## From a capital to an ordinary street

| Builders | What carries the city | An ordinary room and its neighbour | The way home after dark |
| --- | --- | --- | --- |
| Human | Follow the local trade. Streets meet at a working yard, market or quay. Valenport reuses monumental ruins. | Pitched bays share a wall. A mill has a hoist, an inn shelters arriving carts, a watch hall looks down the road. | A hanging lantern and a visible threshold. Keep workshop fires warmer than the lanes. |
| Halfling | A low bank folds over the rooms. Paths follow the contour towards river mills and presses. | Round doors, turf backs and clustered chimney pots. A working barn can rise above the bank. | Low, warm windows under the grass. Follow the oven smoke upstream. |
| Elf | Silver trunks and cantilevers carry light across open air. Frame the valley between observatories. | Faceted glass sails spring from pale, fine ribs. The edges lift away from the room and leave light between adjacent crowns. | Cool transmitted light above warm inhabited terraces. A clear line from one bridge to the next. |
| Sylvan | Grow a route around the host tree. Climb by a spiral, turn at a fork and cross under tension. | Heartwood splits around openings and rejoins above. Branches carry living crowns of different ages. Leave the underside in shade. | Small lights in the forks and a warm hollow behind leaves. Preserve a view down through the branches. |
| Dwarf | Remove stone to open a hall. The rock above the void must be visible. Carry the weight down through battered piers. | Recess the room behind broad shoulders, stepped lintels and a low stone cap. Repeat the profile of the gate at the scale of a doorway. | A narrow bronze reflector catches furnace light deep in the recess. The biggest opening leads inside. |
| Umbral | Occupy the space beneath the roots. Two processional ways divide around one tall blade and rejoin at the furthest court. | Slender paired fins, recessed lancets, purple-black slate and an occasional suspended eclipse. Dense façades open onto quiet courts. | Violet growth leads to the Listening Gallery, amber to the Sealed Court. Keep the Needle the brightest continuous rim. |
| Giantkin | Build a windbreak on the rim. Wide, heavy seats of stone carry long roofs tied down with immense curved ribs. | Repeated bone frames bind the two eaves across a deep ridge. Tie the ribs at the crown. Save the largest span for a shared hearth. | A low line of embers under the ridge. Follow the sheltered side towards the fire. |
| Orc | Brace the edge of a defended plateau. A broad bare arena is the centre of activity. | Splayed red stone or iron feet take a low hide roof. Lashings and outward forks follow the line of tension. | Bronze drums and watch fires mark a change of direction. Keep the approach clear for a charge. |
| Goblin | Build the next room on whatever the last shift left standing. Piers, cranes and elevated pipes form a second street. | An uneven service deck carries a copper still, its feed pipe and a lower vent. Trace the flow back to a workshop. | Small coloured gauge lights and bright workbenches under dark machinery. |
| Drakeborn | Stack broad, receding platforms around an open court. Preserve a view of sky above the fire. | A low basalt stair profile rises to an open bronze rim. Glass and channels follow the terraces. Reserve the full ziggurat for civic use. | A continuous lip of reflected fire on the upper step, with darker colonnades below. |

## Where two peoples meet

* At the same scale, elves span a gap with crystal. Sylvans grow around it.
  The two can share woodland colours. Their supports and the view through
  their roofs should tell them apart.
* Khaz-Dûrn and Nyx-Vael share fractured bedrock. A dwarf doorway feels as
  heavy as the mountain. An Umbral street draws the eye up between the fins.
* In the Frozen Crown, a human refuge can borrow the longhouse from its
  neighbours. The Last Fire shares a building tradition with Sulfur Basin.
  In the archipelago, the pilots of Auntie's Acre share materials with
  Verdant Landing but keep a working waterfront of their own.
* Valenport's dwarven and elven quarters share the city's street levels,
  stair rules and trading customs. At a boundary, a doorway belongs to
  the builder of its plot, even when it opens onto another people's square.

## Before extending a tradition

1. Show an ordinary home, a service frontage and a civic span on the ground.
   Compare a narrow attached plot with a free corner. Test the street both
   ways and from the neighbouring district. Save a view at walking height.
2. Draw a section through the load and the usable room. Trace every support
   to ground or parent structure. Test an offset doorway, party walls,
   a sloping approach, a chimney and a temple. Preserve working doors,
   keeper sightlines, roads, companion clearance and return paths.
3. Build from the plot's actual walls, eaves and openings on the settlement
   worker. Batch by material and use the existing town draw and removal
   paths. Reserve complex tracery for close views. Match the silhouette
   after a distance change, an unload and a return.
4. Judge one ordinary, unlabelled street before copying a recipe to new land.
   If a city can only be identified by its central monument, the everyday
   buildings still need work.

These are design targets. A skyline study establishes only part of a street.
Upper walks need proper landings and navigation before they can carry players.

## The Ember Coil at Solkara

Set `"coiled": true` on an open `terrace` settlement with its own pad and
`"farmland": false`. Use a single culture, without a wall, harbour, hold,
local work, cross lanes or extra courts. Leave this off for the ordinary
stepped frontages at Verdant Landing.

* Keep the pilot court and the incoming roads. Set the sanctuary opposite
  the southern arrival. Start the spiral with the temple and trades, then
  wind the homes around them. Leave a full walking lane across every turn.
* Bend the occupied space into a crescent. Use the same sweep on the
  working yard, wings, vaults, arcade and bronze edges. The threshold is
  straight. Use `TownBuilding::bend` before sampling foundations. Use
  `crescent().map` for attached geometry and `inverse` for occupancy.
* A roof is a stack of flared scales with a bronze leading edge. From
  above, every tip points along the spiral. From the street, follow the
  line of shade. Only the sanctuary bears the paired horns and sun.
* Inspect the real site with the ignored Solkara tests. Check road and
  threshold clearance again when changing pad size or household count.

## Reading the first street studies

Compare the same one-storey cottage on an 8 × 6.4 m plot. Use seed 6, a
3.65 m storey and a flat watch roof at Grom-Vash. Start at the door, then
look down from the opposite corner. Keep scale, lighting and framing fixed.

* Compare Morrow Post with the surface entrance at Khaz-Dûrn. The former
  repeats a pointed arch at two heights. The latter carries its lintel on
  wide piers. Check both against the underground halls before adding more
  surface buildings.
* Look down on Verdant Landing from a terrace. At street height the low
  steps can read like a dwarf cornice. Keep the bronze basin visible from
  above and give civic stairs a generous landing.
* Compare the two gables at Auntie's Acre and Millwright's Crossing.
  Family resemblance is intentional. Check that the jib is visible along
  the quay, and that the mill yard reads from the river.
* At Sulfur Basin Outpost, follow the crossed ribs down to the braced
  opening. Check their rhythm over a longer hall as well.
* At Cinderwick follow the copper return from the still to its gauge.
  A two-storey workshop needs an unbroken strip of wall all the way up.
  Allow the tarps to end either side of the pipe. Where there is no route,
  keep the machinery on the roof. Leave a side stair free of tanks.
  At the next workshop, check the sill for spools, pipe offcuts or flasks.
  From the harbour, look for gaps between the kettle loops and ridge
  lanterns. Each crane and furnace reserves its entire roof by plot ID.
  Use `CopperRoof::choose` for both the roof trim and street plumbing.
* At Grom-Vash look back along the street under a hide. Paired uprights
  should spread towards their feet, with a binding above the load. Leave
  clear space around upper windows when hanging clan standards. From
  across the market, look for bronze-bound tusks above the open galleries.
  Use the hall’s horn profile on the watches and leave enough low
  battlements between them to frame the Iron Tusk hall.
* At Verdant Landing compare the battered supports with the vertical
  shoulders of Khaz-Dûrn. Follow the line of green ceramic over a door and
  a window. Narrow walls lose the bronze inlay first. Keep wide civic
  stairs and the deep court for the civic buildings.

See the [three street studies](../calibration/streets/concept/README.md)
and [matched camera review](../calibration/streets/reference/README.md).

## Authoring ordinary plots

Set `street_style` on a planned settlement or on one of its districts in
[map.json](../data/world/veridia/map.json). The [town recipe](../areas/src/world/settlement.rs)
resolves this once. `people` identifies residents, `culture` sets the Engine
planning defaults and `palette` supplies finishes and local preferences.
Changing a palette alone cannot turn a stone hall into a tree crown.

| Street style | Use |
| --- | --- |
| `local` | Keep the local Engine design, including the halfling burrow. |
| `timber`, `quay` | Framed gables and the projecting waterfront light. |
| `crystal`, `arbor` | The two canopy profiles. A canopy supplies its own style. |
| `stone_hall`, `eclipse` | Dwarven shoulders or Umbral lancets for a surface plot. |
| `longhouse` | Paired ridge ribs over a steep shingled gable. |
| `war_tent` | Stone shoes, forked hide lodges, clan standards and tusked watchtowers. |
| `still` | Seamed copper roofs, boiler decks and winding houses above workshop counters and split shades. |
| `terrace` | Stepped stone arcades with glazed trim. |

For a new variant, follow [the plot adapter](../game/src/towns/architecture.rs)
through both planning and worker preparation. The [street supports](../game/src/towns/architecture/frontage.rs)
use the gaps between actual openings. The [roof profiles](../game/src/towns/architecture/roofline.rs)
start at the wall plate. Read `style.people` from the
planned building. Preserve specialist structures such as the mill, hoist
and temple. A camp, ruin or travelling caravan has its own layout system.

## Composing a street

An ordinary street can borrow individual parts from another tradition.
Put a named palette in `town_palettes` in the continent's map. For example,
a quay of travellers who pitch hide over the local timber frame could use
the following palette.

```json
{
  "id": "winter_quay",
  "walls": "timber_on_stone",
  "supports": "war_tent",
  "roof": "hide",
  "entrance": "arcade"
}
```

Set `"street_style": "quay"` and `"palette": "winter_quay"` on the settlement
or district. Road layout, people and music keep their existing sources.
Omit any component to inherit it from the street.
The same palette can serve more than one district.

| Part | Values |
| --- | --- |
| Walls | `rubble`, `ashlar`, `timber`, `plaster`, `timber_on_stone`, `plaster_on_stone` |
| Supports | `timber`, `quay`, `stone_hall`, `eclipse`, `longhouse`, `terrace`, `still`, `war_tent` |
| Roof | `gable`, `ribbed`, `hide`, `fortress`, `stepped`, `fire`, `eclipse`, `copper` |
| Entrance | `wall`, `hide`, `arcade`, `workshop` |

The two `on_stone` variants require a masonry ground storey on multi-storey
homes. Plain timber and plaster keep the local chance of a stone base.
Supports follow the wall openings. A specialist entrance supplies its own
posts across the ground-floor front.

A copper still needs a workshop to receive its pipe. The map loader
checks that the pair resolves together, including inherited choices.
Cranes and furnaces reserve their roofs first. The remaining copper plots
choose a boiler, a winding house, a roof lantern or bare seams by size
and seed. The [boiler outlet](../game/src/towns/architecture/roofline/copper.rs)
locates both the machine and the pipe down to the shop. Up to five
spaced stacks per town feed the existing steam emitters.

The `still` supports can project one [window bay](../game/src/towns/architecture/frontage/oriel.rs)
around one or two upper windows. The Engine keeps the original openings,
panes and room. Try the front wall first and then an exposed end. Reserve
the pipe crossing first in [overhangs.rs](../game/src/towns/architecture/overhangs.rs).
Check the full cap against neighbouring plots and earlier projections in
the town's horizontal plane. The copper riser occupies a strip of the front
wall on every storey. Choose a peaked copper cap or a raised vent from
the plot seed. In paired bays the solid strip between panes can carry
louvres or a pressure gauge. A one-storey workshop can use the same
folded cap as a hood above its shopfront.

The [service deck](../game/src/towns/architecture/works.rs) also carries
the pipe main across a `still` street. A crossing needs overlapping
walls on a planned street span. Its walking boards are scenery above the
player route. Keep the public lane underneath clear.

The `local`, `crystal` and `arbor` streets have their own construction
systems and accept colour palettes without these structural overrides.
The plot filter preserves specialist buildings and burrows.

* The [presets and validation](../areas/src/world/settlement.rs) resolve
  once per settlement or quarter. Add a new combination here or in a
  palette. No town ID belongs in a construction rule.
* For a new roof component, choose its weather roof in
  [structure.rs](../game/src/towns/architecture/structure.rs) before Engine
  computes the room and chimney. Fit the outer structure to those same
  dimensions in [roofline.rs](../game/src/towns/architecture/roofline.rs).
  Keep variant selection stable between planning and worker preparation.
* A new entrance uses the actual wall plane and opening gaps in
  [frontage.rs](../game/src/towns/architecture/frontage.rs). Use `supports`
  to seat a post against a free corner or between openings. Check the
  shared-wall case, shifted doors and both sides of the street.
* Reuse the material batches, including the two-sided hide panels. The
  town worker splits them into cells for streaming. Run the architecture
  tests and rebake the atlas when the underlying roof or ridge changes.

In Grom-Vash the `fortress` recipe keeps a stone watch above a suitably
wide hall or watch plot. Other roofs use the [hide frame](../game/src/towns/architecture/roofline/hide.rs).
The high fork, tusk sockets and fan braces draw from the building seed.
Each roof follows the pitch of a sealed timber deck. The front ridge
lifts higher than the rear, leaving room for the flue. The same `hide`
roof can cover a whole street without any watches.

## Public courts and short streets

Set `street_courts` on a settlement in `data/world/veridia/map.json`.
The default is zero. A value of four allows up to four three-house courts
and four pairs of street-facing homes. A court gets first choice of space.
A narrow gap can hold a pair. The planner leaves an unsuitable site empty.

| Street style | Public use | From the road |
| --- | --- | --- |
| `war_tent` | Water, firewood and a chopping block for the watch | Red and black pennants between the wings |
| `still` | A stall and workbench for the copper workers | Boarded pipe crossings on aligned walls, bunting and lanterns in narrow passages |
| `terrace` | A quiet place for offerings between gardens | A stepped lintel in turquoise and gold |

The [planner](../game/src/towns/courts.rs) adds homes to the original
plan before ground paint, collision, town life and rendering consume it.
Keep the original indices stable. Frontages follow the roads, lanes and
perimeter track. The planner protects working fixtures and cuts occupied
ground out of the remaining yard polygons so fences respect the new lanes.
Only single-style settlements with a supported court design use this pass.

The [lot layouts](../game/src/towns/courts/layout.rs) use metres along the
kerb and away from it. Grom-Vash starts with a long hall opposite a
street-facing cottage. Cinderwick leads with a workshop yard and a lane
between two rear houses. Verdant Landing starts with two offset wings and
a house behind the gardens. A town cycles through the three layouts before
repeating one. Reflect the entire group, including its door directions.
Keep the first two houses ordered from left to right as seen from the road.
They support the span, which marks the back passage in a workshop yard.

Short rows pair a broad two-storey home with a smaller, recessed one.
Leave room between them for a pedestrian route. When adding a layout,
check both reflections, the crosswalk to each entrance and the space
beside every fixture. The test `courts_preserve_streets_and_open_doors`
compares each plan to the original on the same terrain and samples these
approaches. Inspect the steps on the downhill side at the harbour and
follow the old quay road.

## Connecting neighbourhoods

Set `cross_lanes` on a single-style settlement in the map to cap the
number of new through streets. Zero leaves the street network alone.
The [lane planner](../game/src/towns/courts/links.rs) works after the
original roads, homes, trades and street courts have their places.
Both ends of each lane must meet an original street or the perimeter
track. A lane has to support at least two homes. The value in the map
is an upper bound because a slope, stream or protected yard may leave
no room for a crossing.

Keep the centre and both sides of the route clear. The planner tests
the ground at intervals of at most 1.5 metres. It sets back woodpiles
and troughs in Grom-Vash, workbenches and barrels in Cinderwick, and
offerings and planting beds in Verdant Landing. The first pair of facing
homes supports the local hanging decoration. A lane lined on only one
side stays open overhead.

After a change, check the routes with `courts_preserve_streets_and_open_doors`.
It compares the same settlement with and without the crossings and
tests the walks against buildings, fixtures and generated fences.
Rebake the atlas so both map scales show the resulting blocks.

## Beyond the capitals

A settlement can share a culture and a street profile with its neighbours
and still have a recognisable trade. Set `local_work` on a planned place
in [map.json](../data/world/veridia/map.json). The choice is independent
of town size, region, music and the makeup of its population. Leaving it
out preserves the existing design.

| Local work | Where to look | What to look for |
|---|---|---|
| `forestry` | Oakhaven | Forest greens, steep hoods and branching antlers above the taproom |
| `hop_farm` | Brambleford outskirts | Green drying racks on the farm plots beyond the burrows |
| `coaching` | Millwright’s Crossing | A spoked wheel under a blue gable |
| `market` | Wayfarer’s Rest | Striped merchant cloth, scalloped hems and hanging lamps |
| `orchard` | Cider-Press Commons | Apple trellises following round doors, slatted covers at the shops |
| `vigil` | Ashbury | Darkened timbers, mourning cloth and caged fire |
| `hot_springs` | Sulfur Basin Outpost | Slats and paired copper vents, with steam on working buildings |
| `hearth` | The Last Fire | Red windbreaks under projecting peaks, amber lights on the ends |
| `ferry` | Morrow Post | Violet lamps and dark cloth at street level above Nyx-Vael |
| `rain_garden` | Verdant Landing | Upturned green shades with planted rims over the basalt arcades |
| `shipwrights` | Auntie’s Acre | Rigged spars and salvaged sailcloth |

The [worker](../game/src/towns/architecture/livelihood.rs) reads the
actual ground floor. Its lintel height changes with the storey. Project
from the door along the wall normal, keep the full swing clear and reserve
the projection in `Overhangs` after the public crossings. A burrow uses
the cut face of the mound. Leave party walls, temple drums, hoists,
special plots and visiting quarters to their own builders. The existing
town batches own the materials, plants and vent emitters. For a new
combination, run `local_work_reaches_each_street_and_clears_the_walk`
with ignored tests enabled and inspect both the inn and a small home.

### Choose the owner of the site

* A permanent, unstaffed station can use `outpost` on a clear map pad.
  Scholars’ Cliff Camp uses `survey` around a brass armillary. Watch-Camp
  Ember uses `fire_watch` with a raised signal fire and a tower. Keep a
  20 m pad or larger and test every intersecting road. Both flow through
  [world_plans](../game/src/camps.rs) in the game and continent calibration.
  The station adds no combatants or other gameplay services.
* For a camp with inhabitants, keep the encounter plan in charge. Nomad
  Caravan Oasis carries paired tusks on the yurts. Hanging-Tree Crossroads
  has a sun wheel on the watchtower. Give a bivouac a `site.mark` in its
  camp recipe, for example `{"chimes": [78, 188, 154]}`. Goblin scrappers
  hang scrap chimes, gnolls display trophies, raiders fly streamers and
  the militia sets a signalling vane. Concealed cliff hideouts stay low. Vane’s Crossing
  remains a flooded ruin with its drowned inhabitants.
* For a fixed scene use [pockets.json](../data/world/veridia/pockets.json).
  Check the Bandit’s Chine, Red-Briar Fort, Blood-Fang Outcamp, Oasis
  Outskirts, Three-Arches Toll and Iron Quarantine Wall. Set `solid` on
  barriers. Rendering and navigation consume the same seeded placement
  sequence, including the draws for tilt and scatter. Append extra props
  after existing scatters to keep earlier placements stable.
* Existing bespoke sites keep their builders, including the canopy seats,
  the great holds, the harbour capitals, Beacon Hill, the timber yards and
  the outlying Cinderwick works. Animal dens, wrecks, shrines, abandoned
  fires and drowned landings do not receive inhabited street furniture.
