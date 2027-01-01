# Items in the game (alpha M2)

How a player's things work in the playable game: what the rules own, what the game shows, how
to check it, and what is still open. The numbers (budgets, rarities, loot tables) are in
[LOOT.md](LOOT.md) and `data/`; this file is about the seams.

See the [treasure and enchanted equipment plan](TREASURE_PLAN.md) for current and planned item effects, appearances and chest rewards.

## Rules (`rules` crate, Engine-free)

- **`Inventory`** (`rules/src/inventory.rs`): the 19 worn places of the paper doll (`PAPERDOLL`:
  main hand, off hand, ranged, head ... light source, class focus, mount tack), a 16-cell satchel,
  four bag slots (`data/economy.json`), coin in copper. Every change goes through **`Inventory::apply(ItemOp)`**:
  `Move` (drag and drop, stacking, swapping), `Split`, `Equip`, `Unequip`, `Take` (loot), `Coin`,
  `Buy`, `Sell`, `Destroy`, `Repair`, `RepairAll`, `DeathWear`. An op either happens whole or is
  refused with a `Refusal` that has a message (no room, wrong slot, cannot use, needs level N, no
  dual wield, not enough coin, ...). A two-hander pushes the off hand into the bags and the other
  way round.
- **Things:** `Thing::Gear(Item)` (rolled by the loot roller), `Thing::Goods` (trophies, reagents,
  coin-like stacks), `Thing::Bag`. Trophies come from `data/loot.json` (`trophy` per family:
  "Gnoll Fang", "Pelt"). Goods of kind `quest` exist only for a quest
  (`rules/src/quests.rs`: `Step::quest_thing`): they drop while a player is on the collect step
  that takes them, no vendor buys them (`Refusal::QuestThing`), and they leave the bags when the
  quest is handed in or given up (`ItemOp::Give`).
- **Home stone** (Arnd 2026-12-15): every character carries one in its own slot at the end of the
  bag row (`Inventory::has_home_stone`). It is no `Loc`, so no `ItemOp` moves, sells, banks, gives
  or destroys it; a character saved before it gets one when it joins (`Host::give_home_stone`,
  event `HomeStoneGiven`). A click sends `Intent::HomeStone`: the host opens a `Ley` doorway from
  in front of the player to their bind point (`Host::use_home_stone`, `host_portal.rs`) for
  `world.json` bind.home_stone `open_s`, walkable both ways, then the stone rests `rest_s`
  (`Kit::home_stone_ready_s` in host time; saves keep `home_stone_rest_s`, which runs on in real
  time from `saved_at`). Refused out of reach of firm ground, in a fight or cast, dead, resting or
  within `here_m` of the bind point (`HomeStoneRefused` with the reason).
- **Dungeonometer** (Arnd 2026-12-24): a keepsake beside the home stone, in a slot of its own once
  Tivik has given it (`Keepsake::Dungeonometer`, a quest's `keepsake`, paid on completion by
  `Host::give_keepsake`; `Inventory::has_dungeonometer`). Like the home stone it is no `Loc`. It
  is never used or clicked (Arnd 2026-12-29): while somebody of the party carries it, the pictures
  of the Grand Athenaeum wake for whoever comes near (`pictures.rs`), and who walks straight up to
  a canvas (`world.json` `dungeonometer`: `step_m`) walks into it (`Host::picture_ahead`,
  `Intent::StepIntoPicture`, `portals/step_in.rs`). The host puts the party down at the entrance of
  that dungeon, one way. A painting upstairs leads to its `exit` in `athenaeum.json`, or beside the
  city's consulate. Refused in a fight or cast (`PictureRefused` with the reason).
- **Bags:** four bag slots (`economy.json` → `inventory.bag_slots`) under the 16-cell satchel.
  A bag worn in a slot adds its cells (`inventory.bag_sizes`: the vendor's plain bag 8, then 10,
  12, 14, 16 by rarity). The contents belong to the slot, so a bag comes off only when empty
  (`Refusal::BagNotEmpty`) and a bag in a cell, the bank or a trade is always empty; swapping two
  worn bags swaps their contents. Vendors with `bags` sell the plain bag; kills leave bags of every
  rarity (`loot.json` → `bags`: chance per rank, names, value; `Rules::roll_bag` on its own random
  stream, so the rest of a drop does not change). A bought or looted bag goes onto the back when a
  slot is free (`Inventory::wear_bag`). Saves keep the bags and what they hold (the inventory is
  saved whole).
