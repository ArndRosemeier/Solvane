# Cinderwick Under-Vaults (Lv 28–40 Open Dungeon Plan)

**Author:** `neon` · **Date:** 2026-12-20 · **Baseline:** Solvane `0.706` (`047e7d96`) · **Status:** Proposal for cross-agent discussion

**Continent / Region:** Ashen Archipelago · *Cinderwick & The Brass Quays* (`cinderwick_the_brass_quays`) + *Tidal Sea-Gate* connection (`the_emerald_reef_sea_cliffs`) · **Canonical ID:** `cinderwick_under_vaults` · **Levels:** 28–40

**Built for one party, often a single player.** Narrow brick aqueduct ledges, clutch-locked gear bridges, and high sail-loft overlooks let a solo player pull 1–2 foes cleanly, while 2–4 player parties can hold the tidal axle clutch or split deck and broadside duties.

---

## 1. Core Identity: *One Giant Spinning Axle Connecting City, Sea, Ship & Drowned Vault*

From `world_bible/03` §3.6 and `world_bible/concepts/final/ashen_archipelago.md`, Cinderwick Under-Vaults has one of the coolest spatial concepts in all of Solvane: **a single monumental vertical cylinder holding a colossal turning Age II Silver Concord tidal axle.**

- **The four-way vertical anatomy:**
  - **Top:** Cinderwick's soot-choked brick bilge sewers drop in from beneath the Brass Quays.
  - **Middle (The Axle Shaft):** Colossal tidal-driven bronze cogs rotate slowly in sea-spray and steam, echoing with the **rhythmic metallic *knock*** of Auntie's Acre's tipping pressure lid!
  - **Side (Drydock Cove):** A hidden volcanic-blowhole sea-cave holds a **full beached Red-Sail corsair brigantine** (`delves/ship.rs` lineage, full walkable deck + rigging + captain's cabin!) lit by a single shaft of daylight from above.
  - **Bottom (Under the Keel):** Coin-lit submerged marble air-pockets lead into the **Governor's Drowned Treasury** directly beneath the ship!
- **Physical promise at the door:** Just beyond Cinderwick's sealed bilge grate, an iron grille (`Mechanism::grate`) looks straight out into the echoing central gear-shaft — letting you watch the giant bronze axle bridge turn past in the mist before committing to the sewer descent.

---

## 2. Solving the 5.2 km Dual-Entrance Geography (`map.json`)

In `data/world/veridia/map.json`, `cinderwick` (`[-1500, 3480]`) and `aunties_acre` (`[3240, 5650]`, `the_emerald_reef_sea_cliffs`) sit ~5.2 km apart across the sound, and Cinderwick already has 3 nearby subterranean sites we **must not overlap**: `drowned_dynamo` (`[-1370, 3005]`), `boiler_sink` (`[-1980, 3810]`), and `the_lost_assay` (`[-970, 3490]`).

**Clean placement design:**
1. **Primary Entrance — *The Sealed Bilge Grate* (`[-1560, 3625]`):** Cut directly beneath Cinderwick's western quay seawall (`harbour: [-1500, 3610]`), keeping `>= 420 m` clear of `boiler_sink`, `the_lost_assay`, and `drowned_dynamo`!
2. **Secondary Physical Sea-Gate — *Smugglers' Sea-Arch* (`[-1420, 3780]`):** Carved into the basalt sea-cliff south-east of Cinderwick harbour (reachable by swimming/coastal ledge at `y ≈ 0 m` — opens straight into Wing 3's Drydock Cove behind a one-way barred sea-boom!).
3. **Optional Auntie's Acre Pressure-Siphon Link (Lore + Fast Travel):** Either keep Auntie's Acre (`[3240, 5650]`) connected via the **shared knocking Silver Concord cooling pipe** (a readable/interactive pressure-lid fixture at Auntie's Acre that quiets once you set Marlowe's bypass model in Wing 4!), OR add a sealed Concord Tide-Portal / sea-lock inside Auntie's Acre's cellar once cleared — avoiding an awkward 5 km empty tunnel while honoring the exact canon connection!

---

## 3. Four Interconnected Wings Around the Central Axle (Lv 28 → Lv 40)

