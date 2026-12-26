# The loading view (entering the world)

Arnd (2026-12-07): instead of a blank screen with "entering", a swirling tunnel while the world
loads. Code: `game/src/loading.rs` (the view: an Engine loading screen, painted and presented by
a thread of its own since 0.087, so loading steps never hold it), `game/src/land.rs` `LandLoader`
(the land in steps), `game/src/main.rs` (land, then the ground stream, then the view fades over
the world).

## concept/ (from the description alone, Meta Muse via OpenRouter)

- `tunnel_a.webp`: "Loading screen of a fantasy role-playing game, seen from inside a swirling
  tunnel: rings of pale moon-glass and thin engraved bronze, faint glowing golden runes along the
  rings, a spiral of mist and star-dust turning around the view, deep night blue and violet, a
  soft silver-white light at the far end of the tunnel where the world waits..." Chosen direction.
- `tunnel_b.webp`: a vortex with brass-and-glass arcs opening onto a sunlit coast. Busier; kept
  for the idea of the world showing at the end.

What they teach: concentric rings alternating pale glass and bronze-with-runes, a bright light at
the end that the far rings melt into, mist arms turning around the axis, sparks in gold and
silver, deep blue-violet between, the tunnel bending slightly.

## reference/

- `pass1-f188.webp`: the first build (verify `SOLVANE_DEMO=front`, frame 188, 1376x768).
- `paintover-f188.webp`: Meta Muse `--ref pass1-f188.webp`, "repaint this same frame, same
  camera, keep every shape ... luminous and rich ...". The target.
- `pass3-f188.webp`: after two passes. Done from the work list: light added (additive colours)
  instead of greying, brighter glass bands, warm bronze bands with lit rims and runes, wide
  lavender mist, stronger glow at the end. Still short of the target: the mist is banded, not
  smoky; the glass has no inner shading; no sparks clustered along the rings.

## The passage of paintings (2026-12-09)

Arnd: "That tunnel could have some of our artwork plastered on the side and become a more real
tunnel." Rebuilt as a flight down a vaulted stone passage in true perspective (egui meshes on
the loading screen's own thread; Engine 0.227 `SkinUi::image_texture`, `LoadingScreen::images`).

- `concept/gallery_a.webp`, `gallery_b.webp` (Meta Muse, from the description alone): "first-person
  view flying down a long round stone tunnel ... ribbed by arches of thin engraved bronze with faint
  golden runes, alternating with arches of pale glowing moon-glass ... large framed paintings like
  lit stained-glass windows ...". A chosen: arched paintings in pairs between the arches, the stone
  vault, the light at the end. What they teach: few large paintings, dark stone lit by them,
  arches as the rhythm, the end melting into light.
- `reference/tunnel-pass1-f40.webp`, `-f90.webp`: first build (`loading_view`, frames 40 and 90,
  1376x768). `reference/tunnel-paintover-f40.webp`: Meta Muse `--ref tunnel-pass1-f40.webp`,
  "repaint this same frame, same camera, keep every shape ... rich, luminous ... paintings glowing
  like lit windows and casting coloured light onto the stone ...". The target.
- `reference/tunnel-pass2-f40.webp`, `-f90.webp`: after the second pass. Done from the work list:
  stone darker and greyer, darkening toward the crown and beside the eye; each painting's colour
  on the stone round it; thin glowing gold frames; glass arches with bloom and glints, dimmer when
  close; mist over the floor; twinkling gold and silver dust; a wide soft light at the end; a dark
  rim round the view. Still short of the target: the floor mist is not a thick bank; the paintings
  do not bloom; the stone has no relief in its light.

Code: `game/src/loading.rs` (`PAINTINGS`: path and light colour per picture; pictures in
`game/assets/loading/` and `game/assets/front/`). Shoot: `python <Engine>/tools/verify.py
loading_view --manifest-path Cargo.toml --frames 100 --shots 40,90 --width 1376 --height 768`
(about 40 s on the cloud).

## Way in and arrival (2026-12-10)

