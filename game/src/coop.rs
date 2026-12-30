//! Co-op in the game (alpha M6): a host opens its world to up to three
//! friends over gamehub; a guest joins one with its own character.
//!
//! - [`HostSide`] runs on the host next to its [`Host`]: guests arrive (their
//!   saved character joins beside the host as player `seat`) and leave,
//!   their intents are applied like the host's own, and every rules tick goes
//!   out to them ([`Publisher`], `host_net.rs`), with a whole snapshot when a
//!   guest arrives or the relay asks for one.
//! - [`GuestSide`] runs on a guest: the host's world comes in as a snapshot
//!   and ticks and is put on the guest's copy of the [`Host`] (it never ticks
//!   itself); the guest's intents go to the host, and the ones that only
//!   steer its own character are applied at home too, because a guest moves
//!   itself and reports where it went ([`Intent::Moved`]).
//!
//! Engine-free: the game wires it into its frame (`main.rs`); tests run a
//! host and guests in one process over gamehub's in-memory relay.

use crate::host::{Host, NetTick, Publisher, WorldSnap};
use crate::intent::{Intent, PlayerId};
use serde::Deserialize;
use solvane_base::flat;
use solvane_coop::gamehub::{self, Client, Config, MemoryRelay, Transport};
use solvane_coop::{GuestEvent, HostEvent, HostOptions, Seat};
use solvane_rules::save::CharacterSave;
use std::collections::BTreeMap;
use std::path::Path;

#[path = "coop_tactics.rs"]
mod tactics;

/// A gamehub connection: the real server, or the in-memory relay (tests and
/// verify runs with a guest in the same process).
pub type Hub = Client<Box<dyn Transport>>;

/// The game's types on the wire.
#[derive(Debug, Clone, PartialEq)]
pub struct Net;

impl solvane_coop::Game for Net {
    type Intent = Intent;
    type Event = NetTick;
    type Snapshot = WorldSnap;

    fn large_snapshot(world: &WorldSnap) -> bool {
        world.units.len() > 64
    }

    fn background_thread() {
        engine::parallel::background_thread();
    }
    type Character = CharacterSave;
}

/// Where the co-op server is: `game/coop.json`. `SOLVANE_HUB_URL` and
/// `SOLVANE_HUB_KEY` point a test run at a local server instead.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct HubConfig {
    pub url: String,
    pub app: String,
    /// The app key the server gave Solvane (`npm run apps -- mint-key solvane`).
    #[serde(default)]
    pub key: String,
    /// gamehub's introducer (`host:port`, UDP), which tells a host and a
    /// player each other's address so they connect directly. Empty: none
    /// (players then reach a host only on its own network or a forwarded port).
    #[serde(default)]
    pub introducer: String,
    /// The UDP port a hosting game listens on (players connect to it).
    #[serde(default = "default_game_port")]
    pub game_port: u16,
}

fn default_game_port() -> u16 {
    solvane_server::transport::udp::GAME_PORT
}

impl HubConfig {
    pub fn load(game_dir: &Path) -> Result<Self, String> {
        let path = game_dir.join("coop.json");
        let mut c: HubConfig = solvane_base::files::read_json(&path)?;
        if let Some(url) = engine::env::text("SOLVANE_HUB_URL") {
            c.url = url;
        }
        if let Some(key) = engine::env::text("SOLVANE_HUB_KEY") {
            c.key = key;
        }
        if let Some(via) = engine::env::text("SOLVANE_INTRODUCER") {
            c.introducer = via;
        }
        if c.key.trim().is_empty() {
            return Err(format!(
                "no key for the co-op server in {} (the server must know the `{}` app)",
                path.display(),
                c.app
            ));
        }
        Ok(c)
    }