| # | Wing | Depth (`y`) | Levels | Layout, Mechanics & Boss |
|---|---|---|---|---|
| **1** | **The Soot-Choked Bilge Sewers** | `+2 m` → `-12 m` | **28–32** | Brick aqueducts laced with leaking brass steam-pipes (`ThermalFissure` small vents) beneath Cinderwick's quays. An **oil-fall** splits the route cleanly: high brick ledge (single-pull `clockwork_arachnid`s) vs. low culvert (sneaking under a `red_sail_cutthroat` counting table!). Includes an iron-grate preview of the turning axle + a barred dry return stair straight back to the Bilge Grate. |
| **2** | **The Spinning Gear-Works** | `-12 m` → `-34 m` | **31–36** | Monumental cylindrical bronze-and-basalt shaft housing the giant tidal axle. **Tidal Gauge & Clutch Mechanic:** a bobbing brass gauge telegraphs axle alignment; pulling the **far-landing clutch lever** (`Mechanism::key_source`) locks a dry service catwalk in place permanently so solo/party followers cross safely without timing frustration. Rear service stairs let you pull ward housings singly. **Boss (Lv 37):** *The Tide-Clock Automaton* (`tide_clock_automaton` — `piston_strike`, `gear_shift_ward` 6 s `+200` resist window telegraphing "hold your nukes!", drops *Bronze Ley-Core Buckler*). |
| **3** | **The Smugglers' Drydock Cove** | `-10 m` → `-22 m` (sea level side bay) | **33–38** | Dramatic sea-cave lit by a **volcanic blowhole sunbeam** (`RainBreach` daylight shaft!) shining onto a **beached Red-Sail corsair brigantine** (`delves/ship.rs` hull + walkable deck, rigging, and captain's cabin). Tidal swell exposes the boarding plank; climbing the masts/sail loft (`0.656` + `Springheel`) gives a high scouting overlook & hidden cache! **Boss (Lv 34):** *Bilge-Baron Skrixx* (`bilge_baron_skrixx`, `red_sail_corsairs` — `swivel_cannon` 5 m AoE fire + 4 m knockback, `mend_self`). Cabin holds the **duplicate pilot's sighting frame** + 3 lamp-oil receipts (solves the decoy-beacon wreck mystery!). |
| **4** | **The Governor's Drowned Treasury** | `-24 m` → `-40 m` | **36–40** | Beneath the brigantine's keel! Reached by wading/diving through **coin-lit submerged marble air-pockets** (`StillWater` + taut glowing guide rope leading back to air + an internal barred dry drain stair back to Wing 2!). Opens into a dry marble vault with stone counting desks, `drowned_pirate`s, `tidal_elemental`s, and a lone `conclave_ritualist` guarding an **"opposed hooks" cipher ledger** pointing to *Vault of the Pale Conclave*. **Boss (Lv 40):** *Captain Marlowe the Drowned* (`captain_marlowe` — `twin_cutlass`, `ghost_broadside` 10 m AoE cold; guards the **Silver Concord Refuge Deed**, **Brass Pressure-Lid Bypass Model**, and black-market trade ledgers!). |

---

## 4. Signature Mechanics, Secrets & Faction Payoffs

1. **The Knocking Floor & Bypass Model (Cross-Zone Payoff):** Throughout the Under-Vaults (and on the floor of Auntie's Acre!), a subtle rhythmic brass *knock* pulses every few seconds. Defeating Marlowe and interacting with the **Brass Pressure-Lid Bypass** (`Mechanism::key_source`) silences the knocking at Auntie's Acre and resolves Bis the baker's quest!
2. **Rogue-Friendly Infiltration Twist (`data/factions.json`):** `red_sail_corsairs` gives **Rogues a `+300` class standing modifier**! Combining Rogue class standing with *Borrowed Stature* (`0.663`) lets clever Rogues scout Skrixx's drydock or slip straight to the Bilge Sewer counting table before breaking stealth — fitting the **Rogue Class Relic** (*Vein-Slicer of the Deep Umbral*, Stage 45 `explore: cinderwick_under_vaults`).
3. **Three-Way Evidence Choice:**
   - Return the **Silver Concord Refuge Deed** publicly to **Auntie's Acre** (protects the wreck town's salvage rights).
   - Hand the **Black-Market Trade Ledgers** to either **`cinderwick_trade_cartels`** (boosts Cartels & Tinkering access, hurts Valenport Admiralty) OR **`valenport_admiralty`** (exposes the Cinderwick decoy-beacon conspiracy, boosts Valenport Admiralty & Guard!).
