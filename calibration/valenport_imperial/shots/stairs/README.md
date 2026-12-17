# Door steps along the house walls (2026-12-17)

Arnd's screenshot of this lane showed tall door flights standing up to 5 m straight out into
the street. With the `harbour_wards` palette (`wall_stairs`) flights of five steps or more run
along the house fronts to a landing at the door (Engine 0.404, `Culture::wall_stairs`).

Cloud shots (`calibration/continent`, `CONT_VIEW=shot_list CONT_HOUR=11`, 1376x768, software
renderer), eye and focus as x, z, height over ground:

| shot | camera |
|---|---|
| lane-1 | -2198,-462,2.2 -> -2170,-457,1.5 (the lane of the screenshot, towards the east gate) |
| lane-2 | -2150,-451,2.2 -> -2180,-458,1.5 (the same lane from the gate) |
| lane-3 | -2386,-604,2.2 -> -2360,-611,1.5 (arcaded row by the south wall) |

In the plan 43 of 235 houses have such a flight, and none is left that runs straight out with
five steps or more (slow test `valenport_keeps_its_giants_and_its_streets` prints and checks
both). The old stone's piers and columns keep 0.8 m clear of every flight.
