# Faces

Random faces of each people side by side, dressed as the game dresses them: are they different
people, and do they look good? One row a base, each on screen for `FACES_HOLD` frames.

```bash
FACES=human-f,orc-m FACES_SEED=11 python <Engine>/tools/verify.py faces --manifest-path Cargo.toml \
  --width 1500 --height 480 --frames 12 --shots 5,11
```

`FACES_VIEW=half|side` turns them, `FACES_BLINK=1` shuts their eyes, `FACES_WEAR=knight-helmet`
puts a garment on them, `FACES_PLAIN=1` gives a row one hair and dye so that only the face differs,
`FACES_SLIDERS=jaw.width,cheeks` shows both ends of each slider. The log names each head's skin and
brows. Look at the lids, the lips, the hairline and at whatever sits on the head.

What makes faces differ: `game/src/character/features.rs` (shape) and `skins.rs` (skin). Random
faces of one base used to lie 1.2 mm apart, and people lie about 5 mm apart. The slow test
`random_faces_of_every_base_are_different_people` guards it.

## Reference

`reference/` holds paint-overs of this scene's own frames (human-f, human-m, elf-m) by Meta Muse
(`meta/muse-image-2`, through OpenRouter), 2026-12-22, for the rendering of skin, lips, eyes and hair:

> Repaint this exact game-engine frame of five character heads as the best looking AAA fantasy RPG render (realism just below the uncanny valley). Keep the same camera, the same five people, every face shape, hairstyle, beard, colour and position. Improve only the rendering: natural matte-to-dewy skin with pores and soft subsurface warmth, contact shadows under brows, nose, lips and jaw, natural lip colour, eyes with darker realistic irises shaded by the upper lid and small catchlights, hair and beards made of fine strands with soft irregular hairlines and thin wispy edges, natural eyebrows. Plain grey background.

Still short of them: strands thinner than a card at the outline of curly and spiky cuts, and the soft shade under hair and jaw.