    /// The introducer's address, looked up (None when none is set).
    pub fn introducer_addr(&self) -> Result<Option<std::net::SocketAddr>, String> {
        use std::net::ToSocketAddrs;
        let via = self.introducer.trim();
        if via.is_empty() {
            return Ok(None);
        }
        let found = via
            .to_socket_addrs()
            .map_err(|e| format!("the introducer {via}: {e}"))?
            .find(|a| a.is_ipv4());
        found
            .map(Some)
            .ok_or_else(|| format!("the introducer {via} has no IPv4 address"))
    }

    /// Connects as `name` (the character's name, which friends see).
    pub fn connect(&self, name: &str) -> Hub {
        Client::connect(
            &Config::new(&self.app)
                .url(&self.url)
                .key(&self.key)
                .name(name),
        )
        .boxed()
    }
}

/// A connection to an in-memory relay, for tests and demos.
pub fn memory_hub(relay: &MemoryRelay, name: &str) -> Hub {
    relay.connect(Some(name)).boxed()
}

/// What the game should show or do about the session.
#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    /// The world is open: friends join with this code.
    Opened { code: String },
    /// Opening, joining or the connection failed.
    Failed { reason: String },
    /// A friend came in as `who`.
    Joined { who: PlayerId, name: String },
    /// A friend went home.
    Left { who: PlayerId, name: String },
    /// (Guest) in the host's world as `who`; the world is there to show.
    Welcome { who: PlayerId },
    /// (Guest) the host is quitting in this many seconds.
    HostClosing { seconds: f32 },
    /// (Guest) the host is gone, or the connection: save and go home.
    Over { reason: String },
}

/// Intents that only steer a guest's own character: a guest applies them at
/// home as well as sending them (it moves itself).
pub fn steers(intent: &Intent) -> bool {
    matches!(
        intent,
        Intent::Move { .. }
            | Intent::Face { .. }
            | Intent::Shelter(_)
            | Intent::Walk(_)
            | Intent::Lantern(_)
            | Intent::AutoRun(_)
            | Intent::Jump
            | Intent::Rise(_)
            | Intent::SwimAim(_)
    )
}

// ---------------------------------------------------------------------------
// Host
// ---------------------------------------------------------------------------

/// The host's side of a co-op session.
pub struct HostSide {
    hub: solvane_coop::Host<Net, Box<dyn Transport>>,
    publisher: Publisher,
    snapshot_due: bool,
    /// The characters guests brought, by player (their saves come from these).
    pub brought: BTreeMap<PlayerId, CharacterSave>,
    code: Option<String>,
    closing: bool,
}

impl HostSide {
    /// Opens `host`'s world to friends.
    pub fn open(hub: Hub, options: HostOptions, host: &mut Host) -> Self {
        host.enable_net_events();
        HostSide {
            hub: solvane_coop::Host::open(hub, options),
            publisher: Publisher::new(),
            snapshot_due: false,
            brought: BTreeMap::new(),
            code: None,
            closing: false,
        }
    }

    /// The code friends join with, once open.
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// The name the world is listed under, and the most players it takes.
    pub fn listed(&self) -> (&str, u8) {
        let o = self.hub.options();
        (&o.room_name, o.max_players)
    }

    /// The friends in the world now.
    pub fn guests(&self) -> Vec<(Seat, String)> {
        self.hub.guests()
    }

    /// Bytes sent so far (the bandwidth budget is `session.json` net).
    pub fn bytes_out(&self) -> u64 {
        self.hub.bytes_out()
    }

