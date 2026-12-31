# Bel-Khaz · From the first moving deck to the Magma-Heart

**Playable in Veridia · levels 18–30.** Follow the Ore Trace east from Root Descent or choose **Dungeons → Bel-Khaz · Ore Gantry**. From the yard at (9680, 119, −140) climb the freight tunnel. A side passage on the left leads to the turntable and the nursery-lamp docket. Straight ahead, amber descends and blue ascends. Wait for the gates to rise. Seven cages carry passengers and one carries ore. Missed the stop? Stay aboard through the turn.

The workers’ stair on the right reaches the crusher gallery. Walk west off that platform and turn south to the wheel house. Rust-Spanner’s Sluice-Key opens a shortcut to the molds. The long gallery from the pressure line reaches the furnace rail without the key. Pull the clutch **at the furnace rail** to open the third boarding station. From Furnace Four take the bucket line or the ember stair to Thorek. Both ways out rejoin at Furnace Four.

![The chain and the boarding decks in section](../../calibration/great_shaft/section.svg)

### Built section

| Feature | Elevation in metres |
| --- | ---: |
| Vault crown | 158 |
| Top of cage travel | 142.09 |
| Ore gantry | 129 |
| Workers’ half landing | 121 |
| Crusher gallery | 113 |
| Furnace rail | 97 |
| Bottom of cage travel | 83.91 |
| Sump floor | 77 |
| Furnace Four | 64 |
| Thorek’s anvil | 39 |

The two runs are 10.19 m apart across the shaft. Each full circle around a sprocket measures two station intervals. Approach from the west. The wheel stands to the east, the meltwater enters from the north and the stair folds back on the south. The lower stair reaches a service landing by the sump.

[Calibration and references](../../calibration/great_shaft/README.md) · [Excavation](../../data/dungeons/sunken_forge_of_bel_khaz.json) · [Timing and cameras](../../data/looks/dungeons/sunken_forge_of_bel_khaz.json) · [Machine](../../game/src/dungeon/hoist.rs)

### What runs in the game

**Enemies, doors and hidden rooms were made anew on 2026-12-31:** see [The Sunken Forge of Bel-Khaz](sunken_forge_of_bel_khaz.md). Where this list speaks of 26 camps and of feeds that open the assay doors, that page is right.

- The [clock](../../game/src/dungeon/hoist/clock.rs) issues a checkpoint on arrival, brake, release, unlocking and retirement. It uses host ticks. The [client](../../game/src/dungeon/hoist/installation.rs) builds castings on a worker and moves the physical decks. The lower stop arms with its gates closed. A blocked crossing holds the brake for four seconds before a clear strip can return the traveller to a safe side. Another body in that strip keeps the brake on.
- [Followers](../../game/src/dungeon/hoist/party.rs) take separate corners. A missed departure leaves a follower on the platform until the next passenger cage. The follower remembers the hero’s exit. Loading a ride or joining a host in transit starts on the last known dry approach, with the upper landing as fallback. A deck protects riders through the combat passage rules and supplies no lift magic.
- [26 camps](../../data/encounters/sunken_forge_of_bel_khaz.json) include four patrols, six rares and three bosses. The [room filter](../../game/src/host_population/rooms.rs) takes the union of occupied rooms, approaches within two links and authored lookouts across living observers. The ordinary distance and combat rules still apply. The shaft counts as one visible volume, including its landings. The lookout pairs preload the two nearby crews even where the drum blocks the view.
- Authored [fittings](../../areas/src/dungeon/fittings.rs) share the generated delve path for eight caches, eight thermal fissures, three impressions, the clutch and three doors. Cold and hot feeds each secure one door to the assay room. The clutch and the Sluice-Key are shared. Thorek awards **Seal of the Crucible** to eligible adventurers individually. The lamp impressions tell a story through the existing key interactions. There is no separate school turn-in.
- The [hammer](../../game/src/dungeon/hoist/hammer.rs) has its own nearby presentation, with a timed flash and sound. Its drop and the wheel’s meltwater are scenery. The flumes end in the surrounding rock. Neither simulates a watershed.

### Design brief and acceptance targets

The sections below preserve the original sequence and test targets. See the [calibration notes](../../calibration/great_shaft/README.md) for measured results and remaining live checks.

