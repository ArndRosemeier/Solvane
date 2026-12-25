# Solkara house study

[Street paint-over](street.png) made with the built-in OpenAI image generator on 16 December 2026.
The input was the full-row street view from the Engine village example at de268e8
with the crested style enabled. The village isolates the architecture. The island
has its own streets, vegetation and terrain.

## Reproduce the input

Run Engine's `python3 tools/verify.py village --debug --width 1440 --height 900 --frames 12`
with these settings on software Vulkan. For the coastal control, change
`VILLAGE_CULTURE` to `coastal`.

```
VILLAGE_SEED=3 VILLAGE_SIZE=2 VILLAGE_HOUR=15.5 VILLAGE_VIEW=street
VILLAGE_GROUND=plain VILLAGE_FARMLAND=0 VILLAGE_PEOPLE=0 VILLAGE_INTERIORS=0
VILLAGE_CULTURE=crested VILLAGE_EYE=12,14.6,-14 VILLAGE_AT=44,16.9,-23
ENGINE_FIXED_DT=0.033333333 ENGINE_SHADOW_MAP=2048
```

For the raised view use eye `21,23,-12` and target `46,16.5,-22`.
For the harbour skyline use eye `45,22,115` and target `0,11,10`.

## Prompt

Repaint this same frame, same camera, keep every shape and opening in the same position,
including the road, roofs, windows and chimneys. This is a material and architectural
detail study for Solkara, a sunny Dragonkin town. Grounded high fantasy game art. Keep
the three houses quite different. Near left cottage and dark house at right use deep
volcanic charcoal cut blocks, battered angular stone corner piers, rubbed bronze doorway
and a proud horned triangular gable trim. The tall house in the centre has red weathered
sunstone ashlar, four windows upstairs with thin diamond brass screens, one bronze door,
a band of inset golden chevrons beneath the eaves. All have sweeping crimson dorsal fins
on oxblood ceramic scales with bronze ridgeline and edge detailing, modest paired curved
horn tips framing the gable on the small left home. Realistic material relief, aged rain
streaks, chips, cracks, ancient fitted seams, subtle ivy and flower pots. Do not change
the setting, camera perspective, silhouette of buildings or number and position of
windows, stairs, doors or houses. Keep empty grass, sky, road exactly as shown. No
figures, no
text.

## What changed after comparison

- The first three façades were almost identical. Tall houses with the eave facing the street now favour sunstone. Dark gables use courses of blockwork.
- The pale painted doors drew the eye. Use warm wood and bronze around the actual doorway. Keep the swing clear.
- Put a swept emblem in the gable, edge the roofs, and finish the street corners. Fit these details to the window heads and the hoist.
- Vary spacing along the ridge and taper to a single tip. Reserve the largest swept horns for inns and halls. Keep the finer overlays in the near mesh.

## The First Flame's Run

`lava-wall.jpg` and `lava-sea.jpg` are paint-overs of our own frames from the `continent` scene (10 o'clock, 2026-12-25)
with Meta Muse Image 2: "Repaint this same frame as finished concept art for a fantasy game, same camera, keep every
shape where it is", asking for chipped edges, soot over the windows, scorched soil and cinders along the wall, tarnish
on the bronze, and a tall column of steam at the sea.
