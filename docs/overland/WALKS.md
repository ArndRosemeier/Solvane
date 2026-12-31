# Measuring a walk through a region

`python3 tools/region_walk.py <region>` lets somebody walk through a region of the open land and says what
they met. Run it before you change a region and after, and compare the two pages.

- **What it is.** The world is the standalone server's (`solvane --region-walk`, `game/src/region_walk.rs`): the
  game's own planner decides who is where, the host moves them and decides who notices whom and who
  follows how far. Nothing of that is written a second time. It is no fight simulator: for that see
  `cargo run --release -p solvane_sim -- --region <region>` (systems/COMBAT.md, "Groups"), which lets every class
  fight every group of the region alone.
- **The walks.** Up to three ways along the region's roads and three straight across the wild, 3 km or ten
  minutes each, by day and by night, and all of it again on the next day. Where the land's level allows a
  horse, the ways once more from the saddle.
- **The walker** sees what the game would let a player of their class and level notice, and goes round it.
  When somebody comes all the same, they run on along their way. Who is still behind them after half a minute
  has forced a fight; it lasts as long as `data/region_walk.json` says and counts who joins it.
  In thick fog somebody may stand before them unseen (principle 10); such a walk is marked `fog`.
- **The page** names first the walks that break one of the [principles](PRINCIPLES.md), then gives every walk a line,
  then lists whom one meets and from how far, what lies on the way (pits, snares, vents) and the region's trails with the cunning
  each asks for. `hidden` counts whoever lies in wait, pits and snares that the walk came within 25 m of. The limits are in `data/region_walk.json`.
- **All regions:** `python3 tools/region_walk.py all` prints one line for each, about ten minutes on four cores.
- **Switches:** `--density low|normal|high`, `--class` (a rogue sees farther), `--people` (who is an enemy on an orc
  road), `--level`.

What it cannot see: trees, rocks and walls stop nobody here (the server knows only the ground, the towns and
the camps), wild animals that the game's wildlife moves are left out, and a real player looks at what they
like and does not always go round it.