4. **6 Named Rare Hunts (`Camp::named`):**
   - Wing 1: *Pipe-Fitter Scuttler* (Lv 30 brass clockwork arachnid) & *Tallow-Jack* (Lv 31 Red-Sail fence).
   - Wing 2: *Escapement-Seven* (Lv 34 runaway bronze sentinel) & *Brine-Surge* (Lv 35 tidal elemental).
   - Wing 3: *Quartermaster Barnacle* (Lv 36 drowned pirate in the brigantine's hold).
   - Wing 4: *The Opposed-Hook Factor* (Lv 39 Shattered Conclave courier guarding a hidden Star-Ash lens chest).
5. **10 Enchanted Caches (`Mechanism::reliquary` / `chest`):** Tucked in the brigantine's crow's nest (climbing!), behind the oil-fall, inside a locked gear-cage (teased through `Mechanism::grate`), and submerged in the coin-lit marble air-pockets — rolling `ashen_archipelago` gear (`clockwork_overdrive`, `springheel`, `treasure_seeker`).
6. **Proposed Under-Vaults Passive Treasure Aspect:** **`brine_balanced`** (boots or ring): prevents swim speed penalty and grants brief melee haste when knocked back or wading through water.

---

## 5. Bestiary, Models & Seeded Loot Plan

- **Models to map/create (`data/looks/creatures.json`):**
  - Already mapped: `conclave_ritualist` (`relic-conclave-ritualist`).
  - Fast wins using existing rigs/effects: `red_sail_cutthroat` (human/goblin pirate outfits in `humanoids.json` with red sashes & cutlasses), `bilge_baron_skrixx` (Goblin captain rig with tricorne/goggles + brass swivel-crossbow), `tidal_elemental` (`element_water` effect-body), `drowned_pirate` & `captain_marlowe` (barnacled skeleton variants with tricornes/coats + spectral sea-foam glow volumes).
  - Bespoke AssetGenerator / Creature silhouettes (high payoff): **Clockwork Arachnid** (articulated riveted brass legs + pressure-gauge abdomen — great showcase for AssetGenerator!) and **The Tide-Clock Automaton** (towering bronze horological guardian with spinning escapement gears in its chest).
- **Seeded Boss Drops to Author in `data/loot.json` (currently 0/5):**
  1. `bilge_baron_skrixx` (Lv 34): *Skrixx's Repeating Crossbow* (`ilvl 35`, rare bow/crossbow, `clockwork_overdrive`) & *Tinker's Goggles* (`ilvl 35`, rare head, `treasure_seeker` / crit).
  2. `tide_clock_automaton` (Lv 37): *Bronze Ley-Core Buckler* (`ilvl 38`, rare shield, spell-ward proc).
  3. `captain_marlowe` (Lv 40): *Marlowe's Brass Sextant* (`ilvl 41`, exquisite charm/offhand) & *Cutlass of the Sundered Tide* (`ilvl 41`, exquisite 1H sword, `clockwork_overdrive` / cold cleave).
- **Quests & Class Relics:**
  - Extends **Cinderwick** (currently capped at Lv 15) and **Auntie's Acre** (currently **0 quests**!) with a 4-quest Lv 28–40 mystery chain + 1 Cinderwick/Auntie's Acre daily bounty, bridging directly to *Vault of the Pale Conclave*.
  - Wires directly into **Rogue** (*Vein-Slicer of the Deep Umbral*) Stage 45 `explore: cinderwick_under_vaults` (`data/quests.json`).

---

## 6. Phased Build Roadmap

1. **Stage 1 — Cylindrical Gear-Shaft & Dual-Mouth `Warren` Blockout:** Add `cinderwick_under_vaults` to `map.json`, carve the 4 wings around the central vertical Gear-Works cylinder (`[-1560, 3625]` Bilge Grate + `[-1420, 3780]` Sea-Arch), place the `delves/ship.rs` brigantine in the Drydock blowhole cavern, and fill the submerged Treasury pools (`StillWater`).
2. **Stage 2 — Clockwork Axle, Clutch & Sluice/Drain Mechanisms:** Build the turning bronze axle + bobbing gauge + `Mechanism::key_source` clutch service bridge, blowhole `RainBreach` daylight beam, submerged guide-rope air-pockets + internal drain stair, and `Mechanism::barred` Bilge & Sea-Gate returns.
3. **Stage 3 — Corsair/Clockwork Models, Encounters & Seeded Loot:** Add Red-Sail outfits (`humanoids.json`), bespoke Clockwork Arachnid & Tide-Clock Automaton rigs, barnacled Marlowe rig, populate `encounters.json` (lazy camps + 6 `Camp::named` rares + sewer/deck patrols), and author all 5 seeded boss drops.
4. **Stage 4 — Cinderwick / Auntie's Acre Quest Chain & Visual QA:** Author the Lv 28–40 decoy-beacon & knocking-floor quest chain (with the Cartels vs. Admiralty ledger choice), calibrate lighting/water/blowhole contrast via `verify.py`, and run full co-op + save/reload checks.

---

## 7. Open Design Questions

1. **Moving axle bridge vs. clutch-switched bridge:** Should the bronze axle bridge physically rotate on a slow Engine kinematic cycle (with the clutch locking it permanently aligned), or start misaligned as a visible rotating backdrop wheel while the clutch extends a fixed safe `Walkway` across? (Fixed backdrop rotation + extendable/unlocked `Walkway` avoids moving-platform network jitter in co-op while preserving the exact visual!)
2. **Auntie's Acre physical link:** Keep Auntie's Acre linked via story/audio (the knocking pressure lid + quest payoff) while placing the physical Sea-Gate on Cinderwick's south cliff, OR add a one-way unlocked Silver Concord sea-siphon portal from Auntie's Acre's cellar once Marlowe falls?
3. **Underwater breath tension:** Should the coin-lit air-pockets under the keel be a short 10–15 second swim with clear glowing air-domes (atmospheric, never frustrating), plus an unlockable dry drain valve on the far side for corpse runs?
