//! The game server inside the game: always on. Every rules tick of a world
//! this game runs goes through it ([`GameServer::tick`]), whether anyone else
//! is connected or not. Alone, the player at the screen is its one player and
//! the tick costs what the host's own tick costs; players who join get their
//! share of the same world (`solvane_server`, `host::server`).
//!
//! Hosting ([`GameServer::open`]) puts the server on the network: players
//! connect to it directly over UDP. The game is listed in gamehub's lobby
//! (name, host, the addresses on the host's own network) and registered with
//! gamehub's introducer under the lobby code, so players beyond the host's
//! router find it; no game traffic goes through gamehub.
//!
//! The standalone server (`solvane-server`) is the same server with no
//! player at a screen ([`GameServer::standalone`]): every player is a client.
//!
//! A guest's game runs no world of its own (its `Host` is a mirror): its
//! ticks pass straight to the mirror.

use solvane_base::flat;
use crate::coop::{Hub, HubConfig, Notice};
use crate::host::server::{unwired, wired, Arrive, HostWorld, Mover, Seats, Solvane};
use crate::host::Host;
use crate::intent::PlayerId;
use engine::parallel::Job;
use solvane_coop::{HostOptions, Listed, ListedEvent};
use solvane_server::transport::introduce;
use solvane_server::transport::memory::{self, ServerEnd};
use solvane_server::transport::udp::UdpServer;
use solvane_server::transport::{Incoming, Transport};
use solvane_server::{ClientId, Server, Settings, TickStats};
use solvane_rules::fight::UnitId;
use std::collections::BTreeMap;
use std::net::SocketAddr;

/// Where the server's players come from: nowhere but this process (alone),
/// or the network (hosting).
pub enum Net {
    Memory(ServerEnd),
    Udp(UdpServer),
}

impl Transport for Net {
    fn poll(&mut self) -> Vec<Incoming> {
        match self {
            Net::Memory(m) => m.poll(),
            Net::Udp(u) => u.poll(),
        }
    }
    fn send(&mut self, to: ClientId, bytes: Vec<u8>) {
        match self {
            Net::Memory(m) => m.send(to, bytes),
            Net::Udp(u) => u.send(to, bytes),
        }
    }
    fn datagram(&mut self, to: ClientId, bytes: Vec<u8>) {
        match self {
            Net::Memory(m) => m.datagram(to, bytes),
            Net::Udp(u) => u.datagram(to, bytes),
        }
    }
    fn close(&mut self, to: ClientId) {
        match self {
            Net::Memory(m) => m.close(to),
            Net::Udp(u) => u.close(to),
        }
    }
}

/// A hosted game: its lobby entry and how far its introduction has come.
struct Hosting {
    listed: Listed<Box<dyn solvane_coop::gamehub::Transport>>,
    /// The introducer's address being looked up (DNS off the main thread).
    lookup: Option<Job<Result<Option<SocketAddr>, String>>>,
    introducer: Option<SocketAddr>,
    introduced: bool,
    port: u16,
}

pub struct GameServer {
    server: Server<Solvane, Net>,
    seats: Seats,
    hosting: Option<Hosting>,
    /// The players in the world last tick, by seat, with their names.
    present: BTreeMap<PlayerId, String>,
    notices: Vec<Notice>,
    /// No player at a screen: the standalone server.
    standalone: bool,
}

impl GameServer {
    /// A server for a game of version `build`, open to nobody yet.
    /// `max_players`: the most in the world, the one at the screen included.
    pub fn new(build: &str, max_players: usize) -> Self {
        let mut settings = Settings::new(build);
        settings.max_players = max_players.saturating_sub(1);
        GameServer {
            server: Server::new(Net::Memory(memory::network()), settings),
            seats: Seats::default(),
            hosting: None,
            present: BTreeMap::new(),
            notices: vec![],
            standalone: false,
        }
    }

