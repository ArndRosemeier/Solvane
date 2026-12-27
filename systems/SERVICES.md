# Death and town services

How a fall, the gravestone and the people who serve players in towns fit together.
The rules are data: `data/death.json` (what a fall costs and how it is undone) and
`data/services.json` (who offers what, the inn's room and meal, the guild halls).

## Death (`death.json`)

- A fall leaves a **gravestone** where the player fell, holding their purse
  (`rules/src/death.rs`, `Rules::fall`); a second fall merges the first stone's coin.
  The stone lives on the kit (`Kit::gravestone`) and in the save (`CharacterSave::gravestone`),
  with the world it stands in (`Host::set_world`: `"Veridia@<host's character>"`).
- While a stone stands, worn gear is weakened (the Echo: `sheet_for`, `fractured`).
- The fallen panel (`death_ui.rs`) offers **Release**; after `release.wait_limit` seconds, or when
  everyone in a group is down, the player is released anyway. Release wakes them at their bind
  point (`Avatar::home`, saved as `CharacterSave::bind`).
- Four ways back (`Recover`): walking back within `recovery.walk_back.reach` m (free), the
  grave-keeper's tithe, a room at an inn, and a resurrection spell (cleric Reviviscence, paladin
  Oath of Revival: `effects.resurrect`, only on a body not yet released). Each goes through
  `Host::recover_stone` (host_death.rs), which returns the coin and lifts debt as the data says.
- The keeper's tithe and the inn's room can be paid out of the stone's own coin
  (`Rules::coin_back`): the purse pays first and the stone makes up what is missing. Only when both
  together hold too little is the recovery refused, and then the stone stays as it is.
- A guest's stone from another world is recalled by the grave-keeper when they join
  (`recall_foreign_stone`).
- Headstones are drawn by `gravestone.rs`; the cheat menu's **Die** tries it all.
  Demo: `SOLVANE_DEMO=death` (docs/TESTING.md).

## Services (`services.json`)

- A quests.json person with `serves: <kind>` offers that kind's `offers`
  (`innkeeper`: bind, room, meal; `grave_keeper`: recall; `banker`: bank; `trainer`: train, with a
  `hall`). Posts and looks are like vendors' (quests.json `post`, townsfolk.json givers).
- The host decides price and effect (`host_services.rs`, `Intent::Service(ServiceOp)`,
  `Host::desk`): `Rules::offer_price` (room = `inn_rest`, recall = `grave_keeper`, meal =
  `economy.json` `inn_meal`), moved by the person's faction like a vendor's (`trade_mod`).
- Room: recovers the stone, refills health and power; alone, the clock moves to
  `room.wake_hour` (`Event::Served { morning }`, main.rs). Meal: `meal.status` (Well-Fed, stacking
  group `food`). Bind: the spot the player stands on.
- The window is `service_ui.rs`, opened with the talk key by the person.

## The bank

- One vault per character (`economy.json` bank `slots`, then `inner_sanctum_slots`), opened at any
  banker. Its cells are inventory places (`Loc::Vault`), moved with the ordinary `ItemOp`; the host
  allows an op that touches them only at a banker, and puts into the sanctum only at Warmly with the
  banker's faction (`host_bank.rs`, `bank_allows`).
- The Heirloom Chest (`Loc::Heirloom`, `shared_chest_slots`) is the machine's file
  (`SaveDir::heirloom_path`, `heirloom.json` beside the saves), laid into the local player's
  inventory at start (`Host::set_heirloom`) and written before the character on every save. It is
  never part of a character save or sent to a host (`#[serde(skip)]`): a guest has none on
  another's world.
- The bank window is a mode of the trading window (`bank_ui.rs`, child of `trade_ui.rs`).

## Trainers

- Abilities reached by a level wait on the kit (`Kit::untrained`, saved) and stay off the sheet
  (`sheet_for`) until learned from the master of their hall (`services.json` halls; a person with
  `serves: trainer` and `hall`). For `economy.json` `trainer_ability`, `Rules::lesson_price` passes
  the unlock level to `Rules::price` even for a late lesson or advance scroll. The fee is one
  minute of that level's wage per unlock level up to 24 minutes (`full_price_level`). Race and
  standing adjust it like a vendor's price. Indifferently or better with the master's faction
  (`quests.json` trainers.faction). Old saves have nothing untrained.
- The service window lists EVERY ability of the class (`Desk::lessons`, each with a `Lore`:
  Known, Learn, Scroll, InBags; far-off ones greyed), opening on the first page with something to
  learn. `Intent::Service` with `Offer::Train` and the ability learns a reached one, or buys the
  scroll of one not reached yet (Arnd, 2026-12-12, like EQ).
- Scrolls (`services.json` `scrolls`, goods kind `scroll`, id `scroll_<class>.<ability>`,
  `Rules::scroll` / `Rules::scroll_ability`): worth the lesson's list price (so a vendor buys them
  back like any goods); the Hall of Arms sells "Manual of ...". Not sold twice while one is in the
  bags. A click on it in the bags (`Intent::Scribe`, `Host::can_scribe`) learns it once the level
  is reached, at no further cost. The Level-up line names scrolls carried as "Scribe from your
  bags".
- Demo: `SOLVANE_DEMO=services SOLVANE_START=valenport` (docs/TESTING.md).
