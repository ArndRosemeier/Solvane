# Bridges

One road bridge of Veridia on its land, built as the game builds it (`Continent::bridges`,
`land::bridges`), on a quick mesh of the ground round it. A fast look (about 10 s on a software
GPU) at how a bridge sits on its banks, without streaming the continent.

```bash
BRIDGE=<n> BRIDGE_VIEW=side|end|high BRIDGE_DIST=35 python <Engine>/tools/verify.py bridges --manifest-path Cargo.toml --frames 3
```

`BRIDGE` defaults to the watch road's bridge over the Valen by the Gnollcrag Warrens; 0 is the
Three-Arches Toll Bridge. `cargo run --release -p solvane_areas --example bridge_probe` lists them
all and whether each end rests on the ground (the test `every_bridge_rests_on_its_banks` fails if
one does not).

## Shots

- `shots/gnollcrag-side-pass1.png`, `gnollcrag-end-pass1.png`, `three-arches-side-pass1.png`:
  the first pass (Solvane 0.251): decks on the road from bank to bank, abutments in the banks,
  piers. Ground and water here are the scene's own quick mesh, not the game's.

## Reference (paint-overs, Meta Muse `meta/muse-image`, with the shot as `--ref`)

- `reference/po_gnollcrag_side.webp` repaints `gnollcrag-side-pass1.png`; prompt: "Repaint this
  same frame, same camera, keep every shape and the bridge's line, length, height and where it
  meets both banks. A weathered fieldstone road bridge in a painterly-realistic fantasy game
  (lush, warm late-afternoon light, just below the uncanny valley): rough coursed grey-ochre
  stone, segmental stone arches springing from the piers instead of a flat slab, cutwaters on the
  upstream side of each pier, the abutments set into grassy earth banks with stones and tufts round
  their feet, moss in the joints, low parapets with capstones. A fast clear river with ripples and
  foam at the piers, reeds and grass on the banks, a packed dirt road running onto the deck at both
  ends. No people, no text."
- `reference/po_three_arches_side.webp` repaints `three-arches-side-pass1.png`; the same prompt
  and "The Three-Arches Toll Bridge of a king's causeway: wider, three grand round arches over the
  river with smaller flood arches toward the banks, a small toll gatehouse at one end."

## Work list (difference to the references)

1. Arches between the piers instead of a flat slab (segmental for road bridges, three big round
   ones for the Three-Arches Toll Bridge), pier cutwaters upstream.
2. Parapet capstones and end posts; wing walls where the abutments meet the banks.
3. Stones, tufts and reeds round abutment and pier feet; foam at the piers.
4. The Three-Arches toll house at one end (a map place).
