# Clouds that cover the sun

Engine 0.147 (`VolumetricClouds::shadows`, PR ArndRosemeier/Engine#207): the volumetric clouds
shade the land and the air under them. Built against these pictures, as AGENTS.md asks.

## concept/ (step 0, from the description alone)

`c1`–`c3`, Meta Muse (`meta/muse-image`), 2026-12-07, prompts in `concept/prompts.txt`.
What they teach:

- Cloud shadows are big (hundreds of metres to kilometres) and soft-edged over tens of metres;
  the land reads as a dapple of warm sun and cool shade (c3).
- In a cloud's shadow cast shadows nearly vanish and the light turns cool and flat; the land
  beyond stays warm and bright, so the shadow edge leads the eye (c1, c2).
- A low sun behind a cumulus: the disc is hidden, the cloud's rim glows silver, rays fan from
  the gaps through hazy air, over the land as well as below the cloud (c1, c2).

## reference/ (paint-overs of the game's own frames)

| File | Repaints | What it asks for |
| --- | --- | --- |
| `f150.jpg` | `shots/before-f150.jpg` (verify run frame 150, running west into the sun) | a cumulus in front of the sun, silver rim, rays below it; foreground in cloud shade with faint cast shadows; far hills still lit |
| `f60.jpg` | `shots/before-f60.jpg` (frame 60, looking south to the aqueduct) | the wheat hill and aqueduct in a cloud's shadow, the foreground in warm sun |

Model `meta/muse-image` with the frame as `--ref`, prompts: "Repaint this same frame, same
camera, keep every shape ... Change only the light" (full text in the thread's notes, kept in
`reference/prompts.txt`).

## shots/

- `before-f*.jpg`: Solvane 0.065 on Engine 0.142 (no cloud shadows).
- `pass2-f*.jpg`: the same frames on Engine 0.147. `compare-f*.jpg`: before, pass 2, target.
- `engine-*-off-on.jpg`: Engine's `examples/cloud_shadows` with `ENGINE_CLOUD_SHADOWS=0` (top)
  and on (bottom); `engine-timelapse.jpg`: `CLOUDS_SPEED=200`, a frame every 80.

## The difference (work list after pass 2)

- Land: matches the targets' split of shade and sun (f150 foreground shaded with faint wall
  shadows, far fields lit). Done.
- The sun hides behind a cloud now (it used to shine through any cloud near the horizon).
- Rays: they appear only when the sun stands behind broken cloud, as in life; the targets'
  dark, dramatic cumulus right over the sun is a matter of weather and timing, not of the
  renderer. If we want that moment on purpose, it is a weather/scripting choice for the region.
- The cloud's silver rim is fainter than in the target (the sky's cloud lighting, not shadows).
