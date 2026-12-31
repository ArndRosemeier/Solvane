# Cinderwick Underways survey

[Design brief](underways.md) · [Review](https://github.com/ArndRosemeier/Solvane/pull/811#issuecomment-7914714829) · [Route concepts](../../calibration/underways/concept/README.md)

## The walk from market to inn

The [Underways walk](../TESTING.md#underways-walk) is part of Veridia.
The [first route](../../data/dungeons/underways.json) links two entrances,
the optional parapet and the salt cellar. Ask Cora Cork about cheese at
level 3 or Tiz Flux about her snail at level 4. The [quests](../../data/world/veridia/quests.json)
are independent. Anyone can explore. The host saves the repair and each
quest holder can inspect it at the court. The window sketch belongs to
the character who saw it.

The [encounters](../../data/encounters/underways.json) include three pulls on the
lower channel. The fourth is down a side passage from the loft. Violet
drops lead to the [salt cellar](../../calibration/underways/concept/salt-cellar.md).
The apprentice can charge up to 8 m. Both ends of the charge stay within
6 m of home, leaving a clear floor for the full 1.25 m hit radius.

The market grate and inn hatch use bounded cuts instead of the wide
daylight approaches. The inn's floorboards, foundation, collision and
street navigation all leave room for the same ladder. The closed lid
supports a walker. A player can unbar it only from the last rungs below.
The host saves that change and shares it with guests. Discovery uses a
12 m radius for each entrance so a walk along the street between them
doesn't reveal both.

The lower route runs about 254 m past a fixed settling pool. The dry
maintenance passage takes about 262 m. Both lead to the casks and the
inn. The optional inspection walk runs about 101 m from the court to the
middle of a guarded gantry. The [route tests](../../areas/tests/underways.rs)
check floor support, grade and clearance. The town integration test draws
Cinderwick, checks both exits against the town's collision boxes and
restores positions on the surface, at the landings and in the shafts.

The [new view](../../calibration/underways/README.md) runs 154 m from the
gantry to the amber window, with a shallower angle than the original
probe. The distant silhouette runs independently of the keeper at the far end. The support
cables terminate in the rock below the streets. The sight lines pass in
both directions. A GPU run must still show that players can recognise the
moving figure at ordinary exposure.

## From the sluices to the Heart

The full Warren has 74 chambers, including the pool and the abyss, and
87 passages. The [notices](../../data/world/veridia/underways_signs.json)
show the next turn and the danger beyond a boundary. The first visit works
with the freight and tower grilles shut. The [route tests](../../areas/tests/underways.rs)
check connectivity with either approach removed and sample the centre and
both shoulders every half metre. Only the sea approach requires a swim.

| District | Levels | Approach and return |
| --- | --- | --- |
| Crooked Drains | 3–5 | Start at the market. Follow the spoons past the split. |
| Forgotten Cellars | 4–7 | Return through the inn. Look for wet prints in the loft. |
| Lanterncap Wood | 6–10 | Take the west passage from the sluices or the aqueduct ladder. Follow the dry rim to the reed stairs. |
| Rustworks | 8–12 | Take the vat ramp from the cooperage or descend at the factory. Release the freight grille from the chain loft. |
| Below Market | 10–14 | Meet at Nettle’s inn by the reed stairs and Lamp Street. Take the farm well back to daylight. |
| Blackwater | 12–16 | Follow the towpath to the ferry stairs. The sea cave joins at the net pier. Three ways to Netbreaker: the jetty, the fisher gate, or the brood shore below the shore stair ([page](underways_blackwater.md)). |
| Inverted Towers | 15–19 | Follow the oil cellar chute to the anchors. Open the return to the map stairs from above. |
| Buried City | 18–23 | Join the two roads on the boulevard. Climb to the keeper from the west end. |
| Heart of the Machine | 22–26 | Descend from the procession to the red pipe and follow the works past the Pressure Regent. Return to the bell at the market grate. |

Every passage over 40 m has somebody in it, about one creature per 41 m.
Four beginner ways stay quiet on purpose: the runoff below the market
grate, the maintenance walk, the overflow and the barrel ramp to the inn.
No pack reaches a ladder, the shops of the Below Market, the net pier or
another room listed in `underways_ladders_refuges_and_deep_pulls_are_separate`.
`underways_has_somebody_along_every_long_passage` guards the first rule.

The [deep walk](../TESTING.md#the-below-market-and-the-flood-engine)
covers both sides of the sketch, safe binding, split groups and the final diversion.

## Original survey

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

## Gameplay checks

1. Keep the automatic floor and route checks green. Verify the camera in each shaft and the map pins during a continuous walk. Check that the open market grate looks distinct from the dangerous Bilge Grate.
2. Walk a short and a tall character and a companion down and back, including a guest joining after the host unbars the hatch from below. Check the closed floor, the open ladder, both landings, all nearby shops, the original street route and a reload on each side. Require a dry path out past the fixed pool.
3. On a real GPU, check the lit window and the moving silhouette at ordinary camera height. Compare the down view and the return view with the broken sill. Use the [concepts](../../calibration/underways/concept/README.md) at gameplay exposure, with fog, lantern and falling water. Reject a reveal that needs zoom, a lighting override or an active distant population. Check the hitch log with the party split.