Read the [vertical design](verticality.md), [forge draft](sunken-forge-of-bel-khaz-plan-neon.md) and [Ironspine story](../../world_bible/concepts/final/emerald_reach.md). The draft supplies ideas and provisional dimensions. The game data owns IDs, levels, abilities and rewards. File names described as *proposed* below are places to add code.

## The first trip we should be able to play

From the ore gantry the player sees a dented cage pass a row of red windows and disappear into steam. On the other side an empty cage rises. Water spills from a leat onto a wheel. A bell rings, the brake catches, a bridge plate drops. The player's companion steps aboard. For a moment the steam parts and the fire below picks out two patrols on different walks.

At the lower landing a rail disappears under a turquoise fall. The player misses the stop, rounds the bottom safely and comes back up. On a second trip they leave at the rail, walk past the gearing, and take the workers' stair back to the gantry. The same dented cage passes overhead. **This round trip is the first playable milestone.** Keep the inspection walk visible from the cage and the cage visible from the stair.

## Route through the forge

```text
Road → slag chute junction → ore gantry         ⇅ public cage
                              ↕ workers’ stair    ⇅
Steam bays ← wheel house  ← crusher gallery      ⇅
    ├─ Foreman → Sluice-Key → lamp molds ─┐      ⇅ locked until opened below
    └─ long furnace gallery ──────────────┴─ furnace rail
                                                ↕
                                  Furnace Four and retreat ramp
                                                ↕
                                 Magma-Heart → lit return stair
```

Arrows trace a first visit. The workers’ stair and long gallery stay passable in both directions. The return stair rejoins the retreat ramp by Furnace Four. Opening the lower station gives the party a faster trip back up and a faster return after a wipe.

## 1 · Establish the section and the physical limits in parallel

### Solvane · Survey before carving

- Sample the proposed mouth near `[9620, -140]` against the actual Ironspine ridge, road, clearance pads, overburden and drainage. Follow a plausible freight grade to the turntable. Trace the meltwater from upstream through the wheel, tailrace, cooling beds and outflow. Move the proposal if the survey fails. Avoid a special terrain patch at that coordinate.
- Draw a longitudinal section and a transverse cut through the two chain runs. Mark the sightline to the crews, stairs, retreat bays, water head, full cage sweep and camera clearance. Reserve a dry walk in each direction even when every plate is up. See the [excavation recipe](excavation.md).
- Block out **two adjacent public landings**, ore gantry and crusher gallery, with both up and down bays. Put the lower turn below the second landing. The third, furnace-side stop comes later, past an existing progression boundary. Keep the final foundry on foot.
- Save repeatable real Engine camera positions at the gantry, threshold, turn, inspection walk and lower rail. Compare the blockout with concept views and paint-overs under [the scene quality process](../SCENE_QUALITY.md). Check the route without labels, sound or a minimap.

### Engine · Passenger motion before building a cage

