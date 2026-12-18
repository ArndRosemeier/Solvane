# Areas as data

How Solvane's land is built (agreed with Arnd, 2026-12-06): the **map** is authored, the **bulk** is
generated from biome recipes, small places come from **POI recipes** (never the same twice), and a
few **hand spots** per region are composed piece by piece. Hand touches are data on top of the
generator, so regenerating never loses them. The `areas` crate reads these files; the
`calibration/patch` scene draws them in Engine.

| Folder | Holds |
| --- | --- |
| `parts.json` | The piece vocabulary every recipe and hand spot builds from: shape, size, material. |
| `biomes/` | A biome recipe: the terrain's shape, the ground cover, and what is scattered where. |
| `pois/` | A POI recipe: where it may stand and the parts it is made of, with the ranges it varies in. |
| `maps/` | An authored map: bounds, seed, roads, landmarks, hand spots, which POI recipes fill it and the sight rule. |

Rules every map is held to (tests in `areas/tests/`):

- **A POI always in sight:** from at least 97% of the walkable ground a POI or a hand spot is
  within `sight_m`. The planner fills the gaps after the recipes have placed their POIs.
- **A landmark always in sight:** every map has at least one landmark that stands above the
  land around it.
- **No two POIs alike:** two POIs of one recipe never expand to the same parts.
- **Clear ways:** no POI or scatter on a road or inside a hand spot.
- **Fields have edges:** every field edge is a dry-stone wall or a hedgerow (`ground.bounds` in the
  biome), with a gateway now and then; the roads have walls in runs. Fields grow ripe grain.
- **Fields where someone lives to work them:** a map names its `homes` (farming settlements of
  the continent's map) and the biome's `ground.fields.home_m` says how far their fields reach,
  the same numbers as the continent's recipe (`farmland.home_m`). Out of every home's reach no
  field grows, a `fields_at` hand touch included, and more of the downs goes wild.
- **Painted, never flat:** where the biome has `ground.paint`, every point of ground is a mix of
  its texture sets (turf, verge, worn soil, field, road, bank) that adds up to the whole; the
  road is painted flags whose edge wanders into the verge, not a ribbon laid on top.
- **Wild where nobody grazes:** road verges, the strips between fields, steeper banks and
  patches of the open downs are left wild (`Area::wild`): long grass, seed heads and
  wildflowers in Engine's grass. Nothing wild grows on the road itself.

Hand spots shape the land too: an aqueduct's `valley` lowers the ground under it, deepest in the
middle, so its piers grow towards the valley floor and a lower row of arches ties the tall ones.

Before a map is laid out, draw concept views of it from its description alone and write down
what they teach about composition (`AGENTS.md`, step 0). The Suncoast patch's are in
`calibration/patch/concept/`.

