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
| `data/items.json` | The item model: power budget curve, the five rarities (budget, weapon multiplier, item-level offset, implicit share, affix counts, aspect chance, socket, emissive cap, vendor value, tempering charges), the 19 paperdoll slots with budget and armour shares, item stats with their budget cost and caps, the six material tiers, weapon DPS and hands, base archetypes, which weapon kinds each class may use, tack, durability. |
| `data/loot.json` | Drops per rank, coin, trophies per mob family, the dungeon upgrade, seeded-item odds, affix families, affixes, aspects, regional and lineage biases, and seeded archetypes. |

The roller is `rules/src/loot/`. **`Rules::loot(&LootSource, seed)` is the one function that makes loot**, for every source: kills (with veteran keepsakes and named boss rewards), treasure chests, vendor wares, quest rewards, a new character's weapon, the first-return prize, Conjure Armaments, named items and test kits. Each source's rules are in its own file there (`loot.rs` kills, `treasure.rs`, `vendor.rs`, `kits.rs`, `veteran.rs`); the private `build_item` (through one private `assemble`) is the only place an item's numbers are made, so nothing outside the loot module can build an item. A new way to find gear is a new `LootSource` variant.

## Decisions

- **Early weapons.** From encounter level 2 through `items.json`'s `starter_weapon_through` (7), a random weapon for a known class uses its starting fighting style and primary skill. It beats starter item level and is wearable at the encounter level. Veterans, guardians and bosses drop weapons at least as high as their own level. Weapon frequency, fixed named items and nonweapon rolls are unchanged.
- **Personal loot** (LOT-12). Every player rolls their own drop for a kill with their own seed; nobody needs or greeds. Items can be traded freely inside a party (relics excepted: soulbound). 60% of item drops are a base the looter's class can use in its own armour weight (`usable_bias`); the rest is anything, for salvage, vendors or a friend. Those usable drops also lean their affixes to the class (Arnd 2026-12-14): each affix's weight is multiplied by `class_affix_floor` (0.15) plus the rest times the share of its stats the class uses (`Rules::stat_use`: attributes by the class's gear weights, mana and spell stats only for mana classes, melee stats not for casters, block only with a shield; resists and the like half). A Rare plate chest rolled for a warrior gets about 62% of its affix weight in stats a warrior uses, against 41% unbiased.
  In the playable alpha, personal rolls apply to seeded boss rewards. Each player within XP
  range gets a separate claim on the same body. Ordinary loot still belongs to the killer,
  their pet's owner or the player with most threat. A character keeps the first-kill guarantee
  until the item reaches their inventory, including across saves and guest sessions.
- **How often things drop** (LOT-01): a Standard mob drops an item 15% of the time, a Veteran 45%, a Boss always 2, a Sovereign always 3. Beasts drop half as often and carry no coin but often a trophy (pelt, fang). Rarity per rank: Standard 84% Common, 14% Uncommon, 1.8% Rare, 0.2% Exquisite (magic items are rare from ordinary mobs so they feel special, Arnd 2026-12-12; minions 93/6.5/0.5, Veterans 60/30/9/1); Bosses 25% Uncommon, 50% Rare, 25% Exquisite; only Sovereigns drop Mythics (10%). Inside a dungeon each item has a 10% chance to step up one rarity. There is no party luck and nothing to buy that raises drops. **A veteran always leaves something magic** (Arnd, 2026-12-28), at every level: a roaming one its keepsake, every other mob or named foe of Veteran rank an Uncommon or better. When nothing it rolled is magic, one more item comes from its rank's table without the Commons (75% Uncommon, 22.5% Rare, 2.5% Exquisite; Uncommon only up to mob level 5). What carries no gear leaves a ring or a trinket.
- **Plain gear of the first levels** (Arnd, 2026-12-12; `items.json` → `mundane`): Commons up to iLvl 6 carry no stat lines at all, only a weapon's damage or a piece's armour. Mobs up to level 5 drop only Commons, and 1.6 times as often. New characters start with a plain weapon of their class and nothing else (`Rules::starting_weapon`, `Inventory::new_character`); their first armour comes from hunting: the start towns' restless bones and young outlaws (bestiary `gear_chance` 0.35) leave a plain piece of the looter's own armour weight on about a third of kills (`Rules::roll_armour`). Mobs of the first levels are softer to match (`mobs.json` → `fledgling`: 0.6 of their health and damage at level 1, rising to full at level 10), so a level 1 character with only its weapon still wins most even fights (`rules/tests/first_steps.rs`). The first-return reward is a plain Common too.
- **What a mob holds, it leaves** (Arnd, 2026-12-24; `loot.json` → `arms`, `rules/src/loot/carried.rs`): fighters with hands carry a real weapon of the game, one sees which, and that very item lies in the loot of everyone who earned the kill. A kin says which weapons a kind of fighter carries and how many of them have one (the others fight bare-handed); bandits and guards always have the one of their look. Most of it is **Worn**, a rarity below Common: 0.8 of a Common's weapon damage, a twentieth of its value, no stat lines, one level lower, and a name of its tier's neglect (Rusty, Notched Steel, Pitted Deep-Iron, …), so weapons are common from the first level and better metal comes with the level. `share` (0.35) of the kind's ordinary item chance goes to the weapon being a proper find instead, rolled by rank like any other. Veterans and bosses never carry a Worn one. Each mob has a seed of its own for it (`Host::carried`), told to guests; the next one in its place brings something else, walking away and back does not. Pets, far crowds and named bosses keep the weapon their model came with.
- **Item level** (LOT-02): mob level + rarity offset (Common −1, Uncommon 0, Rare +1, Exquisite +2, Mythic +3) + a roll of −1..+2, clamped to 1..65. Required level is item level − 1, at most 60.
- **Budget to stats** (LOT-03): `budget = (12 + 2.65·iLvl + 0.032·iLvl²) × rarity × slot share × quality`. The budget is spent in lines: the base's own (implicit) stats take a share (Common 100%, Uncommon 30%, Rare 25%, Exquisite and Mythic 20%), the affixes split the rest. A stat line's value is `points × share / cost`, where `cost` is the budget points one unit of the stat costs (`items.json` → `stats`: 1 per attribute, 0.6 per resist point, 3 per 1% crit, 0.15 per health point, and so on). Commons have a 30% chance of one unnamed minor affix.
- **Slots** (LOT-03, LOT-09): 19 paperdoll slots: main hand, off hand, ranged, eight armour slots, neck, two rings, trinket, cloak, light source, class focus, mount tack. Budget shares: armour 1.00 split as 06 says, weapons 0.10 main / 0.06 off / 0.16 two-hand / 0.08 ranged, neck 0.10, ring 0.09 each, trinket 0.10, cloak 0.10, light 0.05, focus 0.10, tack none (tack carries mount speed 5–15% and 4–12 bag slots by rarity instead). A Ranger can hold a bow and two blades; Warriors and Rogues carry thrown weapons in the ranged slot. A hand torch is an off-hand item that also lights; Bard instruments are class foci.
- **Armour and weapons** (LOT-04): an armour piece has `armour_for(weight mitigation, iLvl) × slot armour share × tier bonus`, so a full set at the player's level gives exactly the mitigation combat assumes (cloth 21% … plate 57%). Shields add 6–18% of a plate set's armour and 10–26% block. Weapon DPS is `(7 + 1.05·iLvl) × rarity × hands × tier bonus × quality`; hits spread ±30% around `DPS × delay`. Each base has its own delay (1.8 s dagger to 3.8 s maul) and damage type.
- **Quality and the rarity promise**: drops roll quality 0.96–1.04, artisan shells 1.04–1.08 (+2 tempering charges). With these, 06 §3.3's promise (an Exquisite iLvl 35 never rolls weaker than an Uncommon iLvl 38) holds from iLvl 35 up, against drops and crafted items. Below 35, three levels outgrow a rarity step on purpose: early on, level matters more than colour.
- **Affixes and aspects** (LOT-05): six prefix families of five tokens and four suffix families (8 attribute pairs, 6 resists, 4 sustain, 4 tactical), each token with its own minimum item level, roll weight and stat mix. An item never has two affixes of one family. Aspects are **combat procs in the same `Effects` structure as abilities**: each is a toggle status with procs (trigger, chance, internal cooldown, optional condition). That makes them simulable today (`combat-sim --aspect <id>`) and makes later augments the same thing. On ordinary rolls the chance rises with item level for Rare and Exquisite gear. At item levels 10 and 60 it is 5% and 20% for Rare, 25% and 75% for Exquisite. Mythic gear always rolls. Named rewards carry their signature and treasure keeps its guaranteed enchantment.
- **Regional bias** (06 §3.5): a drop takes the bias of its region and of its killer's lineage (Hollowed Dead, Ashen Blight) at once. A bias multiplies affix family weights by 2.0, individual affixes by 2.5, aspects by tag by 3.0, and offers the region's materials (weight 3 against the tier default).
- **Seeded archetypes** (LOT-06, LOT-07): a seeded item has a fixed name, base, rarity, item level, material, signature aspect and locked stat lines; it rolls only the affixes its rarity leaves free (a seeded Mythic rolls one prefix and one suffix, the two locked lines being its fixed pair; plus the Loom-Socket). A boss with a seeded pool gives one seeded item on each character's first kill, then on 35% of kills; Sovereigns every kill; always on top of the normal drops. Three examples are in the data (Ironmaw's greatsword, Torvald's crown, Vaelryx's longbow); the rest come with the content pass.
- **Names** (LOT-14): `[Prefix] [Material] [Base] [of Suffix]` for every procedural rarity (Commons `[Material] [Base]`); Exquisite and Mythic show their aspect as a badge, not in the name, as 06's samples already did. Seeded items: `[Proper Name] [of Suffix]`.
- **Weight and durability** (LOT-10, LOT-11): every base has a weight in stone; armour sets weigh cloth 10, leather 24 (under the Monk's 25), chain 40, plate 60. Durability drops only on death (10 per death on every equipped item); at 0 an item gives no stats until repaired; repairing from broken costs 20% of the item's value.
- **Vendors** (LOT-13): Loom-Forged vendors in the trade hubs carry 6 procedural items (70% Uncommon, 30% Rare) rolled with their region's bias at the region's level band, rerolled every Solvanic day (72 real minutes), at 4× value. See [`WORLD.md`](./WORLD.md).

## The gear model and the roller agree

The combat simulator does not roll items: it gives the player a full kit at one item level and rarity. That kit's attribute points are `kit budget × the rarity's attribute_share`, split by the class's gear weights. `attribute_share` is what the roller really puts into attributes (Common 0.97, Uncommon 0.735, Rare 0.705, Exquisite and Mythic 0.668); a pin rolls thousands of items and fails if the two drift apart by more than 0.03. Weapon slots now count in the kit (pass 1 left them out) and the rolled affix mix carries more attributes than pass 1 assumed (61% of an Uncommon kit). Together that is about 20% more attribute points from gear: even fights got about 3% shorter and self-tanking Rogues and Monks keep about 5 points more health (table in [`COMBAT.md`](./COMBAT.md)). The secondary stats on items (attack and spell power, crit, resists, regeneration) are not in the 1v1 simulator yet.

## Tools

```text
cargo run --release -p solvane_sim --bin loot-sim -- --level 20 --kills 10000          # rarity mix, coin, income per hour
cargo run --release -p solvane_sim --bin loot-sim -- --level 29 --region ironspine --show 8
cargo run --release -p solvane_sim --bin loot-sim -- --level 30 --rank boss --dungeon --class warrior --show 5
cargo run --release -p solvane_sim --bin loot-sim -- --item plate_head --rarity rare --ilvl 29 --region ironspine --seed 7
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
- The Tier II "Silvered" sub-roll remains open. `pick_aspect` already filters random aspects by optional slot group. Exact slots such as feet and item families such as shields still need eligibility rules.
- Aspect effects the simulator cannot express yet are noted on the aspect (`note`): Loom-Echo is approximated as a 40% arcane bolt, Serpent-Fang's silence, Silver-Beak's heal-on-cleanse, Pack-Howl's pet lifesteal and Jotun's knockback immunity are left out.
- The bible's sample items carry about twice the stats the budget formula gives; they stay as illustrations, with a note pointing to `loot-sim`.
