# Working in Solvane (for coding agents)

Follow the Toolbox agent instructions ([ArndRosemeier/Toolbox](https://github.com/ArndRosemeier/Toolbox),
`scaffold/AGENTS.md.template`): one seam per concern, reuse before creating new, a fixed set of
shaders with looks as data. This file adds what is particular to Solvane.

- **Versions:** never touch `VERSION`. Write what your change brings on top of `CHANGELOG.md` under
  the heading `## next`; the merge gives it its number (0.001 up) and date.
- **Data, not prose:** game rules live in `data/` and the `rules` crate; the world bible
  (`world_bible/`) says what and why, the data files say how much.
- **Player text:** use `description` for abilities, utilities, classes and difficulties.
  `note` is internal. Keep numbers in the effects and let the shared spell card format them.
- **Target levels:** Prefer a scaling risk or reduced effectiveness as the gap grows.
  Reserve hard target-level limits for exceptional mechanics. Learning levels and
  rank or family immunities are separate rules.
- **Player manual:** after editing game data run `python3 -B tools/build_manual.py` and include
  any changed `website/manual-data.js`. `tools/check.py` checks it. See `website/README.md` for packaging.
- **Engine:** Solvane is pinned to a rev of [ArndRosemeier/Engine](https://github.com/ArndRosemeier/Engine)
  (`Cargo.toml`: the `engine` dependency and the `wgpu`/`wgpu-core`/`wgpu-hal`/`gpu-alloc` patches, bumped together).
  When Engine lacks something, add it to Engine as a general feature, not a Solvane workaround.

Before extending loot, equipment magic, gear appearance or treasure placement, read
[the treasure plan](systems/TREASURE_PLAN.md). It distinguishes planned work from current behaviour.

Before changing a dungeon, read [the principles of dungeon construction](docs/dungeons/PRINCIPLES.md).
Which dungeon is reworked next, and by whom: [the queue](docs/dungeons/QUEUE.md).

Before changing what lives, waits or walks in the open land, read [the principles of the open land](docs/overland/PRINCIPLES.md).
Which region is next, and by whom: [its queue](docs/overland/QUEUE.md).

## Canonical spine

Which function to use for which task, and what guards it. The table below holds what matters for
almost every change. **Everything else is in [docs/SPINE.md](docs/SPINE.md), by subject. Before you
build or change something, read the section of your subject there, or search it**
(`grep -i -n "<word>" docs/SPINE.md`), and use what it names. A new row goes there too, in its section.

Its sections:

- [Player movement, water, ladders and the camera](docs/SPINE.md#player-movement-water-ladders-and-the-camera): walking, jumping, swimming, climbing, falling, arriving, what the eye does
- [Weapons in hand, garments, faces and builds](docs/SPINE.md#weapons-in-hand-garments-faces-and-builds)
- [Creatures, animals and pets](docs/SPINE.md#creatures-animals-and-pets): how they stand, move, find their way, swim, fly, strike and fall
- [Fights and abilities](docs/SPINE.md#fights-and-abilities): abilities, charm, augments, masteries, prices, difficulty, boss mechanics
- [Spell looks](docs/SPINE.md#spell-looks)
- [Quests, talk and the first hours](docs/SPINE.md#quests-talk-and-the-first-hours): quests, leads, greetings, keepers, bounties, guides, the map marks
- [Items, loot and treasure](docs/SPINE.md#items-loot-and-treasure)
- [Companions, guests, saves and the server](docs/SPINE.md#companions-guests-saves-and-the-server)
- [Loading and work beside the main thread](docs/SPINE.md#loading-and-work-beside-the-main-thread)
- [Land: rock, plants, rivers and beaches](docs/SPINE.md#land-rock-plants-rivers-and-beaches)
- [Under the sea](docs/SPINE.md#under-the-sea): reefs, kelp, wrecks, the drowned street, dives
- [Dungeons](docs/SPINE.md#dungeons): rooms, doors, linings, dressing, water, light
- [Towns, landmarks and wonders](docs/SPINE.md#towns-landmarks-and-wonders): towns, the palace, the Athenaeum, the Concord span, the abbey, gates, signs
- [Camps, wars, world events and wilderness](docs/SPINE.md#camps-wars-world-events-and-wilderness)
- [Lava, volcanoes and the realms beyond the Veil](docs/SPINE.md#lava-volcanoes-and-the-realms-beyond-the-veil)

| Task | Use | Guard |
| --- | --- | --- |
| Ease, turn the short way, read or convert a colour, hash a name, roll a number | `solvane_base::{ease, angle, srgb, rng}` (Engine's own, usable without Engine; in the game also as `engine::…`). A colour in data is an `Srgb`, never a `String`. A second copy stops the build: `engine_seams::guard` in each crate's `build.rs`, and a new crate gets the same three lines | the build itself |
| Measure a distance over the ground, how far a place is from a line, face a point, find the place ahead of someone, or turn a point by a heading (a room's own frame, a formation, a door) | `solvane_base::flat::{dist, to_line, along_line, yaw_to, yaw_of, yaw_along_x, toward, ahead, Turn, Frame}` (Engine's own; takes `[x, y, z]`, `[x, z]`, `(x, z)`, `Vec3` and `Vec2`, mixed too; three numbers are always x, y, z). Fields: `farmland::FieldGrid` | the build itself: writing the sum out stops it |
| Make an id or a word ready for the player to read (`bone_spike` as "Bone spike" or "Bone Spike"), or show an amount of money | `solvane_base::words::{capital, capitalise, spaced, title}`; `solvane_rules::inventory::{coin_text, coins, from_coins}`; the colour of a rarity `item_view::rarity_ink` | the build itself (`base/seams.rs`) |
| Read a data file, or write one the player keeps (settings, saves) | `solvane_base::files::{read_json, read_folder, write_whole}` (a folder: one file per place, so that agents of different places never meet in one) | the build itself (`base/seams.rs`) |
| Find the checkout's folders in a test, example or tool, or get the rules there | `solvane_base::repo::{data, game, assets, root}`, `solvane_rules::test_rules()` (one shared copy; clone it to change a rule). The game itself starts from `game_root()` | the build itself: `env!` outside `repo.rs` stops it, and a `portable` build has neither |
| Read a switch from the environment, or start a thread, in the game | `engine::env::{flag, number, text, path}`, `engine::parallel::{spawn_background, Job}` | the build itself (`engine_seams::PROGRAM`) |
| Activate **any** ability (including instant skills, toggles, songs, utilities and AI) | Player intents → `Host::use_player_ability` → `Fight::use_ability`. AI calls `Fight::use_ability` directly. | `tools/check_abilities.py`, `abilities_go_through_intents_and_refusals_say_why` |
| Put something large into the world in pieces, so that no frame notices | `pieces::Pieces` (`put` each piece with the points it brings) made on the worker, then `some(world, kept, Share::spare(world, "<who>"))` per frame; `all` in a test (dungeons, camps, wonders, natural places) | `a_seen_frame_takes_a_part_and_a_covered_one_all_of_it` |
| Apply a player action | `Host::apply_intent` | `running_forward_goes_where_the_player_faces` |
| Make any item (kill drops, chests, vendor wares, quest rewards, a new character's weapon, the first-return prize, conjured weapons, named items, test kits) | `Rules::loot(&LootSource, seed)` (`rules/src/loot/source.rs`), the one loot function; each source's rules in its file under `rules/src/loot/`, every item's numbers from the private `build_item`. A new way to find gear is a new `LootSource` variant, never a roll elsewhere. The overview page: `cargo run -p solvane_sim --bin loot-rules` (systems/LOOT.md, Tools) | `every_source_makes_its_loot_and_has_a_section_on_the_rules_page` |
| Ask whether a window is open | Engine `frame.ui.page_open()`, never a list of windows | the build itself (`base/seams.rs`) |
| Route window input | Engine `ui.window` | `windows_go_through_ui_window`, `party_chat_keyboard_focus_send_and_cancel` |
| Open a window, or place one | A window takes the screen: Engine's `ui.window` clears the HUD and every other window drawn before it, and a new page closes the one that was open. Its place: `top_bar::page(screen, want)`; how dark behind it: `Window::dim`. What stays beside the HUD while one plays is a panel (`Window::glass`), with a place of its own that the test knows. A question about the page under it: `.modal().over_page()`. A hint drawn after the windows asks `ui.page_open()` | `panels_keep_off_the_hud_and_each_other`, `a_page_lies_under_the_top_bar_and_inside_the_screen`, `a_window_says_itself_how_dark_it_gets_behind_it` |
| Put anything into the world that looks solid: it gets a body, or says that it gives way | the land and the sea's bed: `Footing` (`Body` from `land/body.rs` `made` or `grown`, read off the model's own mesh; `None` for what one walks through; `Placed` where the one who lays it gives the body) and `Land::stand`; finds in the shallows: `shallows::Touch`; natural places: `HabitatModels::bodies`. Props of camps, small places, natural places and dungeons need nothing: `prop_bodies` reads a body off each file, and what gives way or has a body by hand is named there. What a dungeon builds needs nothing either: `dungeon/stops.rs` closes what the boxes laid by hand leave open (Engine's `solids::gaps::Gaps`), and so do Engine's towns and tents and `Art::close_gaps` for a town's landmarks. Anywhere else Engine `solids::fit::fit`, or `World::set_passable` for grass, cloth and small plants. Never a table of box sizes typed beside a model. The finder's tests (every kind of place, [how to run them](docs/TESTING.md#things-one-walks-through)) name what has neither; what is left from before is in `game/src/faults/walked_through.json` and may only go down | `a_grown_body_is_as_wide_as_its_model_at_every_height`, `walk_authored_wings` (slow: no body shuts a way or a creature in), `nothing_solid_the_land_lays_is_walked_through`, `nothing_solid_in_a_dungeon_is_walked_through`, `nothing_solid_in_a_town_is_walked_through`, `no_camp_hangs_in_the_air_flickers_or_is_walked_through`, `no_small_place_hangs_in_the_air_flickers_or_is_walked_through`, `salvage_beach_dive` (slow) |
| Tell what happened in the world | `Host::emit` → `Journal::push` (`host_journal.rs`: the game's events, the last lines and the guests' list are private there). A guest's copy that changes itself does so between `Journal::hush` and `unhush` | `a_hushed_change_leaves_no_line_even_when_the_last_lines_are_full` |

For new abilities, compose existing `Effects` in data first. Keep activation,
payment and resolution in the [shared ability path](docs/ARCHITECTURE.md#ability-execution).
Keep ability IDs out of gameplay branches, and out of the presentation tables too
(`data/fx.json`, `data/sounds.json`, `data/looks/clips.json`): looks, sounds and clips follow
from the effects an ability combines, never from its id (Arnd, 2026-12-20). An ability that needs
something the rules cannot give it gets a different effect (`school`, `sung`), not an override. Run `python3 tools/check_abilities.py`
and a behavioural test for the combination. The fast test runner checks the
same call sites. A new effect kind should work for any ability that uses it.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for party message flow.

## Short functions

A function longer than 150 lines fails the check (`python3 -B tools/fn_length.py`, a second, no build).
The long functions that were there before the guard (2026-12-16) are listed in
`tools/fn_length_baseline.json`: they may shrink but never grow. When you add to one, put what
you add into a function of its own with a name that says what it does; after shrinking one, run
`python3 -B tools/fn_length.py --update`. Never add an entry to the baseline by hand.
`--top 30` lists the longest. Long functions are merge hotspots when several agents work here.

## Show actions and state graphically

Prefer recognizable icons and visual state cues wherever they convey the meaning.
Give controls a short tooltip with the action and any reason it is unavailable.
Keep text for details a picture cannot convey. Use the existing skin and icon
recipes in `tools/icons/` and preload HUD art during loading.

## Garments and outfits

Before you make or change a garment or an outfit, read [docs/GARMENTS.md](docs/GARMENTS.md): layers,
what dressing cuts and keeps, skirts and rigid pieces in motion, mesh hygiene, and the slow checks
(clipping gate, leg holes) with how to look at the result.

## Running the game in a test

[docs/TESTING.md](docs/TESTING.md) is the guide for any agent that runs the game to check a change:
how a test run steers the character (intents, `Host::put_player`, the `SOLVANE_DEMO` scripts and
how to write a new one), start places and camera switches, verify runs and their reports, logs,
cheats, and the rules for runs on Arnd's PCs. Keep it up to date when you add a demo or a switch.

## The main thread stays clear of heavy work

Standing order for every change, including startup, menus, loading and transitions. Keep work
off the main thread whenever practical. Remove redundant work first, overlap independent
preparation on bounded workers and publish results on the owning thread in small steps.
Poll unfinished jobs without blocking frames. Preserve readiness checks, deterministic
ordering, error handling and safe shutdown. Flag expensive work that still needs the main
thread and explain why.

Arnd (2026-12-07): no hitches. A frame at Oakhaven takes about 8 ms; anything that makes one
take 25 ms shows.

- **Nothing heavy on the main thread while the game plays**: no file reads or decoding, no mesh,
  model or texture building, no town, herd or creature made in one go when the player comes
  near. Prepare it on a background thread before it is needed (Engine: `Mesh::prepare`,
  `World::spawn_lod_prepared`, the stream's own workers; mark your own thread with
  `engine::parallel::background_thread()`), then hand it to the world in small pieces, a few
  per frame. Loops over many things on the main thread go through Engine's frame threads,
  never `rayon` (`par_iter` from the main thread can stall a frame for 15 to 33 ms on Windows).
- **The guard:** the game writes `hitch.log` beside itself (the folder it runs from; this
  session only, the one before is `hitch-before.log`): every frame of 25 ms or more with its slow steps, the game's own parts by
  name (`Parts` in `game/src/main.rs`: give a new part of the update its own
  `parts.mark(world, "<name>")`), and the main thread's CPU time per phase. Far less CPU time
  than the phase took means it waited (another thread, a lock, the GPU driver, a core); about
  the same means it worked, and that work is the offender.
- After a change that loads or builds anything while the game runs: play through it (or run a
  demo) on a real GPU and read `hitch.log`. After loading it should be empty.

## Test runs start mute

Arnd (2026-12-08): a test run of the game on his computers must not make a sound. A demo
(`SOLVANE_DEMO=...`) or verify run is mute by itself; any other test run of the game sets
`SOLVANE_MUTE=1`. `SOLVANE_MUTE=0` lets a test run be heard, when hearing it is the point and
Arnd knows. The switch is Engine's own mute (`game/src/main.rs` `muted()`): music and sounds
still load and play, unheard, so a missing file still fails. Do not mute in any other place.

## Merging, and the check afterwards

- **Commit and push completed work by default.** Keep unrelated local files out of the
  commit and follow the pull request, merge and verification steps below.
- **Merge first, check afterwards** (Arnd, 2026-12-29). Open a pull request and run
  `python3 tools/merge.py <number>` from its branch. It takes the newest main in, gives the version,
  runs the quick checks (function length, manual, histories; seconds), compiles everything, tests
  included, and squash-merges. If another merge gets in first it starts over by itself: there is no
  queue, no label and no number to pick. When it stops, it says what to do.
- **Then run `python3 tools/merge.py check`**, in the background if you have more to do. Arnd's server
  runs `tools/check.py` on every new main and moves the branch `passed` to it when it is green
  ([tools/builder](tools/builder/README.md)); the command waits for its word and prints what failed.
  When the server does not answer it says so and checks in your checkout: commit first then, and leave
  the files alone until it is done (`check --here` does that at once). **start.bat plays `passed`**, so
  Arnd gets a version once it has passed, and a release is made from `passed` too. The last step of the
  check starts the game (`tools/starts.py`: a new character's world, loaded without a window).
- **When main fails**, whoever sees it fixes it or takes the change back, with another merge, before
  other work: until then nothing new reaches Arnd. Never move `passed` by hand.
- **Fetch by name:** `git fetch origin main`. A bare `git fetch` in a cloud session brings every branch
  with its history, 6 GB and many minutes; `main` alone takes a second.
- **Never ask whether to merge** and never wait for a review. Nothing runs on GitHub on push or pull
  request.
- **Slow runs** in an agent's own cloud container need no approval when expected to finish
  within 30 minutes. Ask first for longer runs and for runs on Arnd's PCs.
- **A fast test's time has three stages** (Arnd, 2027-01-01): up to 10 ms is fine, up to 100 ms is
  flagged (all of them in `target/fast_tests_flagged.txt`), and over 100 ms it cannot stay (as an
  agent's cloud machine takes it; the server is slower). Its time alone never holds a version back;
  `tools/merge.py check` names the tests that have to leave, and whoever reads that moves them right
  away, with another merge. Every other test is slow: `#[ignore = "slow: <why>"]`. A test that needs
  a shared fixture taking longer to build (a whole continent, the world life plan) is slow too. Run
  slow tests locally with `cargo test -- --ignored` when needed. Verify runs (`tools/verify.py`) are
  slow too. A slow suite never starts on its own.
  A really important test may stay over 100 ms for a good reason (Arnd, 2026-12-22): write
  `// Over budget: <reason>` in the line above its `#[test]`, and the check prints it with the reason.
- **Test budget: 2 minutes**, and Arnd counts the whole run. `python tools/fast_tests.py` (part
  of the check) times every test on its own and fails when the whole run takes longer than 2 minutes. Never raise either limit to fit a test: make it lighter or make it slow.
- **The fast tests build the game's crates at opt-level 0** (dependencies at 3) and skip the
  examples (the slow job builds them). The ci workflow, when started by hand, checks out only
  what the fast tests read (no MetaHuman files, world bible or calibration but its crates'
  sources): a test that reads a new file outside that checkout needs its folder in the sparse
  list in `ci.yml`.

## Never design a 3D scene without a reference

For new land, follow [Building a playable continent](docs/CONTINENT_CREATION.md)
from the first journey through travel, route checks and visual review.

Use the [scene quality bar](docs/SCENE_QUALITY.md) when planning and reviewing
any environment, including generated terrain, roads, caves, rooms and encounters.
Check the ordinary route and the reverse view alongside the hero frame.

Every 3D scene, area, POI recipe or calibration shot is built against a reference picture
**before** it is judged: the everyday views as well as the hero views.

0. Before any blockout or rendering code: draw a few **concept views from the description
   alone** (the bible text, the image model with no input picture, a game camera). They are
   inspiration for composition, not a spec: how the big shapes cross the view, what frames the
   foreground, where the landmark stands, what structures the land. Keep them in
   `calibration/<scene>/concept/` with the prompt and a short list of what they teach, and lay
   out the scene with that list in hand.
1. Block the scene out in Engine and shoot it (`python <Engine>/tools/verify.py <scene>
   --manifest-path Cargo.toml`, see `calibration/README.md`).
2. Paint it over: give that frame to the image model (Meta Muse through OpenRouter, `--ref`)
   with "repaint this same frame, same camera, keep every shape", plus the art direction from
   `world_bible/05_visual_art_and_engine_direction.md`. The result is a target from the same
   camera, so it is reachable and can be measured against the frame.
3. Keep the references beside the scene: `calibration/<scene>/reference/` with a README that
   records the prompt, the model and which frame each picture repaints.
4. Shoot again after every pass and compare side by side with the reference. The difference is
   the work list; what Engine cannot draw becomes an Engine feature.
5. Generated land (areas): besides the hero view, paint over several random player-camera
   frames of the walking audit, so the bulk of the world has a target, not only the postcards.

A paint-over keeps our layout, so it cannot say whether the layout is dull: that is what the
concept views (step 0) and the walking audit are for. A paint-over is a target, not a spec:
check it against chapter 05 and against play (paths stay readable) before chasing it.

A scene without a reference is not ready to be built, only blocked out.

## Almost nothing is smooth

Rock, earth, walls, floors, wood, bark, cloth and metal are broken up at every scale: chips,
cracks, grain, joints, wear, stains, and small things lying about. A smooth surface or a bare floor
is an exception, kept on purpose for things that really are smooth (polished stone, glass, still
water, a magic surface). When a shot looks clean beside its reference, the missing detail is the
work list: relief in the shape, a texture set with a normal map, and dressing and clutter placed by
rules. A reference usually holds many times the detail of a first pass, so look for it, count it,
and close the gap.

(Arnd, 2026-12-11.)