[Engine 0.448](https://github.com/ArndRosemeier/Engine/pull/531) handles the rider in its fixed step. The [original controller](https://github.com/ArndRosemeier/Engine/blob/8f25edb701c00f395c8fb817a9e1dbe3b0e4baa6/engine/src/physics_character.rs#L654-L695) missed 1.753 m on a horizontal reversal and about 35 mm on a lift. At 30 Hz its ten-loop test peaked at 12.538 m drift and counted 47 airborne frames.

The fixture uses a level 3 m square deck with two vertical runs and two semicircular turns. Each lap takes ten seconds. At 60 physics steps per second, the measured error between interpolated foot and deck transforms stayed inside the 20 mm allowance.

| Render rate | Peak relative drift in ten laps | Airborne frames |
| --- | ---: | ---: |
| 30 Hz | 0.013 mm | 0 |
| 60 Hz | 0.004 mm | 0 |
| 120 Hz | 0.004 mm | 0 |

Run `cargo test -p engine --lib platforms:: -- --include-ignored --nocapture` in Engine. The other cases exercise walking against motion, getting off on both sides, a free edge, a jump, brakes and reversals, rotation, removal, teleport, a vertical side, a wall and a low ceiling with two riders.

- Give a deck a `Body::kinematic()` collider. Drive its world pose with `set_place` and let the walker supply relative movement. Use `World::character_platform` to identify a passenger. The jump inherits the last velocity at the feet once.
- A blocked passenger stops that body at the last safe substep for the frame. The future circuit must hold its shared phase and keep gates safe when a cage cannot advance. A single body's stop cannot synchronize separate cages.
- Solvane keeps feet in world space and subtracts `character_platform_velocity` once for gait and casting. Run `cargo test -p solvane_game --bin solvane riding_is_neither_running_nor_a_fall -- --ignored` for the host's 16 m descent, health, landing and casting checks.

These numbers describe the isolated Engine fixture. The installed hoist has its own checks in Solvane.

**Exit** — show the moving-box test results and both section views. If rider support fails, keep the walking blockout playable and fix the failing case before decorating the shaft.

## 2 · Build one reusable mechanical circuit

| Owner | Responsibility |
| --- | --- |
| Solvane data and area preparation | Proposed forge file in [data/dungeons](../../data/dungeons) and a reusable machine definition referenced by stable site and machine IDs. Author path, stations, spacing, timing, gate sides, clearances, safe anchors, cargo pattern and visual parts once. |
| Solvane rules | Proposed `rules/src/transport.rs` with a pure route sampler, integer-tick schedule, interlocks and validated checkpoint. Share the same sampler with the windowless host, renderer and tests. |
| Solvane host | Extend [world mechanisms](../../game/src/host_mechanisms.rs) through a small transport module keyed by machine ID. Own phase changes, boarding, obstruction decisions and rider records. Use the [sluice cycle](../../rules/src/sluice.rs) as a checkpoint example. A circuit can have multiple instances. |
| Engine and Solvane presentation | Engine supplies motion, contacts, instances and rendering. Solvane composes wheel, shaft, chain, upright carriers, gates, sound and effects from the sampled pose. No second animation clock. |

Use a closed path with two vertical straights and two semicircular returns. For identical turn radius `R` and straight length `H`, path length is `2H + 2πR`. With `N` cages, pitch is length divided by `N`. Sample cage `i` at `(travel + i × pitch) mod length`. Follow the suspension point and keep the deck upright through the bend. The wheel rotates with chain travel while the waterwheel can continue turning behind the disengaged clutch.

- Solve shaft dimensions and stops together. Check **both runs** at each dwell. A station offset of one pitch on one side alone does not guarantee a matching cage opposite. Derive which bays can open from actual docking positions. Reject misaligned required stops, intersecting cage or passenger envelopes through either turn, missing safe exits and an unreachable bypass during content validation.
- Start with one pitch of travel per departure, gentle acceleration and braking, a four-second open dwell and a two-second warning before closure. These are prototype settings in data. Measure time to board after just missing a cage, including skipped freight-only cages. Aim for another usable cage within 30 seconds. Adjust spacing, speed or cargo pattern after a walk test.
- Repeat a distinctive dent, an ore tub and a broken tool rack by cage ID. Freight cages stay closed to riders. The boarding bay must show where a passenger cage is heading even at rest. Use paired worn arrows, visible return links and differing window colours. Provide a visual warning alongside the bell.

### Gate and boarding contract

```text
travel → brake and verify alignment → secure deck → open and bridge
       → admit → warn → stop admission → clear crossing
       → retract plate → latch gates → release brake → travel
```

All aligned stations share the brake. Unlock a gate only at rest with a matching passenger deck. A closed inner barrier keeps feet away from the gap until the plate is seated. Keep the plate solid until the crossing clears. Never start the chain with a projecting plate, an open gate or a body in the sweep.

A blocked crossing holds the machine. After the warning, prevent fresh entry and allow the remaining traveller to finish crossing. If still blocked after a short configurable grace, guide them to their last supported side using a reserved clear standing point and a swept move. Disconnected seats release reservations immediately. If neither side is clear, stay safely stopped, expose a diagnostic and keep the stair available. Test simultaneous blockers at opposite ends, a player repeatedly trying to enter during closing and an obstructed recovery point. Never crush, drop or push a rider through a gate.

**Exit** — one repeatable full loop covering both ascent and descent, a missed stop, a blocked threshold that clears and an intentionally disabled machine with a walkable return. Reject a bad definition in an offline test. In play, keep unsafe boarding gates shut and the bypass open.

## 3 · Carry a party through the real host

### One clock, no distant simulation

Use the host’s [fixed tick](../../game/src/host.rs) as the time base. Store the epoch, path offset, last transition sequence, hold state and any persistent unlocks. Compute a normal phase by division and remainder. A hold pins the phase until the obstruction clears, then rebases the epoch. A game pause freezes the host tick. Never use wall time, frame count or the sky's accelerated day.

- Register a static machine bound in the area index. When the last observer leaves and nobody is aboard, discard contacts, actors, colliders, sound emitters and active state updates. Keep only the definition and exceptional state. **No per-machine tick outside the player bubbles.** A visible distant wheel samples the same schedule analytically. There is no catch-up simulation. A stopped branch stays stopped.
- Resolve a rider as stable machine ID, cage index, deck-local feet, last safe landing and boarding state. Capture on verified support through the boarding aperture. Release after support transfers to the landing, a deliberate jump or a verified departure. Never apply Engine displacement a second time during host reconciliation.
- Feed the same sampled deck plane, footprint and gate state into [standalone movement](../../game/src/standalone.rs). Verify the rider at each transition with the host's last accepted position and a swept crossing. A client cannot claim an arbitrary cage. Keep passenger support separate from static dungeon floor queries so a patrol never chooses a moving cage as its home.

### Network and recovery

Extend the existing [snapshots and ticks](../../game/src/host_net.rs), [server world](../../game/src/host_server.rs) and [guest view](../../game/src/host_view.rs). Send the clock reference, sequence, exceptions and visible rider bindings on join or interest entry. Replicate changes rather than every link transform. Sample the player and cage at the same presentation time. Reject stale transition sequences. Keep closed gates collidable until the authoritative state allows passage. Follow existing network versioning for changed payloads.

Save persistent unlocks and checkpoint time with the [world](../../rules/src/save.rs). Record a **validated dry landing** for a character saving in transit. On a continuous network reconnect, rebind only if the host still owns that ride and can validate the free point. For a fresh login, unavailable deck, changed layout or missing checkpoint, restore to the most recent valid landing on the already reached side via [arrival](../../game/src/arrival.rs). Fall back to the entrance if the landing no longer exists. Never use the heightfield over the shaft. Load a pre-feature save in the test.

### Companions and combat

- Reserve non-overlapping deck positions when a party approaches. Board through the same gate as the hero. A companion who misses it waits on a marked platform, takes the next usable cage and rejoins at the hero's confirmed exit. Cancel the reservation if the hero returns, leaves, dies or dismisses them. Test a full cage, one companion left behind and a leader who rides through a turn. Suspend ordinary catch-up while separated by a closed gate. Pets must not block departure.
- Use [Passages](../../rules/src/passage.rs) for protected landings. Add bounded moving protection for occupied decks through the same combat policy. Separate rider immunity from the existing segment-blocking behaviour where necessary. A shot between unrelated combatants across the empty shaft must still work. Do not register the shaft as a Sylvaris lift, which would grant mid-air jumps.
- Place the first hostile bay beyond the protected threshold. Prove that a rider cannot attack out, a ranged enemy cannot shoot in, and an effect already in flight cannot hit after boarding. Cover melee, area effects, periodic damage, pets, threat and pursuers. Combat resumes on leaving safety. Retest the original Ascension Wells.

**Exit** — replay the same scripted crossings solo, with a recruit, with two clients on different floors and on the standalone server. Inject delayed and reordered updates, a disconnect during gate closure, a late join mid-turn and a reload while descending. Check rider positions, gate state, health, landing and party reunion. Travel twice outside streaming range and back. Log the number of active machines and broadcast updates with no observers. Both must reach zero.

## 4 · Turn the circuit into the Sunken Forge

Keep `sunken_forge_of_bel_khaz` as the discovery target. Use [the bestiary](../../data/bestiary/sunken_forge_of_bel_khaz.json) for the four wings and three bosses. Check existing assets and abilities before adding missing variants through the shared pipelines. Resolve the [quest](../../data/quests.json) and [endgame](../../data/endgame.json) references in tests. No new quest ID for a different entrance.

| Playable increment | What a player can read in the space | Progression and proof |
| --- | --- | --- |
| Upper Ore-Hoist & Slag Tunnels · 18–22 | Turntable, nursery-lamp docket, one landmark cage and two scrap crews visible on different walks. | A short school errand can turn back here with a rubbing of the docket. Watch the lower patrol pass, then take the stair behind the upper one. Verify warrior and magician exploration credit. |
| Clockwork Sluice-Gates · 21–25 | Follow the drive shaft to the wheel house. A wet rail and hiss precede each steam burst. Recesses give a lone hero cover. | Foreman Rust-Spanner's Sluice-Key opens the service path. The long furnace gallery reaches the same destination. Place the valve ledger here as the second lamp clue. A stopped lift cannot lock either route. |
| Great Crucible Floor · 24–28 | Slag channels below, four furnace bays, a conspicuous retreat ramp by Furnace Four. | Open the furnace-side station **from this floor**. Until then its barrier stays closed on both runs. The lift now shortens the return. Test the Colossus with the drake alive and after clearing the ramp. |
| Magma-Heart Foundry · 27–30 | Thorek's hammer is silhouetted against the fall. Piers break sight across the casting bed. The lamp mold reveals the second mark. | Reach the anvil on foot. Prove `runesmith_thorek` credit for `seal_of_the_forge`, preserve the existing eligibility rules and test corpse recovery from the entrance. Leave by the lit return stair. |

### Stacked spaces and population

The [wake policy](../../game/src/host_sleep.rs) uses a 220 m wake radius and 4.5 vertical weight for explicitly grounded camps. At zero horizontal offset that is about **49 m**. The forge draft's 18–24 m changes of elevation can wake several floors. A room directly above the player can therefore be close enough to wake despite a solid floor between them.

1. Prepare room IDs, traversable links, lookout sightlines and vertical spans from the same geometry used for floors and map connections. Mark stairs and currently docked routes separately from sightlines. Keep NPC pathfinding off the lift in the first version.
2. Keep the existing distance test as a broad filter. For sites with room metadata, include the occupied room, nearby reachable approaches and deliberately visible rooms. Union across living players, prefetch the next landing and preserve visible chases. Use the same eligibility for [worker requests](../../game/src/host_population.rs) and wake/retirement. Preserve normal distance handling elsewhere.
3. Place three vertically overlapping test rooms. From the gantry the visible crew must walk, the sealed crew must stay dormant, and a second player entering below must activate that room independently. Test floor selection, sight, sound, aggro, loot expiry and the last player leaving. A malformed distant route must still be isolated. Profile nearby work and inspect a trace while riding past the busiest landing.

### Art, sound and performance

Use a bright cold inlet, dark oiled stone, worn bronze, red inspection windows and warm slag below. Match wheel paddles to falling water and drive ratios to the chain. Give the hammer a readable light pulse that briefly reveals depth. Leave the boarding edge readable through steam. Use positional chain chatter, brake clack, water and a muffled forge beat. Test with sound muted and the shortest and tallest playable bodies.

Prepare meshes, route bounds, navigation and collision descriptions off the frame thread. Instance repeated links and rollers, simplify the distant runs, and animate from sampled transforms. No rigid body per chain link. Keep textures at 512 or below unless a comparison justifies more. Compare machine off, near and distant in the same camera trace. Record frame time, draw calls, live bodies, memory after repeated visits and the worst arrival frame. Keep the dry route open if the machine fails to load.

## 5 · Delivery order and release decision

1. **Engine fixture and Solvane section** — publish the test, section cuts and representative in-game views. Decide whether Engine needs a change from the fixture.
2. **Rules and geometry** — land the sampler, validator, obstruction tests and a two-stop calibration scene. Capture a continuous moving shot through both turns.
3. **Host and party** — land boarding, protection, replication, save migration and failure recovery together behind the calibration scene. Run the party matrix above.
4. **Forge entrance and first loop** — connect the first two wings, patrols, populated overlooks, dry bypass and lamp-cup clues. Walk in from the road and return. Verify the level map and the sealed-room test before expanding.
5. **Depths and rewards** — add the lower station, Crucible and Foundry. Test all three bosses, loot, discovery, seal and wipe routes. Validate the complete dungeon offline, including floors, ceiling clearance, patrol paths and all doors in both states.
6. **Release review** — attach individual screenshots and an uninterrupted ride, test results and performance comparison. Run each repository's required checks before merge. Let a first-time visitor find the descending side, miss a stop, recognise the original gantry and return with a companion without instructions. Expand the machinery only after that succeeds.

Reuse the **route and support code** where a machine earns its place. The next layout study is Root-Maw's crossing above, through and below one root. Cinderwick is the next candidate for a mechanical drive. Follow the [remaining site order](verticality.md#give-each-site-its-own-way-of-using-height) and give each its own way of using height.
