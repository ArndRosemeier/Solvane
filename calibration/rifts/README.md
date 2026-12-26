# Rifts: the planes seen while casting

A caster opens a rift beside them onto the pocket world of their spell's plane (`data/planes.json`,
`game/src/rifts.rs`, `systems/MAGIC_PLANES.md`). This scene shows each plane in turn from the
game's camera behind the caster, with the target standing ahead.

```bash
RIFT_PLANE=flame python <Engine>/tools/verify.py rifts --manifest-path Cargo.toml --frames 110 --shots 100
```

`RIFT_PLANE` holds one plane (without it, each plane shows for 3 s), `RIFT_POWER` 1 to 4 sizes
the rift, `RIFT_YAW` turns the camera (`RIFT_M=2.6 RIFT_YAW=200` stands close before the rift), `RIFT_OPACITY` overrides how much of the pocket shows (1 =
solid, to judge the pocket alone). About 40 s per plane on a software GPU.

- `concept/`: views from the world bible alone (Meta Muse), two per plane: `<plane>-inside`, the
  pocket alone, and `<plane>-rift`, a caster opening a rift in a meadow. `README.md` there lists
  what they teach; `prompts-used.json` the prompts.
- `reference/`: paint-overs of the pass 1 frames (`<plane>-paintover.webp`, all on `sheet.jpg`),
  Meta Muse with the frame as `--ref`; prompts and source frames in `prompts.json`.
  `shots/pass1/` keeps seven of those frames.
- `shots/`: the current pass, one per plane.

## Passes

1. Pockets built from data (dome, stone with glowing veins, a river or beams, drifting pieces,
   motes). At 60 % everywhere against a bright meadow the pockets washed out to a vein texture;
   the rift stood in front of the caster and hid the target.
2. The rift stands beside the caster (caster, rift and target side by side from the follow
   camera). Openings are strong at the tear and clearer in the middle (Engine 0.249
   `Mesh::opening_opacity_centre`; data `opacity` [0.45, 0.9]). From the paint-overs: the rift
   lights the caster and the grass in its plane's colour (a lamp, no shadows), motes spill out of
   it into the meadow, calmer veins, brighter backdrops.
3. The pieces are broken rock with glowing joints (`game/src/rifts/pieces.rs`). As plain boxes, seen
   straight on, they looked like square holes in the rift (seen on an RTX card on 2026-12-26).

## Work list (paint-overs against pass 2)

- Each plane's focal set piece: the drowned ship (tide), the rings and loom (orrery), the bone
  city (ossuary), the trees (orchard, bough), crystal pillars (stone). Today all share slabs,
  shards, pillars, isles or rings.
- The rim: a soft, flickering halo of the plane's light, not a solid band.
- The pocket still reads weak in the middle against bright daylight; the paint-overs show it
  nearly solid. Try a higher centre opacity once Arnd has seen it in play.
- Ground under the rift: scorch, frost or petals per plane (decal), as in the paint-overs.
