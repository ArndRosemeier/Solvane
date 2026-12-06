# Broken Aqueduct: reference paint-overs

Arnd (2026-12-06, playing 0.045): "the aqueduct stones are still flat textures with nothing on it".
Frames are from `calibration/patch` (Engine 0.108, Solvane 0.045):

| Frame | Camera | Paint-over |
| --- | --- | --- |
| `frame-pier.png` | `PATCH_EYE="-296,168,1.7" PATCH_LOOK="-308,190,5"`: under the arches | `paint-pier.webp` |
| `frame-side.png` | `PATCH_EYE="-260,120,1.7" PATCH_LOOK="-300,190,8"`: the spans side-on | `paint-side.webp` |

Model: `meta/muse-image` (OpenRouter), `--ref` the frame, 16:9. Prompt (both):

> Repaint this same frame: same camera, keep every shape and the composition exactly (the aqueduct's piers, arches and deck where they are, the hills, the trees). Make it a high-end current game screenshot, realism just below photoreal, warm late-afternoon Mediterranean light. The aqueduct is six centuries old Roman-style work of pale limestone: individual cut blocks with deep weathered joints, chipped and rounded edges, some blocks missing or cracked, dark rain streaks running down under the impost ledges and the deck, crusts of grey and yellow lichen, moss in the joints and on the ledges, ivy climbing one pier and hanging from the deck, small shrubs and grass rooted on top of the deck, fallen blocks and rubble at the foot of the piers half sunk in grass, nettles and long grass around the pier bases. No people, no text.

Work list (the difference):
1. Blocks in relief: every block its own, chamfered and chipped, joints deep and dark, some proud, some missing (now a flat photo texture).
2. Dark rain streaks under the impost ledges and the deck; lichen crusts; moss on ledges and in joints.
3. Ivy climbing a pier and hanging in curtains from the arch soffits and deck.
4. Shrubs and grass rooted along the top of the deck.
5. Fallen blocks and rubble at the foot of the piers, half sunk in grass.
6. Nettles, ferns and long grass round the pier bases (grass variety pass).
