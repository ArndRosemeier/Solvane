# Solvane and Engine | Handoff to local Codex

**12 December 2026 · [Windows report](https://github.com/ArndRosemeier/Solvane/issues/244#issuecomment-7638272009) reviewed on [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7638444008).** Local sol completed the short route three times in one scripted session on an RTX 5070 at 4K High. Of 43,533 intervals, 7,322 reached 25 ms. All three returns peaked near X/Z (−2319, −490) at 50.56–57.05 ms with a full renderer sync. Driver usage after the market rests varied by 32 MiB. The largest spike was outbound at 156.68 ms, including 135.9 ms in critter cells. The short run leaves visual arrival, a separate warm replay and full eviction open.

**Combined test planned** · [Local sol #248](https://github.com/ArndRosemeier/Solvane/issues/248) is on hold. Preserve the local steering commit, CSV and hitch log. Wait for Arnd to send an assignment. The next performance session should cover the engine changes together at unchanged detail settings. Use the same game, steering and capture code for both builds. The [benchmark build source](https://github.com/ArndRosemeier/Engine/compare/f93a92c...8defe2b) at `8defe2b9d8a25861e3e3ef984e015fc137a82117` adds only the four Engine source files from [PR #359](https://github.com/ArndRosemeier/Engine/pull/359) to the measured `f93a92c` revision. This keeps vegetation and capture code constant. Keep `codex/356-benchmark` out of releases. Check for additional optimizations before assigning the combined session. Compare per-lap p99, counts and rates at or above 25 ms, settled memory and recurring named steps with the [offline analyzer](../tools/valenport_hitches.py). Check visual detail and foot placement separately. [Capture PR #357](https://github.com/ArndRosemeier/Engine/pull/357) now targets 0.295 at `e4a145a` after merging vegetation. The measured Engine was `f93a92c`.

The review and manual launcher instructions below describe the 11 December baseline.

Arnd prefers English. The immediate priority is Engine performance. For the game, tackle core play and reliability before the first-session guidance pass. Keep the starting-player findings below for that later work. The ambition is frame pacing competitive with AAA engines and a stronger workflow for generating varied, playable worlds.

- [Run the hardware test](#run-the-hardware-test)
- [Interpret the capture](#interpret-the-capture)
- [Engine review](#engine-review)
- [Game review](#game-review)
- [Cloud checks and limits](#cloud-checks-and-limits)
- [Working with the team](#working-with-the-team)

## Run the hardware test

Read the [live team board](BOARD.md), [Solvane instructions][s-agents], [Engine instructions][e-agents] and [test brief](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7636192246). Check that the PC is available for a muted run and other GPU work has stopped. The launcher alone requires a player to drive. The completed run used an additional local steering overlay at `0051af4` on `codex/local-sol-244-steering` with DemoBot and the street graph. See the [scripted testing guide](https://github.com/ArndRosemeier/Solvane/blob/20e59a3/docs/TESTING.md). Preserve this overlay for a matched comparison.

| Purpose | Solvane | Engine |
| --- | --- | --- |
| Original game review and cloud game build | 0.287 · `d6d0b87` | 0.289 · `2cfc0323` |
| Latest main branches at handoff | 0.292 · `2ef7560` | 0.293 · `f293ea9`, also the [game pin][s-cargo] |
| Isolated test build | Same 0.292 baseline | Proposed 0.294 · `f93a92c` on `codex/356-frame-capture` |

**From the local Solvane repository root**, use PowerShell with Git, Python 3.9+ and the Windows Rust build toolchain. This reads the [launcher](../tools/valenport_capture.py) from the coordination branch without switching the working tree. Review the script before running it.

```powershell
git fetch origin refs/heads/coordination
if ($LASTEXITCODE -ne 0) { throw "Cannot fetch coordination" }
git show FETCH_HEAD:docs/BOARD.md
$runner = Join-Path $env:TEMP ("valenport-" + [guid]::NewGuid() + ".py")
git show FETCH_HEAD:tools/valenport_capture.py | Set-Content -Encoding utf8 $runner
if ($LASTEXITCODE -ne 0) { throw "Cannot read launcher" }
Get-Content $runner
python $runner . --warm
```

Omit `--warm` for one run. With it, closing the first session starts the second. The launcher creates a temporary local clone and isolated release build, so allow disk space and compilation time. It replaces the Engine, wgpu and wgpu-core revisions in that copy's manifest and lockfile. It leaves the original working tree, saves, options and shared pin alone. Keep the printed test folder until the results are secured.

The run starts muted at `valenport:market` with `SOLVANE_DEMO=0`, High quality, 100% render scale, adaptive resolution off and VSync off. Default game settings otherwise target 60 fps and can change resolution. Record GPU, driver, actual resolution, frame cap, LOD bias, cache state, loading time and time until movement. A fresh process can still have warm driver or pipeline caches.

### Route and output

1. **Detail reload.** On [Veridia seed 612][s-map], wait five seconds in the market near X/Z (−2450, −520). Follow King's Causeway east to its first bend (−1700, −350), about 770 m out. Return to the market and rest five seconds. Complete three returns. Watch for missing detail or late substitutions. Repeat under the same settings for the warm run.
2. **Full town removal control.** In a separate run, continue via (−1050, −300) and (−620, −210) to (−250, −40), about 2,252 m from town. Wait for removal before returning. Verify removal independently. [Town streaming][s-towns] uses the nearest active streaming centre, so a distant camera by itself cannot prove removal. Use a solo session.
3. **Exit normally.** The CSV is buffered until exit. A forced stop can leave it empty. Stop before 180,000 recorded intervals per file, about 50 minutes at 60 fps or 25 at 120. The launcher leaves `first.zip` and optionally `warm.zip` in the printed test folder. Each includes `frames.csv`, settings, revisions and `hitch.log` if written. Keep raw logs local and review them for machine-specific paths before sharing.

### Analyze locally

Use [frame_capture.py from the test revision][e-tool]. With the Engine repository beside Solvane, extract the script without checking out another agent's branch. Replace the CSV path with the printed folder.

```powershell
git -C ../Engine fetch origin f93a92c6e2cb05e28cf36e64d6d31aa066d7cd2c
if ($LASTEXITCODE -ne 0) { throw "Cannot fetch the capture revision" }
$analyzer = Join-Path $env:TEMP ("frame-capture-" + [guid]::NewGuid() + ".py")
git -C ../Engine show FETCH_HEAD:tools/frame_capture.py | Set-Content -Encoding utf8 $analyzer
if ($LASTEXITCODE -ne 0) { throw "Cannot read analyzer" }
python $analyzer "PATH-TO-TEST-FOLDER/first/frames.csv" --home -2450 -520 --radius 140 --away 700
```

Repeat for `warm/frames.csv`. Use `--away 2150` for the full removal control. Confirm the first camera sample falls inside the home radius, the three excursions crossed the expected boundaries and `scale_pct` stayed fixed. The analyzer labels short and incomplete trips separately. Record deviations from the route.

## Interpret the capture

**Decision to make.** Does a specific transition repeatedly produce a frame interval of at least 25 ms after loading? Report a clean result if the hypothesis fails. For each visit or lap, retain the sample count, p50/p95/p99/max, count at or above 25 ms, worst frame IDs, parked mesh counts and sampled peak and rested GPU memory. Compare the same point after each rest. A final memory sample is only evidence of a plateau if the scene had time to settle.

- [Capture code][e-capture] uses intervals between successful swapchain acquisitions. It skips loading and the first gameplay acquisition after loading. The value available at the top of the loop describes the preceding acquisition. The capture reads the new value after rendering. The analyzer uses nearest-rank percentiles. Simulation time can be fixed or smoothed independently.
- Match the frame ID to [the hitch log][e-app] and examine adjacent frames. An acquisition interval spans parts of two frames. The hitch log thresholds work plus time between frames. CPU time close to elapsed phase time suggests work. A large gap suggests waiting and warrants a check of workers, locks, driver or GPU pressure. A long render phase alone cannot identify the cause.
- Compare update, ticks, sync, render, between-frame time, mesh creations/rebuilds, parked count and camera position. Driver memory, geometry and buffers use the existing 30-frame census. Blanks are unsampled, zero driver usage can mean unavailable, and geometry is already part of buffers. Sampled peaks can miss short spikes.
- The original `ENGINE_FRAME_STATS=1` [summary][e-stats] discards samples every two seconds and counts frames over 1.5 times the window mean. The hitch log omits most fast frames. Neither can recover whole-trip percentiles. Use detailed GPU profiling in a separate run if it perturbs timing.

If a cost dominates, propose the smallest change that addresses it and repeat the same route at equal visual quality. Check for slower loading, late close-ups and worse memory recovery alongside improved frame times. Keep #356 open until the hardware evidence is recorded.

## Engine review

**Recommendation — continue investing in Engine.** Its strongest advantage is that procedural plans produce gameplay data and renderable places together. A [town plan][e-town] supplies streets, plots, ground paint, meshes and LODs, interiors, collision, lamp locations and NPC work sites. A camp can supply usable guard and resting spots. Measure how much manual integration this saves across many seeds.

The renderer already has indirect multi-draw, compute scatter, depth prepass, GPU skinning and material sharing. Spatial mesh pages and [resource accounting][e-census] help diagnose memory growth across visits. The project keeps [wgpu and wgpu-core patches][e-patches] for resource lifetimes, initialization checks and reporting. Keep the churn and submission checks when changing the backend.

Two historical measurements illustrate why individual changes need controls. [A city test][e-draw] reduced 1,697 draws to five and saved about 2 ms of CPU time on lavapipe. [A forest test][e-shadow] recorded a 9 ms shadow pass with caching versus 5.3 ms without it on an RTX 5070. These measurements came from the Engine changelog. AAA parity remains unmeasured.

### Where to look for slow frames

[Engine 0.293](https://github.com/ArndRosemeier/Engine/pull/347) already releases distant building detail, packs returning meshes in the background, compresses terrain colour textures with BC7 and removes a redundant albedo copy. For a 140 m detail level at unit LOD bias, [residency][e-lod] parks beyond 350 m and starts returning inside 280 m. The existing [town_churn][e-churn] example checks recovery on one round trip. Solvane separately prepares towns inside 1,800 m, draws them inside 900 m and removes them beyond 2,100 m. This distinction motivates the two routes.

**Hypothesis.** [Frame workers][e-workers] isolate some background load, but [terrain installs][e-stream], [town handover][e-handover], returning detail, renderer uploads, collider insertion, waking characters and eviction can coincide. A tile or mesh set can consume more than the remaining allowance before the elapsed-time check. First determine whether one expensive item dominates or multiple budgets overlap. Consider splitting individual work items in the first case and testing a shared per-frame allowance in the second. No scheduling change has been made.

Longer term, maintain a repeatable route through the market, an interior, forest or camp, portal and return. Compare engines on matched visible geometry, materials, camera, quality and internal resolution. Evaluate procedural generation separately by asking each engine for a playable district using its own workflow. Track time to first usable scene, variation, invalid or unreachable placements, collisions, interiors, NPC activity points and manual cleanup.

## Game review

The [agreed alpha][s-alpha] covers Veridia levels 1–16, the Gnollcrag Warrens, 14 classes, real loot and solo or 1–4 player co-op. The Pale Crown, named geography, folklore, brass and moon-glass UI, [survey map][s-mapdesign] and directions through dialogue give the game a strong identity. [Gnollcrag's layout][s-dungeon] gives camp pulls a memorable sequence through a ravine, bridge, shaft, cistern and deeper chambers.

These priorities come from source, data and archived images. The cloud session did not complete a hands-on playthrough. The original review used 0.287. Later main changes added storm weather at Duskhollow Keep, refined sea cliffs, exposed auto-attack controls, adopted Engine 0.293 and raised town ground above rivers while changing street surfaces. The core findings below still apply to the inspected 0.292 files.

| Priority | Finding | Check or decision |
| --- | --- | --- |
| P0 | [Combat sight][s-space] samples terrain and carved cave air. Walls and ruins are omitted. Movement and combat can disagree about cover. | Reproduce at a wall, beside an open doorway and across two dungeon floors. Compare targeting, aggro, casting and movement against the same static geometry. |
| P0 | The host applies [durability wear and XP debt][s-debt], then [automatically revives at home][s-revive] at full health after eight seconds. The [recovery design][s-world] includes a gravestone loop. | Try a solo death and a party wipe. Decide which release, return, marker and on-site revival choices belong in alpha. Verify penalties and guest save state. |
| P1 | [Boss data][s-boss] gives Ironmaw a double-damage Cleave every 12 seconds without an explicit cast time or area. Enrage at 30% health is implemented. Snarltooth's blinding keg has a cast and area, while slime summons are explicitly unsupported. [Grizzak’s camp includes two level 12 war-hyenas][s-encounters]. | Give each encounter a readable decision. Test whether solo and party players can spot danger, respond and understand the outcome. Use the cistern for movement and additional enemies. |
| P1 | [Co-op tests][s-coop] cover build mismatch and guest wildlife replication. Full party progression and class combinations remain unverified. | Try a reference solo build, contrasting pairs, then four players. Check pulls, kill credit, loot, leaving and rejoining, and reopening both saves. Host shutdown intentionally ends the session. |
| P1 | In an [archived dungeon frame][s-image], nameplates, damage numbers, target frame and place banner converge near the centre. | Recheck the current build at normal playing resolution. At the first town exit and in a dark mixed pull, look for a clear exit, threat, target, reason for a refused action and next move. |
| P2 | The [game README][s-readme] still describes a level 10 prototype. Some milestone items have implementations. Older purchase notes differ from [automatic level-up unlocks][s-level]. | Reconcile the alpha checklist against a playable route, including the remaining acceptance checks. |

**Suggested next game playtest.** Cross the Warrens entrance twice, check sight and pathing, pull a mixed camp, die and recover, then fight a boss. Repeat with a second player. Check loot decisions and the cost of failure along the same route.

### Preserve for the later starting-player pass

- [Ten peoples start at four markets][s-starts] in Valenport, Brambleford, Grom-Vash and Oakhaven. Of [eight authored quests][s-quests], **two are available at level 1**. Both come from Old Tobin Marsh at Millwright's Crossing. Their nominal levels are 3 and 4. Valenport's lighthouse opens at level 2. Check that each start offers a discoverable safe activity using people, signs, landmarks and the map without GM travel.
- Oakhaven's chain ends with scouting the Warrens entrance. Nominal quest levels top out at 10. Grizzak, Snarltooth and Ironmaw are levels 13, 14 and 16. Consider an interior objective and a resolution after Ironmaw. Measure time by level band and [XP sources][s-xp] from kills, quests and discoveries alongside loot decisions. Quest counts alone cannot establish pacing.
- The [population plan][s-life] and [#223](https://github.com/ArndRosemeier/Solvane/issues/223) cover story pockets, habitat detail, perches, webs and visual references. Compare gameplay views with genuine target art when revisiting visual quality.

## Cloud checks and limits

The test VM ran Debian 13 on a Xeon Platinum 8573C with five visible logical CPUs, four CPUs of sustained quota, 32 GiB RAM, no swap and a 63 GiB workspace. Vulkan used Mesa lavapipe in software. Rust 1.97.0, Node 24.22.3, ALSA, udev, Vulkan, Xvfb, Cargo and npm dependencies were prepared. The cloud setup draft was saved. Restoration in a fresh task was not verified. Local Windows work does not depend on the cloud cache.

| Repository | Evidence and remaining limits |
| --- | --- |
| Solvane | Optimized debug build of 0.287 took 15m24s. Six save tests and two fast co-op tests passed. Two longer co-op fight cases were ignored. Launch from the repository root for artwork. A muted software run showed the loading gallery and later world-rendering activity in logs. No combat or traversal verdict came from that run. |
| Engine | At `f93a92c`, formatting, version check, Linux and Windows Clippy and Linux essential CI passed. Locally 589 essential tests passed in 1.8 s idle, 262 full tests skipped. Concurrent rendering pushed cave audio and once tree crowns over the 10 ms gate. Cave audio had also exceeded it before these changes. Four analyzer tests passed. |
| Capture and launcher | A small software Vulkan scene produced 98 intervals and three complete trips. One mesh parked on frames 10, 40 and 70 and returned on 30, 60 and 90. The capture refused to overwrite an existing file. Separately, the launcher clone and locked dependency resolution were checked, and fixture data exercised both ZIP outputs. The Windows build and short route subsequently passed capture validation on #244. Frame pacing exceeded the target. |
| Actors `0aa9b76` | AssetGenerator submodule and 0.55.2 packs loaded. Typecheck, build, browser viewer, LOD and GLB export passed. Rust had 35 passes and one ignored. JavaScript had 340 passes and 42 skips, but the separate 100 ms timing gate failed. The costume case took about 8.5 s, and five others took 109–182 ms. |
| gameserver `6c0fb15` | Typecheck, Arena and lobby builds, four local tests, five cued tests and local Arena serving passed. |
| gamehub `f4230d7` | Health endpoint and 17 local SDK/WebSocket checks passed, including joining and state updates. Rust had six passes and one ignored. A relay smoke test does not establish a full game session. |
| Toolbox `9ca8a8a` | 76 of 77 checks passed. The scaffold AGENTS template measured 12,929 bytes against a 12,288-byte limit. |

## Working with the team

- Check the [board](BOARD.md) and latest issue comments before changes. This is a dated handoff. Fetch each target's main, check local edits and worktrees, and read its current AGENTS.md. Keep the `coordination` branch separate from releases. Use GitHub issues for durable evidence and the board for current assignments.
- Codex maintains the board. Sign claims by agent, name the branch, base and scope, and record a handoff with checks and remaining risks. Shared files are expected. Coordinate edits to the same logic and keep one writer per landing for version, changelog, lockfile and dependency pins.
- Claude Code landed [town and street work](https://github.com/ArndRosemeier/Solvane/pull/241) and is investigating [river shallows](https://github.com/ArndRosemeier/Solvane/issues/243). neon reported [ten props landed](https://github.com/ArndRosemeier/AssetGenerator/pull/265) and [seven landmark props landed](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7637894483), alongside Engine vegetation work. Check for newer claims before touching those areas.
- Keep Solvane runs muted with `SOLVANE_MUTE=1`. Slow suites and verify runs need Arnd to start or approve them. Respect the 100 ms fast-test rule, Engine's stricter 10 ms essential budget and existing CI limits. Never raise limits to hide a failure.
- Engine changes go through a branch and PR with `python tools/bump_version.py` for one 0.001 increment per merge. Solvane increments VERSION and CHANGELOG by 0.001 per main landing. Move Engine, wgpu and wgpu-core together when a real pin update is intended. Recheck main immediately before landing.
- The local Codex project runs independently from Cloud. This document and Git carry the work between sessions. No direct cloud-to-PC connection or remote steering setup was verified.

*Source links are pinned to the reviewed revisions. Check the live issues and latest main before deciding what to change.*

[s-agents]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/AGENTS.md
[s-cargo]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/Cargo.toml
[s-map]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/data/world/veridia/map.json
[s-towns]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/game/src/towns.rs#L180-L191
[s-alpha]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/systems/ALPHA_PLAN.md
[s-mapdesign]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/systems/MAP.md
[s-dungeon]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/data/dungeons/gnollcrag_warrens.json
[s-space]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/game/src/space.rs#L1-L9
[s-debt]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/game/src/host.rs#L2144-L2147
[s-revive]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/game/src/host.rs#L2076-L2096
[s-world]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/systems/WORLD.md
[s-boss]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/data/bestiary.json#L2776-L2991
[s-encounters]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/data/encounters.json#L50-L126
[s-coop]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/game/tests/coop.rs
[s-image]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/calibration/gnollcrag/shots/dressing/game_war_hall.jpg
[s-readme]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/game/README.md
[s-level]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/game/src/host_xp.rs#L64-L79
[s-starts]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/data/world/veridia/starts.json
[s-quests]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/data/world/veridia/quests.json#L384-L496
[s-xp]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/data/progression.json
[s-life]: https://github.com/ArndRosemeier/Solvane/blob/2ef756070f270320b3088644e96dbc266fb2d75c/systems/POCKETS_AND_LIFE.md

[e-agents]: https://github.com/ArndRosemeier/Engine/blob/f93a92c6e2cb05e28cf36e64d6d31aa066d7cd2c/AGENTS.md
[e-tool]: https://github.com/ArndRosemeier/Engine/blob/f93a92c6e2cb05e28cf36e64d6d31aa066d7cd2c/tools/frame_capture.py
[e-capture]: https://github.com/ArndRosemeier/Engine/blob/f93a92c6e2cb05e28cf36e64d6d31aa066d7cd2c/engine/src/frame_capture.rs
[e-app]: https://github.com/ArndRosemeier/Engine/blob/f93a92c6e2cb05e28cf36e64d6d31aa066d7cd2c/engine/src/app.rs#L838-L917
[e-stats]: https://github.com/ArndRosemeier/Engine/blob/f93a92c6e2cb05e28cf36e64d6d31aa066d7cd2c/engine/src/frame_clock.rs#L109-L156

[e-town]: https://github.com/ArndRosemeier/Engine/blob/f293ea911d2240299f8e8ed4c6cc0f7de15e0bec/engine/src/settlement/draw.rs#L895
[e-census]: https://github.com/ArndRosemeier/Engine/blob/f293ea911d2240299f8e8ed4c6cc0f7de15e0bec/engine/src/census.rs
[e-patches]: https://github.com/ArndRosemeier/Engine/blob/f293ea911d2240299f8e8ed4c6cc0f7de15e0bec/third_party/README.md
[e-lod]: https://github.com/ArndRosemeier/Engine/blob/f293ea911d2240299f8e8ed4c6cc0f7de15e0bec/engine/src/world_lod_residency.rs
[e-churn]: https://github.com/ArndRosemeier/Engine/blob/f293ea911d2240299f8e8ed4c6cc0f7de15e0bec/examples/town_churn/src/main.rs
[e-workers]: https://github.com/ArndRosemeier/Engine/blob/f293ea911d2240299f8e8ed4c6cc0f7de15e0bec/engine/src/parallel.rs#L29
[e-stream]: https://github.com/ArndRosemeier/Engine/blob/f293ea911d2240299f8e8ed4c6cc0f7de15e0bec/engine/src/stream.rs#L1944-L1974
[e-handover]: https://github.com/ArndRosemeier/Engine/blob/f293ea911d2240299f8e8ed4c6cc0f7de15e0bec/engine/src/settlement/draw.rs#L1000-L1035

[e-draw]: https://github.com/ArndRosemeier/Engine/blob/9db84b29214dff65f5127c051b3ca34c3817b608/CHANGELOG.md#L1100
[e-shadow]: https://github.com/ArndRosemeier/Engine/blob/9db84b29214dff65f5127c051b3ca34c3817b608/CHANGELOG.md#L374
