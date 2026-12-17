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
