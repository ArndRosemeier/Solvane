//! Co-op for Solvane on top of gamehub: one host runs the world, up to three guests play in it.
//!
//! The shape follows `data/session.json` and `systems/ALPHA_PLAN.md`:
//!
//! - **Intents in.** A guest's game turns keys and clicks into its `Intent` values and hands
//!   them to [`Guest::send_intent`]. On the host they come out of [`Host::poll`] as
//!   [`HostEvent::Intent`] with the guest's [`Seat`]; the host applies them through the same
//!   `apply_intent` as its own (seat 0). Solo is a host with no guests and needs none of this.
//! - **Events out.** Each rules tick the host hands its event stream to [`Host::publish`]; every
//!   guest gets it as [`GuestEvent::Tick`] and drives animation, effects, sound and the log from
//!   it, as the host does. A full [`Host::snapshot`] starts every guest off (and whenever the
//!   relay asks for one: [`HostEvent::NeedSnapshot`]).
//! - **The host owns the world, each player their character.** A guest brings its character
//!   ([`Guest::join`]); the host sends what it gains back ([`Host::send_character`]) and the
//!   guest saves it at home.
//! - **No host migration, no pause.** When the host quits, guests get the warning from
//!   `session.json` ([`Host::close`] → [`GuestEvent::HostClosing`]), then
//!   [`GuestEvent::HostGone`]: they save and return to their own world. If the relay makes a
//!   guest the host because the host dropped, that is the same `HostGone`.
//!
//! The session is generic over the game's types ([`Game`]), so it does not wait for the `game`
//! crate. It runs over a real socket ([`gamehub::Socket`]) or the in-memory relay
//! ([`gamehub::MemoryRelay`]) for tests and verify runs.

use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::time::{Duration, Instant};

use gamehub::{Client, Event, PlayerId, RoomInfo, RoomSpec, Transport};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use gamehub;
mod snapshot;
use snapshot::Job;
use std::collections::VecDeque;

/// Bumped when the messages below change shape. Host and guests must agree on it and on the
/// game build.
pub const PROTOCOL: u32 = 2;

/// The `game` field of a Solvane room's meta, so lobbies of a shared app can tell rooms apart.
pub const GAME: &str = "solvane";

/// The most messages a guest sends per second. gamehub allows 60 per socket (burst 120); a
/// guest's intents go out in batches at most this often, so a game may send one every frame.
pub const GUEST_SENDS_PER_SEC: f32 = 30.0;

/// A place in the party: 0 is the host, guests get 1, 2, 3 in the order they arrive (a freed
/// seat is reused). Seats are what the game keys its player characters by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Seat(pub u8);

impl Seat {
    pub const HOST: Seat = Seat(0);
}

/// The game's own types. The session only moves them; it never looks inside.
pub trait Game {
    /// What a player asks for (move, use ability on target, loot, ...).
    type Intent: Serialize + DeserializeOwned + Clone;
    /// One entry of the host's event stream (cast started, hit, death, ...).
    type Event: Serialize + DeserializeOwned + Clone;
    /// The whole world as a guest needs it to start.
    type Snapshot: Serialize + DeserializeOwned + Send + 'static;
    /// Keep small test worlds synchronous. A full game supplies a worker initializer.
    fn large_snapshot(_world: &Self::Snapshot) -> bool {
        false
    }
    fn background_thread() {}
    /// A player's character: what a guest brings and takes home.
    type Character: Serialize + DeserializeOwned + Clone;
}

/// Why something failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoopError(pub String);

impl std::fmt::Display for CoopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CoopError {}

