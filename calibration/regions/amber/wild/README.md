# The wild places of the Amber Riverlands

Three sights off the road: the Thursday Coach, the Barefoot Line and the Orchard of Roots
([docs/overland/the_amber_riverlands.md](../../../../docs/overland/the_amber_riverlands.md)).

## Concept views (`concept/`)

From the description alone, with `meta/muse-image-2` through OpenRouter, a game camera at eye height, late golden light. For the
composition, not as a plan.

| Picture | Asked for | What it teaches |
| --- | --- | --- |
| `boot_oak.webp` | Dozens of worn boots tied by their laces to ropes under an old oak in a golden meadow, crimson rags between them | The boots are the sight, so they hang at eye height and in a row; crimson is the only strong colour |
| `drowned_coach.webp` | A black and gold mail coach half sunk in the reedy shallows of a slow river, drag marks on the bank, letters in the mud | It leans; the reeds stand in front of it as well as behind; the bank is torn open and littered |
| `pulled_orchard.webp` | An orchard whose trees are stuck in the ground upside down with their roots in the air, holes, crushed baskets, a giant's footprint, a broken field wall | One upright tree beside the others tells the joke; every tree has its heap of earth; the holes lie apart from the trees |

## The models

`prop_boot_line` and `prop_boot_heap`: AssetGenerator, `tools/props/barefoot_line.py`. `prop_drowned_coach` and `prop_upturned_tree`:
fal Hunyuan3D from a picture, `assets/sources/<id>/` there.

## Paint-overs (`reference/`)

`drowned_coach`, `barefoot_line` and `pulled_orchard` repaint the game's own frames of 2026-12-31 (hours 16 and 17, `calibration/continent`,
`CONT_VIEW=shot_list`), with `meta/muse-image-2` and the frame as `--ref`: "Repaint this same frame, same camera, keep every shape in its
place", asking for a torn bank with drag marks and letters, for loose boots, straw and scraps round the ropes, and for clods, holes, apples and
one giant footprint in the orchard.

What they still have that the game does not: letters in the grass, a torn and muddy bank by the coach, scraps of red cloth on the ground under
the ropes, apples in the trees and the print of a bare foot as long as a cart.
