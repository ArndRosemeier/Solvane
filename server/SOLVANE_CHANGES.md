# What Solvane must change to run on `solvane_server`

The server crate is new and stands alone: nothing in the game uses it yet, and
it does not touch today's co-op (`coop/`, `game/src/coop.rs`,
`game/src/host_net.rs`). This file collects what the game has to change to move
onto it, written while the server was built. Plan:
<https://claude.ai/artifact/4Xe7xb6nHgYx6rerWK5RBd>.

## What the server is

- One world, ticked at 20 Hz (`Settings::hz`), by a `Simulation` the game fills in.
- Each player gets only units within 400 m (`Rates::far_m`; a unit already shown
  stays until 420 m so nothing flickers at the edge). That is a filter on
  sending, not a region: there are no borders, and nothing changes owner.
- Reliable, in tick order: a unit's arrival (`Enter`: info, state, motion), its
  departure, its state when it changes, events by `Reach`, the player's own
  private data when it changes.
- Datagrams, which may be lost: positions at 5 Hz within 120 m, 2 Hz farther
  out, and only for units whose motion the client would guess wrongly
  (`Drift`: 0.3 m, 10 degrees, 0.5 m/s, or 3 s old). The client acks what it
  took in (`Up::Ack`, newest tick and a 64-tick mask). An update unconfirmed
  after 0.5 s is taken as lost, and drift is measured from what the client
  surely has, so it is sent again.
- About 12 bytes a position (offset from a 64 m anchor, 1/64 m steps, a byte
  of angle). The client goes on along the last update and eases onto the next
  over 0.15 s (snaps past 8 m: a teleport or a portal).

Measured with the toy world in `server/tests` (4,000 mobs over 4 x 4 km, a
third of them walking, players standing; `cargo test -p solvane_server
--release -- --ignored --nocapture`, cloud container, one core):

| players | bytes per player | server tick |
| --- | --- | --- |
| 8 | 780 B/s | 0.6 ms |
| 32 | 750 B/s | 1.4 ms |
| 64 | 780 B/s | 2.6 ms |
| 256 | 830 B/s | 10 ms |
| 64 in one 100 m town | 670 B/s | 2.7 ms |

Today's co-op sends about 12 to 13 KB/s per player in a fight. The toy's
states hardly change and its mobs don't fight, so a real fight costs more
(state and events); the shape of the curve is the point: the bytes per player
do not grow with the number of players.

## Since 0.631: mobs that wake and sleep (Solvane 0.646 to 0.658)

Camps now sleep while no player is near and wake as one comes; a sleeping
camp holds no unit at all, and its slots go back to a pool (`Host::free_units`,
`Fight::park_unit`, `Fight::recycle_unit`) for the next camp to wake. Overland
packs stream per 128 m cell (`host_spawner.rs`), and the density slider
multiplies the roaming population up to 10x. What that means for the server:

- **Recycled ids.** One `UnitId` can be a gnoll now and a wolf a second later.
  `Simulation::units` gives each unit a `life` (`Live`); `Host` counts it up
  in `recycle_unit` (a per-slot counter beside `Fight::units`). The server
  sends `Leave` and a fresh `Enter` when the life differs (tested in
  `an_id_given_to_another_mob_shows_the_new_mob_not_the_old_one`).
- **Parked slots are not units.** `units` lists only what is in the world:
  awake mobs, players, pets. A sleeping camp costs the server nothing, which
  is what makes the 10x density affordable on the wire too.
- **The guest's mirror fits the circle.** Today a guest mirrors every unit in
  id order (`Born::Parked` fills the gaps). With the server it holds only what
  is in its circle: an `Enter` recycles the slot into that unit (the code is
  there: `recycle_mirror_camp_mob`), a `Leave` parks it (`park_mirror_mob`).
- **Far silhouettes stay on each player's side.** `far_life.rs` draws distant
  camps from the camp specs every install has; only which camps are cleared
  (`Host::dead_timers`) comes from the server, in the shared state.
- **Shared state.** The world's clock, difficulty, density, open fixtures,
  sluice, pyre deadlines and door signals (today in `WorldSnap` and `NetTick`
  beside the units) go in `Game::Shared`, sent to every player when it
  changes.

## Changes, in the order they can be made

### 1. A `Simulation` over `Host`