    /// The same server with no player at a screen (`solvane-server`):
    /// every player is a client, and the lobby counts only them.
    pub fn standalone(mut self) -> Self {
        self.standalone = true;
        self.server.take_one_more();
        self
    }

    /// Opens the world to others: the server listens on the configured UDP
    /// port (any free one when that is taken), the game is listed on `hub`
    /// with `options`, and registered with the introducer once listed.
    pub fn open(
        &mut self,
        host: &mut Host,
        cfg: &HubConfig,
        hub: Hub,
        options: HostOptions,
    ) -> Result<(), String> {
        if self.hosting.is_some() {
            return Err("this world is already open to others".into());
        }
        let udp = UdpServer::bind(SocketAddr::from(([0, 0, 0, 0], cfg.game_port)))
            .or_else(|_| UdpServer::bind(SocketAddr::from(([0, 0, 0, 0], 0))))
            .map_err(|e| format!("could not open a UDP port for players: {e}"))?;
        let port = udp.local_addr().map_err(|e| e.to_string())?.port();
        let direct: Vec<String> = introduce::lan_ip()
            .map(|ip| SocketAddr::new(ip, port).to_string())
            .into_iter()
            .collect();
        let cfg = cfg.clone();
        let lookup = Job::start("introducer lookup", move || cfg.introducer_addr())
            .map_err(|e| format!("could not look up the introducer: {e}"))?;
        host.enable_net_events();
        self.server.net = Net::Udp(udp);
        self.hosting = Some(Hosting {
            listed: Listed::open(hub, options, direct),
            lookup: Some(lookup),
            introducer: None,
            introduced: false,
            port,
        });
        Ok(())
    }

    /// Whether the world is open to others.
    pub fn hosting(&self) -> bool {
        self.hosting.is_some()
    }

    /// The code the game is listed under, once listed.
    pub fn code(&self) -> Option<&str> {
        self.hosting.as_ref().and_then(|h| h.listed.code())
    }

    /// The game's name in the lobby, while hosting.
    pub fn listed_name(&self) -> Option<&str> {
        self.hosting
            .as_ref()
            .map(|h| h.listed.options().room_name.as_str())
    }

    /// The UDP port players connect to, while hosting.
    pub fn port(&self) -> Option<u16> {
        self.hosting.as_ref().map(|h| h.port)
    }

    /// One rules tick of `host`'s world (the clock in world seconds).
    /// Players who join stand beside the host's own player; the play loop
    /// moves the mobs on Engine's land.
    pub fn tick(&mut self, host: &mut Host, clock_s: f64) -> TickStats {
        self.tick_with(host, clock_s, &beside_the_host, None)
    }

    /// One rules tick, with where joining players stand (`arrive`) and what
    /// moves the mobs after it (`mover`, the standalone server's).
    pub fn tick_with(
        &mut self,
        host: &mut Host,
        clock_s: f64,
        arrive: Arrive,
        mover: Option<Mover>,
    ) -> TickStats {
        if host.is_mirror() {
            host.tick();
            return TickStats::default();
        }
        let mut world = HostWorld {
            host,
            seats: &mut self.seats,
            clock_s,
            arrive,
            // (A shorter borrow of the mover, for this tick's lending.)
            mover: match mover {
                Some(m) => Some(&mut *m as &mut dyn FnMut(&mut Host, f32)),
                None => None,
            },
            server_tick: self.server.tick_count() + 1,
        };
        let stats = self.server.tick(&mut world);
        if self.hosting.is_some() {
            // Nobody took this tick's events: they are no one's news.
            if self.seats.is_empty() {
                let _ = host.take_net_events();
            }
            self.news(host);
            self.keep_listed();
        }
        stats
    }

    /// Between two ticks, as often as the caller can: passes the players'
    /// voices on at once (a tick is too long to wait for one). Returns what
    /// was said, for the player at the screen.
    pub fn listen(&mut self) -> Vec<(UnitId, Vec<u8>)> {
        let said = self.server.listen();
        said.into_iter().map(|(u, piece)| (unwired(u), piece)).collect()
    }

