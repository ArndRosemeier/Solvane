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
