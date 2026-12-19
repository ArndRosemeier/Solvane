//! The game server inside the game: always on. Every rules tick of a world
//! this game runs goes through it ([`GameServer::tick`]), whether anyone else
//! is connected or not. Alone, the player at the screen is its one player and
//! the tick costs what the host's own tick costs; players who join get their
//! share of the same world (`solvane_server`, `host::server`).
//!
//! A guest's game runs no world of its own (its `Host` is a mirror): its
//! ticks pass straight to the mirror.

use crate::host::server::{HostWorld, Seats, Solvane};
use crate::host::Host;
use crate::intent::PlayerId;
use solvane_server::transport::{memory, Transport};
use solvane_server::{Server, Settings, TickStats};

pub struct GameServer {
    server: Server<Solvane, Box<dyn Transport>>,
    seats: Seats,
}

impl GameServer {
    /// A server for a game of version `build`, open to nobody yet.
    pub fn new(build: &str, max_players: usize) -> Self {
        let mut settings = Settings::new(build);
        settings.max_players = max_players;
        let net: Box<dyn Transport> = Box::new(memory::network());
        GameServer {
            server: Server::new(net, settings),
            seats: Seats::default(),
        }
    }

    /// One rules tick of `host`'s world (the clock in world seconds).
    pub fn tick(&mut self, host: &mut Host, clock_s: f64) -> TickStats {
        if host.is_mirror() {
            host.tick();
            return TickStats::default();
        }
        let mut world = HostWorld {
            host,
            seats: &mut self.seats,
            clock_s,
            arrive: &beside_the_host,
            mover: None,
        };
        self.server.tick(&mut world)
    }

    /// How many players are connected besides the one at the screen.
    pub fn guests(&self) -> usize {
        self.seats.len()
    }
}

/// A player who joins stands two and a half metres behind the host's own
/// player, facing the same way (as co-op guests do today).
fn beside_the_host(host: &Host, _who: PlayerId) -> ([f32; 3], f32) {
    match host
        .player(PlayerId(0))
        .or_else(|| host.players().next().map(|(_, p)| p))
    {
        Some(p) => {
            let y = p.yaw_deg.to_radians();
            let feet = [
                p.feet[0] - y.sin() * 2.5,
                p.feet[1],
                p.feet[2] - y.cos() * 2.5,
            ];
            (feet, p.yaw_deg)
        }
        None => ([0.0; 3], 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::OpenGround;
    use solvane_rules::Rules;
    use std::path::PathBuf;

    #[test]
    fn alone_the_server_ticks_the_world_and_sends_nothing() {
        let r = Box::leak(Box::new(
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap(),
        ));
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
