# Title screen: the Astronomer's Orrery

Arnd's pick (2026-12-08): concept 2 of the title screen concepts page, with logo A and the
moon-glass shatter as the way into play. Code: `game/src/title.rs`; demo `SOLVANE_DEMO=title`
(opening, a plate picked by key at 8 s, New Character chosen at 12 s).

## concept/
The concept frames from the concepts page (GPT Image 2.6 Sunburst for the hero, Meta Muse for
the beat), from the description alone. What they teach: the menu is the orrery's outer band seen
across the lower third; the globe sits at the centre with rings tilted round it; the open dome
on the right shows both moons; the logo floats top left over dark wall; warm candles low left,
cool moonlight from the opening; the cat on the band is the playful touch.

## reference/
Paint-overs of the pass-3 Engine frame (`shots/pass3.jpg`), same camera, every shape kept.
Prompt in `prompt.txt`. `po_sunburst.jpg` (openai/gpt-image-2.6-sunburst, quality high) is the
target; `po_muse_1/2.webp` (meta/muse-image) agree with it.

Work list from the comparison (pass 3 against po_sunburst):
- walls: ashlar readable, lit warm near candles (ours: near black)
- floor inlay: dark slate with worn brass lines (ours: bright poster)
- a visible moonbeam from the opening onto the orrery, stars in the sky, a stone sill
- the desk and its candle holder in view at lower left
- the band: darker brass, plates in ornate brass frames, cream frosted glass
- bookshelves framed in wood, the telescope in polished brass

## Pass 4 (Arnd's review of 0.140, 2026-12-08)
Arnd: the title popped in before it was ready, the floating labels looked slapped on, the
candles flared like fireworks, the view out read as a flat badly lit picture, and the candle
light flickered on the floor. What changed (`shots/pass4.jpg`):
- held black until every custom material is compiled (Engine 0.205 `World::materials_ready`)
  and the UI pictures are read; the opening then plays as one piece
- the words are engraved in the plates (`tools/title/plates.py` bakes masks; `PLATE_WGSL`
  lights them, runs a sweep of light over the chosen word, the plate springs out with a wobble
  and a few sparks)
- teardrop flames on wax candles with drips; the lamps breathe slowly (about 6 %, under 2 Hz)
  and sit 20 cm above the wick, still, so shadows do not swim
- the night is held 2.2 stops darker than the land's night grade (room lights and glowing
  materials raised to match), moonlit cumulus drift past, the Crown's debris is left out (its
  stones read as snow this close), and the opening has stone jambs, a sill and a frame
Still open: a visible moonbeam, the walls darker than the target, the floor inlay too bright.

## Pass 5 (Arnd's review of 0.144, 2026-12-08)
Arnd: keep the hover glow but lose the wiggle; artistic, consistent lettering from an image
model; walls with more definition and age; a round, aged table. He also took the extra ideas
(moonbeam, cat that watches the cursor and swats a moon, clickable globe and telescope, star
atlas with quill and ink), not the sounds. What changed (`shots/pass5.jpg`, `pass5_table.jpg`):
- the plate words come from one Sunburst sheet (`tools/title/lettering.png`, prompt in
  `plates.py`), star-atlas capitals; a hovered plate glides out without overshoot or roll
- `STONE_WGSL`: chipped, pillowed blocks, per-block tint, mottling, lime bloom, grime low down,
  rain streaks under the opening; a plinth and a string course
- a round oak table (`WOOD_WGSL`: streaks, grain, worn rim, cup rings, old wax) on a turned
  pedestal with three swept feet; an open atlas, ink pot and quill, the astrolabe on a stand
- `SOLVANE_TITLE_CAM="ex,ey,ez,lx,ly,lz"` holds the camera still for close shots

