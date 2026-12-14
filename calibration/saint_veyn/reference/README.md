# Saint Veyn · First cloister walk

[Route and measurements](../../../docs/dungeons/saint-veyn.md) · [Concept](../concept/README.md) · [Follow-up #474](https://github.com/ArndRosemeier/Solvane/issues/474)

![Paint-over of the threshold, arcade, burning bowl and inside of the garden gate](circuit.webp)

OpenAI ImageGen · 14 December 2026 · Four game-only frames from the first uninterrupted walk were placed in a single sheet and repainted together. The original frames and logs stay local. Use the picture to judge surface detail and light. The model added a small flame to a cold bowl and replaced the Ash-hound with a figure. Keep the actual game states and hound.

## Camera match

The coordinates below use local metres in the order (left, height, forward), relative to the end of Blight Road. The floor is 49.63 m and the road yaw is 45°. Run the [controller demo](../../../docs/TESTING.md) with a new world, a clear sky at 15:00, stopped clock, landscape view and the belt lantern off. Use the tour cameras for the opening 23 seconds, then let the third-person camera follow the character.

| Panel | Frame | Eye | Focus | What the game showed |
| --- | ---: | --- | --- | --- |
| Threshold | 169 | (0, 1.58, −3.6) | (1.75, 2.7, 23) | Three routes, cold ash, taper and two distinct silhouettes behind it. The white spots compete with the linen. |
| Arcade | 229 | (14.75, 1.68, 6.6) | (11.3, 2.2, 20) | Patrol, desk and courtyard visible at once. The repeating stains obscure the individual stones. |
| Sun | 469 | (0, 1.56, 12.25) | (4.4, 2.5, 23) | The centre line stays clear. The flame clips to white and merges with the candle bank. |
| Garden | 829 | (−7.9, 1.57, 10.65) | (−6.3, 1.42, 5.3) | The bolt faces the returning player. Brass reads as flat pink in shade. Frame 1309 shows the same view with the bars lifted. |

## Movement and timing

The native controller passed all 15 stops and all six verification checks in 2,668 frames. Aggro was disabled for the camera walk. The taper lit at 6.58 seconds, the player reached the far side at 12.18, opened the garden at 17.90 and read the ledger at 27.58. The return ended at 44.47 simulation seconds. No jump or teleport was needed. On the way back the arcade became noticeably orange near the ledger. The passage remained clear.

The Windows run used an RTX 5070, Vulkan, high quality and a reported 2000 × 1125 window. Engine reported 43.54 seconds loading and 76.01 seconds after loading. The first reveal raised a sustained slowdown warning. In the 1,000-frame interval from Engine frame 2850 through 3849, after the fixed cameras, 577 frames reached the 25 ms logging threshold. Rendering dominated 575 of those frames. Median logged work in that subset was 30.8 ms, including a median 17.5 ms in `render.eye_readback`. [Verification waits for the exposure meter](https://github.com/ArndRosemeier/Engine/blob/3c71e16339c26fd8442b506ea3d64bf69f67745e/engine/src/render/postprocess.rs#L487-L502). This includes waiting for earlier GPU work. It cannot establish normal gameplay FPS or the incremental cost of the new scene. The original Saint Veyn span included unrelated input work. The release isolates the span for future comparisons.

## Paint-over prompt

Repaint this same four-panel game capture as a faithful same-camera lighting and surface reference for Solvane's Saint Veyn abbey. Keep the two-by-two grid with equal 16:9 panels, no borders or captions, all four horizons and every single architectural shape and sight line, gate state, column count, ironwork, bowl, shadows and character positions. Preserve the actual framing, scale, time of day and open walking lanes. Grounded high fantasy with the tactile realism of a carefully lit contemporary game. A dry quarantine cloister in pale weathered limestone. Improve chipped edges, recessed joints, worn flagstones, cracks, ivy, faded blue linen, verdigris and the weight of the masonry, wax and candle scale, greenish broken glass, subdued brass, scattered windblown ash, dust and soft daylight bounce. Keep detail concentrated at the walls. Make deep shadows legible, muted warm sun against cool open-sky fill. Retain the geometry and mood. No new structures, no new people, no fog hiding the path, no filled-in openings, no text, no glow halo, no painterly blur or tilt shift.
