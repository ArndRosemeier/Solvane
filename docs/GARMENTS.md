# Making garments for Solvane

Read this before you make or change a garment (clothes, armour, boots, gloves, headwear) or an
outfit. Garments are made in Actors, exported per people, and put on in the game by Engine's
dressing (`engine::dress`, README "Outfits"). Most clipping and see-through problems come from
how a garment is built, not from the game code, so check these points first.

## Where a garment comes from

- Actors makes the garment and fits it to each base (`apps/viewer/scripts/mh-export.mjs`, see
  `assets/metahuman/garments/README.md`). Every one of the 20 bases (10 peoples, female and male)
  gets its own fitted copy in `assets/metahuman/peoples/<base>/garments/`. A garment fitted to one
  base fails on another (`bodyVertexCount` must match).
- The sidecar `<id>.json` holds `layer`, `tint`, `hidesBodyVertices` and `joints`. The tiers that
  use it are in `data/looks/items.json`.
- Colours you pick by eye are sRGB (hex). See Actors CLAUDE.md on `THREE.Color`.

## Shaped armour and colour variants

For a new colourway, edit `armour.weights.<weight>.regalia.colours` in
`data/looks/items.json`. Each entry is a material tier and two sRGB colours for the
body and edging. The first entry unlocks the shaped pieces, and any omitted
higher tier inherits the last pair. An enchanted item uses its own pair at any
tier. A weight can omit `regalia` entirely. This changes neither item stats nor saves.

Keep each slot's garments in inside-to-outside order. The last garment carries the
sculpted work. `outfit::add_armour` resolves that choice per item, so a mixed kit
can wear several styles. `outfit/regalia.rs` builds their geometry together after
fitting. Pick attachment points from **drawn indices** and keep each rigid piece on
one pin. The new mesh must never hide skin or participate in cutting its host.
Keep knee plates on exposed greaves, as hose is also worn under long robes.

Run `regalia_follows_the_exported_rigs` for the extra mesh. It checks every base
for broken weights, invalid normals and stretching during motion. The existing
clipping gate measures the fitted layers. Inspect the joins, hem clearance and
mixed pieces visually as well.

## Layers

- `layer` decides what is over what. Higher is further out. Today: briefs 1.15, hose 2.15, wizard
  robe 2.2, boots 2.2, tunic 2.6, gambeson 3.4, jerkin 3.6, hauberk 4.0, greaves 4.6, cuirass 4.8,
  belt 5.2. Put a new garment between the ones it sits between, and give garments that overlap
  different layers, so the order between them is clear.
- Each layer is held a few millimetres off the one under it. A garment modelled
  thick or baggy under a tight outer one comes through it. Keep inner garments close to the body
  where something is worn over them.

## What dressing cuts, and what it keeps

- Skin under a garment, and an inner garment under an outer one, are cut away where they are
  covered. Since Engine 0.363 an inner garment is cut only where the outer layers hide it **in
  every checked pose** (idle, walk and jog). If it pokes through in one pose and is open to view
  in another, it stays drawn, because cutting it there showed a hole through the leg (Solvane
  0.520). So do not count on the cut to hide poke-through. The outer garment has to stay outside
  the inner one in motion.
- A garment whose rim the leg or arm moves out of (a greave, a vambrace, a skirt hem) is the risky
  case. Check it in a stride, from the side.

## Pieces that hang or bend

- A skirt, tasset, robe or coat tail that hangs free must give way to the thighs. Engine simulates
  a mesh as loose cloth when at least 10% of its points stand off the body (`LOOSE_SHARE`), or
  when the garment is marked `.cloth(true)`. A mostly fitted mesh with a short skirt (the jerkin,
  the gambeson, the hauberk, the tunic under the jerkin) is not loose by itself: fitted, its skirt
  follows the hips and the thigh pushes through it in a stride. On players these garments are
  marked `.cloth(true)` from `data/looks/skirts.json` (Solvane 0.523, Engine 0.372): what hangs
  off the legs swings, and so does a skirt lying on another swinging skirt (a jerkin's on a
  tunic's). A new garment with a skirt goes into that list. Townsfolk and mobs keep their skirts
  fitted, so they cost no cloth. Cost on players: about 0.15 to 0.22 ms per nearby character per
  frame.
- Check skirts with cloth faded out too. The gambeson and hauberk share a
  thigh-relative flare and stride in `outfit/hem.rs` before dressing. Their
  original leg weights cancelled each other out during a stride. Preserve the centre blend between legs when changing either layer.
- Rigid armour (plate, greaves, vambraces, pauldrons, belts, helmets) should be bound to one joint
  each. A rigid piece that spans a bending joint (a greave over the knee) tears or lets the limb
  through. Split it at the joint (cuisse above, greave below).
- Boots and gloves: the hose or sleeve under them must end inside the boot or glove at every pose.
  Give the boot top and the glove cuff room.

## Mesh hygiene

- A garment cut along the body's triangles ends in a zigzag and looks torn. Outer garments whose
  edges show are laid even when they load: add their id to `SHOWN_EDGES` (`game/src/outfit.rs`,
  Engine `dress::even_rims`) with the garments that hide those edges when worn over it. Leave out
  what always lies under others or tight on them, and run the clipping gate after a change to
  that list.
- Faces wound consistently outward. Inside-out strips, and panels that overlap at a seam with
  faces turned in, draw as streaks (the tunic's front seam did this).
- No zero-area sliver triangles at seams. Clean normals at the crotch and armpits: dressing uses
  normals to decide what covers what.
- `hidesBodyVertices` only names skin that the garment really covers in every pose. Normally two
  garments must cover the same face and both must still be drawn after
  dressing. Hose left out under a gambeson no longer hides the hip.
  The closed `gauntlet-gloves` shell is the one exception. Use its own mask
  where the fitted glove still covers complete hand and finger triangles. Never
  apply that rule to an open glove. Run `armour_fit_on_exported_bodies`
  when changing gloves, mail or the skeleton.

## Checks before you merge

The fast tests don't dress garments. These are slow tests: they run only when Arnd starts or
approves them, so ask him first. Run them in release from `game/`:

- `every_base_wears_every_kit_without_clipping`: the clipping gate. It is a ratchet against
  `game/clipping-baseline.json` (`[through, tears]` per base and kit). `GATE_BASES=a,b` narrows
  it, and `GATE_UPDATE=1` writes counts that went down. It counts vertices that come through, not
  holes.
- `legs_never_show_through_any_kit`: at most 10 cm² of leg skin shows through in any base and kit
  (`engine::dress::exposed_skin`). It catches holes, which the gate can't see.
- `the_base_outfit_stays_over_the_skin_while_standing`, `starter_leggings_stay_covered`.
- Look at it. Shoot idle, walk and jog from the front, side and back on a few peoples, including
  goblin, halfling and giantkin (the extremes). Compare before and after side by side. A number
  that goes down is not enough on its own: the meters can miss what a picture shows.

The history of these problems and the meters is in the project memory notes on cloth clipping and
leg holes.