**Done (0.659):** `game/src/host_server.rs`, `HostWorld` (the game lends its
`Host` to `Server::tick` each rules tick; the server owns no world), with
`Born` as info, `UnitNet` (fight state without position, camp life, gear,
corpse) as state, `Stamped` events, `SeatNet` private, `WorldNet` shared.
Serde inside `Wire` for now. Test: `game/tests/server_world.rs`. Fight events
are routed by an exhaustive match (`fight_unit`); the other host events still
find their player through their `who` field (`player_of`) and want the same
exhaustive match.

`Host` (game/src/host*.rs, about 21,000 lines) already runs the whole world.
It becomes the server's `Simulation`:

| `Simulation` | From `Host` today |
| --- | --- |
| `join(client, name, character)` | `Host::join_saved_as` with the player's `CharacterSave` |
| `leave(client)` | `Host::leave` (host_net.rs) |
| `intent(client, intent)` | `Host::apply_intent(PlayerId, Intent)`, `ClientId` mapped to `PlayerId` |
| `step(dt)` | `Host::tick` |
| `units(out)` | positions of `Fight` units, mob bodies and players |
| `info(unit)` | today's `Born` recipe (what a guest needs to make the body) |
| `state(unit)` | `UnitMirror`, without the position (rules/src/fight/mirror.rs) |
| `viewer(client)` | the player's unit and feet |
| `take_events(out)` | `Host`'s event stream (`Stamped`), each with a `Reach` |
| `private(client)` | `AvatarNet` (inventory, kit, quests, standing) |

`Game::Intent` is `intent::Intent`, `Character` is `CharacterSave`; each
needs a `Wire` impl. Start by serialising them as today (serde into bytes
behind `Wire`), and pack the frequent ones (`Intent::Moved`) by hand.

### 2. Every event says whom it concerns

Today every event goes to every guest. Each event kind needs a `Reach`:
fight events (`FightEvent`: hits, casts, deaths) are `Reach::Unit(target)`;
loot, quest and bag events `Reach::Client`; doors, sluices, bells
`Reach::Place`; the clock, weather and world messages `Reach::Everyone`.
Missing one is a bug a player sees (a hit with no number), so give the event
enum a function that must name a `Reach` for every variant (a `match` with no
`_`), and a guard test.

### 3. State when it changes, not every tick

`Publisher::tick` (host_net.rs) builds `fight.mirror(u)` for every unit every
tick, which the mob-density notes flagged too. The server compares `state`
with what each player has, per unit in view; the first step is to make
`state(unit)` cheap (no allocation) and leave position out of it. Later: a
dirty list kept by `Fight` (units whose state changed this tick), so the
server reads only those.

### 4. Moving mobs without Engine

Mobs now move in the play loop on the host: `land::walk_body` and
`World::slide` over the solids Engine makes as tiles load (play_loop.rs,
wildlife.rs, nav.rs). A server has no Engine `World`, and on another machine
no renderer at all. Needed: a walk map, the ground heights and the solids
(trunks, rocks, fences, walls, houses) baked from the same placement rules,
with the same `slide` behaviour. Two ways (plan step 3):

- Bake it once per world version and ship it, or bake it at the first server
  start. Every mob step is then a lookup.
- Have the nearest client move mobs it can see, the server keeping the rules.
  No land on the server, but a mob between two players can stutter at the
  handover, and a client can cheat.

Until then the in-process server keeps the host's `World` for movement only.

The standalone server (0.666, `standalone.rs`) moves awake mobs on the
towns' ground (`MapTowns::body_y`: town floors, dungeon storeys) with no
solids: until the walk map exists a mob there walks through trees, rocks and
fences, and wild animals stand still (the game's wildlife moves them, which
the server does not run).

### 5. Out of the game crate

`Host` lives in the game crate, which pulls in Engine, the renderer, egui and
audio. A server program needs a crate without them. What host*.rs takes from
Engine is small: `engine::rng` (seeded hashes, in procgen, no GPU),
`settlement::solids::SolidBox` and `solids::Solid` (plain shapes), glam
`Vec3`, and `World` in the factions code and in tests. What it takes from the
game crate is larger: `intent`, `view`, `encounters`, `nav`, `item_view`,
`towns`, `glog`, `bot`, `townsfolk`, `portals`, `land`, `loot_click`,
`dungeon`, `world_map`, `space`, `party_chat`, `camps`. The move: a
`solvane_world` crate with `Host` and the parts of those modules that hold
rules, data and plain shapes, the game crate keeping only what draws. Do it in
slices, one module at a time, the game building after each.

