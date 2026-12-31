# Pits, snares and ambushes in the open

How a region gets them. Why there are few, and what they owe the player: [the principles](PRINCIPLES.md).

**State (first slice):** the planner lays them out and checks them, and the two who lie in wait are a real camp beside the
road. Pits and snares are known to the game but do nothing yet; those who wait stand in plain sight. Write your region's lines
now: they need no change later.

## In the region's file

`data/world/veridia/regions/<id>.json`:

```json
"traps": [
  { "kind": "pit", "owner": "cliff_bandit_lurkers", "per_km2": 0.4 }
],
"ambushes": [
  { "stage": "felled_tree", "recipe": "cliff_bandit_ambush", "per_km2": 0.3,
    "at": [{ "place": "contraband_cove", "offset_m": [210, -100] }] }
]
```

- `kind`: `pit` or `snare`. `owner` is the camp recipe of its people, one that stays at home (no `patrol`). Camps of theirs that
  stand in the region anyway get the traps first, one each. If there are too few, new camps come, each with its trap.
- `stage`: what lies by the road: `felled_tree`, `dead_horse`, `chest`, `broken_cart`. `recipe`: who waits, one or two and never more.
- `per_km2` is per km² of the region's land. All lines of a region together stay at 2 or below.
- `at` puts one at a spot you choose, east and south of a place's pin. If it can't be there the game doesn't load, and says why.
- `active` on an ambush: the times at which it is out, as for camps.

## What the planner sees to

- Nothing hidden within 300 m of anything else hidden; two ambushes by one road at least 1 km apart.
- Nothing where newcomers hunt (the bands of a start town's ring with creatures up to level 2).
- A trap lies 40 to 110 m from its camp, on the side people come from: off roads, away from water, walls, rock, caves and other camps, on
  gentle ground.
- An ambush lies beside a road that no guards walk, 45 m from any other camp. Where the roads have no room it lies beside the straight way from one
  place to the next.

## See what came of it

`HIDDEN=1 cargo test -p solvane_game --test world_life -- --ignored --nocapture hidden_threats` prints every one with its place, its
people and their level, and for each line that got fewer than it asked for, the reasons.
