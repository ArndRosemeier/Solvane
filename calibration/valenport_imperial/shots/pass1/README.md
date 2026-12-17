# Valenport imperial pass: shots on the PC (pass 1)

Branch `claude/project-thread-hiyc2u` at d434d1ba (Solvane 0.558, Engine d4304f42 = 0.399), release build,
RTX 5070 (Vulkan), window 1600x900 asked (2000x1125 on screen, 125% scaling), JPEGs resized to 1600x900.
The baseline from this morning (Engine 0.393) is in `../../baseline/`.

## Run A: tour

`SOLVANE_START=valenport SOLVANE_SHOT=landscape SOLVANE_CLOCK=stop SOLVANE_WEATHER=clear SOLVANE_HOUR=16.5`,
620 frames. The tour switches camera once a second, and each shot is taken once that camera has settled:

| shot | camera (eye -> focus) |
|---|---|
| (cam 1, hidden by loading) | -2744,17,-705 -> -2483,38,-520 |
| tour-115 | -2744,17,-705 -> -2483,38,-520 |
| tour-175 | -2760,170,-800 -> -2450,10,-520 |
| tour-235 | -2180,150,-280 -> -2450,10,-520 |
| tour-295 | -2430,10,-515 -> -2422,22,-472 |
| tour-355 | -2450,260,-330 -> -2450,0,-540 |
| tour-415 | -2650,6,-622 -> -2718,18,-622 |
| tour-475 | -2790,8,-690 -> -2715,20,-622 |
| tour-535 | -2492,9,-535 -> -2520,26,-548 |
| tour-595 | -2470,9,-530 -> -2400,40,-556 |

Result: **FAILED** on one check. "The player stays on the land" failed 598 of 620 times: the player's feet stand
at y 14.6 over ground 15.2 (-2167.2, -455.9), which is exactly the check's 0.6 m limit. The same 0.6 m gap appears at the
default start (-190, -32) without `SOLVANE_START`. The Engine moved from 0.393 to 0.399 through main since the baseline,
so this is probably not from Valenport. Every other check passed. The shots themselves are fine.

Loading 65.7 s (morning 59.1 s). Average 68.6 ms per frame after loading (42.5 s / 620 frames; morning 72.3 ms,
30.4 s / 420 frames). Worst town slice 12.2 ms.

## Run B: harbour walk

`SOLVANE_DEMO=harbour SOLVANE_START=valenport:market SOLVANE_HOUR=11`, 4600 frames, shots at 300, 900, 1450, 2200, 3000, 4500.

Result: **PASSED**, all 7 checks (street, gate and pier allow progress; walker above the harbour floor and out of the water;
player, cats and mobs on the land; and the rest).

Loading 58.4 s (morning 53.0 s). Average 27.4 ms per frame after loading (126.1 s / 4600 frames). Without the 26.3 s stall
on the first frame (below), that is 21.7 ms. The morning's figure was 21.2 ms (192.5 s / 9100 frames), but its hitch.log is gone,
so it is not known whether the morning had the same first-frame stall. Worst town slice 13.1 ms.

## hitch.log after loading

In both runs the frame after loading has a long stall. "work" is the CPU time across threads; the real pause shows as the
next frame's "wall".

- Tour: 241 hitch entries after loading (3007 lines), 42 with wall >= 100 ms.
  - Frame 681 (first frame): 33.5 s, of which mobs 31.0 s in update, plus sync 2.2 s (engine sync.skinned 2.1 s, 116 new skinned).
  - The camera cuts at frames 861, 1041, 1161 and 921 take 4.9 s, 4.3 s, 2.1 s and 1.8 s wall, all in engine tick.stream / stream.wanted.
    That is expected for a teleporting camera.
- Walk: 658 hitch entries after loading (8174 lines), 79 with wall >= 100 ms.
  - Frame 731 (first frame): 26.3 s, of which mobs 25.0 s in update, plus sync 1.1 s (sync.skinned 1.0 s).
  - Then stream stalls while walking: frame 3221 1.06 s, 1312 0.87 s and 4000 0.79 s wall, all in tick.stream / stream.wanted
    (0.8-1.0 s each). There are also stalls at frames 5113 and 5128 (0.54 s and 0.46 s).
- A "sustained slowdown" warning comes in each run during the start (tour: busiest animation/streaming; walk: busiest render).
