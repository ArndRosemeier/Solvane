//! Speaking to gamehub's introducer (gamehub `src/introducer.ts`), which
//! tells a host and a player each other's address so their games can reach
//! one another directly through home routers. It carries no game traffic.
//!
//! Every packet is "Si", a kind byte and UTF-8 text: a host sends REGISTER
//! `<game>` every few seconds from its game socket and hears SEEN `<addr>`;
//! a player sends JOIN `<game>` from the socket it will play on and hears
//! PEER `<host addr>` (the host hears PEER `<player addr>` at the same time),
//! or UNKNOWN when no such game is registered.

use std::net::{IpAddr, SocketAddr};

pub const REGISTER: u8 = 1;
pub const SEEN: u8 = 2;
pub const JOIN: u8 = 3;
pub const PEER: u8 = 4;
pub const UNKNOWN: u8 = 5;

/// The longest game id the introducer takes.
pub const MAX_ID: usize = 64;

/// What the introducer said.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// The address it sees this socket at (the one players will use).
    Seen(SocketAddr),
    /// The other side's address: connect to it, or punch towards it.
    Peer(SocketAddr),
    /// No such game is registered (or its registration lapsed).
    Unknown,
}

/// Whether `id` can be registered: letters, digits, `-` and `_`, at most [`MAX_ID`].
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A packet to the introducer.
pub fn packet(kind: u8, game: &str) -> Vec<u8> {
    let mut b = b"Si".to_vec();
    b.push(kind);
    b.extend_from_slice(game.as_bytes());
    b
}

/// Reads a packet from the introducer, or None when it is not one.
pub fn read(b: &[u8]) -> Option<Said> {
    let (kind, body) = match b {
        [b'S', b'i', kind, body @ ..] => (*kind, std::str::from_utf8(body).ok()?),
        _ => return None,
    };
    match kind {
        SEEN => Some(Said::Seen(address(body)?)),
        PEER => Some(Said::Peer(address(body)?)),
        UNKNOWN => Some(Said::Unknown),
        _ => None,
    }
}

/// An address as the introducer writes it. An IPv4 address it saw on a
/// dual-stack socket (`[::ffff:1.2.3.4]:5`) comes back as plain IPv4, which
/// an IPv4 socket can send to.
pub fn address(text: &str) -> Option<SocketAddr> {
    let a: SocketAddr = text.trim().parse().ok()?;
    Some(match a.ip() {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => SocketAddr::new(IpAddr::V4(v4), a.port()),
            None => a,
        },
        IpAddr::V4(_) => a,
    })
}

/// This machine's address on its local network (the one a game on the same
/// network reaches it at), found without sending anything: a UDP socket
/// "connected" outward reports the address it would send from.
pub fn lan_ip() -> Option<IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then_some(ip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn introducer_packets_read_and_write_as_gamehub_speaks_them() {
        assert_eq!(packet(JOIN, "AB12"), b"Si\x03AB12".to_vec());
        let seen = read(b"Si\x02203.0.113.5:8492").unwrap();
        assert_eq!(seen, Said::Seen("203.0.113.5:8492".parse().unwrap()));
        // An IPv4 player seen on the introducer's dual-stack socket.
        let peer = read(b"Si\x04[::ffff:198.51.100.7]:50000").unwrap();
        assert_eq!(peer, Said::Peer("198.51.100.7:50000".parse().unwrap()));
        let v6 = read(b"Si\x04[2001:db8::1]:7").unwrap();
        assert_eq!(v6, Said::Peer("[2001:db8::1]:7".parse().unwrap()));
        assert_eq!(read(b"Si\x05AB12"), Some(Said::Unknown));
        assert_eq!(read(b"Sv\x04x"), None);
        assert!(valid_id("solvane-AB_12") && !valid_id("a b") && !valid_id(""));
    }
}
