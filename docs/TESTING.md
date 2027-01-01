# Testing the game: how a run steers a character

The [Palace of the Thirteenth Hour](../data/world/veridia/thirteenth_hour.json) is part of
Cinderwick. The two blue wells are west of town at (−1680, 3570) and (−1648, 3570).
Hold Jump to rise, move onto the bridge, then go south for Pella. North leads to the
Reading Light. Take the west bridge from the gallery, then go north to the library.
At the east door of the library, follow the lower fork and turn south at the spoons.
Walk west through the arch and reverse to return. The ordinary gallery remains open.

Run `cargo test -p solvane_rules --test quests pellas_breakfast` for the personal
hand-ins and both endings. The slow `cargo test -p solvane_game --test thirteenth_hour -- --include-ignored`
streams the landmark, checks the quay and posts, rides all four wells, walks the flights
both ways and checks that ordinary gravity resumes on leaving the arch.

For manual inspection, `SOLVANE_DEMO=0` and `SOLVANE_AT=-1664,96.3,3570,0`
start on the bridge between the Supper Wells facing the kitchen. Allow the
town to finish dressing on a cold start. In the kitchen, check that Pella
faces the approach, that the footman is translucent and that you can speak
to both across the counter. Repeat on the crown landing and from a guest.

To film the actual palace, use `SOLVANE_DEMO=film` with
[`ada_walk.json`](../calibration/webfilm/ada_walk.json) or the
[second angle](../calibration/webfilm/ada_side.json). Start at Cinderwick,
set `ENGINE_FIXED_DT=0.016666667` and see [the shot notes](../calibration/webfilm/README.md#inside-solvane).
The `ada_walk` destination drives the hero through normal movement and turning.
Omit camera keys for the player’s view. With keys, the camera is relative to
the threshold. The route owns the controls, so leave out yaw, actions,
events, subjects and stills. The log gives the frame and local up at each new stop.

The [inverted arch](../calibration/thirteenth_hour/README.md) has its own empty world.
Run `cargo test -p thirteenth_hour` for gravity, reversal, ceiling jumps and the return.
The muted GPU route needs 1,350 frames at 60 simulation steps per second to include
the hand-in check and the final side view.

For the [chalk window](../calibration/chalk_window/README.md), use the
`continent` calibration with `CONT_VIEW=window` for six fixed stops or
`CONT_VIEW=window_ride` for a continuous 640 m pass at `CONT_SPEED` m/s.
The stops check clearance against loaded voxels. The ride exits at the end
of the route. Use a fresh `ENGINE_HITCH_LOG` for each run.

This is for any agent (Claude, Codex, ...) that runs Solvane to check a change: what starts a
test run, how the character is moved in it, where to put it and the camera, what comes back, and
the rules for runs on Arnd's PCs. Everything here is read from the code (`game/src/main.rs`,
`game/src/bot.rs`, `game/src/*_check.rs`, `game/src/intent.rs`, `game/src/host.rs`); when the
code and this page differ, the code wins: fix this page.

## Open water

Run `cargo test --locked -p solvane_game --lib -- land::seabed shallows:: --include-ignored --nocapture`. The survey samples every fourth cell in each direction and prints a coastal channel, its heading and totals by habitat. Set `SOLVANE_REEF_STUDIO` to an output file to export the sampled reef, plants and ground for the [camera study](../calibration/seabed/concept/README.md).

To compare the beach, school, wreck and both ends of a real channel, use the continent camera with the game's fish, reef and expedition scenery. `CONT_VIEW=dive` follows the `shot_list` format. Heights are relative to the higher of the ground and zero, so a negative height puts the camera under the sea. Hold each shot long enough for the nearby shoals and shore scenery to load.

```sh
CONT_VIEW=dive CONT_HOUR=13.4 CONT_HERO_FRAMES=40 \
CONT_SHOTS='-1792,3775,1.62,-1745,3775,-6.8;-1750.5,3774,-0.78,-1749,3777,-1.03;-1738,3812,-1.57,-1735,3821,-2;-1275.56,3944.49,-7.12,-1262.75,3951.97,-7.12;-1265.19,3952,-7.22,-1274.54,3944.4,-7.52' \
ENGINE_VERIFY=target/dive ENGINE_VERIFY_FRAMES=200 ENGINE_VERIFY_SHOTS=40,80,120,160,200 \
cargo run --locked --release -p continent
```

For the waves use `CONT_VIEW=shot_list` with [the beach views](../calibration/surf/concept/README.md). Waves come every seven seconds, so take several shots of one view before judging it.

Check the anchor through the school, warm rims on near corals, sand between the banks and daylight through the far mouth. See [the reference](../calibration/seabed/reference/README.md).

