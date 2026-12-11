# River shallows: near-white patches on the Valen by Valenport

Release verify runs (Windows, real GPU), 1600x900 rendered at 2000x1125 by the scaler and saved
here as 1600 px JPEG at quality 85. Env for every run: `ENGINE_VERIFY=<dir>`, `SOLVANE_DEMO=0`,
`SOLVANE_MUTE=1`, `ENGINE_WIDTH=1600`, `ENGINE_HEIGHT=900`, `ENGINE_VERIFY_FRAMES=600`,
`ENGINE_VERIFY_SHOTS=300,590` unless noted. `-fNNN` is the frame number. `crop2x` is a 2x
enlargement of the worst whitened part of frame 590.

## Older runs (commit 23ec951, the branch before 0.292)

- `old-swimming-in-shallows-*`: `SOLVANE_AT=-2400,-620,180`. The player swims in the river.
- `old-bank-grazing-*`: `SOLVANE_AT=-2425,-585,180`. On the bank strip outside the wall, looking north over the river.
- `old-river-south-bank-*`: `SOLVANE_AT=-2400,-660,0 SOLVANE_VIEW=0,-15`. Looking south at the town bank.
- `old-river-north-bank-*`: `SOLVANE_AT=-2339,-712,0 SOLVANE_VIEW=0,-15`. Looking south; only a thin white streak on the far bank.

## New runs (main 2ef7560, 0.292)

- `new-down-afternoon-*`: `SOLVANE_AT=-2339,-712,0 SOLVANE_VIEW=0,-35`. Looking down on the shallows from close; no white patches.
- `new-down-noon-*`: the same with `SOLVANE_HOUR=12`; no white patches.
- `new-down-long-f1190.jpg`: the same as the afternoon run with `ENGINE_VERIFY_FRAMES=1200`; still no white at frame 1190.
- `new-bank-grazing-f150/300/450/590`: `SOLVANE_AT=-2425,-585,180`, `ENGINE_VERIFY_SHOTS=150,300,450,590`. The patches grow over time.

## What the shots show

- The white grows with time. At frame 150 only a thin white rim lies along the water's edge. By frame 590 it covers most of the visible river, including deep water where the player swims.
- It shows only at low, grazing view angles. Looking down from close at the same shore, at afternoon or noon, it never appears, even after 1200 frames.
- It is soft, solid, flat white, with sharp-edged dark teal holes and streaks stretched along the view direction. It is not lacy foam.
- It behaves like a view-dependent or accumulating screen effect (reflection or temporal history), not like a texture on the riverbed. The riverbed under it is ordinary brown and grey pebbles, not pale limestone.
