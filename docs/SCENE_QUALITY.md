# The Solvane scene quality bar

**The place should be unmistakable from the path a player actually takes.** Hide the HUD. Stop at an unplanned bend. Can you tell where you are, what happened here, where you could go and what you might want to examine? Turn around. The illusion should survive.

Use this on a stretch of hillside, a single room, a repeated encounter recipe or a whole city. The [art direction](../world_bible/05_visual_art_and_engine_direction.md) sets the identity of the world. [AGENTS.md](../AGENTS.md) sets the reference and test workflow. This guide tells you how to judge the result.

## Decide what the player will remember

Before touching geometry, write a sentence a player could use to give directions. “Follow the pale arches over black water until the crane swings into view above the copper roofs.” Pick three visible relationships in the concept that make that sentence true. Draw the route through them. Reserve the empty space it needs.

![Cinderwick concept with the bay, a street and the beach](../calibration/outer_isle/concept/brass-quays.png)

Read the three distances together. The bridge gives the island scale. The suspended load ties the skyline to the street. On the beach, a stranded boiler tells you who uses these waters. Repeating the same construction at a different scale can connect places separated by a long walk.

## Review a scene in this order

| Check | How to judge it | Send it back when… |
| --- | --- | --- |
| Silhouette | Shrink the approach to a thumbnail. Name the landmark, the horizon break and the gap you walk through. | Only a map label distinguishes the place, or every ridge, roof or arch has the same outline. |
| Route | Follow the intended path at character height, then approach from the other side. Look for a reveal, a decision and a landmark to find on the way back. | A road dies at a wall, the apparent exit is scenery or the camera loses the player. |
| Construction | Trace visible weight to the ground. Follow water downhill, a cable to its drum, a web to rock, a stair to its landing. | A connection depends on the camera hiding a gap or an object floats at another level of detail. |
| Material | Inspect the largest uninterrupted surface at arm’s length and across the room. Find a large colour change, construction joints, then grain or chips. | The eye can count texture repeats, everything shines alike, or one noise pattern covers unlike materials. |
| Evidence of use | Pick an activity or natural process. Point to its source, its traces and the quiet area it spared. | The same props or damage could be scattered anywhere with no change in meaning. |
| Light and motion | Watch a full cycle from the travel direction. Check the darkest intended state and the brightest. | A glow flattens the room, the objective needs the HUD to be seen, or moving pieces visibly disconnect. |
| Play and cost | Try the interaction, retreat, return with a companion and revisit after streaming. Check the actual route, sight, frame log and memory. | Dressing changes who can reach or see whom, vanishes on return, grows without bound or stalls play. |

Fix the first failing row before spending a day on the last chips of paint. A quiet meadow, polished altar or bare cliff can be deliberate. Leave a place for the eye to rest and keep combat cues distinct.

## How to get there

1. **Start with the unbuilt place.** Make independent concept views from the description. Include the approach, an ordinary walking view and a close point of use. Record the prompt, model and lessons beside the concepts. Challenge a dull layout here.
2. **Prove the route in blockout.** Give the place its real grade, collision, door swings and camera clearance. Check scale with a character. A player should be able to follow a visible road through its gate, stand on the quay and use a counter from the expected side.
3. **Lock the cameras.** Save the actual build, seed, start, eye and aim, time, weather, aspect, frame numbers and streaming state. Paint over the same frame with the same shapes. Keep concepts and paint-overs clearly labelled. Preserve raw frames locally. Follow [calibration](../calibration/README.md) for the comparison workflow.
4. **Turn differences into work.** At thumbnail size, compare the largest light and dark masses. At full size, pick the emptiest foreground patch and count visible layers in both views. Name what is missing and where it belongs. “Mud gathers between the well and the stalls, thinning on the open cobbles” is actionable. “More detail” leaves the placement to chance.
5. **Build a repeatable rule.** Use a real anchor, a bounded footprint, a stable seed and a reason to skip. Work in groups with unequal heights, spacing and occasional absences. Preserve negative space between groups. Anchor growth to shelter, runoff to a sill, repairs to load or wear. Let the same cause survive the transition from distant colour to nearby geometry.
6. **Shoot again.** Match the baseline and reference, then look beyond them. Inspect ordinary stretches selected before looking at the results. For procedural areas, paint over several random walking frames too. Check the least flattering turn, a second instance and the reverse view. A polished postcard alone leaves the route unfinished.

