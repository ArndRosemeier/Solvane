# War fronts

Two peoples fight without end, a war along a chain of stretches that each have their own levels, camps and
ground (`data/world/veridia/fronts.json`, `areas/src/fronts.rs`, `game/src/host_front.rs`,
`game/src/camps/war_camp.rs`):

| War | Stretches (levels) |
| --- | --- |
| Downs: Valenport yeomanry against Cliff-Bandits | `hurdle_field` (2 to 4), `thorn_hedge` (5 to 7), `broken_wheel` (8 to 10) |
| Korrath: Blood-Fang exiles against Iron Tusk | `cracked_wells` (5 to 7), `goat_fold` (8 to 10), `thorn_cut` (11 to 13), `korrath_line` (14 to 17), `long_grave` (18 to 20) |
| Marches: Dawnwarden Inquisitors against the Ossuary Court | `linen_ponds` (20 to 24), `pyre_rows` (25 to 29), `tolling_field` (30 to 34) |

## One stretch by itself

`game/examples/war_front.rs` draws the camps, the field and the works of a stretch on the real shape of the land,
without soldiers and plants, in a minute. A view is `where:eye>target` in metres, `where` being a camp (`0`, `1`),
the middle (`m`) or a work (`w3`), +z ahead of it and heights over the ground:

```bash
cargo build --release -p solvane_game --example war_front && cd game
FRONT=hurdle_field FRONT_VIEWS="0:11,5,34>0,1,4;m:34,7,-20>0,0,8;w1:9,2.6,-14>0,1,0" FRONT_HOLD=8 \
  ENGINE_VERIFY=/tmp/front ENGINE_VERIFY_FRAMES=25 ENGINE_VERIFY_SHOTS=7,15,23 ../target/release/examples/war_front
```

`cargo run --release -p solvane_game --example front_works` looks for level, open ground for the works of every
stretch and prints them for `fronts.json`. A stretch and its works keep clear of the mouths of all dungeons, the
small ones too (`no_front_lies_on_the_mouth_of_a_dungeon`).

## In the game

The Korrath Line lies just north of the Shattered Pillar. To look at it with its soldiers, start a run 45 m to the
side of the line:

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

The other stretches, painted the same way before their camps and fields were built (setting: "rolling green chalk
downs with hedges and sheep far off, soft daylight" or the steppe as above):

- `camp_yeomanry.webp`: straight rows of canvas wall tents, a cook spit, barrels and sacks, blue banners, a fence of
  stakes and hurdles. `camp_bandits.webp`: a ring of stolen carts and logs, patched sacking tents, a gibbet cage, rags.
- `pasture.webp`: a muddy lane through flowers, wicker hurdles knocked over, a cart, a trough, broken shields.
- `thorns.webp`: felled thorn piled in long hedges to both sides, points outward, rags caught in it.
- `wells.webp`: two stone wells, a trough, trampled mud, spears left standing.
- `bones.webp`: antler totems, ribs and skulls, cairns, banners planted in the graves.

- The war of the Ashen Marches (setting: "a blighted grey-ochre heath with dying birches, pale ash on the ground,
  overcast light"): `marches_far.webp`, white banners and fires left, blue lights and a barrow right;
  `marches_field.webp`, smouldering pyres, gravestones, open graves; `camp_dawnwarden.webp`, white tents round one
  great fire, a tower, sun banners; `camp_ossuary.webp`, an open book on a heap of skulls, coffins on end, barrow mouths,
  every flame pale blue. Warm light against cold light tells the two sides apart from any distance.
- The war of the Sundered Coast (setting: "a windy limestone clifftop above a blue sea, pines, dry grass, broken old
  terrace walls"): `coast_field.webp`, scorched ground between broken walls, bronze shields lying about;
  `camp_vanguard.webp`, red and gold awnings on spears, sun shields in a rack, a fire bowl; `camp_shattered_fang.webp`,
  a coiled stone serpent among leaning basalt fangs, reed huts with shed skins, green fire.
- The War of the Flats (setting: "a frozen valley of blue ice and trampled snow under jagged peaks, low cold sun"):
  `north_field.webp`, a mammoth's skeleton, claw furrows as long as a cart, spires of ice, a giant's hammer;
  `camp_thanes.webp`, slabs of slate on props, tusks and a horn, everything in a giant's size, orange fire;
  `camp_broods.webp`, a nest of eggs under a sail, no wall but blades of ice, violet fire.

What they teach: each field is known by one thing seen at once (hurdles, thorn, wells, totems), and what bars the
way lies in long rows, not in single pieces.

## Paint-overs (`reference/`, meta/muse-image-2, 2026-12-24)

Our own frames repainted from the same camera ("Repaint this same frame of a fantasy game, same camera,
keep every shape and figure where it is ... rich detail at every scale: trampled brown-red earth with ruts,
footprints, chips and litter, warm low afternoon sun, crisp contrast").

- `line.webp`: the fight on the line, seen from its side.
- `blood_fang.webp`, `iron_tusk.webp`: inside each camp, from its gate.

What they ask for: the trodden ground is broken up by ruts, chips and litter instead of one flat red, and
the smoke over a camp lets the sky through.

`trampled_field.webp` and `trampled_camp.webp` (2026-12-25) repaint two frames of the Goat Fold on the real land. Prompt:
"Repaint this same frame, same camera, keep every shape ... the flat dark red sheet of ground becomes real trampled desert
ground of a battlefield: pale orange dust scuffed over rust-brown earth, churned patches, dragged ruts, cracked clods,
broken red stones, splinters and dry straw, fading raggedly into the surrounding orange sand". The ground is `Trodden::lay`
in `game/src/land.rs` with the sets `red_trampled` and `red_ruts`. The example has no regions, so look at the ground of a
stretch with the continent scene, from `calibration/continent` (about three minutes):

    CONT_VIEW=shot_list CONT_AIR=off CONT_HERO_FRAMES=6 \
    CONT_SHOTS="3470,-1985,3,3440,-2030,0.5;3405,-2050,3,3361,-2072,1" ../../target/release/continent