    /// Where the bytes went: each part of the ticks, and snapshots.
    pub fn bytes_by_part(&self) -> &BTreeMap<&'static str, u64> {
        &self.publisher.parts
    }

    /// Once a frame, before the rules ticks: who came and went, and the
    /// guests' intents, applied. `beside(who)` says where a new guest stands.
    pub fn poll(
        &mut self,
        host: &mut Host,
        mut beside: impl FnMut(&Host, PlayerId) -> ([f32; 3], f32),
    ) -> Vec<Notice> {
        let mut out = vec![];
        let events = self.hub.poll();
        self.publisher.parts.insert("snap", self.hub.snapshot_bytes());
        for e in events {
            match e {
                HostEvent::Opened { code } => {
                    self.code = Some(code.clone());
                    out.push(Notice::Opened { code });
                }
                HostEvent::OpenFailed { reason } => out.push(Notice::Failed {
                    reason: format!("could not open the world to friends: {reason}"),
                }),
                HostEvent::GuestJoined {
                    seat,
                    name,
                    character,
                } => {
                    let who = PlayerId(seat.0);
                    let (feet, yaw) = beside(host, who);
                    match host.join_saved_as(who, &character, feet, yaw) {
                        Ok(_) => {
                            self.brought.insert(who, character);
                            out.push(Notice::Joined { who, name });
                        }
                        Err(e) => {
                            // Seated but in no world, the friend would wait for good.
                            self.hub.refuse(seat, format!("{name} could not join: {e}"));
                            out.push(Notice::Failed {
                                reason: format!("{name} could not join: {e}"),
                            });
                        }
                    }
                }
                HostEvent::GuestLeft { seat } => {
                    let who = PlayerId(seat.0);
                    let name = host.player(who).map(|p| p.name.clone());
                    if host.leave(who) {
                        out.push(Notice::Left {
                            who,
                            name: name.unwrap_or_default(),
                        });
                    }
                    self.brought.remove(&who);
                }
                HostEvent::Intent { seat, intent } => {
                    // Only a seated guest's own player; never the host's.
                    if seat != Seat::HOST {
                        host.apply_intent(PlayerId(seat.0), intent);
                    }
                }
                HostEvent::NeedSnapshot => self.snapshot_due = true,
                HostEvent::Lost { reason } => {
                    for who in self.brought.keys().copied().collect::<Vec<_>>() {
                        host.leave(who);
                    }
                    self.brought.clear();
                    out.push(Notice::Failed {
                        reason: format!("the co-op connection is gone: {reason}"),
                    });
                }
            }
        }
        out
    }

    /// After every rules tick: the tick to the guests, and a snapshot when one is due.
    pub fn publish(&mut self, host: &mut Host, clock_s: f64) -> Result<(), String> {
        if self.code.is_none() {
            // Not open yet: nobody to send to (the first snapshot follows the opening).
            let _ = host.take_net_events();
            return Ok(());
        }
        let events = host.take_net_events();
        // The opening snapshot already contains this tick. A delta before it
        // would send every birth twice and no guest could apply it. Later
        // snapshots still need the tick for guests already in the world.
        if self.publisher.has_baseline() {
            let tick = self.publisher.tick(host, &events, clock_s);
            self.hub
                .publish(host.tick_count(), std::slice::from_ref(&tick))
                .map_err(|e| e.0)?;
        }
        if self.snapshot_due && !self.hub.snapshot_pending() {
            let snap = self.publisher.snapshot(host, clock_s);
            self.hub
                .snapshot(host.tick_count(), snap)
                .map_err(|e| e.0)?;
            self.snapshot_due = false;
        }
        Ok(())
    }

    /// Start quitting: guests are told and save; returns the seconds they get.
    pub fn close(&mut self) -> f32 {
        self.closing = true;
        self.hub.close()
    }

    pub fn closing(&self) -> bool {
        self.closing
    }

    /// Leave for good.
    pub fn leave(&mut self) {
        self.hub.leave();
    }
}

// ---------------------------------------------------------------------------
// Guest
// ---------------------------------------------------------------------------

/// Guests say where they are this often at most (the rules rate).
pub(crate) const MOVED_HZ: f32 = 20.0;

