# Making garments for Solvane

Read this before you make or change a garment (clothes, armour, boots, gloves, headwear) or an
outfit. A garment is made once, on one body, carried by the game to every other body, and put on
by Engine's dressing (`engine::dress`, README "Outfits"). Most clipping and see-through problems
come from how a garment is built, not from the game code, so check these points first.

## Where a garment comes from

Every garment but the briefs is a **tailored** one: `assets/metahuman/tailored/<id>.glb` with its
sidecar `<id>.json` and dye mask `<id>.dye.jpg`, named `tailored/<id>` in the data. It lies on
`human-m` in its rest pose. All 20 bases have the same skin points in the same order, so
`game/src/outfit/tailored.rs` (`Carrier`) moves, turns and grows each garment point with the skin
round it, on the dressing worker. There are no copies per people. The head it is carried to is the
wearer's own, face shape included.

To make one:

1. **Sheet.** Draw it with the image model as three orthographic views (front, left side, back) on
   the reference body of a region (`REGIONS` in `tools/garments/tailor.py`), nothing else in the
   picture. `tools/garments/sheets/` holds the sheets there are and the words they were drawn with.
2. **Form.** Either a picture-to-3D model made from the three views (fal, `<id>.glb` in a work
   folder, needs credit), for what stands off the body in many parts: helmets, shoulders, mail,
   plate. Or, free and in seconds, `tools/garments/drawn.py`: the sheet laid onto a tube round
   the leg (boots, greaves), onto a form there is (hose, jerkin, padded coat) or onto cloth
   draped over other garments (`drape`: the cape lies on robe and hood).
