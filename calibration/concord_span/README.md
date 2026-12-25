# The Concord Span by itself

`game/examples/concord_span.rs` draws only the bridge, its yard and the Drowned Teeth, as the game
builds them, over a coarse mesh of the real land and a calm sea. It is ready in under a minute
where the whole of Cinderwick takes twenty, so use it to judge shapes, and the game itself to
judge light, land and neighbours.

```bash
cd game && CONCORD_VIEWS="-130,14,300>0,34,240;-1,33.7,118>0,38,190" CONCORD_HOLD=10 \
  python <Engine>/tools/verify.py concord_span --manifest-path Cargo.toml --shots 8,18
```

A view is `eye>target`, metres from the bridge's northern foot, with y over the sea. The road lies
at 32 between z 40 and z 640, the iron stands between z 160 and z 320, the fallen mast lies at
z 538, the refuge at z 360. `CONCORD_HOUR` sets the clock.

## What the mended middle is (2026-12-23)

Arnd asked whether the bridge was too uninteresting. It was: 680 m, seventeen equal bays and one
thing to touch. Its own history already told of three broken piers, goblin iron and four hundred
signatures, so that is what stands there now:

- bays 4 to 8 fell; two bow ribs carry a plank road over the gap (`mended.rs`), over three stumps
  and the fallen blocks (`mended/ruin.rs`);
- the fitters' gallery hangs under the eastern side with a drakes' nest and an old winch
  (`mended/gallery.rs`, `works.rs`): down through one gate in the parapet, up through the other;
- a ship's foremast bars the eastern half of the southern road (`storm.rs`);
- the fitters' yard beside Concord Rise shows the spare iron and the trial arch (`mended/yard.rs`);
- the Drowned Teeth are bedded, jointed rock instead of smooth cones (`teeth.rs`).

The concept pictures `concept/mended-*.jpg` (Meta Muse, 2026-12-23) were made from the bible's text
before any of it was built. What they taught: one great arch above the road reads from the harbour,
the stumps must stay visible under it, the iron is many colours of rust and never one, and what
hangs below the road needs people's things on it to give the height away.

## The Drowned Teeth (2026-12-23)

The land raises them as smooth cones. `towns/landmarks/concord/teeth.rs` lays the rock over them:
sheets standing on edge along one strike, jointed into blocks, hard ones left proud, every top a
rough break. Two first tries laid level beds and looked like cushions, then like stacked cubes.
`reference/teeth.jpg` is a paint-over (Meta Muse) of the first: take its sharp edges, the dark wet
band at the waterline and the fallen blocks at the foot, not its level courses.

## The lantern houses (2026-12-25)

Arnd, about the film of the bridge: "The 2 buildings look a bit like voxel graphics." They were
boxes with a roof of five green slabs. `towns/landmarks/concord/lantern_house.rs` builds them anew:
a rusticated foot, turned columns with arches, a bracketed cornice and one curved tent of copper
sheets with standing seams. The same caged lamp, smaller, stands on the parapet.

`reference/lantern_house.jpg` is a paint-over (Meta Muse, `meta/muse-image-2`) of the film's own
frame, asked for with "repaint this same frame, same camera", rusticated limestone with a moulded
plinth, four slender turned columns with round arches on all four sides, a cornice on small
brackets, a steep curved tent roof of verdigris copper with standing seams and flared eaves, a
bronze finial and a big glazed lantern hanging inside.

```bash
CONCORD_VIEWS="-1,34,146>-3.2,37,161;-3,35.5,152>-5.6,37.6,160" CONCORD_HOLD=10 CONCORD_HOUR=17.2
```
