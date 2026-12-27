# Chapter 6: Combat Math, 14-Class Ability Bible & The Loom-Forged Procedural Loot Engine

> *"A lone blade who studies the dark can outlive a reckless banner of ten. Yet when four oaths bind together—shield, lantern, steel, and weave—even an Elder Dragon learns to bleed."*
> — **High Armorer Korin Coldanvil**, *Treatise on the Loom-Forged Armory*, Khaz-Dûrn, 612 AS

---

## Governance & v1.0 Systems Lock

This chapter is the **authoritative combat, class kit, and itemization specification for Solvane v1.0**. **v1.0 locks the following four non-negotiable engineering mandates**:

1. **Solo & Small-Group First (1–4 Players):** Solvane is single-player with optional co-op for up to 4 players; it is **not an MMO and has no raids**. Every overland zone, dungeon wing, and apex encounter—including *Hall of the Frost-Thane*, *Sky-Roost of Vaelryx*, and the launch *Outer Veils* thresholds—is tuned for a **1-to-4 player fellowship**.
2. **Everything Is Soloable in Principle:** Standard encounters are tuned for 1 player at-level. Veteran lieutenants, deep dungeon bosses, and apex sovereigns are balanced for a **tight 2–4 player group at-level**, OR a **solo hero returning 3–6 levels higher** (or earlier via high-tier Loom-Forged gear, alchemy tonics, resist swaps, and mastery).
3. **Fixed World Difficulty (Zero Rubber-Banding Level Scaling):** Every creature in Solvane holds a fixed canonical level. Returning to *Gnollcrag Warrens* at Level 20 or conquering *Duskhollow Keep* solo at Level 30 feels genuinely heroic—never flattened by invisible auto-scaling.
4. **Loom-Forged Procedural Loot (Zero Static Drop-Table Camping):** Equipment rolls dynamically from a lore-grounded procedural engine biased by biome, enemy lineage, and crafting—with named bosses and the 14 Soulbound Class Epic Relics implemented as **Seeded Archetypes** (guaranteed signature lore identity + replayable procedural rolls).

---

# Part I: Solo & Small-Group Combat Philosophy & Level-Delta Math

## 1.1 Enemy Rank Tiers & Party Tuning Baseline

In a fixed-level 1–4 player world, encounter danger comes from **two orthogonal axes**: the creature's **Level** (`1–60`) and its **Rank Tier** (`Standard` through `Apex Sovereign`).

| Rank Tier | Visual `/consider` Tag | HP Scalar (vs. Standard) | Outgoing DPS Scalar | At-Level Group Target | Solo Victory Path |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **Minion / Swarm** | *(Frail)* | `0.55×` | `0.70×` | 1 Player (packs of 2–3) | At-level (`Δ = 0`) |
| **Standard** | *(Normal)* | `1.00×` | `1.00×` | 1 Player | At-level (`Δ = 0` to `+1`) |
| **Veteran / Named Camp** | `[Veteran]` | `2.10×` | `1.30×` | 2 Players at-level | Solo at **`+2 to +3` levels** (or at-level w/ cooldowns + tonic) |
| **Dungeon Boss** | `[Boss]` | `3.60×` | `1.55×` | 3–4 Players at-level | Solo at **`+4 to +5` levels** (or `+2` w/ Exquisite gear + resists) |
| **Apex Sovereign** | `[Sovereign]` | `5.20×` | `1.80×` | 4 Players at-level (prepared) | Solo at **`+5 to +6` levels** *(or Lv 60 Heroic Over-Power via Mythic gear + prep)* |

> **Design Note on Lv 58–60 Apex Sovereigns (*King Torvald*, *Vaelryx the Pale-Crowned*, *Outer Veil Heralds*):** Because player level caps at **60** in v1.0, soloing a Lv 60 Apex Sovereign cannot rely on reaching Level 66. Instead, **Effective Level Advantage (`Δ_eff`)** incorporates **Heroic Over-Power (`Δ_gear`, up to `+6.0` effective levels)** earned from Mythic/Relic itemization (`iLvl 60–65`), capped elemental resistances, Mastery Path capstones, and Alchemy/Food preparation—ensuring every v1.0 summit boss is legitimately soloable at endgame without ever weakening its 4-player at-level threat.

> **Data (0.024):** `data/combat.json` over_power owns the formula (PRG-10): from Lv 50 the bonus ramps in over 11 levels; it is 0.85 effective levels per item level of average gear above the player's level, capped at +6. Only gear counts; resists, food and masteries count through their real effects. Fixed in 0.024: the bonus had been applied with the wrong sign in the rules code.

---

## 1.2 The `/consider` Con-Color Table & Level-Delta Math

Typing `/consider` (or inspecting a target) evaluates `Δ = MobLevel - PlayerLevel` and reports both **Faction Standing** (Ch. 02 §5) and **Combat Threat Color**:

| Con Color | `Δ` (`MobLv - PlayerLv`) | Base Hit Chance (Player vs. Mob) | Mob Outgoing Damage Scalar | Player Outgoing Damage Scalar | XP Award | Solo Expectation (Standard / Boss) | 2–4 Player Expectation |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- | :--- |
| **Grey** | `≤ -7` | `99%` | `0.35×` | `1.55×` | `0%` *(loot/faction intact)* | Trivial / Effortless solo farm | Instant clear |
| **Green** | `-6` to `-4` | `97%` | `0.52×` – `0.68×` | `1.28×` – `1.45×` | `40%–75%` | Fast chain-pulling / **Prime Boss & Sovereign solo window** | Casual cleave |
| **Light Blue** | `-3` to `-2` | `94%` | `0.76×` – `0.84×` | `1.12×` – `1.20×` | `85%–95%` | Smooth low-downtime solo / **Prime Veteran solo window** | Brisk dungeon push |
| **Dark Blue** | `-1` | `91%` | `0.92×` | `1.05×` | `100%` | Ideal steady solo grinding | Comfortable standard pace |
| **White (Even)** | `0` | `88%` | `1.00×` | `1.00×` | `110%` | Fair 1v1 duel; uses full class loop | **Canonical 3–4p Boss tuning** |
| **Yellow** | `+1` to `+2` | `80%` – `84%` | `1.12×` – `1.24×` | `0.86×` – `0.93×` | `125%–140%` | Tense solo; demands CC, kiting, or cooldowns | **Exciting 4p dungeon progression** |
| **Orange** | `+3` to `+4` | `68%` – `74%` | `1.38×` – `1.54×` | `0.70×` – `0.78×` | `160%` | Dangerous solo; winnable only via kiting/debuffs | High-stakes 4p stretch content |
| **Red** | `≥ +5` | `≤ 55%` *(heavy resists)* | `≥ 1.75×` | `≤ 0.58×` | `175%` *(cap)* | Lethal solo; flee or return later | Likely wipe without flawless CC |

> **Canonical numbers (systems pass 1, 0.007):** the engineer formulas below are the source of truth; the table above rounds them. `data/combat.json` (`level_delta`) holds every row from Δ −8 to +8, generated from the formulas (hit chance from this table). Where the table and the formulas differ (e.g. Orange player damage), the formulas win.

### Canonical Level-Delta Curves (Engineer Formulas)

Define **Effective Advantage** `A = (PlayerLevel - MobLevel) + GearOverpowerBonus`, where `GearOverpowerBonus ∈ [0.0, 6.0]` activates progressively once `PlayerLevel ≥ 50` and scales linearly with average equipped `iLvl` above the player's level (`(AvgEquippedILvl - PlayerLevel) * 0.85`, plus up to `+1.5` from full consumable/resist attunement):

```text
// Clamped Effective Advantage: A_c = clamp(A, -8, +8)

// 1. Outgoing Player Damage Multiplier (rewards out-leveling without trivializing White fights)
OutDmgMult(A_c) = 1.0 + (A_c >= 0 ? 0.075 * A_c : 0.085 * A_c)
// At A = +5 (5 levels higher): 1.375× outgoing damage

// 2. Incoming Mob Damage Multiplier (compound survivability per level gained)
InDmgMult(A_c)  = clamp(pow(0.905, A_c), 0.35, 2.25)
// At A = +4: 0.67× incoming damage; At A = +6: 0.55× incoming damage

// 3. Spell Resist Check (Mob Resistance vs. Player Level)
SpellLandChance = clamp(0.92 + 0.03 * A_c - (MobEffectiveResist / (MobEffectiveResist + 220 + 6 * PlayerLevel)), 0.10, 0.98)

// 4. Net Solo Combat Power Ratio vs. Mob (OutDmg / InDmg)
// At A = +4: 1.30 / 0.67 = 1.94× raw combat swing
// At A = +6: 1.45 / 0.55 = 2.64× raw combat swing
```

**Why This Works Heroically:** Combined with player self-healing, interrupts, and defensive cooldowns, a `2.0×–2.65×` net combat ratio at `+4` to `+6` levels turns a **3.6× HP / 1.55× DPS Dungeon Boss** (*Runesmith Thorek Ash-Beard* at Lv 30, *Abbot Veyn* at Lv 34) from an impossible wall at-level into an intense, triumphant solo duel at Level 35–39—requiring real tactics, zero artificial level scaling, and zero bullet-sponge tedium.

---

## 1.3 Core Attributes & Derived Combat Stats

Every character uses **three primary attributes** (Arnd, 2026-12-07; until Solvane 0.062 there were six, EverQuest-style):

| Attribute | Code | What one point above the baseline gives |
| :--- | :---: | :--- |
| **Strength** | `STR` | Health, and attack power with every weapon (melee and archery). |
| **Dexterity** | `DEX` | Dodge, parry, critical chance (weapons and spells), attack power with a bow, two weapons or bare fists, a little attack and cast speed, and longer Mez and Charm. |
| **Resonance** | `RES` | Mana, spell power (damage and healing), and magic avoidance: resistance on all six channels and against Mez, Fear, Charm and Silence. |

**Every attribute is worth something to every class.** Each class follows a profile that re-weights what the points give, toward what the class actually uses:

* **Casters** (Cleric, Druid, Shaman, Enchanter, Magician, Necromancer, Wizard): STR gives about twice the health and half the attack power; DEX's crit counts 2.5 times, so a caster's DEX is mostly spell crit.
* **Fighters** (Warrior, Rogue, Monk, Bard): RES has no mana or spell power to give, so all of it goes into magic avoidance, at three times the rate.
* **Hybrids** (Paladin, Shadowknight, Ranger): mana and spell power as casters, magic avoidance at twice the rate.

The choice between items is **survive or kill**: a Wizard weighs STR (health) against RES (damage), a Warrior STR (damage and health) against DEX (avoidance). Item tooltips say what an attribute gives the wearer's class. There is no carrying capacity. The numbers are in `data/combat.json` (`attributes`), the per-class start values, growth and gear split in `data/classes/*.json`.

**Skills are fixed by class.** Each class has a value from `0` to `1` per skill, and that value is simply a multiplier: weapon skills (slashing, piercing, blunt, hand to hand, archery) on the weapon hit, Spellcraft on the spell-power part of spells, and the utilities First Aid, Safe Fall, Pick Locks, Tracking and Sneak on what they do. `0` means the class cannot do it. Nothing is ever raised by use (`data/progression.json`).

### Secondary & Derived Combat Formulas

* **Physical Mitigation (Armor `AC`):** `PhysMit = AC / (AC + 420 + 28 * AttackerLevel)` — hard-capped at **`72%`** (outside timed defensive stances like Warrior *Stonewall*).
  * Typical at-level mitigation bands: Cloth `18–24%`, Leather `28–36%`, Chain/Scale `40–48%`, Plate `52–62%`.
* **Six Resistance Channels:** `Fire`, `Cold`, `Poison`, `Disease/Blight`, `Arcane/Magic`, `Shadow/Void`.
  * Damage Reduction: `ResMit = Res / (Res + 160 + 5 * AttackerLevel)`, hard-capped at **`75%`** (preventing total elemental trivialization while making a `220+` Cold Resist kit transformative inside *Hall of the Frost-Thane*).
  * Secondary Resist Roll: High resist also reduces incoming Fear, Silence, Snare, and *Ash-Choke* durations by up to `50%`.
* **Haste:** Accelerates auto-attack speed and reduces global/spell cast times (`EffectiveTime = BaseTime / (1 + Haste)`). Caps at **`+85%`** total from gear + buffs + songs (preventing animation-break exploits).
* **Critical Strikes:** Base `5%` physical/spell crit (`1.50×` multiplier, scaling to `1.85×–2.10×` via Mastery Paths and Aspects). Heals can crit for `1.45×`.
* **Combat Resources (4 Distinct Engines):**
  * **Mana** *(Cleric, Druid, Shaman, Wizard, Magician, Enchanter, Necromancer; hybrid pools for Paladin, Shadowknight, Ranger)*: Deep tactical pool regenerated via meditation, Campfires, *Clarity*, *Cannibalize*, or solo drain loops.
  * **Endurance** *(Warrior, Rogue)*: Fast-cycling `100`-point martial pool; regenerates `8/sec` in combat plus bonus generation on parries, dodges, or combo finishers.
  * **Focus / Ki** *(Monk)*: `100`-point rhythmic momentum pool generated by basic strikes and stances, spent on explosive kicks, *Mend*, and interrupts.
  * **Cadence / Resonance** *(Bard)*: Zero-mana continuous song engine supporting up to **3 simultaneous woven songs** (4 with Mastery/Relic), with short cooldowns on burst *Crescendo* effects.
* **Threat & Aggro:** Tanks generate `2.5×` threat on melee/stance abilities; healers generate `0.45×` threat per effective HP healed (zero threat from overhealing). Soloists using pets (*Magician*, *Necromancer*, *Shaman*, *Ranger*) receive explicit **Pet Guard / Hold Threat** toggles.

---

## 1.4 Tactical Pacing, Pulling & The Universal Solo Safety Toolkit

Classic *EverQuest* combat shines when **preparation and positioning beat frantic button-mashing**. Every encounter honors four tactical rhythms:

1. **Disciplined Pulling & Camp-Splitting:** Dungeon packs link within `9 m`. Soloists and small groups isolate 1–2 foes via **Line-of-Sight cornering**, **Pacify/Harmony of the Wild**, **Feign Death**, **Pet-Tagging**, or crafted **Pebble-Sling / Lure-Chime** consumables (which draw a single patrolling sentry without triggering distant pack-howls).
2. **Telegraphed Interrupts & Facing Checks:** Major enemy casts (*Lich ribcage `heart` flares*, *Conclave 15-second Veil-Tear rituals*, *Basilisk Petrifying Gaze*, *Gnoll Runner Howls*) display diegetic visual/audio tells (`1.5–3.0 s` cast). **Every one of the 14 classes has at least one interrupt, stun, silence, or knockback** by Level 10.
3. **Campfire Recovery (30–60s Breathers):** Pitching a volumetric Campfire out of combat boosts HP/Mana/Endurance recovery by **`4×`**, refreshes 30-minute cooked meal buffs, and allows swapping Specialization Mastery loadouts safely between wings.
4. **Universal Solo Safety Tools (Crafted & Earned — Never Trivializing Danger):**
   * **Field Bandages (*First Aid*, 45s CD):** Channel `4 s` (usable out of combat or while target is Rooted/Mezzed/Stunned) to restore `35%` Max HP. Essential early solo bridge for pure martials.
   * **Alchemy Tonics (*Order of the Silver Beak* / *Shaman*):** Instant Health/Mana Draughts (shared `90s` combat potion CD), **Silver-Moss Anti-Blight Flasks**, **Resist Phials** (`+45` single element for 20 min), and **Infravision/Ultravision Drops**.
   * **Silvered Whetstones & Consecrated Blade Oils:** 20-minute weapon coatings that grant the **`Magic / Silver`** hit tag at low levels—letting solo Warriors, Rogues, and Rangers fight *Duskhollow Keep* Spectral Wraiths even before looting their first enchanted blade.
   * **Tether-Scrolls & Way-Stones:** Single-use Scribe-crafted emergency recall scrolls (`6 s` uninterruptible cast with damage shield break) or **Smoke-Spore Pellets** (Goblin Tinkering, drops combat aggro outdoors on a `10m` CD) so solo explorers always have a tense escape button.

---

# Part II: Complete Class & Ability Bible (All 14 Canonical Classes, Lv 1 → 60)

Every class is built around a **crisp, high-impact 10–12 ability kit** unlocked progressively from Level 1 to Level 60 (upgrading cleanly via **Rank Scaling** rather than cluttering bars with 80 obsolete spell clones). Every class delivers a **fun, self-sufficient solo loop** AND unmistakable **2–4 player synergy**.

> **Kit level changes (systems pass 1, 0.007):** so the §1.4 promise holds (an interrupt, stun, silence or knockback by Lv 10 for every class), these abilities moved: Shadowknight *Voice of Terror* 22→8 (*Disease Cloud* 8→22), Druid *Stinging Swarm* 18→10 (*Ironbark Thorns* 10→18), Shaman *Thunder-Totem Slam* 44→10, Ranger *Throat-Shot* 16→10, Bard *Vexing Chord* 12→10, Wizard *Arcane Counterspell* 14→10 (*Sunstrike* 10→14), Magician *Gale-Snap* 18→10. Enchanter *Summon Mirror-Thrall* 12→5 (no other way to survive a 1v1 fight before it). Each kit's numbers (coefficients, costs, rotations) live in `data/classes/<class>.json`; see `systems/COMBAT.md`.

