# Progression: masteries, skills, racial perks, utilities, pets and item stats

Systems pass 3 (0.024). Fills PRG-07..10, STA-07, STA-09, STA-10, CLS-05..10 from [`GAPS.md`](./GAPS.md). **The numbers live in `data/`; this page explains them.** Data wins over this page and over the bible.

| File | Holds |
| --- | --- |
| `data/progression.json` | `masteries` (tiers, one active, swap rule), `skills` (the skill list; the values are per class). |
| `data/races.json` | Each race's attribute modifiers and its perks, with numbers in `values` or a full ability. |
| `data/classes/*.json` | Class powers and mastery paths. |
| `data/mobs.json` | `pet_rules` (power, commands, persistence, charmed pets) and each pet's `palettes`. |
| `data/items.json` | The item stat vocabulary (`stats`) and equip rules. |

## Masteries (PRG-07)

Choose one of three paths in the augment book (default **K**) from level 20 while idle. Switch for free while meditating. Each path has a tier at 20, 35 and 50. Hosts rebuild the sheet from the chosen path on each refit and share the choice with guests. Existing characters start with no path until they choose one. `pin_masteries_stay_modest` compares level 50 damage and reach with the base class.

Every level from 2 to 60 without a new ability gives an augment point, 39 to 41 by level 60 ([Augments](AUGMENTS.md)).

## Skills (PRG-08, reworked 0.063)

- Fixed by class (Arnd, 2026-12-07): every class file has `skills`, 0 to 1 per skill, and the value is a multiplier. There are no skill-ups and nothing to raise; `0` means the class cannot do it.
- Weapon skills (slashing, piercing, blunt, hand to hand, archery) multiply the whole weapon hit, auto-attacks and weapon abilities alike. The weapon's kind picks the skill (`progression.json` lists the kinds); bare hands are hand to hand. The class weapon is 1.0, other weapons the class may use 0.85, bare hands 0.5 (Monk 1.0). The tooltip of a weapon shows the skill when it is below 1.
- Spellcraft multiplies the spell-power part of every spell (1.0 for every class that casts, 0 for Warrior, Rogue and Monk).
- Utility skills: First Aid, Safe Fall, Pick Locks, Tracking, Sneak; each multiplies what it does (bandage healing, safe metres, lock level reachable, tracking radius, stealth rating).
- A race's `skill_bonus` (Human +0.02) is added to every skill the class has above 0, so it can pass 1. In the simulator that makes Humans 1–3% faster killers than the other peoples at Lv 30, about what the other peoples' attribute points give.
- Tradeskills keep their own model in `crafting.json` ([`CRAFTING.md`](./CRAFTING.md)); crafting is parked for the alpha.

## Racial perks (STA-10)

Every qualitative perk got a number: stealth seconds, search and detect radii, knockback and snare reduction, reach, swim and sprint, rest regen, vendor and salvage percentages. Perks that act are full abilities in the same `Effects` struct as class abilities (Rallying Breath, Ember Breath, Avalanche Slam...). Renames to avoid clashes with class abilities: Second Wind → **Rallying Breath** (Human), Shadowmeld → **Shade-Fade** (Umbral).

## Class utilities (CLS-07..10)

Learn actions at the hall or from scrolls. A quest that `teaches` an ability owns that lesson in its world. Take the trainer's quest and return with the evidence to learn it. The host checks both the class and the completed quest. Every Veridia calling has one such quest at 12.

Class Overview and the manual show every power in level order. Open Action Bars (default **N**) to use a learned power directly or drag it to a slot. Newly learned powers take free slots. Removing one leaves it in the list. Augments uses the learned class powers and the usual rules for which augments fit.

Costumes and processions replace each other through their shared status group. A parade has no fighting body or pet slot. Costumes change the drawn body and leave reach, ground collision and swimming unchanged. A fighting form takes visual priority.

The table lists the level 12 field lesson and the later core training levels. Find the individual perks, targets and equipment costs in the [class files](../data/classes). `utility_spells::castable` filters out utility designs with missing world support before they reach the player.

| Calling | Field lesson | Further core training after 30 |
| --- | --- | --- |
| Bard | Pied Piper | 31, 34, 38, 42, 46, 50, 54, 57, 60 |
| Cleric | Votive Lights | 33, 36, 39, 42, 45, 48, 52, 56, 60 |
| Druid | Scuttle | 31, 34, 38, 43, 48, 52, 56, 60 |
| Enchanter | Carnival Glass | 31, 34, 39, 44, 48, 52, 56, 60 |
| Magician | Pocket Elemental | 33, 36, 40, 44, 48, 52, 56, 60 |
| Monk | Still Water | 33, 36, 40, 44, 48, 52, 56, 60 |
| Necromancer | Funeral Procession | 32, 36, 39, 42, 46, 50, 54, 57, 60 |
| Paladin | Dawn Watch | 33, 36, 39, 42, 45, 48, 51, 54, 57, 60 |
| Ranger | First Tracks | 33, 36, 40, 44, 48, 52, 56, 60 |
| Rogue | Wharf Rat Disguise | 34, 38, 42, 46, 50, 54, 57, 60 |
| Shadowknight | Black Retinue | 32, 36, 40, 43, 46, 49, 52, 56, 60 |
| Shaman | Small Council | 32, 35, 38, 42, 47, 52, 56, 60 |
| Warrior | Regimental Mascot | 32, 36, 40, 44, 48, 51, 54, 57, 60 |
| Wizard | Bottled Stars | 31, 34, 38, 42, 46, 50, 54, 57, 60 |