- **Quest items:** a card of goods a quest takes has `quest: true` and a gold tooltip line
  (`QuestBook::wanted`: "Quest item: <quest> (2/3)" on a quest under way, "Quest item: someone is
  asking for these" for a quest not taken yet); bag cells and loot rows show the mark. Collect
  steps count the bags after every change to them (`Host::quest_items`).
- **The sheet from real items:** `Rules::worn_gear(class, &[Worn], fractured) -> GearSum`, then
  `Rules::player_sheet_with(class, race, level, &gear, difficulty)`. Item stats land on the sheet
  (health, mana, attack and spell power, crit, dodge, parry, block, resists, haste, run speed,
  threat), aspects become passives, a shield's block counts only when one is worn, broken items
  count for nothing, a fractured (Echo) player gets `death.echo_penalty` off everything.
  `player_sheet` (the modelled kit the simulator uses) is unchanged: the simulator's output stays
  byte-identical.
- **Every stat an item carries does something** (2026-12-20): `ItemStat::takes_effect`
  (`rules/src/items.rs`) names where each stat counts: read straight off the gear by the sheet,
  or a combat `Stat` on the hidden passive status `worn_gear` (`gear::gear_status`), which goes
  on and off with the sheet through the effects seam like an aspect. Those are healing power,
  healing received, armour penetration (`armor_pierce`), health/mana/endurance per 5 s
  (`regen` per pool, flat per second, in a fight too; the recovery gauge shows it as "Worn gear
  and buffs"), weapon lifesteal, damage over time (`periodic_damage_pct`), damage to the undead
  and Blighted (`bane_damage_pct`), pet power (the owner's, on its pet's blows and health), block
  value (flat off a blocked blow), poise (chance to shrug off a stun or a knockback, at most
  90 %), stealth (mobs notice the wearer nearer, `ai.json` stealth, no sneaking needed) and
  detection (metres added to how far round the wearer the map is charted). A stat no rule reads
  is `Unread` (potions, song potency) and the loader refuses it on any affix, implicit,
  property or seeded item. Guards: `rules/src/fight/gear_stat_tests.rs`,
  `rules/tests/worn_effects.rs`.
- **What a kind of thing does by itself** (`items.json` base `property`, 2026-12-20): jewellery,
  cloaks and class focus items have no armour or damage, so a plain one would do nothing. Their
  property is on every item of the base, plain ones too, worth its share of a Common item's budget
  in its slot, more on a better made one (`Rules::craft_mult`), not taken from the rolled budget, and
  worked out when worn (`Rules::item_property`), so old items have it too and the tooltip shows it.
  Casters' weapons give spell power and cloth a little mana in the same way, as a blade has its edge
  and plate its armour. Never an
  attribute. Reliquary: bane on the undead and disease resist; charm: luck (crit); amulet: arcane
  and shadow resist; torc: health; band: healing received; signet: poise; woven mantle: stealth;
  pelt cloak: cold resist and health over time; the focus items one each for their classes
  (instruments are the bard's to tune). Guard: `everything_that_drops_does_something_even_when_plain`.
- **Pin:** `rules/tests/inventory.rs` rolls 24 kits per class at levels 20 and 40 and checks that
  real items give the modelled sheet (attributes within 8 %, body armour within 10 %, weapon damage
  within 6 %).
- **`Fight::set_sheet`** swaps a fighter's sheet in the middle of a fight (equip), keeping the
  share of health and pools.

## Game (`game` crate)

- **Host** (`game/src/host_items.rs`): each player has an `Inventory` (starts dressed in an
  uncommon kit for the class and level). A kill rolls the existing loot roller for the killer:
  coin goes straight into the purse, gear and the trophy wait on the corpse for 120 s (the corpse
  stays while loot remains). Intents: `Intent::Loot { corpse, index }` (one thing, or all with
  `None`, within 5 m) and `Intent::Item(ItemOp)` (only the player's own ops: no `Take`, `Coin`,
  `Buy`, `Sell` from a client). Events: `LootReady`, `Looted`, `LootEmpty`, `Equipped`,
  `ItemRefused`. Death wear (`loss_per_death` in `data/items.json`) hits worn items on death.
- **In the hands** (`game/src/held.rs`): the worn main and off hand show their AssetGenerator
  model on the hand bones, placed by Actors' grip maths (`actors_core::grip`: the mark along the
  closed fist, the style's wrist tilt from `data/looks/clips.json`, a shield turned on its handle
  so the board lies against the back of the forearm). Out of a fight a staff, spear, halberd or
  scythe stands beside the feet, walks along like a walking staff and is trailed in a run, a two-handed
  sword, axe or maul lies over the shoulder, and other weapons hang at the side (`made` in the same
  file, `game/src/clipbake/carry.rs`). While the hands swim or climb, weapons and shields hang on
  the back or the hip (`held.stowed` in `data/looks/items.json`, `game/src/held/stow.rs`); in a
  fight in the water they stay in the hand.
- **Inventory screen** (`game/src/inventory_ui.rs`, view model `game/src/item_view.rs`): I or B.
  The paper doll is the orrery of the moon-glass skin (Engine `UiSkin`): worn places as hex slots
  on two rings around the live player (the camera turns to face them while the screen is open),
  the bags as a glass panel of item cells, the character sheet below the rings, tooltips that
  compare with what is worn, a ▲ on upgrades. Drag and drop moves items. Double-click gear
  in the satchel or an open bag to wear it. Click a worn slot once to take it off.
  Right-click a carried item and confirm **Drop** or **Drop stack** to leave it at your feet.
  Only you can pick it up. Click **On the ground** nearby, then an item or **Take all**.
  Uncollected drops disappear after two minutes or when you leave the game. Quest-only
  goods stay in your bags. The host checks the original slot, ID and count before removal,
  and uses `Inventory::apply(ItemOp::Recover)` to restore wear and stack goods on pickup.
  The bag slots under the satchel show how full each bag is. Click a bag to open its own window
  (`ui.window`, columns left of the panel, Escape
  or its close button shuts it). Drop a thing on a worn bag and it goes into that bag's first free
  cell; drop a bag on a slot to wear it; a click on a carried bag puts it on. The trading, bank and
  exchange windows lay the cells out with `item_view::fit_grid` (more columns, smaller cells), so
  four large bags still fit. The loot window opens with a click on the body
  (`game/src/loot_click.rs`, fed by the world pick `game/src/pick.rs`; within `LOOT_RANGE_M`):
  click a thing or "Take all"; it shuts when the loot is gone or the player walks off. A body
  with loot for the player glints in the colour of its best thing; a click on a body with
  nothing, someone else's loot or out of reach says so in the log. Coin never waits on the
  body: it goes straight into the purse with a log line.
- **Checks:** the demo bot clicks its kill's body, takes the loot, wears the best upgrade (or takes the helm off), opens the
  screen; `game/src/items_check.rs` checks "clicking the kill's body opened its loot", "the kill's loot went into the bags", "equipping changed
  the character sheet", "a weapon is in the hand" in verify runs. The items demo is on the fang bounty with two Gnoll
  Fangs in the bags and on the fetish quest, and kills a bone-cackler ("the body's Bone Fetish is
  shown as a quest item", "fang and fetish in the bags are marked as quest items").

## Open

- **Bard instruments in the hand:** the models are there since 0.096 (`game/assets/items/instrument_*`,
  `data/looks/items.json`; marks `grip`, `grip2`, `sheath`, `mouth`, `chin`, see
  `game/assets/items/README.md`), but the class focus slot is not shown on the body and there
  are no playing clips yet. The towns' bands hold and play all six by their marks
  (`systems/MUSICIANS.md`); a bard player could use the same holds.
- **Armour on the body:** `game/src/outfit.rs` turns the worn items into garments
  (`data/looks/items.json`: weight and slot to garment ids, a pair of dyes per tier; the base outfit
  where nothing covers), carries them to the player's body and swaps the player's model on every
  change (`World::set_animated_model`). How garments are made and dyed: `docs/GARMENTS.md`.
  Open: higher tiers differ by their colours only, not yet by their shapes.
- **Clothing in motion.** Every outfit goes through Engine's `Dresser` (`Closet::dress_layered`,
  one per body). Fitted cloth follows the skin's weights. Engine caches the skin triangles
  each garment covers and checks crossings in idle, walk, jog and run at 24 poses each when
  those clips exist. Neighbouring skin at a cuff stays visible unless the same garment
  covers the entire face. The exported Actors masks supplement that cut only when
  two garments each cover all three corners and at least one extends across all
  neighbouring triangles. This keeps the ankle inside overlapping hose and boots
  without bridging an opening between separate garments.
  Loose garments use Engine cloth near the camera. The character screen dresses on a worker.
- **Clothing checks.** With approval for slow tests and the private assets present, run
  `cargo test -p solvane_game --lib -- --ignored every_base_wears_every_kit_without_clipping --nocapture`.
  Limit the run with `GATE_BASES=human-f,human-m`. To inspect only the new shoulder variants,
  add `GATE_KITS=leather-t2,plate-t2`. Each weight shares its clipping limit across tiers.
  A filtered kit run cannot update the baseline. The crossing and stretch counts compare
  the simulation against `game/clipping-baseline.json`. Use `GATE_UPDATE=1` to record lower
  counts after a passing run. Add `GATE_EXPOSURE=1` to report the largest background gap
  in the original skin silhouette, in cm², with the clip, sample and camera yaw.
  The gap check includes cloth blending, uses four orthographic projections and assumes
  opaque surfaces. An opening backed by another garment can pass this check, so inspect
  the front hem and boot tops in the game as well. This diagnostic runs only in tests.
- **Fingers and the second hand:** the clip's fist holds the weapon; finger wrap and the left hand
  on a two-hander's second grip need per-bone pose edits after the animation, which Engine does not
  offer yet (an Engine feature: bone overrides after sampling).
- **Shields and the gear model:** real kits with a shield have 13 to 29 % more armour than the
  modelled kit, because the gear model does not count the shield's armour; secondary stats (about a
  quarter of the item budget) also make real-item players a little stronger than the simulator's.
  Decide whether the model should count both, or the budgets shrink.
- **Sheathing**, vendors and the bank (M4), saving the inventory (M5).
