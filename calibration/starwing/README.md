# Starwing

The [concept](concept/starwing.png) reimagines a small dragon figurine as a living,
peaceful quadruped. The art brief for ImageGen called for silver scales, warm gold
plates, translucent violet wings flecked with light and a hooked tail. The three-quarter
view separates the four feet and clears the wing membranes from the legs for rigging.
Only the generated artwork went to fal.ai for the single Hunyuan3D v3 Normal + PBR mesh.

## Rebuild locally

The saved source mesh already includes the reduction from 500,000 triangles to
26,000 and the texture bake at 1024 pixels. No remote generation is needed.

1. In AssetGenerator (built with revision `bc63ac5`), copy `source/mesh.glb` to
   `assets/sources/creature_starwing/mesh.glb` and `source/creature_starwing.json`
   to `assets/specs/creature_starwing.json`.
2. Run `python -B tools/ag.py generate creature_starwing --no-preview` and
   `python -B tools/ag.py look creature_starwing`. Check paw contact, joints at
   the wing roots, membrane folds and the curl of the tail through all three loops.
3. Copy `assets/out/creature_starwing.glb` to Solvane's `assets/wildmesh3d/`.
   The rig supplies Idle, Walk and Run. Match the native gait speeds in
   `data/wildlife.json` before applying the herd scale.

## Watch in Solvane

The GM gate's Wildlife group finds the dragon from Brambleford. Its surveyed
home on the Suncoast Downs is in `data/wildlife.json`. Check the roaming ground
and escape routes with `starwing_uses_the_beast_book_in_the_meadows` after
terrain changes. For a muted capture use
`SOLVANE_DEMO=0 SOLVANE_WILD=wild_starwing SOLVANE_SHOT=landscape`.
Let the dragon idle, then approach until it watches and finally runs.
It stays on the ground. Its additional gestures come from the beast entries in
`data/looks/moves.json`, including the lifted paw and wing stretch in
`follow a mote`. The shared animation code generates those clips and the falls
when the species first loads. A GLB viewer shows only the three base loops.
