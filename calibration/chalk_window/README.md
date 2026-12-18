# The chalk window

This is a calibration on the Suncoast approach in real Veridia. The playable
map does not opt in. The six stops separate a rendering defect from a
composition problem. A person looking down the road should see through the
opening long before the closest voxels load.

## From the village to the far side

The pictures in this table are game captures. The [paint-overs](reference/README.md)
record the ImageGen targets and prompts separately.

| View | Earlier pass | Current |
| --- | --- | --- |
| 1.12 km | | [Distant opening](shots/distant.png) |
| Village | [Only the base terrain in the distance](shots/before.png) | [Approach](shots/approach.png) |
| Road | [Before breaking up the smooth piers](shots/smooth.png) | [Under the dipping beds](shots/road.png) |
| Entrance | | [Last stretch of road](shots/entrance.png) |
| From below | | [Beneath the roof](shots/below.png) |
| Reverse | [First visible span](shots/return-blockout.png) | [Return to the village](shots/return.png) |

## Reproduce the comparison

Run from the Solvane workspace with the Engine checkout beside it.

```powershell
$env:SOLVANE_MUTE = "1"
$env:ENGINE_MUTE = "1"
$env:CONT_VIEW = "window"
$env:CONT_HOUR = "15.5"
$env:CONT_STOP_FRAMES = "12"
$env:ENGINE_HITCH_LOG = Join-Path $PWD "target/window-hitch.log"
$env:ENGINE_HITCH_MS = "25"
python ../Engine/tools/verify.py continent --manifest-path Cargo.toml --width 1376 --height 768 --frames 72 --shots 11,23,35,47,59 --out target/window
```

| Frame | View | Look for |
| --- | --- | --- |
| 11 | 1.12 km | Air under the lintel and a recognisable skyline |
| 23 | 419 m | Both abutments reaching the ground |
| 35 | 187 m | Scale against the trees, continuity where ground tiles meet voxels |
| 47 | 81 m | Legible road and weathering at the base |
| 59 | Under the arch | Ceiling above the road, clear sight through the other end |
| 72 | 212 m in reverse | A different silhouette from the return route |

These are stops with deliberate streaming waits. Use a continuous run for
frame timing. To run it in real time, keep the same mute and log settings,
set `CONT_VIEW=window_ride` and `CONT_SPEED=18`, then use
`cargo run --release -p continent`. It exits after 640 metres.
The calibration probes the loaded volume looking down from
the road, up into the roof and down from above the headland. The report
gives the elevations in metres. A second check follows the air passage.
A third probes the causeway every metre
along 208 m at the centre and 2.8 m to each side, comparing the first
solid below a four-metre clearance against the existing road grade.

## Build another

Use `ChalkWindow::new` with the ground point below the opening, bearing
through the opening in radians, scale and seed. The recipe cuts one
irregular breach across sloping strata, buttresses and two unequal
shoulders. The upper and lower surfaces come from the same signed solid.
`LandLoader::with_chalk_window` supplies the placement, `Land::density`
adds it before dungeon carving and `Land::solid_above` supplies the
rotated bounds to both near and far workers.

Use [the concept studies](concept/README.md) to judge composition. The
first view calls for layered headlands, a strong slope to the rim and
small trees that explain the scale. The second asks for broken beds and
a dramatic ceiling on the ordinary route.

## What changed the silhouette

The first arch had smooth noise displacing nearly parallel joints. Even
the hard corners were lit with the blended normals of a grassy bank.
The new recipe interpolates linearly over triangles at several scales.
A bed can recede for a few metres, a fault can shift the entire face,
and an inclined plane can split a pier. The rock shader uses the actual
triangle faces for most of the lighting. Only the vegetation clusters
still use smooth noise in this recipe.

Use the reverse view to check the skyline. A fault that displaced the
rim as a function of elevation left a plate of rock suspended over one
shoulder. The rim now depends on horizontal position and the outer
corners recede as the cap thins. Run the slow regression with

```sh
cargo test --locked -p solvane_game --lib -- --ignored the_chalk_rim_stays_attached
```

It queries the real generator and flood fills the four-metre grid from
the feet of the piers, including diagonal neighbours. It covers this
placement and seed. Other scales and rotations need their own checks
before placing them on a playable route.

## Measured in Solvane 0.590 with Engine 0.415

The centre of the road was 49.26 m above sea level, the underside
126.02 m and the top 162.95 m. All 627 road probes passed.
The approach, underside and reverse use the same generator as the
distant view. They sample one particular position, scale and seed.

The muted 640 m continuous calibration at 18 m/s on an RTX 5070
(Vulkan) had two startup rows in the frame log. After those, 8,427
frames had a median interval of 3.99 ms and a 95th percentile of
6.58 ms. The longest interval was 21.92 ms. The hitch log only
recorded startup. These are camera timings with a prepared world.
Gameplay with a character and combat still needs profiling.

The arch is a terrain experiment. It still stands alone in fields.
The distant triangles and the repeating grain under the lintel are
visible, and backlight reveals small bright gaps near the reverse lip.
Before enabling this on the live map, carry the rock into the surrounding
hills, check the transition to cultivated land, and audit navigation,
planting, spawns and restoration on each usable surface.
