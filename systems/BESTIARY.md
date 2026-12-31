# Bestiary: creature families, places and named bosses

Systems pass 3 (0.024). Fills CMB-22, AI-08, AI-10, AI-11 and AI-12 from [`GAPS.md`](./GAPS.md). **The numbers live in `data/`; this page explains them.** Data wins over this page and over the bible.

| File | Holds |
| --- | --- |
| `data/mobs.json` | The families: health and damage factors, damage type, immunities, resists and weaknesses, abilities with cast times and cooldowns, rotation, passives, and what the rules cannot model yet (`unsupported`). Also the pets and `pet_rules`. |
| `data/mob_trades.json` | What enemies do for a living: small character classes for mobs, see [Trades](#trades). |
| `data/bestiary.json`, `data/bestiary/<dungeon>.json` | One file per dungeon for the dungeon, its bosses and whoever lives only there; the rest in the first. The 30 zones with continent and level band, the 10 dungeons with their wings, 71 creatures (family, levels, rank, where, faction, night-only) and 34 named bosses. |

`Rules::boss_sheet` is the only place a boss's numbers are made (its family at its rank and level, plus its own abilities, rotation and phases, then its `hp` and `damage` factors). `Rules::drop_context` is the only place a bestiary kill becomes a loot roll (level, rank, family, the dungeon's region and lineage, and the boss's seeded items from `loot.json`). `combat-sim --boss <id>` fights a named boss; with `--matrix` column *d* puts the player *d* levels below it.

## Trades

People and other clever enemies can have a trade, like a small character class (`data/mob_trades.json`, `rules/src/mob_trades.rs`). A creature or a boss names it: `"trade": "archer"`. Its family still says what it is (resistances, sounds, loot), the trade how it fights: the trade's abilities and rotation take the place of the family's, and its `hp` and `damage` multiply the family's. So a new gang needs names and faces only, and one trade serves goblins at level 3 and the dead at level 40. Abilities above the creature's level are left out.

| Trade | What it does | What one does about it |
| --- | --- | --- |
| `shield_bearer` | locks shields over its band, steps before a hurt friend, shoves and rushes | break the shields, hit it first; step out of the rush |
| `brawler` | slow heavy swings, a hook, breaks casts with its head; faster when a friend dies, wilder when alone | step out of the swing |
| `archer` | shoots from 18 m, pins whoever comes, jumps away | break its line of sight, step aside, stay close |
| `field_healer` | mends the friend who is worst off, washes ills away | break its casts, kill it first |
| `pack_master` | marks a foe for the others and drives them on; bolas | break the call, step aside |
| `cutpurse` | slips behind you and stabs, throws sand | turn round to the knife, turn away from the sand |
| `lookout` | whistles for the whole den as soon as it sees somebody (2 s), then shoots from 18 m and throws its lamp | break the whistle or kill it first |
| `horn_blower` | wakes the den like the lookout, but stands in the fight: drives its friends on, blows into the face of whoever is near | break the 2.5 s of the horn; step out of the blast |
| `firebrand` | throws oil, then lights it; fire bottles, smoke | leave the oil; a fire spell of yours lights it under them |
| `grave_caller` | raises each fallen friend once, at half health; hands out of the earth, drinks life | break the 3 s of the call, or kill it first |
| `hexer` | makes every blow on you worse, wastes you away, stares you stiff | break the hexes, look away from the eye |
| `lineman` | long casts of lightning, a live end round your legs, slows your hands, jolts a failing friend back into motion | close in, break the long casts; step out of the live end |
| `squealer` | an animal: squeals for the next of its kind (2 s), nips the heel, bites harder when cornered | break the squeal or quiet it first |
| `spitter` | an animal: spits from 12 m, makes the floor sting the eyes, leaps away once | step aside, close in |
| `siren` | sings one over the water to itself from up to 22 m, holds under whoever is near, heals the other voice | break the 2.4 s of the verse or step out of its sight; walk round and meet it on dry stone |
| `cap_tender` | a walking mushroom: shakes dust before it that blinds, roots whoever stays away, mends the friend beside it | walk out of the dust; break the mending |
| `stamper` | a machine with a hammer for a hand: one slow heavy blow, a cloud of hot steam round itself, an iron grip for whoever stays away | step aside; out of the steam, and let it follow |
| `riveter` | a machine that shoots hot rivets, nails you to the floor and plates the machine beside it | step aside, close in; break the new plate |

Every ability needs an entry in `answers`, and loading checks that the numbers allow it (a cast of 1.2 s to break; `dodgeable` as well to step aside; `target_faces` to look away, `target_turns_back` to keep facing). `arms` (left out for an animal) is the weapon in its loot, unless `loot.json` `arms` names the creature.

How a trade looks (weapon and clothes) is in `trades` of `data/looks/humanoids.json`. A creature gets it by one line there, `"in_trade": {"den_cutpurse": "cutpurse"}`, in the colours of its faction and from its peoples. One that needs clothes of its own has an entry under `creatures` instead.

What new effects the trades brought, for any ability: `ground` (a patch that burns, holds or blinds whoever stands in it, and oil that fire lights: `rules/src/fight/ground.rs`), `raise_fallen` (whoever gets up keeps its things and pays nothing the second time) and `alarm` (`Host::raise_alarm`).

**Is it fair?** `combat-sim --trades --level 8` plays every class alone against each trade beside a plain fighter. As of 2026-12-31 every class wins at least 8 of 10 against every trade at levels 4 and 5, and at level 6 but for the magician against the pack master (7 of 10). At level 8 a few pairs are harder: the ranger against those who cast or shoot from afar and the pack master (6 to 7 of 10), the wizard and the shaman against some (they lose half or a quarter against two plain fighters too), and the shadowknight against firebrand, grave-caller and hexer (nearly never, but only because the simulated one keeps 70 % of its mana back: one that spends it on Siphon Strike wins 9 of 10). From level 10 on several classes lose to two plain fighters already, so there the trades can only be compared with that column.

## Families (AI-08, AI-10)

Eight families existed since 0.007 (humanoid, humanoid caster, beast, skeleton, spectral, construct, dragonkin, giant). Pass 3 adds 22 so that every creature the bible names has a home. 0.331 splits boars from bears, scorpions from spiders and gives crabs and crickets their own `crawler` family, so each drops a fitting trophy (`rules/tests/kinds.rs`). Health and damage are factors on the Standard curves.

| Id | Name | HP / dmg | Abilities | Immune | Weak to |
| --- | --- | --- | --- | --- | --- |
| `gnoll` | Gnoll | 0.95 / 1 | Hamstring Bite (12s cd) | – | – |
| `ursine` | Bear | 1.15 / 1.05 | Maul (1.5s cast, 18s cd) | – | – |
| `boar` | Boar | 1.15 / 1.05 | Tusk Gore (1.5s cast, 18s cd) | – | – |
| `feline` | Great cat | 0.8 / 1.15 | Pounce (30s cd) | – | – |
| `reptile` | Marsh reptile | 1.1 / 1 | Death Roll (1.5s cast, 20s cd) | – | – |
| `basilisk` | Basilisk | 1.2 / 0.95 | Petrifying Gaze (2.5s cast, 25s cd) | – | – |
| `spider` | Giant spider | 0.85 / 1 | Paralytic Bite (8s cd); Web-Snare (25s cd) | – | – |
| `scorpion` | Giant scorpion | 0.9 / 1 | Venom Sting (8s cd); Pincer Grip (20s cd) | – | – |
| `crawler` | Crab or crawling bug | 0.85 / 1 | Snap (10s cd) | – | – |
| `fungal` | Myconid | 1 / 0.85 | Confusion Spores (2s cast, 22s cd); Fungal Ring (2s cast, 30s cd) | – | fire ×1.25 |
| `treant` | Corrupted treant | 1.45 / 1.1 | Entangling Roots (20s cd) | – | fire ×1.3, slash ×1.15 |
| `ooze` | Ooze | 1.3 / 0.8 | caustic body (passive) | mez, charm, fear | fire ×1.2, cold ×1.2, blunt ×0.75, pierce ×0.75 |
| `blighted` | Blight-twisted | 1.1 / 1.05 | Lurching Claw (14s cd); ash touched (passive) | – | radiant ×1.15, fire ×1.15 |
| `elemental_fire` | Cinder-flame elemental | 1 / 1 | Cinder Burst (2s cast, 15s cd) | mez, charm, fear | cold ×1.25 |
| `elemental_frost` | Glacial gale elemental | 1 / 1 | Glacial Gale (2s cast, 14s cd) | mez, charm, fear | fire ×1.25 |
| `elemental_storm` | Star-Ash tempest elemental | 1 / 1 | Chain Lightning (2s cast, 12s cd) | mez, charm, fear | – |
| `lich` | Lich | 1 / 0.8 | Soul Bolt (2.5s cast, 6s cd); Bone Ward (30s cd) | charm, mez | radiant ×1.25 |
| `outsider` | Veil outsider | 1.1 / 1 | Mind Rend (2s cast, 14s cd); Veil Unravel (25s cd) | charm | – |
| `naga` | Naga | 0.9 / 0.95 | Venom Bolt (2s cast, 7s cd); Tail Sweep (16s cd) | – | – |
| `harpy` | Harpy | 0.8 / 1 | Siren-Shriek (2.5s cast, 30s cd); Talon Rake (10s cd) | – | – |
| `griffin` | Griffin | 1.1 / 1.15 | Dive-Rake (1.5s cast, 16s cd); Gale-Wing (24s cd) | – | – |
| `megafauna` | Megafauna | 1.6 / 1.1 | Trample (1.5s cast, 18s cd) | – | – |
| `minotaur` | Crag-minotaur | 1.25 / 1.15 | Gore-Charge (20s cd) | – | – |
| `ritualist` | Conclave ritualist | 0.8 / 0.8 | Veil Hex (2s cast, 12s cd); Ritual Escalation (15s cast, 60s cd) | – | – |
| `purifier` | Cinder Purifier | 0.9 / 0.9 | Cauterizing Grenade (1.5s cast, 14s cd); Leech-Gas (2s cast, 20s cd) | – | – |

**Helpers in a band.** Seven families of people are weaker fighters with one thing that serves everyone else of their band within 30 m. It is strong, so that a group does well to kill them first; with a single companion at their side it is the companion that hurts more. A charmed one does a milder form of it for its owner and friends, which is the reason to charm it (it does less damage than a plain fighter). The two forms are two abilities of the family, told apart by the conditions `uncharmed` and `charmed`; a healer has one for both.

| Id | For its band | Charmed, for its owner and friends | HP / dmg | Lives as |
| --- | --- | --- | --- | --- |
| `humanoid_healer` | heals everyone (2.5s cast, 12s cd) | the same | 0.8 / 0.7 | war-shaman, hedge-witch, sun-priest, sun-caller, horn-singer, wind-caller |
| `humanoid_drummer` | attacks 85% and spells 50% faster while it lives (1.5s cast, 5s cd) | 40% and 20% for 10s (14s cd) | 0.9 / 0.75 | Iron Tusk and Thane war-drummers |
| `humanoid_shield_bearer` | a ward of 13% of each one's health (8s cd) | 12% (18s cd) | 1.05 / 0.8 | Cliff Bandit and Vanguard shield-bearers |
| `humanoid_chanter` | heals them and drains 12% mana and endurance of its target (2s cast, 8s cd) | gives 4% mana and endurance, drains 8% mana (10s cd) | 0.8 / 0.8 | Red-Briar balladeer, Dawnwarden chanter |
| `humanoid_spell_breaker` | interrupts and silences all foes within 15 m of its target for 3s (1.5s cast, 8s cd) | interrupts the cast of whoever it fights (10s cd) | 0.95 / 0.95 | Blood-Fang jawbreaker, Dawnwarden spell-breaker |
| `humanoid_cleanser` | heals them and takes every curse, poison, wound and hold off them (1.5s cast, 8s cd) | takes one off each (10s cd) | 0.9 / 0.8 | Undercroft sawbones, Vanguard ash-washer |
| `humanoid_hexer` | its target takes 35% more damage for 12s (1.8s cast, 12s cd) | 15% more | 0.8 / 0.8 | Redjaw scryer, Blood-Fang rune-breaker, shadow-binder |

Telegraphs follow 06's rule: 1.5–3.0 s casts that an interrupt stops. Root-type holds have a 15% break chance per hit unless tagged `unbreakable` (Death Roll). What the 1v1 simulator cannot do is written on the family (`unsupported`): pack aggro and Runner Reflex (they are AI rules in `ai.json`), the basilisk's facing check (an interrupt check in the simulator), a finished ritual's Veil-Tear (one large astral hit there), a myconid ring healing its friends, an ooze splitting.

**Balance.** Every family is a fair even fight: averaged over the 14 classes, a player beats a Standard of their own level at least 75% of the time at Lv 20 and 45 (pinned). The new families range from 84% (outsider at 45) to 100% (harpy, ritualist, purifier: their dangerous casts are interrupted). Resists matter on purpose: a Bard against a frost elemental at 45 wins 31%, an Enchanter against a Veil outsider 34%. Dragonkin's Fire Breath went from 240% to 200% of a melee hit because the family averaged 68% at Lv 45.

## Places and creatures (CMB-22, AI-12)

- **Zones** are named regions of one seamless world (`world.json` partition), each with its continent and level band from Chapter 03. The Under-Roots zones are their own continent for loot.
- **Dungeons** carry their region and, where it fits, a loot lineage (Duskhollow: Hollowed Dead; the Abbey: Ashen Blight), and their wings with level bands.
- **Creatures** name a family, a level range, a rank (Minion, Standard or Veteran; bosses are listed separately), where they live (zones or dungeons), the faction a kill counts against (`factions.json`), and whether they spawn only at night.

## Named bosses (AI-11)

Ranks: the last named of each dungeon is a **Boss**, the others **Veterans**; **King Torvald** and **Vaelryx** are **Sovereigns**; the four overland giants (04 §4.5) are Bosses. Phases are passives whose `on_low_hp` proc fires once a fight (the Lich heart flare, the Slag Colossus shedding plates, Vaelryx taking wing to another place of her rim, under a wind mantle). Relic template names from the bible are listed on each boss; the three already built are in `loot.json` seeded_items, and validation checks the two agree.

| Boss | Lv | Rank | Family | Own abilities | Phases | Tuning |
| --- | --- | --- | --- | --- | --- | --- |
| Fang-Caller Grizzak | 13 | Veteran | `humanoid_caster` | Crippling Howl, Binding Roots | – | – |
| Master Brewer Snarltooth | 14 | Veteran | `gnoll` | Blinding Mash-Keg | – | – |
| War-Chief Ironmaw | 16 | Boss | `gnoll` | Concord Cleave | pack fury | – |
| Steward Malrik the Unfed | 20 | Veteran | `skeleton` | Dancing Silver Knives | – | – |
| Lady Isolde of the Weeping Bell | 23 | Veteran | `spectral` | Tolling Bell | – | – |
| Baron Aldric Vane | 26 | Boss | `lich` | Grave Cleave | soul heart flare | dmg ×0.95 |
| Foreman Rust-Spanner | 23 | Veteran | `humanoid` | Steam-Lance | – | – |
| Furnace-Four Slag Colossus | 27 | Veteran | `elemental_fire` | Molten Slam | shed plates | – |
| Runesmith Thorek Ash-Beard | 30 | Boss | `skeleton` | Seismic Fire-Wave | – | – |
| Apothecary-General Corvus | 28 | Veteran | `purifier` | Blight-Mist Censer | – | – |
| The Blight-Swollen Matron | 31 | Veteran | `blighted` | Plague Burst | – | – |
| Abbot Veyn the Undying | 34 | Boss | `lich` | False Prayer, Necrotic Plague | – | dmg ×0.65 |
| Thorn-Warden Briarsong | 31 | Veteran | `treant` | Living Roots | – | – |
| Arch-Weaver Vexis of House Drath | 35 | Veteran | `humanoid_caster` | Drath Dominion, Shadow-Vein Bolt | – | – |
| The Mycelial Leviathan | 38 | Boss | `fungal` | Spore Cloud | – | – |
| Bilge-Baron Skrixx | 34 | Veteran | `humanoid_caster` | Swivel-Cannon | – | dmg ×0.8 |
| The Tide-Clock Automaton | 37 | Veteran | `construct` | Gear-Shift Ward, Piston Strike | – | – |
| Captain Marlowe the Drowned | 40 | Boss | `skeleton` | Twin Cutlass Flurry, Ghostly Broadside | – | – |
| High Hierophant Ssketh | 43 | Veteran | `naga` | Venom Pool | – | – |
| Kaelor the Rift-Scarred | 45 | Veteran | `dragonkin` | Veil-Lightning | rift surge | dmg ×0.55, hp ×0.95 |
| Azzaroth, Echo of the Shattered Fang | 48 | Boss | `outsider` | Emerald Storm | – | dmg ×0.65 |
| Arch-Librarian Seraphine | 47 | Veteran | `lich` | Mirror Volley | – | dmg ×0.65 |
| The Star-Ash Titan | 50 | Veteran | `construct` | Lunar Shell, Gravity Well | – | – |
| Magister Malveron, First of the Conclave | 52 | Boss | `lich` | Temporal Freeze, Lunar Fire | sundering echo | dmg ×0.55, hp ×0.95 |
| War-Smith Hrungnir | 54 | Veteran | `giant` | Superheated Floor | – | dmg ×0.95 |
| Jarlkona Skadi the Glacier-Breaker | 56 | Boss | `giant` | Chain-Blizzard | – | – |
| King Torvald, The Frost-Thane | 58 | Sovereign | `giant` | Glacial Sweep, Avalanche Stomp | thanes wrath | – |
| Aurelion the Cinder-Wing | 57 | Boss | `dragonkin` | Gold-Flame Breath, Cave-In Tremor | – | – |
| Kaelithra, Warden of the Veil-Gate | 58 | Boss | `dragonkin` | Chain-Lightning Arc | – | dmg ×0.7 |
| Vaelryx the Pale-Crowned | 60 | Sovereign | `dragonkin` | Tempest Breath, Tail Swipe, Wing Buffet | takes to the air | dmg ×0.55, hp ×0.65 |
| Old Ironhide | 24 | Boss | `ursine` | Crushing Maul | – | – |
| Tusk-Mother Brakk | 52 | Boss | `megafauna` | Glacial Trample | – | – |
| The Root-Maw Sovereign | 40 | Boss | `reptile` | Crushing Coils | – | – |
| Gorge-King Vorak | 44 | Boss | `reptile` | Jaws of the Gorge | – | – |

**Solo balance targets** (tested on Story in `rules/tests/pins.rs`): a Veteran is soloable 3 levels up, a Boss 5 levels up, and above Lv 55 at the cap with Heroic Over-Power gear (Exquisite, iLvl 66): at least 10 of 14 classes win 70% or more (Sovereigns 7). The softer level curve leaves some encounters short of these targets, including Ansgar Hollow-Heart and several Underways guardians. The original `hp` and `damage` factors were found by lowering damage (then health) in steps of 5% until a boss met that bar with one class to spare. Lich and dragon bosses needed the most (Malveron, Kaelor and Vaelryx at 55% damage): their kits stack a ward or a heal and a big cast on top of a Boss's ×1.55 damage.

**Weak spots.** Druids lose to the lich bosses and the Mycelial Leviathan (0–40%); Rogues and Monks to the Blight-Swollen Matron and Kaelor; Bards to Skrixx and Seraphine. Torvald is soloable by 9 classes, Vaelryx by 10, with peak gear only.

**Found on the way.** Heroic Over-Power had the wrong sign: it was subtracted from the player's effective level, so better gear above the player's level made fights *harder* (`fight.rs` `eff_delta`, fixed and pinned).
