# River shallows: after the river-mouth grade (b632718)

Release verify runs of `claude/river-mouth-grade` at b632718, muted, `SOLVANE_DEMO=0`,
1600x900 asked (the screen's 125 % scale shot them at 2000x1125; scaled down to 1600 px, JPEG q85),
600 frames each. All three runs passed with no problems in report.json, and the game started past world life.

| File | Run | What it shows |
|---|---|---|
| `1-white-spot-shot-150.jpg`, `-590.jpg` | `SOLVANE_AT=-2425,-585,180` | The spot where the white grew over the river. The town is now lower here, so this spot is inside the town wall and the camera faces the wall: no river in view. Frames 150 and 590 are the same. |
| `2-north-bank-shot-300.jpg`, `-590.jpg` | `SOLVANE_AT=-2339,-712,0 SOLVANE_VIEW=0,-15` | River from the north bank, the town wall across it. Calm, clear water, no white sheet. The far bank is a bare red/grey cut of 2-3 m under the wall. |
| `3-mouth-shot-590.jpg` | `SOLVANE_AT=-2520,-640,90 SOLVANE_VIEW=0,-15` | The player stands in the river near the mouth, looking upstream (east) along the wall. Calm water, only a thin foam line at the bank. The left (north) bank is a tall cobbled cliff of several metres; a black shape cuts into the top of the frame. |

Not run: the Valenport market start and the view inside the wall by the river (runs on Arnd's PC are kept to a minimum).