## Pass 6 (2026-12-08)
Arnd: the moonbeam sat wrong, drop it; let a flying creature from outside take part (a griffin
nesting on the building, swooping down now and then); the cat is far too obedient to the
pointer. What changed (`shots/pass6.jpg`):
- moonbeam and its dust removed
- a griffin (AssetGenerator `creature_adult_griffin` with new Glide, Preen, Rouse clips) on a
  stone ledge with a nest at the opening's right edge, moonlit; every 30 to 50 s it rouses and
  swoops out across the opening in front of the moons and back (`flight_points`, 15 s)
- the cat ignores the pointer: now and then a slow glance at where it was, never following;
  it watches the griffin fly; it swats only some passing moons, with a long rest between

## Pass 7 (2026-12-08)
Arnd: the griffin did not move naturally; its path looked cheap. Now (`shots/pass7_flight.jpg`,
frames 400 to 1600 of `SOLVANE_DEMO=title SOLVANE_TITLE_PICK=none`): an evenly sampled
centripetal spline, speed from height (energy: dives fast, climbs slow, 5.5 to 15 m/s), bank
from the turn's pull (atan(v²κ/g)), nose along the path, heavy beats off the ledge, Fly only to
climb or when slow, Dive when steep, Glide between, Flare for the last 9 m while it slows, then
it steps round on the ledge (Walk). It comes back across the opening, not hidden behind the
wall. Clips cross-fade over 0.45 s. New AssetGenerator clips Dive and Flare.

## Monster density lever (2026-12-21)
Arnd: monster density should be "a clunky 3d switch with these three settings", not buttons.
Four concepts from the description alone (meta/muse-image-2, 16:9; throw lever, ship's
telegraph, rotary knob, knife switch); he picked the signal-box throw lever
(`concept/density_lever.webp`: a cast-iron lever with a brass ball grip in an arched, notched
quadrant, three engraved tabs with one, two and three beast heads). The blockout frame was
repainted by meta/muse-image-2 with `--ref` ("repaint this same frame ... keep every shape",
seed 1) into `reference/po_density_lever.webp`; what it added and we took: rivets round the tab
frames and along the crown, ribs cast on the rim, a lighter iron quadrant. Shots before, at
rest, mid-throw and at High: `shots/density_lever.jpg` (`SOLVANE_DEMO=title
SOLVANE_TITLE_PICK=lever`, frames 380, 398, 440). Room above it is tight: the crown must stay
under the CONTINUE plate (top at about y 0.94) and the title plate above the bottom edge.

## XP drum (2026-12-24)
Arnd: the XP progression adjustable in the title, "just an xp multiplier with a nice 3d ui element
again (can be small and a bit hidden)", five steps from 0.2 to 2 with 1 in the middle. Three
concepts from the description alone (meta/muse-image-2, 16:9, seed 1: a counting drum, a dial, a
stair of stars); the drum won, because only the figure that counts is large and its neighbours show
which way to turn (`concept/xp_drum.webp`: arched brass case, moon-glass faces, knurled wheel,
moonstone on top). It first stood on the reading table, which the screen's edge cuts off, so it has
a stand of its own left of the lever, on screen at 4:3 too. `reference/po_xp_drum.webp` repaints our
frame ("same camera, keep every shape"); we took its yellower, tarnished and scratched brass
(`OLD_BRASS_WGSL`). `shots/xp_drum.jpg`: the default camera and close up.

The room alone, without the world made ready behind it (a minute for 58 frames on a software driver):

```bash
cargo build --release -p solvane_game --example title_room
cd game && ENGINE_VERIFY=/tmp/title ENGINE_VERIFY_FRAMES=58 TITLE_STEP=0.1 ENGINE_WIDTH=1376 ENGINE_HEIGHT=768 \
  SOLVANE_TITLE_CAM="-0.95,1.35,4.0,-1.3,0.85,3.2" xvfb-run -a -s "-screen 0 1376x768x24" ../target/release/examples/title_room
```

Without `ENGINE_VERIFY` it takes a real mouse (`xdotool` under Xvfb: hold the button for two seconds,
a frame takes one).
