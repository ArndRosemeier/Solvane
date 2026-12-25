# Solkara houses

Original concept views from the built-in image generator, 16 December 2026.
Both use text alone. They guide the houses. The game keeps its streets and shoreline.

## Street

Prompt — Pedestrian view down a sunlit stepped residential lane towards the sea.
An Obsidian house on the left has dark sloping basalt piers, a bronze door
and narrow glowing windows. A Gold lamp workshop on the right has red stone,
an open arcade, flowers and pierced brass over the windows. Give both houses
a humped roof of oxblood ceramic scales with a line of swept fins and paired
horns. Grounded fantasy RPG environment art, late afternoon.

Keep a strong contrast between closed dark homes and open warm workshops.
Follow the actual openings with frames and lattice. Keep the walking line clear.

## Skyline

Prompt — Across the roofs of the volcanic island town from an elevated bridge.
Show low red scale roofs in tiers with decreasing swept dorsal fins along the
ridges. Single out two or three greater halls with paired bronze horns.
Basalt and red stone, green terraces, a bright blue sea, steam from baths,
sunny afternoon, painterly fantasy game environment.

Keep the crest at both mesh distances. Reserve the horns for major buildings
so the street still has a hierarchy. Break up the scales near the player.

## The First Flame's Run (lava beside the stair, 2026-12-25)

`lava-stair.jpg`, `lava-bridge.jpg` and `lava-sea.jpg` were drawn with Meta Muse Image 2 from a description alone: a
raised channel of black basalt bound in bronze beside the red stair, falls from reach to reach, a small red bridge, and
a dragon's mouth that pours into the sea at dusk. What they teach:

- The channel is a wall one looks over, not a ditch: the lava lies at chest height and lights what stands beside it.
- Black, bronze and red only. The glow is the brightest thing in the view, so nothing else is.
- Every step down is a fall between two pillars. A long level channel is dull.
- The end is the landmark: one great head over the shore, and steam as tall as the cliff.

Built by `game/src/towns/landmarks/lava_run.rs` from `data/world/veridia/lava_runs.json`. To shoot it, use the
`continent` scene with `CONT_FROM=solkara_landing CONT_TO=solkara CONT_VIEW=shot_list`, and `CONT_SHOTS` round
(-1272, 4360) and (-1296, 4302).
