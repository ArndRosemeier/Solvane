# Pits, snares and what lies beside a road to stop people

`concept/` holds what the image model (`meta/muse-image-2` through OpenRouter) made of descriptions alone, before anything was
built. Shared prompt: "In-game screenshot from a third-person fantasy adventure game, realistic but clearly game graphics, camera
at eye height, dry coastal heath with short grass, thyme and low bushes, afternoon light", then one line each:

- `pit_covered`: a pit trap on a faint path, hidden under a mat of thin branches, dry leaves and grass. Teaches: the mat is paler and
  flatter than the ground round it, and cut branch ends stick out at its rim; a low bank of fresh earth lies on one side.
- `pit_open`: the same pit after somebody fell in. Teaches: the walls are cut earth with roots, and broken branches hang over the edge.
- `snare`: a wire loop at a bent sapling. Teaches: the bent sapling is what one sees, the loop only from two steps away.
- `felled_tree`: a young pine felled across the verge. Teaches: fresh pale chips and a clean stump say "today".
- `dead_horse`: a horse on its side, its bags burst open. Teaches: the bags draw the eye before the horse does.
- `chest_lure`: a closed chest in the open. Teaches: trodden earth round it, and nothing else, is the warning.
- `broken_cart`: a trader's cart down on one side, a wheel off. Teaches: the wheel lies where one can look at its spokes.

Look at ours with the example `sights`: `SIGHT=traps` (pit covered and open, snare set and sprung) and `SIGHT=ambushes` (the four
stages, each with a bush). 

`reference/`: `pit_in_a_meadow` repaints `pit_in_a_meadow_before`, a film frame of the pit near Cinderwick (Solvane 1.366), by the
same model: "same camera, change only the pit: branches, and over them cut turf and loose grass of this very meadow, paler and more
wilted than the living grass, lying flat, sagging in the middle, a few cut branch ends at the rim, a very low bank of crumbled earth.
One has to look twice." Teaches: a pit is hidden by what grows there, not by leaves of another wood; what gives it away is that the
grass on it lies and has wilted. (The bare rock beside it is a fault of our frame that the model kept.)
