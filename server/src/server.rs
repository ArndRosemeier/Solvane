//! The server: one world, ticked at a fixed rate, and for each player only
//! what is within their circle: units coming into and out of view, their
//! state when it changes, the events near them, their private data, and
//! positions at 5 Hz near / 2 Hz far when the client's guess has drifted.
//!
//! It owns no thread and no clock: the caller ticks it (the game's server
//! thread, or a test). It knows nothing of the game beyond [`Simulation`].

use crate::game::{ClientId, Game, Live, Reach, Simulation, UnitId};
use crate::interest::{Band, Grid, Rates};
use crate::motion::{Drift, Motion};
use crate::protocol::{self, anchor, Down, Positions, Up, PROTO, VOICE_MAX};
use crate::transport::{Incoming, Transport};
use solvane_base::flat;
use std::collections::BTreeMap;

/// How a server runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Ticks a second (the rules' `sim_hz`, 20 today).
    pub hz: f32,
    /// The game's build (Solvane's VERSION): players of another build are refused.
    pub build: String,
    /// The most players at once.
    pub max_players: usize,
    pub rates: Rates,
    pub drift: Drift,
}

impl Settings {
    pub fn new(build: &str) -> Self {
        Settings {
            hz: 20.0,
            build: build.to_string(),
            max_players: 4,
            rates: Rates::default(),
            drift: Drift::default(),
        }
    }
}

/// What the server remembers of one unit in one player's view: what the
/// player has, so only differences are sent.
struct Seen<St> {
    /// The unit's life when it entered this view.
    life: u32,
    /// What the client surely has (an Enter, or an update it confirmed),
    /// and when it was sent.
    sure: (Motion, f64),
    /// The newest update the client has not confirmed: its datagram, what was
    /// sent and when.
    open: Option<(u64, Motion, f64)>,
    state: St,
}

impl<St> Seen<St> {
    /// What the client is taken to show, and when it was sent: the open
    /// update while it may still arrive, else the sure one.
    fn guess(&self, time: f64, lost_after_s: f32) -> (Motion, f64) {
        match self.open {
            Some((_, m, at)) if time - at < f64::from(lost_after_s) => (m, at),
            _ => self.sure,
        }
    }
}

/// Whether an ack (`tick`, `mask`) covers a datagram sent at `sent`.
pub(crate) fn acked(tick: u64, mask: u64, sent: u64) -> bool {
    sent == tick || (sent < tick && tick - sent <= 64 && mask & (1 << (tick - sent - 1)) != 0)
}

/// Pieces of voices kept for a game that does not take them (a second or
/// two of everyone talking); later ones are lost.
pub(crate) const VOICES_KEPT: usize = 256;
/// Pieces of voice a player may send a tick (a voice needs 50 a second), and
/// how many may come at once after a hiccup.
const VOICE_PER_TICK: u32 = 4;
const VOICE_BURST: u32 = 40;

struct Player<S: Game> {
    joined: bool,
    you: Option<UnitId>,
    seen: BTreeMap<UnitId, Seen<S::State>>,
    next_near: f64,
    next_far: f64,
    /// The number the next positions datagram carries.
    next_datagram: u64,
    private: Option<S::Private>,
    shared: Option<S::Shared>,
    /// Messages waiting for this tick's packet.
    out: Vec<Down<S>>,
    /// Pieces of voice this player may still send now.
    voice_left: u32,
}

impl<S: Game> Player<S> {
    fn new() -> Self {
        Player {
            joined: false,
            you: None,
            seen: BTreeMap::new(),
            next_near: 0.0,
            next_far: 0.0,
            next_datagram: 1,
            private: None,
            shared: None,
            out: vec![],
            voice_left: VOICE_BURST,
        }
    }
}

/// What a tick cost, for the load tests and the server's log.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TickStats {
    pub units: usize,
    pub players: usize,
    /// Bytes handed to the transport this tick (reliable, datagrams).
    pub reliable: u64,
    pub datagrams: u64,
}

pub struct Server<S: Game, T: Transport> {
    pub net: T,
    settings: Settings,
    tick: u64,
    time_s: f64,
    players: BTreeMap<ClientId, Player<S>>,
    units: Vec<Live>,
    events: Vec<(Reach, S::Event)>,
    /// Heard between two ticks, for the next one ([`Server::listen`]).
    early: Vec<Incoming>,
    /// What the players said since [`Server::listen`] last told.
    voices: Vec<(UnitId, Vec<u8>)>,
}