### 6. The host player becomes a client

With the server in a thread of the game, the player who hosts talks to it
through a `View` like everyone else (a memory link, no network). Single player
does the same, so solo and co-op are one path. That removes the guest's
mirror `Host` (`is_mirror()`), the separate `Born`/`UnitMirror` apply path in
`host_net.rs`, and `session.act` (every intent goes up the link). The game's
HUD, target frames, loot windows and quest book read from the `View` and the
private data instead of from `Host`.

A transition step: keep `Host` in the game for drawing, fed from the `View`
the way a guest's mirror is today, and move the screens over one by one.

### 7. Corrections the client must take

The client moves its own unit (as a guest does today). The server must be able
to overrule it: a teleport, a portal, `Arrival::put`, being knocked back or
rooted. That needs a reliable `Down::Correct { motion }` for the player's own
unit, and the server checking a client's reported moves (speed, height) when
strangers play together.

### 8. Saves

The world's save (camps, open gates, cleared bosses, the chart) stays with the
server: in its own folder when it runs as a program. Characters: today a guest
takes theirs home. Undecided (plan, open questions): characters live on the
server, travel with the player, or both.

### 8b. The standalone server

Done (0.666): `solvane-server.exe` beside `solvane.exe` in the one install
(`src/bin/server.rs` starts `solvane --server`). The world is built by the
game's own setup (`server_mode.rs`: `prepare_land`, `world_host`,
`world_books`, the camps and the overland streamer, no Engine `World`) and run
by `standalone::ServerLoop` at 20 Hz with `GameServer::standalone` (no player
0; joining players stand where they left this map, else in their people's
town). Its world is saved every two minutes and on `quit` in the save
folder's `server` folder. Options: `--name`, `--port`, `--saves`,
`--xp` (how fast everyone levels, 0.866).

Still open: solids (section 4), wildlife movement, the setup still building a
few things only a screen needs (dungeon props through `world_host`'s delve
plan), the server's own difficulty and population.

### 9. Settings as data

`Rates` and `Drift` belong in `data/session.json` beside today's `net` block
(`snapshot_hz_near`, `near_radius`, which go away with the old co-op).

### 10. Transport

Done (0.661, 0.664). `transport::Transport` and `Link` are the seam:
`memory` (in-process, tests) and `udp` (std UDP, no QUIC: a reliable ordered
stream with acks and resends, and datagrams for positions under 1,100 bytes).
gamehub lists a hosted game (`solvane_coop::Listed`: name, host, the
addresses on the host's network) and its introducer
(`introducer.futuremagic.de:8491`, gamehub `src/introducer.ts`) tells host
and player each other's address under the lobby code (`transport::introduce`,
`UdpServer::introduce`, `UdpLink::find`); no game traffic touches gamehub.
Host a game opens `GameServer` on the network; Join game connects a
`DirectGuest`, whose world copy is kept from its `View` by `host::view`
(`world_snap` once, `Host::apply_view` a frame). Players and pets are `wide`:
seen by everyone wherever they are.

Still open: a host behind a router that drops unasked packets (symmetric NAT,
some carrier-grade NAT) cannot be reached and no relay stands in; the player
is told why. IPv4 only. The co-op demos and local companions still use
gamehub's relay (`coop.rs`), to be moved next.

Voices go beside the world, as datagrams of their own that are never sent
again (`Server::listen` and `say`, the client's `say` and `take_voices`; [Party voice](../docs/ARCHITECTURE.md#party-voice)).

### 11. The main thread

The in-process server ticks on its own thread (`engine::parallel` background
thread), never in the frame. The `View` is polled once a frame, so a slow
server tick shows as late positions, not a hitch.

### 12. Tests to carry over

The co-op guards in `coop/tests` and `game/tests/coop.rs` (a full world opens
once, a late guest keeps up, trades, party chat, difficulty following the
host, guest saves) move to the new path as they are rewritten, with the
server's own tests (`server/tests/world.rs`: what each player sees, who gets
what, how close the shown world stays when datagrams are lost, bytes per
player).
