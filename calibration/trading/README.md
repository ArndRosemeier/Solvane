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