### Master 14-Class Overview Matrix

| # | Class | Magic Tradition | Resource | Armor Weight | Solo Loop Archetype | 2–4 Player Force Multiplier |
| :---: | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | **Warrior** | Pure Martial | Endurance | Plate | Riposte-Momentum Bruiser & Trophy Second-Wind | Unbreakable mitigation anchor & AoE cleave control |
| 2 | **Paladin** | Divine Grace | Mana + Zeal | Plate | Stun-Smite Sustain Duelist & Undead Slayer | Snap-aggro stuns, *Lay on Hands* save, Fear wards, Rez |
| 3 | **Shadowknight** | Shadow & Hollowing | Mana + Dread | Plate | Lifetap-DoT Drain Tank & Bone-Guard Companion | Instant AoE threat lock, Snare, Feign-Death split pulls |
| 4 | **Cleric** | Divine Grace | Mana | Plate | Dawn-Mark Smite/Ward Battlemage & Undead Purger | Unmatched burst/efficient healing, HP/AC buffs, 96% Rez |
| 5 | **Druid** | Primal Sap | Mana | Leather | Root-Rot / Thorns / Wildshape Hybrid | Regen + Thorns, *SoW* speed, *Star-Circle* ports, Evac |
| 6 | **Shaman** | Primal Sap | Mana + HP | Chain | Slow-DoT-Cannibalize Attrition & Spirit Wolf | Premier Enemy Slow, *Malo* resist strip, stat/haste buffs |
| 7 | **Ranger** | Primal Sap | Mana + Focus | Chain | Snare-Kite Volley → Twin-Blade Finisher | Zone-wide Tracking, outdoor *Harmony*, Snare, burst DPS |
| 8 | **Rogue** | Martial / Subterfuge | Endurance | Leather | Shadow-Opener → Venom-Bleed & Riposte Evasion | Highest positional melee DPS, trap/lock mastery, stealth scout |
| 9 | **Monk** | Martial / Ki | Focus (Ki) | Leather / Cloth | High-Tempo Combo Finisher, *Mend* & *Feign* Splits | Premier dungeon split-puller, blunt armor-shred, off-tank |
| 10 | **Bard** | Resonance (All 4) | Cadence | Chain / Plate | 3-Song Kinetic Twisting, Pulse-Kite & Charm-Solo | Run speed, mana/stamina regen, haste, resist songs, CC |
| 11 | **Wizard** | Ley-Arcana | Mana | Cloth | Root-Frost-Shatter Burst & *Harvest* Cycling | Unrivaled elemental burst, *Way-Spire* ports, *Exodus* evac |
| 12 | **Magician** | Ley-Arcana (Veils) | Mana | Cloth | Elemental Pet Tank + Damage Shield + Volley | Tank/DPS/Stun pets, *Call of the Hero*, Mod-Rods & gear |
| 13 | **Enchanter** | Ley-Arcana (Mind) | Mana | Cloth | Charmed-Ally / Mirror-Thrall & Mind-Shatter | Premier *Mez*/*Charm*, *Clarity* mana, premier Haste, Illusions |
| 14 | **Necromancer** | Shadow & Hollowing | Mana + HP | Cloth | Skeletal Pet + DoT-Fear/Lifetap + *Lich* Engine | Sustained DoTs, Undead Mez/Charm, *Twitch* mana, Corpse Summon |

---

## 1. Warrior

* **Identity & Tradition:** Pure Martial Discipline · Frontline Anchor · **Primary Stats:** `STR`, `DEX`
* **Resource & Proficiencies:** **Endurance** (`100` pool, fast regen + rage-on-hit/parry). **Armor:** Plate (all weights). **Weapons:** All 1H/2H Blades, Axes, Hammers, Polearms, Shields, Thrown/Bows (pulling).
* **Solo Combat Loop:** Warriors never stand passively trading auto-attacks. Open with a **Provoke** pull (**Bull Rush** from Lv 26), trigger **Shield Bash** or **Cleave** to build *Battle Momentum*, weave **Vanguard Riposte** after parrying enemy swings for guaranteed crits, and cash out **Second Wind** (or execute with **Crippling Blow** below 35% mob HP) to reset health between pulls with near-zero campfire downtime.
* **Small-Group (2–4 Player) Synergy:** Effortlessly holds multi-mob dungeon rooms via **War-Cry Provoke** + **Sundering Cleave**, shrugs off boss enrages with **Stonewall Discipline**, and gives duo/trio healers massive breathing room to contribute DPS.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Strike of Iron** | `15 End` · Instant · `3s` | Heavy weapon blow dealing `145%` weapon damage; generates high Threat and `+1` *Battle Momentum* (stacks to 5). |
| 3 | **Bash / Pommel Slam** | `15 End` · Instant · `10s` | Interrupts enemy spellcasting, inflicts `2.0s` stun (shield or 2H pommel), and opens target to `Vanguard Riposte`. |
| 6 | **Provoke** | `0 End` · Instant · `8s` | Pure martial taunt forcing target onto Warrior's threat table (`+15%` bonus threat for `6s`). Range `18 m` (pulling tool). |
| 10 | **Vanguard Riposte** | `20 End` · Instant · `6s` | Activates after a Parry, Block, or Bash: swift counter-arc dealing `185%` damage and restoring `6%` Max HP (core solo sustain). |
| 14 | **Sundering Cleave** | `25 End` · Instant · `8s` | Sweeps up to 3 frontal foes for `130%` weapon damage and applies *Sundered Armor* (`-18%` AC for `15s`). |
| 20 | **Second Wind** | `3 Momentum` · Instant · `35s` | Converts combat momentum into `24%` Max HP burst heal + `16%` HoT over `8s`, cleansing minor bleeds/snares. |
| 26 | **Bull Rush** | `20 End` · Instant · `20s` | Closes `16 m` instantly, slamming target for `120%` damage, `1.5s` stagger, and `4s` physical poise shield (`15%` Max HP). |
| 32 | **Battlefield Banner** | `30 End` · Instant · `90s` | Plants a physical faction banner (`12 m` radius, `20s`): grants party `+12%` Melee/Spell Power and `+10%` physical mitigation. |
| 40 | **Crippling Blow** | `30 End` · Instant · `12s` | Devastating execute usable when target `< 35%` HP OR Warrior `< 40%` HP: deals `280%` weapon damage, refunds `50%` Endurance on kill. |
| 48 | **Stonewall Discipline** | `40 End` · Instant · `120s` | Iconic defensive mastery: slashes all incoming physical & elemental damage by `55%` for `12s` and grants knockback/fear immunity. |
| 54 | **Warlord's Roar** | `25 End` · Instant · `45s` | AoE `10 m` shout applying `-20%` enemy attack damage for `10s` and locking AoE threat across linked dungeon packs. |
| 60 | **Titan-Breaker Flurry** | `5 Momentum` · Instant · `60s` | Unleashes 4 rapid strikes over `2.4s` (`420%` total weapon damage) that ignore `50%` Armor and extend active *Stonewall* or *Banner* by `4s`. |

### Specialization / Mastery Paths
1. **Bulwark Soloist:** Supercharges Shield Block, converts `15%` of blocked damage into HP/Endurance, and makes *Vanguard Riposte* trigger a mini-absorb ward.
2. **Cleaving Warlord:** Unlocks dual-wield/2H whirlwind synergy, doubles *Crippling Blow* crit scaling, and resets *Bull Rush* on kills for relentless solo clear speed.
3. **Tactical Bannerman:** Empowers *Battlefield Banner* with pulsing party HoT + Resistance aura and adds an ally-intercept *Guard Dash* for 2–4 player boss fights.

---

## 2. Paladin

* **Identity & Tradition:** **Divine Grace** (*Solarius, Aurelia, Vaelor*) · Oath-Bound Plate Knight · **Primary Stats:** `STR`, `RES`
* **Resource & Proficiencies:** **Mana** + **Zeal** (passive 3-pip radiant charge built by weapon strikes, spent to cast instant zero-mana Smites or Heals; kept until spent, never fading after a fight). **Armor:** Plate. **Weapons:** 1H/2H Swords, Maces, Hammers, Shields.
* **Solo Combat Loop:** Open with **Flash of Dawn** (snap-stun + interrupt), weave **Sun-Lance Smite** to build Zeal pips, trigger **Consecrated Ground** for steady AoE burn + self-healing, and spend Zeal on instant **Hearth-Light Mend** without ever stopping melee swings. Against *Duskhollow Keep* or *Abbey of Saint Veyn* undead, **Slay Undead** crits shred rooms solo.
* **Small-Group (2–4 Player) Synergy:** Beloved duo/trio anchor—locks dangerous casters via chain stuns, saves wiped pulls with **Lay on Hands** (at the price of most of the Paladin's mana), clears Dragon Fear via **Aura of Courage**, and brings full **Battle Resurrection**.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Sun-Lance Smite** | `18 Mana` · Instant · `4s` | Radiant melee strike (`140%` weapon dmg + holy bonus); builds `+1 Zeal` and deals `+40%` bonus damage vs. Hollowed Dead & Blighted. |
| 4 | **Flash of Dawn** | `22 Mana` · `0.8s` · `10s` | High-threat divine stun (`2.5s`) and interrupt; temporarily illuminates pitch-black rooms (`8 m` warm `3400K` radius). |
| 8 | **Hearth-Light Mend** | `35 Mana` (or `2 Zeal`) · `1.5s` (Instant w/ Zeal) · `4s` | Restores moderate HP to self or ally and removes 1 Poison or Disease/Blight stack. |
| 12 | **Lay on Hands** | `60% Max Mana` · Instant · `6m` | Iconic emergency rescue: instantly restores `100%` Max HP to self or ally and grants `4s` of `30%` damage reduction. |
| 18 | **Consecrated Ground** | `45 Mana` · Instant · `16s` | Sanctifies an `8 m` circle for `10s`, burning foes with solar damage, generating AoE threat, and healing allies inside gently. |
| 24 | **Oath-Keeper's Aegis** | `50 Mana` · `1.5s` · `30m` *(Buff)* | Party buff (`30m`): `+12%` Max HP, `+10%` Armor, and passive radiant thorns on melee attackers. |
| 30 | **Ward of Courage** | `40 Mana` · Instant · `45s` | Purges Fear/Charm from up to 4 allies and grants `20s` immunity to Draconic/Banshee Fear plus `+35` Shadow Resist. |
| 36 | **Judgment of Vaelor** | `3 Zeal` · Instant · `14s` | Ranged `20 m` hammer of light dealing heavy radiant damage, applying `-30%` Snare for `8s`, and refunding `12%` Max Mana. |
| 42 | **Slay Undead** | `55 Mana` · Instant · `18s` | Massive radiant execution strike (`260%` base; `420%` vs. Undead/Spectral/Planar) that shatters Lich arcane barriers. |
| 48 | **Wave of Aurelia** | `85 Mana` · `1.8s` · `18s` | Group heal restoring `38%` HP to all 4 party members and leaving a `6s` damage-absorb halo. |
| 54 | **Oath of Revival** | `120 Mana` · `3.5s` · `60s` | Resurrects a fallen comrade in or out of combat, restoring `85%` of Ashen XP Debt and clearing Tether-Fracture. |
| 60 | **Avatar of First Light** | `3 Zeal` · Instant · `120s` | `15s` radiant ascension: weapon strikes cleave solar arcs, `Hearth-Light Mend` chains to nearest ally, and damage taken drops `35%`. |

### Specialization / Mastery Paths
1. **Dawnwarden Smiter (Solo/Bruiser):** Boosts 2H weapon damage, makes *Sun-Lance Smite* restore Mana on crit, and doubles *Consecrated Ground* burn.
2. **Aegis Templar (Tank/Guard):** Enhances shield block, turns *Flash of Dawn* into a frontal cone stun, and links `20%` of an ally's incoming damage safely to the Paladin's shield.
3. **Hearth-Vigilant (Off-Healer/Purger):** Empowers *Wave of Aurelia* and *Hearth-Light Mend* with strong HoTs and lets *Judgment of Vaelor* trigger group-wide Blight/Curse cleanses.

---

## 3. Shadowknight

* **Identity & Tradition:** **Shadow & Hollowing** (*Malakor, Morvath, Nyssara*) · Dread Reaver & Drain Tank · **Primary Stats:** `STR`, `RES`
* **Resource & Proficiencies:** **Mana** + **Dread** (generated by DoTs and melee hits, empowering Lifetaps; kept until spent, never fading after a fight). **Armor:** Plate. **Weapons:** 1H/2H Swords, Axes, Polearms, Shields.
* **Solo Combat Loop:** Summon your loyal **Bone-Vanguard** skeleton (matching racial skeletal palettes), pull with **Clinging Darkness** (instant Snare + shadow DoT), stack **Plague Cloud**, and brawl head-on while weaving **Vampiric Siphon** and **Leech-Blade** to drain your enemy's lifeblood faster than they can dent your plate. If a room goes sideways, **Feign Death** resets the pull cleanly!
* **Small-Group (2–4 Player) Synergy:** Unrivaled snap-aggro tank (instant **Terror** locks bosses off burst Wizards), provides mandatory dungeon **Snare** against Gnoll/Undead runners, and doubles as an emergency **Feign Death** split-puller.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Siphon Strike** | `18 Mana` · Instant · `4s` | Shadow-imbued melee strike (`135%` dmg) healing the SK for `75%` of shadow damage dealt and building `+1 Dread`. |
| 4 | **Clinging Darkness** | `24 Mana` · `1.0s` · `6s` | `24 m` shadow hex dealing DoT damage over `18s` and **Snaring** movement speed by `50%` (prevents dungeon runners). |
| 8 | **Voice of Terror** | `28 Mana` · Instant · `8s` | Instant high-magnitude Threat lock (`24 m`) + spell interrupt; forces target onto the SK immediately. |
| 12 | **Harm Touch** | `0 Mana` · Instant · `5m` | Iconic devastating shadow burst (`480%` Spell Power, unresistable core portion) that heals the SK for `35%` of damage dealt. |
| 16 | **Raise Bone-Vanguard** | `65 Mana` · `3.0s` · `30s` | Summons a durable racial skeletal squire (`ivory`→`crypt`→`gilded` with level) providing steady flanking DPS (it does not taunt). |
| 22 | **Disease Cloud** | `20 Mana` · Instant · `6s` | High-threat AoE cone (`8 m`) afflicting up to 4 foes with lingering Blight DoT and `-10%` physical damage dealt. |
| 28 | **Feign Death** | `35 Mana` · Instant · `25s` | Collapses in a deathlike shadow trance (`92%` base success), wiping mob aggro to split dungeon packs or survive bad pulls. |
| 34 | **Vampiric Embrace** | `3 Dread` · Instant · `20s` | For `12s`, all melee attacks and DoT ticks heal the SK (and nearby party at `30%` efficiency) via shadow lifetap. |
| 40 | **Dread Shroud** | `55 Mana` · Instant · `60s` | Wraps SK in light-absorbing shadow armor (`40%` damage reduction for `10s`) that reflects shadow damage to melee attackers. |
| 46 | **Soul-Rend Cleave** | `45 Mana` · Instant · `12s` | Sweeping 2H/1H arc consuming active DoT ticks early for burst shadow damage + `10%` Max Mana siphon per target hit. |
| 52 | **Grasp of the Hollow** | `50 Mana` · Instant · `24s` | Yank a distant caster (`22 m`) straight into melee range with shadowy chains, stunning for `1.5s` and silencing for `3s`. |
| 60 | **Sovereign of Dusk** | `3 Dread` · Instant · `120s` | `15s` dark ascension: halves *Siphon Strike* & *Soul-Rend* CDs, empowers Bone-Vanguard into a flaming Lich-Knight, and pulses AoE lifetap. |

### Specialization / Mastery Paths
1. **Blood-Reaver (Solo Drain Tank):** Maximizes *Vampiric Embrace* and *Siphon Strike* leech, turning single-target boss fights into effortless self-healing wars of attrition.
2. **Grave-Lord (Pet & Plague):** Upgrades *Bone-Vanguard* into an armored *Crypt/Gilded Champion*, spreads *Clinging Darkness* + *Disease Cloud* across packs, and boosts DoT crit chance.
3. **Dread-Vanguard (Group Control):** Reduces *Grasp of the Hollow* and *Dread Shroud* cooldowns and causes *Voice of Terror* to lower target Magic/Shadow Resist for caster allies.

---

## 4. Cleric

* **Identity & Tradition:** **Divine Grace** (*Solarius, Aurelia, Vaelor, Nyssara/Morvath for Umbral Veil-Priests*) · Premier Healer & Radiant Battlemage · **Primary Stats:** `RES`, `STR`
* **Resource & Proficiencies:** **Mana**. **Armor:** Plate (classic heavily armored battle-cleric!). **Weapons:** 1H/2H Maces, Hammers, Staves, Shields, Censers.
* **Solo Combat Loop:** Never helpless! Clerics wear **full Plate** and fight via the **Dawn-Mark Smite Loop**: apply **Mark of Judgment** (causes every spell or mace hit to restore Mana and deal bonus holy damage), interrupt with **Sound of Force** stun, maintain **Aegis Ward** (absorb bubble that reflects radiant damage), and blast with **Solar Bolt** (+35% against undead)—making Clerics shockingly resilient soloists who laugh off hits that flatten cloth casters.
* **Small-Group (2–4 Player) Synergy:** Solvane's gold-standard healer—layers huge **Aegolism** HP/AC buffs, handles lethal boss spikes effortlessly with **Complete Heal** & **Divine Ward**, pacifies rooms with **Lull**, and recovers **96% Ashen XP Debt** via **Reviviscence**.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Solar Bolt** | `16 Mana` · `1.5s` · `0s` | Crisp radiant bolt (`+35%` vs. Undead/Blighted). Dealing damage triggers *Graceful Echo*, reducing next heal's cast time by `25%`. |
| 2 | **Sacred Mend** | `28 Mana` · `1.6s` · `0s` | Workhorse single-target heal; efficient bread-and-butter restoration. |
| 5 | **Mark of Judgment** | `24 Mana` · Instant · `10s` | Brands enemy for `18s`: deals holy DoT, lowers enemy attack damage `10%`, and restores `3%` Cleric Mana each time Cleric strikes or smites it. |
| 9 | **Sound of Force** | `30 Mana` · `0.8s` · `12s` | Focused shockwave dealing holy damage, interrupting casts, and stunning target for `3.0s` (core solo kite/heal window). |
| 14 | **Aegis Ward** | `42 Mana` · Instant · `12s` | Wraps self or ally in a `15s` radiant damage-absorb barrier that bursts for holy AoE damage if shattered. |
| 18 | **Pacify** | `32 Mana` · `1.5s` · `8s` | Calms an unengaged humanoid or undead (`26 m`), slashing its aggro-link radius by `75%` for `45s` (clean dungeon pulling). |
| 24 | **Purify Affliction** | `30 Mana` · Instant · `6s` | Cleanses Poison, Disease/Blight, *Ash-Choke*, and *Petrification* from target + grants `10s` immunity to re-application. |
| 30 | **Symbol of Aegolism** | `90 Mana` · `2.5s` · `30m` *(Buff)* | Iconic `30m` party blessing granting massive `+22%` Max HP and `+18%` Armor Class. |
| 36 | **Divine Aura** | `0 Mana` · Instant · `4m` | `10s` total invulnerability to all damage and CC (cannot attack, can move/reposition)—survives broken trains or boss enrages. |
| 42 | **Complete Heal** | `110 Mana` · `3.2s` · `10s` | Ultra-mana-efficient restoration healing target for `90%` Max HP (capped cleanly for tanks) and refreshing *Aegis Ward*. |
| 48 | **Reviviscence** | `140 Mana` · `3.5s` · `30s` | Premier Resurrection: revives ally at corpse with `70%` HP/Mana, zero Echo Penalty, and **96% Ashen XP Debt recovery**. |
| 60 | **Sanctuary of the Dawn** | `135 Mana` · `1.5s` · `90s` | Calls down a `12 m` beam of `3400K` solar light for `10s`: pulses heavy party healing, burns Undead/Blighted, and halves Mana costs inside. |

### Specialization / Mastery Paths
1. **Dawnwarden Smiter (Solo DPS/Hybrid):** Converts `50%` of *Solar Bolt* and *Mark of Judgment* damage into party/self healing, adds a melee mace cleave, and cuts *Solar Bolt* mana cost by `40%`.
2. **Aegis Prelate (Group Healer):** Strengthens *Aegis Ward* by `+40%`, lets *Complete Heal* splash `25%` onto nearby allies, and boosts *Symbol of Aegolism*.
3. **Hollow-Bane Exorcist (Undead/Control Specialist):** Upgrades *Sound of Force* to an AoE stun vs. Undead/Planar, lets *Pacify* affect Spirits/Elementals, and grants massive crit bonuses against *Hollowed Dead* and *Ashen Blight*.

---

## 5. Druid

* **Identity & Tradition:** **Primal Sap / The Wild Weave** (*Sylvara, Mirelle, Korrath*) · Wild Healer, Shape-Shifter & Star-Circle Porter · **Primary Stats:** `RES`, `STR`
* **Resource & Proficiencies:** **Mana**. **Armor:** Leather (reinforced living-bark/hide). **Weapons:** Scimitars, Clubs, Staves, Daggers, Totem Focuses.
* **Solo Combat Loop:** Solvane's ultimate wilderness chameleon! Solo via **Root-Rot** (**Grasping Vines** + **Stinging Swarm** + **Sun-Sear**), **Thorns-Bear Brawling** (shift into **Kraghold Frost-Bear** cloaked in **Ironbark Thorns** + **Sap Regeneration** so mobs impale themselves on your hide), or outdoor **Befriend Wildkin** turning wild wolves and bears into fierce companions.
* **Small-Group (2–4 Player) Synergy:** Brings the world's most beloved travel toolkit (**Spirit of the Wolf**, **Star-Circle Portals**, emergency **Succor Evac**), blankets tanks in high-DPS **Thorns** + **Regen**, cures Blight/Poison, and pulls outdoor camps cleanly with **Harmony**.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Sun-Sear** | `18 Mana` · `1.6s` · `0s` | Focused beam of primal sunlight dealing Fire/Nature damage and reducing target Fire/Nature Resist by `12%` for `12s`. |
| 3 | **Grasping Vines** | `24 Mana` · `1.2s` · `8s` | **Roots** enemy in living briars for `18s` (breaks chance on direct hits; DoTs do NOT break Root!) and applies `45%` **Snare** afterward. |
| 6 | **Sap Regeneration** | `34 Mana` · Instant · `4s` | Layers a rich `20s` Heal-over-Time on self or ally (stacks up to 2× with Mastery) and ticks extra healing during Star-Ash Squalls. |
| 10 | **Stinging Swarm** | `38 Mana` · `1.5s` · `8s` | Summons biting canopy hornets dealing heavy Poison/Nature DoT over `20s` and interrupting enemy casts once on initial impact. |
| 14 | **Spirit of the Wolf (SoW)** | `40 Mana` · `2.0s` · `30m` *(Buff)* | Iconic `+45%` overland movement speed blessing (castable on party; fades slowly inside combat unless specced). |
| 18 | **Ironbark Thorns** | `32 Mana` · Instant · `15s` | Coats self or ally in razor bark (`10m` buff): reflects strong physical/nature damage to every melee attacker and adds `+10%` AC. |
| 22 | **Wildshape: Frost-Bear / Wolf** | `30 Mana` · Instant · `10s` | Toggles beast form: **Frost-Bear** (`+45%` Armor/HP, melee swipe + interrupt roar) or **Timber Wolf** (`+35%` speed, stealthy scout). |
| 26 | **Harmony of the Wild** | `35 Mana` · `1.5s` · `10s` | Outdoor AoE Pacify (`10 m` radius): prevents nearby wild beasts and camp guards from assisting when pulling a single target. |
| 32 | **Befriend Wildkin** | `55 Mana` · `2.0s` · `15s` | **Charms** an animal or botanical creature (up to `PlayerLv + 1`) for `60s` to fight beside the Druid (shows clear duration halo). |
| 38 | **Star-Circle Portal / Succor** | `120 Mana` · `4.0s` / `2.0s` · `60s` | **Portal:** Teleports 1–4 players to any attuned Star-Circle continent-wide. **Succor:** Instant emergency evac to zone entrance! |
| 48 | **Gale-Burst & Monsoon** | `75 Mana` · `2.0s` · `20s` | Calls localized storm (`10 m`): knocks foes back (interrupts), deals Frost/Gale AoE damage, and cleanses *Ash-Choke* & Poisons from allies. |
| 60 | **Heartwood Awakening** | `110 Mana` · Instant · `90s` | Assumes towering **Heartwood Treant** form (`18s`): massive AoE party HoT, `+50%` *Ironbark Thorns* reflection, and instant *Sun-Sear* casts. |

### Specialization / Mastery Paths
1. **Canopy Warden (Wildshape Soloist):** Unlocks Bear-form *Maul* self-heal and *Canopy Great-Owl* cliff-glide, letting the Druid tank and solo Veteran bosses comfortably in melee.
2. **Sun-Caller (Caster/Root-Rot):** Adds a second solar DoT, prevents *Sun-Sear* from breaking *Grasping Vines* (`+40%` hold stability), and empowers *Gale-Burst* AoE nuking.
3. **Sap-Singer (Group Healer/Support):** Adds a direct instant burst bloom to *Sap Regeneration*, shares *Ironbark Thorns* party-wide, and doubles *Star-Circle* campfire regen bonuses.

---

## 6. Shaman

* **Identity & Tradition:** **Primal Sap / Ancestral Spirits** (*Korrath, Sylvara, Malakor*) · Premier Debuffer, Stat Buffer & Alchemist · **Primary Stats:** `RES`, `STR`
* **Resource & Proficiencies:** **Mana** + **HP Conversion (*Cannibalize*)**. **Armor:** Chain/Scale. **Weapons:** Spears, Clubs, Maces, Totems, Shields.
* **Solo Combat Loop:** Arguably Solvane's deadliest attrition soloist! Send your **Ancestral Spirit Wolf** in, open with **Malo** (strips resists) + **Turgur's Lethargy** (cuts enemy attack speed in half—turning terrifying yellow/orange bosses into sluggish punching bags!), layer **Venom-Curse**, keep **Ancestral Mend** ticking, and cycle **Cannibalize** to convert excess regenerated HP straight into endless Mana.
* **Small-Group (2–4 Player) Synergy:** Single-handedly multiplies a duo or 4-player group's power—**Turgur's Lethargy** slashes tank damage taken by `40–55%`, **Malo** ensures Wizard/Enchanter spells never resist, and **Primal Stat + Haste Totems** supercharge every melee ally.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Frost-Bite Lance** | `18 Mana` · `1.5s` · `0s` | Cold/Spirit projectile that chills target (`-20%` movement speed for `6s`) and marks them for Spirit Wolf leap damage. |
| 4 | **Turgur's Lethargy (Slow)** | `36 Mana` · `1.8s` · `8s` | Signature Shaman debuff: slows enemy melee & cast speed by **`35% → 55%`** (scales by level/Mastery) for `30s`. |
| 8 | **Ancestral Mend** | `34 Mana` · `1.5s` · `4s` | Instant initial burst heal followed by a sturdy `15s` ancestral HoT; synergizes directly with *Cannibalize*. |
| 10 | **Thunder-Totem Slam** | `45 Mana` · Instant · `16s` | Drops a spirit totem (`12 m`) pulsing a `2.0s` interrupt stagger + Cold/Lightning damage and restoring `6%` HP to allies nearby. |
| 12 | **Venom of the Mire** | `32 Mana` · `1.2s` · `6s` | High-efficiency Poison/Disease DoT (`24s`) that also reduces enemy healing received by `35%`. |
| 16 | **Call Spirit Wolf** | `60 Mana` · `3.0s` · `30s` | Summons a luminous ancestral wolf companion (`100%` persistent) that applies bleed, off-tanks adds, and intercepts casters. |
| 20 | **Cannibalize** | `10% Max HP` · `1.0s` · `8s` | Converts Shaman health directly into `14%` Max Mana—creating an exhilarating, perpetual mana engine when paired with HoTs. |
| 26 | **Malo (Hex of Ruin)** | `40 Mana` · `1.5s` · `10s` | Unresistable-base ancestral curse stripping `-45` Fire, Cold, Poison, Disease, and Arcane Resist from target for `45s`. |
| 32 | **Primal Focus & Haste** | `75 Mana` · `2.0s` · `30m` *(Buff)* | Party blessing boosting `STR` (`+24`) and granting `+25%` Melee Haste (+ optional **Shrink** toggle for Giantkin in tunnels!). |
| 38 | **Purge Blight & Venom** | `32 Mana` · Instant · `6s` | AoE `10 m` spiritual pulse removing Disease, Poison, and *Ash-Choke* from all party members and Spirit Wolf. |
| 52 | **Torpor of the Ancestors** | `95 Mana` · `1.8s` · `24s` | Massive high-efficiency HoT restoring `75%` Max HP over `12s` (briefly slows target movement by `20%`—classic EQ risk/reward!). |
| 60 | **Wrath of the Storm-Tusk** | `110 Mana` · Instant · `90s` | Unleashes a `15s` ancestral tempest: upgrades Spirit Wolf into a giant *Storm-Bear Avatar*, spreads *Slow* & *Venom* in `10 m`, and removes HP cost on *Cannibalize*. |

### Specialization / Mastery Paths
1. **Hex-Seer (Solo DoT/Debuff):** Amplifies *Venom of the Mire* & *Frost-Bite Lance* damage by `+30%`, adds a second Spirit Disease DoT, and increases *Turgur's Slow* to `55%` on solo targets.
2. **Spirit-Caller (Pet & Totem):** Turns *Call Spirit Wolf* into a true tanking *Spirit-Bear* option with cleave (no taunt: only the Earth Elemental taunts), and extends *Thunder-Totem* into a persistent healing/lightning turret.
3. **Blood-Alchemist (Group Healer/Buffer):** Removes the movement penalty on *Torpor*, shares `+15%` Alchemy potion efficacy with party members, and turns *Primal Haste* into a `35%` party Haste aura.

---

## 7. Ranger

* **Identity & Tradition:** **Primal Sap / Wilderness Craft** (*Sylvara, Korrath, Mirelle*) · Master Tracker, Archer & Twin-Blade Skirmisher · **Primary Stats:** `DEX`, `STR`, `RES`
* **Resource & Proficiencies:** **Mana** + **Focus** (bow shots & twin-blade strikes generate Focus for burst volleys). **Armor:** Chain/Scale. **Weapons:** Longbows, Recurves, Crossbows, Dual-Wield Swords/Axes/Daggers, Spears.
* **Solo Combat Loop:** Master of range control and wilderness tempo! Scout rare named targets zone-wide with **Master Tracking**, isolate a single mob with **Harmony** or **Briar-Snare**, open from `30 m` with **Flame-Fletched Shot** + **Piercing Volley**, leap back with **Wind-Vault** or step seamlessly into dual-wield **Predator's Flurry** when the target closes—popping **Weaponshield** (`100%` parry!) to laugh through a boss's enrage window while **Wild-Mend** tops off HP.
* **Small-Group (2–4 Player) Synergy:** Locates hidden named bosses & roaming rares via **Tracking**, provides reliable **Snare** & outdoor **Harmony** pulls, acts as an emergency off-tank peel with **Weaponshield**, and boosts party attack speed via **Gale-Quiver**.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Flame-Fletched Shot** | `15 Mana` · `1.0s` (moveable) · `4s` | Fires a primal fire-imbued arrow (`32 m`) dealing `165%` bow damage and generating `+15 Focus`; applies brief burn DoT. |
| 4 | **Briar-Snare** | `20 Mana` · Instant · `6s` | Shoots a thorny vine-arrow (`28 m`) slashing enemy movement speed by `55%` for `24s` (core solo kite & runner prevention). |
| 8 | **Predator's Flurry** | `30 Focus` · Instant · `6s` | Rapid twin-blade strike (`210%` melee dmg) that restores `8%` Max HP if the target is Snared or bleeding. |
| 10 | **Throat-Shot / Kick** | `15 Focus` · Instant · `10s` | Works at `28 m` (bow) OR melee: interrupts enemy spellcasting and silences target for `2.5s`. |
| 12 | **Master Tracking & Camouflage** | `15 Mana` · Instant · `10s` | **Track:** Directional compass radar revealing mobs/bosses/stealthers (`200 m`). **Camo:** Outdoor invisibility for scouting & ambush. |
| 20 | **Harmony of the Wild** | `30 Mana` · `1.5s` · `10s` | Outdoor AoE pacify (`10 m`) preventing nearby pack-mates from assisting on pull. |
| 24 | **Wind-Vault** | `20 Focus` · Instant · `16s` | Acrobatic `14 m` backward leap that breaks Roots/Snares on the Ranger and drops a `3s` Frost-Briar trap at departure point. |
| 30 | **Wild-Mend & Call of Flame** | `45 Mana` · `1.5s` · `12s` | Restores `28%` Max HP over `8s` and imbues Ranger's arrows & blades with Fire damage procs for `5m`. |
| 36 | **Piercing Volley** | `45 Focus` · `1.4s` · `14s` | Fires a sweeping cone of 5 arrows (`28 m`) hitting up to 4 foes, dealing bonus damage to targets above `70%` HP. |
| 44 | **Weaponshield** | `0 Res` · Instant · `90s` | Iconic survival mastery: **`100%` Parry** against all frontal melee attacks for `6s` (`+50%` counter-strike damage). |
| 52 | **Trueshot Discipline** | `50 Focus` · Instant · `60s` | `15s` sniper focus: `+40%` ranged damage, `+25%` Crit Chance, and arrows pierce `40%` of target Armor. |
| 60 | **Sylvara's Gale-Quiver** | `60 Mana` · Instant · `90s` | Plants a spirit-oak arrow standard (`15 m`, `18s`): grants party `+22%` Haste, `+15%` Movement Speed, and wind-trail bonus hits. |

### Specialization / Mastery Paths
1. **Horizon Sniper (Ranged Kiter):** Extends bow range to `38 m`, lets *Flame-Fletched Shot* be cast while sprinting, and adds a second charge to *Wind-Vault*.
2. **Stalker Twin-Blade (Melee Skirmisher):** Converts *Trueshot* into *Twin-Fang Frenzy*, increases melee evasion by `+12%`, and makes *Predator's Flurry* trigger bleed leech.
3. **Pack-Warden (Companion & Utility):** Summons a loyal **Frontier Lynx or Timber Hawk** companion (`70%` pet power) that holds threat during solo pulls and marks bosses for `+10%` party crit damage.

---

## 8. Rogue

* **Identity & Tradition:** **Pure Martial / Subterfuge & Venoms** (*Nyssara, Mirelle, Cinderwick & Valenport Guilds*) · Premier Burst DPS, Trap/Lock Master & Evasive Duelist · **Primary Stats:** `DEX`, `STR`
* **Resource & Proficiencies:** **Endurance** (`100` pool) + **Edge** (up to `5` combo points built by quick strikes & dodges, spent on lethal finishers; kept until spent, never fading after a fight). **Armor:** Leather. **Weapons:** Daggers, Stilettos, Short Swords, Throwing Knives, Light Crossbows.
* **Solo Combat Loop:** Classic EQ Rogues couldn't Backstab solo—**Solvane fixes this brilliantly without losing Rogue identity!** Open from **Hide + Sneak** with a massive **Backstab**, apply **Leeching & Crippling Venoms**, then use **Gouge** or **Shadow-Step Pivot** (instant teleport directly behind a stunned or staggered target!) to land genuine **solo Backstabs** mid-fight while **Evade & Feint** dodges heavy swings and **Crimson Flask** / **Leeching Venom** keeps HP high.
* **Small-Group (2–4 Player) Synergy:** Highest sustained melee DPS behind any tank (using **Evade** to stay zero-threat), mandatory stealth scout, unlocks secret vaults & disarms lethal clockwork traps in *Cinderwick Under-Vaults*, and drags corpses safely out of wiped rooms.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Quick-Stab** | `15 End` · Instant · `0s` | Fast off-hand/main-hand thrust (`120%` dmg) generating `+1 Edge` (`+2` on Crit). |
| 3 | **Backstab** | `25 End` · Instant · `6s` | Signature positional nuke (`310%` weapon dmg, guaranteed high crit bonus) usable from Stealth, behind target, OR after *Gouge*/*Pivot*. |
| 6 | **Hide & Sneak (Silent Veil)** | `0 End` · Instant · `4s` | Full stealth movement (can drag corpses, pick locks, disarm traps, and scout dungeons unseen; boosted in darkness/doused lanterns). |
| 9 | **Gouge & Throat-Cut** | `20 End` · Instant · `12s` | Interrupts enemy spellcasting and incapacitates target for `3.5s`—giving a solo Rogue a clean walk-behind **Backstab** window! |
| 12 | **Venom-Craft Coating** | `0 End` · `2.0s` · `30m` *(Coat)* | Coats blades in 1 of 3 active Rogue toxins: **Leeching** (heals Rogue `6%` HP per proc—core solo sustain), **Crippling** (`50%` Snare), or **Mind-Numb** (`+35%` enemy cast time). |
| 16 | **Pick Locks & Disarm Trap** | `0 End` · `2.0s` · `0s` | Unlocks sealed dungeon doors/chests and disables floor/clockwork traps (sabotaging Cinderwick Automata for `-25%` armor!). |
| 20 | **Evade & Feint** | `15 End` · Instant · `14s` | Sheds `40%` accumulated Threat in groups; **when solo**, grants `4s` of `+55%` Dodge and triggers free counter-stabs on every dodge. |
| 26 | **Shadow-Step Pivot** | `20 End` · Instant · `14s` | Instantly dashes `14 m` directly behind target's spine, enabling an immediate **Backstab** regardless of who holds aggro! |
| 32 | **Rupture Finisher** | `1–5 Edge` · Instant · `8s` | Consumes Edge to carve a deep arterial bleed (`16s`) that ticks `2×` faster when combined with active Venoms. |
| 40 | **Smoke-Bomb Vanish** | `30 End` · Instant · `90s` | Drops a blinding soot-cloud (`6 m`), cleanses Snares/Roots, drops combat aggro, and re-enters **Silent Veil** immediately for a fresh opener or safe escape. |
| 50 | **Crimson Flask** | `25 End` · Instant · `40s` | Drinks a private guild-distilled draught restoring `30%` Max HP + `40` Endurance over `6s` and cleansing 1 Poison/Bleed. |
| 60 | **Umbral Execution** | `5 Edge` · Instant · `45s` | Chains three lightning-fast shadow strikes from flanking angles (`460%` total weapon dmg), detonating all active Venom stacks for massive burst. |

