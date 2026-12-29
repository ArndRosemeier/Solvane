# Into the pictures

Who carries the dungeonometer wakes the pictures of the Athenaeum by coming near, and walks into
one by walking up to it (Arnd, 2026-12-29). No portal shows. One look serves all fifty pictures: a
picture is its painting and its [depth](../../../tools/athenaeum/depth.py), nothing is built for it.

| Stage | Where |
| --- | --- |
| The canvas wakes: depth behind the frame, strokes that move, its own light | `game/src/pictures/oil.wgsl` on the canvas, by the nearness of the player |
| Through the frame and on through the painted land, always forward: behind each picture hangs the next, mirrored, and opens stroke by stroke | `game/src/portals/step_in.rs`, `pictures/step_in.wgsl` over the whole screen, `pictures/behind.rs` for the land behind the near things |
| Out of the paint: the place itself, painted at first | Engine `World::set_painted` |

## Look at it

```sh
# The walk up to the Sky-Roost's picture, alone in the hall (WAKE_S seconds)
ATHENAEUM_VIEW=wake ENGINE_VERIFY=/tmp/wake ENGINE_VERIFY_FRAMES=270 ENGINE_VERIFY_SHOTS=30,120,180,270 \
  xvfb-run cargo run --release -p solvane_game --example athenaeum
# The whole trip in the game
SOLVANE_DEMO=painting SOLVANE_START=cinderwick python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 900 --shots 300,600
```

## Concepts

Drawn by `meta/muse-image-2` from the Sky-Roost's painting, before any code.

| Picture | What it teaches |
| --- | --- |
| [waking](concept/waking.jpg) | The frame stays put and the paint opens behind it. The light of the picture falls on the floor. Flecks of paint leave the canvas. |
| [inside](concept/inside.jpg) | Near strokes are broad, loose and fast at the edges, far things small and calm. |
| [arriving](concept/arriving.jpg) | The same colours on both sides. Strokes leave one by one, whole, and never as a fade. |

Prompts:

1. Third-person video game screenshot, realistic high-end game graphics, camera behind an adventurer in leather and a cloak who stands close before a huge oil painting (about 7 by 4.5 metres, bronze frame) in a dark round basalt gallery. The painting is the one in the reference picture: a white dragon on a snowy peak, a glowing gold hoard in the cave below, a stone bridge, blue ice falls, aurora sky. Because the traveller is near, the painting has WOKEN: the flat canvas has become a window with real depth behind the frame, the near rocks stand out in front of the bridge, the bridge in front of the clouds; the paint is wet and thick, its brushstrokes are visibly moving like a slow current, and it glows from within, throwing gold and aurora light on the floor, the frame and the traveller. Loose flecks of wet paint and snow float out into the room. No portal, no ring, no doorway, no user interface.
2. Full-screen view from INSIDE an oil painting, first person, flying slowly forward into the picture in the reference: white dragon on a snowy peak, gold hoard in the cave, stone bridge, blue ice falls, aurora. No frame and no gallery is visible, the painted world fills the whole view to every edge. Everything is made of thick visible impasto brushstrokes with bristle marks and ridges of wet oil paint catching light. Strong depth: big loose brushstrokes of dark rock and snow streak past close to the camera at the left, right and bottom edges, slightly blurred, while far things are small and calm. Wide 16:9, painterly, vivid.
3. A single wide 16:9 image showing a painted world turning into the real one, in one continuous view with no border line: a snowy mountain ledge before the mouth of an ice cave under an aurora sky, seen from behind an adventurer. The outer parts of the view are still thick visible oil brushstrokes in deep blue, violet, gold and white; towards the centre the strokes become smaller and finer until the middle is a crisp realistic high-end video game render of the very same place with real snow, rock, ice. The colours stay the same across the change. Individual brushstrokes at the transition are lifting away. No frame, no portal, no user interface.

## Reference

[waking.jpg](reference/waking.jpg) is `meta/muse-image-2` over our own frame
[waking_frame.jpg](reference/waking_frame.jpg) (`ATHENAEUM_VIEW=wake`). It keeps our composition and
colours. What it has more of: thicker ridges in the fire and the clouds, and more glow on the frame
and the snow below.

Prompt: Repaint this same frame of a third-person fantasy game, same camera, keep every shape in its
place: a round basalt gallery with a huge oil painting in a bronze frame, snow, ice and gold coins
spilling out of the painting onto the floor, a brass lamp, a sign with a text panel. The painting has
woken because somebody is near: it has real depth behind the frame, the strokes are thick wet impasto
that stands in ridges and catches the lamp light, and its gold and blue glow falls on the floor, the
frame and the stone round it. High-end realistic game graphics just below photorealism, rich broken
stone with chips and grain, no user interface, no people.