Arnd: "When the game is ready to leave the tunnel, have the arrival place rendered at its end with a
rapid arrival there ... before entering the tunnel turn the title screen camera around ... to
reveal the tunnel in the wall that is then entered."

- Way in: `game/src/title_passage.rs`, a passage in the title room's wall at bearing 52.5 deg
  (the shell and plinth leave the mouth open, `in_mouth`), built like the loading view (concept
  `concept/gallery_a.webp`). `Title::dive` / `dive_frame`: 1.7 s turn to the mouth, 1.3 s flight in,
  then main.rs shows the loading screen. Shots `shots/dive-f*.webp` (`SOLVANE_DEMO=front`, frames
  190-350 at 1032x576; the cloud run ran out of memory loading the world afterwards).
- Arrival: `loading::FADE_S` 1.6 s; while `LoadingFrame::alpha` falls, the passage's end (80 m
  ahead) opens, the fog thins, the bend straightens and the eye flies through it; the world drawn
  behind the screen shows in the opening. Shots `shots/arrival-f*.webp` (`LOADING_ARRIVE=0.5`, a
  stand-in field in `loading_view`).

## One passage from the start (2026-12-11)

Arnd: "Right now, its a stub in the title room that then blends awkwardly into the real one. It
should be the real one right from the start."

- The title room's mouth (bearing 52.5 deg, now 11.25 deg either side, crown 4.8 m: the loading
  passage's own size) shows the loading passage itself: `loading::way_in` draws it every frame the
  room shows, from the room's camera (`Title::way_camera`, the passage's frame: x across, y from
  the eye, z in from the mouth), cut to the mouth's outline on screen (`Pen`/`Cut`: shapes
  tessellated and clipped to the convex outline). The room has only the wall's face over the arch
  and a dark box behind the hole. The first rune arch stands in the mouth as its frame.
