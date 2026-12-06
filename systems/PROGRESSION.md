# Progression: masteries, skills, racial perks, utilities, pets and item stats

Systems pass 3 (0.024). Fills PRG-07..10, STA-07, STA-09, STA-10, CLS-05..10 from [`GAPS.md`](./GAPS.md). **The numbers live in `data/`; this page explains them.** Data wins over this page and over the bible.

| File | Holds |
| --- | --- |
| `data/progression.json` | `masteries` (tiers, one active, swap rule), `skills` (cap, skill-up chance, the skill list). |
| `data/races.json` | Each race's attribute modifiers and its perks, with numbers in `values` or a full ability. |
| `data/classes/*.json` | Kits (12 abilities), mastery paths, and the new `utilities` outside the kit. |
| `data/mobs.json` | `pet_rules` (power, commands, persistence, charmed pets) and each pet's `palettes`. |
| `data/items.json` | The item stat vocabulary (`stats`) and equip rules. |

## Masteries (PRG-07)

- Every class has three Mastery Paths (06 Part II). **One is active.** Its tiers unlock at **Lv 20, 35 and 50**; the Lv 50 tier is the capstone.
- The player has all three paths and swaps the active one **for free at a campfire**, never in combat.
- Masteries are real effects (passives and changed abilities), not abstract levels. The pin "masteries stay modest" holds every path at L50 against a +3 standard mob between −10 and +30 win-rate points of the bare kit.
- Weak spot found while watching that pin red: the **Shaman at L50 against +3 standard humanoids wins only 2%** with any path. It is a kit problem, not a mastery one, and is listed for the next balance pass.

## Skills (PRG-08)

- EverQuest-style but light: a skill's cap is **5 + 5·level** (305 at 60). A use raises it with chance **max(5%, 50% × (1 − skill/cap))**; Humans get +5%.
- Weapon and magic skills matter only below the cap: −0.1% hit or land chance per point short. They matter when a player picks up a new weapon type, not while levelling one. Catching up a fresh weapon at Lv 30 takes 30–90 minutes of fights (pinned).
- Utility skills: First Aid, Safe Fall, Pick Locks, Tracking, Sneak, Fishing, with the classes that have them. Tradeskills use their own model in `crafting.json` ([`CRAFTING.md`](./CRAFTING.md)).
- The simulator assumes every skill at its cap.

## Racial perks (STA-10)

Every qualitative perk got a number: stealth seconds, search and detect radii, knockback and snare reduction, reach, swim and sprint, rest regen, vendor and salvage percentages. Perks that act are full abilities in the same `Effects` struct as class abilities (Rallying Breath, Ember Breath, Avalanche Slam...). Renames to avoid clashes with class abilities: Second Wind → **Rallying Breath** (Human), Shadowmeld → **Shade-Fade** (Umbral).

## Class utilities (CLS-07..10)

Things a class does outside combat live in `utilities`, **not in the 12-ability kit**, so hotbars and the simulator stay about fighting. Since 0.025 every class has some (Arnd: "lets have some fun abilities like spirit of the wolf"). Kinds are travel, tracking, summon food, mount, diplomacy and **buff**: a buff carries a status whose mods act in fights (run speed) and whose tags act in the world. `world.json` utility_tags says what each world tag does (levitate, invisible, invisible to undead, hidden, camouflage, see invisible, water breathing, shrink, light, illusion, scout eye, sense traps, sense undead); a tag it does not define is a load error. The simulator puts a class's buffs up before every pull.

| Class | Utilities (name and level) |
| --- | --- |
| Bard | Song of the Open Road 5, Shadowstep Chorus 20, Song of Diplomatic Grace 25, Tidewalker's Hymn 28 |
| Cleric | Hallowed Veil 10, Gate 12 |
| Druid | Camouflage 6, Tracking 10, Levitate 14, Tidebreath 16 |
| Enchanter | Invisibility 4, See Invisible 8, Illusion 12, Enduring Breath 16, Levitate 20 |
| Magician | Phantom Lantern 3, Conjure Rations 5, Gate 10, Invisibility 18 |
| Monk | Moonstep 30 |
| Necromancer | Shroud of the Grave 6, Gate 8, Dead Man's Drift 40 |
| Paladin | Summon Dawn-Charger 20, Hallowed Veil 22 |
| Ranger | Camouflage 8, Spirit of the Wolf 28 |
| Rogue | Hide 1, Sense Traps 10 |
| Shadowknight | Sense the Dead 8, Shroud of the Grave 12, Summon Dread-Steed 20 |
| Shaman | Spirit of the Wolf 9, Enduring Breath 14, Shrink 20, Spirit Sight 24, Levitation 30 |
| Warrior | Forced March 20 |
| Wizard | Gate 8, See Invisible 10, Invisibility 14, Levitate 16, Translocate 20, Eye of the Spire 24 |

Run-speed buffs share the run_speed stacking group: Druid and Shaman Spirit of the Wolf +45%, Bard Song of the Open Road +40%, Ranger +35%, Warrior Forced March +15%; the best one counts.

A mount whose `get` is `class:<id>` must be pointed at by that class's mount utility (validated). Diplomacy numbers are in [`SOCIETY.md`](./SOCIETY.md).

## Pets (CLS-05, CLS-06)

- A pet of **power 1.0** has the health of a Standard mob of its owner's level and the damage of `curves.pet_dps`. 06's 100% / 80% / 70% are the pet's power.
- Commands: attack, back off, follow (default), guard here, hold, taunt toggle, sit.
- Persistence: no zone lines, so a pet follows its owner everywhere, including Way-Spires and galleons. It dies with its owner, is resummoned after its own death, is saved at logout and heals at the owner's resting rate.
- **Charmed pets**: kills made by a charmed pet count as the owner's, with full XP and loot. A broken charm makes it an ordinary hostile mob again.
- Skeleton palettes follow the owner's level: Bone Servant goes through 7 steps from L3 to L52 (ivory, bleached, crypt, bog, charred, gilded, lich); Bone Vanguard is ivory at 16, crypt at 34, gilded at 52.

## Item stats and equip rules (STA-09, PRG-09, PRG-10)

- `ItemStat` is the one vocabulary for items, aspects and abilities: the six attributes, health, mana, armor, attack, spell and healing power, haste, crit, avoidance, block value, regen, six resists, armor penetration, lifesteal, threat, pet power, DoT power, undead bane, potion efficacy, **song potency** and **healing taken** (new in 0.024), poise, light radius, move speed, stealth and detection. Loading fails on any other name.
- The focus slot became **class focus** (`class_focus`): each class has its own focus item kind.
- Bard plate: **Lv 20** (06 §10 and the Blade-Dancer mastery disagreed; the data settles it).
- **Heroic Over-Power** (PRG-10) counts **gear only**: average iLvl above the player's level, 0.85 levels per iLvl, ramping in from Lv 50 to full at 60, capped at 6. Consumables and mastery capstones count as their real effects, not as levels. See [`COMBAT.md`](./COMBAT.md) for the sign fix.