    /// A piece of what the player at the screen says, to everyone else.
    pub fn say(&mut self, unit: UnitId, piece: &[u8]) {
        self.server.say(wired(unit), piece);
    }

    /// Who came and went since the last tick.
    fn news(&mut self, host: &Host) {
        let now: BTreeMap<PlayerId, String> = self
            .seats
            .seated()
            .filter_map(|w| host.player(w).map(|p| (w, p.name.clone())))
            .collect();
        for (who, name) in &now {
            if !self.present.contains_key(who) {
                self.notices.push(Notice::Joined {
                    who: *who,
                    name: name.clone(),
                });
            }
        }
        for (who, name) in &self.present {
            if !now.contains_key(who) {
                self.notices.push(Notice::Left {
                    who: *who,
                    name: name.clone(),
                });
            }
        }
        self.present = now;
    }

    /// The lobby entry and the introduction, carried on.
    fn keep_listed(&mut self) {
        let players = self.seats.len() as u8 + u8::from(!self.standalone);
        let Some(h) = self.hosting.as_mut() else {
            return;
        };
        h.listed.set_players(players);
        for e in h.listed.poll() {
            self.notices.push(match e {
                ListedEvent::Opened { code } => Notice::Opened { code },
                ListedEvent::Failed { reason } => Notice::Failed {
                    reason: format!("The game could not be listed: {reason}"),
                },
                ListedEvent::Lost { reason } => Notice::Failed {
                    reason: format!(
                        "The game left the list of open games ({reason}); players already in stay"
                    ),
                },
            });
        }
        if let Some(r) = h.lookup.as_ref().and_then(Job::poll) {
            h.lookup = None;
            match r.and_then(|x| x) {
                Ok(via) => h.introducer = via,
                Err(e) => self.notices.push(Notice::Failed {
                    reason: format!("Only players on your own network can join: {e}"),
                }),
            }
        }
        if let (false, Some(via), Some(code), Net::Udp(udp)) = (
            h.introduced,
            h.introducer,
            h.listed.code(),
            &mut self.server.net,
        ) {
            h.introduced = true;
            if let Err(e) = udp.introduce(via, code) {
                self.notices.push(Notice::Failed { reason: e });
            }
        }
    }

    /// What happened to the hosted game since the last call.
    pub fn take_notices(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.notices)
    }

    /// The players connected (besides the one at the screen, if any).
    pub fn guests(&self) -> usize {
        self.seats.len()
    }

    /// Closes the game: off the list, and every player told it is over
    /// (they save and go home).
    pub fn leave(&mut self) {
        if let Some(h) = self.hosting.as_mut() {
            h.listed.leave();
        }
        let clients: Vec<ClientId> = self.server.players().collect();
        for c in clients {
            self.server.net.close(c);
        }
    }
}

/// A player who joins stands two and a half metres behind the host's own
/// player, facing the same way (as co-op guests do today).
fn beside_the_host(
    host: &Host,
    _who: PlayerId,
    _: &solvane_rules::save::CharacterSave,
) -> ([f32; 3], f32) {
    match host.players().next() {
        Some((lead, p)) => {
            let feet = flat::ahead(p.feet, p.yaw_deg, -2.5);
            let at = host.guest_landing(lead, [feet[0], feet[2]]).unwrap_or(feet);
            (at, p.yaw_deg)
        }
        None => ([0.0; 3], 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::OpenGround;
    
    

    #[test]
    fn alone_the_server_ticks_the_world_and_sends_nothing() {
        let r = solvane_rules::test_rules();
        let mut host = Host::new(r, OpenGround, "Downs", vec![]);
        host.join("Arn", [0.0; 3], 0.0);
        let mut server = GameServer::new("test", 4);
        let before = host.tick_count();
        let stats = server.tick(&mut host, 0.0);
        assert_eq!(host.tick_count(), before + 1);
        assert_eq!(stats, TickStats::default());
        assert_eq!(server.guests(), 0);
    }
}