With **Cloud Step** active, a level 25 Monk can press Jump again while airborne after a jump from dry ground outside combat. Walking off a cliff never grants an air jump. The spring keeps the fall risk.

Run-speed buffs share the run_speed stacking group: Druid and Shaman Spirit of the Wolf +45%, Bard Song of the Open Road +40%, Ranger +35%, Warrior Forced March +15%; the best one counts.

A mount whose `get` is `class:<id>` must be pointed at by that class's mount utility (validated). Diplomacy numbers are in [`SOCIETY.md`](./SOCIETY.md).

## Pets (CLS-05, CLS-06)

- A pet of **power 1.0** has the health of `curves.pet_hp` and the damage of `curves.pet_dps`. The health is a Standard mob's at level 5, 1.1 times that at 10, 1.5 times at 20, 2 times at 30 and 3.5 times at 60, because mob damage grows much faster than mob health. A level 60 Mirror-Thrall lasts 15 s against a Standard mob by itself (Arnd, 2026-12-29); the caster's own tools (slows, heals) add to that. 06's 100% / 80% / 70% are the pet's power.
- Commands: attack, back off, follow (default), guard here, hold, taunt toggle, sit.
- Persistence: no zone lines, so a pet follows its owner everywhere, including Way-Spires and galleons. It dies with its owner, is resummoned after its own death, is saved at logout and heals at the owner's resting rate.
- **Charmed pets**: kills made by a charmed pet count as the owner's, with full XP and loot. One charmed for good hits less hard than a summon (`permanent_damage`). A broken charm makes it an ordinary hostile mob again.
- Skeleton palettes follow the owner's level: Bone Servant goes through 7 steps from L3 to L52 (ivory, bleached, crypt, bog, charred, gilded, lich); Bone Vanguard is ivory at 16, crypt at 34, gilded at 52.

## Item stats and equip rules (STA-09, PRG-09, PRG-10)

- `ItemStat` is the one vocabulary for items, aspects and abilities: the six attributes, health, mana, armor, attack, spell and healing power, haste, crit, avoidance, block value, regen, six resists, armor penetration, lifesteal, threat, pet power, DoT power, undead bane, potion efficacy, **song potency** and **healing taken** (new in 0.024), poise, light radius, move speed, stealth and detection. Loading fails on any other name.
- The focus slot became **class focus** (`class_focus`): each class has its own focus item kind.
- Bard plate: **Lv 20** (06 §10 and the Blade-Dancer mastery disagreed; the data settles it).
- **Heroic Over-Power** (PRG-10) counts **gear only**: average iLvl above the player's level, 0.85 levels per iLvl, ramping in from Lv 50 to full at 60, capped at 6. Consumables and mastery capstones count as their real effects, not as levels. See [`COMBAT.md`](./COMBAT.md) for the sign fix.

## Levelling in the game (0.075)

- **Pace** (Arnd, 2026-12-07: "a lot faster than in EQ", about 25 hours from 1 to 60): `progression.json` `kills_per_level` is 2.8 + 1.47 L (0.35 of the first pass). Level 1 to 2 takes about 4 even-con kills, 10 to 11 about 18, the alpha slice 1 to 16 about 220 kills (2 to 3 hours with quests). Quest and discovery kill equivalents were scaled by the same 0.35, so they keep their 35% share.
- **Multiplier** (Arnd, 2026-12-24): the host picks one of five on the title screen, ×0.2, ×0.6, ×1, ×1.5 or ×2 (`XpRate` in `rules/src/progress.rs`). Every XP gain in that world is multiplied by it, for guests too. The standalone server has no title: `solvane-server --xp 1.5` (the same five, ×1 if left out), or the steps in its window (`start-server.bat`). The numbers above are ×1.
- **The seam**: `rules/src/progress.rs`. `Progress { level, xp, debt }` is what a save keeps; `Rules::kill_xp`, `kill_shares` (party split, con from the highest member), `quest_xp`, `discovery_xp`, `gain_xp` (debt takes half, carries into new levels, nothing past the cap), `die_xp` (debt, never a lost level), `forgive_debt`, `unlocked_at`. The simulator's `duel::kill_xp` uses the same formula.
- **On the host** (`game/src/host_xp.rs`): a mob's death pays every player within `session.json` xp.range when a player or pet had a hand in it; the first arrival at a named place pays discovery XP once (`Kit.discovered`); `Host::grant_xp` is the door for quests. A level-up rebuilds the sheet (health, pools, attributes and abilities of the new level) and, by `level_up.refill`, fills health and the pools that start full. A death from level 5 on (`death.json` xp_debt.from_level) adds Ashen debt. Events: `Xp`, `LevelUp { learned }`, `Debt`.
- **On screen**: the XP bar under the ability arc (ten notches; hover for the numbers and the debt; "Ashen debt" beside it while owed), the portrait's level, a "Level N / You learned ..." banner, log lines, and the level-up moment (`data/fx.json` moments: a column of light, a rune seal at the feet, sparks, a chime; reference in `calibration/level_up/`). New abilities join the bar at the end.
- **Test knob**: `SOLVANE_XP_RATE=70` multiplies every gain, to see level-ups at once. Not a game setting.
- **Open**: the gravestone walk-back and resurrections that take debt away (`death.json` recovery) wait for the gravestone (M4); quests in the world call `grant_xp`; mastery selection now lives in the augment book.
