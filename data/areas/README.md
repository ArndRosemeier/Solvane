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
