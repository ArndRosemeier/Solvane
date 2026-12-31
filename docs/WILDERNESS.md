# Tuning wilderness encounters

The brass switch beneath the orrery sets the local host’s wilderness density. Click a word, drag the moonstone carriage, or use minus and plus. The next world entry reads `population` from `options.json`. Guests see their host’s population.

- **Normal** keeps every home in the existing survey. New profiles and old settings from 7 to 10 start here.
- **Low** keeps a deterministic third of those homes. Old settings from 1 to 6 start here.
- **High** keeps Normal intact and targets half as many additional roaming monster slots, in separate groups. The planner shares that budget across three by three streaming cells. A crowded neighbourhood may have too little suitable ground to spend it all.

These are long-run targets. Packs stay together and the number visible at any instant depends on habitat, activity hours, deaths and player locations. Retained camps keep their identities, levels, sizes and patrols.

## Where to tune

- In `data/world/veridia/regions/<region>.json`, `life[].per_km2` contributes to local abundance and to the relative frequency of that recipe. The clump field makes richer and quieter stretches. Every region with a life table participates, in the alpha or not, and every region must have one: `every_region_lives_at_every_level_of_its_band` (areas/tests/world.rs) fails when a region has no pack that takes open meadow or no creature fits one of its levels. Open land offers only `meadow`, `wood_edge` and `wood` (plus `marsh_bank` in a bog) unless the region also has habitat `pockets`, so a table needs recipes whose homes include those. Steep country can set `pack_slope` (at most 0.45, the walking grade) so packs take its slopes; each habitat's own `slope` range still decides who lives there. Groups of two enemy sides keep 300 m between their homes, and the places that change hands count for every side that may hold them; where something else keeps the sides apart (at the Aurora Peaks the weather), `faction_gap_m` makes it less, or neither side finds room. Where two regions meet, the smaller gap counts.
- In `data/areas/habitats/<recipe>.json`, `homes` weights eligible species at an actual feature. Use `cave` for natural passages, `tunnel` for worked passages and `marsh_bank` for dry ground beside bog water. A species still needs a local recipe and a compatible level. Passage residents stay under cover and have no patrol or veteran circuit.
- Packs may live on the Suncoast patch, 60 m clear of its landmark, aqueduct pieces and POIs. Camps with a site still keep off it and 120 m round it: their pads would not take on its authored ground.
- The fixed plan owns starter rings, authored encounters, road patrols, rare hosts and terrain-changing camps. The roaming planner protects the outermost hunting band and checks patrol segments. It reserves extra space for formations, perches and roaming veterans.
- One seeded claim per eligible habitat pocket competes with sheltered homes and open ground. The planner gives priority to sheltered homes, then pockets. Same-recipe territory radii scale by the square root of the full density. The 40 m group minimum and 300 m hostile faction gap remain in force across cell boundaries. Lower settings thin the resolved plan.
- The host plans nearby cells on demand. A worker prepares new batches during live play. Only the host registers camps, checks arrivals and recycles sleeping slots. Streamed packs wake at 140 m and can sleep past 190 m when at rest. Existing fixed and dungeon activation distances are unchanged.

## Measure a change

Run the slow census from the repo root. It uses the same land preparation, exclusions and cell planner as entering solo play. Omit the environment variable for totals only.

```sh
SOLVANE_POPULATION_REPORT=/tmp/homes.csv cargo test -p solvane_game --bin solvane wilderness_census -- --ignored --nocapture
```

The CSV lists each home’s first setting. Include only Low for a quiet world, Low and Normal for the default, or all rows for High. Sum `mobs` by region, home or recipe. The noon and midnight flags are the activity schedule. Coordinates are world X and Z in metres. Starter groups are checked separately against the configured counts, levels and maximum sizes. The survey runs outside normal play and never writes a save.
