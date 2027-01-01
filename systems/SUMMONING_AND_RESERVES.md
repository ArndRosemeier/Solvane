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
* Real followers must participate, take damage and die. A physical procession
  brings minor allies at 70% of owner level, rounded down, minimum 1. Use
  reduced pet health and damage and defensive behaviour. No independent pulls,
  XP, loot or levelling. Animate and move them through the ordinary pet path.
  Keep the original visual sizes, bonuses and class trainer lessons. End the
  associated benefit when the last follower goes. No free automatic replacements.
  Allow dismissal of individuals. One procession at once, alongside major pets.
* A procession is a strong helper for a tight spot, not a pet to keep (Arnd,
  2027-01-01: "What I do NOT want is that now everybody becomes a pet class").
  It stays 45 seconds, can be called in a fight, costs no upkeep and then rests
  15 minutes, offline time included. All processions of a class rest together
  (`utility_spells.rs` `share_the_rest`). The Magician is the pet class: Pebble
  Parade stays until sent away, has no rest and is paid for.
* A whole procession is as strong as one body: `pet_rules.minion` in
  `mobs.json` times the train's `strength`, shared by its members. So three rats
  do as much as two pups, and the number is only a look.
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
Processions that leave by themselves cost nothing to keep.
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

## Processions in a fight (2027-01-01, simulated, 60 fights a cell)

Every class alone, level 9 power unused. "With" calls the procession as the
fight begins.

| Level | One enemy takes, without / with | Two enemies won, without / with |
|---|---|---|
| 15 | 25 s / 17 s | 52% / 92% |
| 30 | 25 s / 19 s | 64% / 89% |
| 60 | 22 s / 18 s | 76% / 89% |

Half the strength gives 75, 77 and 84% against two, double 100, 96 and 95%.

Physical pools refill faster. The original four-member Monk and Warrior
groups lasted only 4.3 seconds standing, the three-member Rogue group 7.3.
Use two defenders for Silent School, Pocket Battalion and Walking Alibi.
They take 80% in total. Near full power that leaves some recovery. At 75%
power all three classes are already draining.

The level 9 paired simulator ran 24 seeds each with and without the power
used at the start. In the single fight every class tested won all 24 either
way. Against two, Rogue wins rose from 7 to 23, Wizard from 12 to 23 and
Ranger from 14 to 20. Monk won all 24 either way. Check other enemies and
how often the player has the power available before changing the numbers.
Run the ignored compare_level_nine_reserves test in class_journey to repeat.
