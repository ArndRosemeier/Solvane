# Reference pictures for the game camera

Paint-overs of the game's own frames (pass 1, `calibration/game/shots/`), made by Meta Muse
(`meta/muse-image` through OpenRouter, 2026-12-06) with the Engine frame as the input picture.
Same camera, same hills, walls, trees, ruins and road, the player where it stands; only surfaces,
light, small dressing and the player's clothes are painted in. They are the targets for these
exact frames.

| File | Frame |
| --- | --- |
| `f80.jpg` | verify run frame 80: the start on the Valenport road, facing the Broken Aqueduct |
| `f400.jpg` | frame 400: running along the road between its walls |

Prompt (the same for both):

> Repaint this exact game screenshot as a finished, high-end real-time game frame (third-person
> RPG) of a temperate coastal chalk downland in late-afternoon sun (the Suncoast Downs of a grounded
> high-fantasy world). Keep the camera, the horizon, the shape of every hill, and every wall, tree,
> ruin, arch and the road exactly where they are, at the same size; keep the player character
> exactly where it is, same size and pose. Do not add buildings, mountains, sea or large new
> objects. Upgrade the surfaces, the light and the small dressing: the road becomes worn pale
> limestone flagstones with grass and moss in the joints; the yellow verges become mixed grass,
> wildflowers (poppies, cornflowers, yarrow) and chalky soil; dense real grass and ripe golden
> barley in the fields; the dry-stone walls get lichen, moss and grass at their feet; realistic
> tree foliage; warm low sunlight with long soft shadows and soft atmospheric haze in the
> distance. The character wears a traveller's clothes: a linen shirt, a leather jerkin and belt,
> trousers, boots, a short sword at the hip. Keep the thin compass strip and the place-name text
> of the HUD as they are. Photoreal, grounded, natural colours.

## The difference (work list after pass 1)

1. **Verges**: flat dry yellow in ours; mixed grass, wildflowers and chalky soil in the target.
   The biggest gap, and every road view has it (areas: the ground layer).
2. **Road**: dark grey crazy paving; the target is pale worn limestone flags with grass and moss
   in the joints (areas: road material).
3. **Walls**: clean stone; the target has lichen, moss and grass at the foot (the planned Engine
   weathering look for stone).
4. **Fields**: the green field by the start reads as thin spikes; the target is dense grass and
   golden barley.
5. **Light**: ours is high and white; the target is warm, low, hazy, with cumulus clouds.
6. **The player**: T-shirt, shorts and bare feet (Epic's default outfit) against a traveller in
   shirt, jerkin, trousers, boots and a sword (M2: armour and clothes, weapons in hand).

## Passes measured against these targets

- **Light pass B (0.036):** `shots/passB-f80.jpg`, `shots/passB-f400.jpg`, with Engine's physically based atmosphere and the pass 1 land. Sky hue now matches (red/blue ~1.0), and so do the warmth of the middle distance and the depth of the near shadows. Still off: the sky is darker than the target because the clouds are flat, and the near ground is a little too orange. Before and after page: https://claude.ai/artifact/3UzewTjhvRxBNUA3Gx9dCE
- **0.036 with the land pass (0.035) too:** `shots/v0036-f80.jpg`, `shots/v0036-f400.jpg`. The near ground now matches in tone and warmth: luma p90 0.61-0.66 against a target of 0.55-0.60, red/blue 1.74-1.86 against 1.72-1.89.
- **Light pass C (0.039):** `shots/passC-f80.jpg`, `shots/passC-f400.jpg`. Volumetric cumulus replace the flat streaks; the sky now carries bright cloud like the targets.
- Note: the target for f400 is painted backlit, but that frame looks east, with the evening sun behind the camera. The HUD's compass labels were wrong when the targets were painted.
