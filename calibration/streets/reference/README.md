# The same three streets at walking height

![Three Engine frontages before and after the street pass](comparison.png)

Open a sheet for the approach, reverse view and the roof from above.
Each sheet contains the actual Engine renders. The paint-over below is a design reference.

[Cinderwick](cinderwick.jpg) · [Grom-Vash](grom-vash.jpg) · [Verdant Landing](verdant-landing.jpg) · [Morning and afternoon](afternoon.jpg)

Use [the concept](../concept/README.md) to judge the supports and the shapes
above the openings. The review uses Engine 0.408 with the Solvane town recipes
for `cinderwick`, `grom_vash` and `verdant_landing`. The point of the study
is to hold the plan fixed while the street architecture changes. These are
controlled street samples, without a population or the surrounding town.

## Camera and street

* Start with a cottage at the origin facing negative Z. Use a TownSite from
  each settlement with flat ground, a one-storey 8 × 6.4 m cottage from
  `make_building`, RNG seed 18, building seed 6, 3.65 m storeys and no hoist.
  Grom-Vash uses a flat watch roof. Set the neighbours at local X = ±9 m
  and Z = 0.8 m. The left has seed 13, the two-storey right has seed 32.
* Use the settlement's `Styles` for shape and preparation. Split the detailed
  building mesh by material and draw it with `engine_mesh` at age 0.28. Use
  a blockwork floor. Use Suncoast Downs light at 10.4 h, a 48 degree lens,
  1072 × 600, high quality and five frames per view at 0.05 s.
* For the approach look from (-3.3, 1.67, -12.1) at (0, 2.52, -2.8).
  Turn back from (8.7, 1.67, -8.6) towards (0, 2.45, -3). Check the roof
  and adjacent plot from (-6, 7.8, -16.3) looking at (0, 2.8, 0).

## Checks when changing the generator

Compare an attached workshop with a blind wall, a narrow fort room and an
open arcade. On stairs, keep the lower copper tank out of the side flight.
Trace the pipe to the rooftop kettle. Preserve the silhouette of the hide
when looking up from below. Follow the inlay down the face of the battered
stone. A shoulder or tie must stay within the pier when a doorway shifts.
Run `towns::architecture::` and the town route tests after changing profiles.

## Paint-over

[Original frames](approach.png) and [paint-over target](paintover.png).
OpenAI ImageGen with the three approach views from Solvane 0.575 stacked
top to bottom. In the first revision the morning backlight swallowed the
canopy edge. Check the shadows from below the hide and the contrast of the
bright inlay against deeper stone. The target shows more accumulated wear
and workshop clutter than these shared building parts can supply.

### Prompt

Repaint this exact three-strip Engine contact sheet as attainable realistic fantasy game architecture in Solvane. Keep all three horizontal panels vertically stacked, same camera, scale and exact silhouette of the three houses in each frame, leave all windows and doors in the same locations. Keep the surroundings spare, no people, no text. Top: Cinderwick goblin workshops. Rich ochre plaster, weathered teal structural beams with copper connections, return pipes curving from the rooftop still down to a round copper pressure vessel beside the door, a gauge, patchwork teal and saffron awnings with loose tabs dipping over the window and workbench, lamp. Middle: Grom-Vash orcs. Heavy red volcanic rubble wall, blackened timber battlements, wide oxblood hide awning with a deeply scalloped hanging front silhouette like three bat wings above the door and window pulled tight between thick diagonal rope-lashed timber uprights with broad feet. Lower: Verdant Landing. Monumental tropical drakeborn stepped stone architecture, battered basalt trapezoidal piers supporting the projecting stone cornice between windows and doors, stepped bronze inlays on each support, running band of turquoise ceramic and bronze across the eaves. Realistic material texture and shadows with readable daylight front lighting. Preserve existing layout, avoid excessive complexity.
