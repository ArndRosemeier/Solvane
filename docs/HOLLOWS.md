# Starter hollows

A hollow is an ordinary carved dungeon with a walk-in mouth. It has no map pin, instance, separate save or travel gate. The host can put a party in the same cave. The local review guide uses map coordinates in metres, with positive X east and positive Z south.

There are twelve, two for each start, and six delves with a locked door, a hazard or a way back that opens from inside. All of them began as a line for a generator and have ordinary dungeon files now (2026-12-31).

## Rework a small cave

It is a dungeon like any other: `data/dungeons/<id>.json` is its shape, `data/encounters/<id>.json` its people. What the [guide to dungeons](dungeons/PRINCIPLES.md) says holds here too. These things are its own:

| In the file | What it does | When you change the place |
| --- | --- | --- |
| `hollow` (starter caves) | `theme` dresses it and hangs its doors, `level` is what the manual says, `yaw_deg` is the way its mouth looks | Leave it in. A look of its own is `data/looks/dungeons/<id>.json`: once that is there, the theme only hangs the doors. A creature or boss that lives nowhere else goes in `data/bestiary/<id>.json`, without `dungeon`; the boss names its `zone`. |
| `delve` (delves) | the plan: rooms, passages, stairs, hazards, chests, doors. The game opens, hurts and draws by it | A room is in two places, `pieces` (what is carved) and `delve.rooms` (what the rules know). Move it in both, and move what stands in it: `fixtures`, `hazards`, `drops`, `stairs`, `sumps`. |
| `fittings` | new doors, chests, notes and levers, written [as in every dungeon](dungeons/doors.md) | In a delve they join its plan. Take the old one out of `delve.fixtures` when a new one replaces it. |
| the piece `mouth`, and `site` | the way in | More than one way in: name them all in `entrances`. They replace the mouth it has without. |

- **Camps** keep their ids (`<id>_room_1`, `<id>_guardian`, ...), because saves count the dead by them. Everything else about them is free: number, places, patrols.
- **Its line in the list `own`** of `data/world/veridia/hollows.json` or `delves.json` keeps roads, camps and houses off its door. Move `at` with the yard: loading stops when they are more than 5 m apart.
- **Wonders** (`data/wonders.json`) name a room of the cave as `chamber`. **Quests** name camps, doors and chests by id.
- `place` is the town it belongs to, not a place of the map: its own id is its name on the map.
- The heights are those of the real land. Rock over a roof is at least 8 m thick in a delve.

Check it, each in a minute or two, with the tests built once:

```text
DUNGEON=<id> cargo test -p solvane_game dungeon_camps_stand_on_floors -- --ignored
DUNGEON=<id> cargo test -p solvane_game nothing_of_a_dungeon_hangs_in_the_air -- --ignored
DUNGEON=<id> cargo test -p solvane_game nothing_solid_in_a_dungeon_is_walked_through -- --ignored
cargo test -p solvane_game --test hollows starter_hollows -- --ignored      # ways in, roofs, headroom
cargo test -p solvane_game real_map_delves_survey -- --ignored              # a delve's plan against its rock
cargo run --release -p solvane_sim -- --dungeon <id>                        # can each class win alone?
```

Several tests in `game/src/dungeon/delves.rs` walk one delve by its id and prove what the generator promised: that its lever opens its gate, that its ledge can be jumped but not climbed. When your rework gives that up on purpose, change the test with it and say so.

## Adding a small cave

The generator is still the quickest way to a first shape. When it stands, set it free and work on the files.

1. Give the site a permanent id, town, name, theme, level and seed under `sites` in `data/world/veridia/hollows.json` (worked lines: `git show d0355e0:data/world/veridia/hollows.json`, and `delves.json` there). Check the creature and boss ranges in `data/encounters.json` and the dressing in `data/looks/dungeons/hollows.json`. The current packs cover levels 3–7.
2. Run the approved `survey_hollows` check with the real continent. It prints candidate X, Z and yaw. Review the route from the town and commit the chosen anchor for the new site. Keep the existing anchors and seeds stable across updates so characters and camp saves stay in place.
3. `Warren::hollows` builds connected chambers at load. Cells on the frontier can branch or rejoin. Breadth-first numbering leaves a distant room for the guardian. The same geometry drives terrain, dressing and enemy placement. `game/tests/hollows.rs` checks approaches, roofs, headroom and the floor under each creature. Run the full-resolution population check too. An entrance changes which sites nearby species can use.
4. Use the [native walkthrough](TESTING.md) to review both directions. The script turns off aggro, walks in from the approach and returns. Its timing measures traversal only. Review combat separately.
5. `python3 tools/own_cave.py <id>` writes its two files, moves the line to `own`, and reads both back to prove that nothing changed. From then on edit the files: the line and its seed are gone.

## Working doors

Town thresholds come from the streamed building plans, including Pineward. Mine and barrow entrances have double doors. A moving collider follows each leaf. The first player or pet approaching sets the swing direction. The door waits for the last nearby party member to clear it before closing. A town that streams out takes its doors with it.
