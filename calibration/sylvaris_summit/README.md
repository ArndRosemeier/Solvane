# The summit of Sylvaris and the inverted palace

The gallery, the spiral promenade and the crown on the heights over the Crown Crossing, and the
palace that hangs upside down below them. Code: `game/src/towns/canopy/carving.rs` (the shared
pieces: ribs, mouldings, balustrades, inlay, tracery, pendants), `summit.rs` with `summit/`
(`gallery`, `spiral`, `crown`) and `palace.rs`. Collision is `Carving::solid`, never the ornament.

## Look at it alone

Three minutes to build, 20 seconds a view:

```bash
cd game && SIGHT=sylvaris_summit SIGHT_HOUR=17.6 \
  SIGHT_VIEWS="146,108,412>172,107,376;232,137.5,374>250,142,374;0,37.8,103>0,42,125" \
  python <Engine>/tools/verify.py sights --manifest-path Cargo.toml --shots 4
```

Views are in the canopy's own metres (its origin stands at 7292, 59.4, 880 in the world). In the
game: `SOLVANE_DEMO=film` with a `still` scene at a spot up there.

Faults: `no_face_of_the_summit_flickers_and_nothing_hangs` (slow, one second to run).

## Pictures to aim for

Meta Muse image through OpenRouter, 2026-12-26.

- `concept/hall.webp`, `crown.webp`, `palace.webp`: from the description alone (chapter 05's elven
  alabaster, silver and violet crystal, seen by a player). They teach: pointed windows between
  wing-like buttresses, a scaled crystal roof with gold ribs, plinth and moulded edges, pendants
  below; pylons that curve inward like petals and carry a lantern; a round floor inlaid with gold
  rings; columns with capitals at both ends, chandeliers of gold rings, a dark floor inlaid with
  teal and gold.
- `reference/summit.webp`: the game's own view of 2026-12-26, "repaint this same frame, same
  camera, keep every shape", with the above in it.
