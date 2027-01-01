# Loot: items, drops and the roller

Systems pass 2 (0.009). This fills the loot gaps from [`GAPS.md`](./GAPS.md) (LOT-01..14). **The numbers live in `data/items.json` and `data/loot.json`; this page explains them.** Where this page and a data file disagree, the data file wins; where the bible and a data file disagree, the data file wins and the bible gets corrected.

For exploration rewards, slot restrictions and shared effects, see [Treasure and enchanted equipment](TREASURE_PLAN.md).

## Checking exploration treasure

To rebuild placements twice and compare the results, run
`cargo test -p solvane_game --bin solvane wilderness_treasure -- --ignored --nocapture`.
Set `SOLVANE_TREASURE_REPORT` to an output CSV path for the exact positions, levels, bases,
rarities and enchantments in the solo world. Keep this spoiler list out of the player manual.
The first two columns are map X and Z. The third gives the ground height under the chest,
which may be below a roof.

## Where the numbers are

| File | Holds |
| --- | --- |
| `data/items.json` | The item model: power budget curve, the rarities (budget, how they are made, item-level offset, bonuses, enchanted or not, socket, emissive cap, vendor value, tempering charges), the grades of craft, what a usual kit is made of (`kits`), the 19 paperdoll slots with budget and armour shares, item stats with their budget cost and caps, the six material tiers, weapon DPS and hands, base archetypes, which weapon kinds each class may use, tack, durability. |
| `data/loot.json` | Drops per rank, coin, trophies per mob family, the dungeon upgrade, seeded-item odds, affix families, affixes, aspects, regional and lineage biases, and seeded archetypes. |

The roller is `rules/src/loot/`. **`Rules::loot(&LootSource, seed)` is the one function that makes loot**, for every source: kills (with veteran keepsakes and named boss rewards), treasure chests, vendor wares, quest rewards, a new character's weapon, the first-return prize, Conjure Armaments, named items and test kits. Each source's rules are in its own file there (`loot.rs` kills, `treasure.rs`, `vendor.rs`, `kits.rs`, `veteran.rs`); the private `build_item` (through one private `assemble`) is the only place an item's numbers are made, so nothing outside the loot module can build an item. A new way to find gear is a new `LootSource` variant.

## Decisions

