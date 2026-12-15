# Elemental summons: paint-over targets

Frames from the calibration scene `calibration/elementals` (one body each, `ELEMENTALS=<fire|air|water>
ELEMENTALS_YAW=200 ELEMENTALS_DIST=3.6 ELEMENTALS_PITCH=4`, 2026-12-14), repainted by Meta Muse
(`meta/muse-image`, OpenRouter, `--ref` the frame, 16:9) with:

> Repaint this same frame, same camera, keep every shape and position: <body>. A green meadow with
> grass and wildflowers instead of the flat green ground, the posts become weathered standing stones.
> Afternoon sunlight, realistic high-end fantasy game graphics, rich detail, no text.

<body> was:
- fire (`paint_fire.webp` repaints `frame_fire.png`): a summoned fire elemental made only of living flame:
  see-through roaring fire with a white-hot core in its chest, flames licking up from shoulders and head,
  two glowing eyes in a hood of flame, embers and heat haze, rising out of a scorched burning patch of ground
- air (`paint_air.webp`, `frame_air.png`): made only of wind: translucent swirling streaks of white mist and
  cloud spun round a thin funnel, faint blue lightning in its chest, two pale blue glowing eyes, leaves and
  dust whirling round its base
- water (`paint_water.webp`, `frame_water.png`): made only of clear water: refracting, glassy, foaming and
  splashing, the crest of a wave for a head with two cyan glowing eyes, water pouring from its arms, rising
  out of a churning foaming pool

## Motion check

![Water, air and fire winding up and striking together](strokes.webp)

This crop shows frames 13 through 84 of the in-engine capture at 24 fps.
Water is on the left, air in the centre and fire on the right.

Set `ELEMENTALS_SYNC=1` for a fixed lineup. The summons attack together
and alternate the leading arm on consecutive strokes. Use
`ELEMENTALS_FACE=32` to see the reach of the flame, then try the opposite
angle to check the breaker. The ordinary scene still glides and staggers
the attacks.

For the three-quarter view, use these settings with the elementals
calibration executable.

```sh
ELEMENTALS_SYNC=1 ELEMENTALS_FACE=32 ELEMENTALS_DIST=7.85 \
ELEMENTALS_YAW=0 ELEMENTALS_PITCH=13 ELEMENTALS_HOUR=17.4 \
ENGINE_FIXED_DT=0.04166667 ENGINE_VERIFY=/tmp/elementals \
ENGINE_VERIFY_SHOTS=14,36,54,57,59,61,72,131 ENGINE_VERIFY_FRAMES=153 \
cargo run -p elementals
```

Check the eyes during the rise, then watch the silhouettes at 2.45 and
5.45 seconds. Fire should leave an open hook below its hand. The upper
curl of the funnel should turn out along the lightning. Water should
bring both arms together and throw spray from the wave as it breaks.

## Reusing the materials

For a new spell, start with a volume layer and set `flow_scale_m` in
its JSON. For a creature, the same field lives on each volume in the
body look. See the [Engine guide](https://github.com/ArndRosemeier/Engine/blob/c03b16a36fdde448050e9c8d63492e6d4aadc393/README.md#common-recipes)
under **Flowing textures for spells and liquid** for a complete layer.
The summons set one value per body in `data/looks/summons.json` and derive their accents from it.

- Pick the width of one visible curl at the effect's normal size.
  Scale it with the caster or spell power once. Keep it fixed through
  the wind-up and strike, even when the shape gets thin.
- For a flame, leave room for dark gas around the hot folds. Check it
  at combat distance. If it reads as a solid orange shape, reduce
  heat and the inner glow before adding more fine noise.
- For a vortex, pass the tangent of each segment to `flow`. Wind the
  actual path around an open centre. The texture alone cannot give a
  straight limb a spiral silhouette.
- For liquid, keep a stable first blob as the texture origin. Use
  refraction and absorption to establish depth before turning up foam.
  Look at the coloured posts through the water during a strike.
- Reserve short-lived particles for material that leaves the body.
  Keep features that travel with the pose, including eyes, attached to
  the moving shape.

For close inspection set `ELEMENTALS=fire`, `ELEMENTALS_YAW=0`,
`ELEMENTALS_FACE=6`,
`ELEMENTALS_DIST=3.0`, `ELEMENTALS_LOOK_Y=1.24` and
`ELEMENTALS_PITCH=7`. Repeat with water, then use 3.5 m for air.
Check both a bright sky and a dark background. A full-size capture
can hide loss of contrast in the small silhouette seen during play.