/// A guest's side of a co-op session.
pub struct GuestSide {
    hub: solvane_coop::Guest<Net, Box<dyn Transport>>,
    me: Option<PlayerId>,
    /// The world clock the host last sent.
    pub clock_s: Option<f64>,
    sent: Option<Intent>,
    sent_at: f32,
    over: bool,
    /// Snapshots that came before the host had seated us (the room's last
    /// one, handed out on joining). The next one has us; a few more without
    /// us mean the host lost us.
    early: u32,
}

impl GuestSide {
    /// Joins the world with code `code`, bringing `character`.
    pub fn join(hub: Hub, code: &str, build: &str, character: CharacterSave) -> Self {
        GuestSide {
            hub: solvane_coop::Guest::join(hub, code.trim(), build, character),
            me: None,
            clock_s: None,
            sent: None,
            sent_at: -1.0,
            over: false,
            early: 0,
        }
    }

    /// Our player in the host's world, once welcomed.
    pub fn me(&self) -> Option<PlayerId> {
        self.me
    }

    /// Whether the session has ended.
    pub fn is_over(&self) -> bool {
        self.over
    }

    /// Once a frame: the host's world onto `host`, our copy of it (until the
    /// first snapshot, an empty stand-in that is not a copy yet). A snapshot
    /// rebuilds it with `make`; our own character keeps moving as it did.
    pub fn poll(
        &mut self,
        host: &mut Host,
        make: impl Fn(&WorldSnap, PlayerId) -> Result<Host, String>,
    ) -> Vec<Notice> {
        let mut out = vec![];
        for e in self.hub.poll() {
            match e {
                GuestEvent::Joined { seat } => self.me = Some(PlayerId(seat.0)),
                GuestEvent::Refused { reason } => {
                    self.over = true;
                    out.push(Notice::Over {
                        reason: format!("the host's world said no: {reason}"),
                    });
                }
                GuestEvent::Snapshot { snapshot, .. } => {
                    let Some(me) = self.me else { continue };
                    if !host.is_mirror() && !snapshot.has_player(me) {
                        self.early += 1;
                        if self.early > 3 {
                            self.over = true;
                            out.push(Notice::Over {
                                reason: "the host's world has no place for us".into(),
                            });
                        }
                        continue;
                    }
                    self.clock_s = Some(snapshot.clock_s);
                    match make(&snapshot, me) {
                        Ok(mut new) => {
                            let first = !host.is_mirror();
                            if !first {
                                new.keep_local(host, me);
                            }
                            *host = new;
                            if first {
                                out.push(Notice::Welcome { who: me });
                            }
                        }
                        Err(e) => {
                            self.over = true;
                            out.push(Notice::Over {
                                reason: format!("could not read the host's world: {e}"),
                            });
                        }
                    }
                }
                GuestEvent::Tick { events, .. } => {
                    let Some(me) = self.me.filter(|_| host.is_mirror()) else {
                        continue;
                    };
                    let h = &mut *host;
                    for t in &events {
                        if let Some(c) = t.clock_s {
                            self.clock_s = Some(c);
                        }
                        for e in &t.events {
                            match &e.event {
                                crate::host::Event::Joined { who, name } if *who != me => {
                                    out.push(Notice::Joined {
                                        who: *who,
                                        name: name.clone(),
                                    })
                                }
                                crate::host::Event::PlayerLeft { who, name } => {
                                    out.push(Notice::Left {
                                        who: *who,
                                        name: name.clone(),
                                    })
                                }
                                _ => {}
                            }
                        }
                        if let Err(e) = h.apply_tick(t, me) {
                            self.over = true;
                            out.push(Notice::Over {
                                reason: format!("the host's world went out of step: {e}"),
                            });
                        }
                    }
                }
                // What our character became is saved from our copy (it has
                // our things and level as the host has them).
                GuestEvent::Character(_) => {}
                GuestEvent::HostClosing { seconds } => out.push(Notice::HostClosing { seconds }),
                GuestEvent::HostGone => {
                    self.over = true;
                    out.push(Notice::Over {
                        reason: "the host left the world".into(),
                    });
                }
                GuestEvent::Lost { reason } => {
                    self.over = true;
                    out.push(Notice::Over {
                        reason: format!("the connection to the host is gone: {reason}"),
                    });
                }
            }
        }
        out
    }