/// How many bytes `v` takes as JSON, without writing them anywhere: the
/// bandwidth readouts ask for it on every tick.
pub fn json_size(v: &impl Serialize) -> u64 {
    struct Size(u64);
    impl std::io::Write for Size {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 += bytes.len() as u64;
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut size = Size(0);
    serde_json::to_writer(&mut size, v).map_or(0, |()| size.0)
}

impl From<serde_json::Error> for CoopError {
    fn from(e: serde_json::Error) -> Self {
        CoopError(format!("could not encode: {e}"))
    }
}

// ---------------------------------------------------------------------------
// Wire messages (JSON inside gamehub's envelope)
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
enum ToHost<I, C> {
    Hello {
        proto: u32,
        build: String,
        character: C,
    },
    /// Intents numbered `first`, `first + 1`, ... in order.
    Intents { first: u64, intents: Vec<I> },
    /// A tick went missing (the relay drops a socket's messages past its rate limit): please
    /// send a snapshot.
    Resync,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
enum ToGuest<C> {
    Welcome { seat: Seat },
    Refused { reason: String },
    Character { character: C },
    Closing { seconds: f32 },
}

/// The room state: a snapshot and the tick it was taken after.
#[derive(Serialize, Deserialize)]
struct SnapshotWire<S> {
    tick: u64,
    snapshot: S,
}

/// A room delta: one tick's events, and per seat the last intent handed to the host's game.
#[derive(Serialize, Deserialize)]
struct TickWire<E> {
    tick: u64,
    events: Vec<E>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    acks: BTreeMap<u8, u64>,
}

/// What a Solvane room says about itself in the lobby.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoomMeta {
    pub game: String,
    pub proto: u32,
    /// The game's build (Solvane's VERSION): host and guests must run the same one.
    pub build: String,
    /// The host's world, shown in the lobby.
    pub world: String,
    /// Free seats left.
    pub open: u8,
    /// The host's character, shown in the list of open games.
    #[serde(default)]
    pub host: String,
    /// A game served directly (the game server, not through gamehub): the
    /// addresses players may reach it at on the host's own network. Players
    /// far away find it through the introducer under the room's code.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub direct: Vec<String>,
    /// Players in a direct game, host included (gamehub sees only the host).
    #[serde(default)]
    pub players: u8,
}

/// A Solvane room in the lobby.
#[derive(Debug, Clone, PartialEq)]
pub struct Listing {
    pub code: String,
    pub name: String,
    pub meta: RoomMeta,
    /// Players in the world now, and how many it takes.
    pub players: u32,
    pub max_players: u32,
    /// Whether this build can join it.
    pub compatible: bool,
}

/// The Solvane rooms among a lobby's rooms, for the co-op lobby screen.
pub fn listings(lobby: &[RoomInfo], build: &str) -> Vec<Listing> {
    lobby
        .iter()
        .filter_map(|r| {
            let meta: RoomMeta = serde_json::from_value(r.meta.clone()).ok()?;
            (meta.game == GAME).then(|| Listing {
                code: r.id.clone(),
                name: r.name.clone(),
                players: if meta.direct.is_empty() {
                    r.players
                } else {
                    u32::from(meta.players)
                },
                max_players: r.max_players,
                compatible: meta.proto == PROTOCOL && meta.build == build,
                meta,
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Host
// ---------------------------------------------------------------------------

/// How a host opens its world.
#[derive(Debug, Clone, PartialEq)]
pub struct HostOptions {
    pub room_name: String,
    /// Shown in the lobby, or joined by code only.
    pub public: bool,
    /// The whole party, host included (`session.json` party.max_players).
    pub max_players: u8,
    /// Seconds of warning when the host quits (`session.json` host_leaves.warning).
    pub leave_warning: f32,
    pub build: String,
    pub world: String,
    /// The host's character, shown in the list of open games.
    pub host: String,
}

impl HostOptions {
    /// Options from the rules data (`data/session.json`).
    pub fn from_rules(
        session: &solvane_rules::world_rules::Session,
        build: &str,
        world: &str,
    ) -> Self {
        HostOptions {
            room_name: world.to_string(),
            public: true,
            max_players: session.party.max_players.clamp(1, u8::MAX as u32) as u8,
            leave_warning: session.host_leaves.warning,
            build: build.to_string(),
            world: world.to_string(),
            host: String::new(),
        }
    }
}

/// What the host's game hears.
#[derive(Debug, Clone, PartialEq)]
pub enum HostEvent<G: Game> {
    /// The room is open; guests join with this code.
    Opened { code: String },
    /// The room could not be opened (`reason` from the relay, or the connection).
    OpenFailed { reason: String },
    /// A guest arrived with its character. Place it beside the host (session.json join).
    GuestJoined {
        seat: Seat,
        name: String,
        character: G::Character,
    },
    /// A guest left or dropped. Save what it gained before forgetting it.
    GuestLeft { seat: Seat },
    /// A guest's intent. Apply it as you apply your own.
    Intent { seat: Seat, intent: G::Intent },
    /// Send a full snapshot ([`Host::snapshot`]) at the end of this tick, after its
    /// [`Host::publish`]: after opening, when a guest arrives, and when the relay's history has
    /// grown long.
    NeedSnapshot,
    /// The connection is gone. Guests are gone with it; the world goes on solo.
    Lost { reason: String },
}

struct GuestSeat {
    seat: Seat,
    name: String,
    last_intent: u64,
}

/// The host's side of a co-op session.
pub struct Host<G: Game, T: Transport = gamehub::Socket> {
    hub: Client<T>,
    options: HostOptions,
    code: Option<String>,
    guests: BTreeMap<PlayerId, GuestSeat>,
    closing: bool,
    bytes_out: u64,
    snapshot_bytes: u64,
    // Mutate only via snapshot, publish and flush_snapshot. Deltas may not overtake their base.
    encoding: Option<Job<Value>>,
    following: VecDeque<Value>,
    _game: PhantomData<G>,
}

impl<G: Game, T: Transport> Host<G, T> {
    /// Open a room on a connected client (it may still be connecting).
    pub fn open(mut hub: Client<T>, options: HostOptions) -> Self {
        let meta = Self::meta(&options, options.max_players.saturating_sub(1));
        let spec = RoomSpec::new(&options.room_name)
            .max_players(options.max_players as u32)
            .meta(meta);
        let spec = if options.public { spec } else { spec.private() };
        hub.create(spec);
        Host {
            hub,
            options,
            code: None,
            guests: BTreeMap::new(),
            closing: false,
            bytes_out: 0,
            snapshot_bytes: 0,
            encoding: None,
            following: VecDeque::new(),
            _game: PhantomData,
        }
    }

    fn meta(options: &HostOptions, open: u8) -> Value {
        serde_json::to_value(RoomMeta {
            game: GAME.into(),
            proto: PROTOCOL,
            build: options.build.clone(),
            world: options.world.clone(),
            open,
            host: options.host.clone(),
            direct: vec![],
            players: 0,
        })
        .expect("room meta encodes")
    }

    /// The room code to give friends, once open.
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// How the room was opened (its name, the most players).
    pub fn options(&self) -> &HostOptions {
        &self.options
    }

    /// The guests now in the world, by seat.
    pub fn guests(&self) -> Vec<(Seat, String)> {
        let mut g: Vec<_> = self
            .guests
            .values()
            .map(|s| (s.seat, s.name.clone()))
            .collect();
        g.sort();
        g
    }

    /// Bytes this host has sent (snapshots, ticks, messages), for the bandwidth budget
    /// (`session.json` net.kb_per_s_per_guest).
    pub fn bytes_out(&self) -> u64 {
        self.bytes_out
    }

    /// The underlying client.
    pub fn client(&self) -> &Client<T> {
        &self.hub
    }

    /// Everything that happened since the last call. Call it once a frame, before the tick.
    pub fn poll(&mut self) -> Vec<HostEvent<G>> {
        let mut out = Vec::new();
        if let Err(e) = self.flush_snapshot() {
            self.hub.close();
            out.push(HostEvent::Lost { reason: e.0 });
            return out;
        }
        for e in self.hub.poll() {
            match e {
                Event::Joined { room, .. } if self.code.is_none() => {
                    self.code = Some(room.id.clone());
                    out.push(HostEvent::Opened { code: room.id });
                    out.push(HostEvent::NeedSnapshot);
                }
                Event::Error { code, req: Some(_) } if self.code.is_none() => {
                    out.push(HostEvent::OpenFailed { reason: code });
                }
                Event::Msg { from, data } => self.on_msg(from, data, &mut out),
                Event::PlayerLeft(id) => {
                    if let Some(g) = self.guests.remove(&id) {
                        out.push(HostEvent::GuestLeft { seat: g.seat });
                        self.update_meta();
                    }
                }
                Event::NeedSnapshot => out.push(HostEvent::NeedSnapshot),
                Event::Closed { reason } => {
                    for (_, g) in std::mem::take(&mut self.guests) {
                        out.push(HostEvent::GuestLeft { seat: g.seat });
                    }
                    if self.code.is_none() {
                        out.push(HostEvent::OpenFailed { reason });
                    } else {
                        out.push(HostEvent::Lost { reason });
                    }
                }
                _ => {}
            }
        }
        out
    }

    fn on_msg(&mut self, from: PlayerId, data: Value, out: &mut Vec<HostEvent<G>>) {
        // Anything that does not read as our message is ignored: a guest cannot break the host.
        let Ok(msg) = serde_json::from_value::<ToHost<Value, G::Character>>(data) else {
            return;
        };
        match msg {
            ToHost::Hello {
                proto,
                build,
                character,
            } => {
                if self.guests.contains_key(&from) {
                    return;
                }
                let refuse = if self.closing {
                    Some("the host is closing the world".to_string())
                } else if proto != PROTOCOL || build != self.options.build {
                    Some(format!(
                        "version: host {} (protocol {PROTOCOL}), you {build} (protocol {proto})",
                        self.options.build
                    ))
                } else {
                    None
                };
                let seat = (1..self.options.max_players)
                    .map(Seat)
                    .find(|s| !self.guests.values().any(|g| g.seat == *s));
                let reason =
                    refuse.or_else(|| seat.is_none().then(|| "the party is full".to_string()));
                if let Some(reason) = reason {
                    self.tell_guest(from, &ToGuest::<G::Character>::Refused { reason });
                    return;
                }
                let seat = seat.expect("checked");
                let name = self
                    .hub
                    .players()
                    .iter()
                    .find(|p| p.id == from)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| format!("player-{from}"));
                self.guests.insert(
                    from,
                    GuestSeat {
                        seat,
                        name: name.clone(),
                        last_intent: 0,
                    },
                );
                self.tell_guest(from, &ToGuest::<G::Character>::Welcome { seat });
                self.update_meta();
                out.push(HostEvent::GuestJoined {
                    seat,
                    name,
                    character,
                });
                out.push(HostEvent::NeedSnapshot);
            }
            ToHost::Resync => {
                if self.guests.contains_key(&from) {
                    out.push(HostEvent::NeedSnapshot);
                }
            }
            ToHost::Intents { first, intents } => {
                let Some(g) = self.guests.get_mut(&from) else {
                    return;
                };
                for (n, intent) in (first..).zip(intents) {
                    // Repeated intents are dropped; the guest's prediction learns from the acks.
                    if n <= g.last_intent {
                        continue;
                    }
                    g.last_intent = n;
                    // One that does not read as an intent is skipped (and still acked).
                    if let Ok(intent) = serde_json::from_value(intent) {
                        out.push(HostEvent::Intent {
                            seat: g.seat,
                            intent,
                        });
                    }
                }
            }
        }
    }

    /// Turns away the guest at `seat` after [`HostEvent::GuestJoined`]: its
    /// character does not fit into this world. The guest hears `reason`.
    pub fn refuse(&mut self, seat: Seat, reason: String) {
        let Some(id) = (self.guests.iter()).find_map(|(id, g)| (g.seat == seat).then_some(*id))
        else {
            return;
        };
        self.guests.remove(&id);
        self.tell_guest(id, &ToGuest::<G::Character>::Refused { reason });
        self.update_meta();
    }

    fn tell_guest(&mut self, to: PlayerId, msg: &ToGuest<G::Character>) {
        let data = serde_json::to_value(msg).expect("our messages encode");
        self.bytes_out += json_size(&data);
        self.hub.send(data, Some(to));
    }

    fn update_meta(&mut self) {
        let open = self
            .options
            .max_players
            .saturating_sub(1)
            .saturating_sub(self.guests.len() as u8);
        let meta = Self::meta(&self.options, open);
        self.hub.set_room(gamehub::RoomChanges {
            meta: Some(meta),
            ..Default::default()
        });
    }

    /// The whole world after `tick`. Guests start (and restart) from it.
    pub fn snapshot(&mut self, tick: u64, snapshot: G::Snapshot) -> Result<(), CoopError> {
        if self.snapshot_pending() {
            return Err(CoopError("a snapshot is still being sent".into()));
        }
        let large = G::large_snapshot(&snapshot);
        let wire = SnapshotWire { tick, snapshot };
        if large {
            self.encoding = Some(Job::start(G::background_thread, move || {
                snapshot::pack(wire)
            })?);
        } else {
            self.send_snapshot(snapshot::pack(wire)?);
        }
        Ok(())
    }

    pub fn snapshot_pending(&self) -> bool {
        self.encoding.is_some()
    }

    pub fn snapshot_bytes(&self) -> u64 {
        self.snapshot_bytes
    }

    fn send_snapshot(&mut self, data: Value) {
        let bytes = data.as_str().expect("base64 state").len() as u64 + 2;
        self.bytes_out += bytes;
        self.snapshot_bytes += bytes;
        self.hub.set_state(data);
    }

    fn flush_snapshot(&mut self) -> Result<(), CoopError> {
        if let Some(result) = self.encoding.as_ref().and_then(Job::poll) {
            self.encoding = None;
            self.send_snapshot(result?);
            for delta in self.following.drain(..) {
                self.hub.send_delta(delta);
            }
        }
        Ok(())
    }

    /// One rules tick's events, with the acks of the guests' intents handed out so far. Send
    /// every tick, also an empty one, numbered one up from the last: a guest that misses one
    /// asks for a snapshot. Publish at the rules rate (`session.json` net.sim_hz, 20): gamehub
    /// drops a socket's messages past 60 a second.
    pub fn publish(&mut self, tick: u64, events: &[G::Event]) -> Result<(), CoopError> {
        let acks: BTreeMap<u8, u64> = self
            .guests
            .values()
            .filter(|g| g.last_intent > 0)
            .map(|g| (g.seat.0, g.last_intent))
            .collect();
        let data = serde_json::to_value(TickWire {
            tick,
            events: events.to_vec(),
            acks,
        })?;
        self.bytes_out += json_size(&data);
        if self.snapshot_pending() {
            self.following.push_back(data);
        } else {
            self.hub.send_delta(data);
        }
        Ok(())
    }

    /// Send a guest what its character has become, for it to save at home (on the events in
    /// `session.json` save.autosave_events and every autosave).
    pub fn send_character(
        &mut self,
        seat: Seat,
        character: &G::Character,
    ) -> Result<(), CoopError> {
        let Some(id) = self
            .guests
            .iter()
            .find(|(_, g)| g.seat == seat)
            .map(|(id, _)| *id)
        else {
            return Err(CoopError(format!("no guest in seat {}", seat.0)));
        };
        let data = serde_json::to_value(ToGuest::Character {
            character: character.clone(),
        })?;
        self.bytes_out += json_size(&data);
        self.hub.send(data, Some(id));
        Ok(())
    }

    /// Start quitting: guests get the warning and save; nobody new may join. Keep running the
    /// world for `leave_warning` seconds, then call [`Host::leave`].
    pub fn close(&mut self) -> f32 {
        self.closing = true;
        let seconds = self.options.leave_warning;
        let data =
            serde_json::to_value(ToGuest::<G::Character>::Closing { seconds }).expect("encodes");
        self.hub.send(data, None);
        self.hub.set_room(gamehub::RoomChanges {
            public: Some(false),
            ..Default::default()
        });
        seconds
    }

    /// Leave the room and close the connection.
    pub fn leave(&mut self) {
        self.hub.close();
    }
}

// ---------------------------------------------------------------------------
// Listed: a direct game in the lobby
// ---------------------------------------------------------------------------

/// What a listed direct game hears from gamehub.
#[derive(Debug, Clone, PartialEq)]
pub enum ListedEvent {
    /// Listed, under this code (the introducer knows the game by it too).
    Opened { code: String },
    /// gamehub would not list it.
    Failed { reason: String },
    /// The connection to gamehub ended: the game is no longer listed.
    Lost { reason: String },
}

/// A game the game server serves directly, listed in gamehub's lobby so
/// others find it. No game traffic goes through gamehub: players connect to
/// the game server itself (`solvane_server`).
pub struct Listed<T: Transport = gamehub::Socket> {
    hub: Client<T>,
    options: HostOptions,
    direct: Vec<String>,
    players: u8,
    code: Option<String>,
}

impl<T: Transport> Listed<T> {
    /// Lists the game, reachable on the host's network at `direct`.
    pub fn open(mut hub: Client<T>, options: HostOptions, direct: Vec<String>) -> Self {
        let meta = Self::meta_of(&options, &direct, 1);
        let spec = RoomSpec::new(&options.room_name)
            .max_players(options.max_players as u32)
            .meta(meta);
        let spec = if options.public { spec } else { spec.private() };
        hub.create(spec);
        Listed {
            hub,
            options,
            direct,
            players: 1,
            code: None,
        }
    }

    fn meta_of(options: &HostOptions, direct: &[String], players: u8) -> Value {
        serde_json::to_value(RoomMeta {
            game: GAME.into(),
            proto: PROTOCOL,
            build: options.build.clone(),
            world: options.world.clone(),
            open: options.max_players.saturating_sub(players),
            host: options.host.clone(),
            direct: direct.to_vec(),
            players,
        })
        .expect("room meta encodes")
    }

    fn meta(&self) -> Value {
        Self::meta_of(&self.options, &self.direct, self.players)
    }

    /// The code friends find the game by, once listed.
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    pub fn options(&self) -> &HostOptions {
        &self.options
    }

    /// Players in the world now, host included: shown in the lobby.
    pub fn set_players(&mut self, players: u8) {
        if players != self.players {
            self.players = players;
            let meta = self.meta();
            self.hub.set_room(gamehub::RoomChanges {
                meta: Some(meta),
                ..Default::default()
            });
        }
    }

    /// What gamehub said since the last call.
    pub fn poll(&mut self) -> Vec<ListedEvent> {
        let mut out = vec![];
        for e in self.hub.poll() {
            match e {
                Event::Joined { room, .. } if self.code.is_none() => {
                    self.code = Some(room.id.clone());
                    out.push(ListedEvent::Opened { code: room.id });
                }
                Event::Error { code, req: Some(_) } if self.code.is_none() => {
                    out.push(ListedEvent::Failed { reason: code });
                }
                Event::Closed { reason } => out.push(if self.code.is_none() {
                    ListedEvent::Failed { reason }
                } else {
                    ListedEvent::Lost { reason }
                }),
                _ => {}
            }
        }
        out
    }

    /// Takes the game off the list.
    pub fn leave(&mut self) {
        self.hub.close();
    }
}

// ---------------------------------------------------------------------------
// Guest
// ---------------------------------------------------------------------------

/// What a guest's game hears.
#[derive(Debug, Clone, PartialEq)]
pub enum GuestEvent<G: Game> {
    /// The host took us in; this is our seat.
    Joined { seat: Seat },
    /// The host or the relay said no (`no_such_room`, `room_full`, a version mismatch ...).
    Refused { reason: String },
    /// The whole world after `tick`. Replace yours with it.
    Snapshot { tick: u64, snapshot: G::Snapshot },
    /// One tick of the host's event stream. `acked` is the last of our intents the host had
    /// applied: predicted movement past it is replayed on top of the host's positions.
    Tick {
        tick: u64,
        events: Vec<G::Event>,
        acked: Option<u64>,
    },
    /// What our character has become: save it at home.
    Character(G::Character),
    /// The host is quitting in `seconds`: save.
    HostClosing { seconds: f32 },
    /// The host is gone: save and return to your own world where you left it.
    HostGone,
    /// The connection is gone: save and return home.
    Lost { reason: String },
}

#[derive(PartialEq)]
enum GuestState {
    /// Waiting for the relay to put us in the room.
    Joining,
    /// In the room, waiting for the host's welcome.
    Hello,
    /// Welcomed.
    In,
    /// Refused, gone or lost: nothing more comes.
    Done,
}

/// A guest's side of a co-op session.
pub struct Guest<G: Game, T: Transport = gamehub::Socket> {
    hub: Client<T>,
    build: String,
    character: Option<G::Character>,
    host: Option<PlayerId>,
    state: GuestState,
    seat: Option<Seat>,
    /// The last tick we have (from a snapshot or a tick); `None` until the first snapshot, and
    /// again after a gap until the next one (ticks in between are dropped).
    base: Option<u64>,
    next_intent: u64,
    /// The world as the relay replays it on joining, held back until the host welcomes us.
    held: Vec<GuestEvent<G>>,
    // Mutate only via poll. Decode one state at a time, before its following events.
    decoding: Option<Job<SnapshotWire<G::Snapshot>>>,
    incoming: VecDeque<Event>,
    /// Intents not sent yet, and when the last batch went.
    queue: Vec<Value>,
    last_send: Option<Instant>,
}

impl<G: Game, T: Transport> Guest<G, T> {
    /// Join a host's room by its code, bringing our character.
    pub fn join(mut hub: Client<T>, code: &str, build: &str, character: G::Character) -> Self {
        hub.join(code);
        Guest {
            hub,
            build: build.to_string(),
            character: Some(character),
            host: None,
            state: GuestState::Joining,
            seat: None,
            base: None,
            next_intent: 0,
            held: Vec::new(),
            decoding: None,
            incoming: VecDeque::new(),
            queue: Vec::new(),
            last_send: None,
        }
    }

    /// Our seat, once welcomed.
    pub fn seat(&self) -> Option<Seat> {
        self.seat
    }

    /// Whether the session is over (refused, host gone, connection lost).
    pub fn is_over(&self) -> bool {
        self.state == GuestState::Done
    }

    /// The underlying client.
    pub fn client(&self) -> &Client<T> {
        &self.hub
    }

    /// Send an intent to the host. Returns its number, which comes back in
    /// [`GuestEvent::Tick`]'s `acked` once the host has applied it. It goes out at once, or
    /// with the next batch if one went less than 1/[`GUEST_SENDS_PER_SEC`] s ago (`poll` sends it).
    pub fn send_intent(&mut self, intent: &G::Intent) -> Result<u64, CoopError> {
        if self.state != GuestState::In {
            return Err(CoopError("not in a host's world".into()));
        }
        let intent = serde_json::to_value(intent)?;
        self.next_intent += 1;
        self.queue.push(intent);
        self.flush(false);
        Ok(self.next_intent)
    }

    /// Send the queued intents if the rate allows (or `now`).
    fn flush(&mut self, now: bool) {
        if self.queue.is_empty() || self.state != GuestState::In {
            return;
        }
        let gap = Duration::from_secs_f32(1.0 / GUEST_SENDS_PER_SEC);
        if !now && self.last_send.is_some_and(|t| t.elapsed() < gap) {
            return;
        }
        let first = self.next_intent + 1 - self.queue.len() as u64;
        let intents = std::mem::take(&mut self.queue);
        let data = serde_json::to_value(ToHost::<Value, ()>::Intents { first, intents })
            .expect("JSON values encode");
        self.last_send = Some(Instant::now());
        self.hub.send(data, self.host);
    }

    /// Leave the host's world (the host sees [`HostEvent::GuestLeft`]). Queued intents go first.
    pub fn leave(&mut self) {
        self.flush(true);
        self.state = GuestState::Done;
        self.hub.close();
    }

    /// World data goes out once welcomed; before that it is held (and dropped if refused).
    fn world(&mut self, e: GuestEvent<G>, out: &mut Vec<GuestEvent<G>>) {
        if self.state == GuestState::In {
            out.push(e);
        } else {
            if matches!(e, GuestEvent::Snapshot { .. }) {
                self.held.clear();
            }
            self.held.push(e);
        }
    }

    fn start_snapshot(&mut self, data: Value, out: &mut Vec<GuestEvent<G>>) {
        if data.as_str().is_some_and(|s| s.len() > 16384) {
            match Job::start(G::background_thread, move || snapshot::unpack(data)) {
                Ok(job) => self.decoding = Some(job),
                Err(e) => self.receive_snapshot(Err(e), out),
            }
        } else {
            self.receive_snapshot(snapshot::unpack(data), out);
        }
    }

    fn receive_snapshot(
        &mut self,
        result: Result<SnapshotWire<G::Snapshot>, CoopError>,
        out: &mut Vec<GuestEvent<G>>,
    ) {
        match result {
            Ok(SnapshotWire { tick, snapshot }) => {
                self.base = Some(tick);
                self.world(GuestEvent::Snapshot { tick, snapshot }, out);
            }
            Err(e) => self.end(GuestEvent::Lost { reason: e.0 }, out),
        }
    }

    /// The host runs our build, so what it sends reads. Something that does
    /// not is a fault to be told: passed over, the guest would ask for
    /// snapshot after snapshot and nobody would know why.
    fn unreadable(&mut self, what: &str, e: &serde_json::Error, out: &mut Vec<GuestEvent<G>>) {
        let reason = format!("the host sent a {what} that does not read: {e}");
        self.end(GuestEvent::Lost { reason }, out);
    }

    fn end(&mut self, e: GuestEvent<G>, out: &mut Vec<GuestEvent<G>>) {
        self.held.clear();
        if self.state != GuestState::Done {
            self.state = GuestState::Done;
            out.push(e);
            self.hub.close();
        }
    }

    /// Everything that happened since the last call. Call it once a frame.
    pub fn poll(&mut self) -> Vec<GuestEvent<G>> {
        let mut out = Vec::new();
        self.flush(false);
        self.incoming.extend(self.hub.poll());
        while self.state != GuestState::Done {
            if let Some(job) = &self.decoding {
                let Some(result) = job.poll() else { break };
                self.decoding = None;
                self.receive_snapshot(result, &mut out);
                continue;
            }
            let Some(e) = self.incoming.pop_front() else {
                break;
            };
            match e {
                Event::Joined { room, host, .. } => {
                    let meta: Option<RoomMeta> = serde_json::from_value(room.meta).ok();
                    match meta {
                        Some(m) if m.game == GAME && m.proto != PROTOCOL => {
                            self.end(
                                GuestEvent::Refused {
                                    reason: format!(
                                        "version: host {}, you {}",
                                        m.build, self.build
                                    ),
                                },
                                &mut out,
                            );
                            continue;
                        }
                        Some(m) if m.game == GAME => {}
                        _ => {
                            self.end(
                                GuestEvent::Refused {
                                    reason: "not a Solvane world".into(),
                                },
                                &mut out,
                            );
                            continue;
                        }
                    }
                    self.host = Some(host);
                    self.state = GuestState::Hello;
                    let character = self.character.take().expect("hello is sent once");
                    let hello = ToHost::<(), G::Character>::Hello {
                        proto: PROTOCOL,
                        build: self.build.clone(),
                        character,
                    };
                    match serde_json::to_value(hello) {
                        Ok(data) => self.hub.send(data, Some(host)),
                        Err(e) => self.end(
                            GuestEvent::Refused {
                                reason: format!("could not encode the character: {e}"),
                            },
                            &mut out,
                        ),
                    }
                }
                Event::Error { code, req: Some(_) } if self.state == GuestState::Joining => {
                    self.end(GuestEvent::Refused { reason: code }, &mut out);
                }
                Event::State { data, .. } => self.start_snapshot(data, &mut out),
                Event::Delta { data, .. } => {
                    let Some(base) = self.base else { continue };
                    let t = match serde_json::from_value::<TickWire<G::Event>>(data) {
                        Ok(t) => t,
                        Err(e) => {
                            self.unreadable("tick", &e, &mut out);
                            continue;
                        }
                    };
                    if t.tick <= base {
                        continue;
                    }
                    if t.tick > base + 1 {
                        // A tick is missing: everything after it would be wrong. Wait for a snapshot.
                        self.base = None;
                        self.held.clear();
                        if let Some(host) = self.host {
                            self.hub.send(
                                serde_json::to_value(ToHost::<(), ()>::Resync).expect("encodes"),
                                Some(host),
                            );
                        }
                        continue;
                    }
                    self.base = Some(t.tick);
                    let acked = self.seat.and_then(|s| t.acks.get(&s.0).copied());
                    self.world(
                        GuestEvent::Tick {
                            tick: t.tick,
                            events: t.events,
                            acked,
                        },
                        &mut out,
                    );
                }
                // The history after joining was cut: wait for the snapshot the host was asked for.
                Event::Incomplete => {
                    self.base = None;
                    self.held.clear();
                }
                Event::Msg { from, data } if Some(from) == self.host => {
                    let msg = match serde_json::from_value::<ToGuest<G::Character>>(data) {
                        Ok(msg) => msg,
                        Err(e) => {
                            self.unreadable("message", &e, &mut out);
                            continue;
                        }
                    };
                    match msg {
                        ToGuest::Welcome { seat } => {
                            self.seat = Some(seat);
                            self.state = GuestState::In;
                            out.push(GuestEvent::Joined { seat });
                            out.append(&mut self.held);
                        }
                        ToGuest::Refused { reason } => {
                            self.end(GuestEvent::Refused { reason }, &mut out)
                        }
                        ToGuest::Character { character } => {
                            out.push(GuestEvent::Character(character))
                        }
                        ToGuest::Closing { seconds } => {
                            out.push(GuestEvent::HostClosing { seconds })
                        }
                    }
                }
                // The host left: the relay would hand the room to someone else, but the world's
                // save lives with the host, so the session ends (session.json host_leaves).
                Event::PlayerLeft(id) if Some(id) == self.host => {
                    self.end(GuestEvent::HostGone, &mut out)
                }
                Event::Host(id) if Some(id) != self.host && self.host.is_some() => {
                    self.end(GuestEvent::HostGone, &mut out)
                }
                Event::Closed { reason } => {
                    let e = if self.state == GuestState::Joining {
                        GuestEvent::Refused { reason }
                    } else {
                        GuestEvent::Lost { reason }
                    };
                    self.end(e, &mut out);
                }
                _ => {}
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_size_is_that_of_the_text() {
        let v = serde_json::json!({"a": [1, 2.5, "ü\n"], "b": null});
        assert_eq!(super::json_size(&v), v.to_string().len() as u64);
    }
}
