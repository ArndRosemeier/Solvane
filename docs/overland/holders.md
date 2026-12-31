# Places that change hands

A ruin, a spring or a hollow that several groups hold in turn. Write it into the region's file
(`data/world/veridia/regions/<id>.json`):

```json
"holders": [
  {
    "kind": "wall_stub", "most": 3,
    "who": [
      {"recipe": "cliff_bandit_lurkers", "weight": 3, "active": ["day"]},
      {"recipe": "bleached_skeletons", "weight": 3},
      {"recipe": "rat_pack"}
    ],
    "empty": 1
  }
]
```

- **Where:** either `kind` (a pocket kind of this region) and how many of them at `most`, or `place` (a place of the map or a story
  pocket) with an `offset_m`. Pockets are chosen by the world's seed, 300 m apart at least, outside the start towns' rings, clear of
  other camps, and only where two of the holders fit the land's level, its slope and their own habits.
- **Who:** two to four, each a camp recipe without a site and without a road. `active` says when it can be there (hours and weather, as for a camp:
  [WEATHER.md](WEATHER.md)), else its habitat does. `weight` is how often it is them, `empty` how often nobody is.
- **`"own": true`** instead of a recipe: the people the place has anyway (`at_places`, `story_life.json`). While somebody in the
  group has a quest to hunt them, they are at home. Name them whenever a quest sends players there.
- **When:** the choice holds for a whole day (6 to 20) or a whole night, unless one of them comes with the fog, the rain or the dawn. It changes only while no player is within 400 m (`ai.json`
  `holders`) and everybody there sleeps. The dead stay dead for their own time.
- **Named ones** never live in such a place: the plan puts none there.

Each holder is an ordinary camp called `<region>_held_<place>_<n>`, so its levels, loot and tactics are those of any camp. Hunting arrows lead only to a
place's `own` people. Nothing is saved, because the clock tells who is there. Guests get it from the host.

Which places of a region could use it, and who could live there: `python3 tools/held_places.py <region id>` (without an id: every
region in one line). What came of it, with the shares of each holder: `cargo test -p solvane_game --test world_life
places_that_change -- --ignored --nocapture`.

## The start town's ring

Holders stay outside it, but its spots can change hands too: a line of `starter_rings.json` with `"active": ["day"], "in_turn": "<recipe>"` gives each of
its spots that recipe by night (or the other way round, with `["night"]`). Both have to fit the spot's level. So as many are out at any hour as before, and
another kind. Solkara is the example.
