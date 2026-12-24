# What the sea leaves on a beach

`game/examples/strand.rs` draws Salvage Beach by itself: a quick mesh of the real land, the sea with
its surf, the finds of `game/src/land/strand.rs` and the salvage heap of `monuments.json`. It is
ready in under a minute. Judge shapes and lines here, and the light, the marram and the painted sand
in the game itself (`SOLVANE_TOUR` at the beach).

```bash
cd game && STRAND_VIEWS="41,1.8,22>32,0.3,40;46,2.2,-34>37,0.7,-45" STRAND_HOLD=12 STRAND_HOUR=10.5 \
  python <Engine>/tools/verify.py strand --manifest-path Cargo.toml --shots 10,22
```

A view is `eye>target` in metres from the beach's place on the map, with y over the sand under it.
The dry sand runs from about (36..56, -60) past (28..40, -12) to (4..24, 60).

## Concepts and reference (2026-12-24, Meta Muse, `meta/muse-image-2`)

- `concept/cove.jpg`, from words alone: a cove below a goblin harbour with a tide line of wrack,
  driftwood, hull ribs, a barrel, an anchor and timber on trestles.
- `concept/hulls.jpg`, from words alone: a salvage beach seen from a dune, two lines of wrack and old
  hulls in a row.
- `reference/tide_lines.jpg` repaints `reference/before.jpg` (the game at 0.836) from the same
  camera: "add a broken, wavering line of weed a few metres above the wet edge, a second older one,
  shells and pebbles, driftwood at the top, marram, boat ribs".

What they teach:

1. The weed lies in **lines**, never strewn evenly. The lower one is thick and broken by gaps, the upper one is thin
   and older. They follow the sand's own bends.
2. Things gather in the weed: shells, pebbles and sticks thin out within two metres of it.
3. Heavy wood lies high, along the upper line, and points along the shore.
4. One or two big dark shapes (a hull's ribs, an anchor) give the empty sand a middle distance.
5. Weed is brown, nearly flat, with ragged ends. Our first try was a green sausage.