    /// What our player wants: the steering part at home too (we move
    /// ourselves), everything to the host.
    pub fn act(&mut self, host: &mut Host, intent: Intent) {
        let Some(me) = self.me else { return };
        if steers(&intent) {
            host.apply_intent(me, intent.clone());
        }
        if let Err(e) = self.hub.send_intent(&intent) {
            crate::glog!("solvane: intent not sent: {e}");
        }
    }

    /// Where our character went (after Engine moved it): to the host at the
    /// rules rate, when it changed. `now`: seconds.
    pub fn report(&mut self, host: &Host, now: f32) {
        let Some(me) = self.me else { return };
        if now - self.sent_at < 1.0 / MOVED_HZ {
            return;
        }
        let Some(moved) = moved_of(host, me) else { return };
        if self.sent.as_ref() == Some(&moved) {
            return;
        }
        self.sent_at = now;
        self.sent = Some(moved.clone());
        if let Err(e) = self.hub.send_intent(&moved) {
            crate::glog!("solvane: position not sent: {e}");
        }
    }

    /// Leave the host's world.
    pub fn leave(&mut self) {
        self.over = true;
        self.hub.leave();
    }
}

/// Where a guest's own character is, as it tells the host: rounded to the
/// centimetre and degree, the speed as a velocity along the facing (others
/// only animate with it).
pub(crate) fn moved_of(host: &Host, me: PlayerId) -> Option<Intent> {
    let p = host.player(me)?;
    let q = |v: f32| (v * 100.0).round() / 100.0;
    let (y, s) = (p.yaw_deg.round().to_radians(), q(p.speed_mps));
    Some(Intent::Moved {
        feet: p.feet.map(q),
        velocity: [q(y.sin() * s), 0.0, q(y.cos() * s)],
        grounded: p.grounded,
        yaw_deg: p.yaw_deg.round(),
        swimming: p.swim.swimming,
        under: p.swim.under,
        climb: p.climb,
    })
}

/// Host options from the rules (`session.json`) for this game build.
pub fn host_options(
    rules: &solvane_rules::Rules,
    build: &str,
    world: &str,
    name: &str,
) -> HostOptions {
    let mut o = HostOptions::from_rules(&rules.session, build, world);
    o.room_name = format!("{name}'s {world}");
    o.host = name.to_string();
    o
}

pub use gamehub::MemoryRelay as Relay;

// ---------------------------------------------------------------------------
// Peers in the same process (verify runs and demos)
// ---------------------------------------------------------------------------

/// A friend who plays without a screen, in the same process, over the
/// in-memory relay (`SOLVANE_DEMO=coop`): joins the host's world, walks to
/// the host's side and fights whatever the host fights. It runs the real
/// guest path: its own copy of the world, intents to the host, its own moves.
pub struct BotGuest {
    pub name: String,
    pub side: GuestSide,
    pub copy: Host,
    t: f32,
    fighting: Option<solvane_rules::UnitId>,
    plan: tactics::Plan,
    /// Keep a stationary cast still until its echo or the next choice.
    awaiting_cast: bool,
    next_choice: f32,
    next_loot: f32,
    bags_full: bool,
    /// Mutate only via Travel::hear on this guest's incoming party events.
    transfer: crate::dungeon::hoist::party::Transfer,
    travel: crate::party_chat::Travel,
    /// Getting off a ladder at its top, or onto one there.
    stepping: Option<crate::dungeon::ladder::step::Stepping>,
    /// Kills the bot saw on its own copy, and hits it saw itself land.
    pub kills_seen: u32,
    pub hits_seen: u32,
    /// Below the land (a cave): the land's solids are no map for it.
    underground: bool,
    /// Where it was held by the land's solids (a trunk, a pillar, a wall)
    /// and wants a map of them made round it ([`Self::wants_land_map`]).
    held_at: Option<[f32; 3]>,
}