- The dive turns to 4.4 m before the mouth (1.7 s), then flies in on a Hermite curve that ends at
  `loading::Z_CUT` (2 m in) at `loading::SPEED`, with the loading screen's lens
  (`loading::cut_fov_deg`). The loading screen goes on from there: same eye, speed, paintings and
  order (`seed()` per session), same fade memory (`Shown`), pictures already decoded (the title's
  passage skin is `share_images()`, Engine 0.272, which the loading thread's detached copy sees).
- Shots `shots/real-f*.webp` (`SOLVANE_DEMO=front SOLVANE_SAVES=<empty dir>`, frames 180-372 at
  1100x614; the cloud run is killed for memory once the world loads) and
  `shots/real-loading-f60.webp` (`loading_view`, which now starts where the way in ends: its frames
  from 12 on match the game's last way-in frame). Clip: project files
  `loading-tunnel/way-in-real.webp` (the game's frames, then `loading_view`'s).
- Main-thread cost of the passage in the wall (`LOADING_WAY=1` in `loading_view` reports it): about
  3.2 ms a frame on the cloud's CPU (the loading screen itself, on its own thread, about 1.5 ms).
  The end's light is one shaded disc (it was 40 discs, each cut to the mouth).

## Still stone, niches (2026-12-18)

Arnd: "The startup tunnel has wobbling up and down wall textures."

- egui lays a texture flat on each triangle. The wall rings stood 9 % of their depth apart and
  stayed with the eye while the stone slid through them: the stone swam by up to 4 px at 768
  lines (11 px at 4K). `depth_steps` spaces rings and painting columns for under 0.3 px (test
  `the_stone_holds_still_on_the_walls`). Solvane 0.606.
- The paintings sit in niches 0.24 m deep (`NICHE`, `niche`): stone sides lit by the picture
  toward the back, drawn after the picture so the near side hides its edge. Each painting throws
  a pool of its light on the floor before it (`wall_light`). Shot `shots/niches-f60.webp`.
- A mirrored reflection of each painting in the floor was tried and dropped: it lands in a thin
  strip by the wall and did not read.
- `reference/paintover-niches-f60.webp` (Meta Muse 2, `--ref` the niches shot, "repaint this
  same frame ... rich and luminous ..."): the new target. Work list against it: a warm wet
  sheen on the flagstones with golden pools; a thick violet mist bank rolling down the middle
  distance into the end light; thick crystalline glass arches with an inner glow; bevelled bronze
  arches with gold edges; rougher stone with relief catching the paintings' colours.

## Pictures of the game itself (2026-12-18)

Arnd: "it still has some pictures that overpromise ... either replace those or actually build
things that are depicted there." The homeland paintings and four world paintings showed things
the game does not have (a dragon, a giant citadel above the clouds, a jungle ziggurat, an
unbuilt archipelago) and all of them a finish the game does not reach yet.

- 14 of the 18 pictures are now Arnd's own screenshots (F10, project files
  `loading-tunnel/arnd-shots/`): Valenport, Sylvaris, Khaz-Dûrn, Grom-Vash, Brambleford, Vael-Root,
  Nyx-Vael, Cinderwick, the Blood Steppe, the Fens, the Concord Span, Deep Kennel, the Blighted
  Abbey's Matron, Thornwall.
- Each is repainted in its light only (Meta Muse 2, `--ref` the screenshot, 21:9): "Repaint this
  same frame, same camera, keep every shape, every building and every material exactly as it is.
  Remove the player character standing in the foreground and fill in the ground behind it
  naturally. Remove every on-screen interface element ... Do not add objects, ornaments or detail
  that are not there. Only improve the light and colour ...". Repaints in project files
  `loading-tunnel/repaint/`; cropped to the frame's shape (2.8 x 2.7) round a chosen middle.
- Kept from the world bible: the Pale Crown, the heartland vista, the Moon-Sundering (history)
  and the ten peoples. Kraghold (giantkin) and Solkara (drakeborn) have no picture until there
  is a screenshot of each.

## Wet floor, mist, crystal and bronze (2026-12-18)

Arnd: "Also do your suggested improvements to the tunnel, good ideas" (the
work list of the niches paint-over above).

- Stone: `stone.webp` is a new Muse texture (rough dark fieldstone with deep
  joints), greyed and matched to the old one's brightness. The floor has its
  own `floor.webp` (worn flagstones), seams blended so it tiles. Prompts:
  "Seamless tileable texture, flat orthographic front view of a rough old
  dungeon wall of dark grey-blue fieldstone blocks in irregular courses,
  chipped and broken edges, cracks, deep dark recessed mortar joints" and
  "Seamless tileable texture, flat orthographic top-down view of an old worn
  flagstone floor of large irregular rectangular dark grey stone slabs,
  chipped corners, cracks, worn smooth hollows, grit and dust in the deep
  joints" (meta/muse-image-2, 1024 px).
- Wet floor: a sheen laid on the same flagstone texture (so joints stay
  dark): the end's light down the middle, grazing, and each painting's
  colour pooled before it (`floor_sheen`, `wall_light`).
- Mist: `mist_bank`, puffs with a body that hides some of the floor and a
  crown lit from the end, thickest from 2 to 20 m down the middle.
- Glass arches: `glass_face`, three strips of facets each lit on its own,
  so the band breaks into bright and dark planes like cut crystal.
- Bronze arches: hammered (each run of the band a little lighter or darker)
  with a gold ridge along the outer bevel.

Shot: `shots/polish-f60.webp`. Still short of the paint-over: the floor is
cooler and its stones bigger, and the mist is a soft mass, not billows.

## What the wait is for (2026-12-26)

Arnd: "please make the loading tunnel explain each phase of the wait." Under the bar stand the
phase's name and one line on what is being done (`game/src/loading/phases.rs`: `Phase::words`).
The game tells the phase where it waits for the work (`loading::tell`); the view fades from one
to the next and keeps each for 2.6 s at least, so short phases are passed by, never waited for.

Shot: `shots/phases-towns.webp` (`LOADING_PHASE=7`). Without it the scene goes through all of
them, 4 s each.
