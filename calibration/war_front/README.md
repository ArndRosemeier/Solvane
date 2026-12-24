# The Korrath Line (a war front)

Two orc camps fight without end just north of the Shattered Pillar (`data/world/veridia/fronts.json`,
`areas/src/fronts.rs`, `game/src/host_front.rs`, `game/src/camps/war_camp.rs`). To look at it, start a
run 45 m to the side of the line:

```bash
SOLVANE_DEMO=0 SOLVANE_AT=4276,-1602,-32 python <Engine>/tools/verify.py solvane_game \
  --manifest-path Cargo.toml --frames 1200 --shots 300,600,900
```

A side lets be whom it would take (`takes` in `fronts.json`): both leave a drakeborn alone, while a human is hunted
by the Iron Tusk within their sight. From 45 m one can stand and watch.

## Concept views (`concept/`, meta/muse-image-2, 2026-12-24)

Painted from the description alone, before any code. Each prompt began: "Photorealistic next-gen fantasy
game screenshot, physically based rendering, third person game camera, no HUD, no text. Setting: a dry
red-earth steppe with yellow grass, low red sandstone mesas far off, warm late afternoon light with haze."

- `far.webp`: the battlefield from 250 m, two leaning columns of black smoke, crimson banners left,
  rust and iron-grey ones right, a churned strip with stakes and broken carts, the broken pillar behind.
- `line.webp`: no man's land with stakes, spears, split shields, a smouldering overturned cart, a trench,
  bones, orcs fighting in pairs.
- `camp_tusk.webp`: a ring of stakes, a big war drum, a man-high brazier, rust-red banners, a watchtower,
  hide yurts, a war chest on a rug, weapon racks.
- `camp_fang.webp`: black hide lean-tos, a barricade of carts, bones and thorn, blood-red banners on
  crooked poles, a bonfire with black smoke, a drum, a skull totem.

What they teach: the smoke of both camps with the pillar between them is the landmark from afar. The camps
must differ at a glance, one ordered, one scavenged. What makes the strip between them a battlefield is
what lies on it: broken carts, stakes, shields and bones.

## Paint-overs (`reference/`, meta/muse-image-2, 2026-12-24)

Our own frames repainted from the same camera ("Repaint this same frame of a fantasy game, same camera,
keep every shape and figure where it is ... rich detail at every scale: trampled brown-red earth with ruts,
footprints, chips and litter, warm low afternoon sun, crisp contrast").

- `line.webp`: the fight on the line, seen from its side.
- `blood_fang.webp`, `iron_tusk.webp`: inside each camp, from its gate.

What they ask for: the trodden ground is broken up by ruts, chips and litter instead of one flat red, and
the smoke over a camp lets the sky through.