## Examples from the world

These are art targets. Treat each as a question to ask of an in-game frame.

### Wilderness, roads and crossings

![The woodland lane framed by stairs, trunks and hanging branches](../calibration/pineward/reference/lane.png)

Squint at the lane. The trunks and stairs pull the eye toward the bright gap. Needles, pots, cut timber and roots mass at the edges. Keep that rhythm when the buildings disappear. On a slope, break the distant colour into shelves where soil can collect. Near the player, resolve those same patches into moss, scrub, flowers and fallen matter. Keep exposed rock, cliff faces and flood channels distinct. Check which GPU scatter rules share each material layer. Painting a surface can also plant it, even with the ordinary grass mask at zero. Check both banks, bridge ends and the uphill view. Watch what happens as the scatter fades.

### Caves, camps and small discoveries

![Saltwick Cut with a recessed timber threshold and strata turning over it](../calibration/hollows/reference/saltwick.png)

The strata bend around the entrance. The dark recess and two small lights make the door readable through the grass. Carry a material or activity through the threshold. Give a camp a working side, a resting side and a clear way in. In a nest, check each strand against actual support. Inspect from the side and from inside looking out. Reject identical room rhythms, grass suspended in the cut and an exit that makes the camera plunge.

### Interiors, dungeons and encounters

![Saint Veyn’s nave with a broken sun, working tables and pools of candlelight](../calibration/saint_veyn/nave/reference/wards.png)

The broken sun orients you across the hall. Candle groups lead to objects that can be used. The floor catches the light between them. Preserve dark intervals so a lantern matters. Give each room a former purpose and a current danger. Show a destination through a breach or grille, let the route change elevation, then reveal a shortcut from the other side. Read the fight from a solo player's camera with a companion nearby. Check telegraphs against the floor, interaction range through bars, cover, retreat and the way back after a reset.

### Settlements, harbours and machinery

![Paint-over of the Cinderwick harbour camera](../calibration/outer_isle/reference/harbour.png)

Compare the layered roofs with the spaces between chimney groups. Look for dark ground beside the traffic lane, pale rock under low plants and small warm accents below the skyline. A market can feel in use through a well rope, split shade cloth, stock waiting to move and wear at the seller's feet. A crank, cable and load should agree throughout their cycle. This fits Solvane's solo and small-group world without a simulated workforce.

## Worked example for the next implementation

