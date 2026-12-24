# The Concord Span by itself

`game/examples/concord_span.rs` draws only the bridge and the Drowned Teeth, as the game
builds them, over a coarse mesh of the real land and a calm sea. It is ready in under a minute
where the whole of Cinderwick takes twenty, so use it to judge shapes, and the game itself to
judge light, land and neighbours.

```bash
cd game && CONCORD_VIEWS="-130,14,300>0,34,240;-1,33.7,118>0,38,190" CONCORD_HOLD=10 \
  python <Engine>/tools/verify.py concord_span --manifest-path Cargo.toml --shots 8,18
```

A view is `eye>target`, metres from the bridge's northern foot, with y over the sea. The road lies
at 32 between z 40 and z 640, the refuge at z 360. `CONCORD_HOUR` sets the clock.

## The Drowned Teeth (2026-12-23)

The land raises them as smooth cones. `towns/landmarks/concord/teeth.rs` lays the rock over them:
sheets standing on edge along one strike, jointed into blocks, hard ones left proud, every top a
rough break. Two first tries laid level beds and looked like cushions, then like stacked cubes.
`reference/teeth.jpg` is a paint-over (Meta Muse) of the first: take its sharp edges, the dark wet
band at the waterline and the fallen blocks at the foot, not its level courses.
