# The trading window

The vendor and player-to-player trading window (`game/src/trade_ui.rs`,
`game/src/exchange_ui.rs`, `systems/TRADE.md`).

## Concept views (`concept/`)

Meta Muse (`meta/muse-image` via OpenRouter), 2026-12-11, from the description alone: "a
fantasy RPG trading window on dark moon-glass panels with brass rims over a dimmed town street,
the vendor's painted portrait in a brass medallion on the left, their wares in the middle, the
player's bags on the right", in three readings:

- `a_scales.webp`: a balance between the two sides.
- `b_ledger.webp`: the vendor's table as a ledger of rows (icon, name in its rarity's colour,
  what it is, the price in gold, silver and copper coins).
- `c_orrery.webp`: the bags as an orrery of rings.

What they teach (and what was built): ledger rows read best and carry the most (taken); the
vendor's portrait with their greeting inked on vellum gives them a face (taken); a buy-back
page, a purse line with coins, a line on the faction's standing and what it does to prices,
and a "mend all" button (taken); a quantity picker (left out: no stackable wares yet).

## Shots and reference (`reference/`)

`SOLVANE_DEMO=trade` shoots `trade-<step>.png` (2 the wares, 3 bought, 5 buy back, 7 the
wares again, 8 a player asking to trade, 11 the open table between two players, 12 after the
swap). Cloud runs of a town now run out of memory (13 GB), so they run on PyrionDesktop.

Paint-overs (Meta Muse, `meta/muse-image`, 2026-12-11, with the frame as `--ref`; prompt:
"Repaint this same frame, same camera, keep every shape and every panel, row, button, text and
their positions exactly: a fantasy RPG trading window on dark moon-glass panels with brass rims
over a dimmed town street. Make it the finished art of a high-end game: the glass panels deep,
dark and readable with fine brass filigree rims and soft inner glow, the background street
darkened and blurred so the HUD behind the window recedes, item icons crisp and painted, coin
icons gold silver copper, parchment greeting with ink texture, subtle grain and wear on the
brass, warm candle-like highlights. Keep all text legible and identical. No new elements."):

- `reference/po_vendor.webp` repaints `shots/pc-1/trade-2.webp` (Odran Flint's wares, Valenport,
  PyrionDesktop 2400x1350).
- `reference/po_exchange.webp` repaints `shots/pc-1/trade-11.webp` (the table between two players).

Work list from the comparison: the world and HUD behind the window recede much further (done:
dim 0.35 to 0.72); the pager sat on the eighth row (done: 7 rows a page); empty places on the
player table drew as loose blobs (done: "Nothing on the table yet", places counted in the
heading); the talk hint showed through the exchange (done). Open: deeper, more opaque glass with
brass filigree corners, and empty bag cells as dark wells with brass rims (a skin change for
every window, Engine UiSkin).