For the [little animals](../calibration/seabed/concept/README.md#the-neighbours-in-the-sand) use the same camera at `-1755,3776.48,-1.47,-1751.87,3777.44,-2.36` (jar) and `-1752,3774.7,-1.59,-1750.13,3772.5,-2.38` (slate). In the game, approach from the side. The crab should scuttle sideways. The octopus darkens and leaves a single puff of ink, then looks out while you wait. Back away three metres and watch it return to the sand. Try targeting both. Neither should take a target or count for Teeth of the Comb. The book, buoy and expedition finds should still work.

For a GPU pass approach from both mouths with water breathing, swim through at mid-height and come back over the crest. Check the follow camera against the roof, collision at the sides and an unobstructed ascent at either end. Swim out of streaming range and return with a guest. Compare the rock and the clearance above it, check `hitch.log`, then revisit Salvage Beach and the siphon route. In a lake look for weed beds and silver or olive fish. Cross from deep water to shore and check for stranded fish and floating plants.

## Salvage Beach

Run the [Brass Coast](BRASS_COAST.md) checks without a renderer from the repository root.

```sh
cargo test --locked -p solvane_game --lib -- shallows waterproof_contract --include-ignored --nocapture
```

The slow test builds Veridia including its terrain pockets, places the reef, checks the approach and depth, scans the assembled meshes for z-fighting and samples a circuit of each fish. The host test checks the surface refusal, two independent divers, both discovery orders, the return bearing and Boro’s follow-up.

For the camera pass use a fresh level 1 character with no water breathing. Select **A Thoroughly Waterproof Contract** with Rissa Brass at Cinderwick market. Check the buoy from the Good Aunt on Salvage Beach, then swim east towards it. Compare [these three views](../calibration/outer_isle/concept/shallows.md) at normal camera distance. Look for shoals parting and regrouping, visible markings, rooted grass, a book legible against the shell and a clear way up. With default controls hold **C** to dive under the buoy, press **F** to inspect and hold **Space** to rise. Swim back west without the HUD. Check Rissa’s hand-in and ask Boro about **valve**. Repeat with a guest who finds the book before talking to Rissa. Verify personal credit after reconnecting.

### Beyond the buoy

Run the expansion and route checks from the repository root. Several tests load full terrain or town plans.

```sh
cargo test --locked -p solvane_rules --lib -- quests::coast --include-ignored
cargo test --locked -p solvane_game --lib -- shallows host::quests::expedition brass_coast quays:: seabed_hunters every_quest_person_has_a_look_and_a_post_in_their_town underways_ladders_refuges_and_deep_pulls_are_separate --include-ignored --nocapture
cargo test --locked -p solvane_game --test world_life -- every_alpha_region_has_its_named_rares all_rare_hosts_survive_on_the_native_terrain outer_isle_on_foot_from_the_first_ring_to_the_last_shift seabed_hunters --ignored
```

Check [these six concept views](../calibration/outer_isle/concept/expedition.md) in both directions. Start at the shed with the HUD hidden. Look for the helmet, the yellow buoy and the red mast. Talk to Tilda and step towards the bucket. Confirm the use key switches to inspection after the conversation. Follow the broken ribs to Pella and check the breath gauge inside and just outside each dome. Cross the kelp with Walk on and off, surface over each find, then look back towards shore. Compare the bell before and after the shutter repair. Check the net pier as a fresh guest, use the return ring and verify the character surfaces. Approach the Blue Hole with full air. Check the rim, down-current view, ascent and equipped character on return. Repeat with a pet and a water-breathing companion.

Check the six [event windows](BRASS_COAST.md#a-day-in-town) including a late arrival and both sides of midnight. Revisit after a storm, after each salvage claim and after leaving by gate. Confirm each event leaves a readable trace, conversation remains available and reloads preserve discoveries.

## The Hollow Sun

Set `WARREN_ID=hollow_sun` for the `gnollcrag` calibration. Leave the variable unset to visit Gnollcrag. See [camera views](../calibration/hollow_sun/reference/README.md) for a tour. In game, the two travel destinations are **The Hollow Sun · Pickers’ Gate** and **The Hollow Sun · Watch Gate**. Try the first as a level 5 player and check both directions at the junction with the northern wing. The wing name should only appear in the actual tunnel or chamber.

## The high streets of the Emerald Reach

Use a fresh test save. In GM Gate, choose **Towns → Sylvaris, Crown Crossing** or
**Towns → Vael-Root, Bough Walk**. The equivalent launch settings are
`SOLVANE_START=sylvaris:canopy` and `SOLVANE_START=vael_root:canopy`.
To test the public approach, use `:market` instead. Follow the east road to
the climb marked on the map. Walk up to the first tree, take the bridge
towards the central hall over the falls and trade on either side of its ring.
Save there, return and walk back down. Check the harbour from Sylvaris.

The slow island checks include `canopy_towns_keep_the_upper_floor_and_release_the_river`.
It checks both arrivals, the route from the lower market, the climbing deck,
character collision, upper trading posts, pool levels and eviction. The
`far_shores_have_dry_roads_there_and_back` test covers the surrounding roads.

## Guide, group frames and loot

The field guide runs for saved heroes during ordinary play. Demos suppress it.
Use the question mark beside the player portrait to browse lessons, mute tips
or restart them. Check that Escape closes the reader before the game menu.
Close an ordinary hint or leave it up for twelve seconds. Both should silence that
card across reloads. The opening badge directions stay up until dismissed or advanced.
Only closing a hint sets the dismissal flag. Try equipping
something unsuitable, then equip a valid item. Only the successful action
should demonstrate the gear lesson. A character can also earn that credit
with tips muted. Older saves keep their quiet cards without gaining credit.

After reaching level 2, talk to a level 1 recruit. Click their group row to target them
and compare both gauges. **Esc / Companions / Save and part ways** saves and
dismisses all local recruits. The fast tests cover guide actions, the combat
fade, resource selection and collecting a spider drop after another seat
takes its own pile. Use the filters `field_guide`, `recruiting_after`,
`group_rows` and `spider_clear` in the `solvane_game` library.

## Picking a quest in conversation

Run `cargo test --locked -p solvane_game --lib -- quest_ui::offers --include-ignored` for direct previews, eligibility, shared speakers and a headless pointer pass through Rissa’s book.

At level 1 talk to Rissa Brass by the market scales. Compare the first two quests without accepting either. Follow-ups such as the salvage claims should not be listed yet. **Brass in the Bilge** should appear only after a claim is paid, with its recommended level of 4 and, below level 3, its minimum. Jobs more than three levels ahead are only counted below the list. Select **One Badge, Two Owners** and choose **Take it**: the page should now say where to go, and **On my way** closes it. Visit Boro and return to Rissa. Pick a reward by its picture and choose **Hand in**, then **Wear it now** on the page that follows. Compare the two claims. Choose one and check that the other disappears. At Boro choose **Continue** beside the selected claim. Recheck a lore link and a volume at Tivik’s desk.

## Checking quest signs

Run `cargo test --locked -p solvane_game --lib -- quest_ui::signs world_map::destination --include-ignored` for the headless world, motion and map checks. Set `SOLVANE_SIGN_STUDIO` to an output file to export the prepared meshes and 240 frames of transforms used in the [studio previews](../calibration/townsfolk/concept/quest-marks.md).

On a GPU, walk toward Rissa, pause, then accept the badge. Watch for one greeting, a spin into sparks when the book closes and a ! again if she has more work, in the colour of its level. Compare Boro’s blue ? and Rissa’s gold ? after the conversation on the dial, atlas and over their heads. Check the lettering stays clear at street distance and close up, including a seated keeper. Walk behind a wall, hide the HUD, try both Interface settings and revisit the market at night. Check `hitch.log` for quest signs during arrival.

## Following a quest in 0.761

Stand at the scales with **One Badge, Two Owners** active. Turn in place. The arrow
beside the quest title should turn with your view and disappear in talking range.
After Boro checks the badge it should point back to Rissa. A visit to Salvage Beach
should point to the beach until you reach it.

Take **Teeth of the Comb** from Boro, already on your first visit. There should be no arrow to a crab.
Go south from the smithy and follow the water west. Look for lone level 1 crabs
below the quays, by the Way-Spire and along Salvage Beach. Fold the quest list.
Kill one without looting. Check for **Shore crab 1/2** below the target, then open
the bags. Close them and check that the notice resumes. Kill another and check for
**2/2** and **Return to Boro Rivet**. Unfold the list and follow the arrow back.

Compare falls at levels 1 and 5. Both should name a known attacker and allow release.
Only the latter should leave coin, a stone, an Echo penalty and XP debt. Also check
that a level 1 character can still retrieve a stone from an older save.

## Quests and pet controls in 0.762

Summon a pet with three quests active. The quest list should start below the portrait
on the left. The pet's six commands should remain clickable on the right, including
after folding and reopening either panel. Check that quest tooltips open to the right
of the list and the Field Guide leaves the rows clickable.

Fill the party, including a companion waiting to return. The three quest titles,
counts and applicable arrows should fit between the last portrait and the combat log.
Hover for full directions. Have a friend send a message, then hover the combat log
to expand it. Moving off the log should restore the list on the same page.

## Finding the smithy in 0.758

Take **One Badge, Two Owners** at the market scales. Close the conversation. With guide tips
muted, the **Active quests** header and first objective should still appear on the left below your portrait.
Fold the header and check that Boro’s name, bearing and distance remain. At the smallest
radius the dial should point beyond its western rim. On the big map choose **Near me**,
then zoom over the smithy until Boro and Mili separate. Use **World** to zoom out again.

Hail Boro beside Mili. Check that the pointer turns back towards Rissa, the list says
**Ready**, and the equipment offer names your class. Check the first reward in your bags.
With no active quests the list should disappear. With four, try the page arrows, hover
for full directions and click a row to track it. Check the same choice in the journal,
then click the tracked row again to return to automatic selection.

## The one idea: a test plays through intents

The game has no keyboard in a test run. A test steers the character the way a player's keys do:
it sends **intents** (`game/src/intent.rs`) to the **host** (`game/src/host.rs`), which owns the
rules, applies each intent and answers with events. Gameplay intents go in the replay log.
Party messages stay out of it. Keys, the demo bots, the scripted
checks and co-op guests all go through the same door, so a test exercises the real paths.

```rust
use solvane_game::intent::Intent;
host.apply_intent(who, Intent::Face { yaw_deg: 90.0 });          // face +X (east)
host.apply_intent(who, Intent::Move { forward: 1.0, right: 0.0 }); // run forward until told otherwise
host.apply_intent(who, Intent::Walk(true));                       // walk instead of run
host.apply_intent(who, Intent::Jump);
host.apply_intent(who, Intent::Move { forward: 0.0, right: 0.0 }); // stop
```

A move is **held**: `Move` keeps going until another `Move` changes it, like a held key. Send an
intent when what you want changes, not every frame.

### The intents that steer

| Intent | What it does |
| --- | --- |
| `Move { forward, right }` | Hold a move, -1..1 each, relative to the facing. Zero stops. Cancels auto-run when `forward` is not 0. |
| `Face { yaw_deg }` | Face this way. Engine yaw: 0 faces +Z, 90 faces +X; turning right lowers it. |
| `Walk(bool)` | Walk instead of run while on. |
| `Ride` | Mount or dismount outdoors with H. Use GM mode or buy the Greenhill Cob from a provisioner at level 15. Hold Shift to walk. Release it to gallop indefinitely at twice normal running speed. Check the left-side climb, full-speed gallop and return to the ground from both the rider and guest views. |
| `Shelter(bool)` | Report entering or leaving a building or cave. Entering dismounts the rider. |
| `AutoRun(bool)` | Keep running forward without a held move. |
| `Jump` | Jump once (refused in the air). |
| `Rise(f32)` | In deep water: +1 rise (Space), -1 dive (C), 0 float. |
| `SwimAim(f32)` | In deep water: where the swimmer looks, degrees (negative down). `Move` forward goes that way, so looking down dives. Within 8 degrees of level it keeps the depth. |
| `Target(Option<u32>)`, `TabTarget` | Target a unit (the fight's unit id) or clear; the next foe. |
| `AutoAttack(bool)` | Swing at the target whenever in reach. |
| `UseAbility(id)` | Use an ability of the kit on the current target (`data/` ability ids). |
| `StopCast` | Stop the cast in progress. |
| `CancelBuff(status)` | End one of one's own buffs, as a click on its icon does (a foe's debuff stays). |
| `Loot { corpse, index }` | Take one thing (or all, `None`) from a corpse. |
| `Hail { person }`, `Ask { person, keyword }`, `AcceptQuest(id)`, `AbandonQuest(id)` | Talk and quests (`quests.json` ids). |
| `Trade(TradeOp)`, `Exchange(ExchangeOp)`, `Item(ItemOp)` | Vendors, player trades, inventory. |
| `Augment {..}`, `SetBars(..)` | Augments and action bars (out of a fight). |
| `Portal { ability, to }` | Cast a portal spell to an attuned travel node. |
| `Gm(bool)`, `Cheat(Cheat)` | The GM switch and the cheat menu's deeds (see "Cheats" below). |

`Moved { .. }` is only for co-op guests reporting their own motion; a test never sends it.

### Putting the character somewhere

`host.put_player(who, [x, y, z], yaw_deg)` puts the player down at once (demos and shots). The
game then waits for the ground there to stream in before the body takes part in physics again
(`game/src/arrival.rs`), so give it a second or two before you walk. Any far jump that is not a
portal goes through `Arrival::put` in play code; `put_player` is fine in a check. Ground height
for a spot: `continent.height(x, z)`; water surface: `continent.water_level(x, z)`.

### Reading back where the character is

- `host.player(who)` gives the `Avatar`: `feet`, `yaw_deg`, `grounded`, `speed_mps`, `swim`
  (`swimming`, `under`, `breath_used_s`), `region`, `site`, `kit`.
- `solvane_game::view::combat(&host, who)` gives the HUD's view: health, target, casting.
- `host.take_events()` is the event stream (`Event::Water`, hits, deaths, quest and trade
  events, `Event::Cheated`, ...). In `main.rs` the frame loop already takes them once a frame and
  hands each to the checks (`c.saw(&e.event, who)`); add yours there.
- `world.world_transform(me)` is where Engine actually put the body this frame.

### Directions and places

Metres, Y up. Map x and z are world x and z. Yaw 0 faces +Z = **south**, 90 = east (+X), 180 =
north (-Z), 270 = west. To face a point: `yaw = (px - x).atan2(pz - z).to_degrees()`. A top-down
map drawn with x right and z up is mirrored north-south.

## Ready-made test runs (`SOLVANE_DEMO`)

A verify run (`ENGINE_VERIFY`, set by `verify.py`) or any `SOLVANE_DEMO` starts the game
**directly in the world**, without title or character screens, as Lorenzo, a human paladin of
level 10 (`Kit::default()`), muted, on default settings, keeping no options or saves. Then:

| `SOLVANE_DEMO=` | What the run does | Code |
| --- | --- | --- |
| unset (verify run) or `1` or any other value not below | The **fight bot**: walks a path round field walls towards the Redjaw lookout camp, pulls its first foe with Flash of Dawn, fights with auto-attack and Sun-Lance Smite, heals when low, stops when it is dead. | `bot.rs` `FightBot`, `main.rs` "The demo:" |
| `0` | Direct start, **no bot**: the character stands still. Use this for your own steering, shots, perf runs. | |
| `items` | A one-hit gnoll before the player, its loot (seeded rare mace), the inventory screen, the weapon in hand. | `items_check.rs` |
| `hud` | Three companions and three Redjaws; target, tab, fight; opens the first companion's orders panel at 6 s; a ranger companion burns the target (its debuff row); checks the HUD had all it draws. | `hud_check.rs` |
| `portal` | A wizard who knows the West Way-Spire opens a portal there and walks through. `SOLVANE_PORTAL_SIDE=back` walks round the doorway and looks from behind. | `main.rs`, `portals.rs` |
| `passage` | Give it an isolated `SOLVANE_SAVES` directory and leave `SOLVANE_START` unset. A new level-one goblin warrior starts at home, goes to Ell Quayside at the exterior Way-Spire and takes the free way to Verdant Landing. Allow 960 frames. Check `portal_step` 3 and the far-side floor and movement checks. | `main.rs` |
| `painting` | With the dungeonometer in the bags up to a picture of the Grand Athenaeum, into it and out at the place it shows. Start with `SOLVANE_START=cinderwick`; `SOLVANE_PAINTING=<id>` names the picture (the Sky-Roost). | `picture_check.rs` |
| `gate` | A GM opens the Gate to a line of `data/world/veridia/destinations.json` (`SOLVANE_GATE_TO=<id>`, default `oakhaven`) and walks through. `SOLVANE_GATE_SINK=<m>`: the far door that deep. | `gate.rs` |
| `inn` | Needs `SOLVANE_START=<town>:inn` (or another open house). Allow 720 frames. The demo sends the same explicit door request as the interact key, as does the hollow walk. Check `hinged_doors_opened`, `walked in (m past the door)` and the floor check after crossing. | `main.rs` |
| `quests` | Before a quest giver: hail, take the quest, open the journal. `SOLVANE_QUEST_GIVER=<person id>`. | `quest_check.rs` |
| `factions` | With a scratch `SOLVANE_SAVES`, check a new Morvath human necromancer beside the watch, then open J → Factions. `SOLVANE_FACTION_RACE=elf` or `sylvan` keeps a new ranger at the woodland start. For either woodland race, `SOLVANE_FACTION_WALK=road` passes under the bridge and `stairs` walks up to a porch. `inside` continues through the green cottage door to Rowan. Use `ascent` for the upper stair, `bough` to walk from Aelwen across the side bridge into Sedge's shop or `sky` to cross the highest span. Allow 1,200 frames and check `pineward_remaining_m` and `pineward_height_error_m` are within one metre. Check `watch_seconds` exceeds 12 and `pineward_stock` is positive indoors. Leave the start unset. Check `watch_seconds` reaches at least 8 and inspect `starter_standing`. | `main.rs` |
| `watch` | With `SOLVANE_START=<town>`: before the first guard of the watch once it stands. | `main.rs` |
| `trade` | Before a vendor: wares, buy, sell, buy back; then a second player trades with them. `SOLVANE_VENDOR=<person id>`. | `trade_check.rs` |
| `services` | A level 10 paladin visits the town's innkeeper (bind, meal, room with a gravestone waiting), grave-keeper, banker (vault in and out) and Hall of Arms master (learns a lesson). Use `SOLVANE_START=valenport`; town runs need the PC. | `services_check.rs` |
| `augments` | A Searing rune goes into the bags, the augment book opens on the first ability (its full description on the card), the rune is set into it, the timed change, then the pet window of an Earth Elemental over the book (7 s in). | `augment_ui.rs` |
| `bars` | The action bars window, an ability dragged onto bar I, bar II shown. | `bar_ui.rs` |
| `tree`, `fence` | Put 5 m before the nearest trunk (fence), walk straight at it; checks the body stops against it. Under low branches `tree` with `SOLVANE_AT` also shows what the player's own camera sees there. | `solids_check.rs` |
| `trail` | Along a **trail** of the open land (`SOLVANE_TRAIL=<region>/<id>`, default the first one): puts the clock to an hour in which it lies there, stands at three places of its way for 4 s each, then before its end, and digs up what is buried. The trail is seen whatever the cunning. Start near its end (`SOLVANE_AT`). Checks that it has a way and that what is buried can be dug up. | `trails/check.rs` |
| `event` | A world event now (`SOLVANE_EVENT=<kind>` of `data/events.json`, default `fallen_star`): stands 21 m from where the star lands and watches it come down; `low_tide` stands on the beach, then before the cave once the sea is out (start within 2.6 km of a shore); `migration` stands beside the herd's way (start in open country, such as `SOLVANE_AT=3700,30,-350,70`). `moon_night` stands by the glade, `white_stag` beside the stag, `whale_passage` stays on its coast and looks out. `merchant_ship` stands before the stall (start within 2.6 km of a landing, and report `captain_sells`). Several kinds with commas between them (`moon_night,low_tide`) come one after the other, four seconds each; one that finds no place gives way to the next (name it twice to look twice), and `moon_night` sets the clock to the evening. `SOLVANE_CLOCK=3` hurries it. Reports `event`, `event_landed`. Start on open land (`SOLVANE_AT`). | `events/check.rs` |
| `kill` | A pack at its kill and the birds over it, first from 260 m, then from 14 m; then a run until birds fly up. Nothing attacks. Start with `SOLVANE_AT` 200 to 400 m from a group that hunts, and set `prey.found.chance` to 1 in `data/ai.json` for the run. Checks that one of the pack ate and that birds rose. | `kill_check.rs` |
| `swim` | Put on a beach before deep water: walk in, swim out, dive by looking down, come up, swim back. | `swim_check.rs` |
| `climb` | Put before the nearest tall wall (house, town wall, cliff): climb up, then down. | `climb_check.rs` |
| `death` | Walks a few metres east, falls (cheat Die), lies with the release panel up, releases, wakes at the bind point, runs back to the gravestone and recovers it. | `death_check.rs` |
| `recovery` | Health and mana to 15 % (cheat `Fill`), stand 3 s, then sit: the recovery chevrons beside the portrait (dim and slow when low, gold rim and faster when sitting). Allow 600 frames; checks `low mana lights under a third of the stack` and `sitting speeds recovery up`; all chevrons light at the best rate there is now (pool full, same buffs and sitting). | `recovery_check.rs` |
| `veyn` | Walk the last 20 m of Blight Road, light the pyre, cross the yard, undo the bolt from the garden, read the ledger in the arcade, open the glasshouse, inspect the label and unbar the herb store. Open the nave and unbar the choir. Read the register, find VII, release the postern from inside and reach the reliquary. Return by the drain and garden. Use a fresh save and 11,000 frames. Check `veyn_legs` reaches 48 and `veyn_crypt_depth_m` is near 8. This is a route test with aggro disabled. The mist still cycles. A supplied `SOLVANE_TOUR` returns the camera to the walker after its last second. | `keep_check.rs` |
| `keep` | Walk into the closed Duskhollow bars, visit The Last Reins in the stables, climb the rear gallery, walk down into the crypt and back up, pull the inner lever and leave through the arch. Use a fresh save and 4,400 frames. Check `keep_legs` reaches 19, `keep_crypt_depth_m` is near 21.5, `keep_gallery_rise_m` is near 2.4 and `keep_blocked_s` exceeds 0.6. Set `SOLVANE_KEEP_FEAST=1` instead for the 25-leg seal, gallery, pantry and kitchen shortcut circuit (fresh save, 5,600 frames). Set `SOLVANE_KEEP_BELL=1` for the extended 38-leg route up the east stair and back down the west (fresh save, 8,000 frames). Check `keep_belfry_rise_m` near 4.54 and both discoveries. Use `SOLVANE_KEEP_VAULT=1` for all four wings (fresh save, 16,000 frames). The walk releases the sluice, waits for the reliquary, takes the signet, crosses the violet door and returns by the kitchen shortcut. Set `SOLVANE_KEEP_WAKE=1` for the separate sentry check. Watch the gargoyle perch, wake on aggro and attack in `mob_states_seen` (1,000 frames). | `keep_check.rs` |
| `harbour` | Walk from Valenport market through the gate, up the ramp, out along each pier and back. Allow 14,000 frames. Require `harbour_complete` and green movement and floor checks. | `harbour_check.rs` |
| `hollow` | Walk into the first chamber and back with aggro off. Set `SOLVANE_HOLLOW` to the id of a small cave (default `saltwick_cut`, or a delve such as `korrath_basalt_sump`). Allow 2,700 frames. Check `hollow_phase` reaches 2, with both crossing checks green. |
| `summon` | Cast the selected summon at its unlock level. Run at least 420 frames to check that it appears beside the caster. With the default Earth summon, set `SOLVANE_PET_PAIR=1` and allow 650 frames to check a second element, the selector and the signed recovery rate. | `pets.rs` |
| `spells` | [Spell effects](#spell-effects) on a scout. Add `SOLVANE_FX_REEL=1` for the full library and overlap test. | `spell_check.rs` |
| `pet` | As `summon`, then walk, run, stop and engage a scout. Allow 930 frames. Add `SOLVANE_PET_CONTROLS=1` for the six pet orders during the same walk and fight. Verify `pet_stay`, `pet_follow`, `pet_attack`, `pet_passive`, `pet_aggressive` and `pet_defensive` in the report. Outside verify the demo exits 12 seconds after casting for a real-time `hitch.log` check. Check `pet_model`, `pet_states` and `pet_strike` in the report. Both demos accept `SOLVANE_PET` from `data/mobs.json` (`earth_elemental` by default, `fire_elemental`, `air_elemental`, `water_elemental`, `bone_servant`, `bone_vanguard`, `spirit_wolf`, `mirror_thrall`). | `pets.rs` |
| `coop` | A friend joins from this same process and fights beside the player (in-memory relay, no server). | `coop.rs` |
| `coop-guest` | This window is the guest; a host without a screen runs in the same process. | `coop.rs` |
| `front` | The front end scripted: create a character (`SOLVANE_FRONT_PEOPLE`, default `orc`; `SOLVANE_FRONT_CLASS`, default `shaman`), enter, save. `SOLVANE_FRONT_SHOT=human,elf:athletic,dwarf:broad` shows each for three seconds. A people alone opens the portrait. Append a build name to show the full figure with the Body panel. Choices are `natural`, `lean`, `athletic`, `broad` and `curved`. A page of the face sliders (`human:details`) opens it on a random face. A disposition opens Persona. Use `SOLVANE_FRONT_SHOT=human:mischievous,human:warm:laugh,human:stern:anger` to see the same portrait change its resting expression and play two temporary gestures. Use the button labels, case insensitive. `SOLVANE_FRONT_OVERVIEW=<class>[:<level>[:<ability>[:pet&#124;show]]]` opens the class overview instead of beginning (`necromancer:20:animate_bone_servant:pet` shows the pet window over it). Use `necromancer:1:funeral_procession:show` for the selected power at 3 s and the live demonstration from 4 s. Check the three skeletons after 7 s and `front_dojo_rounds` in the report. | `front.rs` |
| `newcomer` | A **new player's first minutes** as they see them, with hint cards and the quest tracker on. It covers `front` creation, the walk to Rissa and her first job, Boro and the crab fight, loot, the reward and a first defeat. A picture with the UI of each moment goes to `SOLVANE_NEWCOMER_OUT` (default `newcomer`, `NN-<moment>.png`), then the run ends; a moment that does not come within 240 s of play fails its check. Needs `SOLVANE_SAVES` pointing at a scratch folder. Run it without `verify.py` in the cloud (real time; the town takes 10 minutes or more to load without a GPU, and about 13 GB). | `newcomer_check.rs` |
| `menu` | The `front` demo, then Save and quit to menu after the save: the play is dropped, the world reset (`World::reset`) and the title room made again in the same process; The first play leaves at 30 s; Continue at 12 s in the title room enters with the same character again. Checks: the world is empty after the reset, and both plays' front checks. Reports `menu_trips` (1), `plays_entered` (2), `census_play1`/`census_play2` (25 s after entering) and `census_menu1` (title room, 8 s after the return); `front_save_diff` names the fields when the save check fails. Needs `SOLVANE_SAVES` pointing at a scratch folder and enough frames for two loads. `SOLVANE_MENU_TRIPS=<n>` makes n trips (hunting leaks, see [below](#hunting-a-memory-leak)). | `main.rs` (`ToMenu`) |
| `veil` | A level 14 wizard casts Invisibility: the body turns to bending glass (`aura_veil`) and the weapon in hand goes unseen; at 7 s the buff is ended as a click on its icon does (`Intent::CancelBuff`). Allow 780 frames. Checks `invisibility veils the body` and the three `a click on the buff ...` checks. | `veil_check.rs` |
| `abilities` | The **ability sweep**: two level 60 warriors (Bram, Hild) who do nothing and three training dummies (`mobs.json` `training_dummy`: 10,000 health, a tenth off every damage type, no regeneration, never fight back) stand before a level 60 human tester. The tester takes each class in turn (`SOLVANE_SWEEP_CLASSES=cleric,wizard`, default all) and uses every ability on its sheet (`SOLVANE_SWEEP_ONLY=solar_bolt,...`, default all): foes' abilities on a dummy (area ones on all three, in a fight), friends' on a warrior, wounded first for heals, felled first for a resurrection, 18 m away for a call; a chant on the dummy to interrupt, a status to cleanse, the kind a target must be. Shots without the HUD while it casts, on impact and after, then each effect is checked against the data (hits and heals against the formula, statuses on whom they should reach, their mods and ticks, interrupts, cleanses, moves, summons, pools, threat, the world spells). Writes `report.json` and `report.html` with the pictures to `SOLVANE_SWEEP_OUT` (default `ability-sweep`) and ends the run. All 14 classes take about 20 minutes of play; the same sweep without pictures: `cargo test -p solvane_game --lib every_ability_does_what -- --ignored` (seconds). | `ability_sweep.rs`, `host_training.rs` |
| `look` | The **look sweep**: puts the player down at every place `SOLVANE_LOOK` names (`towns`, `houses`, `dungeons`, `delves`, `pockets`, `land`, `travel`, `camps`, a destination's id, `rooms` or `rooms:<dungeon>` for every chamber, `wild` or `wild:<region>` for three spots of open land in every region, `wild:<region>/2` for one of them again, `at:x/y/z`, or `at:x/z` on the open ground there), runs Engine's three finders there (faces that flicker, things that hang in the air, faces seen from behind, where nothing is drawn), writes a line a place into `SOLVANE_LOOK_OUT/found.jsonl` (default `look-sweep`) and takes `SOLVANE_LOOK_SHOTS` pictures (default 4). `SOLVANE_LOOK_PART=2/5` does the second fifth, `SOLVANE_LOOK_FAR` metres of land are drawn (default 1500). Read the findings with `python3 tools/look_sweep.py look-sweep`. Reports `look_places`, `look_flickering_spots`, `look_hanging_things`, `look_seen_from_behind`. Meshes stay in RAM: allow 16 GB. Run it without `verify.py`. A tool for a sweep now and then, never part of the check. For the stone of a town alone, without a window: `cargo test -p solvane_game --lib -- --ignored no_face_of_a_town_flickers` (slow; prints each cause by source line), and `nothing_of_a_town_hangs` for what hangs in the air (`FLICKER_TOWN=<id>` checks one town). The same for dungeons (`of_a_dungeon`, `DUNGEON=<id>`), Duskhollow Keep, Saint Veyn and Thornwall (`no_built_site_hangs`, `DUNGEON=keep`, `veyn` or `thornwall`), camps and stations (`no_camp_hangs`, `CAMP=<part of an id>`), the small places with the signposts (`no_small_place_hangs`), wonders (`no_wonder_hangs`, `DUNGEON=<id>`), what the land lays at its natural places (`nothing_the_land_lays`, `LAND=<kind>`, `LAND_EVERY=8` for each eighth), the banks of every river and brook (`nothing_along_running_water`, the same switches) and embassies (`an_embassy`). | `look_sweep.rs` |
| `film` | **Films the game** for the web page: `SOLVANE_FILM=<script.json>` names scenes (a destination or a spot, the hour, the weather, the camera's keys, what the player does), every frame of a scene goes to `SOLVANE_FILM_OUT/<scene>/00000.png` (a scene with `still` gives one picture a key, `<scene>-0.png`). To time a moving camera after settling without saving pictures, set `SOLVANE_FILM_BENCH=1` and unset `ENGINE_FIXED_DT`. The log gives frames, wall seconds and mean fps per moving scene. For capture set `ENGINE_FIXED_DT=0.0333333` for 30 frames a second, `ENGINE_WIDTH` and `ENGINE_HEIGHT`; run it without `verify.py`. `SOLVANE_LOOK_FAR=600` draws only that many metres of land, so that a town fits into a machine with 16 GB. A scene with `great` calls that great beast of the region and looks after it. The format is at the top of the file; scripts and what came of them: [`webfilm`](../calibration/webfilm/README.md). | `film.rs` |
| `dialog` | The **ability dialog** on each ability of `SOLVANE_DIALOG=<class>:<level>:<ability>,<ability>,...` in turn: the dojo in its pane uses it on training dummies; a picture with the UI of each as its second round goes off to `SOLVANE_DIALOG_OUT` (default `ability-dialog`), the next after the third round, then the run ends. Checks `the dojo used every ability of the dialog demo`; reports `dialog_demo_seen` (each ability and its rounds). Run it without `verify.py` in the cloud (real time: the fixed verify step is slow there). | `ability_dialog.rs`, `dojo.rs` |
| `title` | The title screen: a plate picked at 8 s, New Character at 12 s. `SOLVANE_TITLE_PICK=continue`, `settings` or `none`; `lever` picks nothing and throws the monster-density lever to High at 6.5 s and Low at 8 s (reports `density_lever_deg`); `drum` rolls the XP drum up to ×2 from 6.5 s and down to ×0.2 from 9 s (reports `xp_rate`, `xp_drum_clicks`). The room alone, in a minute: example `title_room` ([how](../calibration/title/README.md)). | `title.rs`, `title/population.rs`, `title/xp_drum.rs` |

The module comment at the top of each `*_check.rs` has the exact verify command it was made for.

## Things one walks through

Slow tests hold what is drawn against what stops a body (Engine's `World::find_walk_through`), without
a window or a GPU. They cover what is wider than a hand and stands where a body would meet it:

| Test | What | One of them alone |
| --- | --- | --- |
| `nothing_solid_the_land_lays_is_walked_through` | every natural place, a spot in each of the great places under the sea, the beach | `LAND=tor`, `LAND="sea wreck"`; `LAND_EVERY=4` with `LAND_FROM=0` to `3` shares them between four cores |
| `salvage_beach_dive` | Salvage Beach, its reef and its finds | |
| `no_camp_hangs_in_the_air_flickers_or_is_walked_through` | camps and stations | `CAMP=<part of its id>` |
| `no_small_place_hangs_in_the_air_flickers_or_is_walked_through` | small places, signposts, milestones | |
| `nothing_solid_in_a_dungeon_is_walked_through` | dungeons (the last one, `veil_of_flame`, takes more than 15 minutes and 6 GB: run the others one by one, or stop there) | `DUNGEON=<id>` |
| `nothing_solid_in_a_town_is_walked_through` | towns | `FLICKER_TOWN=<id>` |
| `no_creature_stands_inside_a_towns_things` | the other way round: creatures placed at a town or on its landmarks stand clear and can walk away | `FLICKER_TOWN=<id>` |

A name that fits nothing makes the test fail and lists the names there are, so a passed run has checked
something. A quarter goes by its town: Iron Gate is part of `khaz_durn`, Winter Moot of `kraghold`.

What was there before the finder is listed in `game/src/faults/walked_through.json`: the most spots of a
thing in one place. A test fails when there are more, or when a thing is not on the list. After giving things
bodies, run all places of that kind with `--nocapture`, and
`python3 tools/walk_through_known.py <output files>` writes the smaller numbers. In the running game
`ENGINE_WALK_THROUGH=1` prints what is near the camera. `SPOTS=1` prints where each spot is.

A new body in a dungeon may shut a way or stand where a creature does. `walk_authored_wings`
(`DUNGEON=<id>`, half a minute each) names what stands in the way and the nearest free place.

## Spell effects

Use the approved, muted verify workflow below with isolated saves and a
fresh output folder. Set `SOLVANE_DEMO=spells`, `SOLVANE_SHOT=landscape`,
`SOLVANE_HOUR=10`, `SOLVANE_WEATHER=clear` and `SOLVANE_CLOCK=stop` for the
daylight comparison. The script selects a level-one elf enchanter and
a Redjaw scout. Leave the start and character overrides unset.

- Allow 945 frames for the live encounter. The script sends Mesmerize and
  Mind-Fracture through the host. A resist can add 180 frames per retry,
  twice at most. Read `spell_retry_delay_s`, `mesmerize_aura_s`,
  `mind_fracture_hit_s` and `mesmerize_off_s` in the report. The last two
  should match. Mesmerize shows the tear side-on, then Mind-Fracture shows it from behind the caster.
  Suggested shots at 60 Hz are 180, 288, 459, 468, 639, 649,
  657 and 671. Compare the same phase when retries differ.
- For a visual inventory, add `SOLVANE_FX_REEL=1`. Count the JSON files in
  `game/assets/fx` as N and allow `660 + 180 × N` frames at 60 Hz.
  This plays loaded effects directly on the same pair without combat.
  Clips start at frame 120, then every 180 frames by filename with moments
  last. Capture a tick about 6 frames in, a sustained aura 60 frames in
  and a flight 51 to 56 frames in. The portal clips show the emitted
  effects only. Use the portal demo to see the actual doorway.
- The overlap begins around frame `240 + 180 × N`. Compare
  the sign on both bodies while a ward and three psychic bolts at different
  powers overlap. Check `fx_reel_frames` for the exact sequence,
  `fx_reel_started` for all `N + 6` cues and `fx_reel_remaining` for zero.
  For simultaneous summon arrivals see [the elemental scene](../calibration/elementals/reference/README.md#summoning).

## First-hour routes

The accelerated playtest is a slow check. After approval, follow the PC rules
below and run it from the workspace root with a fresh local report path.

```powershell
$env:SOLVANE_MUTE = "1"
cargo run --locked -p solvane_game --example first_hour -- "$env:TEMP\first-hour.json"
```

The baseline driver explicitly selects the six historical starts. The
goblin Warrior takes the Cartel claim through *The Price of a Kitchen*.
The drakeborn Wizard does the cup errand and uses the Concord tide dial
through the host. The human Paladin, elf Magician, halfling Ranger and orc
Warrior each follow six local quests. After their last hand-in they hunt
in the starter ring until the hour ends. After death they release at bind
and resume from their journal.

The driver previews the real hand-in and picks the first upgrade, or the
first item when none improves the kit. Compare the time of the first
offer with the first equipped upgrade. The report also records level
events, XP sources, hand-ins, deaths, attacks that interrupted a cast and
time spent travelling, fighting, recovering or waiting for eligible prey.
The script skips training, augment spending, recruitment, dungeons and
Wonders. An incomplete route fails after writing its problem and elapsed
time. Keep partial runs separate from full hours.

### Opening baseline on Veridia

Measured with the 0.741 start data and the repaired driver. Times are
simulated minutes and seconds from entry. All six ran for 3,600 seconds.
Each first equipment offer contained three items.

| Town | First offer | Equipped | Level 2 | Last scripted hand-in | Deaths | Final level |
|---|---:|---:|---:|---:|---:|---:|
| Cinderwick | 1:16 | 1:21 | 2:29 | 9:30 | 0 | 8 |
| Solkara | 0:39 | 0:44 | 5:07 | 5:07 | 9 | 6 |
| Valenport | 2:22 | 2:27 | 3:57 | 18:39 | 1 | 6 |
| Oakhaven | 1:47 | 1:52 | 2:52 | 20:37 | 1 | 7 |
| Brambleford | 1:23 | 1:28 | 2:43 | 18:10 | 4 | 5 |
| Grom Vash | 1:36 | 1:41 | 3:22 | 19:28 | 0 | 7 |

Cinderwick spent 296 seconds waiting for prey. Brambleford recorded
five interrupts. Each route uses a different character and Solkara has
a shorter script, so these results cannot rank the towns by difficulty.

Use these figures to spot progression gaps. The host resolves ordinary
intents at 20 Hz with the generated starter patrols, NPC posts and map
sites. The driver knows destinations and targets. It skirts nearby patrols on flat ground
and allows five seconds to read each reply.
It omits other camps, guards, town geometry, navigation choices and
terrain. Check the real approach separately using the muted native runs.
For companion effectiveness, the slow party test plays three actual
guest seats over the memory relay. Run it with `--nocapture` to see each
player's damage, healing and actions at the magician's first offensive cast.

```powershell
cargo test --locked -p solvane_game --test party -- --ignored --nocapture
```

### Underways walk

The market grate and inn hatch are part of Veridia in solo play and on
servers. Use a disposable save directory and `SOLVANE_MUTE=1`. The two
old opening switches are gone. Earlier test saves stay separate. To resume
one, select its existing `underways-pilot` directory as `SOLVANE_SAVES`
or the server’s `--saves` directory.

At the market grate and in the Under-Vaults, check that the walls have
level courses of dark ashlar and the floor has smaller, worn limestone
setts. Walk around bends and check sloping ground for turned courses or
smeared joints. Check the street above and visit Gnollcrag to confirm
the surface and the natural caves keep their own materials.

At midnight, walk from the low tunnel into Lanterncap and back.
The camera can pull back, but the colour and exposure should stay
steady. Climb out to check the gradual return of moonlight. Look along
the closed grates, sluice, bridge rails and signal gallery at a shallow
angle while moving. Check the valve and hatch again in motion.

Run `cargo test -p solvane_game --test sewer_zfight -- --ignored --nocapture`
for Engine's headless scan of the dressed Underways and Under-Vaults.
It includes the detailed instanced geometry and the initial poses of moving
parts. It does not cover terrain, water or every animation frame. A truncated
scan fails. Engine lists duplicate faces of one material separately.

1. At level 3, talk to **Cora Cork** at the market and ask about **cheese**.
   Start the timer at the grate. Record the time back at Cora, including
   reading and any wrong turns. The target is 10–15 minutes. Anyone can
   go down before accepting the job.
2. Follow the spoons to the upright grate. Step into the opening, release
   movement to hold a rung, then move backward to descend. Move forward
   to climb. Check both character heights and a following companion.
3. Try each solution in a fresh world. Check the prompts and the
   change from a wheel to a bell-stamped repair at the court outlet.
   - Take the high walk and fetch the bung at the cooper’s bench.
     Check that you can get through with a lantern and without a fight.
   - Take the blue ring at the fork. Trade it for the rat king’s seal
     at his spoon throne. Check where the ring ends up.
   - Follow the lower channel. Expect a lone scavenger, then a pair over
     a spoon. Turn the brass valve by the fixed pool, watch the floats
     rise and use the grille to lift it. Defeat the guard for the key.
     Check that the grille also opens from the loft side without the valve.
4. Take the optional north branch at the casks. Check the
   [keeper’s window](../calibration/underways/README.md) on a real GPU.
   Only the player who looks through the gap should gain **Sketch** in
   their journal. Reload and look again. Check for duplicate notices and
   inspect `hitch.log` with the party split.
5. Follow the casks to the cellar. Climb until the lid stops you and use
   **Unbar the hatch**. Climb onto the inn floor. Ask **Pax Bell** about
   the **wheel**. Return to Cora, choose gear and verify one payout.
   Try the inn and shop services as well.
6. Save halfway up, below and above. Reload, then join as a guest. The
   lid should stay open. In a fresh world it should be barred from above.
   Take the quest after a party has finished. Approach the repaired
   outlet to get personal credit, then visit Pax and Cora. Check that
   standing overhead on the street gives no credit. Revisit the fork, loft
   and throne with a guest after reloading. The unused parts should be
   gone and the King should no longer offer a trade. Defeating the guard
   now should give no outlet key.

#### The Escaped Apprentice

1. At level 4, ask **Tiz Flux** of the Hall of the Arcane about **snail**
   at her workshop.
   Try this before accepting the cheese errand. At the cooper’s loft follow
   the violet drops to the dry bend. The snail should first see you after
   you turn the corner. Check the [cellar views](../calibration/underways/concept/salt-cellar.md).
2. Stand on the bright stripe until the snail withdraws. Sidestep before
   the 2.4 s warning ends. Check the locked direction, both rounded ends,
   the head plate and soft flank. A second player in the stripe should take
   one hit. Join halfway through the warning and compare both screens.
3. Aim the next charge across the white crystals. Look for foam and check
   that the rest lasts 5 s instead of 2.5 s. Retreat around the dry bend
   and check that the snail turns back before reaching the loft.
4. Defeat it, return to Tiz and choose one reward. Confirm the trainer
   still offers normal services and the cheese quest is independent.

The [survey](dungeons/underways-survey.md) records the route and sightline.
Focused checks include the slow terrain and world setup tests.

```sh
cargo test --locked -p solvane_areas --test underways --test destinations
cargo test --locked -p solvane_rules --lib -- quests::underways fight::lunge
cargo test --locked -p solvane_game --lib -- underways apprentice only_a_personal_sighting dungeon::ladder town_openings_are_discovered --include-ignored
cargo test --locked -p solvane_game --bin solvane underways_host -- --ignored
```

#### The Below Market and the flood engine

Use the [route table](dungeons/underways-survey.md#from-the-sluices-to-the-heart)
and an appropriate character for each band. At a notice, face the wall
and use Talk. Step behind the wall or onto a different floor to lose the prompt.

1. Leave both shortcut grilles shut. Split a party at the drains. Take the
   sluices into Lanterncap Wood and the cooperage ramp to the Rustworks.
   Meet by the inn. Open the freight return from the chain loft. Check both
   sides after reconnecting. Try the aqueduct, factory and well ladders.
2. On two characters choose opposite water orders with Nettle or Pip.
   File with Tess. Compare prices at both counters and bind at the inn.
   Die, release and retrieve the grave. Check the floor on reload. Try the
   three hand statues together and come back after the chest is empty.
3. Try the short swim from the sea cave and the dry towpath from the
   market. Send the other player by the oil cellar and the Inverted Towers.
   Open the tower return. Reach the boulevard from both ends. At Marble Street
   follow the notice back to the courts. The white stair starts west and
   bends north.
4. Visit Orr via the west stair. Look up to the rail, then visit the
   gantry. Reverse the order with a friend. Only personal sightings should
   add drawings. Compare the [window views](../calibration/underways/README.md)
   and inspect the waterfall, moving crab, shutter and silhouette at 720p.
5. Repair the shutter, check the double stroke at the market and report
   to Pax Bell. Try an early pull at the Heart, defeat the Pressure Regent
   and have two players try opposite wheels at once. The first accepted
   setting should persist. Repeat in another disposable world for the
   other outcome. Bring a late guest to the shutter, bell and gauge.
   Check the surface emblem and personal credit after a cold reload.

Use a separate save directory. Record the hitch log, loading time, RAM,
GPU memory, lighting across storeys and frame times on a split return.
The CPU checks below include the slow route, host and encounter tests.

```powershell
cargo test --locked -p solvane_areas --test underways -- --include-ignored
cargo test --locked -p solvane_rules --lib -- quests::underways quests::below_market
cargo test --locked -p solvane_rules --test pins pin_underways_guardians_leave_each_calling_a_solo_route -- --ignored
cargo test --locked -p solvane_game --lib -- underways below_market dungeon::ladder only_a_personal_sighting town_openings_are_discovered every_quest_person_has_a_look_and_a_post_in_their_town --include-ignored
```

The guardian check uses Story difficulty, Uncommon gear, three levels
above each boss, 18 m starting distance and 40 m of room. Each calling
must win at least six of ten seeds against each guardian. Try equal-level
and close-range fights separately, particularly with a Ranger.

### Cinderwick opening

In New character, pick an elf. Check Sylvaris under Homeland, then open
**Arrival & factions**. The first town is Cinderwick. Compare the watch
reactions after changing deity and calling. Human characters can take a
gate to either homeland. Umbral characters have no direct gate to Nyx-Vael.
Check the labels at 4:3 and 16:9, including disabled callings. Try the
manual with no existing save. On Figure, switch between a Ranger and a
Warrior. Compare the held weapon with the one in play. Class overview
uses simulated gear.

Start an elf or sylvan without any launch options that override location.
Use a scratch save folder and mute the run. Confirm the first view and
initial bind are at the Brass Quays market in solo play and on a dedicated
server. A guest joining a hosted game still arrives by the host. Load a
previous Oakhaven character and check that their position and bind remain
there. On a pre-0.749 save directly over a new opening, expect the nearest
safe step off the ladder. A save halfway down should still be on the rungs.

Ask Rissa about **passage** and turn towards a gate at the Circle of
Nations. A traveller with hostile standing should see a warning before
crossing. Check both players’ views with different standings. Walk back
through the gate and verify the bind. Complete either claim with Boro
and return to Rissa. A friend who chose differently should get a different
greeting even in the same world. Save and return to check both greetings.

Run the following slow checks from the repository root under the same PC
rules as the baseline. Both checks select their own fixtures.

```powershell
cargo test --locked -p solvane_game --bin solvane every_new_character_is_welcome_on_both_sides_of_the_comb_claim -- --ignored --nocapture
cargo run --locked -p solvane_game --example first_hour -- "$env:TEMP\cinderwick.json" --cinderwick
```

The access audit covers 261 legal combinations of people, calling and patron,
each before the claim and after either choice. It checks the shared arrival,
bind, saved return, watch, gear, shops, bank, recovery offers, first quest,
trainer, recruitment eligibility and a free embassy round trip. It samples
a floor near each post and rejects a visit from the storey below a master.
It places the character at each stop and grants XP and coin to check later
eligibility. Assess paths and affordability separately.

The Cinderwick driver uses three solo goblins and both claim choices.
It follows the same training policy as `--callings` below. The historical
runs used only the first affordable lesson. Recruitment, dungeons and
Wonders are outside the simulation.

Both branches gave the same times in seconds on 0.743. All six hours
completed. The first gear offer came at 76 s and the upgrade at 81 s.

| Calling | Level 2 | First return after kill | Training | First use | Augment set / used | Last hand-in | Deaths | End level |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| Warrior | 149 | 356 | Bash at 381 | Unused | 214 / 453 | 595 | 0 | 8 |
| Wizard | 168 | 239 | Ember Dart at 257 | 523 | 426 / 582 | 713 | 9 | 6 |
| Enchanter | 152 | 208 | Psychic Lash at 226 | 476 | 395 / 476 | 622 | 21 | 5 |

All deaths occurred during subsequent hunts. Inspect the Wizard from
1,810 s and the Enchanter from 1,271 s. The script turns on auto-attack
and uses the suggested rotation against one target at a time. It cannot
judge whether a player can learn to manage a pair or find the way home.

#### All fourteen callings

```powershell
cargo test --locked -p solvane_game --lib ability_sweep::drill -- --include-ignored
cargo test --locked -p solvane_game --example first_hour
cargo run --locked -p solvane_game --example first_hour -- "$env:TEMP\callings.json" --callings
```

Append a calling id such as `shaman` after `--callings` to rerun just
that pair. The driver uses one legal character per calling and both claims.
Compare the first cue, attempt, demonstrated outcome and later use on a
different target. Inspect any leashed opponents and stalled fights.
The driver samples an action bar and uses flat travel. A recorded cue
says nothing about whether a new player understood it.

Between errands and hunts the character visits the master whenever a
level brings new lessons. The driver asks the desk for the current price
after each purchase. If the purse falls short, the character walks to
a neutral merchant, sells hunting trophies and spare Common gear, then
asks the master again. Only carried gear that is usable at the current
level and offers no upgrade is eligible. The driver keeps magical,
conjured, seeded and light-bearing items, scrolls and runes. It retries
when the purse and remaining saleable loot cover the quote.
It spends the first available augment point.

Before hunting, the character tries a learned summon from the calling’s
rotation. If the pet is missing, the summon is unavailable and mana is
below full, the character tries to meditate. Recovery ends when the
summon becomes available, mana fills or a threat interrupts. This can
take up to two minutes, including the usual 45-second healing window.
Pets follow their normal orders. All waiting counts against the hour.

When the home stone shortens a training trip, the character opens it
using `Intent::HomeStone`. The driver walks to the opening, checks the
host’s active doorway and reports motion at the other end. During hunts
the character walks back through the same door if it is still open.
The host owns the bind, three-minute opening and thirty-minute cooldown.
The flat simulation skips terrain, portal rendering and camera motion.

Read `pilot.training` for the first purchase and use, `pilot.learned`
for all confirmations and uses, and `pilot.outstanding` for unlocked
skills still waiting at the end. `pilot.missed` identifies unused skills
and missed lesson opportunities. `pilot.home_trips` records crossings.
`pilot.sale_income_copper` counts proceeds confirmed by the host.
Check `pilot.pets` for the first live sighting, first damaging hit and
counts of hits dealt and received while the pet was alive.

Right-click a starting ability used in that calling’s exercise. Choose
**Challenge**, fail deliberately, reset, then solve it. Try waking the
sleeper before hitting the second target. Check the exercise with remapped
controls and a second action bar. On an affordable augment draft choose
**Try in dojo**, then compare **Try current** and **Try proposed**. Leave
without applying the draft. Check points, gear, world cooldowns and Field
Guide credit before and after.

##### Returning to train in 0.755

The driver can now revisit the hall throughout the hour. The Wizard
opened a home door at 45:50, paid 59 copper for Rune of the Spire at
45:59 and stepped back through the door at 46:06. The first cast came
at 47:20. Sale proceeds for the hour were 80 copper.

Each row represents one character. Both claim choices gave the same
figures. **Learned** counts new skills, **Used** counts how many of
those the character actually cast, and **Waiting** counts unlocked
skills still untrained at the hour mark. **Trips** counts outward
stone crossings to train. The earlier run stopped after one purchase.

| Calling | Learned | Used | Waiting | Trips | Deaths 0.754 | Deaths 0.755 | End level |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bard | 3 | 2 | 0 | 2 | 6 | 4 | 6 |
| Cleric | 2 | 2 | 0 | 1 | 5 | 6 | 6 |
| Druid | 1 | 1 | 0 | 1 | 8 | 8 | 5 |
| Enchanter | 3 | 2 | 0 | 1 | 21 | 2 | 7 |
| Magician | 5 | 2 | 0 | 2 | 8 | 4 | 7 |
| Monk | 4 | 1 | 0 | 2 | 0 | 0 | 8 |
| Necromancer | 3 | 2 | 0 | 1 | 0 | 0 | 7 |
| Paladin | 2 | 2 | 0 | 1 | 0 | 0 | 7 |
| Ranger | 3 | 2 | 0 | 2 | 3 | 3 | 6 |
| Rogue | 3 | 2 | 0 | 2 | 0 | 1 | 7 |
| Shadowknight | 1 | 1 | 0 | 1 | 0 | 4 | 6 |
| Shaman | 1 | 1 | 0 | 0 | 4 | 4 | 5 |
| Warrior | 4 | 0 | 0 | 2 | 0 | 0 | 8 |
| Wizard | 3 | 3 | 0 | 2 | 9 | 8 | 6 |

The Enchanter reached level five at 18:20. The home stone was still
cooling down from a trip at 3:27, so the character walked to Tiz, paid
43 copper at 19:41 and summoned Mirror-Thrall at 19:43. The first pet
hit landed at 20:28. Across five summons the pet landed 400 hits and
took 337 recorded hits while alive. The first player death was at 40:51.

The Magician learned Mend Elemental at 15:00, cast it at 30:31 and
summoned an elemental five times. In a separate run with the same
training policy but only the old health check before hunting, the
Magician summoned twice, never cast Mend Elemental and died 17 times.
The Enchanter died six times in that run.

Treat these as examples of what the script does. The same seed under
two claims gives little evidence about how often a player would die.
Training trips change encounter timing, the driver now prepares summons
before hunting and forced movement can finish after a step crosses the
landing point. These runs cannot isolate the effect of any one skill.

##### Simulated first hour in 0.754

Both claims produced the same figures for each calling. All 28 routes
equipped an upgrade at 81 seconds, handed in all six quests, trained,
applied an augment and demonstrated at least one lesson in a world fight.
Times below are seconds from the start. The private dojo is checked separately.

| Calling | People | Level 2 | Sixth hand-in | Deaths | Level after 1 h |
| --- | --- | ---: | ---: | ---: | ---: |
| Bard | Sylvan | 154 | 613 | 6 | 5 |
| Cleric | Human | 150 | 593 | 5 | 5 |
| Druid | Sylvan | 152 | 665 | 8 | 5 |
| Enchanter | Goblin | 152 | 622 | 21 | 5 |
| Magician | Elf | 154 | 592 | 8 | 6 |
| Monk | Giantkin | 150 | 942 | 0 | 4 |
| Necromancer | Umbral | 154 | 647 | 0 | 8 |
| Paladin | Dwarf | 147 | 586 | 0 | 7 |
| Ranger | Halfling | 153 | 671 | 3 | 6 |
| Rogue | Dwarf | 155 | 678 | 0 | 7 |
| Shadowknight | Drakeborn | 155 | 646 | 0 | 7 |
| Shaman | Orc | 151 | 601 | 4 | 5 |
| Warrior | Goblin | 149 | 595 | 0 | 8 |
| Wizard | Goblin | 168 | 713 | 9 | 6 |

The original run completed 26 hours. Both Shaman routes reached the
old two-minute fight limit with a bilge ooze still losing health. Both
finished on isolated replay. The kill took 125 seconds. The driver now
times out after two minutes without a new low
in enemy health. The driver reports lengthy kills in `long_fights`.

In this older run the Enchanter never learned Mirror-Thrall. The scripted
rotation never attempted Backstab or Sacred Mend, nor did it use the newly
trained Bash or Quick Shot or the Rogue’s augmented Quick-Stab later.
Check those opportunities with live controls before judging the cues.

#### Hands-on checks

Start with a player who has never heard of Rissa. Enter the world
and stand still for 20 seconds without opening a menu. Can they find
the market scales, get the job, reach the smithy and pick a reward
without being told a name or keyword? Check that turning the camera
changes the direction. Stand closer to a neighbour and check that the
guide offers a click on the intended person. Repeat after rebinding movement
and Talk. Close the tip and look for the
same lead in the empty journal.

1. On a real GPU, measure loading to first control, RAM, card memory and
   `hitch.log` on the Brass Quays with the HUD visible. Try a
   halfling and a giantkin. Check the market from the return direction too.
2. Change a binding, move an ability to the other bar and
   try actions before any hint. Check one short cue on an available slot,
   silence on a second opportunity and no prompts with tips off. Reload.
3. Check that the dojo stays closed on arrival, on levelling up and when
   learning a power. The trainer window should stay open after a lesson.
   Right-click a learned attack or heal and choose **Try it**. In the
   Mesmerize exercise, sleep one dummy, switch target and damage the other.
   Check **Reset** and **Watch**. Private practice must leave world
   resources, cooldowns, inventory, XP and guide credit alone.
4. Compare the three offers against worn gear, including a hand swap.
   Gain a level while entering a place. Check the XP reminder against
   the actual trainer's quote. Fall solo and in a mixed party, then
   recover on the correct floor and check that the grave marker clears.
5. Check an early embassy departure, a late guest, and an older regional save
   resumed in its original town. Record which decisions a first-time player
   can explain and whether they can show a friend the way back unaided.

#### The Good Aunt on Salvage Beach

Follow the west road past the Way-Spire and turn south. Find the striped
sail beside the stranded boiler. Compare the view from the road with the
[galley study](../calibration/outer_isle/concept/good-aunt.md). Walk to
the counter and use Talk to read the cook’s log. Check a short and a tall
character. Behind the cabin the prompt should disappear.

- Before the sale, look for the locked shutters and a sealed notice under
  the ladle. Take the sounding and recover both plate impressions. Try
  each hand-in order. After both, check the last reply, the journal and
  Rissa’s **beach** topic for an auction lead. None should send you to
  Boro for another sounding.
- Finish **The Price of a Kitchen** with Rissa and Boro. Return to the same
  counter. Check the open hatch, two pots, bowls and first breakfast entry.
- After **Clocking Off**, try each choice on separate characters. The hall
  puts a brass receipt above the hatch. The galley gets the riveted spoon.
  Compare the log and both greetings after saving and returning.
- Bring a friend still facing the auction. Compare views side by side,
  check that Talk opens each log without offering a trade and walk around
  the same hull. Leave the island and come back together.

```powershell
cargo test --locked -p solvane_game --lib galley -- --include-ignored
cargo test --locked -p solvane_rules --lib both_claims_reopen_the_good_aunt
```

The [Underways survey](dungeons/underways-survey.md) records the first
entrance and sightline checks. Start the [Underways walk](#underways-walk)
at the market grate in the same world.

## Summoned pets

The pet panel appears while your summon lives. Hover over the six icons for
details. The jewels mark the current action and stance. From the left, the
swords, hand and paw prints give orders. The wolf, shield and dove set the
stance. Hover over the title for the target. Drag it to move the panel, or
collapse it to leave the health readout. **Attack my target** sends the pet
after your selected enemy, even on Passive. **Stay here** holds its position.
**Follow** recalls it. Travel beyond 45 metres also recalls it.

**Defensive** is the default and stays with the first attacker. **Aggressive**
responds to hostile attention against you. **Passive** waits for an attack
order. Selecting someone does not itself order an attack. A saved summon
retains its stance, and returns beside you without an old target on login.

The six buttons send `Intent::Pet` to the host. A companion has a player
seat and makes its own decisions in response to party chat.

## Class reserves and meditation

Every class uses the same refill curve. At half reserves the rate is 28.75%
of the full rate. At empty it is 5%. An instant occupies the hands for 0.4 s.
Try a string of instant attacks and compare the time to refill with a slower
rotation. Check in-combat Focus separately from its out-of-combat decay.
The ignored test `burst_wins_the_pull_but_loses_the_full_cycle` compares
40 pairs of level-20 kills and passive refills on the combat clock.

With a Bard, keep four songs up and compare resting to meditating. Song
upkeep can exceed passive recovery and end songs, newest first.

With any class, spend some of the main pool, leave combat and stand still.
Click the beads beside the resource crescent or press Enter, type `/meditate` or `/sit` and
press Enter again. The beads light up, a log line appears and the pool recovers
faster. Either command or another click ends meditation. Moving, casting,
taking damage, dying or entering combat also ends it. The commands work solo
and in a group and never appear in party chat.

For a headless check send `Intent::Meditate` through `Host::apply_intent`.
Read `view::combat(...).unwrap().meditation` for the resulting state. Players
have `Some(true)` or `Some(false)`. Check refusal
while in combat and automatic cancellation after moving.

## Difficulty

Choose Story, Normal, Veteran, Hard or Legend during creation or from Escape
while out of combat. Old characters start on Normal. The host sets the pace
for everyone in a world. Joining a friend keeps your own setting for later.
Check the same opponent on each setting. Health and damage should increase
and recovery should slow. Switch modes before and after a town streams in.
Check the same enemy's health fraction, meditation, and the time to refill
after a fight. Legend uses 18% of Normal recovery. Active healing is unchanged.

## Party chat and Bram

In solo play, approach an adventurer near a class trainer and use **Talk**.
A level 1 hero cannot recruit anyone. At level 2 try Bram by the Hall of Arms
in Valenport. At level 3 try Nessa at the Hall of Faith there, or Orin at
the Hall of the Arcane in Oakhaven. Check the level requirement on the
conversation button. The hero must be higher level when hiring. Guests in a
local party can subsequently catch up and learn new abilities.

Recruit up to three. Check that nobody remains at their post after joining
and that a save and reload keeps the party. Use **Esc / Companions / Save and
part ways** to dismiss the group and keep their progress. A fallen recruit
returns to their original post with starting gear, their original level
and no earned XP after 15 active minutes. The Companions panel shows the next return. Check the clock across
pause, a night at an inn, reload and a visit to a different town. Online
sessions and local parties are separate.

Run the focused slow tests (no approval needed in an agent's cloud, see AGENTS.md) using
`cargo test -p solvane_game --bin solvane companions::tests -- --ignored`.
They check real town placement, the space left for guards and saving a party
through a write failure, a reload and a death.

With the chat open, use the character's name and a comma. Try
`Nessa, fall back` to keep her nearby on defence or `Orin, help me` to
resume assisting against a visible foe you are fighting. Guests choose their
own actions. Waiting allows self-defence. Walk around tricky corners together.

### The game menu

By itself, with its two columns and the question Stuck asks, in under a minute (`MENU_VIEW` is
`alone`, `guest`, `hosting` or `stuck`):

```text
cargo build -p solvane_game --example game_menu
cd game && MENU_VIEW=stuck ENGINE_VERIFY=/tmp/menu ENGINE_VERIFY_FRAMES=40 xvfb-run ../target/debug/examples/game_menu
```

### Party voice

A test run never opens a microphone: `VoiceChat` hears a made-up voice there. By itself, with
pictures of the signs, the typed lines and the Voice page in under a minute:

```text
cargo build -p solvane_game --example party_talk
cd game && TALK_VIEW=hud ENGINE_VERIFY=/tmp/talk ENGINE_VERIFY_FRAMES=40 xvfb-run ../target/debug/examples/party_talk
```

`TALK_VIEW` is `hud`, `typing`, `page`, `try` or `keys`. (`typing` needs an odd
number of frames: without a desktop the window has no focus, so the box opens and shuts in turns.) Over a real UDP connection, both ways:
`friends_hear_and_read_each_other_over_udp` in `game/tests/server_world.rs`. How a recording sounds
after packing, a bad line and unpacking: `cargo run --release -p solvane_voice --example through`
(its head says how). What only people can check: a real microphone alone with **Settings / Voice /
Say something**, and two PCs in one world, each with the talk key held.

### A random party

`cargo test -p solvane_game --test fuzz -- --ignored --nocapture` plays random parties of three
through the real host for a minute each: spells, targets, pets, loot, items, trades, deaths,
levels, summoned mobs. Every few ticks a co-op guest's copy must show what the host's world
holds, over the relay and over the game server, and a character saved and loaded must be the
same. A failure names its seed: `FUZZ_SEED=4 FUZZ_TELL=1` plays it again and prints what
everyone does. `FUZZ_SEEDS` and `FUZZ_TICKS` play more and longer (12 seeds take about a minute
over the relay and five to ten on the server). Run it after a change to the fight, to what
travels to guests or to the save. New state guests need goes into `facts` there.

### Four friends on the real server

`cargo test -p solvane_game --test real_server -- --ignored --nocapture` (about 6 minutes) starts
`solvane --server` as a program of its own and plays on it with four friends without a picture:
another version and a fifth player are refused, they walk, fight, travel together and apart, die,
find their graves, leave, come back, crash, and the server is closed and started again.
`ROUNDS` says how many stops they make. Run it before a release that friends will play together.

The complete game as a guest on such a server, on this machine:
`SOLVANE_MUTE=1 SOLVANE_COOP=visit-addr:127.0.0.1:<port> SOLVANE_PLAY=<name> SOLVANE_SAVES=<folder>`
(the character must be there: a guest brings one).

### Temporary demo guest

For a manual check in an open area set `SOLVANE_DEMO=0` and
`SOLVANE_COMPANION=bram` in the same process, leaving `SOLVANE_COOP` unset.
This keeps player input, starts muted and uses a temporary character.
The companion switch also works in ordinary solo play, where the host's
usual saves still apply. Bram joins at the host's level over the in-memory
relay. His progress lasts only for this session. Scripted demos and online
sessions ignore the switch.

1. Walk until Bram follows. Press Enter, type `Bram, wait here` and press Enter again.
   Check for one acknowledgement above the combat log. Move away in open terrain.
2. Press Enter, type `Bram, follow me` and cancel with Escape. Bram should still wait.
3. Send that line with Enter. Check that he answers and follows again.

In ordinary co-op, Enter opens the same chat with at least two players in the
world. Close other windows first. The host accepts one line of up to 120 characters
per player per tick. Only the addressed companion responds to a
request from the host. Other messages are ordinary conversation.

Fast checks without a window or server use
`cargo test --locked -p solvane_game --lib --test coop party_chat`.

## Where the run starts, and what the camera does

All optional; combine freely with a demo.

| Variable | Effect |
| --- | --- |
| `SOLVANE_START=<place id>` | Start at a map place (`valenport`, `oakhaven`, `grom_vash`, `millwrights_crossing`, ... ids from the world map), on the nearest road, facing along it. |
| `SOLVANE_START=<town>:market` | In the town's market. |
| `SOLVANE_START=<town>:inn` (`:temple`, `:smithy`, `:bakery`, `:hall`) | 5 m before the door of the town's first such house, facing it. A house whose door steps run straight comes first: in Valenport tall flights run along the wall to a landing, and a walk straight at the door would meet the landing's side. |
| `SOLVANE_AT=<x>,<z>[,<yaw>]` | Start at that map spot. `<x>,<y>,<z>,<yaw>`: a dungeon floor near that height. |
| `SOLVANE_WILD=<kind>[:n]` | 45 m from the nearest group of that wild animal kind, facing it (error if none within 4 km). |
| `SOLVANE_CAMP=<camp id>[:<bearing>,<metres>,<height>[,<camera metres>]]` | A shot of a mob camp (`encounters.json`) from that bearing and distance; the player waits out of sight with aggro off and no bot plays. |
| `SOLVANE_TOUR=ex,ey,ez,lx,ly,lz` | Static world cameras for visual comparisons. Separate camera pairs with a semicolon. Each view lasts one second and the last holds. Set the player start nearby to stream the area; nothing attacks the player there. The tunnel can obscure the first view. Repeat it and use frames 115, 175 and so on at 60 Hz. See [the three town cameras](../calibration/landmarks/reference/README.md). |
| `SOLVANE_VIEW=<turn>,<pitch>` | Holds the follow camera turned and tilted (degrees), for sky and scenery shots. |
| `SOLVANE_SHOT=landscape` | Suppress the HUD and menu bar for calibration at the normal follow camera. |
| `SOLVANE_SHOT=face` | Camera on the player's face, no HUD (portraits). |
| `SOLVANE_HERD=<n>` or `<stock>[:<n>]` | Camera on the n-th nearest planted herd (`sheep`, `swine:1`, ...). |
| `SOLVANE_CAT=<n>` or `perched[:n]` | Camera on the n-th nearest town cat. |
| `SOLVANE_MAP=open` or `<zoom 1..512>` | Open the world map at the start. Use 32 for **Near me** or 512 to inspect adjacent pins. |
| `SOLVANE_CHEAT_SHOT=<page>` | The cheat menu open on `player`, `world` or `logs`. |
| `SOLVANE_OPTIONS_SHOT=<page>` | The Settings screen open on that page. |
| `SOLVANE_TITLE_CAM=ex,ey,ez,lx,ly,lz` | A still camera in the title room. |
| `SOLVANE_HOUR=<0..24>` | The hour the world starts at. `SOLVANE_CLOCK=stop` holds the clock, `=<speed>` runs it that fast (1 = 72 minutes a day). |
| `SOLVANE_WEATHER=clear\|overcast\|fog\|dust\|rain\|squall\|storm\|star_ash` | Forces the weather. |
| `SOLVANE_AIR=off`, `SOLVANE_CLOUDS=flat` | Analytic sky / flat clouds, for before-and-after shots. |
| `SOLVANE_LIGHT_AB=nolantern,neutralgrade,noairglow,dimfires,darkeye` | Lighting comparisons (any of them): the belt lantern stays out, Engine's plain grade instead of the region's, lamps light no air, dungeon fires at half strength and 0.6 reach, the eye a stop darker in a dungeon. Recipe and results: `calibration/dungeon_lighting/`. |
| `SOLVANE_NUMBERS=on\|off` | Damage and heal numbers. |
| `SOLVANE_TOWNS=arrive` | Stream the starting town during play. The check requires a complete town after 4.6 seconds of gameplay in this session. Use at least 300 playable frames at 60 Hz. Loading and saved play time do not count. |
| `SOLVANE_GM=1` | The GM powers (Gate, Windstride) on the bar from the start. |
| `SOLVANE_XP_RATE=<x>` | Every XP gain times x (see level-ups quickly), instead of the title's drum. |
| `SOLVANE_CLIPS=off` | Skip the combat clip library (faster start when no fight is shown). |

Playing a saved character instead of Lorenzo: `SOLVANE_PLAY=<name>` (from `SOLVANE_SAVES=<folder>`,
default `%APPDATA%\Solvane`). Use a throwaway `SOLVANE_SAVES` folder for tests, never Arnd's.
`SOLVANE_OPTIONS=<file>` makes a test run read and keep settings in that file (otherwise it uses
the defaults and writes nothing). Co-op with a real server: `SOLVANE_COOP=host`,
`join:<code>`, `join-file:<path>` (`SOLVANE_COOP_CODE_FILE`), and `SOLVANE_HUB_URL`/`SOLVANE_HUB_KEY`
for a local server. Over the game server, direct: `SOLVANE_COOP=serve`, `visit:<code>`,
`visit-file:<path>`, `visit-addr:<ip:port>` (`SOLVANE_INTRODUCER` for another introducer).
The standalone server: `solvane-server --name <game> --saves <scratch folder> [--xp 1.5]
[--difficulty hard] [--monsters high]` (or `solvane --server ...`); it has no window and no sound, and
takes `players`, `save` and `quit` on its console. `start-server.bat` opens a window for it
([server_launcher](../server_launcher/README.md)). Give a test run a scratch `--saves`, never Arnd's.

`cargo test -p solvane_game --test coop a_full_world -- --ignored --nocapture`
checks the opening frame, a late join and five following ticks with 4096 mobs.
By default it uses the in-memory relay. Set `SOLVANE_TEST_LIVE_HUB=1` for a
private room on the configured relay with disposable characters and no saves.

## Steering a character your own way

There are three levels; pick the smallest that does the job.

1. **Env vars only.** `SOLVANE_DEMO=0` plus a start place and camera from the tables above gives
   a still character for shots or a frame-time run. No code.
2. **An existing demo**, with its own knobs (`SOLVANE_GATE_TO`, `SOLVANE_VENDOR`, ...).
3. **A new scripted check**, when the test must walk, fight or do something no demo does. Copy
   the shape of `game/src/swim_check.rs` (the clearest one):

   ```rust
   // game/src/ledge_check.rs: SOLVANE_DEMO=ledge
   use crate::host::{Event, Host};
   use crate::intent::{Intent, PlayerId};
   use engine::prelude::*;

   #[derive(Default)]
   pub struct LedgeCheck { step: u8, at: f32, reached: bool }

   impl LedgeCheck {
       pub fn from_setting(demo: Option<&str>) -> Option<LedgeCheck> {
           (demo? == "ledge").then(LedgeCheck::default)
       }
       /// Events the host sent this frame (main.rs hands every one over).
       pub fn saw(&mut self, _e: &Event, _who: PlayerId) {}
       /// One frame: returns the intents to send now. `now` is seconds of play.
       pub fn step(&mut self, host: &mut Host, who: PlayerId, feet: Vec3, now: f32) -> Vec<Intent> {
           match self.step {
               // Let the world stream in, then put the player down.
               0 if now > 3.0 => {
                   host.put_player(who, [120.0, 14.0, -40.0], 90.0);
                   self.step = 1;
                   self.at = now;
                   vec![]
               }
               // Wait for the ground there, then run east.
               1 if now > self.at + 2.0 => {
                   self.step = 2;
                   self.at = now;
                   vec![Intent::Move { forward: 1.0, right: 0.0 }]
               }
               2 if feet.x > 140.0 || now > self.at + 20.0 => {
                   self.reached = feet.x > 140.0;
                   self.step = 3;
                   vec![Intent::Move { forward: 0.0, right: 0.0 }]
               }
               _ => vec![],
           }
       }
       /// Reports every frame; checks once the script is done.
       pub fn check(&self, world: &mut World) {
           world.report("ledge step", self.step);
           if self.step == 3 {
               world.check("the player reached the ledge", self.reached);
           }
       }
   }
   ```

   Wire it into `game/src/main.rs` the way `swim_check` is wired (search `swim_check`): make it
   from `setting("SOLVANE_DEMO")` next to the others, add `&& !ledge_demo` to the list that keeps
   the fight bot off, hand it the events in the event loop, and call it each frame:

   ```rust
   if let Some(c) = ledge_check.as_mut() {
       for i in c.step(&mut host, who, feet, now) {
           host.apply_intent(who, i);
       }
       c.check(world);
   }
   ```

   Rules for a script: wait about 3 s before acting (streaming), wait after every `put_player`,
   give every step a time-out that ends the script instead of hanging, and turn every claim into
   a `world.check(...)` so a verify run fails when it is false. A check that never ran counts as
   nothing: a verify report with 0 checks is a failed run. Add a module comment with the exact
   verify command, and a line to the table above.

   For a path round obstacles, `WalkMap` (`game/src/nav.rs`) finds one (`walk.path(from, to,
   budget)`), and `bot::DemoBot::new(route, last_yaw)` walks a route of `[x, z]` points (stands
   1.5 s, runs, jumps once, walks the last 8 m, faces `last_yaw`). The fight bot is
   `bot::FightBot`; both run on the host's 20 Hz rules tick via `session.act(&mut host, who, i)`.

Keep scripted steering in the game's own code paths. Do not add a second way to move the player
(a teleport that skips the host, direct `world.set_place` on the player): the test would then not
test the game.

## Verify runs: the harness

Engine's `tools/verify.py` builds the game in release, runs it a fixed number of frames at a fixed
1/60 s step (so 60 frames = 1 s of play, and the same program gives the same frames every time),
and writes a report. From the root of a Solvane worktree:

```powershell
$env:SOLVANE_DEMO = 'swim'
python C:\Projekte\Engine-<topic>\tools\verify.py solvane_game --manifest-path Cargo.toml --frames 2400 --shots 900,1500 --width 1600 --height 900
```

- `--manifest-path Cargo.toml` needs an Engine checkout of 0.237 or later; use an up-to-date
  Engine worktree, ideally at the rev Solvane's `Cargo.toml` pins.
- `--frames N`: frames counted after the loading screen went away (a run fails if loading lasts
  over `ENGINE_VERIFY_LOADING_S`, default 600 s). `--shots a,b`: extra screenshots at those frames.
  `--width/--height` beat `ENGINE_WIDTH/HEIGHT`, else 1280x720.
- Results: `target/verify/solvane_game/`: `report.json` (start here: `passed`, `problems`, every
  `world.check` and `world.report`, entity counts, camera, `loading_seconds`, panics),
  `screenshot.png` (the last frame) and `shot-<N>.png`. Exit code 0 means passed. Look at the
  pictures, do not trust the exit code alone.
- Clear other `SOLVANE_*` and `ENGINE_*` variables from your shell before a run, so an old one
  does not change it (`Remove-Item Env:SOLVANE_*`).

A run without verify (to play or watch it live): `cargo run --release -p solvane_game --bin solvane` with the same
variables, plus `SOLVANE_MUTE=1` (see below). With `SOLVANE_DEMO` set it is muted by itself.

## Checking shader startup costs

Set `ENGINE_LOG_PIPELINES=1` on a muted `front` or `title` run. Count
`custom validate` plus `custom reuse` for material IDs. Each `custom compile`
builds four variants of one program. Workers overlap, so adding their times
overstates the wait. The `custom join` lines measure time spent collecting
the results. The initial `pipelines: built` line excludes these later jobs.

Use a new `ENGINE_PIPELINE_CACHE_DIR` for each build. Repeat the same
executable in that directory for a warm comparison and check for the cache
load message. Leave the player's cache alone. Verify, screenshots and fixed
steps wait for workers. For ordinary timing leave `ENGINE_VERIFY`,
`ENGINE_SCREENSHOT` and `ENGINE_FIXED_DT` unset. Keep saves and options isolated.

## Checking what loading and the land cost

`SOLVANE_VERBOSE=1` prints a `start-up` line for every stage of loading, with its
time and when it ended. `SOLVANE_DEMO=0` goes straight into the world.

**`loading.log`** (beside `hitch.log`, written each time the world shows) has every phase the
player waited for and every piece of work behind it, with its start and end counted from the
moment the player pressed Play or Continue (work done behind the title room is before 0).

`solvane --load-bench` loads a new character's world at Cinderwick as an entry does, without a
window or a graphics card, and prints the same list (add its people: the watch, the smugglers and
the townspeople, one after another). Run it twice with an empty `SOLVANE_SAVES` of its own: the
first run is a first start after an update, the second reads what the first kept on disk
(`game/src/shelf.rs`, up to 2 GB in `made` beside the saves, on Windows in
`%LOCALAPPDATA%\Solvane\made`). On four slow cloud cores: 90 s and 6.5 s.

`solvane --starts` is the short form the check of main runs (`tools/starts.py`): the same world, with
one guard dressed instead of everybody.

Demos and verify runs do not use what is kept: they are other builds more often than not and
would throw away what the player's next start needs. `SOLVANE_SHELF=1` with a `SOLVANE_SAVES` of
its own lets one use it. `SOLVANE_SHELF=0` makes a played game do without. For the way in from the
title: `SOLVANE_DEMO=title SOLVANE_TITLE_PICK=continue`, with `SOLVANE_TITLE_AT=<s>` for how long
the room stands first.

A change that should only make the land faster has to leave it the same land.
`cargo run --release -p solvane_game --example land_cost` makes some of every
kind of land without a graphics card (about a minute), and prints the seconds
and a fingerprint for each kind of work. Run it before and after: the
fingerprints must not change.

## Hunting a memory leak

A leak is what still grows when the game does the same again. Two runs repeat themselves:

- `solvane --soak <hours>`: the standalone server's world without a window, a port or a listing,
  as fast as the machine can (three hours of play in about four minutes on cloud cores). Four
  players tour the map, fight, summon, die, leave and come back, and each tour prints what the
  Rust heap holds. The first tour loads what is made once. 1.051 gained 98 MiB in two hours, the
  next version 4 MiB in three (ended summons and players who left keep their place in the fight).
- `SOLVANE_DEMO=menu SOLVANE_MENU_TRIPS=4`: play, back to the menu, and in again. Each title room
  and each play prints a `census` line with the heap and what the world and the card hold.

`SOLVANE_HEAP_SITES=<file>` says who holds the heap, in any run of the game or the server: every
60 seconds, and at each tour or trip, `<file>-<n>.txt` lists the places in the code that gained the
most and that hold the most. It notes one request in about 128 KiB, so read it to the nearest
half MiB. In the cloud run the windowed game alone (it takes 10 GB and more): a build beside it
and the system stops one of them.

## What a run leaves behind

- **`hitch.log`** in the folder the game runs from (`game\` for verify runs; the session before is
  `hitch-before.log`): every frame of 25 ms
  or more with its slow steps and the main thread's CPU time per phase. After loading there should be
  no new `HITCH` entries. Every 15 seconds a `MEMORY` line samples position, renderer frame,
  driver usage and budget, buffers, textures, models and geometry pages. It ends with how even the
  frames since the last one were: `fps`, `p99_ms` (99 of 100 stay under it) and `longest_ms`. `town_posts` counts
  named NPC positions known to the game and `town_actors` counts the animated entities at those
  posts. Models join within 220 m of a player, camera or portal view. They leave past 600 m,
  or 300 m with `town_pressure=1` (enters at 88% of the driver budget, clears below 80%).
  To check the Oakhaven road, approach X/Z (118, -2106) and return to (118, -2178). Wait
  for Brambleford to finish streaming. Its new posts should stay off the GPU until approached.
  `vram_pressure` reports Engine's driver budget tier and `texture_mip_drop` the requested
  reduction from memory or automatic quality (0 to 2 levels). `gpu_ground_layer_mib` covers the
  painted ground arrays. `gpu_character_map_mib` is part of `gpu_character_mib`, and
  `gpu_compact_models` counts shared rigs using smaller buffers. Check the same road twice,
  including a close conversation and a turn back toward the horizon. Check skin, eyes, hair
  edges, cloth seams and motion during transitions. Character maps stay at or below 512 px
  even with automatic quality off. The source GLBs retain their original resolution.
  Imported world materials default to 512 px. For an exception compare a matching camera
  and lighting at normal play distance and note the visible detail, the asset and extra
  memory in `material_assets.rs`. UI art and render targets are independent.
  Compare returns to the same location after streaming settles. Mesh and character totals overlap the buffer
  and texture totals. See "The main thread stays clear of heavy work" in `AGENTS.md`.
  Since Engine 0.381 the game draws on a thread of its own, beside the game's thread (not in
  verify, screenshot and fixed-step runs, which draw in step so they repeat exactly). A hitch
  entry of such a frame says `drawn beside the game` and counts the game thread's wait for the
  frame before instead of the drawing time. `ENGINE_RENDER_THREAD=0` draws every frame in step
  as before, `=1` puts even a verify run on the drawing thread (its report then counts the
  frames in `drawn_beside`): run both to compare timings or to see whether a fault comes from
  the thread.
  Since Engine 0.385 the frame's threads (main, drawing, frame workers) keep to one hardware
  thread per core on Windows PCs with six or more two-thread cores; the first line of the CPU
  trace says so. `ENGINE_FRAME_OWN_CORES=0` switches it off (on Arnd's desktop a fight frame
  is then 8.6 ms instead of 6.5 ms). Since Engine 0.386 a new body's maps go up a few per
  frame, and the game makes a waking camp's bodies a few per frame (`bodies::NewBodies`); a
  verify run makes and uploads everything in the frame it appears. The hitch log names the
  parts of an arrival: `materials.*`, `maps.*`, `skinned.*`.
  Search for `WARNING sustained slowdown` to find repeated stalls. Engine warns once
  when two consecutive blocks of 60 gameplay frames each contain at least 12 slow
  frames. Two blocks with fewer than six each rearm it. The summary describes the
  slow frames, including which phase was longest most often. Instance tests count
  the same object again for each view. Compare the same camera and settings before
  attributing the slowdown to a particular change. A high render time may include
  waiting on the driver. Use `ENGINE_GPU_PROFILE_EVERY=60` for a separate diagnostic
  run only, since reading GPU timings changes frame pacing.
  With Engine 0.308, `render.submit` stops at queue submission. Check
  `render.eye_readback` separately. Verification waits for exposure every frame
  and can run terrain work inline. To time ordinary asynchronous rendering on
  the same route, use `SOLVANE_DEMO=harbour`, `SOLVANE_MUTE=1`,
  `ENGINE_FIXED_DT=0.016666667` and `ENGINE_CPU_TRACE=1` with `ENGINE_VERIFY`
  and GPU profiling unset. Keep the same start, hour, weather, camera and window
  size. Use private saves and a benchmark lock. Check the log reaches goal 90/90.
  Compare elapsed frame times between the same waypoints. This is a fixed-step
  demo without a HUD when using the landscape camera, so measure normal play
  separately before quoting player FPS.
- **The game log**: everything the game prints (`glog!` lines, stderr), also kept in memory and
  shown in the cheat menu's Logs page. Routine notes (`gnote!`: start-up steps of 50 ms or more,
  towns coming in and leaving, clip bakes, doorways) are kept there too but reach stderr only in
  verify runs, demos or with `SOLVANE_VERBOSE=1`, so a played game's terminal stays quiet.
  Engine's periodic `ENGINE_CPU_TRACE` lines print only when that switch is set.
- **`report.json`** of a verify run, as above.

## Cheats while testing

Ctrl+Shift+F12 opens the cheat menu (`systems/CHEATS.md`): aggro off, god mode, GM powers,
Gate to a test place, Windstride, full health, kill target, set level, spawn a mob, time of day,
weather, teleport to map x,z, reveal the map, and the logs. In code every one is
`Intent::Cheat(Cheat::...)` through the host, so a script can use them too (for example
`Cheat::AggroOff(true)` so nothing interrupts a walk).

Keys for a person at the keyboard (defaults, rebindable in Settings): W/S forward and back, A/D
turn, Q/E step sideways, Shift walk, R auto-run, Space jump (rise in water), C dive (or look down with the mouse and swim on), Tab next
target, the key left of 1 auto-attack, 1..9 and 0 abilities, F talk, I inventory, M map, G Gate, Esc
menu, F8 one hour on.

## Runs on Arnd's PCs

The PC is **PyrionDesktop** (`C:\Projekte`); the laptop NIGHTSTAR only when really needed (its
results usually match the PC's, just slower).

- **Own worktree** per agent and topic: `C:\Projekte\<Repo>-<topic>`. Never check out or switch
  Arnd's own `C:\Projekte\Solvane` or `C:\Projekte\Engine`.
- **Lock files** in `C:\Projekte\_runs\`: `<agent>-<bench|test>.lock` holding the start time.
  Check the folder before starting, create yours, delete it when done. A lock older than 60
  minutes is stale.
- **At most 2 runs at once.** A benchmark or frame-rate run must run alone.
- **Mute.** Test runs never make a sound. Demo and verify runs are muted by themselves; any other
  run sets `SOLVANE_MUTE=1`. `SOLVANE_MUTE=0` only when hearing it is the point and Arnd knows.
- **Tidy up**: delete temporary folders, worktrees and throwaway saves after the run. A worktree's
  `target` folder is 5 GB and more. `start.bat` keeps the one in Arnd's own checkout small
  (`tools/tidy.ps1`): what the current game does not use goes once it is a day old.
- Slow tests and verify runs are the slow suite: run them for your change; the check after a
  merge (`tools/check.py`) never does (see "Merging, and the check afterwards" in `AGENTS.md`).

## Portable Windows build

Build with `--features portable` for the launcher. Place the executable
next to the packaged `game/` directory and run `solvane.exe --check-install`
from outside that directory. This checks rules, required assets, skin and
world directories before starting a window, audio or a save session.