- **Craft and magic are two things** (Arnd, 2027-01-01). *Craft* is how well a thing is made: crude 0.8, ordinary 1, fine 1.1, masterwork 1.2 times the damage, armour, block, light and a staff's spell power (`items.json` → `crafts`). *Magic* is what it does on top. Plain things have no bonus at all, but come in every grade (rings, amulets, trinkets and class focus items, which would do nothing then, are always magic: `Rules::plain_on`), so the best steel is a plain masterwork and has its place beside a magic piece. Uncommon and Rare things are ordinary work, Exquisite fine, Mythic masterwork. Craft is rolled by the source (`craft` of each rank, `vendors.ware_craft`, `quests.json` rewards).
- **A bonus raises one thing** (Arnd, 2027-01-01: many tiny ones are "uninteresting and fuzzy"). Uncommon has one bonus with the whole budget, Rare two that share it, Exquisite one big one, Mythic two. No other lines. A stat's `least` is the smallest line worth having: an item too small for it never rolls it, nor one whose budget would go over the cap.
- **Enchantments are rare and felt** (Arnd, 2027-01-01): always on Exquisite and Mythic, never on Uncommon or Rare. The test for one: the wearer misses it within a minute of taking the item off. So it either changes a fight by about a tenth (measure it: `combat-sim --aspect <id>`, alone and with `--foes 3`), rescues its wearer, or lets them do something new in the world (run, jump twice, drift down, breathe under water, see traps). 23 of them can come on anything that fits, in chests and from bosses alike, by their `weight`.
- **A named item's enchantment is its own** (Arnd, 2027-01-01): no other item has it, and the loader refuses a second one. Every Exquisite and Mythic named item has one, and the Rares of the bosses one remembers. The other named items have none: they raise their one stat strongly.
- **Early weapons.** From encounter level 2 through `items.json`'s `starter_weapon_through` (7), a random weapon for a known class uses its starting fighting style and primary skill. It beats starter item level and is wearable at the encounter level. Veterans, guardians and bosses drop weapons at least as high as their own level. Weapon frequency, fixed named items and nonweapon rolls are unchanged.
- **Personal loot** (LOT-12). Every player rolls their own drop for a kill with their own seed; nobody needs or greeds. Items can be traded freely inside a party (relics excepted: soulbound). 60% of item drops are a base the looter's class can use in its own armour weight (`usable_bias`); the rest is anything, for salvage, vendors or a friend. Those usable drops also lean their affixes to the class (Arnd 2026-12-14): each affix's weight is multiplied by `class_affix_floor` (0.05) plus the rest times how much the class uses its stat (`Rules::stat_use`: attributes by the class's gear weights, mana and spell stats only for mana classes, melee stats not for casters, block only with a shield; resists and the like half).
  In the playable alpha, personal rolls apply to seeded boss rewards. Each player within XP
  range gets a separate claim on the same body. Ordinary loot still belongs to the killer,
  their pet's owner or the player with most threat. A character keeps the first-kill guarantee
  until the item reaches their inventory, including across saves and guest sessions.
- **How often things drop** (LOT-01, rarer since 2027-01-01: "too many magic items drop right now"): a Standard mob drops an item 15% of the time, and that one is magic in 1 of 15 cases, so magic comes about once in 100 kills (5% Uncommon, 1.4% Rare, 0.2% Exquisite); of the plain ones 18% are fine and 4% masterworks. A Boss leaves one magic item (30% Uncommon, 45% Rare, 25% Exquisite) and one plain masterwork, a Sovereign two magic ones, the only Mythics among them (15%), and a masterwork. Beasts drop half as often and carry no coin but often a trophy (pelt, fang). Inside a dungeon each item has a 10% chance to be a step better: a plain one better made, a magic one of the next rarity. There is no party luck and nothing to buy that raises drops. **A veteran always leaves something good** (Arnd, 2027-01-01), at every level: a roaming one its keepsake, every other one a find of `good_finds`, when nothing it rolled was good anyway: 67% a plain masterwork, else magic. What carries no gear leaves a ring or a trinket, which is always magic (`Rules::plain_on`); from mob level 6 up 1 in 100 of their kills leaves one.
- **Chests** (`treasure`; Arnd, 2027-01-01): a plain masterwork (42%), Uncommon (26%), Rare (12%) or an enchanted Exquisite (20%). The great chest at a dungeon's end (a delve's reliquary, `Mechanism::great_treasure`) is always enchanted.
- **Plain gear of the first levels** (Arnd, 2026-12-12; `items.json` → `mundane`): Mobs up to level 5 drop only plain things, and 1.45 times as often. New characters start with a plain weapon of their class and nothing else (`Rules::starting_weapon`, `Inventory::new_character`); their first armour comes from hunting: the start towns' restless bones and young outlaws (bestiary `gear_chance` 0.35) leave a plain piece of the looter's own armour weight on about a third of kills (`Rules::roll_armour`). Mobs of the first levels are softer to match (`mobs.json` → `fledgling`: 0.6 of their health and damage at level 1, rising to full at level 10), so a level 1 character with only its weapon still wins most even fights (`rules/tests/first_steps.rs`). The first-return reward is a plain Common too.
- **What a mob holds, it leaves** (Arnd, 2026-12-24; `loot.json` → `arms`, `rules/src/loot/carried.rs`): fighters with hands carry a real weapon of the game, one sees which, and that very item lies in the loot of everyone who earned the kill. A kin says which weapons a kind of fighter carries and how many of them have one (the others fight bare-handed); bandits and guards always have the one of their look. Most of it is **Worn**, a rarity below Common: 0.8 of a Common's weapon damage, a twentieth of its value, no stat lines, one level lower, and a name of its tier's neglect (Rusty, Notched Steel, Pitted Deep-Iron, …), so weapons are common from the first level and better metal comes with the level. `share` (0.35) of the kind's ordinary item chance goes to the weapon being a proper find instead, rolled by rank like any other. Veterans and bosses never carry a Worn one. Each mob has a seed of its own for it (`Host::carried`), told to guests; the next one in its place brings something else, walking away and back does not. Pets, far crowds and named bosses keep the weapon their model came with.
- **Item level** (LOT-02): mob level + rarity offset (Common −1, Uncommon 0, Rare +1, Exquisite +2, Mythic +3) + a roll of −1..+2, clamped to 1..65. Required level is item level − 1, at most 60.
- **Budget to stats** (LOT-03): `budget = (12 + 2.65·iLvl + 0.032·iLvl²) × rarity × slot share × quality`. The bonuses share it (one takes it all). A line's value is `points / cost`, where `cost` is the budget points one unit of the stat costs (`items.json` → `stats`: 1 per attribute, 0.6 per resist point, 3 per 1% crit, 0.15 per health point, and so on).
- **Slots** (LOT-03, LOT-09): 19 paperdoll slots: main hand, off hand, ranged, eight armour slots, neck, two rings, trinket, cloak, light source, class focus, mount tack. Budget shares: armour 1.00 split as 06 says, weapons 0.10 main / 0.06 off / 0.16 two-hand / 0.08 ranged, neck 0.10, ring 0.09 each, trinket 0.10, cloak 0.10, light 0.05, focus 0.10, tack none (tack carries mount speed 5–15% and 4–12 bag slots by rarity instead). A Ranger can hold a bow and two blades; Warriors and Rogues carry thrown weapons in the ranged slot. A hand torch is an off-hand item that also lights; Bard instruments are class foci.
- **Armour and weapons** (LOT-04): an armour piece has `armour_for(weight mitigation, iLvl) × slot armour share × tier bonus`, so a full set at the player's level gives exactly the mitigation combat assumes (cloth 21% … plate 57%). A cloak adds 0.5 to 0.75% of a plate set's. Shields add 6–18% of a plate set's armour and 10–26% block. Weapon DPS is `(7 + 1.05·iLvl) × craft × hands × tier bonus × quality`, whatever the rarity; hits spread ±30% around `DPS × delay`. Each base has its own delay (1.8 s dagger to 3.8 s maul) and damage type.
- **Quality and the rarity promise**: drops roll quality 0.96–1.04, artisan shells 1.04–1.08 (+2 tempering charges). With these, 06 §3.3's promise (an Exquisite iLvl 35 never rolls weaker than an Uncommon iLvl 38) holds from iLvl 35 up, against drops and crafted items. Below 35, three levels outgrow a rarity step on purpose: early on, level matters more than colour.
- **Affixes and aspects** (LOT-05): six prefix families and four suffix families, each affix with its one stat, its own minimum item level and roll weight; half of the class focus items raise what their base `leans` to (a quiver armour penetration; `lean_share`). Aspects (the player reads *enchantment*) are **combat procs in the same `Effects` structure as abilities**: each is a toggle status with procs (trigger, chance, internal cooldown, optional condition, `school` for hits of one kind of damage only, `around` to reach every foe within so many metres), stat changes or tags (`levitate`, `air_step`, `water_breathing`, `sense_traps`). `on_kill` also counts what the wearer's pet kills. Each has a `description` of what the wearer notices; the card adds the numbers. That makes them simulable today (`combat-sim --aspect <id>`) and makes augments the same thing.
- **Regional bias** (06 §3.5): a drop takes the bias of its region and of its killer's lineage (Hollowed Dead, Ashen Blight) at once. A bias multiplies affix family weights by 2.0, individual affixes by 2.5, aspects by tag by 3.0, and offers the region's materials (weight 3 against the tier default).
- **Seeded archetypes** (LOT-06, LOT-07): a named item has a fixed name, base, rarity, item level and material, perhaps an enchantment of its own, and raises the one stat its `raises` names (a Mythic two). Nothing of it is rolled but its quality. A boss with a seeded pool gives one named item on each character's first kill, then on 35% of kills; Sovereigns every kill; always on top of the normal drops.
- **Names** (LOT-14): `[Prefix] [Material] [Base] [of Suffix]` for every procedural rarity (plain ones `[Fine or Masterwork] [Material] [Base]`); Exquisite and Mythic show their aspect as a badge, not in the name, as 06's samples already did. Named items have their own.
- **Weight and durability** (LOT-10, LOT-11): every base has a weight in stone; armour sets weigh cloth 10, leather 24 (under the Monk's 25), chain 40, plate 60. Durability drops only on death (10 per death on every equipped item); at 0 an item gives no stats until repaired; repairing from broken costs 20% of the item's value.
- **Vendors** (LOT-13): plain wares are ordinary, fine or masterwork (35/50/15%); rings, amulets, trinkets and class focus items are Uncommon. Loom-Forged vendors in the trade hubs carry 4 better pieces (half of them plain masterworks, 35% Uncommon, 15% Rare) rolled with their region's bias at the region's level band, rerolled every Solvanic day (72 real minutes), at 4× value. See [`WORLD.md`](./WORLD.md).

## The gear model and the roller agree

The combat simulator does not roll items: it gives the player a usual kit at one item level and rarity (`Rules::model_gear`). In an Uncommon kit 40% of the pieces are Uncommon and the rest plain, half of those fine or better (`items.json` → `kits`). The magic pieces give `kit budget × their share × the rarity's attribute_share` attribute points, split by the class's gear weights. `attribute_share` is what the roller really puts into attributes (about 0.4); a pin rolls thousands of items and fails if the two drift apart by more than 0.03.

**A character's own strength.** Plain gear gives no attributes, so since 2027-01-01 most of what a kit used to give grows with the character instead: `combat.json` → `attributes.own_share` (0.7) of a plain kit's budget above level 1 (`Rules::own_points`). A usual kit gives the same sheet as before within 5% from level 20 up, and the fight pins read the same. Below that the model used to assume far more than a real beginner wears. It does not sharpen a character's eyes (`perception.rs`).

## Tools

```text
cargo run --release -p solvane_sim --bin loot-sim -- --level 20 --kills 10000          # rarity mix, coin, income per hour
cargo run --release -p solvane_sim --bin loot-sim -- --level 29 --region ironspine --show 8
cargo run --release -p solvane_sim --bin loot-sim -- --level 30 --rank boss --dungeon --class warrior --show 5
cargo run --release -p solvane_sim --bin loot-sim -- --item plate_head --rarity rare --ilvl 29 --region ironspine --seed 7
cargo run --release -p solvane_sim --bin loot-sim -- --item plate_head --rarity common --craft masterwork --ilvl 29
cargo run --release -p solvane_sim --bin loot-sim -- --seeded torvald_crown --seed 3
cargo run --release -p solvane_sim --bin loot-sim -- --wage                             # wage curve against what loot pays
cargo run --release -p solvane_sim --bin combat-sim -- --class rogue --level 30 --aspect clockwork_overdrive
```

`--json` prints items as JSON. Same seed, same item.

**The rules page.** Every rule of item creation on one page, read from this code and the data
(the prose of each source sits beside its numbers in `rules/src/loot/digest.rs`; the example
items are rolled by `Rules::loot` itself):

```text
cargo run --release -p solvane_sim --bin loot-rules -- --out tools/loot_page/loot-rules.json
```

Then open `tools/loot_page/index.html` through a local server (`python3 -m http.server --directory tools/loot_page`),
or republish the artifact "How items are made" with both files (`index.html`, `loot-rules.json`).
`loot-rules.json` is not committed: it is made fresh from the code each time.

## Pins

In `rules/tests/pins.rs`, each watched failing once: same seed gives the same drop; the rarity promise from iLvl 35; the gear model matches rolled items; every aspect fires in a fight; seeded items keep their identity on every roll; the wage curve matches what loot pays (see `WORLD.md`).

## Still open

- Salvage yields, reforging rules beyond the charges and coin fee, aspect extraction and crafting (CRF-01..05): the crafting pass.
- The full seeded pools for every named boss and the 14 relics' stage items: the content pass.
- The Tier II "Silvered" sub-roll remains open.
- Loom-Echo strikes with an arcane bolt instead of repeating the very spell.
- The bible's sample items carry about twice the stats the budget formula gives; they stay as illustrations, with a note pointing to `loot-sim`.