impl<S: Game, T: Transport> Server<S, T> {
    pub fn new(net: T, settings: Settings) -> Self {
        Server {
            net,
            settings,
            tick: 0,
            time_s: 0.0,
            players: BTreeMap::new(),
            units: vec![],
            events: vec![],
            early: vec![],
            voices: vec![],
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Room for one player more: nobody plays in the server's own process.
    pub fn take_one_more(&mut self) {
        self.settings.max_players += 1;
    }

    pub fn tick_count(&self) -> u64 {
        self.tick
    }

    /// Seconds since the server started (ticks / hz).
    pub fn time_s(&self) -> f64 {
        self.time_s
    }

    /// The players in the world now.
    pub fn players(&self) -> impl Iterator<Item = ClientId> + '_ {
        self.players
            .iter()
            .filter(|(_, p)| p.joined)
            .map(|(id, _)| *id)
    }

    /// One tick: hear the players, step the world, send each player their share.
    pub fn tick(&mut self, sim: &mut impl Simulation<G = S>) -> TickStats {
        let dt = 1.0 / self.settings.hz;
        self.tick += 1;
        self.time_s += f64::from(dt);
        self.hear(sim);
        sim.step(dt);
        if self.players.is_empty() {
            // Nobody to send to (a game played alone): the world steps, and
            // that is all this tick costs.
            return TickStats::default();
        }
        self.units.clear();
        sim.units(&mut self.units);
        self.events.clear();
        sim.take_events(&mut self.events);
        let shared = sim.shared();
        for p in self.players.values_mut().filter(|p| p.joined) {
            if p.shared.as_ref() != Some(&shared) {
                p.shared = Some(shared.clone());
                p.out.push(Down::Shared(shared.clone()));
            }
        }
        let grid = Grid::new(64.0, self.units.iter().map(|u| u.motion.pos));
        let mut stats = TickStats {
            units: self.units.len(),
            ..Default::default()
        };
        let ids: Vec<ClientId> = self.players.keys().copied().collect();
        for id in ids {
            let (r, d) = self.send_to(sim, id, &grid);
            stats.reliable += r;
            stats.datagrams += d;
            stats.players += usize::from(self.players.get(&id).is_some_and(|p| p.joined));
        }
        stats
    }

    /// Between two ticks, as often as the caller can: passes on what the
    /// players say the moment it arrives (a tick is too long to wait for a
    /// voice). Everything else heard waits for the next tick. Returns what was
    /// said since the last call, for a player in this very process.
    pub fn listen(&mut self) -> Vec<(UnitId, Vec<u8>)> {
        for inc in self.net.poll() {
            match inc {
                Incoming::Message(id, b) => match Up::<S>::voice(&b) {
                    Some(piece) => self.spoken(id, piece),
                    None => self.early.push(Incoming::Message(id, b)),
                },
                other => self.early.push(other),
            }
        }
        std::mem::take(&mut self.voices)
    }

    /// A piece of what the player in this very process says, as `speaker`,
    /// to everyone connected.
    pub fn say(&mut self, speaker: UnitId, piece: &[u8]) {
        debug_assert!(!piece.is_empty() && piece.len() <= VOICE_MAX);
        self.pass_on(None, speaker, piece);
    }

    /// A piece of a connected player's voice. Before they have a unit there
    /// is nobody it could be the voice of.
    fn spoken(&mut self, id: ClientId, piece: Vec<u8>) {
        let Some(p) = self.players.get_mut(&id).filter(|p| p.joined) else {
            return;
        };
        let (Some(you), Some(left)) = (p.you, p.voice_left.checked_sub(1)) else {
            return;
        };
        p.voice_left = left;
        self.pass_on(Some(id), you, &piece);
        if self.voices.len() < VOICES_KEPT {
            self.voices.push((you, piece));
        }
    }

    fn pass_on(&mut self, from: Option<ClientId>, speaker: UnitId, piece: &[u8]) {
        let datagram = protocol::voice_datagram(speaker, piece);
        for (id, _) in self.players.iter().filter(|(_, p)| p.joined) {
            if Some(*id) != from {
                self.net.datagram(*id, datagram.clone());
            }
        }
    }

    fn hear(&mut self, sim: &mut impl Simulation<G = S>) {
        for p in self.players.values_mut() {
            p.voice_left = (p.voice_left + VOICE_PER_TICK).min(VOICE_BURST);
        }
        let mut heard = std::mem::take(&mut self.early);
        heard.extend(self.net.poll());
        for inc in heard {
            match inc {
                Incoming::Connected(id) => {
                    self.players.insert(id, Player::new());
                }
                Incoming::Gone(id) => self.drop_player(sim, id, false),
                Incoming::Message(id, bytes) => match Up::<S>::from_bytes(&bytes) {
                    Ok(up) => self.on_message(sim, id, up),
                    Err(_) => {
                        self.refuse(sim, id, "The server could not read what your game sent.")
                    }
                },
            }
        }
    }

    fn on_message(&mut self, sim: &mut impl Simulation<G = S>, id: ClientId, up: Up<S>) {
        let Some(joined) = self.players.get(&id).map(|p| p.joined) else {
            return;
        };
        match up {
            Up::Hello { .. } if joined => {}
            Up::Hello {
                proto,
                build,
                name,
                character,
            } => {
                if proto != PROTO || build != self.settings.build {
                    let why = format!(
                        "This world runs version {}; your game is version {}.",
                        self.settings.build, build
                    );
                    return self.refuse(sim, id, &why);
                }
                if self.players().count() >= self.settings.max_players {
                    return self.refuse(sim, id, "This world is full.");
                }
                match sim.join(id, &name, character) {
                    Ok(()) => {
                        let p = self.players.get_mut(&id).expect("checked above");
                        p.joined = true;
                        p.out.push(Down::Welcome {
                            client: id,
                            hz: self.settings.hz,
                        });
                    }
                    Err(why) => self.refuse(sim, id, &why),
                }
            }
            Up::Intent(i) if joined => sim.intent(id, i),
            Up::Intent(_) => {}
            Up::Bye => self.drop_player(sim, id, true),
            Up::Voice(piece) => self.spoken(id, piece),
            Up::Ack { tick, mask } => {
                let p = self.players.get_mut(&id).expect("checked above");
                for s in p.seen.values_mut() {
                    if let Some((t, m, at)) = s.open.filter(|o| acked(tick, mask, o.0)) {
                        debug_assert!(t <= tick);
                        s.sure = (m, at);
                        s.open = None;
                    }
                }
            }
        }
    }

    fn refuse(&mut self, sim: &mut impl Simulation<G = S>, id: ClientId, why: &str) {
        let packet = protocol::reliable_packet::<S>(
            self.tick,
            &[Down::Refused {
                reason: why.to_string(),
            }],
        );
        self.net.send(id, packet);
        self.drop_player(sim, id, true);
    }

    fn drop_player(&mut self, sim: &mut impl Simulation<G = S>, id: ClientId, close: bool) {
        if let Some(p) = self.players.remove(&id) {
            if p.joined {
                sim.leave(id);
            }
            if close {
                self.net.close(id);
            }
        }
    }

    /// One player's share of this tick. Returns the bytes sent (reliable, datagrams).
    fn send_to(&mut self, sim: &impl Simulation<G = S>, id: ClientId, grid: &Grid) -> (u64, u64) {
        let Some(p) = self.players.get_mut(&id) else {
            return (0, 0);
        };
        let viewer = if p.joined { sim.viewer(id) } else { None };
        let mut datagrams = vec![];
        if let Some((me, at)) = viewer {
            if p.you != Some(me) {
                p.you = Some(me);
                p.out.push(Down::You { unit: me });
            }
            let rates = self.settings.rates;
            let mut now: BTreeMap<UnitId, (usize, Band)> = BTreeMap::new();
            grid.around(at, rates.far_m + rates.keep_m, |i| {
                let Live {
                    unit: u, motion: m, ..
                } = self.units[i as usize];
                if let Some(b) = rates.band(flat::dist(m.pos, at), p.seen.contains_key(&u)) {
                    now.insert(u, (i as usize, b));
                }
            });
            // The wide units wherever they are: far ones at the far rate.
            for (i, l) in self.units.iter().enumerate().filter(|(_, l)| l.wide) {
                let band = rates
                    .band(flat::dist(l.motion.pos, at), true)
                    .unwrap_or(Band::Far);
                now.entry(l.unit).or_insert((i, band));
            }
            view_changes(sim, &self.units, p, &now, self.time_s);
            deliver_events(&self.events, p, id, me, at, rates.far_m);
            if let Some(mine) = sim.private(id).filter(|v| p.private.as_ref() != Some(v)) {
                p.private = Some(mine.clone());
                p.out.push(Down::Private(mine));
            }
            datagrams = self.positions(id, me, at, &now);
        }
        let p = self.players.get_mut(&id).expect("present above");
        let mut sent = (0, 0);
        if !p.out.is_empty() {
            let packet = protocol::reliable_packet::<S>(self.tick, &p.out);
            p.out.clear();
            sent.0 = packet.len() as u64;
            self.net.send(id, packet);
        }
        for d in datagrams {
            sent.1 += d.len() as u64;
            self.net.datagram(id, d);
        }
        sent
    }

    /// This tick's positions for one player: the units of each band that is
    /// due whose client guess has drifted. The player's own unit is never
    /// sent: their game moves it.
    fn positions(
        &mut self,
        id: ClientId,
        me: UnitId,
        at: [f32; 3],
        now: &BTreeMap<UnitId, (usize, Band)>,
    ) -> Vec<Vec<u8>> {
        let rates = self.settings.rates;
        let drift = self.settings.drift;
        let time = self.time_s;
        let Some(p) = self.players.get_mut(&id) else {
            return vec![];
        };
        let near = time + 1e-9 >= p.next_near;
        let far = time + 1e-9 >= p.next_far;
        if near {
            p.next_near = time + rates.period(Band::Near);
        }
        if far {
            p.next_far = time + rates.period(Band::Far);
        }
        let a = anchor(at);
        let mut out = Positions::new(a);
        let mut done = vec![];
        for (u, &(i, band)) in now {
            let due = match band {
                Band::Near => near,
                Band::Far => far,
            };
            if *u == me || !due {
                continue;
            }
            let m = self.units[i].motion;
            let Some(s) = p.seen.get_mut(u) else { continue };
            let (guess, at) = s.guess(time, drift.lost_after_s);
            if drift.needs_update(&guess, (time - at) as f32, &m) {
                if out.full() {
                    let full = std::mem::replace(&mut out, Positions::new(a));
                    done.push(full.finish(p.next_datagram, self.tick));
                    p.next_datagram += 1;
                }
                out.add(*u, &m);
                s.open = Some((p.next_datagram, m.as_sent(a), time));
            }
        }
        if !out.is_empty() {
            done.push(out.finish(p.next_datagram, self.tick));
            p.next_datagram += 1;
        }
        done
    }
}

/// Units coming into the view (all they are), leaving it, and changed state.
fn view_changes<S: Game>(
    sim: &impl Simulation<G = S>,
    units: &[Live],
    p: &mut Player<S>,
    now: &BTreeMap<UnitId, (usize, Band)>,
    time: f64,
) {
    let gone: Vec<UnitId> = p
        .seen
        .keys()
        .filter(|u| !now.contains_key(u))
        .copied()
        .collect();
    for unit in gone {
        p.seen.remove(&unit);
        p.out.push(Down::Leave { unit });
    }
    for (&unit, &(i, _)) in now {
        let state = sim.state(unit);
        let life = units[i].life;
        if p.seen.get(&unit).is_some_and(|s| s.life != life) {
            // The id came back as another unit: the old body goes first.
            p.seen.remove(&unit);
            p.out.push(Down::Leave { unit });
        }
        match p.seen.get_mut(&unit) {
            None => {
                let motion = units[i].motion;
                p.out.push(Down::Enter {
                    unit,
                    info: sim.info(unit),
                    state: state.clone(),
                    motion,
                });
                p.seen.insert(
                    unit,
                    Seen {
                        life,
                        sure: (motion, time),
                        open: None,
                        state,
                    },
                );
            }
            Some(s) if s.state != state => {
                s.state = state.clone();
                p.out.push(Down::State { unit, state });
            }
            Some(_) => {}
        }
    }
}

/// This tick's events that reach one player.
fn deliver_events<S: Game>(
    events: &[(Reach, S::Event)],
    p: &mut Player<S>,
    id: ClientId,
    me: UnitId,
    at: [f32; 3],
    far_m: f32,
) {
    for (reach, e) in events {
        let theirs = match *reach {
            Reach::Everyone => true,
            Reach::Client(c) => c == id,
            Reach::Unit(u) => u == me || p.seen.contains_key(&u),
            Reach::Place(pos) => flat::dist(pos, at) <= far_m,
            Reach::Nobody => false,
        };
        if theirs {
            p.out.push(Down::Event(e.clone()));
        }
    }
}
