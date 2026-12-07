# Gnollcrag Warrens: paint-over targets

Each `po_<view>.webp` repaints the Engine frame `frames/<view>.jpg` of the same name: same
camera, every wall, tunnel, opening and pool kept. The frames are the tour of
`calibration/gnollcrag` at Solvane 0.093 with Engine 0.172 (blockout: carved rock, pools, blockout
torches and braziers, no dressing), 1376x768, hour 15.5.

- Model: `meta/muse-image` through OpenRouter, 2026-12-07, 16:9, the frame given with `--ref`.
- Prompt: `paint.py` holds it: one shared art direction (`BASE`, from the bible's chapter 05 and
  the Redjaw lore) and one line per view (`SCENE`). Run it again with
  `python paint.py frames <out dir> hall=hall.jpg ...`.
- Not painted: `door_out_side` and `yard` (the frames are here for comparing later passes).

## What the targets ask for (the work list)

Light first, then surfaces, then dressing:

1. **Dark is dark.** The blockout caves were lit like a foggy day: sunlight came through the hill
   and open-sky light filled every cave. The targets have near-black rock away from fires and
   warm pools of light round every torch and brazier (Engine: cave light fix; here: torch
   strength and colour, eye adaptation that does not lift a tunnel to full orange).
2. **Cool against warm.** Where the sky is open (yard, shaft, the mouth seen from inside) the
   light is grey and misty; inside it is 2400 K fire. The shaft gets shafts of daylight from
   its top.
3. **Limestone, not sand.** Pale neutral rock with strata lines, cracks, damp streaks, soot over
   each fire; floors of trampled dirt with straw, bones and filth.
4. **Timber and bone.** Tunnel frames of lashed logs, a palisade with a gate in the gorge, the
   rope bridge, scaffolds and ladders in the shaft, cages in the kennels, vats and kegs, a throne
   of bone and iron in the hall, totems, red hide banners, torches on poles.
5. **Haze.** A faint mist in the big rooms and the gorge, smoke over fires.

A paint-over keeps our layout: whether the layout is good is judged from the concept views
(`../concept/`) and by walking it.
