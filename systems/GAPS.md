# Game system definition gaps (review of World Bible v1.2)

Reviewed 2026-12-05 against `world_bible/` v1.2 (repo VERSION 0.005; the chapters' system text is unchanged since 0.001). This list **names gaps; it does not fill them**.

**Status (0.024, systems pass 3):** pass 1 (0.007) filled the combat core: 31 entries are marked **Filled 0.007** and 8 **Partly filled 0.007** in their Type column ([`COMBAT.md`](./COMBAT.md)). Pass 2 filled loot, economy, death, AI rules, quests, co-op and saves: 52 entries **Filled 0.009**, 2 **Partly filled 0.009** ([`LOOT.md`](./LOOT.md), [`WORLD.md`](./WORLD.md)). The numbers are in `data/`. Pass 3 (0.024) filled the rest: combat leftovers (CC, stacking, AoE, positions, poise, feign death), masteries, skills, racial perks, character creation and deities, factions, crafting and gathering, the world clock and travel, the bestiary and bosses, relic questlines, endgame, UI and the name conflicts: 63 entries **Filled 0.024** ([`BESTIARY.md`](./BESTIARY.md), [`SOCIETY.md`](./SOCIETY.md), [`CRAFTING.md`](./CRAFTING.md), [`PROGRESSION.md`](./PROGRESSION.md), [`ENDGAME_UI.md`](./ENDGAME_UI.md), [`WORLD.md`](./WORLD.md), [`COMBAT.md`](./COMBAT.md)). With 0.024 all 147 entries are filled (the partly filled ones of passes 1 and 2 are finished there; NAM-01 was filled in 0.022). Each entry says what was undefined, vague or contradictory, and where. Filling a gap is a design decision: the calls that change the bible's intent are listed in the 0.024 report for Arnd to check.

Scope: every rule a program would need to run the game (combat, stats, progression, classes and abilities, loot, economy, crafting, death, AI, quests, factions, travel, world simulation, co-op, save, UI). Visual and art coverage is out of scope (another review covers it).

## How to read this

**Type**
- **Missing**: the bible never defines it, but other rules depend on it.
- **Vague**: named or described, but with no numbers or rules a program could use ("moderate", "slightly", "heavy").
- **Conflict**: two places say different things.

**Priority**
- **P0**: blocks the first combat prototype (one character fights one mob, with real numbers).
- **P1**: blocks a playable loop (level up, loot, die, recover, save, play with a friend).
- **P2**: blocks content production at scale (bestiary, zones, quests, crafting, endgame).
- **P3**: consistency and naming cleanup; cheap to fix, but data files need one name per thing.

**Data file**: the table the agreed "systems as data" approach would need to hold the answer (names are suggestions only).

Chapter references use the bible's numbering: `06 §1.3` is Chapter 06, section 1.3.

## Summary

The bible is strong on identity and flavour, and parts of Chapter 06 are real math (level-delta curves, mitigation and resist formulas, the item power budget, the loot schema). Around those islands, most of what a game loop needs has no numbers yet:

1. **No base numbers to scale from.** Every formula is relative: "per point above baseline", "% weapon damage", "HP scalar vs. Standard", "XP award 110%". The baselines themselves (starting attributes, HP and mana per level, mob stats per level, XP per level and per kill, how Attack Power and Spell Power turn into damage and healing) are never given.
2. **Several systems exist only as words.** Inventory, currency and prices, quests, respawn, saving, skills (weapon, magic and tradeskill skill-ups), the targeting model and the control scheme have no definition at all.
3. **Co-op is a transport decision, not a ruleset.** Who owns the character, whose world progresses, how XP and loot split, what happens when the host leaves: undefined.
4. **The same thing is defined two or three ways** in about 30 places. The worst: the Frozen Crown factions (three different versions), Outer Veil access (three different mechanisms), Shaman Slow (three different caps), the con-color table vs. the formulas that should produce it, and the claim that every class has an interrupt by level 10 (six classes do not).
5. **Abilities and items reference stats the schema does not have** (poise, song potency, potion efficacy, item weight, a ranged slot), so the loot schema cannot hold the items the bible shows.

147 entries: 30 P0, 64 P1, 40 P2, 13 P3. About 30 of them are conflicts between chapters.

---

## 1. Combat math (P0 core)

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| CMB-01 | How weapon damage is computed: base damage per weapon at a given iLvl, min/max spread, how Attack Power adds to it, and what "145% weapon damage" multiplies (one swing, DPS × delay, or average hit). The loot formula gives DPS on items but no rule produces it (`dpsBudgetRatio` is never valued). | Missing → **Filled 0.007** | 06 §1.3, §3.2, §3.9 | P0 | `combat_formulas`, `weapon_bases` |
| CMB-02 | How spell damage and healing are computed: no ability has a base number. "Heavy radiant damage", "moderate HP", "workhorse heal" have no coefficient, and Spell Power / Healing Power have no conversion to output. | Missing → **Filled 0.007** | 06 Part II (all kits) | P0 | `abilities`, `combat_formulas` |
| CMB-03 | Player avoidance: base dodge, parry and block chances; whether all three exist for all classes; order of the attack roll (miss, dodge, parry, block, crit, hit). Only per-point AGI and shield block 10–26% are given. | Missing → **Filled 0.007** | 06 §1.3, §3.2 | P0 | `combat_formulas` |
| CMB-04 | Mob hit chance against players. The con table gives "player vs. mob" hit chance only; nothing for mob vs. player, or for spells vs. melee. | Missing → **Filled 0.007** | 06 §1.2 | P0 | `combat_formulas` |
| CMB-05 | The con-color table and the "engineer formulas" give different numbers for the same deltas (e.g. Orange: table player damage 0.70–0.78×, formula 0.66–0.745×; Grey: table incoming 0.35×, formula 0.50× and its 0.35 floor is unreachable because A is clamped to ±8). Which one is the source of truth? | Conflict → **Filled 0.007** | 06 §1.2 | P0 | `level_delta` |
| CMB-06 | Stacking of the damage scalars: Rank DPS scalar (§1.1), con-color mob damage scalar (§1.2 table), InDmgMult (§1.2 formula), armor and resist mitigation. Are they all multiplied, and in what order? | Vague → **Filled 0.007** | 06 §1.1–1.3 | P0 | `combat_formulas` |
| CMB-07 | Damage types vs. resist channels. Abilities deal radiant/holy, nature, lightning, gale, frost, astral, spirit, psychic/mental and "physical/crush" damage; there are only six resist channels and the schema's `DamageChannel` has nine values with none of those. No mapping. | Missing → **Filled 0.007** | 06 §1.3, §3.9, kits | P0 | `damage_types` |
| CMB-08 | Physical damage types (slash/pierce/blunt) and mob weaknesses: "+20% crush vs. skeletons", "vulnerable to Axes" (Treants) are stated per family, but there is no rule for type modifiers in general. | Vague → **Filled 0.007** | 04 §4.2, §4.4; 06 §3.2 | P1 | `damage_types`, `bestiary` |
| CMB-09 | Global cooldown: referenced ("reduces global/spell cast times") but never valued. | Missing → **Filled 0.007**; removed 0.183 (no global cooldown, Arnd 2026-12-10) | 06 §1.3 | P0 | `combat_formulas` |
| CMB-10 | Casting rules: does damage push back or interrupt casts (Rune of the Spire "prevents cast pushback")? Can players move while casting (some abilities are marked "moveable", implying the rest are not)? Line of sight? | Missing → **Filled 0.007** | 06 kits | P0 | `combat_formulas` |
| CMB-11 | Crowd control rules: break chance for Root on hit, early-break chance for Charm, Mez level limits (Charm has `≤ PlayerLv + 1`, Mez has none), diminishing returns on repeated CC, and which ranks are immune to what ("non-boss" appears for Charm only). | Missing → **Filled 0.024** | 04 §4.7; 06 kits | P0 | `cc_rules` |
| CMB-12 | Mez duration: 24–45 s (04 §4.7) vs. Enchanter Mez 30 s and Bard Lullaby 12 s (06). Is 24–45 a range across ranks, levels or WIL? | Conflict → **Filled 0.007** | 04 §4.7; 06 §13, §10 | P1 | `abilities` |
| CMB-13 | Resist checks for non-damage spells: which resist channel protects against Mez, Charm, Fear, Silence and Slow? "Mental Resist" (WIS) and "Spell Resistance" (gilded skeletons) are named but are not among the six channels. "Unresistable-base" is used on many debuffs without a definition. | Missing → **Filled 0.007** | 06 §1.2–1.3; 04 §4.2 | P0 | `damage_types`, `cc_rules` |
| CMB-14 | Threat: base threat per point of damage, threat from buffs and debuffs, proximity aggro, the margin at which aggro flips, threat decay, and what taunt does exactly. Only "tank 2.5×" and "heal 0.45× per HP" are given. | Vague → **Filled 0.007** | 04 §4.7; 06 §1.3 | P0 | `threat` |
| CMB-15 | Buff and debuff stacking. Haste from Shaman (+25%), Enchanter (+35–45%), Bard (+22%), Ranger (+22%), Monk Weight Discipline and Burnout all exist under one +85% cap: which stack and which overwrite? Same for the resist debuffs (Malo −45, Tashania −50, Malaise −40) and HP buffs (Aegolism vs. Oath-Keeper's Aegis). | Missing → **Filled 0.024** | 06 §1.3, kits | P0 | `buff_categories` |
| CMB-16 | Area-of-effect rules: default target caps (abilities name 3 or 4 foes ad hoc), whether AoE hits mezzed targets (Rain of Molten Stone says it does not, implying others do), friendly fire. | Vague → **Filled 0.024** | 06 kits | P1 | `combat_formulas` |
| CMB-17 | Positional rules: what counts as "behind", "front" and "flank" (angles), used by Backstab, dragon breath and tail, Petrifying Gaze "facing check". | Missing → **Filled 0.024** | 04 §4.5; 06 §8 | P1 | `combat_formulas` |
| CMB-18 | Targeting model: tab-target with auto-attack (implied by "auto-attack", "swing timer", Target-of-Target), or action combat? Never stated, though every kit depends on it. | Missing → **Filled 0.007** | 04 §4.7; 06 | P0 | design decision |
| CMB-19 | Knockback, stagger, stun and poise: "poise", "stagger poise", "knockback immunity", "daze" are used everywhere with no model (what poise is, how much a knockback moves, whether knockback can push off ledges, fall damage). | Missing → **Filled 0.024** | 04 §4.4–4.5; 06 §1.3 | P1 | `combat_formulas` |
| CMB-20 | Magic/Silver threshold: "immune to non-magical weapons" (04) vs. Silvered sub-rolls "+10% vs. Hollowed Dead" (06). Do non-magic hits do zero or reduced damage? Do spells, pets and Monk unarmed attacks count as magic (Monks wield no weapon)? "Planar Pierce" (Tier VI) is never defined. | Vague → **Filled 0.007** | 04 §4.2, §4.7; 06 §3.2 | P1 | `combat_formulas` |
| CMB-21 | Feign Death: what a failed attempt does, whether mobs remember and return, interaction with pets and party members. | Vague → **Filled 0.024** | 06 §3, §9, §14 | P1 | `abilities` |
| CMB-22 | Encounter rank per creature: the rank tiers (Minion → Apex Sovereign) exist, but no creature or camp in the bestiary or dungeon lists says which rank it is. | Missing → **Filled 0.024** | 04; 03 §3; 06 §1.1 | P2 | `bestiary` |
| CMB-23 | Party-size scaling: encounters have a fixed "at-level group target", which implies no scaling with party size, but it is never stated, and the effect of 4 players on Standard mobs (and on XP and loot) is open. | Vague → **Filled 0.007** | 06 §1.1 | P1 | design decision |

## 2. Stats, attributes and resources

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| STA-01 | "Per point above baseline": the baseline for each attribute is never given. | Missing → **Filled 0.007** | 06 §1.3 | P0 | `attributes` |
| STA-02 | Starting attributes per race and class, growth per level, caps, and whether the player assigns any points at creation or level-up. No race has numeric attribute modifiers. | Missing → **Filled 0.007** Reworked 0.063: three attributes (STR, DEX, RES), pooled per class profile. | 02 §1; 06 §1.3 | P0 | `races`, `classes`, `attributes` |
| STA-03 | Base HP and mana per level per class (STA/INT/WIS add on top of something that is not defined). | Missing → **Filled 0.007** | 06 §1.3 | P0 | `classes` |
| STA-04 | Regeneration: base HP and mana regen in and out of combat, whether sitting/meditating exists, what "out of combat" means. Only Endurance (8/s in combat) is valued. | Missing → **Filled 0.007** | 04 §4.7; 06 §1.3 | P0 | `resources` |
| STA-05 | Secondary resources: generation and decay for Zeal (Paladin), Dread (Shadowknight), Focus (Ranger and Monk share the name but differ), Ley-Charge, Edge, Battle Momentum, Cadence. Pool sizes and out-of-combat decay are mostly missing. | Vague → **Filled 0.007** | 06 §1.3, kits | P0 | `resources` |
| STA-06 | Resource names: 04 says "Mana and Stamina", 06 says "Endurance"; 02 Human "Second Wind restores endurance/mana" but the Human is any class. | Conflict → **Filled 0.007** | 04 §4.7, §4.8; 06 §1.3; 02 §1 | P3 | `resources` |
| STA-07 | WIL effects lack numbers except regen: Charm/Mez duration and "stickiness", threat control, diplomacy, vendor pricing, Fear/Silence resistance. | Vague → **Filled 0.024** 0.063: WIL is gone; CC duration is DEX, CC resistance and magic avoidance RES, diplomacy flat. | 06 §1.3 | P1 | `attributes` |
| STA-08 | Shaman buff raises "Dexterity" (02), but there is no DEX; 06 has six attributes and replaced CHA with WIL. | Conflict → **Filled 0.007** | 02 §3 Shaman; 06 §1.3 | P3 | `attributes` |
| STA-09 | Stat vocabulary: items and abilities use stats the schema's `StatKey` lacks (poise, block value, parry, armor penetration, endurance and focus, lifesteal, threat, pet power, spell haste, song potency, potion efficacy, trap/stealth detection, healing received, cast time). | Missing → **Filled 0.024** | 06 §3.4, §3.6, §3.9 | P0 | `stats` |
| STA-10 | Racial perks are mostly qualitative ("slightly faster", "modest AC bonus", "short radius", "slightly longer reach"). Only a few have numbers. | Vague → **Filled 0.024** | 02 §1 | P1 | `races` |

## 3. Progression (XP, levels, abilities, masteries)

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| PRG-01 | XP curve: XP needed per level 1–60, and target play time to the cap. | Missing → **Filled 0.007** | — | P0 | `xp_curve` |
| PRG-02 | XP per kill: base XP by mob level and rank; the con table's percentages (White 110%, Dark Blue 100%) have no base. Quest and exploration XP. | Missing → **Filled 0.007** | 06 §1.2 | P0 | `xp_curve` |
| PRG-03 | Group XP: how XP splits in a party of 2–4, and with level differences between members. | Missing → **Filled 0.009** | — | P1 | `xp_curve` |
| PRG-04 | What a level-up gives: HP, mana, attributes, ability ranks. | Missing → **Filled 0.007** | 06 Part II | P0 | `classes` |
| PRG-05 | "Rank Scaling": abilities "upgrade cleanly" from their unlock level to 60, but how (ranks at fixed levels, continuous scaling, trained ranks) and by how much is never said. | Missing → **Filled 0.007** | 06 Part II intro | P0 | `abilities` |
| PRG-06 | How abilities are acquired. Kits unlock "progressively" by level; 02 has guild trainers that can refuse instruction; 04 has Spell Research making "level 30–60 grimoires unavailable from standard vendors", which implies spells are bought. Automatic, trained, bought or researched? | Conflict → **Filled 0.009** | 06 Part II; 02 §5; 04 §4.11 | P1 | `abilities` |
| PRG-07 | Specialization / Mastery Paths: unlock level, how many at once, whether they are points or a single choice, respec rules and cost. 06 §1.4 says loadouts swap at campfires; 06 §1.1 mentions "capstones" that appear nowhere else. | Missing → **Filled 0.024** | 06 §1.1, §1.4, kits | P1 | `masteries` |
| PRG-08 | Skills: Human "+5% skill-up rate across all weapon, magic and tradeskill disciplines" implies a skill-up system (weapon skills, magic schools, First Aid, Fishing, Pick Locks, Safe Fall, Tracking) that is not defined anywhere. | Missing → **Filled 0.024** Reworked 0.063: skills are fixed class multipliers (0–1), no skill-ups. | 02 §1 Human; 04 §4.11; 06 §1.4 | P1 | `skills` |
| PRG-09 | Equip rules: required level from iLvl (sample: iLvl 29 → level 28), items above iLvl 60 when the cap is 60, class/armor-weight proficiency (can a Warrior wear cloth; can anyone wear plate?). Bard plate at Lv 25 (06 §10 header) vs. Lv 15 (Blade-Dancer mastery). | Missing / Conflict → **Filled 0.024** | 06 §3.9, §10 | P1 | `items`, `classes` |
| PRG-10 | Heroic Over-Power: the formula activates "progressively once PlayerLevel ≥ 50" without saying how; 06 §1.1 adds "Mastery Path capstones and Alchemy/Food" to it, the formula only gear and consumables. | Vague / Conflict → **Filled 0.024** | 06 §1.1–1.2 | P2 | `level_delta` |
| PRG-11 | Character creation: deity choice (which deities per class, what a deity does mechanically), the "oath-breaking severs Grace until penance" rule, appearance limits. | Missing → **Filled 0.024** | 01 §1.1; 02 §1–2 | P1 | `deities`, `races` |

## 4. Classes and abilities (kit-level)

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| CLS-01 | "Every one of the 14 classes has at least one interrupt, stun, silence or knockback by Level 10." By the kit tables, six do not: Shadowknight (first at 22), Druid (18), Shaman (44), Ranger (16), Bard (12) and Wizard (14). Magician only qualifies through its Air pet. | Conflict → **Filled 0.007** | 06 §1.4 vs. kits | P1 | `abilities` |
| CLS-02 | Shaman Slow cap: "up to 45%" (04), "35% → 55%" and "slashes tank damage by 40–55%" (06), "65–75%" (02). | Conflict → **Filled 0.007** | 04 §4.7; 06 §6; 02 §3 | P1 | `abilities` |
| CLS-03 | Solo-loop text names abilities that are not in the kit tables: Cleric *Banish Undead*, Paladin *Blinding Flash* (kit: Flash of Dawn), Warrior *Throwing Axe* and *Blood-Tempered Second Wind*, Druid *Animal Charm* (kit: Befriend Wildkin), Shaman *Turgur's Slow* (kit: Turgur's Lethargy), Rogue *Gouge / Blind-Dust* and *Crimson Tonic* (kit: Crimson Flask), Bard *Aria of Regeneration* (kit: Hymn of Restoration). | Conflict → **Filled 0.007** | 06 kits | P3 | `abilities` |
| CLS-04 | Chapter 02 gives classes abilities their Chapter 06 kits lack: Wizard *Translocate* and binding others, Druid *Tracking*, Magician food/water and weight-reducing bags, Paladin and Shadowknight summoned steeds, Bard *Song of Diplomatic Grace*, Rogue *Make Poison*, Enchanter *Jewelcraft Enchantment*; 04 gives Paladin *Turn Undead*. Kits have 12 slots: in or out? | Conflict → **Filled 0.024** | 02 §3; 04 §4.7; 06 kits | P1 | `abilities` |
| CLS-05 | Pets: what "100% / 80% / 70% pet power" is relative to, pet stats per level, pet commands (only "Pet Guard / Hold Threat" toggles are named), persistence through zoning, death and logout, and whether charmed pets give XP and loot. | Missing → **Filled 0.024** | 06 §1.3, §5–14 | P1 | `pets` |
| CLS-06 | Summoned-skeleton palette progression has no level thresholds, and the two orders differ (Shadowknight ivory→crypt→gilded; Necromancer through all seven). | Vague → **Filled 0.024** | 06 §3, §14; 02 §3 | P2 | `pets` |
| CLS-07 | Bard song model: how 3 "simultaneous" songs pulse under Auto-Twist (all at once every 3 s, or one each in turn), song range and stacking with other classes' buffs; 4 songs via mastery and "4–5" via relic. | Vague → **Filled 0.024** | 06 §10, §3.7 | P1 | `abilities` |
| CLS-08 | Class focus slot for the classes the list does not cover (Warrior, Paladin, Shadowknight, Cleric, Monk). | Missing → **Filled 0.009** | 06 §3.2 | P2 | `items` |
| CLS-09 | Wildshape and Lich Form: what stats and abilities are available inside forms, and whether gear stats apply. | Vague → **Filled 0.024** | 06 §5, §14 | P2 | `abilities` |
| CLS-10 | Bind and recall magic: 04 says pure casters bind in the wild and melee at towns; 01 says clerics, wizards and wardens bind people at temples, shrines and Way-Spires. Who can bind whom, where, and how many bind points? | Conflict → **Filled 0.024** | 01 §1.3; 04 §4.9; 02 §3 | P1 | `travel` |

## 5. Loot (Loom-Forged engine)

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| LOT-01 | Drop rate: how often a kill drops anything, how many items, and the "mobRank table" for rarity odds. "Dungeon depth" and "party luck" modify it but are undefined. | Missing → **Filled 0.009** | 06 §3.9 | P0 | `loot_tables` |
| LOT-02 | `rarityILvlOffset` per rarity is used in the iLvl formula but never valued. | Missing → **Filled 0.009** | 06 §3.9 | P1 | `loot_tables` |
| LOT-03 | Budget → stats: `perBudgetUnit` (how many budget points one STR, one resist or 1% crit costs) is the core of item generation and has no values. Slot weights exist for armor only; weapons, jewelry, light source, class focus and tack have none (only "ring = 0.09" as an example). | Missing → **Filled 0.009** | 06 §3.3, §3.9 | P0 | `affixes`, `slots` |
| LOT-04 | Armor value per iLvl and armor weight, and weapon DPS per iLvl and delay. Example items show values (148 AC, 36.4 DPS) with no rule behind them. | Missing → **Filled 0.009** | 06 §3.2, §3.6 | P0 | `item_bases` |
| LOT-05 | Affix and aspect tables are examples, not full lists: no complete affix list with min iLvl, weights and stat payloads; aspects' `procChance` mostly missing. | Vague → **Filled 0.009** | 06 §3.4 | P1 | `affixes`, `aspects` |
| LOT-06 | Seeded archetypes vs. rarity: Mythic has "2 Prefix + 2 Suffix + 1 Signature", but seeded archetypes (named boss drops and the 14 relics, mostly Mythic) have "2 secondary affix slots". | Conflict → **Filled 0.009** | 06 §3.3, §3.7 | P1 | `seeded_archetypes` |
| LOT-07 | Seeded drop odds: "guaranteed 1-of-pool on Named Boss / Apex Sovereign first/farm kills" — is it every kill? Do repeat kills always give a seeded item? | Vague → **Filled 0.009** | 06 §3.9 | P1 | `loot_tables` |
| LOT-08 | Sample item 4 (*Stalwart Bel-Khaz Deep-Iron Helm of the Hearth*) is Rare in §3.6 and Exquisite in the §3.9 JSON, with different affix counts. The JSON's `emissiveCapHdr: 0.95` is not one of the four allowed values its own comment lists. | Conflict → **Filled 0.009** | 06 §3.6, §3.9 | P3 | — |
| LOT-09 | Paperdoll: "19 slots" but the listed slots add to 18 (shield shares the off-hand). The schema has a `ranged` slot the paperdoll lacks, so a Ranger cannot hold a bow and two blades, and Warrior/Rogue thrown weapons have nowhere to go. One `ring` value for two ring slots. Hand torch is both an off-hand and a light source. | Conflict → **Filled 0.009** | 06 §3.2, §3.9 | P1 | `slots` |
| LOT-10 | Item weight exists (Monk "< 25 stone", sample item "6.5 stone", STR carry weight) but there is no weight field in the schema. | Missing → **Filled 0.009** | 06 §1.3, §3.6, §3.9 | P1 | `items` |
| LOT-11 | Durability and repair: Tier I gear is "repairable", implying durability; not defined anywhere. | Vague → **Filled 0.009** | 06 §3.2 | P2 | `items` |
| LOT-12 | Loot in co-op: personal loot, round-robin, need/greed, or host decides. "Party members trade and share drops directly" (04) does not say how drops are assigned. | Missing → **Filled 0.009** | 04 §4.11 | P1 | `coop_rules` |
| LOT-13 | Loot from chests, quests and vendors: whether vendors sell procedural items (04 §4.11 says Valenport sells "biome-biased Loom-Forged procedural gear") and how vendor stock rolls. | Vague → **Filled 0.009** | 04 §4.11; 06 §3.3 | P2 | `vendors` |
| LOT-14 | Example names break the naming grammar (Exquisite items without an epithet), so the grammar's real rules are unclear. | Conflict → **Filled 0.009** | 06 §3.6 | P3 | `naming` |

## 6. Economy, inventory and vendors

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| ECO-01 | Currency: denominations, what drops it, how it is carried. "Unbanked loose coin stays on your corpse" assumes a currency and a bank. | Missing → **Filled 0.009** | 04 §4.10 | P1 | `currency` |
| ECO-02 | Prices: item values, buy/sell ratio, the money sinks named in the bible (temple tithe, Spire-Stones, Harbor Skiff, reforging, Way-Spire Keepers), and expected income per level. | Missing → **Filled 0.009** | 04 §4.9–4.11 | P1 | `prices` |
| ECO-03 | Regional and seasonal restock: "restock by region and season" has no period, stock size or rule. Faction price modifiers (±5–15%) and Human "+5% vendor pricing" stack how? | Vague → **Filled 0.009** | 04 §4.11; 02 §5 | P2 | `vendors` |
| ECO-04 | Inventory: bag count and slots, stack sizes, encumbrance from carry weight in "stone". | Missing → **Filled 0.009** 0.063: carry weight removed. | 06 §1.3 | P1 | `inventory` |
| ECO-05 | Bank: where, how much space, shared between characters or not; "inner-sanctum banking" unlocks at Warmly. | Missing → **Filled 0.009** | 02 §5 | P2 | `inventory` |

## 7. Crafting, gathering and consumables

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| CRF-01 | Tradeskill mechanics: skill levels and caps, skill-up rules, success/failure, recipes, stations, how many tradeskills one character can learn. The tradeskill table is flavour only. | Missing → **Filled 0.024** | 04 §4.11 | P2 | `tradeskills`, `recipes` |
| CRF-02 | The tradeskill list is incomplete: Cooking (meal buffs are referenced in 04 §4.7 and 06 §1.4), Jewelcrafting (06 §3.8 "Jewelers", 02 Stoneborn "jewelcraft recipes", Enchanter "Jewelcraft Enchantment") and Poison-making (02 Rogue) are used but are not tradeskills. | Conflict → **Filled 0.024** | 04 §4.11; 06 §3.8; 02 §3 | P2 | `tradeskills` |
| CRF-03 | Exclusivity: Alchemy is "exclusive" to Shamans (02) but a tradeskill for all and the Order of the Silver Beak's specialty (04); Goblin Tinkering is exclusive in basics (02) and "learnable by all races via sponsorship" (04). | Conflict → **Filled 0.024** | 02 §1, §3; 04 §4.11 | P2 | `tradeskills` |
| CRF-04 | Gathering: node types, where and how often nodes appear and respawn, yields. Star-Ash nodes "spawn dynamically after Ashfall" without numbers. | Missing → **Filled 0.024** | 01 §1.2; 04 §4.11 | P2 | `gathering` |
| CRF-05 | Salvage and reforging: yields per rarity, cost of a reforge, what "locks to that slot" means for later charges (one slot forever, or per charge?), whether Mythic signature aspects can be extracted. | Vague → **Filled 0.024** | 06 §3.8, §3.9 | P2 | `salvage` |
| CRF-06 | Consumables: which exist, their numbers, and their cooldown groups. Potions (shared 90 s) and Resist Phials (+45) have numbers; food buffs, light fuel (lamp oil, coal charges), ammunition use, spell reagents (Coffin-Shard, Star-Ash for scribing) do not. Do hunger and thirst exist (Magician summons food and water)? | Vague → **Filled 0.009** | 04 §4.7–4.9; 06 §1.4; 02 §3 | P1 | `consumables` |
| CRF-07 | Campfires: duration 30–60 s (04) vs. 30–45 s (06); where they can be pitched (indoors, dungeons), whether they cost anything, cooldown. | Conflict / Missing → **Filled 0.009** | 04 §4.7; 06 §1.4 | P1 | `consumables` |

## 8. Death and recovery

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| DTH-01 | Ashen XP Debt: how much is incurred per death, how fast kills absorb it, whether it stacks across deaths. | Missing → **Filled 0.009** | 04 §4.10 | P1 | `death` |
| DTH-02 | Echo Penalty: lasts until recovery with no time limit? Multiple deaths: several gravestones, or one replacing the last? Does the penalty stack? | Missing → **Filled 0.009** | 04 §4.10 | P1 | `death` |
| DTH-03 | Resurrection timing: you "awaken immediately at your Bind Point", yet a Resurrection "restores you directly at your dungeon corpse". Can you wait for a rez instead of releasing? Is there a window? 01 says resonance lasts "hours"; 04 has no corpse decay. | Conflict → **Filled 0.009** | 01 §1.3; 04 §4.10 | P1 | `death` |
| DTH-04 | Summon Remains: "at a dungeon entrance" (04) vs. "from anywhere in the zone straight to the Necromancer's feet" (06). Coffin-Shard (04, 06) vs. coffin-stones (02). | Conflict → **Filled 0.009** | 04 §4.10; 06 §14; 02 §3 | P3 | `abilities` |
| DTH-05 | Corpse dragging (Rogue) has no purpose under a gravestone that never moves; what does dragging do? | Vague → **Filled 0.009** | 04 §4.7; 02 §3; 06 §8 | P2 | `death` |
| DTH-06 | Grave-Keeper tithe cost; "automatically after a long rest at an inn" (what is a long rest, what does it cost). | Vague → **Filled 0.009** | 04 §4.10 | P1 | `death`, `prices` |
| DTH-07 | Death in co-op: what happens to a party when the host dies or the whole party wipes; respawn location of guests. | Missing → **Filled 0.009** | 04 §4.10 | P1 | `coop_rules` |

## 9. AI, encounters and spawning

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| AI-01 | Aggro radius: base radius, how it changes with con color, light ("active firelight expands enemy night-detection"), and race/mount perks (Shadow-Panther "reduced nocturnal aggro radius", Sylvan Forest-Meld). | Missing → **Filled 0.009** | 04 §4.1C, §4.8; 02 §1 | P0 | `ai_rules` |
| AI-02 | Social aggro: "packs link within 9 m" (06) is the only number. Assist by faction or family, call for help, linked camps. | Vague → **Filled 0.009** | 04 §4.7; 06 §1.4 | P1 | `ai_rules` |
| AI-03 | Leashing and reset: outside "Zone Sanctuary Thresholds" (6 s ward-leash), how far mobs chase, whether they reset HP, where the thresholds are. | Vague → **Filled 0.009** | 04 §4.7 | P1 | `ai_rules` |
| AI-04 | Fleeing: Gnoll runners flee at 20% and fetch 4–6 allies; is fleeing a general rule (which families, at what HP), and how far do they run? | Vague → **Filled 0.009** | 04 §4.4 | P1 | `ai_rules` |
| AI-05 | Stealth and detection: stealth rating vs. detection, effect of light, darkness, movement, race and class; "unlit enemies vanish past 8 m" is visual or a gameplay rule? Light radius (6–22 m) vs. detection. | Missing → **Filled 0.009** | 04 §4.8; 06 §8; 02 §1 | P1 | `ai_rules` |
| AI-06 | Respawn: mob respawn timers, placeholders and rare spawns (classic EQ camps), named spawn odds ("rare bosses spawn exclusively under the stars"), and boss respawn after a kill. Without this, "camps" and "farming a wing" are undefined. | Missing → **Filled 0.009** | 03 §3; 04 §4.8; 06 §3.1 | P1 | `spawns` |
| AI-07 | Day/night spawn swap: which spawns change at dusk and dawn, and what happens to mobs alive at the switch. | Vague → **Filled 0.009** | 04 §4.8 | P2 | `spawns` |
| AI-08 | Mob abilities: families have named mechanics (Pounce, Death Roll, Petrifying Gaze, Ritual Escalation) with no numbers, cooldowns, or AI priority. Telegraph cast times 1.5–3.0 s are the only general rule. | Vague → **Filled 0.024** | 04 §4.1–4.5; 06 §1.4 | P2 | `bestiary`, `mob_abilities` |
| AI-09 | Mob stat curves: HP, damage, attack speed, AC and resists per level for a Standard mob (the rank scalars multiply these). | Missing → **Filled 0.007** | 06 §1.1 | P0 | `mob_stats` |
| AI-10 | Immunities per family are scattered in prose (golems immune to Mez, Charm, Poison, Disease, Bleed; liches immune to "mundane" Mez; bleached immune to bleed and poison). No table. | Vague → **Filled 0.024** | 04 §4.2–4.5 | P2 | `bestiary` |
| AI-11 | Boss scripts: phase rules (Lich heart flare, dragon airborne phase, ritual escalation, Spell-Reflection Wards) have no timing or trigger values. | Vague → **Filled 0.024** | 04 §4.2, §4.4–4.5 | P2 | `bosses` |
| AI-12 | Bestiary as data: creatures have no level, rank, faction, loot lineage tag or zone list in one place; levels live in 03's dungeon text, mechanics in 04, loot bias in 06. | Missing → **Filled 0.024** | 03; 04; 06 §3.5 | P2 | `bestiary` |

## 10. Quests, NPCs and dialogue

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| QST-01 | Quest system: quest types (kill, collect, deliver, turn-in, bounty, repeatable), how quests are given and tracked (journal or not; 05 bans floating quest markers), rewards (XP, coin, faction, procedural loot). Not defined anywhere. | Missing → **Filled 0.009** | 02 §5; 03 §2 | P1 | `quests` |
| QST-02 | NPC interaction: how players talk to NPCs (classic EQ "hail" and keywords, dialogue trees, menus), how turn-ins work. | Missing → **Filled 0.009** | — | P1 | `dialogue` |
| QST-03 | The 14 Epic Relic questlines: only name, reward and level band (45–60). No steps, zones, or required trials. Relic is iLvl 63–65 while the quest starts at 45: is it usable at 45? Does it upgrade in stages? | Missing → **Filled 0.024** | 04 §4.12; 06 §3.7 | P2 | `quests` |
| QST-04 | Trainers and guild halls: what they sell or teach, at what cost. | Missing → **Filled 0.009** | 02 §5; 03 §2 | P1 | `npcs` |

## 11. Factions and reputation

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| FAC-01 | Master faction list: factions are named across chapters (city guards, Admiralty, Order of the Dawnwarden, Oakhaven Militia, Silver Beak wings, Conclave, Way-Spire Keepers, Cartels...) but there is no list with ids, members and relations. | Missing → **Filled 0.024** | 02 §5; 03 §2–3 | P1 | `factions` |
| FAC-02 | Faction change amounts per kill and quest, and the ripple matrix (which factions move together or opposite). Only the Frozen Crown triangle has numbers. | Missing → **Filled 0.024** | 02 §5 | P1 | `factions` |
| FAC-03 | Frozen Crown endgame factions differ by chapter: 02 has a three-way triangle (Scalebound Broods, Stoneborn Clans = frost-dwarves, Kraghold Exiles = Frost-Giants); 03 and 04 have a two-way Stoneborn Giants vs. Scalebound Dragons war centred on Hall of the Frost-Thane; 01 names a third set (Scalebound Broods, Stoneborn Clans, "Free Kraghold/Solkara Coalition"). "Kraghold Exiles" is also used in 02 as the Giantkin player alliance. | Conflict → **Filled 0.024** | 01 §6.3; 02 §5; 03 §3; 04 §4.5 | P1 | `factions` |
| FAC-04 | Triangle math: "+100 to patron, −150 to −200 to the other two" (02 table) vs. "−2× standing" in the diagram. | Conflict → **Filled 0.024** | 02 §5 | P3 | `factions` |
| FAC-05 | Illusion and diplomacy bonuses: Enchanter illusion gives +250 (06) vs. "up to +300" with Alliance (02). How illusions change faction (masking the race modifier only?) is described but not specified. | Conflict → **Filled 0.024** | 06 §13; 02 §5 | P2 | `factions` |
| FAC-06 | Deity and class modifiers are ranges (−350 to −600) without saying what picks the value. | Vague → **Filled 0.024** | 02 §5 | P2 | `factions` |
| FAC-07 | Sneaking behind a merchant counts as "Indifferently": what is "behind", and does it work for any stealth (Halfling Hearth-Stealth, Umbral Shadow-Step)? | Vague → **Filled 0.024** | 02 §5 | P3 | `factions` |

## 12. Travel, world simulation and environment

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| WLD-01 | World partition: zones with zone lines (needed for "train to zone" and Sanctuary Thresholds) or one streamed continent (05 §0 streaming)? How continents connect besides ships and ports. | Missing → **Filled 0.024** | 03 §1; 04 §4.7; 05 §0 | P1 | design decision |
| WLD-02 | Movement: base run speed, swimming, breath and drowning (Veil of Tide has water-breathing affixes), fall damage (several perks reduce it), jumping. Mount and run-speed buffs are percentages of an undefined base, and whether SoW, Selo's and mounts stack is open. | Missing → **Filled 0.024** | 04 §4.1C, §4.9; 06 kits | P1 | `movement` |
| WLD-03 | Mounts: how they are obtained and what they cost, mount stamina, use in combat and indoors, dismount on hit ("daze"), Griffin glide rules, multi-passenger Mammoth in co-op. Is Mount Tack a player slot or part of the mount? | Vague → **Filled 0.024** | 04 §4.1C, §4.9; 06 §3.2 | P2 | `mounts` |
| WLD-04 | Galleons: "12–18 minutes" is a departure interval in 03 and reads as a voyage schedule in 04; voyage duration and what a solo player does while sailing (skip, fast-forward). | Vague → **Filled 0.024** | 03 §1.2; 04 §4.9 | P2 | `travel` |
| WLD-05 | Way-Spires and Star-Circles: how a node is attuned, Spire-Stone price and faction requirement, Succor/Exodus "safe spot" per zone. | Vague → **Filled 0.024** | 03 §1.2; 04 §4.9; 06 §5, §11 | P2 | `travel` |
| WLD-06 | Game clock: the 72-minute day and 360-day year are defined, but does time run while paused, saved, or while the player is offline? Is the season a world state (vendors, Ashfall peak, Sylvan hair) and how long does a season last in real time (108 h at this clock)? | Missing → **Filled 0.024** | 01 §2.2–2.3 | P1 | `world_clock` |
| WLD-07 | Star-Ash events are three things with three triggers: Ashfall Showers on the 28-day Crown-Tide (01 §2.4), Star-Ash Squalls "when the Pale Crown flares" (04 §4.8), and Star-Ash Fall "periodically on clear nights" (05 §2.4). Frequency, duration and whether they are one system are open. | Conflict → **Filled 0.024** | 01 §2.4; 04 §4.8; 05 §2.4 | P1 | `weather` |
| WLD-08 | Ash-Choke: stack size, effect per stack, decay; "+15% ferocity" for undead and Blighted during squalls (which stat?). | Vague → **Filled 0.024** | 04 §4.3, §4.8 | P1 | `weather` |
| WLD-09 | Cold and warmth: torches "warm against cold", light sources give "warmth in the Frozen Crown", implying an exposure system that is not defined. Weather's other gameplay effects (rain, fog) are visual only. | Vague → **Filled 0.024** | 04 §4.8; 06 §3.2 | P2 | `weather` |
| WLD-10 | Magic environment rules: Primal casters "taxed heavily" in Blighted zones, Ley-Burn near fractured nodes, "every Shadow casting takes something", Crown-Tide ±10% spell power near ley-nodes. Rules or lore? | Vague → **Filled 0.024** | 01 §1.1, §2.4 | P2 | `magic_rules` |
| WLD-11 | Size gating: Giantkin need "crouching/ducking or Shrink spells in cramped tunnels". Which spaces block them, and do they? | Vague → **Filled 0.024** | 02 §1 Giantkin; 06 §6 | P2 | `races` |
| WLD-12 | Vision tiers: how each tier changes what the player sees and what gameplay information it reveals (Umbral "detects auras around invisible foes"). | Vague → **Filled 0.024** | 04 §4.8; 02 §1 | P2 | `vision` |

## 13. Endgame and planes

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| END-01 | Outer Veil access has three mechanisms: a crafted or earned **Loom-Key** (01 §4.1), **four Sovereign Veil-Seals** from four named dungeons (04 §4.12), and the **Astrolabe Key + Veil-Touched Dragon-Tear** (03 §4). | Conflict → **Filled 0.024** | 01 §4.1; 03 §4; 04 §4.12 | P2 | `endgame` |
| END-02 | v1.0 scope of the planes: 4 Elemental Veils, the Astral Shard and 9 Throne Dominions are 14 realms outside the 30 zones. Which ship in v1.0? Their levels (the cap is 60, so are all plane mobs level 60)? | Missing → **Filled 0.024** | 01 §4; 04 §4.12; 06 §1.1 | P2 | `endgame` |
| END-03 | Post-cap progression: anything beyond gear and Heroic Over-Power at 60 ("World-State Titles", faction capstones)? | Vague → **Filled 0.024** | 01 §4.5; 02 §5 | P2 | `endgame` |
| END-04 | "Tethered Companions" in co-op: who must hold the seal (the host or any member), and what the companion keeps. | Vague → **Filled 0.024** | 04 §4.12 | P2 | `coop_rules` |

## 14. Co-op (gamehub)

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| COP-01 | Character ownership: where a guest's character lives (guest's machine, host's save), whether a guest can bring their character to any host, and what they take home (XP, loot, coin, faction, quest progress). | Missing → **Filled 0.009** | 05 §0 | P1 | `coop_rules` |
| COP-02 | World progress: whose quest state, faction, map discovery, killed bosses and respawn timers apply when a guest plays in the host's world. | Missing → **Filled 0.009** | 05 §0 | P1 | `coop_rules` |
| COP-03 | Host leaving: gamehub offers host migration, but saves live with the host. Does the session end, migrate, or pause? | Missing → **Filled 0.009** | 05 §0 | P1 | `coop_rules` |
| COP-04 | Level disparity: can a level-10 and a level-50 player group usefully (mentoring, XP limits)? | Missing → **Filled 0.009** | — | P1 | `coop_rules` |
| COP-05 | Joining mid-session: where a joining player appears (bind point, next to host), whether combat blocks joining. | Missing → **Filled 0.009** | — | P2 | `coop_rules` |
| COP-06 | Pause: can a solo game pause; can co-op pause? Time-of-day and galleon schedules follow which clock? | Missing → **Filled 0.009** | — | P1 | `coop_rules` |
| COP-07 | Party limits: do pets and charmed mobs count toward the four; Call of the Hero and group teleports across players at different spots. | Vague → **Filled 0.009** | 06 §12 | P2 | `coop_rules` |
| COP-08 | Network budget: the host publishes snapshots and deltas, but no tick rate, state size target or tolerated latency is set, which matters for tab-target vs. action combat (see CMB-18). | Missing → **Filled 0.009** | 05 §0 | P2 | `netcode` |

## 15. Save and persistence

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| SAV-01 | What a save holds: character, world state (spawns, timers, corpses, gravestones, faction, quests), clock and weather. | Missing → **Filled 0.009** | 05 §0 | P1 | `save_schema` |
| SAV-02 | When saving happens: anywhere, at inns or campfires, autosave cadence, save slots, number of characters per save. | Missing → **Filled 0.009** | — | P1 | `save_schema` |
| SAV-03 | Save compatibility across game versions (the game will change weekly). | Missing → **Filled 0.009** | — | P2 | `save_schema` |

## 16. UI, controls and camera

| ID | Gap | Type | Where | Pri | Data file |
|---|---|---|---|---|---|
| UI-01 | Control scheme: keyboard and mouse (WASD, click-to-move), controller support, hotbar count and size, keybinding. | Missing → **Filled 0.024** | 05 §5.3 | P0 | design decision |
| UI-02 | HUD contents: which elements exist (party frames, target, Target-of-Target, buffs, cast bar, combat log, chat for co-op, compass, map) and which are diegetic. 05 says what the HUD must not be, not what it is. | Vague → **Filled 0.024** | 04 §4.7; 05 §5.3 | P1 | `hud` |
| UI-03 | Damage feedback: 05 bans "arcade floating damage-number explosions"; are there any damage numbers (Engine has floating text), and is there a combat log? | Vague → **Filled 0.024**; numbers on by default with a cause name since 0.106 | 05 §5.3 | P1 | `hud` |
| UI-04 | Map and wayfinding: "drawn parchment maps" — does the map reveal as you explore, show the player's position, mark quest targets? | Vague → **Filled 0.024** | 05 §5.3 | P2 | `hud` |
| UI-05 | Threat tells: the nameplate "crimson rim" warning has no threshold (at what % of the tank's threat). | Vague → **Filled 0.024** | 04 §4.7 | P2 | `threat` |

## 17. Naming collisions (one name per thing for data files)

| ID | Gap | Type | Where | Pri |
|---|---|---|---|---|
| NAM-01 | Gnollcrag boss: *War-Chief Krag-Jaw* (04 §4.4) vs. *War-Chief Ironmaw* (03 §3, 06 §3.6). Resolved for Ironmaw: Chapter 03 owns the dungeons, and 06 and `data/loot.json` already use it. | Conflict → **Filled 0.022** | 03; 04; 06 | P3 |
| NAM-02 | Two different abilities called *Second Wind* (Human racial and Warrior Lv 20) and *Shadow-Step* (Umbral racial) vs. *Shadow-Step Pivot* (Rogue). | Conflict → **Filled 0.024** | 02 §1; 06 §1, §8 | P3 |
| NAM-03 | Pacify / Lull / Harmony / Pacify (Lull) / Harmony of the Wild / Harmony of the Glade, and Turn Undead / Smite Undead / Slay Undead, used for the same ideas in different chapters. | Conflict → **Filled 0.024** | 04 §4.7; 06 kits | P3 |
| NAM-04 | Relic effects differ in detail between 04 and 06: Bard lute +40% (04) vs. +35% (06); Wizard "Cataclysmic Mana-Burst" (04) vs. "Cataclysmic Surge" with 90 s storage (06); Paladin "party Fear-purge" (04) vs. "Ward of Courage CD −15 s" (06). | Conflict → **Filled 0.024** | 04 §4.12; 06 §3.7 | P3 |
| NAM-05 | "Focus" names both the Ranger and Monk secondary resource and the `ClassFocus` item slot. | Conflict → **Filled 0.024** | 06 §1.3, §3.2 | P3 |

---

## Data files these gaps point to

If the systems become data files the game loads, the gaps above group into these tables (none exist yet):

- **Core math:** `combat_formulas`, `level_delta`, `damage_types`, `threat`, `cc_rules`, `buff_categories`, `stats`, `attributes`, `resources`
- **Characters:** `races`, `classes`, `abilities`, `masteries`, `pets`, `skills`, `deities`, `xp_curve`
- **Items:** `items`, `item_bases`, `slots`, `affixes`, `aspects`, `seeded_archetypes`, `loot_tables`, `naming`, `consumables`
- **Economy and crafting:** `currency`, `prices`, `vendors`, `inventory`, `tradeskills`, `recipes`, `gathering`, `salvage`
- **World:** `bestiary`, `mob_stats`, `mob_abilities`, `bosses`, `ai_rules`, `spawns`, `factions`, `quests`, `dialogue`, `npcs`, `travel`, `mounts`, `movement`, `world_clock`, `weather`, `vision`, `magic_rules`, `endgame`
- **Runtime:** `death`, `coop_rules`, `netcode`, `save_schema`, `hud`

Design decisions that are not tables but gate many of the above: the targeting model (CMB-18), the control scheme (UI-01), the world partition (WLD-01) and party-size scaling (CMB-23).