### Specialization / Mastery Paths
1. **Velvet Duelist (Solo Swashbuckler):** Doubles *Evade & Feint* riposte damage, lowers *Shadow-Step Pivot* CD to `9s`, and lets *Crimson Flask* scale with Dexterity.
2. **Night-Venom Assassin (Poison/Bleed):** Allows **two** simultaneous *Venom-Craft Coatings* (e.g., *Leeching* + *Crippling* together!) and boosts *Rupture* crit damage by `+35%`.
3. **Sapper-Cutpurse (Utility/Tinker-Rogue):** Adds deployable *Caltrop Snare Traps*, *Flash-Powder AoE Blind*, and `+10%` salvage/chest quality bonus for the whole party.

---

## 9. Monk

* **Identity & Tradition:** **Martial Discipline / Inner Ki** (*Vaelor, Sylvara, Malakor* ascetics) · Premier Puller, Martial Striker & Avoidance Off-Tank · **Primary Stats:** `DEX`, `STR`
* **Resource & Proficiencies:** **Focus (Ki)** (`100` pool generated by basic strikes/parries, spent on martial techniques). **Armor:** Light Leather / Silk Gi (passive **Weight Discipline**: carrying `< 25` stone armor weight grants `+18%` Dodge & `+15%` Haste!). **Weapons:** Unarmed / Fist-Wraps, Quarterstaves, Tonfas, Shurikens (pulling).
* **Solo Combat Loop:** Fluid, kinetic martial artistry! Pull single foes cleanly using **Shuriken + Feign Death** splitting, chain **Tiger Claw → Eagle Strike → Flying Kick** to keep armor shredded and casters interrupted, heal mid-combat with zero-mana **Mend** (`35%` instant HP), and laugh through boss spikes with **Voiddance** (`85%` dodge/parry).
* **Small-Group (2–4 Player) Synergy:** Solvane's undisputed **Master Puller** (splits 5-mob rooms into calm 1-mob pulls via **Feign Death**), shatters skeletal (`ivory`/`bleached`) and Runic Golem defenses with crushing blunt damage, and emergency off-tanks seamlessly if the main tank drops.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Tiger Claw** | `+18 Ki` · Instant · `0s` | Rapid twin palm/knuckle strike dealing crushing blunt damage (`+20%` vs. Skeletons & Stone Golems) and building Ki. |
| 4 | **Flying Kick** | `25 Ki` · Instant · `6s` | Lunging acrobatic kick (`10 m` gap-close) dealing heavy blunt damage (`210%`) and applying `-15%` Armor Fracture for `10s`. |
| 7 | **Mend** | `20 Ki` · Instant · `35s` | Iconic zero-mana martial breath: instantly restores **`35%` Max HP** and clears minor stun/daze effects. |
| 10 | **Eagle Strike (Interrupt)** | `20 Ki` · Instant · `9s` | Precision throat/solar-plexus strike that interrupts spellcasting, silences for `2s`, and staggers enemy swing timer. |
| 14 | **Feign Death** | `0 Ki` · Instant · `15s` | Premier split-pulling tool (`96%` mastery success): drops instantly into motionless trance, wiping aggro to peel single targets out of dense rooms. |
| 18 | **Safe Fall & Wind-Step** | `15 Ki` · Instant · `18s` | Passive `80%` fall-damage immunity (leaping *Root-Maw* ledges!); active `6s` `+40%` sprint that phases cleanly through snares. |
| 24 | **Dragon Punch / Tail Rake** | `35 Ki` · Instant · `12s` | Spinning heavy uppercut (or Drakeborn tail-whip) dealing massive fiery/kinetic blunt burst + `2.0s` knockdown stun. |
| 30 | **Stonestance** | `30 Ki` · Instant · `45s` | Centers gravity for `10s`: reduces all incoming physical & spell damage by `45%` and grants knockback immunity (off-tank anchor). |
| 36 | **Whirlwind Palm** | `35 Ki` · Instant · `10s` | `360°` sweeping martial vortex hitting up to 4 surrounding foes, generating `+10 Ki` per enemy struck. |
| 44 | **Voiddance Discipline** | `40 Ki` · Instant · `90s` | `10s` transcendent evasion: grants **`+75%` Dodge & Parry** and turns every dodged blow into an automatic counter-strike. |
| 52 | **Purify Body** | `25 Ki` · Instant · `45s` | Expels all Poison, Disease/Blight, *Ash-Choke*, and Fear via inner chi breath while restoring `18%` HP over `6s`. |
| 60 | **Tempest of the Shattered Peak** | `60 Ki` · Instant · `75s` | Channels `3s` of blinding 6-strike martial fury (`520%` total blunt damage) ending in an `8 m` shockwave stun/interrupt. |

