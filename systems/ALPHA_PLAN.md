# Alpha implementation plan

Agreed with Arnd on 2026-12-06. The discussion copy, with the UI concept pictures and diagrams, is
the Claude Doc "Solvane alpha: implementation plan" (https://claude.ai/artifact/5ig5UrmSDSK2ibsBhbKz91).
This file is the version later work builds from; change it here when a decision changes.

## Veridia playtest route (December 12)

At level one, look for a gold mantle at market. Ask Nellis Stern in Valenport,
Fenna Crust in Brambleford, Urda Redclay in Grom Vash or Bryn Pine in Oakhaven.
Take the local errand and return for an upgrade. Make a choice and check
the standing changes in the journal. Follow the local trail through a
landmark, a hunt, a clue recovered from loot and a decision at the market.
In Valenport a paladin or necromancer can question a witness instead of
hunting. Recruit company from the pause menu or play alone.

Follow the Downs leads at Millwright's Crossing and the harbour. In Oakhaven,
follow Aldric Thorne's scout report through Split-Tooth and the mouth of the
Gnollcrag. Finish **The Gorge Watch**, **The Kennel Watch** and **The Third Call**
in order. Check that the market hears the outcome after the return from Ironmaw.

Counting only one branch per choice, the 33 quests available below level
16 across all four starts pay at most 21.0% of the XP needed to reach 16,
up from 8.8% for the previous 17. This is a content budget across all
markets. Most players will visit fewer. Use the [first-hour routes](../docs/TESTING.md#first-hour-routes)
to record XP by source, travel and recovery separately. Measure a timed
playthrough including exploration against the 35% target before adjusting
the curve.

### Starter route measurements

The first automated pass on the 0.314 map completed all six hand-ins per
route. It used the real starter rings and flat travel. The driver went
on hunting until 60 minutes and did not visit a trainer. The share includes
discoveries. Time to the last hand-in is in minutes and seconds.

| Start and class | Last hand-in | Level at 60 min | Deaths | Quest and discovery XP share |
| --- | ---: | ---: | ---: | ---: |
| Valenport paladin | 21:12 | 5 | 5 | 59.7% |
| Oakhaven magician | 17:36 | 6 | 0 | 37.1% |
| Brambleford ranger | 18:07 | 6 | 0 | 44.0% |
| Grom-Vash warrior | 15:31 | 5 | 2 | 56.7% |

Bilge ooze killed the paladin five times, once before the last hand-in.
Both warrior deaths came afterwards. Check a solo melee player against a
single ooze and a linked group before changing its balance. Travel took
34–47 minutes per route, including the search for new targets after the
last hand-in. The next content gap is the transition out of these towns.

## The alpha

One playable slice: **Veridia levels 1 to 16** (Valenport, Suncoast Downs, Oakhaven and the Pineward
March) **with the Gnollcrag Warrens**, all 14 classes, real loot, 1 to 4 players in co-op. Seven
milestones (M0 to M6), each ending in something Arnd can try from main. Crafting is parked until the
game gets traction; `crafting.json` stays as it is.

Three choices carry the plan:

- **One rules code.** The game runs the same `rules` crate as the simulator. `Fight` grows from a line
  into the 3D world, so the balance work stays true in the game, and the pins keep guarding it.
- **Everything the player does is an intent.** Keys, clicks, the demo bot and co-op guests all become
  one `Intent` value, applied in one place by the host. Solo is a host with no guests.
- **The UI reads, never writes.** Each screen draws from one view model built from the game state and
  answers with intents. The theme is data on an Engine `UiSkin` feature.

## Where we start (Solvane 0.028)

| Piece | Have | Missing for the alpha |
| --- | --- | --- |
| `rules` crate | 171 kit abilities and 44 utilities as data, one `use_ability`/`apply_effects` seam, loot roller, 91 item bases, economy, death, AI, quests, co-op rules, 27 pins | `Fight` knows one line, not a 3D world; no inventory or equipment model (the sheet uses a modelled kit); no save format |
| Engine 0.098 | characters with animation states, navigation, crowds, physics, particles, ribbons, decals, lamps, labels, floating text, save/load, egui HUD helpers, streamed terrain with grass | themed UI skin, gamepad input, weapon trails, nav on streamed ground (to check), animation layers, a character viewport in a UI panel |
| Actors 0.44 | MetaHuman creator (TypeScript); Rust port with MakeHuman humans, garments and an Engine adapter | MetaHuman in Rust; armour that reads as Solvane tiers; combat clips |
| AssetGenerator | 26 rigged Veridia creatures, variants, `prop.assembly` | weapons and shields (about 27 held kinds), item icons |
| gamehub | host-authoritative relay, snapshots, deltas, binary frames; Rust client and Solvane's `coop` crate (0.030) | a `solvane` app key on the server; near/far snapshot rates |
| Areas (own thread) | generated Suncoast patch with POIs | the rest of the slice |

## How the game is put together

A new `game` crate holds the Engine program; the rules stay in `rules`, Engine-free.

One seam per concern:

| Seam | Covers |
| --- | --- |
| `apply_intent` | every player action (keys, clicks, bot, co-op guest) |
| `Fight::use_ability`, `Fight::apply_effects` | every ability, proc and song |
| `Inventory::apply(ItemOp)` | every item change |
| the `Fight` event stream | every visual, sound, log line and damage number |
| the view model | every screen; a guest rebuilds it from snapshots |

### Fight in 3D

- Positions become 3D points. `rules` asks a small `Space` trait for distance, line of sight and facing;
  the simulator implements it on its line, the game with Engine rays. Simulator numbers must not move.
- `Fight` stops moving units itself: charges, leaps, knockback, fleeing and kiting become movement
  requests the game carries out with Engine's character controller and navigation, reported back
  through one seam.
- Units join and leave as mobs spawn, die and wake (stable ids). One `Fight` holds every awake unit near
  the players; far ones sleep. Rules tick at a fixed 20 Hz; Engine draws at frame rate and smooths.
- Events: cast started, hit, miss, crit, status on/off, death, proc, refused. Animation, VFX, sound,
  combat log and the optional damage numbers read only this stream. Each `Refused` reason has one
  short message in a table ("Out of range").

### Looks as data

- `data/fx.json`: each ability gets an archetype plus an element. Defaults come from the ability's own
  fields (damage type, target, area, kind), so all abilities have a look on day one; hand overrides only
  where it matters. Archetypes: melee swing, shot, bolt, beam, nova, circle, aura, pulse, summon, form,
  travel. Elements follow the 13 damage types and the four Loom strands. Sounds from Seed Audio, one
  per archetype and element, prompts kept beside them.
- Utilities are read in one place through their `world.json` tags (speed, fall damage, who sees whom,
  breath). Pets: follow plus four commands (attack, back off, guard, dismiss), each an intent.
- `data/looks/items.json`: item base + tier material -> model + material row. New items need new art
  only when they are a new shape.

### Weapons and armour

- Weapons: AssetGenerator `prop.assembly` specs, a few shape variants per held kind, with grip and
  sheath points; tier materials are material rows on the same mesh; rarity adds at most a faint rune
  sheen (chapter 06). Attached to the hand bone in a fight, back or hip when sheathed; shields on the
  forearm. The same models render the item icons.
- Armour: Actors garments on the MetaHuman body; four weights and eight slots map to garment pieces of
  the medieval kit. Per item only material and dye change. Short mantles instead of cloaks until cloth
  motion exists. Equipping rebuilds garment layers in the background.
- Combat animations: per weapon style (one-hand, two-hand, dual, staff, bow, unarmed) idle, attacks,
  block, parry, dodge, hits, death, plus casting clips.

### Inventory, loot, vendors, bank

- `Inventory` (in `rules`): 19 equipment slots, 16-slot backpack, 4 bags (8 to 16), coin, weight. Every
  change is `Inventory::apply(ItemOp)` (move, split, stack, equip, unequip, loot, buy, sell, destroy,
  repair), refusing with a reason. Nothing else edits item lists.
- The character sheet is built from equipped items (durability and death echo applied). A pin checks a
  kit rolled at the character's level matches the modelled kit within a few percent.
- Loot: `roll_drop` only; personal loot on a glowing corpse; auto-loot coin. Vendors per `economy.json`
  (6 Loom-Forged items per Solvanic day, buy-back of the last 10). Bank 32 slots per character plus the
  shared 16-slot Heirloom Chest. Items carry a stable id and their full roll; saves and co-op send the
  roll. Death per `death.json`; the gravestone shows on compass and map.

## UI theme

Decided 6 Dec: **brass orrery rings holding cracked moon-shard glass** for the HUD and play screens;
**living ink** for the map, journal and quest pages. Animated mock (the reference for the Engine work):
https://claude.ai/artifact/Vaxki2hheTqSQwM76n8WZz. Concept pictures and prompts are in the project files
under `ui-theme/concepts/`; mock source under `ui-theme/mock/`.

- Motion vocabulary: **turn** (rings rotate a notch on hover and open), **phase** (cooldowns fill like
  a moon phase, a glint on ready), **frost** (cooldown and low health creep over the glass as frost and
  cracks), **swing** (astrolabe arm to a new target, compass), **orbit** (loot arcs into its slot),
  **ink** (journal and map draw themselves on). Event animations 120 to 300 ms.
- Idle life (Arnd): slow ring ticks, small moons orbiting portraits, motes rising from the hotbar glass,
  buffs breathing a soft glowing aura, compass sway, target arm pendulum. No periodic sweep along the
  hotbar and no bobbing buffs (Arnd removed both). All loops switch off with reduced motion.
- Chapter 05 §5.3 (a HUD that recedes) holds: thin frames at rest, the motion is the signature.
- Engine `UiSkin`: one data file (nine-slice atlas, icon array, colours, two open fonts, motion curves,
  idle loops); themed widgets on egui (frame, gauge, slot with phase and drag and drop, tooltip, ring
  menu, tabs); one UI shader with parameter-driven effects plus flipbooks. Art: frame pieces, ability
  icons and about 45 item-kind icons from the image model, one style prompt per family.

## Screens

| Screen | Milestone |
| --- | --- |
| HUD (frames, 4 hotbars of 12, cast bar, buffs, compass, XP, threat rim, nameplates) | M1 plain, M3 themed |
| Combat log, spellbook | M1 |
| Inventory and equipment (live 3D paper doll), loot window, character sheet | M2 |
| Vendor, bank, map, quest journal, dialogue, rest and campfire | M4 |
| Character creation, main menu and saves, options and key binding | M5 |
| Co-op lobby | M6 |
| Crafting | after the alpha |

## Milestones

| | Lands on main | Needs from other repos |
| --- | --- | --- |
| M0 | Game skeleton: `game` crate, a walkable Suncoast patch, a baked MetaHuman, intents, demo bot under `verify.py` (done, 0.032) | - |
| M1 | Combat in the world: `Space`, 3D `Fight`, 20 Hz tick, event stream, fx.json, plain HUD, log, spellbook (first pass done, 0.042: Redjaw camps, the paladin's kit through intents, combat clips, blow timing, moon-glass combat HUD, walk map; still open: spellbook, `fx.json` and effects (spell-effects thread), weapons in hand (grips in Actors 0.48), click targeting, animation layers) | Engine weapon trails, animation layers; Actors combat clips |
| M2 | Items: `Inventory`, sheet from real items, loot, weapons in hand, armour looks, icons (first pass done, 0.057: inventory, worn sheet, loot from kills, weapons in hand, inventory screen and loot window, armour garments on the Actors-made player; see [ITEMS.md](ITEMS.md)) | AssetGenerator weapons and icons; Actors armour looks; Engine character viewport |
| M3 | The theme: `UiSkin` and the themed HUD and screens (HUD done, 0.065: compass, party frames, painted portraits for the player, the ten peoples and the Redjaws, target arm that swings with Tab, bags button, log always shown, place banner and refusals on the skin, `SOLVANE_DEMO=hud`; still open: XP bar (no XP yet), pet frame (no pets yet), chat (M6), threat at 90 %, nameplates) | Engine `UiSkin` |
| M4 | The living world: mobs awake and asleep, death and gravestone, vendors, bank, quests, map, journal | Engine nav on streamed ground |
| M5 | Characters and saves: creation with sliders, save format, menus, options, gamepad (first pass done, 0.074: character list and creation on the moon-glass skin, save files with versions and backups, game menu on Escape with solo pause, autosave; looks are Actors-baked bases per people mixed live in the game, see [SAVES.md](SAVES.md); still open: the 20 people bases (wardrobe thread), options and key binding, gamepad) | Actors bases per people; Engine menu widgets (0.151), gamepad |
| M6 | Co-op: host and guests through gamehub, lobby, replayed host logs | gamehub Rust client (done, 0.030: crate `coop`) |

## Decisions (6 Dec)

- **UI direction:** orrery rings with moon-shard glass; ink for map and journal (above).
- **Combat animations:** Mixamo mocap is the main source (Arnd, 6 Dec, replacing "Quaternius first"
  for quality): 298 clips (sword and shield, great sword, axe, longbow, magic, injured, adventure
  packs and single clips for monk, rogue, knockdowns, kneeling) in a private clip library
  (PrivateAssets `mixamo/clips/`), retargeted onto the MetaHuman skeleton at runtime with fingers
  (Actors 0.45 `ClipLibraryClips`, `setClipFingers`). Which clip plays for what is
  `data/looks/clips.json` (slots per weapon style, ability rules; `game::clips`). Quaternius CC0 (in
  the Actors human pack) fills sitting, drinking, picking up. The Mixamo files stay in PrivateAssets
  and reach players only inside game builds.
- **Characters:** baked MetaHuman presets for M0 to M4; the Rust port in Actors runs in parallel for M5.
- **Crafting:** parked.
- **Slice:** Veridia 1 to 16 plus Gnollcrag Warrens.

## How we check it

- The 27 pins and the simulator's numbers do not move when `Fight` goes 3D. New pins: sheet from real
  items matches the modelled kit; every ability has a look, sound and clip; every item base has a model
  and an icon; every `Refused` has a message.
- A demo bot plays each class for a few minutes under `verify.py` with `world.check` lines (the mob
  dies, the item lands in the bag, the sheet changes, nobody falls through the ground).
- Same seed, same game: a recorded intent log replays to the same result; co-op is checked by replaying
  a host log on a guest.
- Each milestone ships shots of the real game next to the UI concepts and scene references, as an
  artifact. Long builds and GPU runs go to PyrionDesktop; the alpha build is a Windows executable.
