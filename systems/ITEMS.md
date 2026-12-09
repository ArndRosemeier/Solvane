# Items in the game (alpha M2)

How a player's things work in the playable game: what the rules own, what the game shows, how
to check it, and what is still open. The numbers (budgets, rarities, loot tables) are in
[LOOT.md](LOOT.md) and `data/`; this file is about the seams.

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
  so the board lies against the back of the forearm).
- **Inventory screen** (`game/src/inventory_ui.rs`, view model `game/src/item_view.rs`): I or B.
  The paper doll is the orrery of the moon-glass skin (Engine `UiSkin`): worn places as hex slots
  on two rings around the live player (the camera turns to face them while the screen is open),
  the bags as a glass panel of item cells, the character sheet below the rings, tooltips that
  compare with what is worn, a ▲ on upgrades. Drag and drop moves, a click on a bag cell wears it,
  a click on a worn slot takes it off. The loot window opens with a click on the body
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
- **Armour on the body:** done in 0.057, polish open. `game/src/outfit.rs` turns the worn items
  into Actors garments (`data/looks/items.json`: weight and slot to garment ids, tier colours; the
  base outfit where nothing covers), binds them to the player's joints (Engine 0.122
  `AnimatedModel::attach_meshes`), tints them like Actors (the texture turned grey, rgb = tint ×
  texel luminance / meanLum), drops covered skin, and swaps the player's model on every change
  (`World::set_animated_model`). The player is the Actors-made MetaHuman the garments are fitted to
  (`assets/metahuman/actors-player.glb` and `garments/`, the wardrobe thread's game variant: 84
  joints, JPEG); the game does not start without them (`systems/ASSETS.md`).
  Open: metal garments with textures are matte (metallic 0 in the export), no HUD portrait of the
  new player yet.
- **No clipping (0.168):** every outfit goes on through Engine's `Dresser` (`Closet::dress_layered`,
  one per body): cloth on the skin takes the skin's weights, covered skin and inner layers are not
  drawn, and whatever still comes through in idle/walk/jog/run (24 poses each) is left out. Actors'
  hide lists are applied after dressing (the skin must be whole while dressing). Since 0.180
  (Engine 0.239) loose garments (skirts, robes, hems, mail skirts) are cloth: Engine simulates
  them against the limbs and the layers under them for every character within 25 m of the camera,
  so no garment needs anything of its own; parts poking through as authored (hose in boots) are
  hidden under what covers them. The gate
  `outfit::tests::every_base_wears_every_kit_without_clipping` (slow, about an hour in the cloud)
  poses all 20 bases in every kit with the cloth simulated and is a ratchet: each body and kit may
  clip and tear no more than `game/clipping-baseline.json` allows, and `GATE_UPDATE=1` writes the
  counts that went down; run it when garments, bases, clips or the dressing change. The first
  outfit of a body takes seconds (the character screen dresses on a thread), later ones 30 to
  120 ms.
- **Fingers and the second hand:** the clip's fist holds the weapon; finger wrap and the left hand
  on a two-hander's second grip need per-bone pose edits after the animation, which Engine does not
  offer yet (an Engine feature: bone overrides after sampling).
- **Shields and the gear model:** real kits with a shield have 13 to 29 % more armour than the
  modelled kit, because the gear model does not count the shield's armour; secondary stats (about a
  quarter of the item budget) also make real-item players a little stronger than the simulator's.
  Decide whether the model should count both, or the budgets shrink.
- **Sheathing**, vendors and the bank (M4), saving the inventory (M5).
