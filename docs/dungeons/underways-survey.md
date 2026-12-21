# Cinderwick Underways survey

[Design brief](https://github.com/ArndRosemeier/Solvane/blob/codex/cinderwick-first-adventures/docs/dungeons/underways.md) · [Review](https://github.com/ArndRosemeier/Solvane/pull/811#issuecomment-7914714829) · [Route concepts](../../calibration/underways/concept/README.md)

**Hold the cheese quest.** The first decision covers the market-to-inn outing at levels 3–5. Later districts need a separate decision. The two unresolved questions are whether a traveller can actually walk through the paving and the taproom floor, and whether the same landmark reads from both sides of the dark drop.

Run [the survey](../../game/examples/underways_survey.rs) from the repository root.

```sh
cargo run --locked -p solvane_game --example underways_survey
```

The example loads Veridia, the Cinderwick town plan and resident posts. Its test Warrens exist only in memory. A successful exit confirms the clearance checks and the expected rejection of the close pair. Compare the printed positions with the measurements below when the town changes. Nothing is installed in the world.

## Two thresholds

| Candidate | World X, Y, Z in metres | Clear radius | Floor |
| --- | --- | ---: | --- |
| Market grate | −1497.00, 8.39, 3472.00 | 4.30 m | Paved ground |
| Inn 16, local (2.25, −2.75) | −1495.11, 2.19, 3582.38 | 1.70 m | 1.33 m of solid floor and foundation at the centre, terrain at Y = 1.62 m |

The survey chooses the widest clear spot on a 1 m grid inside the market polygon and a 25 cm grid inside the open inn. It keeps clear of town collision boxes, streets and roads, the central 4 m of the market, a metre around each resident post, and the gate circle and Athenaeum pads. Inside the inn it also protects the door approach, activity spots and service routes with 2.4 m of headroom. The measured radii describe candidate space. Stair runs and working lids still need a collision test.

**No-go for daylight mouths.** The [entrance validator](../../areas/src/dungeon/mouths.rs) rejects the pair at **110.39 m** apart. Moving only the second mouth to a horizontal distance of 128 m passes. In that control the market tunnel faces east and the ground 13 m east of the grate rises **16.61 m**.

Each [outdoor approach](../../areas/src/dungeon/hollows.rs) can reshape terrain within 64 m and raise a ridge behind the entrance. Relaxing the spacing check would put that terrain treatment in the middle of town. Mixing a walk-in and a portal gate also fails validation.

## Below town

**The underground test fits.** The padded box runs from (−1578.5, −215.5, 3370.5) to (−1435.5, −8.5, 3587.88) m. Minimum sampled cover is 9.57 m and the nearest coast is 17 m away. The box clears the Under-Vaults by 69.5 m, Boiler Sink by 418.9 m and the Lost Assay by 460.7 m. The floor at Y = −20 m between the two sites stays dry in all three sample lines.

At that depth, connecting to the surface still requires 28.39 m of descent from the market and 22.19 m of ascent to the inn. At the [maximum tunnel grade](../../areas/src/dungeon.rs) of 0.36 those slopes alone need about 79 m and 62 m of horizontal travel. Test a folded route with landings before placing encounters.

The bore and a separate sealed void 200 m tall are pieces of one temporary Warren. A tall chamber keeps the top in rock. The normal shaft piece would open to the sky. The probe never applies the test site's default yard or gorge to the continent.

The horizontal bounds must stay clear of every existing Warren, even at different depths. The [continent](../../areas/src/continent.rs) looks up the first Warren covering that column. The survey samples terrain on a 1 m grid across the rounded-out bounds and requires 4 m of cover above the padded roof, positive coast distance and clearance from the embassy and archive pads. It checks floor height, water and headroom every half metre along the bore centre and 0.5 m either side.

## The window and reverse view

**Clear through bare rock, visibility unproven.** All 18 rays passed between the upper mark (−1492, −24, 3442) and the lower mark (−1555, −171, 3442), 159.9 m apart.

The same two marks serve as eyes and targets. Each view samples the centre, corners and edge midpoints of a 3 × 4 m vertical rectangle through [Warren::clear_line](../../areas/src/dungeon.rs). The 63 m horizontal run and 147 m drop give a steep 66.8° angle. At 720p and 70° vertical field of view, a standing 2 m figure projects to about 2.5 pixels high near the centre of the frame. Test sideways motion against the amber opening before adding detail.

## What must pass before the outing

1. Give the town floor a bounded opening. Keep the outdoor spacing rule intact. For the grate, cut the terrain and paving only inside the agreed outline. For the inn, use the same opening in Engine's floor mesh and solid boxes, including any foundation. Exclude the outdoor yard, ridge and entrance arch from both. Preserve independent discovery pins and the same Warren floor for movement, map, camera and recovery.
2. Walk a short and a tall character and a companion down and back, including a guest joining after the host unbars the hatch from below. Check the closed floor, the open stair, both landings, all nearby shops, the original street route and a reload on each side. Require a dry path out with the fixed pool and either grille position.
3. On a real GPU, put a single lit card and a moving silhouette at the lower mark. At ordinary camera height check the down view and the return view with the broken sill and crab. Compare with the [concepts](../../calibration/underways/concept/README.md) at gameplay exposure, with fog, lantern and falling water. Reject a reveal that needs zoom, a lighting override or an active distant population. Check the hitch log with the party split.