3. **Cut.** `tools/garments/tailor.py <id> --work <folder>` places it, fits it round the body, cuts
   it to its triangle count, bakes relief, colour, roughness and crevices, and writes the dye mask.
   `recipes.json` says how: `triangles`, `layer`, `clear` (how far off the skin), `swing` (its skirt
   swings as cloth on players), `strap` (a belt: nothing under it is left out), `mirror` (drawn for
   the left side only), `mend` (shuts the splits a generated or drawn mesh has, `mend.py`; `python3
   tools/garments/mend.py --look <glb>` lists them: a split counts as an opening, so the shirt stays
   drawn behind it and shows as slivers), `joint` (rides on one bone: a helmet on the head; a belt on the pelvis,
   or its front and pouches lift with the thighs and tear), `over_ears` (long ears lie flat under it: a
   helm, a hood; a cap lets them out), `skirt` (below), `neckline` (its height in front, at the side and behind), `dye`, `trim` and `keep` (the
   colours in the sheet that take the first dye, the second dye, or none).
   For a clean shape: `form` (a glove or bracer built on the arm's own skin, the generated model only
   baked onto it: no holes, no scraps of lining), `drawn.trunk` (a vest built on the trunk's own skin
   above that height, over the garment `drawn.form` names), `fingers` (a plate gauntlet: the model's own
   five fingers bent onto the hand's, `fingers.py`; count them in the generated model first, one in
   three came with too few), `cut` (a straight cut along a plane: an axis or a direction, from, to),
   `of` and `tone` (a part cut out of another garment, in another shade: the arming sleeves are the
   padded coat's), `rim`
   (open edges turned in, so that they show a thickness), `stiff` (a piece with two walls gives way as
   a whole, so its lining never comes through the outer wall), `lies` (a shoulder's end by the neck
   drawn down onto what is worn there), `belt` (drawn in at the waist, so that a belt lies over it),
   `shorter` (a belt's end drawn up), `stands` (horns, crystals, rays on a shoulder: what reaches above
   this height in metres on the reference body stays in shape and moves as one with its foot, and the
   piece never swings as cloth. Put the height where the stiff part begins; without it dressing lays
   each of its points over the skin beside it, the neck's too, and a crystal shears).
   After changing a piece's shape, paint its ornament again (below).
4. **Look** at it with [`calibration/wardrobe`](../calibration/wardrobe/README.md): whole kits, any
   people, any clip.

The three full garments under everything have 9,000 triangles, small pieces 2,000 to 6,000. Maps
are 512, and 1024 for the big pieces on players only.

## A higher tier's own shapes

`armour.weights.<weight>.tier_slots` in `data/looks/items.json` puts other garments on a slot from a
tier on. Each weight has a helmet and shoulders of its own from tier 5 (item level 49): plate the sun
(`helm_sun`, `sh_plate_sun`), mail the shell, leather the briar, cloth the star. Head and shoulders
change the outline most, so start there. Name a head piece `hood_…`, `cap_…`, `coif_…` or `helm_…`:
the part before `_` is what tucks the hair under it (`headwear.rs`). The clipping gate measures every
tier with garments of its own against the same limit of its weight (`GATE_KITS=plate-t5`).

## Colours

- A tier or an enchantment dyes a garment: `armour.weights.<weight>.tier_dyes` and
  `armour.enchantments.dyes` in `data/looks/items.json` hold pairs of sRGB colours (main, trim).
  Tier 1 keeps its own colours. The mask says where each goes; buckles, lining and lacing stay.
- From `armour.ornate` on (a tier, or a rarity) plate, mail and leather also show gilded borders and
  emblems in the trim's colour (`Wear::ornate`, the blue of the mask). They were painted on views of the
  finished pieces: [`tools/garments/ornament/`](../tools/garments/ornament/README.md).
- The undyed tunic takes the colours of the wearer's people (`tailored::house`).
- Colours you pick by eye are sRGB (hex).

## Layers

- `layer` decides what is over what. Higher is further out. Today: briefs 1.15, hose 1.6, boots
  2.2, shoe 2.2, tunic 2.6, cuisse 2.6, sabaton 2.8, gambeson 2.8, sleeves 3, jerkin 3.1, robe 3.2, hauberk
  3.9, gl_leather 4.2, br_leather, br_mail and br_plate 4.4, gl_plate 4.6, cuirass 4.8, coif 5, cap 5, sh_leather 5.2,
  sh_mail 5.2, sh_plate 5.2, helm 6, hood 6, belts and sash 6, mantle 6.2. Put a new garment between the ones it sits
  between, and give garments that overlap different layers, so the order between them is clear.
- Each layer is held a few millimetres off the one under it. A garment modelled
  thick or baggy under a tight outer one comes through it. Keep inner garments close to the body
  where something is worn over them.
- Let a hard piece end soon after the next one covers it. A plate that runs on under a shoulder or
  into a gauntlet's cuff is not seen there and comes through both.
- Where hard pieces meet over a joint, the mail between them is cut and what is under it shows.
  Plate and mail wear `sleeves` for that: dark cloth there, never skin.
- A glove that closes round every finger goes into `GLOVES` (`game/src/outfit.rs`), or the
  fingertips come through its plates.

## What dressing cuts, and what it keeps

- Skin under a garment, and an inner garment under an outer one, are cut away where they are
  covered. Since Engine 0.363 an inner garment is cut only where the outer layers hide it **in
  every checked pose** (idle, walk and jog, and for a player's own body the runs and strokes of the
  class and the weapons it carries: `PlayerRig::wardrobe` → `Wardrobe::strained_by`). If it pokes through in one pose and is open to view
  in another, it stays drawn, because cutting it there showed a hole through the leg (Solvane
  0.520). So do not count on the cut to hide poke-through. The outer garment has to stay outside
  the inner one in motion.
- Near an opening of the outer garment the inner one stays drawn. The seam between a top and its
  skirt is none (Engine 0.601).
- On players inner cloth that comes through in a checked pose lies closer to the body there, never in
  the skin (`DressStyle::drawn_in`).
- A shirt's skirt is left off under a skirt that hangs at least as low (`skirts_under`: the tunic's
  under the jerkin's).
- A garment whose rim the leg or arm moves out of (a greave, a vambrace, a skirt hem) is the risky
  case. Check it in a stride, from the side.

## Pieces that hang or bend

- A skirt, tasset, robe or coat tail that hangs free must give way to the thighs. Engine simulates
  a mesh as loose cloth when at least 10% of its points stand off the body (`LOOSE_SHARE`), or
  when the garment is marked `.cloth(true)`. A mostly fitted mesh with a short skirt (the jerkin,
  the gambeson, the hauberk, the tunic under the jerkin) is not loose by itself: fitted, its skirt
  follows the hips and the thigh pushes through it in a stride. On players these garments are
  marked `.cloth(true)` by `swing` in their recipe (Engine 0.372): what hangs
  off the legs swings, and so does a skirt lying on another swinging skirt (a jerkin's on a
  tunic's). A new garment with a skirt gets `swing` too. Townsfolk and mobs keep their skirts
  fitted, so they cost no cloth. Cost on players: about 0.15 to 0.22 ms per nearby character per
  frame.
- **A long skirt is one even sheet.** `skirt` in the recipe (robe, jerkin, hauberk, tunic) takes everything below the
  belt off the generated model and lays a single clean sheet round it; the folds come back as
  relief. Flaps and folds inside each other tear when they swing: the simulation follows an even
  net of at most 260 points. `sewn` joins
  it to the top without a seam where no belt covers it (the tunic). `flare` widens it toward the hem: a hem of less than about 2.5 m round has no
  room for a running stride, and the thigh comes out through it. The skirt is a mesh of its own
  (`<id> skirt`), so on players it alone swings and the top with its wide sleeves follows the
  arms. In one cloth with the skirt, the sleeves catch in it.
- In the clips a wardrobe checks, dressing leads a skirt round a knee that would go through it (Engine
  `dress::lead`). The more a player's clips are checked (`Wardrobe::strained_by`), the better it fits them.
- Check skirts with cloth faded out too (crowds, and players far away).
- Rigid armour (plate, greaves, vambraces, pauldrons, belts, helmets) should be bound to one joint
  each. A rigid piece that spans a bending joint (a greave over the knee) tears or lets the limb
  through. Split it at the joint (cuisse above, greave below).
- Boots and gloves: the hose or sleeve under them must end inside the boot or glove at every pose.
  Give the boot top and the glove cuff room.

## Mesh hygiene

- Faces wound consistently outward. Inside-out strips, and panels that overlap at a seam with
  faces turned in, draw as streaks (the tunic's front seam did this).
- No zero-area sliver triangles at seams. Clean normals at the crotch and armpits: dressing uses
  normals to decide what covers what.
- `hidesBodyVertices` only names skin that the garment really covers in every pose. Normally two
  garments must cover the same face and both must still be drawn after
  dressing. Hose left out under a gambeson no longer hides the hip.
  The closed gloves (`tailored/gl_leather`) are the one exception. Use its own mask
  where the fitted glove still covers complete hand and finger triangles. Never
  apply that rule to an open glove. Run `armour_fit_on_exported_bodies`
  when changing gloves, mail or the skeleton.

## Mobs, belts, capes and hair

- Mobs' skirts are stiff and their fighting stance is a deep crouch, so mobs are dressed against
  their own clips (`humanoids::way_clips` → `Wardrobe::check_in`) and `tucked` (Engine
  `DressStyle::tucked`): hose is laid closer to the leg where it would come through a tunic, and
  the cloth under a belt moves with the belt. Players' skirts swing, so players are not tucked:
  tying the cloth to the belt stretches it more than their gate allows.
- A strap (`belt`, `sash`) is lifted over what is worn under it, for everyone, also over a skirt that hangs off the
  body (Engine `dress::strap::lift_out`).
- Skin that is bare in one of its clips is never left out of a mob, also where it comes through a
  garment in another: at an arm hole one would see through the arm.
- Long hair lies on the outside of a `mantle` down the back and moves with it
  (`outfit/long_hair.rs`). In front it hangs into the collar.
- A `mantle` does not cover the big shoulder plates (`sh_plate`), nor a robe's wide sleeve a bracer:
  an outfit has one or the other, and `HumanoidSpec::check` refuses both.

## Checks before you merge

The fast tests don't dress garments. These are slow tests: they run only when Arnd starts or
approves them, so ask him first. Run them in release from `game/`:

- `every_base_wears_every_kit_without_clipping`: the clipping gate. It is a ratchet against
  `game/clipping-baseline.json` (`[through, tears]` per base and kit). `GATE_BASES=a,b` narrows
  it, and `GATE_UPDATE=1` writes counts that went down. It counts vertices that come through, not
  holes. It looks 15 cm outside loose cloth and 3 cm outside everything else.
- `a_shirt_stays_under_a_jerkin_in_runs_and_staff_strokes`: tunic and jerkin without a belt, in the
  runs and strokes of a staff, against the same baseline and with the same switches.
- `legs_never_show_through_any_kit`: at most 10 cm² of leg skin shows through in any base and kit
  (`engine::dress::exposed_skin`). It catches holes, which the gate can't see.
- `the_base_outfit_stays_over_the_skin_while_standing`, `starter_leggings_stay_covered`.
- `no_mobs_clothes_come_through_each_other`: the same count for every humanoid mob, in the clips
  it moves in (standing ready, walking, running, striking), against `game/mob-clipping-baseline.json`. `SOLVANE_TEST_FACTION=<id>` narrows it.
  To look at them: calibration `humanoids`, with `HUMANOIDS_VIEW=walk` for the row in a stride.
- Look at it. Shoot idle, walk and jog from the front, side and back on a few peoples, including
  goblin, halfling and giantkin (the extremes). Compare before and after side by side. A number
  that goes down is not enough on its own: the meters can miss what a picture shows.

The history of these problems and the meters is in the project memory notes on cloth clipping and
leg holes.
