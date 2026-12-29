# Far land that shows what grows on it

Arnd (2026-12-29): "The far regions look bare", and the far ground should be "looking like what actually is
there", not simply grassy.

What was wrong: blades end at 60 m, flowers at 50 to 70 m, bushes at 120 m. The ground wore the grass's colour to
90 m, then went back to bare paint, and from 265 m on every region had one and the same green.

Now the ground wears the grass and the region's own low plants all the way, seen at a slant as they are there, and
flat tufts (one card each, no shadows) stand on it from where the blades thin to 220 m. The plants come from the rules
that lay them (`Land::low_plants`), so a new recipe needs nothing more.

- `reference/`: paint-overs of the frames before (Muse, `meta/muse-image-2`, 16:9, the frame as reference picture).
  Prompt: "Repaint this same game frame, same camera, keep every shape, tree, bush and patch of ground where it is,
  same light and sky. Only the land beyond the near ground changes: from about fifty metres on, all the way to the
  horizon, it is covered as densely with what already grows close by. Sparse dry grass tufts, low grey-green and
  yellow scrub cushions, small wild flowers, seed heads, loose stones and patches of bare earth between them, ever
  finer and closer together with distance, so that no line shows where the near plants end and no slope looks like
  smooth bare paint."
- `shots/before-after.jpg`: the same places before and after.

Shoot it (about 2.5 minutes a view in the cloud):

    CONT_VIEW=shot_list CONT_HOUR=16.5 CONT_HERO_FRAMES=26 ENGINE_WIDTH=960 ENGINE_HEIGHT=540
    CONT_SHOTS="-1700,-660,4.0,-1560,-460,0.5;4100,-200,3.0,4250,-60,0.5"

The first is the land behind Valenport, the second the Bloodsteppe.
