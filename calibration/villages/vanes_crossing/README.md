# Vane's Crossing (Duskhollow Fen, map place `vanes_crossing`)

The sunken village of the dead Baron Vane's barony: "roofs and walls standing in the fen water"
(map note; world bible ch. 03, Duskhollow Fen). Issue #464.

## Concept views (step 0, from the description alone)

Meta Muse (`meta/muse-image`, OpenRouter, 2026-12-15), 16:9, no input picture.

- `concept/vanes_1.webp`: "game camera view from a raised causeway at eye height: ... a drowned
  medieval village half under still dark peat-brown water: steep roofs of timber-framed cottages
  with collapsed thatch and broken rafters standing out of the water, stone gable walls with
  empty windows, a squat ruined chapel tower leaning, a broken stone bridge and rotten jetties,
  fence posts and a cart wheel breaking the surface, bald cypress trees dripping moss, reeds, lily
  pads, pale green marsh-lights ... overcast drizzle, rolling low mist."
- `concept/vanes_2.webp`: "game camera at walking height on a muddy causeway path entering ...
  the path sinks under dark still water between half-sunken timber-and-stone cottages, their
  lower floors flooded, doors under water, roofs sagging, a stone well and a signpost poking up, a
  waterlogged market square with a toppled stone cross, ... a few ghostly cursed villagers in
  ragged wet clothes standing in the shallows ..."

What they teach:

1. The road stays a raised, walled causeway; the village lies lower, in one sheet of still brown
   water that the causeway crosses (the Drowned Causeway of the bible).
2. The houses stand in the water up to their doors and windows: half-timbered cottages on stone
   footings, sagging or caved-in roofs, one fallen flat. Their roofs make the skyline.
3. One landmark taller than the roofs: the leaning chapel tower, seen from the causeway.
4. The water is broken everywhere: fence runs, posts, a cart wheel, a well, a toppled cross,
   rotten jetties, reed and sedge islands, lily pads. No open bare sheet.
5. The cursed villagers are pale spectres standing in the shallows, not walkers on dry land.
6. Bald cypresses with hanging moss frame it; mist and marsh-lights over the water.

## Blockout and paint-over (0.435)

- `shots/frame-1-300.webp`: `SOLVANE_SHOT=landscape SOLVANE_HOUR=15
  SOLVANE_CAMP=duskhollow_fen_1:200,55,5,24 python <Engine>/tools/verify.py solvane_game
  --manifest-path Cargo.toml --frames 360 --shots 300` (cloud, software renderer, ~20 min).
- `reference/paintover-1.webp`: Meta Muse `--ref` repaint of that frame: "Repaint this same frame
  as the finished game art, same camera, keep every shape and its place ... still dark peat-brown
  water with reflections and rain rings, lily pads and duckweed, reed and sedge islands, fence
  posts and debris breaking the surface, moss and wet stains on every wall, green slime at the
  waterline, bald cypress trees with hanging moss framing the village, low drifting mist, pale
  ghostly villager spectres ..."

## Work list (frame vs paint-over)

1. Bald cypresses with hanging moss all round the flood, close and far (the frame shows bare
   distant snags and open sky).
2. The water: reflections of the ruins, rain rings, less opaque (the region's water look and
   weather), lily pads and duckweed rafts.
3. Debris breaking the surface: stumps, broken planks, posts, a cart wheel; reed and sedge
   islands in clumps, not single spikes everywhere.
4. The drowned villagers pale and see-through, faintly blue (they read as dark figures).
5. A green-black waterline on every wall and the tower.
6. Rain and mist (region weather).

## Pass 2 (0.443): shot `shots/frame-3-300.webp`

Done: moss-hung bald cypresses round and in the flood (Engine `TreeSpecies::BaldCypress`;
two image-to-3D tries made bare tiers and flat "pancake" crowns, so Engine grows it), knees,
stumps, floating lily pads, wreckage at the houses, pale glowing villagers.
Still open: cypress bark reads reddish and the flare is lost at distance (grey bark, flare in
the mid/far levels); the water stays flat milky brown (reflections, rain rings, darker); reed
islands in clumps; the waterline on the walls; the villagers are pale only from some sides, not
see-through (an Engine see-through look for animated bodies); rain.
