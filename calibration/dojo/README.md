# Training dojo (the ability dialog's window)

The room the ability dialog shows through its pane (`World::set_screen_view`):
the player's own character uses the ability on training dummies, again and
again (`game/src/dojo.rs`, drill in `game/src/ability_sweep/drill.rs`).

## concept/

Drawn from the description alone (step 0 of the scene rule), Meta Muse
(`meta/muse-image-2`), 4:3, seeds 1 and 2:

> A game screenshot, third-person RPG camera: a small indoor training dojo of a
> fantasy world. Polished dark wooden plank floor with worn tatami mats, timber
> posts and beams, paper and lattice screens, weapon racks with staves and
> practice swords, hanging paper lanterns giving warm light, straw training
> dummies on posts standing on the floor. A lone adventurer stands in the middle
> facing a dummy. Realistic but clearly game graphics, rich detail, warm
> afternoon light through high windows, nothing smooth: grain, wear, scuffs,
> dust. Wide view of the room from behind and above the adventurer.

What they teach:
- Camera behind and above the character, the dummies in the middle third; the
  far wall frames them (a bright doorway or window behind the dummy reads well).
- Dark worn planks with a lighter mat field in the middle: the stage reads.
- Timber posts and beams at the sides frame the view; racks of staves and
  swords line the walls; hanging lanterns give warm pools of light.
- Clutter by the walls (benches, folded cloth, barrels), never on the mats.

## reference/

`paint_1.webp`: Meta Muse (`meta/muse-image-2`) repaint of the first blockout
frame (`shots/blockout_v1.png`, the cleric's Solar Bolt shot of the dialog demo,
the pane cut out), `--ref` with this prompt:

> Repaint this same frame: same camera, keep every shape and its place (floor
> grid of mats, back wall with the bright green doorway, hanging lanterns, posts
> and beams at the right, the straw training dummy in the middle, the green kite
> shield and mace in front where the adventurer stands, add the adventurer: a
> cleric in mail and tabard seen from behind, holding the shield and mace). Turn
> the flat blockout into a finished game screenshot of a small fantasy training
> dojo: Grounded next-gen high fantasy, realistic but clearly game graphics. Dark
> worn timber plank floor with grain, scuffs and dust; a field of worn straw
> tatami mats with frayed edges; limewashed and timber-framed walls with paper
> lattice screens; heavy dark pine posts and beams; warm paper lanterns (2400K)
> casting pools of light, soft afternoon daylight through the doorway into a
> sunlit garden; weapon racks with staves and practice swords, a bench with
> folded cloth, barrels, scattered straw. Nothing smooth: grain, cracks, wear,
> clutter by the walls, mats kept clear. No text.

What it asks of the room (the second pass, `game/src/dojo_room.rs`):
- Mats of woven straw with dark cloth borders, dark gaps between them: one
  picture of a tatami per mat (`game/assets/dojo/tatami.jpg`, normal map from
  its weave), not a flat colour.
- Limewashed walls in a warm cream, low contrast against dark timber; posts,
  beams with knee braces, purlins and a boarded ceiling.
- A real garden through the doorway (`game/assets/dojo/garden.jpg`, Muse, no
  reference: a courtyard garden seen straight on), shining a little brighter
  than the room.
- Cylindrical paper lanterns that glow, on cords from the ceiling.
- Racks with staves and swords and a bench with folded cloth against the far
  wall, barrels and crates by the doorway.

## Work list

- Blockout first (planks, mats, posts, beams, lattice wall, racks, lanterns).
- Paint-over of the blockout frame, then detail: plank grain and wear, straw on
  the floor, cloth, scrolls, a bright garden doorway behind the dummies.
