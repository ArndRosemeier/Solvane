# Tuning wilderness encounters

The small moon beneath the orrery sets the local host’s wilderness density. Drag it, click a stop, or use minus and plus. The next world entry reads `population` from `options.json`. Existing profiles default to 10. Guests see their host’s population.

The multiplier refers to the previous **streamed mob slots**, across all hours. Each slot is one member of a group. The number visible at any instant depends on local habitats, active hours, deaths, and player locations. The dial selects a nested sample of stable homes. Turning it down never changes a retained pack’s identity, level, patrol or size. The first upgrade to this planner replaces old numbered cell IDs, so old roaming kill timers do not apply to new homes.

## Where to tune

- In `data/world/veridia/regions/<region>.json`, `life[].per_km2` contributes to local abundance and to the relative frequency of that recipe. The clump field makes richer and quieter stretches. Only active regions with life data participate.
- In `data/areas/habitats.json`, `homes` weights eligible species at an actual feature. Use `cave` for natural passages, `tunnel` for worked passages and `marsh_bank` for dry ground beside bog water. A species still needs a local recipe and a compatible level. Passage residents stay under cover and have no patrol or veteran circuit.
- The fixed plan owns starter rings, authored encounters, road patrols, rare hosts and terrain-changing camps. The roaming planner protects the outermost hunting band and checks patrol segments. It reserves extra space for formations, perches and roaming veterans.
- One seeded claim per eligible habitat pocket competes with sheltered homes and open ground. The planner gives priority to sheltered homes, then pockets. Same-recipe territory radii scale by the square root of the full density. The 40 m group minimum and 300 m hostile faction gap remain in force across cell boundaries. Lower settings thin the resolved plan.
- The host plans nearby cells on demand. A worker prepares new batches during live play. Only the host registers camps, checks arrivals and recycles sleeping slots. Streamed packs wake at 140 m and can sleep past 190 m when at rest. Existing fixed and dungeon activation distances are unchanged.

## Measure a change

Run the slow census from the repo root. It uses the same land preparation, exclusions and cell planner as entering solo play. Omit the environment variable for totals only.

```sh
SOLVANE_POPULATION_REPORT=/tmp/homes.csv cargo test -p solvane_game --bin solvane wilderness_census -- --ignored --nocapture
```

Filter the CSV to `first_setting <= N` to preview a dial setting, then sum `mobs` by region, home or recipe. The noon and midnight flags are the activity schedule. Coordinates are world X and Z in metres. Starter groups are checked separately against the configured counts, levels and maximum sizes. The survey runs outside normal play and never writes a save.
