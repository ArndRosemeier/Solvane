# Combat: decisions, numbers and the simulator

Systems pass 1 (0.007), updated in pass 2 (0.009). This fills the combat, attribute, class-kit and XP gaps from [`GAPS.md`](./GAPS.md) (CMB, STA, PRG, CLS). **The numbers live in `data/`; this page explains them.** Where this page and a data file disagree, the data file wins. Where the bible and a data file disagree, the data file wins and the bible gets corrected.

## Decisions (Arnd, 2026-12-05)

- **Tab targeting** with auto-attack and cast bars (CMB-18). A player begins a fight ready to swing at an engaged target. Manual toggles last for the fight.
- **Interrupts.** An interrupted cast (or one broken by stun, mez or fear) cannot start again until its own cooldown ends, and for at least `cc.interrupt_lockout` (3 s). After `cc.dr_steps` interrupts in one `cc.dr_window` a caster shrugs off further interrupts until the window ends. Rotations interrupt with `target_cast_ends_within` (the last 0.6 s of the bar). See `Fight::interrupt` and `Fight::lock_out` (0.421).
- **Resource recovery.** Player abilities share action timing. Most spend power. Only major abilities can carry long individual cooldowns. In combat, base mana per second is the smaller of 1.6% of maximum mana (Bard 1.1%) and 4 times the level multiplier for mana costs. Recovery scales by `0.05 + 0.95 * (current / maximum)^2`. Rest uses each class's rest rate. Sitting (meditation, `/sit`) multiplies rest recovery of health and reserves by `flow.meditation_mult` (1.5: 50% faster, Arnd 2026-12-14). The difficulty's `recovery` multiplies all of it: Hard is 0.57, so a sitting caster refills mana from empty in about 3 minutes, and from 60% in under 20 seconds (`fight::refill_seconds`). See `Recovery::new` and `data/combat.json` (`flow`).
- **Living followers.** [The design and balance notes](SUMMONING_AND_RESERVES.md) cover majors, charm, minor defenders and the level 9 reserves. The first major costs a class share of full natural recovery, each further major adds a fixed share, and every minion that stays until sent away (the Magician's) has a small flat share. Helpers that leave by themselves (Necromancer, Druid, Shaman) cost no upkeep. The tuning lives in `combat.json` under `pet_upkeep`. Use `Fight::pet_bill` for the current group, `pet_forecast` before a cast. The newest follower leaves first on failure to pay.
- **Summons.** Pet health follows a curve of its own (`curves.pet_hp`), times the pet's power and health factors in `data/mobs.json`. Tune health alone with `hp` since power also scales attacks. Fire trades health for a permanent Flame Barbs shield. Each direct weapon hit triggers fire damage against the attacker worth 40% of the pet's base swing before defenses. Spells and periodic damage do not trigger it.
- **One seamless world, no zone lines.** Sanctuary leashes and "zone entrance" wording in the bible mean a dungeon or region entrance, not a loading screen.
- **Difficulty is a setting picked at a new game** (`story`, `normal`, `veteran`, `hard`, `legend` in `combat.json`): it multiplies mob health and damage on top of `power.mob`. The ladder was raised on 2026-12-14 (Arnd: every level too easy, issue #463). Base `power.mob` is now hp 1.25 and damage 0.8, and the levels give story 0.85/0.8, normal 1/1, veteran 1.12/1.1, hard 1.25/1.2, legend 1.5/1.4. The ladder leans on mob health because health is what reaches casters and pet classes: fights last longer, mobs reach the caster, and adds overlap. Damage alone hardly touches them. Legend recovery went from 0.18 to 0.3, so that rests stay near 4 minutes. In the sim's median class, even fights are always won, and an add is survived about 50% of the time on Normal, 25% on Hard and under 10% on Legend.
- **Charges are kept until spent** (Arnd, 2026-12-16). Counted pools that build in a fight (Wizard Ley Charge, Paladin Zeal, Rogue Edge, Shadowknight Dread, Warrior Momentum) no longer fade out of a fight: a player saves them for the next pull, a strategic resource. Only death clears them. Ranger Focus, which refills by itself in a fight, still fades out of one. The loader refuses `decay_rest` on a pool without in-fight regeneration.
- **Class traits** (`classes/*.json` `passives`, from a level): toggles the player always has (`Sheet::passives`). Warrior Iron Constitution gives +60% health recovery out of a fight and 0.4% of max health per second in a fight (`Stat::HpRegenPct`, `Stat::HpRegenCombat`). Monk Zen Meditation gives +25% health, +20% damage and 3× health recovery while sitting (`Stat::SitHpPct`). Rogue Cutthroat's Grit gives +25% health and +20% damage, growing by level. Melee needed these to stay playable under the new ladder. Escapes came earlier too: Rogue Smoke-Bomb at Lv 11, Crimson Flask at Lv 6 (and it triples health recovery for 30 s), Monk Feign Death at Lv 8, and the new Warrior Fall Back at Lv 6. **Mobs never scale with party size** (CMB-23): a Standard mob is the same mob for 1 or 4 players.
- **Level 9 reserves**. Each class can learn a free-to-cast, instant self buff at the trainer. The player chooses when to activate it, even against one enemy. No crowd bonus appears on a second pull. Normal rotations leave this cooldown alone. See [Summoning, control and the level 9 reserves](SUMMONING_AND_RESERVES.md) for the class bonuses, recovery curve, upkeep and test cases. The Ranger's Trail-Hardened and the Wizard's Seasoned Arcanist remain independent traits.
- **Tight-spot powers**. Ten classes have one strong power from 12 that rests 10 to 15 minutes, the other four call helpers. See the same document. What they are made of works for any ability: `Cc::Turn` (an enemy fights the nearest of its friends), the status tags `deathless` (health stays at 1 or more), `duel` with `duel_foe` (only the marked enemy can hurt the holder) and `certain` (no resist roll, immunities still hold), and `ground.springs` (works once, on the first enemy to step in).
- **Augment points**. An extra lesson with `keeps_augment_point` leaves the class's point schedule intact. All level 9 reserves use it. A Cleric, Enchanter, Magician or Rogue already had another lesson there and still gets no point at 9. The other ten classes keep their point. `Rules::augment_levels` applies this to old saves and new characters alike.
- **Abilities are data.** Every ability is one JSON record with an `effects` block: a big structure of possible effects (damage, heal, statuses, resources, threat, interrupt, movement, cleanse, summon, cooldown changes) of which an ability fills one or a few. Using an ability is one function, `Fight::use_ability`, and applying effects is one function, `Fight::apply_effects`. Procs, song pulses and (later) augments are just more `Effects` records through the same function, so a new special is data, not code.
- **Rank scaling is continuous** (PRG-05): an ability does not have ranks; its damage follows the user's level and stats. Mana costs in the data are the cost at the unlock level and grow with level (`mana_cost` curve), so old spells stay affordable but are not free. A cost never follows the player's own maximum, or a growing pool would buy nothing (Arnd, 2026-12-28): use `amount`, or `pct_of_base`, a share of what the class has at that level in the usual gear. Two abilities cost a share of the full pool (`pct_of_max`) for a reason of their own: Lay on Hands and Mana Twitch. A share of the player's health is a sacrifice and stays allowed.

## Where the numbers are

| File | Holds |
| --- | --- |
| `data/combat.json` | Every formula constant: haste cap, crits, armour and resist mitigation, spell land chance, the level-delta table (Δ −8..+8: con colour, hit chance, damage both ways, XP), damage type → defence, attribute effects, threat, regeneration, difficulty presets. |
| `data/items.json` | The item model the simulator's gear comes from: item budget, rarity, slots, weapon DPS and hands (since 0.009; see [`LOOT.md`](./LOOT.md)). |
| `data/progression.json` | XP per kill and per level, expected quest share, the target hours to the cap. |
| `data/races.json` | The 10 peoples: attribute modifiers, permanent combat modifiers (resists, dodge, armour, health), perks as text. |
| `data/mobs.json` | Mob health and damage curves by level, ranks (Minion to Sovereign: health, damage, immunities, XP), families (humanoid, caster, beast, skeleton, spectral, construct, dragonkin, giant) with their abilities and rotations, and the summoned pets. |
| `data/classes/<class>.json` | One file per class: armour, weapon, resource pools, attributes and growth, health, avoidance, gear weights, the ability kit (14: the 12 of chapter 06 plus two early ones since 0.186) and its rotation (a priority list with conditions). |

Parsing is strict: an unknown or misspelt field is a load error naming the field, never ignored. The loader also checks cross-references (rotations name real abilities, summons name real pets, costs use the class's pools, the level-delta table is complete).

## The formulas

All attacks resolve in this order (CMB-03, CMB-06):

1. **Hit.** Weapons roll the con table's hit chance (`level_delta.hit`, 88% at even level). For spells, `Fight::land_chance` first finds the equal-level chance against the target's resistance. It applies `land_level_share` of the change due to the actual level gap, after capping both chances. Direct damage spells omit the resistance term because resistance already reduces damage.
2. **Avoidance** (weapons only): dodge, then parry, then block. A defender facing someone else cannot parry or block, which is what lets a Rogue's Backstab land.
3. **Crit:** 5% base plus CUN (weapons and spells), ×1.5 (heals ×1.45). Damage over time does not crit.
4. **Block** removes 50% of the hit.
5. **Level difference:** `Fight::level_mult` reads `player_damage` or `mob_damage` from `combat.json` → `level_delta`. Hit and damage adjustments are half of what they were before 1.040 (Arnd, 2026-12-29; a tenth in 1.040 to 1.042), so that a party can take on a stronger single foe and every level more makes it more dangerous: three level 4 friends beat a level 7 or 8 safely, a 10 with some risk, and rarely an 18. The XP factor keeps its full steps (Arnd, 2026-12-29): 0.4 six levels below, 1.1 at even level, 1.6 three above, nothing for grey kills.
6. **Defence:** physical damage by armour `AC/(AC + 420 + 28·attacker level)` (cap 72%), magic by the channel's resist `R/(R + 160 + 5·attacker level)` (cap 75%).
7. **Weakness, damage done and damage taken modifiers**, then **absorb shields**, then health.

**What 1.0 means.** `weapon: 1.45` is 145% of one average weapon hit, `(weapon DPS + AP/14) × delay` (CMB-01). `spell: 1.0` is a level-based reference (about one weapon hit of a same-level fighter) plus 0.18 per point of spell power (CMB-02). Heals use a separate reference that follows player health. `max_hp_pct` is a share of the receiver's maximum health. A mob's or pet's `spell: 1.0` is one of its own melee hits.

**Damage types** (CMB-07): slash, pierce and blunt meet armour; fire, cold, poison, disease, arcane and shadow meet their resist; radiant, lightning, astral, psychic and spirit meet arcane; nature meets poison. Families add per-type weaknesses (skeletons take +20% blunt, CMB-08).

**Attributes** (STA-01..03, reworked 0.063): three, STR, CUN and Resonance (RES), baseline 10. Every point above the baseline gives what `combat.json` → `attributes.effects` lists (STR: health `3.3 + 0.154·L`, attack power 0.8; CUN: finesse attack power 1.4, crit, dodge, parry 0.06–0.08%, haste 0.01%, Mez duration and Charm stability 0.4%; RES: mana `7 + 0.3·L`, spell power 1.6, resist all `0.2 + 0.01·L`, CC resistance 0.1%), times the class's profile (`attribute_profile`: `caster` health ×1.9, attack power ×0.5, crit ×2.5; `melee` no mana or spell power, magic avoidance ×3; `hybrid` magic avoidance ×2). What a class cannot use is dropped (`Rules::class_attr_rates`, the one place): finesse attack power without a bow, two weapons or fists, mana without a mana pool, parry for a class that never parries. Buffs on an attribute go through the same rates in a fight. Each class has starting values and growth per level; each race adds a few points; gear adds attribute points from the item power budget (a full kit at the character's level; the rarity's `attribute_share` of its budget, 0.735 for Uncommon, split by the class's gear weights; the share is what the loot roller really makes, see [`LOOT.md`](./LOOT.md)). The 0.063 rework kept every class's health, attack power, spell power and mana within about 10% of the six-attribute numbers.

**Skills** (reworked 0.063): fixed per class, 0–1, multipliers. The class weapon is always at 1.0; other weapons the class may use at 0.85; bare hands 0.5 (Monk 1.0). Spellcraft multiplies the spell-power part of spells (1.0 for every class that casts). A Human adds 0.02 to every skill the class has. The simulator uses the same values.

**Armour** comes from the armour weight: cloth 21%, leather 32%, chain 44%, plate 57% mitigation against a same-level attacker (the middle of 06's bands).

**Weapons:** DPS `(7 + 1.05·iLvl)` × rarity (1.00 to 1.25) × hands (two-handed 1.35, dual wield 1.45, ranged 1.25, staff 1.30, unarmed 1.40). That reproduces 06's sample items within a few percent.

**Crowd control** (CMB-11, CMB-12, CMB-13): Mez lasts 30 s (Enchanter) and breaks on any damage; Root breaks with 15% chance on each direct hit and never from damage over time; stuns, fear and mez stop casting. Hostile statuses roll the land chance against the channel named on the status, else the damage-over-time channel, else arcane; `unresistable` skips the resist part but not the level part. Damage over time from the players' side keeps only `dot_miss_share` (a tenth) of the misses, whatever else it does (a snare, a weakening): it lands about 98% of the time on a mob of your level, and resistance shows in smaller ticks instead. When the players' side casts a kind listed in `cc.miss_share`, it keeps only that share of the misses: Mez keeps a fifth. A level gap by itself never makes the target immune. Veterans are immune to Charm, Bosses to Mez, Charm and Fear; Sovereigns also to Stun; constructs to Mez, Charm and Fear; spectral undead to Root and Charm.

**Statuses** (CMB-15, first rule): the same status refreshes (and stacks up to its `max_stacks`); statuses with the same `group` replace each other (Wildshape forms). Buff categories across classes (which hastes stack) come in pass 2.

**Threat** (CMB-14): 1 threat per point of damage, 0.45 per point of effective healing (none for overhealing), tank abilities ×2.5. A mob switches when someone exceeds its target's threat by 10% in melee or 30% at range. Taunt sets the taunter just above the top. Feign Death and Memory Blur wipe the user from every threat list; the mob stands idle for 6 s and then notices the nearest player again (CMB-21).

**Pets and their owner's threat** (Arnd, 2026-12-29): the owner of a pet (a summon or a charmed mob) makes `threat_pet_share` (5%) of all the threat the pet makes. When the pet is killed, dismissed or replaced, or its charm ends, `threat_pet_lost` (15%) of what each foe held against it passes to the owner, and what earlier lost pets left there doubles. So the foe stays in the fight and comes for the owner, and each pet after the first has more to beat; a pet's taunt does not outdo that part. A feign wipes all of it, and Aggro Off and transit hide the owner. While a pet is up, the swings a player makes by themselves when attacked (auto-attack not switched on) earn no threat. Measured on a boss of the owner's level with an owner who only summons (`each_pet_after_the_first_costs_its_owner_more`, slow, prints the table): the first pet costs nothing, the second about a quarter to 60% of the owner's health (4 to 39% when it was replaced before it died), the third a third to 1.7 times all of it, the fourth all of it or more.

**Magic weapons** (CMB-20): spectral undead take nothing from non-magic weapon hits. Spells, pets and mobs always count as magic; a player weapon is magic from iLvl 15 at Uncommon or better (06 §3.2).

**Casting** (CMB-09, CMB-10): no global cooldown since 0.186 (cast time is the balance; instants are held back by their cost and cooldown, so a warrior can burst and is then dry), cast time / (1 + spell haste). A caster cannot move while casting unless the ability says `cast_while_moving`; there is no pushback.

## Kit changes against chapter 06

- Interrupt by Lv 10 for every class (06 §1.4, CLS-01): Shadowknight *Voice of Terror* 22→8 (*Disease Cloud* 8→22), Druid *Stinging Swarm* 18→10 (*Ironbark Thorns* 10→18), Shaman *Thunder-Totem Slam* 44→10, Ranger *Throat-Shot* 16→10, Bard *Vexing Chord* 12→10, Wizard *Arcane Counterspell* 14→10 (*Sunstrike* 10→14), Magician *Gale-Snap* 18→10. Chapter 06's tables are updated.
- Enchanter *Summon Mirror-Thrall* 12→5: without it the Enchanter lost almost every even fight before Lv 12.
- Shaman Slow (CLS-02): 35% at Lv 1 growing to 55% by Lv 56, on swing and cast speed. Chapters 02 and 04 now say the same.
- Solo-loop names now match the kits (CLS-03), and Chapter 04 says Endurance instead of Stamina (STA-06), Mez 30 s (CMB-12), Root 15% per hit.
- Abilities whose effect cannot exist in a 1v1 fight (resurrection, portals, pacify, charm, party mana songs) are in the data with `sim_unsupported` and a reason; rotations may not use them.

## The simulator

`combat-sim` runs one player (and pet) against one mob on a straight line: no terrain, only distance. About 11,000 fights a second on four cores.

```text
cargo run --release -p solvane_sim -- --class warrior --level 10                 # 200 fights vs an even Standard humanoid
cargo run --release -p solvane_sim -- --class wizard --level 30 --mob-level 34 --rank boss --runs 500
cargo run --release -p solvane_sim -- --class rogue --level 12 --log             # one fight, every event
cargo run --release -p solvane_sim -- --class bard --level 30 --room 40          # a 40 m room: kiting has an end
cargo run --release -p solvane_sim -- --matrix --level 20 --deltas -2..5         # every class against mob levels -2..+5
cargo run --release -p solvane_sim -- --class cleric --level 30 --sheet          # the numbers both sides start with
```

Each fight: a preparation phase (buffs, pets, stances; then the player rests to full), then the pull. The player follows the class rotation; kiters (`behaviour.kite`) step away from a slowed, rooted or feared chaser and do not start a cast the chaser would interrupt by arriving. Output: win rate, fight length, health left, DPS, rest time afterwards, XP per hour and hours to the next level at that rate, and how often each ability was used. `--json` gives one line for scripts. Same seed, same fight.

Item aspects (procs on gear) are modelled since 0.009: `--aspect <id>` (repeatable) puts an aspect from `loot.json` on the player, and the output counts how often each proc fired. Procs may now carry a condition (`when`) and fire on a finished spell (`on_cast`) or an interrupt (`on_interrupt`); `on_block` procs never fired before 0.009 and now do.

Not modelled in a duel: terrain and line of sight, more than one mob, party members, positioning beyond "facing", the secondary stats on items, consumables, masteries.

### Groups

One player or a party against 1 to 20 enemies, at once or one after another (`rules/src/skirmish.rs`, `sim/src/groups.rs`):

```text
cargo run --release -p solvane_sim -- --matrix --level 8 --foes 1..3             # every class alone against one, two and three
cargo run --release -p solvane_sim -- --class rogue --level 8 --foes 3 --every 8 # they come 8 s apart
cargo run --release -p solvane_sim -- --class warrior --with cleric,wizard --level 8 --foes 5
cargo run --release -p solvane_sim -- --class cleric --level 8 --foes 2 --trade archer --log
cargo run --release -p solvane_sim -- --trades --level 8                         # every class against each trade beside a plain fighter
```

`--creature ID` (repeatable) brings creatures of the bestiary, with their trades. A group meets 14 m apart in a square room with sides of 40 m (`data/simulation.json`); `--room 0` is open ground.

**A whole dungeon.** `combat-sim --dungeon <id>` fights every group of a place (camps, those at home of a crew, each of its pairs, each brood of a nest) against every class alone and names the failures. The id is a file of `data/encounters/` (small caves too). The player has the level of the strongest enemy of the group, `--level` sets another. One enemy or a pair is an ordinary fight, and every class should win 8 of 10 (`check.wins`); three or more are listed apart, as exceptions to be justified, and so is a veteran (alone or with one more), a place's hard fight. Bosses are named and not judged. Enemies that only magic weapons, spells and pets can hurt are marked: weapons are magic from item level 15 on, so below that six classes cannot win such a fight at all. It takes seconds for a small place and about two minutes for the Underways, and ends with an error as long as an ordinary fight fails.

```text
cargo run --release -p solvane_sim -- --dungeon cinderwick_under_vaults
cargo run --release -p solvane_sim -- --region cinderwick   # the same for the groups of a region of the open land: each recipe of its `life` at the region's lowest and highest level, with as few and as many in it as it allows
```

**Running away.** `--run 0.4` lets the player run once their health is below 40%, with whatever helps them on the way, back where they came from. An enemy gives up as in the game (`ai.json` `leash`). With `--matrix` each cell says how often they ran, how often that saved them, and after how many metres.

**Who plays.** A person (`rules/src/fight/person.rs`), not the bare rotation: they act on something new only after `reaction_s`, leave `pause_s` between casts and sometimes turn to the wrong enemy (`wrong_target`). `--hands perfect|steady|clumsy`; `steady` is the ordinary player. They know what everybody knows: put a second enemy to sleep or root it, do not wake it, slow every chaser and walk round them when they fight from afar, step back from a blow that can be dodged, heal a friend, strike together. Nobody, computer companions included, casts a root or a sleep on somebody immune to it. `--focus helpers` kills healers first. All of this follows from what an ability does, never from its id.

**Not modelled**, so a real player can do better: walls and corners (nothing to hide behind, so a dodgeable shot from afar always lands), pulling one enemy away from the others, potions, and any order of keys that the class's rotation does not know. Fights near the edge swing: a class may do better with `steady` than with `perfect` hands, because whoever waits a moment keeps more mana.

## How much each class hurts (Arnd, 2027-01-01)

Damage against one ordinary enemy of the same level, 1.0 being the median of the fourteen. It is meant in general,
not for every level. Lasting summoned pets count in full. A charm that never breaks counts half for the Bard (about 7%
more) and a quarter for the Druid (about 5%), for nobody else. Measure with `python3 -B tools/class_damage.py`, which
plays each class thrifty and lavish and takes the better: a rotation that hoards power hides half of what a class can do.

| Class | Wanted | Measured | Why |
| --- | --- | --- | --- |
| Wizard | 1.25 | 1.26 | fragile, lives by damage |
| Rogue | 1.25 | 1.27 | a real damage dealer, little to offer a group |
| Magician | 1.15 | 1.15 | its pets are its whole strength |
| Monk | 1.10 | 1.08 | damage and Feign Death |
| Ranger | 1.10 | 1.15 | damage from afar, some snares |
| Necromancer | 1.05 | 1.08 | pet, drain and Feign Death |
| Druid | 1.00 | 1.00 | root, heals, travel |
| Shaman | 1.00 | 1.04 | pet, slows, heals |
| Warrior | 0.85 | 0.90 | toughest, few other tricks; always above paladin and shadowknight |
| Enchanter | 0.85 | 0.85 | best control |
| Bard | 0.80 | 0.80 | helps the whole group, has sleep |
| Shadowknight | 0.75 | 0.75 | tough, pet, drain, Feign Death |
| Paladin | 0.70 | 0.69 | tough, heals, strong against undead |
| Cleric | 0.70 | 0.74 | best healer, has a root |

Melee grows more slowly than magic by itself, so the traits of rogue, monk and warrior add damage per level
(`per_level` on the trait's `damage_done_pct`). Paladin, Shadowknight and Enchanter take less damage in return for
what they lost. A second enemy is meant to be answered with control or a limited power: Bard and Enchanter lose such
fights, and fights against bosses, when they play alone without it.

## Calibration (first pass)

Mob health and damage curves were fitted with the simulator so that, against an even-level Standard humanoid in the open, the median class fight lasts about 20 s and the classes that tank for themselves in leather or chain (Rogue, Monk, Shaman) lose about half their health. Plate classes lose less and kill slower; pet and kiting classes lose little. Win rate / seconds / health left (60 fights each):

```text
even level, open ground       L10               L30               L60
warrior                  100% 22 s  80%   100% 20 s  75%   100% 18 s  79%
paladin                  100% 28 s  59%   100% 26 s  55%   100% 23 s  59%
shadowknight             100% 21 s  96%   100% 15 s  76%   100% 14 s  52%
cleric                   100% 18 s  68%   100% 21 s  66%   100% 24 s  65%
druid                    100% 26 s  97%   100% 28 s 100%   100% 33 s 100%
shaman                   100% 26 s  59%   100% 19 s  87%    98% 24 s  62%
ranger                   100% 27 s  95%   100% 28 s  95%   100% 22 s  94%
rogue                    100% 17 s  43%    97% 18 s  54%   100% 15 s  72%
monk                     100% 16 s  66%   100% 15 s  59%   100% 14 s  68%
bard                     100% 20 s 100%   100% 20 s 100%   100% 19 s 100%
wizard                   100% 24 s  97%    97% 21 s  97%    98% 17 s  96%
magician                 100% 14 s  99%   100% 15 s 100%   100% 15 s 100%
enchanter                100% 17 s  97%   100% 14 s  99%   100% 13 s  80%
necromancer              100% 16 s 100%   100% 19 s  98%   100% 20 s  99%
```

Since 0.009 the gear model follows the loot roller (weapon slots count, and rolled items carry more attributes than pass 1 assumed): about 20% more attribute points from gear, fights about 3% shorter and self-tankers keep about 5 points more health than in 0.007 (Rogue at L30 now wins 97% instead of 85%). The mob curves were not refitted; they are still within the targets.

These historical results predate the reduction in level modifiers. See `rules/tests/pins.rs` for current simulation checks.

**Known weak spots** (for the next balancing pass, not hidden):

- In the open, kiting is free: Druid, Bard, Wizard and Ranger take almost no damage, because the line never ends. In a 40 m room they drop to 38–75% at Lv 30–60 (Bard worst). The real answer is terrain, which the simulator does not have; `--room` is the stand-in.
- Rogue is the most fragile at Lv 20–40 (80–88% even-level wins in 0.007; 97% at L30 since the 0.009 gear model).
- Two levels up (yellow), Paladin, Shaman, Rogue and Monk at Lv 10 and Enchanter and Shadowknight at Lv 30+ mostly lose; Cleric, Druid, Bard and the pet classes do fine. Chapter 06 calls yellow "tense; demands CC, kiting or cooldowns", so some of this is intended, but the spread is too wide.
- Boss fights at Δ −4 run long for Paladin (75–85 s) and Druid (90–130 s).
- Mob hits are spiky at high level (a Standard Lv 40 mob hits leather for about a quarter of its health); a shorter mob swing delay would smooth this.
- XP per hour without campfires puts one level at 1–3.5 hours; campfires (4× rest) and quests will shorten that. Since 0.009 resting health regeneration is 0.75%/s (was 1%/s) so a campfire refills in 30–60 s as 04 says; rest without a fire got a third longer.

## Pass 3 (0.024)

`combat.json` gained the rules every class leans on; the bestiary's families and bosses use the same seam ([`BESTIARY.md`](./BESTIARY.md)).

- **Crowd control** follows `combat.json` → `cc` and `flow.dr_kinds`. Repeat controls in the same window last half as long, then a quarter, then fail.
- **Charm and Mez** share `CcRules::control_at`. Each status takes its risk from `cc.control_bands` when it lands. A creature up to `cc.permanent_charm_pct` (80%) of the charmer's level is charmed until release, death or logout (`CcRules::charm_at`): 8 at level 10, 48 at level 60. It is a share because mobs' damage is made for players' health and grows far faster than mobs' health, so four levels below was nearly full strength at 60 (Arnd, 2026-12-29). From there up to the first row the first row holds, and beyond the last row the last. A weaker creature is held long and safely: 2 minutes one level below, 5 minutes three below. The host rolls once per `control_check` interval and guests follow the host. A fresh cast restarts the interval. CUN and masteries reduce Charm risk. Damage still wakes a sleeping target.
- **Release** restores the creature's own side and level. The former owner gets `charm_threat_hits` average weapon hits of threat through `Fight::damage_threat` and `aggro_with_threat`. Enchanters can cast Mirror Shackles to gain distance. Its Root follows the usual direct-hit break rule.
- **Stacking groups**: one spell haste (the strongest), plus one song haste on top (EverQuest overhaste), all under the haste cap; one slow; one resist debuff per target; run-speed buffs. Mob passives and boss abilities are checked against the same groups at load.
- **AoE** hits at most 8 targets; no friendly fire.
- **Positional arcs**: 120° front (block, parry, frontal cones) and 120° rear (backstab, sneak-trading).
- **Feign death**: success wipes the feigner from every threat list; a fooled mob walks home and remembers the feigner for 30 s. Failure leaves them on the floor 1.5 s, still on the lists.
- **Songs** (Arnd, 2026-12-09): no slots. A song costs 4% of the Bard's mana to start and an upkeep every second while it is up (0.8% of the pool, Chant of Flame 1%); the Bard's mana regenerates up to 3.32%/s out of a fight and up to 1.1%/s in one, so the pool decides how many and long fights force a choice. A dry pool ends the newest song. At most 5 at once (`combat.json` `songs`). Using a song again turns it off for free (every toggle on the user is a switch, checked at load). Every 3 s a song pulses: buffs to allies within 30 m (`allies`/`party` effects; the Bard holds the song itself), harm only to a foe already in the fight within 30 m, so a song never pulls. War-Chanter: 25% cheaper upkeep (`song_upkeep_pct`). Rebalanced 0.183: Chant 1.2 → 2.0 spell power per pulse, Resonant Thrust 1.6 → 2.0 weapon; even fights 33 s → 20 s, XP/h at L30 64k (no rest) → 49k (mana rest), +3 levels still won.
- **Forms** keep gear and attributes; Wildshape forbids spells except its own three, Lich Form and Heartwood allow all.
- **Heroic Over-Power**: from Lv 50, average gear iLvl above the player's level gives 0.85 effective levels per iLvl, ramping to full at 60, capped at 6. **Fixed in 0.024**: the level delta subtracted over-power instead of adding it, so better gear made the player weaker. Now `(defender level + over-power) − (attacker level + over-power)`. Pinned: iLvl 66 beats iLvl 60 by at least 30 win-rate points.
- **Balance against the bestiary** (pinned): every family is a fair even fight (mean win rate 75% or more at L20 and L45). Dragonkin breath was lowered to 2.0 and the lich's bone ward to 0.06 to get there. Every named boss is soloable by 10 of 14 classes at 70% or more (Sovereigns 7). Lv 56+ bosses assume level 60 with Exquisite iLvl 66 gear.
- **Weak spots** (documented, not fixed): the Shaman at L50 against +3 standard humanoids wins 2%; Druids lose to the lich bosses and the Mycelial Leviathan; resist mismatches hurt on purpose (a Bard against the frost elemental 31%, an Enchanter against the outsider 34%); Torvald (9 classes) and Vaelryx (10) need peak gear.

## Players have the edge (0.025)

Arnd (2026-12-06): "The goal is not perfectly balanced fights everywhere, players should have the advantage 1:1 most of the time. Real play has complications (an add for example), so player power needs to have reserves." And: flat multipliers on all player power and all mob power, for difficulty settings and fine tuning.

- **The knobs**: `combat.json` power has `player` and `mob`, each with `hp`, `damage` (every point dealt: melee, spells, damage over time, procs) and `healing` (heals and shields). Pets take their owner's. Each difficulty (`story`, `normal`, `hard`) has its own `player` and `mob` on top. `Rules::power` is the only place they are read; `sheet::apply_power` puts health on the sheet, `Fight::deal` and `Fight::heal` apply damage and healing.
- **The setting**: `power.mob.damage` = **0.7**; everything else 1.0. Hard (mob damage ×1.25 on top) lands at 0.875 of the old numbers.
- **Adds in the simulator**: `combat-sim --add 10` brings a second Standard of the same family and level 10 s after the pull; the player turns to the next foe when its target dies. The simulated player never snares, roots or mezzes the add, so the numbers are pessimistic for Rangers, Wizards and Druids.
- **Pinned** (`pin_players_have_an_edge`, at Lv 20, 35 and 50): even fights every class wins 90%+ and the classes end with 60%+ health on average (now 85–88%); two levels up the classes win 85%+ on average (now 94–95%); with an even add the classes win 80%+ on average (now 84–90%) and none below 35%.
- **What is left weak**: at Lv 10, before pets and run buffs, an add still kills the Shaman (8%), Rogue (24%), Wizard (30%) and Druid (48%), and the Rogue wins only 28% two levels up. At Lv 50 the Wizard (70%), Druid (66%) and Shaman (75%) are the most at risk from an add.
- **Shaman**: Spirit of the Wolf (a utility, Lv 9) and kiting mobs 2+ levels above it (`behaviour.kite_from_delta`). At Lv 50 against +3 it now wins 100% on open ground (was 2%); in a 40 m room still 20%.
- **Druid**: Sun-Sear burns undead for +60%. Solo, 5 levels up: Baron Vane 0% → 100%, Abbot Veyn 0% → 72%, Seraphine 42% → 100% (before 0.025, all changes together). The Mycelial Leviathan: 90% in a room.
- **Masteries pin** now measures damage (−10% to +30% against a +1 mob) and reach (at most two levels), because a win rate at one fixed level swings too much where the curve is steep.

## Still open

Pass 2 (0.009) filled loot ([`LOOT.md`](./LOOT.md)), economy, death, AI rules, quests, co-op and saves ([`WORLD.md`](./WORLD.md)). Pass 3 (0.024) filled masteries, skills, mob families and named bosses. Still open for combat: fleeing, leashing and calls for help inside the simulator, and a player that handles an add (snare, root, mez). See [`GAPS.md`](./GAPS.md).
