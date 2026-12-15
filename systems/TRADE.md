# Trade: vendors and players

Vendors in the towns buy and sell, mend gear and buy back what was sold to them; players
trade with each other in co-op on the same window. One seam each:

| What | Where |
| --- | --- |
| Which trades exist and what each sells | `data/economy.json` → `trades` (`wares` are item kinds, `count` per day, `loom_forged`, `bags`, `repairs`) |
| Who sells | `data/world/veridia/quests.json`: a person with `trade` (post `smithy`, `stall:2`, `workshop`...); looks in `data/townsfolk.json` `givers` |
| Prices | `rules/src/trade.rs`: `ware_value`, `trade_mod` (faction standing × people), `buy_price`, `sell_price` (economy `sell_ratio`, never under `sell_floor` copper a piece) |
| A day's table | `Rules::vendor_stock(trade, vendor, market, day)`: seeded by vendor and day (the world clock's day: `world.json` `clock.day_s`, `Host::set_clock`), level band of the town's region, Loom-Forged pieces in capitals |
| Buying, selling, buying back, mending | `game/src/host_trade.rs`: `Intent::Trade(TradeOp)`, the host sets every price; events `Traded`, `TradeRefused` |
| Trading between players | `game/src/host_exchange.rs`: `Intent::Exchange(ExchangeOp)`; events `ExchangeAsked`, `ExchangeOpened`, `Exchanged`, `ExchangeEnded` |
| The window | `game/src/trade_ui.rs` (vendor), `game/src/exchange_ui.rs` (players), from `item_view::trade` / `item_view::exchange` |
| Demo and checks | `game/src/trade_check.rs`: `SOLVANE_DEMO=trade` (`SOLVANE_VENDOR=<id>`); host tests in both host files |

## Vendors

- **Who refuses**: a vendor of a faction that holds the player in a tier with no price
  (`price_mod` is null, e.g. dubious or worse) will not trade.
- **Reach**: `TRADE_M` (talk reach + 1.5 m). Walking off shuts the window.
- **The table** is the same for everyone on a day; what is bought leaves it (`Trading.sold`,
  replayed on guests from `Event::Traded.sold`). It refills at the next game day. The day is the
  world clock's (`Host::set_clock`, every frame), so a night at the inn restocks too.
- **Saves:** what was taken off tables today is in the world's save (`WorldSave::sold_off`, put back by
  `Host::restore_world`); each player's buy-back list is in their character's save
  (`CharacterSave::buyback`, `rules::trade::Sold`).
- **Buy back**: the last `BUYBACK_KEPT` things a player sold, at the price they got; worn
  gear comes back with its wear.
- **Bags**: outfitters and provisioners sell the Traveller's Satchel (`vendor` bag size),
  priced for the buyer's level; it goes into a free bag slot.
- **Buying and selling**: double-click a ware (or a thing in the bags) to buy (or sell) it at once;
  right-click does the same, a single click picks it for the deal button, and bag things can be
  dragged onto the table.
- **Mending**: smiths (`repairs`) mend all worn gear from the purse line.

## Between players

1. The talk key by another player (and no townsperson in reach) asks them; a card shows on
   both screens ("Bo would like to trade" / "Waiting for Bo").
2. Once they say yes, each side lays up to `OFFER_MAX` things from their bags (never worn,
   never a quest thing) and coin on the table.
3. Any change to either side takes back both acceptances.
4. When both accept, the swap is tried on copies of both inventories: every thing still
   there, coin in the purse, room in the bags. Only then do the copies become the real ones;
   otherwise nothing moves, both are told why, and the table stays.
5. Walking apart (`TRADE_M` + 2 m), dying, leaving, Escape or "Call it off" ends it.

The exchange sits on both players' avatars and travels to guests in `AvatarNet`, so a guest's
window draws from their mirror like everything else.

## Limits (alpha)

- No stackable wares yet (no quantity picker): every ware is one piece.
- No trade skill or haggling; standing and people are the only price levers.
