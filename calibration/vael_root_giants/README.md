# The wood of giants round Vael-Root

Arnd (2026-12-27): the dense wood round Vael-Root cost too many frames. "Make fewer but giant trees,
half as high as the giant trees maybe and spread wider." The city's own trees are 140 to 179 m high;
the wood's are about 75 m, 60 m from trunk to trunk, with a few young maples, birches and oaks
between. Recipe: `scatter.giants` in `data/world/veridia/biomes/vael_root_the_golden_canopy.json`.

- `concept/`: drawn from the description alone before anything was built (`meta/muse-image-2`, 16:9).
- `reference/`: our own frames painted over (same model, the frame given as `--ref`).
- `shots/`: the same cameras before (Solvane 0.979) and after.

## What the concept views teach

A few fluted trunks with buttress roots frame the foreground and go back into golden haze. The crowns
close high overhead, with gaps the sun comes through. The floor is open: moss, fallen gold, ferns, mossy
stones by the roots. A few small maples and birches show how large the rest is. From above every crown
is a dome of its own with a dark, misty gap round it.

The prompt: "Fantasy game environment, third-person game camera at eye height, realistic just below
photoreal, no people, no text. The Golden Canopy: an ancient sylvan forest of few but giant broadleaf
trees, each about 75 metres tall with a trunk 9 metres thick, fluted buttress roots, and very wide
spreading crowns of golden and amber leaves that touch high overhead. The trees stand far apart, 50 to 60
metres from trunk to trunk, so the forest floor is open like a cathedral: moss, fallen gold leaves, ferns,
a few small young maples and birches, mossy stones." and a sentence for the road, the hall of trunks and
the view from above.

## Look at it

    CONT_VIEW=shot_list CONT_HOUR=10 CONT_HERO_FRAMES=16 ENGINE_WIDTH=960 ENGINE_HEIGHT=540
    CONT_SHOTS="7300,-1050,2.0,7380,-1030,8;7420,-990,2.0,7340,-1040,14;7120,-1000,95,7500,-1090,20;7540,-1226,2.0,7580,-1212,3.5"

in the scene `calibration/continent`: twice in the wood, over it, and at Vael-Root's gate. The first
view needs about sixty frames until its ground is there (name it four times). About a minute for 16
frames in the cloud. The tree alone, in seconds: Engine's `ENGINE_VEG_STAND=Giants` in `examples/vegetation`.

## The paint-over

`reference/hall.jpg` and `reference/boulder.jpg` repaint `shots/hall-after.jpg` and `shots/boulder-after.jpg`
(an earlier pass of them), by `meta/muse-image-2`: "Repaint this same game frame, same camera, keep every
shape and every trunk where it is. An ancient sylvan forest of giant golden broadleaf trees 75 metres tall
with fluted buttress roots and very wide crowns, autumn gold and amber leaves, ferns and moss, thick fallen
leaves on the ground, soft sunbeams in golden haze, dappled light, a few small maples and oaks between.
Realistic just below photoreal, rich detail in bark, leaves and ground, no people, no text."

## What it costs

Drawing time of a frame in the cloud (software renderer, 960 x 540; the ratio is what counts):

| Place | Dense wood | Giants | |
| --- | --- | --- | --- |
| hall | 3461 ms | 2465 ms | 29 % less |
| boulder | 4122 ms | 2527 ms | 39 % less |
| above | 2788 ms | 2306 ms | 17 % less |
| gate | 3045 ms | 2277 ms | 25 % less |

What stays on the card round the hall went from 16.0 to about 5 million triangles. After the wood itself,
the far bushes and the far mossed chestnuts were the largest part (cheaper since Engine 0.617).
