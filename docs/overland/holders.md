# Places that change hands

A ruin, a spring or a hollow that several groups hold in turn. Write it into the region's file
(`data/world/veridia/regions/<id>.json`):

```json
"holders": [
  {
    "kind": "wall_stub", "most": 3,
    "who": [
      {"recipe": "cliff_bandit_lurkers", "sign": "robbers", "weight": 3, "active": ["day"]},
      {"recipe": "bleached_skeletons", "sign": "the_dead", "weight": 3},
      {"recipe": "rat_pack", "sign": "vermin"}
    ],
    "empty": 1
  }
]
```

- **Where:** either `kind` (a pocket kind of this region) and how many of them at `most`, or `place` (a place of the map or a story
  pocket) with an `offset_m`. At a named place on land too steep for their round (`patrol`) a holder stays where it is. Pockets are chosen by the world's seed, 300 m apart at least, outside the start towns' rings, clear of
  other camps, and only where two of the holders fit the land's level, its slope and their own habits.
- **Who:** two to four, each a camp recipe without a site and without a road. `active` says when it can be there (hours and weather, as for a camp:
  [WEATHER.md](WEATHER.md)), else its habitat does. `weight` is how often it is them, `empty` how often nobody is.
- **`"own": true`** instead of a recipe: the people the place has anyway (`at_places`, `story_life.json`). While somebody in the
  group has a quest to hunt them, they are at home. Name them whenever a quest sends players there.
- **`sign`:** what one sees from outside of whoever is at home, one file a kind in `data/areas/signs/`: `robbers`, `the_dead`,
  `beasts`, `spiders`, `drakes`, `vermin`. See below.
- **When:** the choice holds for a whole day (6 to 20) or a whole night, unless one of them comes with the fog, the rain or the dawn. It changes only while no player is within 400 m (`ai.json`
  `holders`) and everybody there sleeps. The dead stay dead for their own time.
- **Named ones** never live in such a place: the plan puts none there.

## Signs

A sign is some `things` on rings round the middle (any prop of the camps and small places, `count`, `ring`, `scale`, `faces_in`,
`upright`) and perhaps a `fire`: `burns` warm, cold, venom or rift, `on` one of the things, with `flames`, `smoke` and a light.

- The fire and its smoke burn while one of the holders lives, seen from 350 m. Kill them all and it goes out, for guests too.
- The things appear from 180 m, laid the same for everybody, clear of the walls of the place and of where its people stand.
- What `stays` lies there when nobody is at home: the ashes of the last ones, their bones, their webs.
- All of it is gone before others may move in, so nobody sees one set turn into another.
- A new kind of holder is a new file, no code: `game/src/camps/held.rs` shows it, `areas/src/life/signs.rs` lays it out.

## The ordinary groups of the wild

Whoever a region's `life` puts into the open land (recipes without a site and without a road) moves on by the same clock, with nothing
to write for it. The land is planned in cells of 128 m. Each keeps its groups for `wild_stays_days` days (`ai.json` `holders`,
3), then it is planned anew by the same rules: other spots, other kinds that suit them, as many as before. A lair stays where it is and
gets somebody else. Each cell has its own morning, so a third of the land is new every day.

- A cell changes only when no player is within 400 m and everybody in it sleeps. The dead stay dead for their own time while their group is there.
- What stays: camps and places with a story, quest places, named ones, road guards, held places, the groups right outside a start town's gate.
- The outer bands of a start town's ring move too, in their own way: each group has a second home in its band and changes between the two;
  where the land is too full, two groups of different kinds change homes with each other
  (`stays_days` of a band in `starter_rings.json`, `areas/src/life/ring_moves.rs`). So the beginners' hunting stays as rich as it was,
  kind by kind, and while somebody has a quest to hunt them they are at their first home, where the arrow leads.
  Walks near Cinderwick (measured at 1.346) met 11 to 19 % other groups a day later across the wild; the 25 % of `region_walk.json` is out of reach there, as those by the gate stay.
- `areas/src/overland_cells/moves.rs` counts the days, `game/src/host_overland_moves.rs` changes a loaded cell.

## What it is in the game

Each holder is an ordinary camp called `<region>_held_<place>_<n>`, so its levels, loot and tactics are those of any camp. Hunting arrows lead only to a
place's `own` people. Nothing is saved, because the clock tells who is there. Guests get it from the host.

Which places of a region could use it, and who could live there: `python3 tools/held_places.py <region id>` (without an id: every
region in one line). What came of it, with the shares of each holder: `cargo test -p solvane_game --test world_life
places_that_change -- --ignored --nocapture`.

## The start town's ring

Holders stay outside it, but its spots can change hands too: a line of `starter_rings.json` with `"active": ["day"], "in_turn": "<recipe>"` gives each of
its spots that recipe by night (or the other way round, with `["night"]`). Both have to fit the spot's level. So as many are out at any hour as before, and
another kind. Solkara is the example.
- A `kind` that finds no room at all is left out while the game plays (another region's land can take its places away), and the game log says so. `solvane --starts` and `--region-walk <id>` stop and name every place with the reason, so nobody merges it unseen.