### Specialization / Mastery Paths
1. **Ironbark Ascetic (Solo Avoidance Tank):** Cuts *Mend* CD to `24s`, adds a `12%` damage-absorb shield after *Flying Kick*, and lets Monks tank full 4-player dungeon bosses comfortably.
2. **Tempest Striker (High-Haste DPS):** Boosts *Weight Discipline* Haste to `+25%`, causes *Dragon Punch* to ignite kinetic lightning chains, and resets *Flying Kick* on crits.
3. **Shadow-Crane Puller (Control & Utility):** Cuts *Feign Death* CD to `8s` (`99%` reliability), extends Shuriken pull range to `35 m`, and lets *Eagle Strike* apply a `30%` enemy attack-speed slow.

---

## 10. Bard

* **Identity & Tradition:** **Harmonic Resonance (Draws echoes of all 4 Traditions)** · Song-Weaver, Kiter & Ultimate Force Multiplier · **Primary Stats:** `DEX`, `STR`
* **Resource & Proficiencies:** **Mana** that pays for songs: each song costs a little to start and an upkeep every second while it plays (Arnd, 2026-12-09). Songs weave together via **Auto-Twist** (each pulses every `3s` while moving, attacking and firing instant **Crescendos**): out of a fight the Bard keeps about three, in a long fight the pool decides which stay, at most five. Use a song again to stop it. **Armor:** Chain (or light Plate at Lv 25+). **Weapons:** Rapiers, Short Swords, Spears, + **Instrument Focus Slot** (Lute, Drum, Brass Horn, Wind-Flute).
* **Solo Combat Loop:** Unbelievably fun and mobile! Toggle a 3-song twist of **Hymn of Restoration + Chant of Flame + Selo's Accelerando** (move faster than any monster while casting!), duel head-on with **Resonant Thrust** + **Vexing Chord** stuns, OR **Charm-Kite** outdoor camps by charming one mob to brawl another while your chords heal you and melt both.
* **Small-Group (2–4 Player) Synergy:** Solvane's single strongest force multiplier—**zero downtime** via **Cassindra's Mana Chorus**, fastest overland travel via **Selo's Accelerando**, emergency **AoE Mez (Lullaby)**, huge **Elemental Resist Chants** for *Frost-Thane* and *Vaelryx*, and **Melee/Spell Haste**.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Chant of Flame / Frost** *(Song)* | `Cadence` · Pulse `3s` | Offensive DoT melody pulsing Fire or Cold damage (`18 m`, usable while running!) and lowering enemy elemental resist `10%`. |
| 2 | **Hymn of Restoration** *(Song)* | `Cadence` · Pulse `3s` | Steady party Health Regeneration song (`2×` stronger out of combat / at Campfires; core solo sustain). |
| 5 | **Selo's Accelerando** *(Song)* | `Cadence` · Pulse `3s` | Iconic **`+55%` movement speed** melody (fastest foot speed in Solvane!) + snare suppression for the entire party. |
| 8 | **Resonant Thrust** *(Crescendo)* | `0 Res` · Instant · `6s` | Melee or `16 m` sonic lance dealing `160%` damage; scales `+20%` for each currently woven song (up to `+60%`). |
| 10 | **Vexing Chord** *(Crescendo)* | `0 Res` · Instant · `10s` | Sharp dissonant burst (`18 m`) interrupting spellcasting and stunning target for `2.0s` (+ removes 1 enemy buff). |
| 16 | **Anthem of Alacrity** *(Song)* | `Cadence` · Pulse `3s` | Grants party `+22%` Melee & Spell Haste and `+10%` Attack/Spell Power (boosted by Brass/String instrument). |
| 20 | **Cassindra's Mana Chorus** *(Song)* | `Cadence` · Pulse `3s` | Continuously pulses Mana & Endurance regeneration to all allies within `20 m` (eliminates group downtime). |
| 24 | **Kelin's Lullaby (AoE Mez)** *(Song)* | `Cadence` · Pulse `3s` | Mesmerizes up to 3 nearby enemies (`10 m`) for `12s` (breaks on damage; clear golden musical-note halo tells allies to hold AoE). |
| 28 | **Siren's Soliloquy (Charm)** | `0 Res` · `1.5s` · `18s` | Charms a target (`≤ PlayerLv + 1`) for `24s` to fight for the Bard—core solo camp-clearing and emergency CC tool. |
| 34 | **Psalm of the Four Veils** *(Song)* | `Cadence` · Pulse `3s` | Grants party **`+55` to all 6 Resistances** (Fire, Cold, Poison, Disease, Arcane, Shadow) and a minor elemental damage shield. |
| 42 | **Fading Memories** *(Crescendo)* | `0 Res` · Instant · `30s` | Instant stealth-sprint + **complete Threat wipe** for `6s`—fearless dungeon scouting, split-pulling, and emergency escape! |
| 60 | **Symphony of the Silver Concord** | `0 Res` · Instant · `90s` | For `15s`, ALL slotted songs pulse simultaneously at **`+50%` potency** and every party hit triggers bonus harmonic damage. |

### Specialization / Mastery Paths
1. **Blade-Dancer (Solo Melee/Duellist):** Lets Bard wear Plate from Lv 15, turns *Resonant Thrust* into a cleaving parry-strike, and grants `+25%` self-lifesteal during *Hymn of Restoration*.
2. **War-Chanter (Group Buffer/Healer):** Allows **4 simultaneous woven songs**, amplifies *Mana Chorus* and *Anthem of Alacrity* by `+25%`, and adds Fear immunity to *Psalm of the Four Veils*.
3. **Dirge-Weaver (Chant-Kiter & CC):** Extends *Chant of Flame/Frost* range to `28 m`, adds a 2nd Poison/Shadow Chant, and makes *Siren's Soliloquy* Charm last `40s` with higher stability.

---

## 11. Wizard