| Symptom | Find the owner and change the rule there | Guard |
| --- | --- | --- |
| A green slope goes bald across the bay | [Slope cover](EXPANSION.md#green-ledges) uses the same coordinates for terrain colour and nearby shrubs. Reuse an existing ground set at the same pitch. | Inspect the approach and retreat. Check the combined outdoor and cave palette limit. |
| A house looks freshly stamped | In [market.rs](../game/src/towns/landmarks/valenport/street/market.rs), follow each storey's actual front and openings. Leave the door and shutters free. Train ivy on spare masonry. Hang the upper growth from troughs. Start rain marks at the sill. | `trellises_leave_the_outer_openings_and_an_empty_strip_clear` and `rain_and_spalled_masonry_stop_inside_the_sill_bay`. |
| Wares float or a seller clips through the counter | Recover the lowest fitted foot from the same fixture mesh and terrain as the stall. Account for the 2 cm sink. Compose stock in that frame. Keep the buyer and seller sides clear. | `market_wares_keep_the_seller_and_shoppers_clear`. Check the side view. |
| Dust never shows on the square | [Wear::bake](../game/src/towns/wear.rs) stamps existing building polygons and fixtures once. `MapTowns::paint` trades some paved weight for dirt before `lay_town` consumes it. Full pavement otherwise masks the earth. In the first comparison, splitting dirt almost evenly between two layers left the raised stones dominant. Increasing rut mud then grew reeds at the well. Use dry trodden earth here. Check the result from across the square. | `grime_stays_local_and_preserves_coverage`. Verify street boundaries and unchanged green. |
| The quay still looks clean | Terrain paint stops under the quay. Engine’s `settlement/harbour/flags.rs` lays the working lane and drain on the original deck. Follow the measured waterfront around bends. Keep the same stone courses, wear and joints at the boundary between levels of detail. See `paving_covers_a_bend_once_and_keeps_the_same_seams_at_both_distances`. In [street.rs](../game/src/towns/landmarks/valenport/street.rs), fit groups to the quay floor, keep pier approaches clear and place chips at cargo feet. | Check all rotated corners, poles, fixtures and stack heights. Reuse the same pose for drawing and collision. See `freight_matches_the_solid_and_stays_below_the_lamps`. |
| The scene hitches as it comes into view | Prepare on the owning worker. Batch by material, reuse existing shaders and submit in small steps. Towns use [Art::spawn_some](../game/src/towns/landmarks.rs). Keep ownership through unload. | Review `hitch.log`, draw batches and memory before and after a round trip. A camera tour diagnoses composition. Use a normal walk for gameplay timing. |

For another environment, find its equivalent owner in the [canonical spine](../AGENTS.md#canonical-spine). Keep placement decisions there. Write a small boundary test for the case where a detail must be omitted. Test real anchors and clearances on the map in the focused slow suite.

### Reproduce the Cinderwick comparison

Use the [approved run procedure](TESTING.md#runs-on-arnds-pcs) and [verify settings](TESTING.md#verify-runs-the-harness). In an isolated checkout with a fresh output directory and disposable saves, use the [extended camera list](../calibration/outer_isle/reference/market-tour.txt) as one line. The first view repeats to let the tunnel clear. These are the shot settings for a muted session from the repository root, before launching the built game from `game/`.

```powershell
$env:SOLVANE_TOUR = (Get-Content -Raw calibration/outer_isle/reference/market-tour.txt).Trim()
$env:SOLVANE_START = 'cinderwick:market'
$env:SOLVANE_SHOT = 'landscape'
$env:SOLVANE_MUTE = '1'
$env:SOLVANE_HOUR = '16.8'
$env:SOLVANE_CLOCK = 'stop'
$env:SOLVANE_WEATHER = 'clear'
$env:ENGINE_WIDTH = '1440'
$env:ENGINE_HEIGHT = '810'
$env:ENGINE_FIXED_DT = '0.016666667'
$env:ENGINE_VERIFY_FRAMES = '1510'
$env:ENGINE_VERIFY_SHOTS = (0..23 | ForEach-Object { 115 + 60 * $_ }) -join ','
```

Set `ENGINE_VERIFY` and `SOLVANE_SAVES` to fresh absolute output and save directories for each pass. Check actual pixel dimensions on scaled displays. Match frame 475 to the [harbour paint-over](../calibration/outer_isle/reference/README.md). Compare 655 and 835 along the quay, 895 across the square, 1195 at the door, 1255 under the windows and 1315 by the well. Inspect the counters at 1375 and 1495. Use the same settings on both revisions.

## What to leave for review

- Identify the build, reference, camera recipe and intended change. Label concept, paint-over, before and after separately.
- Show a matched approach, an ordinary walking view and a close point of use. Include the weakest remaining view and name its largest visible gap.
- Record the route and interaction tested, checks passed or skipped, and any frame or memory regressions. Keep local captures local.
- Leave one specific next improvement. If a required view or gameplay check is missing, mark that part unverified.
