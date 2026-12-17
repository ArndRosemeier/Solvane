# The background music

Instrumental pieces (Ogg Vorbis, about 3 minutes each), played by
`game/src/soundtrack.rs` as `data/soundtrack.json` says ([systems/SOUNDTRACK.md](../../systems/SOUNDTRACK.md)).

## Where they come from

The ten city themes are original scores with synthesized instruments.
Rebuild them locally with NumPy, SciPy and ffmpeg.

- `python3 tools/music/canopy.py` renders Sylvaris and Vael-Root.
- `python3 tools/music/holds.py` renders Khaz-Dûrn, Kraghold and Nyx-Vael
  (the `morrow_*` files, shared with Morrow Post).

The model and service terms below apply only to the other pieces.

The original collection was **generated with Google's Lyria 3 Pro music model** (`google/lyria-3-pro-preview`,
through OpenRouter) on 2026-12-07 for this game, from the prompt recorded with the piece in
`data/soundtrack.json` (`tracks[].prompt` between the halves of `made_with.frames`).
`tools/music/make.py` makes them again; a new take is a different piece.

No recording, sample or composition by a person is in these files as far as we know. They
were then levelled to one loudness and encoded; nothing else was done to them.

## Licence

They are machine-generated output, used here under the terms of the services that made
them: Google's terms for the Gemini API (which Lyria belongs to) and OpenRouter's terms of
service. Read those before using the files anywhere else; this project claims no rights in
them beyond what those terms give, and where the law gives no copyright in generated
music, none is claimed. Google says that it marks what Lyria generates with an inaudible
watermark (SynthID).

They are not covered by this project's own licence.