* **Identity & Tradition:** **Ley-Arcana** (*Mirelle, Solarius, Malakor*) · Premier Arcane Burst DPS & **Way-Spire Teleporter** · **Primary Stats:** `RES`, `STR`
* **Resource & Proficiencies:** **Mana** + **Ley-Charge** (3-stack harmonic resonance built by frost/lightning spells, detonated by fire/astral nukes for zero-resist crits; kept until spent, never fading after a fight, so a Wizard can carry a full charge into the next pull). **Armor:** Cloth. **Weapons:** Staves, Wands, Daggers, Ley-Compasses.
* **Solo Combat Loop:** Surgical, exhilarating arcane kiting and burst! Open with **Glacial Shackles** (Root + Chill), weave **Spark-Lance** to build 3 *Ley-Charges*, unleash a blistering **Sunstrike / Ice Comet** shatter-crit that obliterates half the mob's bar, absorb stray hits with **Rune of the Spire** (arcane shield), keep Mana overflowing via **Harvest of the Ley**, and **Blink** backward if anything breaks Root.
* **Small-Group (2–4 Player) Synergy:** Unrivaled burst to execute fleeing runners, burn Stage IV *Star-Ash Blooms*, and crush boss enrage phases; uses **Concussion** to drop threat cleanly; provides continent-spanning **Way-Spire Portals** and instant **Exodus (Evac)**.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Spark-Lance** | `18 Mana` · `1.3s` · `0s` | Crisp silver-cobalt arcane bolt (`34 m`); generates `+1 Ley-Charge` and has high base Crit Chance. |
| 3 | **Glacial Shackles** | `24 Mana` · `1.0s` · `8s` | **Roots** target in frost for `18s` and applies `50%` **Snare** for `20s` when Root breaks (core solo control). |
| 6 | **Rune of the Spire** | `35 Mana` · Instant · `16s` | Surrounds Wizard in a crisp geometric ley-barrier absorbing `26%` Max HP damage for `20s` (prevents cast pushback while active!). |
| 10 | **Arcane Counterspell** | `22 Mana` · Instant · `12s` | Instant `30 m` ley-snap interrupting enemy spellcasting and locking that spell school for `3s`. |
| 14 | **Sunstrike** | `48 Mana` · `2.2s` · `8s` | Heavy Fire nuke (`34 m`). Consuming `3 Ley-Charges` makes it **guaranteed Crit** and refunds `25%` Mana! |
| 18 | **Phase-Blink** | `25 Mana` · Instant · `18s` | Teleports Wizard `14 m` in movement direction, breaking Roots/Snares and leaving a `2s` freezing decoy behind. |
| 24 | **Harvest of the Ley** | `0 Mana` · `2.0s` · `45s` | Draws directly from Solvane's ley-meridians to restore **`28%` Max Mana** instantly (drastically cuts solo/group downtime). |
| 28 | **Concussion** | `20 Mana` · `0.8s` · `6s` | Low-damage arcane jolt that strips `35%` of Wizard's accumulated Threat from target (mandatory before big boss nukes!). |
| 34 | **Way-Spire Portal / Exodus** | `120 Mana` · `4.0s` / `1.5s` · `60s` | **Portal:** Teleports 1–4 allies to any attuned Way-Spire continent-wide. **Exodus:** Instant emergency party evac to zone safe spot! |
| 42 | **Ice Comet** | `78 Mana` · `2.8s` · `14s` | Iconic colossal glacial meteor (`34 m`): massive Cold single-target + `5 m` splash damage; deals `+35%` bonus damage to Snared/Rooted targets. |
| 50 | **Star-Ash Rain** | `70 Mana` · `2.0s` · `16s` | Calls 3 rhythmic waves of crystalline lunar fire (`8 m` radius) ideal for clearing linked packs and burn phases. |
| 60 | **Astral Fracture** | `3 Ley-Charges` · `2.0s` · `90s` | Tears open a hairline silver-cobalt rift: deals colossal unresistable Astral damage, resets *Harvest* & *Rune*, and grants `10s` of `+35%` Spell Haste. |

### Specialization / Mastery Paths
1. **Frost-Binder (Solo Kiter/Control):** Makes *Ice Comet* & *Spark-Lance* refresh *Glacial Shackles* Snare, adds a 2nd *Phase-Blink* charge, and boosts *Rune of the Spire* absorb by `+35%`.
2. **Pyre-Savant (Boss Execution Burst):** Maximizes *Sunstrike* & *Astral Fracture* crit multiplier (`2.15×`), ignites lingering blackbody burns, and lets *Concussion* grant `+15%` Crit on next cast.
3. **Spire-Archon (Sustained & Utility):** Cuts *Harvest of the Ley* CD to `30s`, shares a `10%` Mana-refund aura with party members when consuming *Ley-Charges*, and lets *Arcane Counterspell* steal enemy buffs.

---

## 12. Magician

* **Identity & Tradition:** **Ley-Arcana / The Four Elemental Veils** (*Flame, Tide, Gale, Stone*) · Elemental Summoner & Group Quartermaster · **Primary Stats:** `RES`, `STR`
* **Resource & Proficiencies:** **Mana**. **Armor:** Cloth. **Weapons:** Staves, Wands, Daggers, Elemental Focus Orbs.
* **Solo Combat Loop:** Effortlessly commanding! Summon the right **Elemental Pet** for the dungeon—**Earth** (durable root-tank for soloing Veteran bosses!), **Water** (backstabbing DPS), **Fire** (thorns-aura AoE clearer), or **Air** (invisible stunning caster-killer). Wrap your elemental in **Cinder-Mantle Damage Shield**, strip enemy resists with **Malaise**, mend your pet seamlessly with **Mend Elemental**, and rain **Elemental Bolt** volleys from safety.
* **Small-Group (2–4 Player) Synergy:** Brings an instant extra tank or DPS pet to any duo/trio, summons **Modulation Rods** (free mana crystals for healers!), conjures **Magic/Silver weapons** & **weightless bags**, layers huge **Damage Shields** on tanks, and saves hours via **Call of the Hero**.

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Summon Elemental (Earth / Fire / Air / Water)** | `65 Mana` · `3.0s` · `15s` | Calls 1 of 4 bespoke planar elementals (scales `100%` with Magician stats & Focus item): **Earth** (taunt + root), **Fire** (thorns + nuke), **Air** (stun + interrupt), **Water** (high melee DPS). |
| 2 | **Elemental Bolt** | `18 Mana` · `1.6s` · `0s` | Fires an elemental shard matching active pet's Veil (Earth=Physical/Crush, Fire=Fire, Air=Gale/Lightning, Water=Cold). |
| 5 | **Mend Elemental** | `28 Mana` · `1.4s` · `4s` | Restores `35%` of pet's Max HP and cleanses 1 Poison/Disease/Mez from the elemental (zero threat on Magician!). |
| 9 | **Cinder-Mantle (Damage Shield)** | `34 Mana` · Instant · `12s` | Envelops pet, self, or ally in blackbody embers (`10m`): sears melee attackers for strong Fire reflection damage. |
| 10 | **Gale-Snap (Interrupt)** | `24 Mana` · Instant · `12s` | Commands a sudden barometric pressure-ring (`28 m`) knocking target back slightly and interrupting spellcasting. |
| 14 | **Conjure Armaments & Provisions** | `45 Mana` · `2.5s` · `30s` | Summons temporary session-bound **Magic/Silver weapons** (for pet or allies vs. Wraiths!), **Quivers of Endless Arrows**, and **Modulation Rods** (consumable crystal converting `10%` HP into `18%` Mana for any party member). |
| 24 | **Malaise** | `36 Mana` · `1.5s` · `10s` | Weakens enemy against the Four Veils (`-40` Fire, Cold, Arcane, Poison Resist for `45s`, unresistable-base). |
| 30 | **Burnout (Pet Overdrive)** | `45 Mana` · `1.5s` · `30s` | Empowers active Elemental for `20s`: `+45%` Haste, `+25%` Armor/Damage, and taunts/stuns trigger `2×` faster. |
| 36 | **Rain of Molten Stone** | `62 Mana` · `2.0s` · `14s` | Drops 3 waves of Veil-of-Stone/Flame meteors (`8 m`) dealing heavy AoE damage without hitting Mezzed targets. |
| 44 | **Call of the Hero (CotH)** | `140 Mana` · `5.0s` · `60s` | Iconic dungeon logistics: teleports a willing party member from anywhere in the same zone directly to the Magician's camp! |
| 52 | **Elemental Bastion** | `55 Mana` · Instant · `60s` | Redirects `40%` of damage taken by the Magician onto their active Elemental for `10s` while granting both `30%` damage reduction. |
| 60 | **Prismatic Convergence** | `120 Mana` · `2.0s` · `120s` | Manifests a colossal **Avatar of the Four Veils** (`25s`) combining Earth taunt, Fire thorns, Air stuns, and Water flurry simultaneously. |

### Specialization / Mastery Paths
1. **Stone-Binder (Solo Pet Tank):** Supercharges **Earth Elemental** (`+35%` Max HP/AC, AoE quake-taunt) and makes *Mend Elemental* restore `10%` of Magician's own HP simultaneously.
2. **Veil-Shatterer (Nuker/Burn):** Boosts *Elemental Bolt* & *Rain of Molten Stone* crit damage, lets *Malaise* amplify pet elemental procs, and makes *Cinder-Mantle* explode on expiration.
3. **Quartermaster of the Spires (Group Utility):** Upgrades *Modulation Rods* with zero HP penalty, lets *Conjure Armaments* imbue allied weapons with elemental procs, and halves *Call of the Hero* cooldown.

---

## 13. Enchanter

* **Identity & Tradition:** **Ley-Arcana / Mind-Weave & Illusions** (*Mirelle, Nyssara, Sylvaris & Nyx-Vael Salons*) · Master Crowd Controller, Mana/Haste Engine & Diplomat · **Primary Stats:** `DEX`, `RES`, `STR`
* **Resource & Proficiencies:** **Mana**. **Armor:** Cloth. **Weapons:** Staves, Wands, Daggers, Scepters.
* **Solo Combat Loop:** High-IQ, thrilling mind-craft! Classic EQ Enchanters had to pray Charm didn't break—Solvane keeps that exhilarating **Charm-Solo** power (turn the room's meanest bruiser into your hasted pet!) AND provides a reliable **Mirror-Thrall** (conjured animated silver-blade construct) for Charm-immune Golem/Boss fights. Lock extra mobs with **Mesmerize**, strip Magic Resist with **Tashania**, shatter minds with **Mind-Fracture** + **Color Flux** AoE stun, and protect yourself with **Mirror-Skin Rune**.
* **Small-Group (2–4 Player) Synergy:** Turns a 2–4 player group into an unstoppable machine—**Clarity** doubles group mana pace, **Alacrity** gives the highest single-target **Melee Haste (`+45%`)** in Solvane, **Mesmerize** neutralizes 4-mob pulls effortlessly, and **Racial Illusions + Alliance** let hated races walk openly through rival capitals!

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Mind-Fracture** | `18 Mana` · `1.5s` · `0s` | Psychic lance dealing Arcane damage + lingering `12s` mental DoT; deals `+35%` bonus damage to targets affected by *Tashania* or *Stun*. |
| 3 | **Mesmerize (Mez)** | `28 Mana` · `1.4s` · `0s` | Iconic CC: locks enemy harmlessly in crystalline trance for `30s` (breaks on *any* damage; clear spiral rune halo warns allies). |
| 5 | **Summon Mirror-Thrall** | `55 Mana` · `2.5s` · `20s` | Conjures a persistent animated crystalline duelist (`80%` pet tank/DPS power) for reliable soloing against Charm-immune constructs & bosses. |
| 6 | **Mirror-Skin Rune** | `36 Mana` · Instant · `16s` | Coats Enchanter or ally in refractive mirror-glass absorbing `30%` Max HP damage for `25s` (crucial buffer for Charm breaks!). |
| 9 | **Color Flux (AoE Stun)** | `34 Mana` · `0.6s` · `12s` | Blinding `8 m` prismatic flash interrupting all nearby casts and stunning up to 4 foes for `3.0s` (instant Charm-break safety net!). |
| 16 | **Tashania** | `26 Mana` · `1.0s` · `6s` | Unresistable-base mind-hex slashing target's Magic/Arcane & Shadow Resist by **`-50`** (`60s`)—makes *Mez* and *Charm* rock-solid! |
| 20 | **Clarity (Breeze of the Loom)** | `65 Mana` · `2.0s` · `30m` *(Buff)* | Solvane's most coveted buff: boosts target/party Mana Regeneration by **`+45%`** (`+15%` Endurance/Focus regen for martials too!). |
| 24 | **Alacrity (Haste)** | `60 Mana` · `1.8s` · `20m` *(Buff)* | Premier Haste blessing granting **`+35% → +45%`** Melee & Pet Attack Speed (scales by level/Mastery). |
| 28 | **Dire Charm (Enthrall)** | `65 Mana` · `1.8s` · `10s` | Enslaves a non-boss creature (`≤ PlayerLv + 1`) for `90s` (`+25%` damage while Hasted!). Displays a clear `5s` warning chime before break. |
| 34 | **Racial Illusion & Alliance** | `30 Mana` · `1.5s` · `30m` | Transforms Enchanter (or party at Lv 46) into any of Solvane's **10 Peoples** + grants `+250` temporary Faction Diplomacy standing! |
| 44 | **Memory Blur** | `40 Mana` · `1.2s` · `18s` | Wipes enemy Threat memory cleanly (`85%` base; `100%` after *Mez*)—saves fleeing groups or resets solo Charm pets safely. |
| 60 | **Prismatic Echo** | `95 Mana` · Instant · `90s` | For `15s`, every spell cast by the Enchanter echoes at `50%` power, *Clarity* surges `3×` party-wide, and *Dire Charm* cannot break early. |

### Specialization / Mastery Paths
1. **Domination Savant (Charm Soloist):** Extends *Dire Charm* stability (`-60%` early break chance), lets Enchanter heal Charmed allies via *Mind-Fracture*, and empowers *Alacrity* on pets.
2. **Glass-Blade Duelist (Mirror-Thrall & Nuke):** Upgrades *Mirror-Thrall* into a true tanking *Astral Construct* and converts *Color Flux* + *Mind-Fracture* into high-crit psychic burst.
3. **Grand Weaver (Group Support/CC):** Upgrades *Mesmerize* with an AoE *Fascinate* option, boosts *Clarity* to `+60%` Mana regen, and lets *Mirror-Skin Rune* pulse onto all 4 allies.

---

## 14. Necromancer

* **Identity & Tradition:** **Shadow & Hollowing** (*Morvath, Nyssara, Malakor*) · Skeletal Master, DoT Sovereign & Corpse Summoner · **Primary Stats:** `RES`, `STR`
* **Resource & Proficiencies:** **Mana** + **HP Conversion (*Lich Form*)**. **Armor:** Cloth. **Weapons:** Scythes, Staves, Daggers, Bone Reliquaries.
* **Solo Combat Loop:** The classic king of solo dungeon conquest! Command a **multi-race anatomical skeletal minion** (`skeletal.ts` progressing across all 7 canonical bone palettes: `ivory` → `bleached` → `crypt` → `bog` → `charred` → `gilded` → `lich`!), toggle **Lich Form** for endless Mana regeneration, stack **Blood-Boil** + **Plague-Rot** DoTs, lock or **Fear-Kite** foes while your skeleton shreds them, offset Lich drain effortlessly with **Vampiric Lifetap**, and drop into **Feign Death** if a pull turns lethal.
* **Small-Group (2–4 Player) Synergy:** Melts high-HP bosses via massive sustained DoT stacks, locks undead wings via **Undead Mez/Charm**, funnels spare mana straight into healers via **Mana Twitch**, and rescues wiped groups with **`Summon Remains`**!

### Signature Ability Kit (Lv 1 → 60)