impl BotGuest {
    pub fn join(
        hub: Hub,
        code: &str,
        build: &str,
        character: CharacterSave,
        stand_in: Host,
    ) -> Self {
        BotGuest {
            name: character.name.clone(),
            side: GuestSide::join(hub, code, build, character),
            copy: stand_in,
            t: 0.0,
            fighting: None,
            plan: tactics::Plan::Follow,
            awaiting_cast: false,
            next_choice: 0.0,
            next_loot: 0.0,
            bags_full: false,
            transfer: Default::default(),
            travel: Default::default(),
            stepping: None,
            kills_seen: 0,
            hits_seen: 0,
            underground: false,
            held_at: None,
        }
    }

    /// Tell the bot whether it walks below the land (in a cave) this frame.
    pub fn set_underground(&mut self, underground: bool) {
        self.underground = underground;
        if underground {
            self.held_at = None;
        }
    }

    /// Pressed against the land's solids out on the land, with no fresh map
    /// of them round it: where to make one (`land::land_walk_map`), so it
    /// routes round a pillar or a wall the way mobs do instead of pressing
    /// against it. Hand the map back with [`Self::add_land_map`].
    pub fn wants_land_map(&self) -> Option<[f32; 3]> {
        self.held_at
    }

    /// A map of the land's solids round where it was held.
    pub fn add_land_map(&mut self, map: std::sync::Arc<crate::nav::WalkMap>) {
        self.held_at = None;
        self.copy.add_land_map(map);
    }

    /// The standing order the player last gave it (HUD companion panel).
    pub fn order(&self) -> crate::party_chat::Order {
        self.travel.order()
    }

    /// The bot's copy of the host's world.
    pub fn world(&self) -> &Host {
        &self.copy
    }

    fn ride_with_leader(&mut self, me: PlayerId, dt: f32) -> bool {
        let (Some(leader), Some(p)) = (self.copy.player(PlayerId(0)), self.copy.player(me)) else {
            return false;
        };
        let f = self.copy.fight();
        let escort = self.transfer.follow(&self.copy, me, self.travel.following());
        let ordinary_lift = f.unit(p.unit).alive()
            && f.unit(leader.unit).alive()
            && (f.passages().ceiling(leader.feet).is_some()
                || (f.passages().covers(leader.feet)
                    && !self.copy.hoist_runs.iter().any(|r| r.inside(leader.feet))))
            && f.distance(leader.unit, p.unit) < 18.
            && (leader.feet[1] - p.feet[1]).abs() < 5.;
        let ladder = crate::dungeon::ladder::escort(&self.copy, me, self.travel.following(), &mut self.stepping, dt);
        if escort.is_some() || ordinary_lift || ladder.is_some() {
            let at = escort.unwrap_or(leader.feet);
            let grounded = escort.is_some() || leader.grounded;
            self.plan = tactics::Plan::Follow;
            self.awaiting_cast = false;
            self.copy.report_motion(
                me,
                ladder.unwrap_or(crate::host::Motion {
                    feet: at,
                    grounded,
                    ..Default::default()
                }),
            );
            self.side.report(&self.copy, self.t);
            return true;
        }
        false
    }

    /// One frame of `dt` seconds. `ground(x, z)`: the land's height.
    pub fn step(
        &mut self,
        dt: f32,
        ground: impl Fn(f32, f32) -> f32,
        make: impl Fn(&WorldSnap, PlayerId) -> Result<Host, String>,
    ) -> Vec<Notice> {
        self.walk(
            dt,
            |mut feet, velocity, dt| {
                feet[0] += velocity[0] * dt;
                feet[2] += velocity[2] * dt;
                feet[1] = ground(feet[0], feet[2]);
                (feet, false)
            },
            make,
        )
    }

