# The sights of the Steam-Vent Valleys

The Mammoth Graveyard, the Small Kettles and the Still Hollow (`data/world/veridia/pockets.json`).

- `concept/`: drawn from the words alone before anything was built (`meta/muse-image-2`, 2026-12-31). They taught: skulls lie between whole skeletons, near and far, never in a heap; the kettles
  stand apart from each other with the pools between them, and the cart is in front; the hollow is quiet, one thing in the middle and the dead a few steps round it.
- `shots/*_first.jpg`: the first pass. `reference/*_paintover.jpg`: the same frames painted over ("Repaint this same frame of a realistic fantasy game: same camera, same light, keep
  every large shape where it is ...", then what the place is). The difference made the list: grey wet ground instead of red earth (the paint `sinter`), tusks lying
  with their skulls instead of standing alone, a larger cart with its gears round it, the dead closer to the sledge.
- `shots/*.jpg`: as it is in the game.
- The skull is AssetGenerator's `prop_mammoth_skull`; the hinds and the fox are the last frames of the death clips of the game's own animals.

To shoot them: `CONT_VIEW=shot_list CONT_FROM=sulfur_basin CONT_TO=small_kettles CONT_VENTS=22,30.5,21,30.5 CONT_SHOTS="3434,-4852,2.2,3451,-4871,0.5;3147,-5131,4.2,3150,-5098,0;4073,-5236,2.6,4091,-5250,0.2;3121,-5110,2.2,3140,-5103,0.2"
CONT_HOUR=15.5 CONT_HERO_FRAMES=40 SOLVANE_MUTE=1 python3 ../Engine/tools/verify.py continent --manifest-path Cargo.toml --width 1376 --height 768 --frames 160 --shots 40,80,120,160`.

Not reached: the orange crust at the water (tinted slabs looked like bricks), puddles in the painted mud, and vapour that drifts in the hollow between two breaths.