| Lv | Ability Name | Resource / Cast / CD | Mechanical Effect & Tactical Role |
| :---: | :--- | :--- | :--- |
| 1 | **Vampiric Lifetap** | `20 Mana` · `1.4s` · `0s` | Drains target's vitality for Shadow damage and heals the Necromancer for **`100%`** of damage dealt (offsets *Lich Form* effortlessly). |
| 3 | **Animate Bone-Servant** | `65 Mana` · `3.0s` · `15s` | Raises an anatomical racial skeleton (`skeletal.ts` palette upgrades with level up to glowing-ribcage `lich` champion!) with a weak hold on its foe (much less than the Earth Elemental's taunt) and DPS stances. |
| 6 | **Creeping Rot (Snare + DoT)** | `26 Mana` · `1.2s` · `6s` | Applies `55%` **Snare** + heavy Shadow/Disease DoT over `24s` (foundation of solo Fear-Kiting & runner control). |
| 10 | **Invoke Terror (Fear / Stun)** | `30 Mana` · `1.2s` · `10s` | Terrifies target (`16s` flee—pairs with *Snare* so they crawl slowly while DoTs & skeleton shred them!). Against Fear-immune bosses, inflicts a `2.0s` **interrupt stun**. |
| 14 | **Blood-Boil** | `38 Mana` · `1.6s` · `8s` | Blistering Fire/Shadow DoT (`24s`) that deals `+25%` bonus damage if target is already suffering from *Creeping Rot*. |
| 18 | **Lich Form (Dark Pact)** | `0 Mana` · Instant · `6s` *(Toggle)* | Iconic toggle: drains `2.5%` Max HP every `3s` to grant **`+85%` Mana Regeneration** and `+15%` Shadow Spell Power (visual skeletal/violet-vein shroud!). |
| 24 | **Feign Death** | `35 Mana` · Instant · `20s` | Collapses into motionless shadow-trance (`94%` success), wiping mob threat for solo split-pulling and dungeon survival. |
| 30 | **Dominate Hollowed** | `45 Mana` · `1.5s` · `10s` | **Undead Mez** (`35s`) OR **Undead Charm** (`90s`)—makes *Duskhollow Keep* and *Vault of the Pale Conclave* the Necromancer's personal playground. |
| 36 | **Mana Twitch (Covetous Transfer)** | `12% Max Mana` · `1.2s` · `8s` | Funnels `10%` Max Mana directly into an allied healer or caster (turning the Necromancer's *Lich* pool into a group mana battery!). |
| 42 | **Summon Remains** | `90 Mana` + Coffin-Shard · `4.0s` · `60s` | Pulls a fallen ally's (or own) Echo-Gravestone from anywhere in the same dungeon (or within 1 km in the open) straight to the Necromancer's feet for immediate looting/Rez. |
| 50 | **Plague of Morvath** | `75 Mana` · `1.8s` · `18s` | Virulent Shadow/Blight DoT that leaps to up to 3 nearby enemies (`8 m`) if the primary target dies while infected. |
| 60 | **Ossuary Apotheosis** | `100 Mana` · Instant · `90s` | For `18s`, raises 2 temporary skeletal spectral wraiths (`ivory`/`lich` VFX), doubles DoT tick speed, and makes *Vampiric Lifetap* heal both Necro & Pet. |

### Specialization / Mastery Paths
1. **Pale Ossuary Lord (Pet & Undead):** Evolves *Animate Bone-Servant* into an elite *Lich-Guard* or *Bone-Behemoth* (`+40%` pet HP/threat) and lets *Vampiric Lifetap* splash `50%` healing onto the pet.
2. **Plague-Weaver (Boss DoT Execution):** Allows all DoTs to Critically Strike, boosts *Blood-Boil* & *Plague of Morvath* duration/potency by `+30%`, and adds a bonus Poison DoT.
3. **Soul-Siphon (Group Support & Sustain):** Removes *Lich Form* HP drain while below `35%` HP, increases *Mana Twitch* efficiency to `1:1`, and lets *Vampiric Lifetap* pulse party-wide minor healing.

---

# Part III: The Loom-Forged Procedural Loot Engine

> *"No two blades drawn from the Loom sing the exact same pitch. One remembers the magma of Bel-Khaz; another remembers the frost-breath of the Crown. Learn to read the grain of steel, and the world itself will arm you."*
> — **Master Enchanter Vaelia Silverglen**, *Sylvaris Glass Mirror Salon*

---

## 3.1 Design Pillars: Why Procedural Beats Static Drop Tables

Classic static boss drop tables create two fatal problems in a 1–4 player RPG: **mindless 14-hour camp-squatting** for one fixed 4% drop, and **zero discovery excitement** once every guide spoils the exact best-in-slot checklist. Yet purely random "Diablo-soup" loot (where a Gnoll drops an *"Angelic Plasma Shotgun of the Whale"*) destroys world immersion.

**The Loom-Forged Procedural Loot Engine** solves both via four iron laws:

1. **World-Rooted Biasing, Never Random Soup:** Every drop pulls its **Material Tier**, **Affix Weights**, **Elemental Affinity**, and **Behavioral Aspect pool** from the biome, dungeon, and enemy lineage that dropped it. Fighting *charred* undead in *The Sunken Forge of Bel-Khaz* naturally produces high-Fire-Resist Deep-Iron and Cinder-infused gear; delving *The Root-Maw Abyss* rolls Primal Sap, Poison Resist, and Spore-leech aspects.
2. **Every Run Feels Fresh & Rewarding:** Even when soloing or farming a dungeon wing with 2–4 friends, each kill can roll exciting combinations of **Prefixes**, **Suffixes**, and build-shaping **Behavioral Aspects**—and unwanted gear feeds directly into **Salvage & Loom-Reforging**.
3. **Grounded Visual Prestige (100% Aligned with Ch. 05 §4.7.3):** Rarity reads first through **cultural metallurgy, leather tooling, woven silk trims, and bespoke silhouettes**—strictly enforcing Chapter 05's **`≤ 1.8×` HDR bloom ceiling** and zero mobile-game neon glows.
4. **Seeded Archetypes Preserve Iconic Lore Gear:** Named dungeon bosses (*Baron Aldric Vane*, *Runesmith Thorek*, *King Torvald*, *Vaelryx*) and the **14 Soulbound Class Epic Relics** are NOT exceptions bolted outside the engine—they are **Seeded Archetypes** inside it (locked lore base + guaranteed Signature Lore Aspect + procedurally rolled secondary affixes and visual patina variants!).

---

## 3.2 Equipment Slots, Base Archetypes & Cultural Material Tiers (`iLvl 1–65`)

### A. Character Paperdoll & Utility Slots (19 Total)

| Category | Slots | Base Archetypes | Core Mechanical Identity |
| :--- | :--- | :--- | :--- |
| **Weapons (3)** | `MainHand`, `OffHand` *(or `TwoHand`)*, `Ranged` *(bows, crossbows, thrown)* | **1H/2H Sword**, **1H/2H Axe**, **1H/2H Mace/Hammer**, **Spear/Polearm**, **Dagger/Stiletto**, **Fist-Wraps**, **Staff**, **Wand/Scepter**, **Longbow/Recurve/Crossbow** *(Ranged)* | Defines Base DPS, Swing Delay (`1.8s–3.8s`), Damage Type (*Slash / Pierce / Blunt*—e.g. Blunt `+20%` vs. Skeletons/Golems), and `Magic / Silver` tag. |
| **Shields (Off-Hand)** | `OffHand` | **Buckler** (high parry/dodge), **Kite Shield** (balanced AC/block), **Tower Shield** (max mitigation & Bash value) | Grants Block Chance (`10%–26%`), Block Value, and large flat Armor. |
| **4 Armor Weights (8)** | `Head`, `Shoulders`, `Chest`, `Wrists`, `Hands`, `Waist`, `Legs`, `Feet` | **Cloth** *(Arcane/Mana)*, **Leather** *(Dexterity/Stealth/Monk Weight)*, **Chain / Scale** *(Hybrid/Resist)*, **Plate** *(Max AC/Poise)* | `Chest` (`24%`), `Legs` (`18%`), `Head` (`14%`), `Shoulders` (`12%`), `Hands/Feet/Waist/Wrists` (`8%` each) share total Armor Budget cleanly. |
| **Jewelry & Cloak (5)** | `Neck`, `Ring1`, `Ring2`, `Trinket`, `Cloak` | **Amulet/Torc**, **Signet/Band**, **Reliquary/Charm**, **Weave Mantle / Pelt Cloak** | Stat-dense, high-resistance, and Behavioral Aspect carriers (`Cloak` integrates `costume.ts` & Dynamic Faction Heraldry). |
| **Light Source (1)** | `LightSource` | **Hand Torch** *(off-hand alt)*, **Cinderwick Oil Lantern** *(belt)*, **Alabaster Lightstone**, **Relic Censer** | Directly governs nocturnal visibility radius (`6 m → 22 m`), warmth in *Frozen Crown*, stealth trade-off (toggle douse!), and passive stats. |
| **Class Focus (1)** | `ClassFocus` | **Bard Instrument** *(Lute/Drum/Horn/Flute)*, **Ley-Compass**, **Elemental Focus Orb**, **Bone Reliquary**, **Primal Totem**, **Quiver / Venom Satchel** | Class-specific amplifier boosting pet scaling, song potency, venom charges, arrow speed, or spell focus. |
| **Mount Tack (1)** | `MountTack` | **Saddle & Bridle**, **War-Barding**, **Saddlebags** (`horse.ts` & Exotic Mount rigs) | Boosts overland speed (`+5%–15%`), daze/dismount immunity, carry slots, and mount biome resilience. |

> **Data (0.024):** The Class Focus slot is `class_focus` in the data; “Focus” alone is the Ranger and Monk resource (NAM-05).

> **Data (0.009):** `data/items.json` owns the slots, the 91 base archetypes (weapon delays and damage types, shield block and armour, light radius and fuel, stone weight) and the armour and weapon formulas; see `systems/LOOT.md`. The 19 slots are `MainHand`, `OffHand`, `Ranged`, 8 armour, `Neck`, 2 × `Ring`, `Trinket`, `Cloak`, `LightSource`, `ClassFocus`, `MountTack`. A hand torch is an off-hand item that also lights (the brighter of torch and light source counts); Bard instruments sit in `ClassFocus`.

### B. Six Cultural Material Tiers (`iLvl 1–65`)

Every generated item rolls a **Material Tier** matching its `iLvl` (biased by continent/faction). Materials supply intrinsic secondary flavor and dictate the PBR base shader:

| Tier | `iLvl` Band | Canonical Cultural Materials (Metal / Hide / Cloth / Wood) | Intrinsic Material Bonus | `Magic / Silver` Spectral Tag? |
| :---: | :---: | :--- | :--- | :---: |
| **Tier I** | `1–12` | **Frontier Iron** · **Boiled Frontier Hide** · **Rough Linen** · **Pinewood** | Baseline stats; rugged repairable frontier gear (`0.0` emissive). | No *(requires Silver Whetstone or Enchanter buff)* |
| **Tier II** | `13–24` | **Veridian Steel / Silvered Bronze** · **Dire-Wolf Leather** · **Sylvaris Wool** · **Heartwood** | `+5%` Armor/DPS; **Silvered** sub-rolls grant `+10%` vs. Hollowed Dead. | **Yes** (`iLvl ≥ 15` Uncommon+ or Silvered) |
| **Tier III** | `25–36` | **Bel-Khaz Deep-Iron** · **Bog-Drake Scale** · **Umbral Shadow-Silk** · **Ironbark** | `+8%` Elemental/Blight Resist bias; Dwarven & Under-Roots metallurgy. | **Yes** (Intrinsic) |
| **Tier IV** | `37–48` | **Solkara Obsidian-Bronze** · **Basilisk / Wyvern Hide** · **Conclave Astral-Silk** · **Rift-Ebony** | `+10%` Crit/Spell Power bias; volcanic obsidian & planar thread craft. | **Yes** (Intrinsic) |
| **Tier V** | `49–58` | **Stoneborn Runesteel** · **Frost-Wyrm Scale** · **Aurora-Woven Velvet** · **Glacier-Ashwood** | High dual-resistances (`Cold`/`Arcane`/`Fire`); Elder Kin bespoke geometry. | **Yes** (Intrinsic) |
| **Tier VI** | `59–65` | **Star-Ash Damascus** · **Elder Scalebound Plate** · **Outer-Veil Filigree** · **First-Canopy Heartwood** | Pinnacle v1.0 launch materials; enables **Heroic Over-Power (`Δ_gear`)** for Lv 60 solo apex victory. | **Yes** (Intrinsic + Planar Pierce) |

---

## 3.3 Five Rarity Tiers, Power Budgets & Visual Shader Rules

Every Loom-Forged item rolls one of **five canonical rarity tiers**, strictly adhering to **Chapter 05 §4.7.3's grounded PBR & HDR glow budgets**:

| Rarity Tier | UI Nameplate Color | Stat Budget Scalar | Prefix + Suffix Slots | Behavioral Aspect Slots | Typical Drop Source | Strict Visual & Emissive Shader Budget (Ch. 05 §4.7.3) |
| :--- | :--- | :---: | :---: | :---: | :--- | :--- |
| **1. Common** | Ash-White `#D8D4CC` | `1.00×` | `0–1` *(minor)* | `0` | Frontier vendors, trash mobs, basic crafting | **Tier 1 (`0.0` emissive, 0 particles):** Honest iron, gambeson, oiled leather, mud/soot wear. |
| **2. Uncommon** | Moss-Green `#6FB56E` | `1.14×` | `1 Prefix + 1 Suffix` *(2)* | `0` | Standard mobs, dungeon trash, artisan craft | **Tier 1 (`0.0` emissive, 0 particles):** Cleaner steel, dyed trims, embossed leather, polished bronze fittings. |
| **3. Rare** | Spire-Blue `#5D9CEC` | `1.28×` | `2 + 1` or `1 + 2` *(3)* | `0–1` *(35% chance)* | Veterans, dungeon chests, named camps, masterwork craft | **Tier 2 (`0.0–0.15×` pre-bloom sheen):** Fluted high-carbon steel, inlaid silver scrollwork, quiet pre-bloom sheen strictly on etched runes or mounted gems; **0 particle trails**. |
| **4. Exquisite** | Amethyst-Gold `#B37FEB` | `1.42×` | `2 Prefix + 2 Suffix` *(4)* | **`1` Guaranteed** | Dungeon Bosses, rare named spawns, Loom-Reforged masterworks | **Tier 3 (`≤ 1.2×` HDR cap, max `12–20` micro-particles/sec):** Bespoke sculpted silhouettes (dragon-scale pauldrons, carved obsidian helms); subtle frost vapor, cooling ember cracks inside dark iron, or quiet planar refraction in blade fullers. |
| **5. Mythic *(Star-Forged)*** | Solar-Amber `#E6A832` | `1.58×` | `2 Prefix + 2 Suffix` + `1 Signature` *(5)* | **`1` Signature Lore Aspect + `1` Loom-Socket** | Apex Sovereigns (*Torvald*, *Vaelryx*, *Malveron*), Outer Veils, **14 Soulbound Class Epic Relics** | **Tier 4 (`≤ 1.8×` HDR bloom ceiling, local GI `radius ≤ 2.5 m`):** Iconic star-forged Damascus, seasonal budding heartwood, or fractured lunar crystal. Strictly **physical & diegetic** micro-VFX (orbiting Star-Ash flecks, real heat-shimmer, soft `2600K`/`6800K` gauntlet light)—never blows out faces or telegraphs. |

> **Stat Budget Allocation Formula:** `ItemPowerBudget(iLvl, Rarity) = round((12 + 2.65 * iLvl + 0.032 * iLvl^2) * RarityScalar * SlotWeight)`. Every Prefix and Suffix draws deterministically from this shared budget so an Exquisite `iLvl 35` chestplate can never accidentally roll weaker than an Uncommon `iLvl 38` drop, while still allowing exciting high/low roll spreads (`0.92×` to `1.08×` craft-quality variance).
>
> **Data (0.009):** `data/items.json` and `data/loot.json` own these numbers; see `systems/LOOT.md`. Dropped items roll craft quality `0.96×–1.04×`, artisan shells `1.04×–1.08×`; with those ranges the Exquisite-35-vs-Uncommon-38 promise holds from iLvl 35 up (pinned), while below 35 three levels outweigh a rarity step on purpose. Seeded Mythics count their two locked lore lines as the fixed prefix and suffix, so "2 Prefix + 2 Suffix + 1 Signature" and §3.7's "2 procedural secondary affixes" describe the same item.

---

## 3.4 Prefix & Suffix Affix Families + Behavioral Aspects (Procs)

### A. Prefix Families (Identity & Core Power)

| Prefix Family | Example Prefix Tokens | Primary Stat Payload |
| :--- | :--- | :--- |
| **Martial Might** | *Ironbound, Cleaving, Warlord's, Titan-Struck, Crag-Forged* | Flat Weapon DPS / Attack Power, `STR`, Armor Penetration |
| **Skirmisher Finesse** | *Swift, Whispering, Shadow-Edged, Gale-Fletched, Razor* | Melee/Ranged Haste, Physical Crit Chance, `DEX`, Dodge |
| **Bastion Bulwark** | *Stalwart, Bastion, Granite, Unyielding, Shield-Sworn* | Bonus Armor (`AC`), Max HP, `STR`, Block Value, Poise |
| **Ley & Veil Arcana** | *Astral, Ley-Woven, Star-Touched, Prismatic, Runic* | Spell Power, Spell Crit, `RES`, Mana Pool, Spell Haste |
| **Sacred & Primal Grace** | *Dawn-Blessed, Hearth-Lit, Living-Sap, Ancestral, Verdant* | Healing Power, `RES`, Mana Regen/5s, Undead/Blight Bonus |
| **Dread & Siphon** | *Hollowed, Veiled, Blood-Drinker's, Night-Veined, Ashen* | Shadow/DoT Power, Lifesteal %, `RES`, Threat or Pet Power |

### B. Suffix Families (Specialization, Resists & Utility)

| Suffix Family | Example Suffix Tokens | Secondary Stat Payload |
| :--- | :--- | :--- |
| **Dual Attributes** | *of the Bear (`STR`), of the Lynx (`DEX`), of the Owl (`RES`), of the Wolf and the Boar (`STR/DEX`), of the Stag (`STR/RES`), of the Raven and the Sovereign (`DEX/RES`)* | Pure or paired primary attributes for clean class itemization |
| **Elemental & Planar Wards** | *of the Hearth (`Fire Res`), of the Glacier (`Cold Res`), of Silver-Moss (`Disease/Blight Res`), of Venom-Ward (`Poison Res`), of the Mirror (`Arcane Res`), of Dusk-Guard (`Shadow Res`)* | High targeted Resistance (`+12` to `+48` by `iLvl`)—essential for preparing solo/small-group dungeon pushes! |
| **Sustain & Recovery** | *of Renewal, of the Campfire, of Clarity, of Second Wind* | In-combat HP/Mana/Endurance Regen, `+10%` Bandage/Potion efficacy |
| **Tactical Edge** | *of Keen Sight, of Silent Steps, of the Tracker, of Haste* | Night-vision radius, Stealth margin, Movement Speed (`+3–8%`), Interrupt bonus |

### C. Procedural Behavioral Aspects (Build-Defining Procs)

Rare (`35%`), Exquisite (`100%`), and Mythic (`Signature + Socket`) items roll **Behavioral Aspects**—tactile combat behaviors gated by fair **Internal Cooldowns (`ICD`)** so they spark thrilling build synergies without breaking math:

| Aspect Name | Category | Tradition / Biome Affinity | Mechanical Effect (`ICD` Gated) |
| :--- | :--- | :--- | :--- |
| **Cinder-Veil Ignition** | Offensive | Veil of Flame / Bel-Khaz / Solkara | Weapon/spell crits sear the target with blackbody fire (`45%` AP/SP over `6s`) and lower Fire Resist by `15`. (`10s ICD`) |
| **Glacial Rime-Shatter** | Offensive | Frozen Crown / Frost-Thane | Hitting a Snared, Rooted, or Slowed foe triggers a burst of razor ice dealing bonus Cold damage (`+25%` vs. Stunned). (`8s ICD`) |
| **Silver-Dawn Exorcism** | Offensive | Veridia / Solarius / Duskhollow | Strikes against *Hollowed Dead* or *Ashen Blight* pulse a `6 m` `3400K` solar flare dealing bonus radiant damage & micro-stagger. (`12s ICD`) |
| **Spore-Maw Leech** | Sustain | Root-Maw Abyss / Sylvan | DoT ticks and melee hits have a `15%` chance to sprout bioluminescent sap, restoring `5%` Max HP & Mana. (`12s ICD`) |
| **Loom-Echo Resonance** | Caster/Bard | Vault of Pale Conclave / Ley-Arcana | Casting a spell or Crescendo has a `12%` chance to echo at `40%` potency for zero mana and zero extra threat. (`15s ICD`) |
| **Aegis of the Ironspine** | Defensive | Khaz-Dûrn / Bel-Khaz / Tanks | Dropping below `45%` HP automatically raises a runic granite barrier absorbing `18%` Max HP for `8s`. (`45s ICD`) |
| **Dusk-Vein Siphon** | Defensive/Solo | Nyx-Vael / Umbral / Shadow | Parrying, dodging, or landing an interrupt drains `6%` of the enemy's remaining cast/swing momentum into self-healing. (`10s ICD`) |
| **Clockwork Overdrive** | Utility/Haste | Cinderwick Under-Vaults / Goblin | Landing 3 consecutive hits vents pressurized steam granting `+18%` Haste and `+10%` Move Speed for `6s`. (`20s ICD`) |
| **Serpent-Fang Venom** | Offensive/Control | Ziggurat of Shattered Fang | Applies a stacking `25%` Snare + Poison DoT; at 3 stacks, briefly silences enemy casters for `1.5s`. (`14s ICD`) |
| **Silver-Beak Filter** | Defensive/Blight | Blighted Abbey / Order of Silver Beak | Automatically neutralizes the first *Ash-Choke* or Disease/Blight stack every `18s` and heals `4%` HP when cleansed. (`18s ICD`) |
| **Alpha's Pack-Howl** | Pet/Summoner | Gnollcrag / Emerald Reach | Your active Pet, Charmed Ally, or Skeleton gains `+20%` Haste and `15%` lifesteal for `8s` whenever you crit. (`18s ICD`) |
| **Star-Ash Refraction** | Endgame/Planar | Outer Veils / Sky-Roost | Refracts `20%` of incoming magical damage into a `6s` offensive Arcane/Elemental empowerment buff. (`20s ICD`) |

---

## 3.5 Biome & Faction Drop Biasing Matrix

When a creature falls or a chest opens, the engine builds a **`BiomeLootBias` profile** from the Zone + Enemy Lineage (`weight multiplier 1.5×–3.0×`), ensuring loot always tells the story of where you won it:

| Region / Dungeon / Threat Lineage | Material Bias | Weighted Prefixes (`2.0×`) | Weighted Suffixes (`2.5×`) | Signature Aspect Pool (`3.0×`) | Visual Shader / Motif Cue |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Veridia** *(Gnollcrag Warrens, Frontier)* | Frontier Iron, Veridian Steel, Dire-Wolf Hide | Martial Might, Bastion Bulwark, Skirmisher | Dual Attributes (`Bear/Wolf`), Campfire Sustain | *Alpha's Pack-Howl*, *Silver-Dawn Exorcism* | Riveted pine-keep iron, braided wolf-pelt trim, clean warm brass. |
| **Emerald Reach** *(Sylvaris, Vael-Root)* | Heartwood, Ironbark, Living-Leaf Leather, Sylvaris Wool | Sacred & Primal Grace, Skirmisher Finesse | Keen Sight, Renewal, Silent Steps | *Spore-Maw Leech*, *Alpha's Pack-Howl* | Alabaster filigree, bark-textured matte guards, living leaf clasps. |
| **The Under-Roots** *(Root-Maw Abyss, Nyx-Vael)* | Umbral Shadow-Silk, Bog-Drake Scale, Basalt | Dread & Siphon, Ley Arcana | `Poison Res`, `Shadow Res`, Silent Steps | *Dusk-Vein Siphon*, *Spore-Maw Leech* | Polished purple-black slate, recessed violet vein inlays (`≤ 0.15×`). |
| **Ironspine / Sunken Forge of Bel-Khaz** | Bel-Khaz Deep-Iron, Runic Bronze | Bastion Bulwark, Martial Might | **`Fire Res`**, `STR`, Armor Pen | *Cinder-Veil Ignition*, *Aegis of the Ironspine* | Hammered magma-darkened iron, Dwarven rune-channels, cooling coal fissures. |
| **Ashen Archipelago** *(Cinderwick, Ziggurat)* | Solkara Obsidian-Bronze, Brass, Wyvern/Basilisk Hide | Skirmisher, Dread & Siphon, Ley Arcana | **`Poison Res`**, **`Fire Res`**, Haste | *Clockwork Overdrive*, *Serpent-Fang Venom* | Riveted Cinderwick brass gauges, stepped bronze drake-scales, emerald inlays. |
| **The Frozen Crown** *(Frost-Thane, Sky-Roost)* | Stoneborn Runesteel, Frost-Wyrm Scale, Glacier-Ashwood | Bastion Bulwark, Martial Might, Sacred Grace | **`Cold Res`**, **`Arcane Res`**, Max HP | *Glacial Rime-Shatter*, *Aegis of the Ironspine* | Frost-dusted rune steel, pale mammoth-ivory fittings, crystalline facets. |
| **Hollowed Dead** *(Duskhollow Keep, 7 Palettes)* | Silvered Steel, Crypt-Bone, Gilded Bronze | Dread & Siphon, Sacred Grace (purified drops) | **`Shadow Res`**, `Disease Res`, Undead Bane | *Silver-Dawn Exorcism*, *Dusk-Vein Siphon* | Weathered ossuary lacquer (`ivory`/`crypt`/`gilded`/`lich` palette accents). |
| **Ashen Blight & Silver Beak** *(Abbey of Saint Veyn)* | Waxed Plague-Leather, Consecrated Brass, Ash-Iron | Sacred Grace, Dread & Siphon | **`Disease/Blight Res`**, Sustain/Alchemy | *Silver-Beak Filter*, *Silver-Dawn Exorcism* | Oiled dark leather, hammered silver-beak rivets, warm `2600K` lantern cages. |
| **Shattered Conclave & Outer Veils** *(Pale Conclave, Veil-Gates)* | Conclave Astral-Silk, Star-Ash Damascus, Lunar Crystal | Ley & Veil Arcana, Sovereign | **`Arcane Res`**, **`Shadow Res`**, Spell Crit | *Loom-Echo Resonance*, *Star-Ash Refraction* | Hairline silver-cobalt lattice geometry (`#8BB8F0`), subtle lunar refraction (`≤ 1.8×` HDR). |

---

## 3.6 Procedural Naming Grammar & 10 Vivid Generated Examples

### Naming Grammar Rules
1. **Common:** `[Material] [Base Archetype]` *(e.g., `Frontier Iron Short Sword`)*
2. **Uncommon:** `[Prefix] [Material] [Base Archetype] [of Suffix]` *(e.g., `Stalwart Veridian Steel Kite Shield of the Bear`)*
3. **Rare:** `[Prefix] [Cultural/Material] [Base Archetype] [of Suffix]` *(adds Aspect badge if rolled)*
4. **Exquisite and random Mythic:** same as Rare; the aspect shows as a badge, not in the name *(as in samples 5–8)*.
5. **Seeded Archetype:** `[Canonical Proper Name] [of Procedural Suffix]` *(e.g., `Vane's Moon-Touched Claymore of the Glacier`)*.

> **Data (0.009):** the roller (`rules/src/loot.rs`) builds names with exactly these rules. The stat numbers of the samples below are illustrative and larger than the budget formula gives (about twice); `loot-sim --item <base> --rarity <r> --ilvl <n> --region <id>` shows what the game really rolls.

### 10 Sample Generated Items Across Levels, Biomes & Rarities

1. **`Frontier Iron Hand-Axe`** *(Lv 6 · Common · iLvl 6 · Veridia / Pineward March)*
   * **Slot:** 1H Axe (Slash) · `14.5 DPS` (`2.2s` delay) · `+2 STR`
   * **Visual:** Honest dark forged iron with pine haft and rawhide wrap (`0.0` emissive).

2. **`Silvered Veridian Steel Dirk of the Wolf`** *(Lv 15 · Uncommon · iLvl 16 · Duskhollow Courtyard)*
   * **Slot:** 1H Dagger (Pierce) · `24.8 DPS` (`1.8s` delay) · **Tag:** `Magic / Silver` (`+10%` vs. Hollowed Dead)
   * **Stats:** `+6 DEX`, `+5 STR`, `+8 Shadow Res`
   * **Visual:** Clean brushed silver-alloy blade reflecting torchlight crisply (`0.0` emissive).

3. **`Ironmaw's Jagged Greatsword of Renewal`** *(Lv 16 · Rare Seeded Boss Drop · iLvl 18 · War-Chief Ironmaw, Gnollcrag Warrens)*
   * **Slot:** 2H Sword (Slash) · `36.4 DPS` (`3.4s` delay) · **Tag:** `Magic`
   * **Stats:** `+20 STR`, `+14` Attack Power, `+4 HP/5s` *(Procedural Suffix: of Renewal)*
   * **Seeded Aspect — *Redjaw Pack-Cleave*:** *Sundering Cleave* and melee crits restore `5%` Endurance and trigger a minor bleed (`10s ICD`).
   * **Visual:** Scarred Silver Concord greatsword notched along the spine with bound wolf-fang pommel (`0.08×` subtle etched fuller sheen).

4. **`Stalwart Bel-Khaz Deep-Iron Helm of the Hearth`** *(Lv 28 · Rare · iLvl 29 · The Sunken Forge of Bel-Khaz)*
   * **Slot:** Head (Plate) · `148 AC`
   * **Stats:** `+24 STR`, `+34 Fire Res`, `+6%` Stun Poise
   * **Aspect — *Aegis of the Ironspine*:** Dropping below `45%` HP raises an `18%` Max HP granite absorb barrier (`45s ICD`).
   * **Visual:** Forged basalt-dark Dwarven barbute with inlaid hammered copper runes (`0.12×` pre-bloom rune glow).

5. **`Cinder-Filter Waxed Coat of Silver-Moss`** *(Lv 32 · Exquisite · iLvl 34 · The Blighted Abbey of Saint Veyn)*
   * **Slot:** Chest (Leather) · `212 AC` · Weight: `6.5` stone *(Monk/Rogue/Druid friendly)*
   * **Stats:** `+18 DEX`, `+16 RES`, `+15 STR`, `+42 Disease/Blight Res`, `+12%` Potion Efficacy
   * **Aspect — *Silver-Beak Filter*:** Neutralizes 1 *Ash-Choke* or Blight stack every `18s`, healing `4%` HP.
   * **Visual:** Oiled soot-black Plague-Doctor trenchcoat with riveted brass herbal canisters and weathered moss-green lining (`0.25×` warm amber belt-clasp glint).

6. **`Whispering Umbral Silk Cowl of the Sovereign`** *(Lv 36 · Exquisite · iLvl 37 · The Root-Maw Abyss)*
   * **Slot:** Head (Cloth) · `86 AC`
   * **Stats:** `+41 RES`, `+14 STR`, `+28 Shadow Res`, `+6%` Spell Haste
   * **Aspect — *Dusk-Vein Siphon*:** Landing an interrupt or Mez/Charm break restores `6%` HP & Mana (`10s ICD`).
   * **Visual:** Sleek Nyx-Vael charcoal-plum hood traced with faint violet subdermal-style silk embroidery (`0.65×` quiet vein sheen, zero neon bloom).

7. **`Tinker-Forged Brass Pressure-Lantern of Keen Sight`** *(Lv 38 · Exquisite · iLvl 39 · Cinderwick Under-Vaults)*
   * **Slot:** `LightSource` (Belt-Clipped — Hands-Free!)
   * **Stats:** `+16 DEX`, `+14 STR`, `+18 m` Warm `2600K` Light Radius, `+22 Fire Res`, `+8%` Trap/Stealth Detection *(Toggleable shutter for stealth!)*
   * **Aspect — *Clockwork Overdrive*:** 3 consecutive hits vent micro-steam granting `+18%` Haste for `6s` (`20s ICD`).
   * **Visual:** Articulated brass-and-quartz pressure lantern with tiny spinning gears and warm flickering lamp light (`≤ 1.0×` HDR glass lens).

8. **`Rift-Ebony Resonant Lute of the Mirror`** *(Lv 46 · Exquisite · iLvl 48 · Ziggurat of the Shattered Fang)*
   * **Slot:** `ClassFocus` (Bard String Instrument)
   * **Stats:** `+26 RES`, `+20 STR`, `+22%` String/Healing Song Potency, `+38 Arcane Res`, `+24 Poison Res`
   * **Aspect — *Serpent-Fang Venom*:** *Resonant Thrust* and offensive Chants apply stacking Poison + `25%` Snare (`14s ICD`).
   * **Visual:** Carved volcanic ebony bowl inlaid with emerald jade serpent-scales (`0.85×` localized jade refraction).

9. **`Crown of the Frost-Thane of Clarity`** *(Lv 58 · Mythic Seeded Boss Drop · iLvl 61 · King Torvald, Hall of the Frost-Thane)*
   * **Slot:** Head (Plate) · `362 AC`
   * **Stats:** `+62 STR`, `+22 RES`, `+48 Cold Res`, `+18 Mana/End Regen` *(Procedural Suffix: of Clarity)*
   * **Signature Lore Aspect — *Jotun's Unyielding Poise*:** Grants Knockback immunity; blocking or taking a boss cleave triggers *Glacial Rime-Shatter* AoE frost nova (`12s ICD`).
   * **Loom-Socket:** `1 Open Aspect Imprint Slot`
   * **Visual:** Sculpted glacial Runesteel circlet with faceted frost-crystals and curling physical cold vapor (`≤ 1.4×` HDR cap, `14` micro-particles/sec).

10. **`Vaelryx's Pale-Crowned Longbow of Star-Ash`** *(Lv 60 · Mythic Seeded Sovereign Drop · iLvl 64 · Vaelryx the Pale-Crowned, Sky-Roost of Vaelryx)*
    * **Slot:** Ranged Longbow (Pierce) · `118.5 DPS` (`2.6s` delay) · **Tag:** `Magic / Planar Pierce`
    * **Stats:** `+38 DEX`, `+28 STR`, `+24 RES`, `+8%` Crit Chance, `+40 Cold Res`, `+30 Arcane Res`
    * **Signature Lore Aspect — *Tempest of the Pale Crown*:** Bow crits call down a hairline silver-cobalt lunar fleck dealing bonus Astral damage and resetting *Wind-Vault* CD by `4s` (`10s ICD`).
    * **Loom-Socket:** `1 Open Aspect Imprint Slot`
    * **Visual:** Dragon-rib and Star-Ash Damascus recurve trailing faint orbiting lunar motes and casting a soft `6800K` moonlight glint on the archer's gauntlets (`≤ 1.75×` HDR ceiling, `2.0 m` local GI).

---

## 3.7 Named Bosses & Soulbound Class Relics (*Seeded Archetypes*)

To deliver both **memorable EverQuest trophy prestige** and **procedural replayability**, every named boss drop and every Class Epic Relic uses the **Seeded Archetype** model:

* **Locked Core (100% Consistent Lore Identity):** Canonical Proper Name, bespoke 3D mesh/material, Base Slot/Archetype, guaranteed **Signature Lore Aspect**, and fixed `iLvl` tier.
* **Procedural Horizon (Replayable Excitement):** `2` secondary affix slots *(on Mythics; fewer on Rare and Exquisite seeded drops, see `data/loot.json` → `seeded_items`)* roll dynamically from a curated thematic pool (e.g., *Baron Aldric Vane's Moon-Touched Claymore* might roll `of Shadow-Ward` for tanking or `of the Wolf` for solo DPS), plus a **Visual Patina Seed** (subtle alloy tint, gem hue, or wrap color) and `1` customizable **Loom-Socket** on Mythics!

### The 14 Soulbound Class Epic Relics (v1.0 Solo / 1–4 Player Mythic Archetypes)

In v1.0, every **Soulbound Class Epic Relic** (`iLvl 63–65 Mythic`, canonical names aligned with Ch. 04 §4.12) is earned through a multi-zone **Level 45–60 Class Epic Questline** completely finishable solo (at Lv 60 w/ prep) or with 2–4 friends:

| Class | Canonical Soulbound Relic | Slot / Base | Guaranteed Signature Lore Aspect (`Loom-Socket + 2 Procedural Secondary Rolls`) |
| :--- | :--- | :--- | :--- |
| **Warrior** | ***Twin Blades of the Mountain-Heart*** | 1H Paired / 2H Stance-Shift | **Heart of the Ironspine:** Toggle seamlessly between *Bulwark Parry* (`+15%` Mit) and *Titan Cleave* (`+18%` Haste); *Vanguard Riposte* triggers seismic AoE shockwave. |
| **Paladin** | ***Dawnbreaker, Greatblade of the Unshattered*** | 2H Greatsword | **Unshattered Dawn:** *Sun-Lance Smite* pulses an `8 m` Undead Bane wave and reduces *Ward of Courage* CD by `15s` (`2600K` physical sun-motes). |
| **Shadowknight** | ***Mourning-Fang, Greatsword of Duskhollow*** | 2H Runeblade | **Feast of the Hollow:** *Siphon Strike* & *Soul-Rend* splash `35%` of lifetap healing onto all party members (or `100%` onto Bone-Vanguard when solo). |
| **Cleric** | ***Censer of the Unbroken Dawn*** | 1H Mace / Relic Censer | **Mercy Without Price:** Grants a `5m` CD zero-mana, instant-cast **96% Resurrection**; *Solar Bolt* refreshes *Aegis Ward* by `2s`. |
| **Druid** | ***Heartbranch of the First Canopy*** | 2H Living Staff | **Turning of the Seasons:** Blooms dynamically with cast school; invokes localized *Sun-Break* clearing *Star-Ash Squalls* and boosting *Sap Regen* by `+35%`. |
| **Shaman** | ***Totem-Spear of the Spirit-Tusk*** | 2H / 1H Spear-Totem | **Ancestral Weight:** *Turgur's Lethargy* splashes to 2 nearby foes (`+10%` Slow cap) and automatically cleanses 1 Blight/Poison on Spirit Wolf. |
| **Ranger** | ***Wind-String & Briar-Fang*** | Paired Longbow + 1H Blade | **Gale of Sylvara:** Bow & blade crits leave luminous air-shear trails granting party `+12%` Haste (`8s`) and extending *Briar-Snare* duration. |
| **Rogue** | ***Vein-Slicer of the Deep Umbral*** | 1H Crystalline Dirk | **Shadow-Vein Ambush:** *Shadow-Step Pivot* guarantees a Critical **Backstab** and coats the blade in an instant unresistable *Lethal Venom* stack. |
| **Monk** | ***Wraps of the Still Tempest*** | Fist-Wraps (Unarmed) | **Still Eye of the Storm:** *Flying Kick* & *Dragon Punch* crackle with kinetic lightning, chaining an interrupt shockwave and trimming *Mend* CD by `5s`. |
| **Bard** | ***Lute of the Singing Crown*** | `ClassFocus` / Rapier-Lute | **Fourth Harmony:** Permanently unlocks **+1 simultaneous woven song** (up to 4–5!) and amplifies all active melodies by `+35%` with subtle golden rings. |
| **Wizard** | ***Spire-Rod of the Astral Fracture*** | 2H Ley-Staff | **Fractured Meridian:** Stores a `90s` zero-threat, zero-mana *Cataclysmic Surge* (next *Sunstrike* or *Ice Comet* casts instantly) + portable Way-Spire rift. |
| **Magician** | ***Orb of the Four-Fold Crucible*** | `ClassFocus` Orbiting Orb | **Crucible Mastery:** Empowers all 4 base Elementals (`+25%` HP/DPS) and upgrades *Prismatic Convergence* into a `40s` Elder Prismatic Avatar. |
| **Enchanter** | ***Scepter of the Mirror-Mind*** | 2H Glass Scepter | **Echo of Clarity:** Triggers an instant party *Echo-Clarity* wave (`15%` Mana restore, `60s` CD) and halves *Dire Charm* early-break risk. |
| **Necromancer** | ***Scythe of the Pale Rib*** | 2H Bone Scythe | **Harvest of the Phylactery:** Slain enemies have a `25%` chance to rise as a `20s` spectral thrall; halves `Summon Remains` CD and boosts *Lich* spell power. |

---

## 3.8 Salvage, Loom-Reforging & Crafting Synergy

No drop is ever useless vendor-trash. Every Uncommon+ item integrates directly with Solvane's regional **Tradeskills** (Ch. 04 §4.11) through the **Loom-Anvil** found in major capitals (*Valenport*, *Khaz-Dûrn*, *Sylvaris*, *Cinderwick*, *Solkara*, *Nyx-Vael*, *Kraghold*):

1. **Salvaging (Smart Deconstruction):**
   * Breaking down unwanted gear yields **Cultural Material Ingots/Scraps** (feeding Smithing, Leatherworking, Tailoring, Fletching), **Regional Biome Essences** (e.g., *Bel-Khaz Cinder-Essence*, *Frozen Crown Rime-Essence*), and **Star-Ash Shards** (scaled by Rarity).
2. **Affix Reforging (Controlled Polish — Zero Infinite Slot-Machine):**
   * Players may select **1 single affix slot** on any Rare, Exquisite, or Mythic item and re-roll it at a Loom-Anvil using **Star-Ash Shards + 1 Regional Essence** (which biases the re-roll toward that biome's table!).
   * **Hard Cap:** Each item holds **`5` Loom-Tempering Charges** (preventing endless currency sink burnout while letting players sculpt a near-perfect drop).
3. **Aspect Extraction & Imprinting (Carry Your Favorite Build Forward):**
   * Salvaging any Rare or Exquisite item bearing a **Behavioral Aspect** can optionally extract that Aspect into a single-use **Loom-Sigil** (destroying the donor item).
   * Imprinting that **Loom-Sigil** onto a higher-`iLvl` Exquisite item (replacing its Aspect) or into a **Mythic's Open Loom-Socket** lets a solo player who fell in love with *Clockwork Overdrive* at Lv 35 carry that exact playstyle all the way to *Vaelryx* at Lv 60!
4. **Artisan Base Crafting (Why Crafters Stay Kings of the Economy):**
   * Master Smiths, Tailors, Leatherworkers, Bowyers, Tinkers, and Jewelers craft **Masterwork Base Shells** with **locked Cultural Material bonuses**, guaranteed **high craft-quality (`1.04×–1.08×`)**, and **+2 extra Loom-Tempering Charges**—making player-crafted bases the premier foundation for endgame Loom-Reforging!

---

## 3.9 Implementation-Ready Conceptual Data Schema (TypeScript / JSON)

Engineers can implement the **Loom-Forged Procedural Loot Engine** directly from the interfaces and deterministic generator pipeline below:

```typescript
// ============================================================================
// SOLVANE v1.0 — LOOM-FORGED PROCEDURAL LOOT ENGINE SCHEMA
// ============================================================================

export type RarityTier = "common" | "uncommon" | "rare" | "exquisite" | "mythic";

export type ItemSlot =
  | "main_hand" | "off_hand" | "two_hand" | "ranged"
  | "head" | "shoulders" | "chest" | "wrists" | "hands" | "waist" | "legs" | "feet"
  | "neck" | "ring" | "trinket" | "cloak"
  | "light_source" | "class_focus" | "mount_tack";

export type ArmorWeight = "none" | "cloth" | "leather" | "chain" | "plate";

export type DamageChannel =
  | "slash" | "pierce" | "blunt"
  | "fire" | "cold" | "poison" | "disease_blight" | "arcane" | "shadow";

export type MagicTradition =
  | "martial" | "divine_grace" | "primal_sap" | "ley_arcana" | "shadow_hollowing" | "resonance";

export type StatKey =
  | "str" | "agi" | "sta" | "int" | "wis" | "wil"
  | "max_hp" | "max_mana" | "armor" | "attack_power" | "spell_power" | "healing_power"
  | "haste_pct" | "crit_pct" | "dodge_pct" | "block_pct" | "hp_regen" | "mana_regen"
  | "res_fire" | "res_cold" | "res_poison" | "res_disease" | "res_arcane" | "res_shadow"
  | "light_radius_m" | "move_speed_pct" | "stealth_rating";

export interface VisualShaderProfile {
  materialId: string;           // e.g. "bel_khaz_deep_iron", "star_ash_damascus"
  emissiveCapHdr: number;       // Hard-clamped by Ch. 05 §4.7.3: 0.0 | 0.15 | 1.2 | 1.8
  maxParticlesPerSec: number;   // 0 (Tier 1-2), <=20 (Tier 3), <=30 physical flecks (Tier 4)
  localGiRadiusM: number;       // 0.0 (Tier 1-3), <=2.5 (Tier 4 Mythic / LightSource)
  kelvinColorTemp?: number;     // e.g. 2600 (lantern/solar) or 6800 (Pale Crown lunar)
  patinaSeed: number;           // 0..1 subtle wear/alloy tint variance
}

export interface ItemTemplate {
  templateId: string;           // e.g. "wpn_2h_greatsword", "arm_chest_plate", "util_belt_lantern"
  displayBaseName: string;      // e.g. "Greatsword", "Breastplate", "Pressure-Lantern"
  slot: ItemSlot;
  armorWeight: ArmorWeight;
  slotBudgetWeight: number;     // e.g. chest=0.24, legs=0.18, head=0.14, ring=0.09
  allowedClasses: string[];     // Empty = all 14 classes
  weaponSpec?: {
    damageType: "slash" | "pierce" | "blunt";
    baseDelaySec: number;       // 1.8..3.8
    dpsBudgetRatio: number;
  };
  minILvl: number;
  maxILvl: number;
  meshAssetRef: string;         // Actors glTF or AssetGenerator .glb garment ref
}

export interface AffixDef {
  affixId: string;              // e.g. "pre_stalwart", "suf_of_the_hearth"
  kind: "prefix" | "suffix";
  label: string;                // "Stalwart" | "of the Hearth"
  family: string;               // "bastion_bulwark", "elemental_ward", etc.
  allowedSlots: ItemSlot[];
  minILvl: number;
  baseWeight: number;           // Default roll weight before BiomeLootBias
  tags: string[];               // ["fire_res", "tank", "bel_khaz", "undead_bane"]
  statScalars: Array<{
    stat: StatKey;
    budgetShare: number;        // Fraction of this affix's power budget
    perBudgetUnit: number;      // Conversion factor from budget points -> stat value
  }>;
}

export interface ProceduralAspect {
  aspectId: string;             // e.g. "asp_cinder_veil_ignition"
  name: string;                 // "Cinder-Veil Ignition"
  tradition: MagicTradition;
  trigger: "on_hit" | "on_crit" | "on_spell_cast" | "on_block_parry" | "on_low_hp" | "on_interrupt" | "passive_aura";
  procChance: number;           // 0.0..1.0
  internalCooldownSec: number;  // Mandatory ICD anti-exploit guard
  allowedSlots: ItemSlot[];
  tags: string[];               // Used by BiomeLootBias
  effectParams: Record<string, number | string>;
  descriptionTemplate: string;
  vfxTag: string;               // Maps to Ch. 05 §4.7.2 Four Traditions shader suite
}

export interface BiomeLootBias {
  biomeId: string;              // e.g. "ironspine_bel_khaz", "frozen_crown_frost_thane"
  enemyLineageTag?: string;     // Optional overlay e.g. "hollowed_charred", "ashen_blight"
  materialPool: Array<{ materialId: string; weight: number; minTier: number; maxTier: number }>;
  affixTagMultipliers: Record<string, number>;   // e.g. { fire_res: 2.5, bastion_bulwark: 2.0 }
  aspectTagMultipliers: Record<string, number>;  // e.g. { cinder: 3.0, ironspine: 2.5 }
  essenceDropId: string;        // Salvage / Loom-Reforging regional essence
}

export interface SeededArchetype {
  archetypeId: string;          // e.g. "boss_torvald_crown", "relic_cleric_censer"
  properName: string;           // "Crown of the Frost-Thane"
  sourceId: string;             // Boss ID or Class Epic Quest ID
  templateId: string;
  fixedRarity: "rare" | "exquisite" | "mythic";
  fixedMaterialId: string;
  lockedPrimaryStats: Partial<Record<StatKey, number>>;
  signatureAspectId: string;    // Guaranteed lore-defining Aspect
  proceduralAffixSlots: { prefixes: number; suffixes: number };
  proceduralAffixPoolTags: string[];
  hasOpenLoomSocket: boolean;   // True on Mythic bosses & 14 Class Epic Relics
  shaderOverride: VisualShaderProfile;
}

export interface GeneratedItem {
  instanceId: string;           // UUID
  seed: number;                 // Deterministic PRNG seed for audit/reproducibility
  iLvl: number;
  requiredLevel: number;
  rarity: RarityTier;
  displayName: string;          // Built by Procedural Naming Grammar
  templateId: string;
  seededArchetypeId?: string;   // Present for named boss drops & Class Epic Relics
  slot: ItemSlot;
  armorWeight: ArmorWeight;
  materialId: string;
  magicSilverTag: boolean;      // Enables full damage vs. Spectral Wraiths & Planar Outsiders
  craftQualityScalar: number;   // 0.92..1.08 (Artisan crafted shells roll 1.04..1.08)
  weaponStats?: { dps: number; minDmg: number; maxDmg: number; delaySec: number; damageType: "slash" | "pierce" | "blunt" };
  armorValue: number;
  stats: Partial<Record<StatKey, number>>;
  affixIds: string[];
  lockedReforgeSlotIndex?: number; // Once player chooses 1 affix to reforge, locks to that slot
  temperingChargesRemaining: number; // Starts at 5 (7 for Masterwork Artisan bases)
  primaryAspect?: ProceduralAspect;
  imprintedAspect?: ProceduralAspect; // Populated via Loom-Sigil on Mythic Loom-Socket
  provenance: { zoneId: string; enemyId: string; droppedAtIso: string };
  visual: VisualShaderProfile;
}
```

### Deterministic Generation Pipeline (`rollItem` Overview)

```text
rollItem(seed, mobLevel, mobRank, biomeBias, seededPool?):
  1. Determine Rarity via mobRank table (modified by dungeon depth & party luck, never P2W).
  2. Check SeededArchetype roll (guaranteed 1-of-pool on Named Boss / Apex Sovereign first/farm kills).
  3. Compute iLvl = clamp(mobLevel + rarityILvlOffset + rng(-1, +2), 1, 65).
  4. Select ItemTemplate + Cultural Material weighted by biomeBias.materialPool & iLvl tier.
  5. Compute ItemPowerBudget(iLvl, rarity, template.slotBudgetWeight) * craftQualityScalar(0.92..1.08).
  6. Roll Prefixes & Suffixes without family collision using:
       effectiveWeight(affix) = affix.baseWeight * product(biomeBias.affixTagMultipliers[tag])
  7. Roll Behavioral Aspect (Rare 35%, Exquisite 100%, Mythic Signature + Open Loom-Socket).
  8. Assemble VisualShaderProfile strictly clamped to Ch. 05 §4.7.3 HDR ceilings (0.0 / 0.15 / 1.2 / 1.8).
  9. Compose DisplayName via Procedural Naming Grammar and emit immutable-seed GeneratedItem.
```

### Sample Concrete JSON Payload (Generated Rare Drop)

```json
{
  "instanceId": "itm_9f42c1a8-belkhaz-029",
  "seed": 612049821,
  "iLvl": 29,
  "requiredLevel": 28,
  "rarity": "rare",
  "displayName": "Stalwart Bel-Khaz Deep-Iron Helm of the Hearth",
  "templateId": "arm_head_plate",
  "slot": "head",
  "armorWeight": "plate",
  "materialId": "bel_khaz_deep_iron",
  "magicSilverTag": true,
  "craftQualityScalar": 1.05,
  "armorValue": 148,
  "stats": { "sta": 14, "str": 10, "res_fire": 34, "max_hp": 75 },
  "affixIds": ["pre_stalwart", "pre_ironbound", "suf_of_the_hearth", "suf_of_the_bear"],
  "temperingChargesRemaining": 5,
  "primaryAspect": {
    "aspectId": "asp_aegis_ironspine",
    "name": "Aegis of the Ironspine",
    "tradition": "martial",
    "trigger": "on_low_hp",
    "procChance": 1.0,
    "internalCooldownSec": 45,
    "allowedSlots": ["head", "chest", "off_hand"],
    "tags": ["tank", "ironspine", "bel_khaz"],
    "effectParams": { "hpThresholdPct": 45, "absorbMaxHpPct": 18, "durationSec": 8 },
    "descriptionTemplate": "Dropping below 45% HP raises a runic granite barrier absorbing 18% Max HP for 8s (45s ICD).",
    "vfxTag": "veil_stone_runic_barrier"
  },
  "provenance": {
    "zoneId": "dungeon_sunken_forge_bel_khaz",
    "enemyId": "npc_furnace_four_slag_colossus",
    "droppedAtIso": "2026-12-05T09:15:00Z"
  },
  "visual": {
    "materialId": "bel_khaz_deep_iron",
    "emissiveCapHdr": 0.15,
    "maxParticlesPerSec": 12,
    "localGiRadiusM": 0.0,
    "kelvinColorTemp": 2200,
    "patinaSeed": 0.41
  }
}
```