    /// What happened on its copy since the last frame: full bags, the
    /// leader's orders in party chat, kills and hits it saw.
    fn read_events(&mut self, me: PlayerId) {
        let my_unit = self.copy.player(me).map(|p| p.unit);
        for e in self.copy.take_events() {
            match e.event {
                crate::host::Event::ItemRefused {
                    who,
                    why: solvane_rules::inventory::Refusal::NoRoom,
                } if who == me => self.bags_full = true,
                crate::host::Event::PartyChat {
                    who: PlayerId(0),
                    text,
                    ..
                } => {
                    if let Some(p) = self.copy.player(me) {
                        if let Some(reply) = self.travel.hear(&p.name, &text) {
                            self.next_choice = self.t;
                            self.side
                                .act(&mut self.copy, Intent::PartyChat(reply.into()));
                        }
                    }
                }
                crate::host::Event::Fight(solvane_rules::fight::FightEvent::Died {
                    unit, ..
                }) if Some(unit) == self.fighting => self.kills_seen += 1,
                crate::host::Event::Fight(solvane_rules::fight::FightEvent::Hit {
                    user, ..
                }) if Some(user) == my_unit => self.hits_seen += 1,
                _ => {}
            }
        }
    }

    /// Travel with the local world's collision and floor query. Only the
    /// guest's own snapshot informs its choices, never the host's UI.
    /// `advance(feet, velocity, dt)`: where the step ends, and whether the
    /// land's solids held it (as `land::walk_body` says).
    pub fn walk(
        &mut self,
        dt: f32,
        advance: impl Fn([f32; 3], [f32; 3], f32) -> ([f32; 3], bool),
        make: impl Fn(&WorldSnap, PlayerId) -> Result<Host, String>,
    ) -> Vec<Notice> {
        self.t += dt;
        let out = self.side.poll(&mut self.copy, make);
        if self.side.is_over() {
            return out;
        }
        let Some(me) = self.side.me().filter(|_| self.copy.is_mirror()) else {
            return out;
        };
        self.read_events(me);
        if self.ride_with_leader(me, dt) {
            return out;
        }
        let (Some(leader), Some(p)) = (self.copy.player(PlayerId(0)), self.copy.player(me)) else {
            return out;
        };
        let f = self.copy.fight();
        let own = f.unit(p.unit);
        if !own.alive() {
            return out;
        }
        let old = self.plan;
        // Don't wait for the next tactical decision to stop a swing on a
        // sleeping add or a mob that has turned away from the party.
        let stop = old.unsafe_attack(&self.copy);
        let decide = !own.casting() && self.t >= self.next_choice;
        if decide {
            self.next_choice = self.t + 0.25;
            self.awaiting_cast = false;
            self.plan = tactics::choose(&self.copy, p.unit, leader.unit, &self.travel);
        } else if stop {
            self.plan = tactics::Plan::Follow;
        }
        let (goal, near) =
            self.plan
                .waypoint(&mut self.copy, me, &self.travel, self.underground);
        let p = self.copy.player(me).expect("checked above");
        let f = self.copy.fight();
        let own = f.unit(p.unit);
        let (dx, dz) = (goal[0] - p.feet[0], goal[2] - p.feet[2]);
        let d = dx.hypot(dz);
        let mut intents = vec![];
        // Face the real recipient while stopped, including when healing.
        let aim = if d > near {
            Some(goal)
        } else {
            self.plan
                .selection()
                .filter(|&t| t != p.unit)
                .map(|t| f.unit(t).pos())
        };
        if let Some(at) = aim {
            let yaw = flat::yaw_to(p.feet, at);
            if crate::bot::angle_diff(yaw, p.yaw_deg).abs() > 2.0 {
                intents.push(Intent::Face { yaw_deg: yaw });
            }
        }
        let moving = d > near && !own.casting() && !self.awaiting_cast;
        let forward = if moving { 1.0 } else { 0.0 };
        if forward != p.forward {
            intents.push(Intent::Move {
                forward,
                right: 0.0,
            });
        }
        if stop
            && own.cast_bar(f.time()).is_some_and(|(a, at, _, _)| {
                a.target == solvane_rules::data::TargetKind::Enemy && Some(at) == old.foe()
            })
        {
            intents.push(Intent::StopCast);
        }
        self.awaiting_cast |=
            self.plan
                .intents(old, &self.copy, p.unit, decide, moving, &mut intents);
        if let Some(t) = self.plan.foe() {
            self.fighting = Some(t);
        }
        // Pick up our own nearby pile without leaving formation or moving
        // from a requested wait spot. The host checks ownership and range.
        if self.plan == tactics::Plan::Follow
            && !own.engaged()
            && !own.casting()
            && self.t >= self.next_loot
        {
            self.next_loot = self.t + 0.5;
            if let Some(corpse) = self.copy.lootable_near(me) {
                if self.bags_full {
                    self.bags_full = p.inventory.cells().iter().all(|(_, s)| s.is_some());
                }
                if !self.bags_full {
                    intents.push(Intent::Loot {
                        corpse: corpse as u32,
                        index: None,
                    });
                }
            }
        }
        for i in intents {
            self.side.act(&mut self.copy, i);
        }
        // It moves itself, on the land.
        if let Some(o) = self.copy.move_order(me) {
            let p = self.copy.player(me).expect("checked above");
            let (feet, held) = advance(o.teleport.unwrap_or(p.feet), o.velocity, dt);
            if held && !self.underground && self.copy.wants_land_map_at(feet) {
                self.held_at = Some(feet);
            }
            self.copy.report_motion(
                me,
                crate::host::Motion {
                    feet,
                    grounded: true,
                    velocity: o.velocity,
                    ..Default::default()
                },
            );
        }
        self.side.report(&self.copy, self.t);
        out
    }
}

