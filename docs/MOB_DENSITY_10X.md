# Case study: 10x overland mob density

2026-12-18 · for Arnd · live copy: [Claude Doc](https://claude.ai/artifact/Cf5znuYMe6gj7HLuc3xnnn)

## Summary

Ten times more overland mobs is feasible and cheap, about 1 to 2 ms more per frame on PyrionDesktop. That holds if mobs away from players stay static and only the mobs near a player get full bodies. As the code stands on Solvane 0.585, simply raising the density data would not work. Two parts break outright, and busy spots would run two to three times slower.

The recommended route has three parts:

1. Fix the two costs that grow with the total number of mobs in the world: the threat table and the co-op send loop.
2. Give full animated bodies only to mobs within about 100 m of a player. Today that circle is 220 m.
3. Show every other mob as a frozen, instanced crowd figure until a player comes near.

All numbers here are estimates from the code, the world planner and earlier PC logs. Nothing was measured at 10x.

## The goal

The overland should feel inhabited and dangerous: a traveller meets life often, and wanders into trouble now and then. Veridia is being redesigned with many more pockets, and today a player can travel a long time without seeing a mob.

The aim is more mobs present in the world, not bigger fights. Arnd’s terms (2026-12-17):

- More mobs are there, but no more of them fight a player at once.
- Mobs away from players may be completely static: no walking, no camp life, no AI.

## How mobs work today

The world plan holds 2,939 mobs in 1,588 camps, and only those within 220 m of a player are alive and drawn as full bodies. Every planned mob exists in the host’s fight from the start of play. A camp wakes when a player comes within 220 m (`WAKE_M`) and goes back to sleep once no player is within 300 m (`SLEEP_M`). A sleeping camp’s mobs are “dozing”: laid dead in the fight, with no body in the world.

Mobs show in three tiers:

| Tier | Distance from a player | What it costs |
| --- | --- | --- |
| Full body | 0 to 220 m | Animated skinned body, AI, walking on the land, name label, shadows |
| Far body | 220 to 700 m | Engine crowd agent: one instanced draw per creature kind, simplified mesh, no AI |
| Not shown | past 700 m | Nothing drawn; still a laid-dead unit in the fight |

Counts from the world planner on main (camps by kind: 1,025 patrols, 523 packs, 40 sites):

| Where the player stands | Mobs within 220 m: median | p90 | p99 |
| --- | --- | --- | --- |
| Open land (away from start towns) | 9 | 28 | 46 |
| Anywhere near a camp | 14 | 35 | 49 |
| Starter rings round start towns | up to 42 to 56 at the busiest spot |  |  |

The starter rings hold 648 camps and 692 mobs; open land holds 940 camps and 2,247 mobs. On average 130 sleeping mobs lie within 700 m of a player and show as far bodies.

## Costs at 10x

At 10x the world holds about 29,000 mobs, and 90 to 500 of them would be awake within 220 m of a player. The costs fall into two groups: those that grow with every mob in the world, asleep or not, and those that grow with the awake bodies near a player.

### Costs that grow with the total: two blockers

| Cost | Where in the code | Today (\~3,000 units) | At 10x (\~29,000 units) |
| --- | --- | --- | --- |
| Threat table: every unit keeps a threat number for every other unit, and adding a unit resizes all of them | `rules/src/fight.rs`, `Unit.threat: Vec<f32>`, `add_unit` | \~40 MB, unnoticed | \~3.4 GB of RAM, and several seconds more loading (work grows with the square of the count) |
| Co-op host send loop: every tick (20 a second) the host builds a fresh copy of every unit to see what changed, dozing ones too | `game/src/host_net.rs`, `Publisher::tick` | \~1 to 3 ms per tick | \~10 to 30 ms per tick: the host stutters |
| Co-op join snapshot: a joining guest gets every unit in the world | `Publisher::snapshot` | \~0.5 to 1 MB | \~5 to 10 MB of JSON |

Smaller costs in the same group, a millisecond or two at 10x:

- The game’s `mobs` step walks every mob every frame, dozing ones included (`play_loop.rs`).
- `life_tick` rewrites every dozing mob’s camp life each tick (`host_life.rs`).
- The social pull in `notice()` scans all mobs once per mob in a fight (`host.rs`).
- `feud_notice` checks all pairs of awake faction mobs. This is fine at today’s counts, but grows with the square of the awake count.

### Costs that grow with awake bodies

These apply to every mob within the full-body circle. The estimates assume 10x mobs in today’s 220 m circle (median 90 to 140, busy spots 300 to 500 bodies).

| Cost | Today’s measure (PyrionDesktop) | Added at 10x, 220 m circle |
| --- | --- | --- |
| Animation on the game thread (state graph, clocks, poses; no slower updates for far bodies) | \~11 µs per animated body (1.1 to 1.3 ms for 105 bodies) | +1.5 to 6 ms |
| Mob step per body (walking round solids, ground height, place, report, anim values) | not measured separately | +1 to 5 ms (estimate) |
| Drawing: one draw per part per pass (prepass, main, 2 to 3 shadow cascades) per body | not measured separately | +10 ms or more on the drawing thread (estimate) |
| GPU memory: two skinned vertex buffers per body | \~1 to 3 MB per body | +0.5 to 1.5 GB (the laptop has 8 GB, already tight in towns) |
| Spawning a body (body, anim graph, held meshes, first materials) | \~1.7 ms, one body per frame | Arriving somewhere busy takes several seconds to fill in |

The network cost also grows: units within 120 m are sent every tick when they change. At 10x that is roughly 100 to 200 KB/s per guest.

## Mitigations

The two fixes for total-scaling costs are required at any density increase. Shrinking the full-body circle is the cheapest large win.

| # | Mitigation | Removes | Where | Effort |
| --- | --- | --- | --- | --- |
| 1 | Sparse threat: each unit keeps only the units it actually has threat against | The 3.4 GB table and the slower loading | `rules` fight | Small |
| 2 | An index of awake mobs, plus a list of changed units for co-op; join snapshots carry only units near the guest | The per-tick send loop, the big snapshot, and loops over dozing mobs | `game` host, host\_net, play\_loop | Small to medium |
| 3 | Full bodies only within \~100 m of a player; beyond that a frozen crowd figure | \~80% of the full bodies (a 100 m circle is a fifth of a 220 m circle) | `host_sleep` distances, `far_life` | Small |
| 4 | Static far mobs: patrols and camp life stand still while asleep, so far figures need no updates | The last far-body upkeep | `host_patrol`, `far_life` | Small |
| 5 | A seamless wake: the crowd figure becomes the real mob at the same place and pose | Visible pop at \~100 m | `far_life`, `bodies` | Small to medium |
| 6 | Animation LOD: far full bodies update every 2nd to 4th frame, no foot IK past \~30 m | 30 to 60% of animation time | Engine `world_animation` | Medium |
| 7 | Crowd tier for awake mobs that are not fighting, full bodies only for fighters and the targeted | Most remaining full bodies, if fights grow larger | Engine crowds + Solvane | About a week |
| 8 | Batched skinned draws (one buffer, indirect multi-draw) | Per-body draw overhead | Engine renderer | Large |

Numbers 1 to 5 cover the goal of more mobs present with no bigger fights. Numbers 6 to 8 are only needed if fights themselves get crowded.

Engine crowds already swap their nearest agents to full characters (`World::tick_crowds`). Skinning already skips bodies whose pose does not change.

## Recommended plan and expected cost

Do mitigations 1 to 5, then raise the density data. The result should cost about 1 to 2 ms more per frame on PyrionDesktop at 10x.

1. Sparse threat table, with a fast test that adds 30,000 units within the test budget.
2. Awake index and changed-unit co-op publishing; near-only join snapshots.
3. Full-body circle from 220 m down to \~100 m; far crowd figures from 100 to 700 m.
4. Sleeping patrols and camp life stand still.
5. Seamless hand-over from crowd figure to real mob.
6. Raise the density in the region and pocket life data (`per_km2`, pocket life lines) in steps of 2x, 5x and 10x, checking `hitch.log` and the report’s awake counts at each step.

Expected numbers at 10x with this plan:

| Measure | Today | 10x with the plan |
| --- | --- | --- |
| Mobs in the world | 2,939 | \~29,000 |
| Full bodies near a player, open land median | 9 | \~20 (10x density in a circle a fifth the size) |
| Full bodies near a player, busy spot | \~50 | \~100 |
| Far crowd figures within 700 m, average | \~130 | \~1,300 (instanced, static) |
| Host RAM for the fight | \~50 MB | \~150 MB |
| Frame time on PyrionDesktop | today’s | +1 to 2 ms (estimate) |

Risks to check on a real run once built:

- GPU memory on the NIGHTSTAR laptop in towns, which is already near its 8 GB budget.
- How the frozen figures read at 100 to 220 m. They need a natural idle pose, not a T-pose or a frozen stride.
- Gameplay: denser camps mean more accidental pulls through social linking. Tuning `link_radius` and aggro radii is a design call.

## Method and sources

No game was run for this study. Mob counts come from the world planner on Solvane main (0.585, Engine 0.413): `cargo run --release -p solvane_game --example world_camps`. Mobs within 220 m and 700 m were counted at 3,000 random points within 400 m of a camp, and at 2,000 open-land points at least 800 m from start-town rings. Patrols count at their route’s centre.

Per-body costs come from earlier PyrionDesktop logs:

- `C:\Projekte\_runs\mainthread-analysis.txt` and `mainthread2-A-analysis.txt` (2026-12-15): 105 animated bodies, `tick.animations` 1.1 to 1.3 ms.
- The 2026-12-17 render-thread work (Solvane 0.540): \~1.7 ms per spawned mob body; a camp of 8 waking made the drawing thread’s table rebuilds spike.
- The NIGHTSTAR laptop study (2026-12-11): GPU memory at Valenport near the 8 GB budget.

The code read covers the threat table (`rules/src/fight.rs`), co-op publishing (`game/src/host_net.rs`), sleep and wake (`game/src/host_sleep.rs`), far bodies (`game/src/far_life.rs`), the mob step (`game/src/play_loop.rs`), Engine animation (`engine/src/world_animation.rs`) and skinned drawing (`engine/src/render/skinned.rs`, `renderer_shadows.rs`).

The co-op send-loop times, the per-body draw cost and the mob-step cost are estimates from reading the code, not measurements. They should be measured before and after the fixes.
