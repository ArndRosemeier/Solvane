# Valenport, the eroding imperial city: paint-over targets (step 2)

Each picture repaints one frame of `../baseline/` (Solvane 0.548, PyrionDesktop, 2026-12-17) from the same
camera. Meta Muse (`meta/muse-image-2` through OpenRouter, `--ref` the frame, seed 7, 16:9). A target, not a
spec: check it against play (streets stay clear) before chasing it.

| Target | Frame | Camera |
| --- | --- | --- |
| `po-sea.webp` | `tour-115.jpg` | `SOLVANE_TOUR=-2744,17,-705,-2483,38,-520`, hour 16.5 |
| `po-air.webp` | `tour-175.jpg` | `SOLVANE_TOUR=-2760,170,-800,-2450,10,-520`, hour 16.5 |
| `po-street.webp` | `walk-900.jpg` | `SOLVANE_DEMO=harbour` from `valenport:market`, frame 900, hour 11 |
| `po-market.webp` | `walk-300.jpg` | same walk, frame 300 |
| `po-quay.webp` | `walk-2200.jpg` | same walk, frame 2200 |

All runs: `SOLVANE_SHOT=landscape SOLVANE_CLOCK=stop SOLVANE_WEATHER=clear`, 1600x900. The tour run also
holds `-2180,150,-280,-2450,10,-520` (frame 235), `-2430,10,-515,-2422,22,-472` (295) and
`-2450,260,-330,-2450,0,-540` (355); repeat the first camera, the tunnel hides it.

## Prompt

Shared opening: "Repaint this same game frame: same camera, same horizon, keep every existing shape, building,
wall, road, ship and the player where it is. Realistic high-end game graphics, salt-weathered ivory limestone,
dark rain streaks under ledges, missing blocks, plants rooted in joints, fine material detail everywhere, same
time of day. No text, no UI. Add the remains of a far older and far grander imperial city that the town now
lives in, built of huge pale limestone blocks in courses over a metre high, three times taller than the houses,
eroding:" followed by the view's own list (aqueduct above the roofs with fallen and shored bays; giant columns
along the port street, some snapped, some joined by a beam, one fallen in drums; a triumphal arch where the
port street leaves the market; two colossal emperor statues at the ends of the quay, one broken at the waist
with its head in the bay; a larger cracked dome under scaffolding).

## Work list (the difference between frame and target)

1. The Long Aqueduct: two tiers of arches above the roofs across the whole town; fallen bays, timber shoring,
   plants on ledges, stains under the channel.
2. The Sea Road colonnade: columns of 30 m on plinths in the verge of the port street; snapped ones, a pair
   under a beam, fallen drums in the grass.
3. The arch where the port street leaves the market.
4. The colossi at the quay's ends on stepped plinths; the broken one's head in the shallows.
5. A larger cracked dome with scaffolding.
6. The town wall and gate: stains, ivy, fallen blocks at the foot (the targets age them a lot).
7. Houses: worn plaster, stalls, pots (in every target, but the monuments come first).

## Second pass (2026-12-17): Rotunda, Sea Gate, old wall

`po-harbour2.webp` repaints `shots/pass2/harbour-air.jpg` (the `continent` calibration program, release,
`CONT_VIEW=shot_list CONT_HOUR=16.5`, 1376x768, camera `-2700,-680,45` looking at `-2590,-530,10`: eye, eye
height over the ground, target, target height). Same model (`meta/muse-image-2`), prompt: "Repaint this same
frame as a finished high-end video game screenshot: same camera, same composition, keep every shape and every
building exactly where it is. An old harbour town built inside the ruins of a far older, far grander imperial
city: the giant ruined sea gate arch over the port street, the tall broken columns, the round rotunda with its
cracked verdigris copper dome, the broken aqueduct behind, the spire, the town wall, the quay, the ship, the
broken colossus in the foreground. Make the old stone pale weathered ivory limestone in huge blocks with dark
rain streaks, missing blocks, moss, ivy and small trees growing from ledges; make the town houses lived-in
plaster with terracotta roofs; rich detailed ground with paving, grass, rubble and fallen blocks. Realism just
below photographic, clearly game graphics, warm late afternoon light, sea haze, no text."

The target keeps the layout as built, so the monuments' places and sizes hold. What it has that the frame
lacks:

1. The dome's copper is old: dull grey-green, even, over nearly the whole shell. Done after this picture
   (was bright green on three quarters of the stones).
2. Ivy over the gate's piers and the wall stumps, shrubs at every foot. Partly done (ivy on both piers).
3. Dark streaks down every old face, and a warmer, dirtier stone. Open: the old stone still reads clean
   and pale from the air.
4. The sand outside the wall carries scrub, tufts and stones; ours is a bare sheet (the region's ground,
   not the town's).
5. Today's wall is stained and has plants on its top (item 6 of the first list, still open: Engine weathers
   town walls close to its maximum already).