/// A host without a screen, in the same process (`SOLVANE_DEMO=coop-guest`):
/// its world runs here (the rules ticks, mobs walking on the land) while the
/// game on screen is its guest.
pub struct HeadlessHost {
    pub host: Host,
    pub side: HostSide,
}

impl HeadlessHost {
    /// One frame: `steps` rules ticks, mobs moved `dt` seconds on the land.
    pub fn step(
        &mut self,
        steps: u32,
        dt: f32,
        clock_s: f64,
        ground: impl Fn(f32, f32) -> f32,
    ) -> Vec<Notice> {
        let out = self.side.poll(&mut self.host, |h, _| {
            let p = h.player(PlayerId(0)).expect("the host plays");
            let [sin, cos] = flat::toward(p.yaw_deg);
            let x = p.feet[0] - cos * 2.5;
            let z = p.feet[2] + sin * 2.5;
            let at = h.guest_landing(PlayerId(0), [x, z]).unwrap_or_else(|| [x, ground(x, z), z]);
            (at, p.yaw_deg)
        });
        for _ in 0..steps {
            self.host.tick();
            if let Err(e) = self.side.publish(&mut self.host, clock_s) {
                crate::glog!("solvane: headless host: {e}");
            }
        }
        let units: Vec<_> = self.host.mobs().map(|m| m.unit).collect();
        for u in units {
            let Some(o) = self.host.mob_order(u, dt) else {
                continue;
            };
            let Some(m) = self.host.mob(u) else { continue };
            let mut f = o.teleport.unwrap_or(m.feet);
            f[0] += o.velocity[0] * dt;
            f[2] += o.velocity[2] * dt;
            f[1] = ground(f[0], f[2]);
            self.host.report_mob(u, f, false);
        }
        // Its own player stands where it is.
        let _ = self.host.move_order(PlayerId(0));
        let _ = self.host.take_events();
        out
    }
}
