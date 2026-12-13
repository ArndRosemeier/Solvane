# Dungeon fittings at player scale (issue #373)

`lineup.webp`: the seven dungeon fittings of `data/looks/dungeon_props.json` beside a 1.8 m
stand-in (white post): cell door, portcullis, wall grille, altar with the reliquary on its slab,
strongbox (the floor grate lies flat at the right edge, out of frame). Rendered in Blender from the
game's own `.glb` files by `lineup.py` (see its header), 2026-12-13, Solvane 0.356.

What it shows:
- Sizes read right against a person: the door's window is at eye height, the strongbox comes to
  the knee, the altar slab to the hip.
- Clean surfaces: masonry is a light mottled grey with no chips or joints, the wood has grain but
  no wear. Below the "almost nothing is smooth" bar for close views; a dressing pass (or a darker
  Keep stone) is a follow-up, not part of the import.
- The portcullis is 2.5 m wide; Engine #399's first arch has a 4.0 m clear span.

This is not a reference picture of a scene: rooms that use these get their own references
(#378, #379).
