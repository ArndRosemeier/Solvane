# Summoning, control and the level 9 reserves

Design agreed for the first balance pass. Numbers marked as tuning choices are
starting points to playtest. Runtime rules belong in data and the shared fight
code. Every power goes through the ordinary spell list, intents, use_ability
and Effects. No second spell book or private spell dispatcher.

## What the player chooses

* From level 1 a Magician can bring Earth (tank), Fire (damage), Air
  (interrupts) and Water (cold strikes) together, one of each. Recasting one
  kind replaces only that one. Other classes keep one major summon or charm.
  Keep rank immunities, level-based resistance, early breaks and permanent weak charms.
  Permanent means no timer. It still costs power. A broken or dismissed charm
  turns hostile, and the owner inherits the risk from its fights.
* Four classes call helpers, each in a rhythm of its own (Arnd, 2027-01-01:
  "summoning just got too inflationary", "non magic classes should not summon
  anything", "a lot more variation"). One call for each class, learned at 12
  (the Magician's at 7):

  | Class | Call | Stays | Rests |
  |---|---|---|---|
  | Necromancer | Carrion Brood: twelve spiders, one blow kills each | 45 s | 10 min |
  | Druid | Pack Hunt: four wolves that bite hard | 15 s | 5 min |
  | Shaman | Bear of the Long Winter: one bear that holds an enemy alone | 120 s | 1 h |
  | Magician | Pebble Parade: two pebbles | until sent away | none |

  A new one needs a shape the others don't have. Never give one to a class
  without magic: those get a power of their own (next section).
* Helpers are minor allies at 70% of owner level, rounded down, minimum 1. They
  defend, take damage and die. No pulls of their own, XP, loot or levelling.
  They can be called in a fight, and except for the Magician's they cost no upkeep.
  Their rest counts offline time.
* A whole call is as strong as one body: `pet_rules.minion` in `mobs.json` times
  the train's `strength`, shared by its members. `health` and `threat` of the
  train shift it: the brood has an eighth of the health, the bear four times the
  threat. The number of members is only a look.
* Spells on "your pet" (Mend Elemental, Pack Bond) go to the major pet picked on
  the pet panel, else to the newest (`Fight::cared_pet`).
* Orbiting magic and costumes remain visual status effects without upkeep.
  Clearly spectral illusions can stay decorative. Avoid a solid animal that
  ignores a fight. Light should agree with what the creature actually emits.
  Longer-term ideas include warning hounds, investigating spiders, frightened
  piglets, treasure-seeking drakes, and naming persistent favourites. These are
  ideas for individual personalities. The first pass establishes combat bodies.

## The cost of keeping control

Bill only living creatures. Zero is free. Count major summons and charms
together. The first major costs 20% for Magician, 25% Necromancer, 30% Shaman and
Shadowknight, 35% Enchanter, 40% for everyone else. Each additional
major pet adds 80 percentage points. For a Magician that gives 20, 100, 180 and 260%.
Each minor ally that stays until sent away (the Magician's) adds a flat 10
percentage points independently: Earth and two pebbles cost 40%.
A minor never uses the first major discount or escalates the major price.
Helpers that leave by themselves cost nothing to keep.
Recalculate on death, dismissal, replacement, charm break and loss of control.

Use the class and level's full natural primary recovery in the current state
(combat or standing) before gear, buffs, sitting and the low-power curve.
Respect difficulty. Price against a realistic starting pool, phasing in the Uncommon reference kit by level 30,
so no fresh caster pays for a full suit of Uncommon gear. Equipment and buffs
can buy a more sustainable army. Use mana, endurance or Ki, never combo points.
Check the faster physical pools separately. Keep the 5% floor and quadratic
recovery curve. Apply upkeep after recovery. Spending to summon puts the
caster below the break-even point. Target around 15% for an elemental at
level 1 (about 25 mana for a Human, previously 65), with time to cast two
Bolts and still dismiss the second pet deliberately. Test prepared casts too.

When payment fails, release newest first through normal dismissal, including
hostility on charm loss. No automatic rescue at a safe threshold. The power
gauge must show signed, coloured net points per second even when full. Keep
chevrons and a source breakdown, show costs and projected rates before casting,
and make negative recovery and impending loss of control obvious. The HUD
and simulation must use the same pricing. Keep saves, guests, companions,
threat, pet orders, pathing and attack checks consistent with actual ownership.

## Active level 9 ability

All fourteen classes get a free, instant, manually triggered self buff for
15 seconds with a 600 second cooldown. It adds 80% of the primary pool's
full natural recovery on top, before upkeep, the same at every fill level
(`Stat::PrimaryRegenFull` → `Fight::full_regen_bonus`; Arnd, 2027-01-01: the
first version doubled the current rate and gave almost nothing to a low pool,
which is when one needs it). The share is taken from the plain rate in the
present state (a fight, standing, sitting): other bonuses neither raise it nor
are raised by it. Over 15 seconds a caster gets 8 to 15% of the pool in a
fight, 48% standing at rest and 72% sitting. No secondary point gain or upkeep
discount. No condition on enemy count. Give each
class its own name and icon through the usual data. Preserve Rogue stealth on
activation. Keep the cooldown through death and saves, counting offline time.
Remove the thirteen automatic crowd traits. Keep independent passives such
as Trail-Hardened and Seasoned Arcanist and unrelated level 9 spells.

| Class | Armor | Combat HP per second | Damage dealt |
|---|---:|---:|---:|
| Warrior | +25% | +1.5% max | — |
| Monk | +50% | +1.5% max | — |
| Rogue | +50% | +1.5% max | +40% |
| Paladin, Shadowknight | +25% | — | — |
| Ranger | +30% | +1.5% max | — |
| Wizard | — | — | +40% |
| Bard, Cleric, Druid, Enchanter, Magician, Necromancer, Shaman | — | — | — |

First tuning pass for sustained regeneration buffs: Clarity +20%, Grand
Weaver's extra +5%, Lich Form +35%, Conjure Rations +5%. Mana Chorus should
boost natural recovery by 20% instead of restoring a percentage of maximum
mana unconditionally. Keep the song self-sustaining. Preserve active trades
such as Cannibalize. Check single fights and accidental double pulls, especially
Wizard, Rogue, Monk and Ranger. Players should benefit from timing, control,
preparation and escape. An extra enemy must never turn on a free power.

## Acceptance checks

Exercise old saves, simulated and live casts, the first two summons, low power,
newest-first release, deaths within a group, repeated kinds and stale guest
commands. Check all 14 class definitions, stacked modifiers, hiding, training,
cooldowns, overland movement, numbers on the gauge, tooltips and manual.
Verify main through the normal build and startup check before play.

## Measurements from the first pass

With no other casts or movement, a level 1 Human Magician starting with
167.6 mana has about 129 left after casting two elementals back to back,
including recovery during the casts. The first loss occurs about 27 seconds
later. This is an isolated estimate.
Sitting, using a power or entering combat changes the result immediately.

## The tight-spot powers and helpers (2027-01-01, simulated, 60 fights a cell)

Ten classes have one strong power at 12 in place of helpers, and it rests 10 to 15
minutes: Last Stand, Sand in the Eyes, Pressure Point, Bear Trap, Sworn Duel,
Dread Gaze, Pillar of Judgement, Showstopper, Turncoat, Time Stop. They are meant
for two enemies at once and must not shift everyday damage
(`tools/class_damage.py` reads the same with and without them). None of them may
fail on an ordinary enemy: their statuses carry the tag `certain`. Veterans and
bosses keep their immunities. Normal rotations leave them alone.

Every class alone, level 9 power unused. "With" uses the power or call as the fight
begins.

| Level | One enemy takes, without / with | Two enemies won, without / with |
|---|---|---|
| 15 | 28 s / 23 s | 52% / 93% |
| 30 | 26 s / 23 s | 58% / 90% |
| 45 | 26 s / 24 s | 57% / 84% |
| 60 | 24 s / 22 s | 71% / 87% |

Weak spots left on purpose, against two: Shadowknight 60, 40 and 27% at 30, 45 and
60, Bard 42% at 60, Wizard 40 to 63% from 30, Ranger 52% at 15. The simulated
player uses no second way out (feigning, roots on both, sleep).

The level 9 paired simulator ran 24 seeds each with and without the power
used at the start. In the single fight every class tested won all 24 either
way. Against two, Rogue wins rose from 7 to 23, Wizard from 12 to 23 and
Ranger from 14 to 20. Monk won all 24 either way. Check other enemies and
how often the player has the power available before changing the numbers.
Run the ignored compare_level_nine_reserves test in class_journey to repeat.
