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

## Summoning

![Fire, air, water and earth forming at their landing points](arrival.webp)

Four simultaneous level-14 arrivals in the calibration scene. The earth
body rises through broken ground while water folds into the new shape.
The engine checks that all four effects start and that the timelines
retire. Run `elementals` with these settings at 24 frames per second.

```text
ELEMENTALS=fire,air,water,earth ELEMENTALS_ARRIVAL=1 ELEMENTALS_LEVEL=14
ELEMENTALS_SYNC=1 ELEMENTALS_FACE=11 ELEMENTALS_DIST=5.85 ELEMENTALS_PITCH=12
ELEMENTALS_YAW=0 ELEMENTALS_HOUR=17.7 ENGINE_FIXED_DT=0.04166667 ENGINE_VERIFY_FRAMES=49
```

## Spells in motion

![Fire, frost, shadow, a heal with a ward, and lightning](magic.webp)

Engine timeline playback on two earth bodies 6.9 m apart. The fixed camera
makes the travel speed, impact size and overlap easy to compare. Fire,
frost, shadow, healing with a ward, then lightning. These shots isolate
the timelines. The [game checks](../../../docs/TESTING.md#spell-effects)
also cover combat staging, sound and the rift at the caster.

## Motion check

![Earth, water, air and fire winding up and striking together](strokes.webp)

From left to right, earth, water, air and fire at level 1. This crop
shows frames 13 through 84 of an in-engine capture at 24 fps.

```sh
ELEMENTALS=fire,air,water,earth ELEMENTALS_LEVEL=1 ELEMENTALS_SYNC=1 \
ELEMENTALS_FACE=19 ELEMENTALS_DIST=5.75 ELEMENTALS_YAW=0 \
ELEMENTALS_PITCH=10 ELEMENTALS_HOUR=17.7 ENGINE_WIDTH=1280 ENGINE_HEIGHT=576 \
ENGINE_FIXED_DT=0.04166667 ENGINE_VERIFY=/tmp/elementals \
ENGINE_VERIFY_SHOTS=14,20,36,54,57,59,61,72,131 ENGINE_VERIFY_FRAMES=153 \
cargo run -p elementals
```

The stone rig kicks up gravel on its attack clip's hit frame. The other
three alternate the leading arm on consecutive strokes. In a longer run, compare the strikes at
2.45 and 5.45 seconds. Fire should leave an open hook below its hand.
The upper curl of the funnel should turn out along the lightning.
Water should throw spray from the wave as it breaks.

## Impact at dusk

![Air and fire at contact before and after removing the streaks](impact.webp)

Compare the hands and the sky around the heads at frame 59. The old
streaks (top) made straight lines and starbursts. The new mist and
tumbling cinders (bottom) leave the lightning visible. Reserve
`SparkStreak` for deliberately straight sparks. The shader stretches
that rectangular silhouette in proportion to speed, especially in a vortex.

The new shot uses level 34 to approximate the old level 1 size.
Use the motion check with `ELEMENTALS=fire,air`, `ELEMENTALS_LEVEL=34`,
`ELEMENTALS_FACE=18`, `ELEMENTALS_DIST=5.1`, `ELEMENTALS_HOUR=19.3`
and `ENGINE_WIDTH=1024`.

## Earth close-up

![The earth elemental lifts gravel, swings and kicks up a ring of dust](earth.webp)

Watch the ground around its feet. Small patches of loose stone lift
and settle between attacks. The full ring of gravel and dust should
appear once, when the fist lands. Both use short bursts that expire
on their own.

For this view, use the motion check above with `ELEMENTALS=earth`,
`ELEMENTALS_FACE=14`, `ELEMENTALS_DIST=2.1`, `ELEMENTALS_PITCH=11`,
`ELEMENTALS_HOUR=16.4`, `ENGINE_WIDTH=832` and `ENGINE_HEIGHT=512`.

## Standing height

![Same camera at levels 1 and 50 beside a striped measuring post](height.webp)

The post is 1.80 m tall. Each band is 30 cm. The standing bodies reach
roughly four bands at level 1 (top) and eight at level 50 (bottom).
The crest sways with the pose. Smoke, flying embers and splashes can
reach higher. `pose_fraction` reserves space for the visible crest
within the standing height. Earth uses the rig's measured height.

Use the same lineup with `ELEMENTALS_RULER=1`, `ELEMENTALS_FACE=0`,
`ELEMENTALS_DIST=8.5`, `ELEMENTALS_PITCH=2`, `ELEMENTALS_HOUR=16.5`,
`ENGINE_HEIGHT=640` and `ENGINE_FIXED_DT=0.083333`. Compare frame 20
with `ELEMENTALS_LEVEL=1` and `ELEMENTALS_LEVEL=50`. The ruler keeps
the camera and spacing fixed between levels.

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
