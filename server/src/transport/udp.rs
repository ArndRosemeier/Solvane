//! Players over UDP, directly between machines: one socket on the server for
//! everyone, one on each player's game. Two kinds of traffic share it:
//!
//! - a reliable, ordered stream of messages: cut into numbered chunks of at
//!   most [`CHUNK`] bytes, acknowledged, sent again when lost, put back in
//!   order on the other side;
//! - datagrams (positions, voices): sent once, lost if lost.
//!
//! A packet is `"Sv"`, a kind byte and its body. The same socket also talks
//! to the introducer (`hole punching`, see [`UdpServer::punch`]), so the
//! address a home router gave it is the one players reach.

use super::introduce::{self, Said};
use super::{Heard, Incoming, Link, Transport};
use crate::game::ClientId;
use crate::wire::{Reader, Writer};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::{self, ErrorKind};
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

const MAGIC: [u8; 2] = *b"Sv";
const CONNECT: u8 = 1;
const ACCEPT: u8 = 2;
const DATA: u8 = 3;
const ACK: u8 = 4;
const DGRAM: u8 = 5;
const BYE: u8 = 6;
const PING: u8 = 7;
/// Sent to open a home router's door towards a peer; carries nothing.
pub const PUNCH: u8 = 8;

/// The largest piece of the reliable stream in one packet, bytes.
pub const CHUNK: usize = 1100;
/// The longest message of the reliable stream, bytes: many times a whole
/// world for a new guest. Who announces a longer one is no game of ours.
const MAX_MESSAGE: u64 = 64 << 20;
/// The port a game server listens on unless told otherwise.
pub const GAME_PORT: u16 = 8492;
/// Keep a full flight below a 64 KiB receive queue, leaving space for
/// datagrams and acks. A guest may not poll until the entire burst lands.
const WINDOW: usize = 48;
/// A connection that hears nothing for this long is gone.
const TIMEOUT: Duration = Duration::from_secs(15);
/// Something is sent at least this often, so routers keep the way open.
const KEEPALIVE: Duration = Duration::from_millis(1000);
const RTO_MIN: Duration = Duration::from_millis(200);
const RTO_MAX: Duration = Duration::from_millis(2000);
/// A chunk sent this often without an ack ends the connection.
const MAX_TRIES: u32 = 40;
/// How long a game waits for the server to accept it.
const CONNECT_WAIT: Duration = Duration::from_secs(10);
/// The most of [`CONNECT_WAIT`] that one gap between two polls may use up.
const LONGEST_STEP: Duration = Duration::from_millis(500);
/// How often a host says to the introducer that it is still there (it
/// forgets a game after 30 s).
const REGISTER_EVERY: Duration = Duration::from_secs(5);
/// How often a player asks the introducer until it answers.
const JOIN_EVERY: Duration = Duration::from_secs(1);
/// How long a host punches towards a player the introducer named, and how often.
const PUNCH_FOR: Duration = Duration::from_secs(4);
const PUNCH_EVERY: Duration = Duration::from_millis(250);

fn packet(kind: u8, body: impl FnOnce(&mut Writer)) -> Vec<u8> {
    let mut w = Writer::new();
    w.u8(MAGIC[0]);
    w.u8(MAGIC[1]);
    w.u8(kind);
    body(&mut w);
    w.into_bytes()
}

/// The kind and body of a packet, if it is one of ours.
fn open(b: &[u8]) -> Option<(u8, &[u8])> {
    (b.len() >= 3 && b[..2] == MAGIC).then(|| (b[2], &b[3..]))
}

struct Sent {
    bytes: Vec<u8>,
    at: Instant,
    tries: u32,
}

/// One end of a connection: the reliable stream both ways, and when it was
/// last heard from.
pub(crate) struct Conn {
    /// Bytes of the outgoing stream not yet cut into chunks.
    out: VecDeque<u8>,
    next_seq: u64,
    unacked: BTreeMap<u64, Sent>,
    /// The next chunk number this end waits for.
    expect: u64,
    early: BTreeMap<u64, Vec<u8>>,
    /// Stream bytes taken in but not yet read as messages.
    inbox: Vec<u8>,
    ack_due: bool,
    rto: Duration,
    last_heard: Instant,
    last_sent: Instant,
    failed: bool,
}

impl Conn {
    pub(crate) fn new(now: Instant) -> Self {
        Conn {
            out: VecDeque::new(),
            next_seq: 0,
            unacked: BTreeMap::new(),
            expect: 0,
            early: BTreeMap::new(),
            inbox: Vec::new(),
            ack_due: false,
            rto: Duration::from_millis(300),
            last_heard: now,
            last_sent: now,
            failed: false,
        }
    }

    /// One message onto the outgoing stream (its length, then its bytes).
    pub(crate) fn queue(&mut self, msg: &[u8]) {
        let mut w = Writer::new();
        w.varint(msg.len() as u64);
        self.out.extend(w.into_bytes());
        self.out.extend(msg);
    }

    fn on_data(&mut self, seq: u64, bytes: &[u8]) {
        self.ack_due = true;
        if seq == self.expect {
            self.inbox.extend_from_slice(bytes);
            self.expect += 1;
            while let Some(b) = self.early.remove(&self.expect) {
                self.inbox.extend(b);
                self.expect += 1;
            }
        } else if seq > self.expect && seq < self.expect + 4 * WINDOW as u64 {
            self.early.entry(seq).or_insert_with(|| bytes.to_vec());
        }
    }

    fn on_ack(&mut self, next: u64, mask: u64, now: Instant) {
        let mut sample = None;
        let done: Vec<u64> = self
            .unacked
            .keys()
            .copied()
            .filter(|&s| {
                s < next || (s > next && s - next <= 64 && mask & (1 << (s - next - 1)) != 0)
            })
            .collect();
        for s in done {
            if let Some(sent) = self.unacked.remove(&s) {
                if sent.tries == 1 {
                    sample = Some(now - sent.at);
                }
            }
        }
        if let Some(rtt) = sample {
            self.rto = (self.rto * 3 + rtt * 2) / 4;
            self.rto = self.rto.clamp(RTO_MIN, RTO_MAX);
        }
    }

    /// The messages that arrived whole, in order.
    pub(crate) fn messages(&mut self) -> Vec<Vec<u8>> {
        let mut out = vec![];
        let mut at = 0;
        loop {
            let mut r = Reader::new(&self.inbox[at..]);
            let Ok(len) = r.varint() else { break };
            if len > MAX_MESSAGE {
                // Not one of ours: waiting for the rest would fill the memory.
                self.failed = true;
                self.inbox = Vec::new();
                return out;
            }
            let start = at + r.read();
            let Some(end) = start
                .checked_add(len as usize)
                .filter(|e| *e <= self.inbox.len())
            else {
                break;
            };
            out.push(self.inbox[start..end].to_vec());
            at = end;
        }
        self.inbox.drain(..at);
        out
    }

    /// Handles one packet from the other end.
    pub(crate) fn hear(&mut self, kind: u8, body: &[u8], now: Instant) {
        self.last_heard = now;
        let mut r = Reader::new(body);
        match kind {
            DATA => {
                if let Ok(seq) = r.varint() {
                    let bytes = r.rest();
                    self.on_data(seq, bytes);
                }
            }
            ACK => {
                if let (Ok(next), Ok(mask)) = (r.varint(), r.varint()) {
                    self.on_ack(next, mask, now);
                }
            }
            _ => {}
        }
    }

    /// Sends what is due: new chunks while the window has room, chunks whose
    /// ack is late again, an ack, a keepalive.
    pub(crate) fn pump(&mut self, now: Instant, send: &mut dyn FnMut(Vec<u8>)) {
        let mut sent_any = false;
        for (&seq, s) in self.unacked.iter_mut() {
            let wait = (self.rto * (1 << s.tries.min(4))).min(RTO_MAX * 4);
            if now.duration_since(s.at) >= wait {
                s.tries += 1;
                s.at = now;
                if s.tries > MAX_TRIES {
                    self.failed = true;
                }
                send(packet(DATA, |w| {
                    w.varint(seq);
                    w.raw(&s.bytes);
                }));
                sent_any = true;
            }
        }
        while self.unacked.len() < WINDOW && !self.out.is_empty() {
            let n = self.out.len().min(CHUNK);
            let bytes: Vec<u8> = self.out.drain(..n).collect();
            let seq = self.next_seq;
            self.next_seq += 1;
            send(packet(DATA, |w| {
                w.varint(seq);
                w.raw(&bytes);
            }));
            self.unacked.insert(
                seq,
                Sent {
                    bytes,
                    at: now,
                    tries: 1,
                },
            );
            sent_any = true;
        }
        if self.ack_due {
            self.ack_due = false;
            let mut mask = 0u64;
            for &s in self.early.keys() {
                if s > self.expect && s - self.expect <= 64 {
                    mask |= 1 << (s - self.expect - 1);
                }
            }
            send(packet(ACK, |w| {
                w.varint(self.expect);
                w.varint(mask);
            }));
            sent_any = true;
        }
        if !sent_any && now.duration_since(self.last_sent) >= KEEPALIVE {
            send(packet(PING, |_| {}));
            sent_any = true;
        }
        if sent_any {
            self.last_sent = now;
        }
    }

    pub(crate) fn dead(&self, now: Instant) -> bool {
        self.failed || now.duration_since(self.last_heard) > TIMEOUT
    }
}

/// Sends a packet and ignores a full send buffer (the stream sends again;
/// a datagram was allowed to be lost).
fn send_to(socket: &UdpSocket, bytes: &[u8], to: SocketAddr) {
    let _ = socket.send_to(bytes, to);
}

/// Every packet waiting on a non-blocking socket.
fn drain(socket: &UdpSocket, buf: &mut [u8]) -> Vec<(Vec<u8>, SocketAddr)> {
    let mut got = vec![];
    loop {
        match socket.recv_from(buf) {
            Ok((n, from)) => got.push((buf[..n].to_vec(), from)),
            Err(e) if e.kind() == ErrorKind::WouldBlock => break,
            // A peer that went away can make the next read fail (ICMP port
            // unreachable on Windows): skip it, its timeout ends it.
            Err(e) if e.kind() == ErrorKind::ConnectionReset => continue,
            Err(_) => break,
        }
    }
    got
}

struct Peer {
    id: ClientId,
    nonce: u64,
    conn: Conn,
}

/// A host registered with the introducer.
struct Listed {
    via: SocketAddr,
    game: String,
    last: Option<Instant>,
    /// The address the introducer sees this host at.
    seen: Option<SocketAddr>,
    /// Players the introducer named, punched towards until the time given.
    punching: Vec<(SocketAddr, Instant, Instant)>,
}

/// The server's end: one socket, every player.
pub struct UdpServer {
    socket: UdpSocket,
    peers: HashMap<SocketAddr, Peer>,
    by_id: HashMap<ClientId, SocketAddr>,
    next_id: u32,
    listed: Option<Listed>,
    buf: Vec<u8>,
}

impl UdpServer {
    /// Listens on `addr` (port 0: any free port).
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(UdpServer {
            socket,
            peers: HashMap::new(),
            by_id: HashMap::new(),
            next_id: 1,
            listed: None,
            buf: vec![0; 65536],
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Registers this server as `game` with the introducer at `via`, from
    /// this socket, and keeps the registration alive while polled. Players
    /// the introducer names are punched towards, so their routers' packets
    /// get through this side's router.
    pub fn introduce(&mut self, via: SocketAddr, game: &str) -> Result<(), String> {
        if !introduce::valid_id(game) {
            return Err(format!("{game:?} cannot be registered with the introducer"));
        }
        self.listed = Some(Listed {
            via,
            game: game.to_string(),
            last: None,
            seen: None,
            punching: vec![],
        });
        Ok(())
    }

    /// Where the introducer sees this server (what players far away reach),
    /// once it has answered.
    pub fn seen_at(&self) -> Option<SocketAddr> {
        self.listed.as_ref().and_then(|l| l.seen)
    }

    /// Keeps the registration alive and punches towards named players.
    fn keep_listed(&mut self, now: Instant) {
        let Some(l) = self.listed.as_mut() else {
            return;
        };
        if l.last
            .is_none_or(|t| now.duration_since(t) >= REGISTER_EVERY)
        {
            l.last = Some(now);
            send_to(
                &self.socket,
                &introduce::packet(introduce::REGISTER, &l.game),
                l.via,
            );
        }
        l.punching.retain(|(_, _, until)| now < *until);
        for (to, last, _) in l.punching.iter_mut() {
            if now.duration_since(*last) >= PUNCH_EVERY {
                *last = now;
                send_to(&self.socket, &packet(PUNCH, |_| {}), *to);
            }
        }
    }

    /// A packet from the introducer.
    fn heard_introducer(&mut self, said: Said, now: Instant) {
        let Some(l) = self.listed.as_mut() else {
            return;
        };
        match said {
            Said::Seen(a) => l.seen = Some(a),
            Said::Peer(a) => {
                send_to(&self.socket, &packet(PUNCH, |_| {}), a);
                l.punching.retain(|(to, _, _)| *to != a);
                l.punching.push((a, now, now + PUNCH_FOR));
            }
            Said::Unknown => {}
        }
    }

    /// The socket, to speak to the introducer from the same address.
    pub fn socket(&self) -> &UdpSocket {
        &self.socket
    }

    /// Opens this side's router towards a player about to connect: a packet
    /// out makes the router let that player's packets in.
    pub fn punch(&self, to: SocketAddr) {
        send_to(&self.socket, &packet(PUNCH, |_| {}), to);
    }

    fn connect(&mut self, from: SocketAddr, nonce: u64, now: Instant, out: &mut Vec<Incoming>) {
        if let Some(p) = self.peers.get(&from) {
            if p.nonce == nonce {
                // The accept was lost: say it again.
                send_to(&self.socket, &packet(ACCEPT, |w| w.varint(nonce)), from);
                return;
            }
            // The same address, a new game: the old one is gone.
            let old = p.id;
            self.peers.remove(&from);
            self.by_id.remove(&old);
            out.push(Incoming::Gone(old));
        }
        let id = ClientId(self.next_id);
        self.next_id += 1;
        self.peers.insert(
            from,
            Peer {
                id,
                nonce,
                conn: Conn::new(now),
            },
        );
        self.by_id.insert(id, from);
        send_to(&self.socket, &packet(ACCEPT, |w| w.varint(nonce)), from);
        out.push(Incoming::Connected(id));
    }

    fn pump(&mut self, now: Instant) {
        let socket = &self.socket;
        for (addr, p) in self.peers.iter_mut() {
            p.conn.pump(now, &mut |b| send_to(socket, &b, *addr));
        }
    }
}

impl Transport for UdpServer {
    fn poll(&mut self) -> Vec<Incoming> {
        let now = Instant::now();
        let mut out = vec![];
        for (bytes, from) in drain(&self.socket, &mut self.buf) {
            let Some((kind, body)) = open(&bytes) else {
                match introduce::read(&bytes) {
                    Some(said) if self.listed.as_ref().is_some_and(|l| l.via == from) => {
                        self.heard_introducer(said, now)
                    }
                    // Anybody can send to an open port: what is not ours is dropped.
                    _ => {}
                }
                continue;
            };
            match kind {
                CONNECT => {
                    if let Ok(nonce) = Reader::new(body).varint() {
                        self.connect(from, nonce, now, &mut out);
                    }
                }
                BYE => {
                    if let Some(p) = self.peers.remove(&from) {
                        self.by_id.remove(&p.id);
                        out.push(Incoming::Gone(p.id));
                    }
                }
                PUNCH => {}
                _ => {
                    if let Some(p) = self.peers.get_mut(&from) {
                        if kind == DGRAM {
                            p.conn.last_heard = now;
                            out.push(Incoming::Message(p.id, body.to_vec()));
                        } else {
                            p.conn.hear(kind, body, now);
                            for m in p.conn.messages() {
                                out.push(Incoming::Message(p.id, m));
                            }
                        }
                    }
                }
            }
        }
        let dead: Vec<SocketAddr> = self
            .peers
            .iter()
            .filter(|(_, p)| p.conn.dead(now))
            .map(|(a, _)| *a)
            .collect();
        for a in dead {
            if let Some(p) = self.peers.remove(&a) {
                self.by_id.remove(&p.id);
                out.push(Incoming::Gone(p.id));
            }
        }
        self.keep_listed(now);
        self.pump(now);
        out
    }

    fn send(&mut self, to: ClientId, bytes: Vec<u8>) {
        let Some(addr) = self.by_id.get(&to).copied() else {
            return;
        };
        if let Some(p) = self.peers.get_mut(&addr) {
            p.conn.queue(&bytes);
            let socket = &self.socket;
            p.conn
                .pump(Instant::now(), &mut |b| send_to(socket, &b, addr));
        }
    }

    fn datagram(&mut self, to: ClientId, bytes: Vec<u8>) {
        if let Some(addr) = self.by_id.get(&to) {
            let mut b = packet(DGRAM, |_| {});
            b.extend(bytes);
            send_to(&self.socket, &b, *addr);
        }
    }

    fn close(&mut self, to: ClientId) {
        if let Some(addr) = self.by_id.remove(&to) {
            if let Some(mut p) = self.peers.remove(&addr) {
                // What is queued (a refusal) goes out first; the bye after.
                let socket = &self.socket;
                p.conn
                    .pump(Instant::now(), &mut |b| send_to(socket, &b, addr));
                send_to(socket, &packet(BYE, |_| {}), addr);
            }
        }
    }
}

/// A player's end: their game's socket, the server's address.
pub struct UdpLink {
    socket: UdpSocket,
    /// The server, once it accepted (before that, the first place tried).
    server: SocketAddr,
    /// Every address the server may answer from (its local network address,
    /// the one the introducer names), all tried until one accepts.
    candidates: Vec<SocketAddr>,
    /// The introducer and the game asked for there, and when last asked.
    introducer: Option<(SocketAddr, String, Option<Instant>)>,
    /// Why the link closed, when it knows.
    why: Option<String>,
    nonce: u64,
    accepted: bool,
    /// Time spent knocking, a long gap between two polls counted short.
    waited: Duration,
    /// When it last knocked or waited for an answer.
    knocked_at: Option<Instant>,
    /// Why the introducer could not be asked.
    unasked: Option<String>,
    last_connect: Option<Instant>,
    conn: Conn,
    closed: bool,
    buf: Vec<u8>,
}

impl UdpLink {
    /// Connects to a server at `server` from a fresh socket.
    pub fn connect(server: SocketAddr) -> io::Result<Self> {
        let any: SocketAddr = if server.is_ipv6() {
            "[::]:0".parse().expect("an address")
        } else {
            "0.0.0.0:0".parse().expect("an address")
        };
        Self::over(UdpSocket::bind(any)?, server)
    }

    /// Finds the server of game `game`: tries every address in `tried` (its
    /// address on the local network, a forwarded port), and asks the
    /// introducer at `via` for the address the internet sees it at, which is
    /// tried too. The first address that accepts is the server. IPv4.
    pub fn find(game: &str, via: Option<SocketAddr>, tried: Vec<SocketAddr>) -> io::Result<Self> {
        let first = tried.first().copied().or(via).ok_or_else(|| {
            io::Error::new(
                ErrorKind::InvalidInput,
                "no address and no introducer to ask",
            )
        })?;
        let mut link = Self::over(UdpSocket::bind("0.0.0.0:0")?, first)?;
        link.candidates = tried;
        link.introducer = via.map(|v| (v, game.to_string(), None));
        Ok(link)
    }

    /// The introducer could not be asked, for this reason: said too when the
    /// addresses that were tried do not answer.
    pub fn without_introducer(mut self, reason: String) -> Self {
        self.unasked = Some(reason);
        self
    }

    /// Connects from `socket` (the one the introducer saw, after punching).
    pub fn over(socket: UdpSocket, server: SocketAddr) -> io::Result<Self> {
        socket.set_nonblocking(true)?;
        let now = Instant::now();
        let nonce = now.elapsed().as_nanos() as u64
            ^ std::process::id() as u64
            ^ (socket.local_addr()?.port() as u64) << 32
            ^ std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64);
        Ok(UdpLink {
            socket,
            server,
            candidates: vec![server],
            introducer: None,
            why: None,
            nonce,
            accepted: false,
            waited: Duration::ZERO,
            knocked_at: None,
            unasked: None,
            last_connect: None,
            conn: Conn::new(now),
            closed: false,
            buf: vec![0; 65536],
        })
    }

    /// Whether the server has taken the connection.
    pub fn accepted(&self) -> bool {
        self.accepted
    }

    /// Before the server accepts: asks the introducer, knocks at every
    /// address, and gives up after [`CONNECT_WAIT`] with why.
    fn knock(&mut self, now: Instant) {
        // Only time spent knocking counts: one long frame while the game
        // loads (a slow graphics card) is not a host that does not answer.
        let since = self.knocked_at.map_or(Duration::ZERO, |t| now.duration_since(t));
        self.waited += since.min(LONGEST_STEP);
        self.knocked_at = Some(now);
        if self.waited > CONNECT_WAIT {
            self.closed = true;
            let unasked = self.unasked.take().map_or(String::new(), |e| {
                format!(" Its address on the internet could not be asked for: {e}.")
            });
            self.why.get_or_insert_with(|| {
                let tried: Vec<String> = self.candidates.iter().map(|a| a.to_string()).collect();
                if tried.is_empty() {
                    "The introducer did not answer, so the host could not be found.".to_string()
                } else {
                    format!(
                        "The host did not answer at {}. Its router may not let players in: \
                         forward its game port, or host on a machine players can reach.{unasked}",
                        tried.join(", ")
                    )
                }
            });
            return;
        }
        if let Some((via, game, last)) = self.introducer.as_mut() {
            if last.is_none_or(|t| now.duration_since(t) >= JOIN_EVERY) {
                *last = Some(now);
                send_to(
                    &self.socket,
                    &introduce::packet(introduce::JOIN, game),
                    *via,
                );
            }
        }
        if self
            .last_connect
            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(250))
        {
            self.last_connect = Some(now);
            let nonce = self.nonce;
            let knock = packet(CONNECT, |w| w.varint(nonce));
            for to in &self.candidates {
                send_to(&self.socket, &knock, *to);
            }
        }
    }

    /// A packet from the introducer: the host's address is one more to try.
    fn heard_introducer(&mut self, said: Said, now: Instant) {
        match said {
            Said::Peer(a) => {
                if !self.candidates.contains(&a) {
                    self.candidates.push(a);
                }
                // Knock there now: the host punches towards us meanwhile.
                self.last_connect = None;
                if !self.accepted {
                    self.knock(now);
                }
            }
            Said::Unknown if !self.accepted && self.candidates.is_empty() => {
                self.closed = true;
                self.why = Some("That game is no longer open.".into());
            }
            Said::Seen(_) | Said::Unknown => {}
        }
    }

    /// Tells the server this game is leaving.
    pub fn bye(&mut self) {
        send_to(&self.socket, &packet(BYE, |_| {}), self.server);
        self.closed = true;
    }
}

impl Link for UdpLink {
    fn send(&mut self, bytes: Vec<u8>) {
        self.conn.queue(&bytes);
        if self.accepted {
            let (socket, server) = (&self.socket, self.server);
            self.conn
                .pump(Instant::now(), &mut |b| send_to(socket, &b, server));
        }
    }

    fn datagram(&mut self, bytes: Vec<u8>) {
        if self.accepted && !self.closed {
            let mut b = packet(DGRAM, |_| {});
            b.extend(bytes);
            send_to(&self.socket, &b, self.server);
        }
    }

    fn poll(&mut self) -> Vec<Heard> {
        if self.closed {
            return vec![];
        }
        let now = Instant::now();
        let mut heard = vec![];
        for (bytes, from) in drain(&self.socket, &mut self.buf) {
            if self.introducer.as_ref().is_some_and(|i| i.0 == from) {
                if let Some(said) = introduce::read(&bytes) {
                    self.heard_introducer(said, now);
                }
                continue;
            }
            let ours = if self.accepted {
                from == self.server
            } else {
                self.candidates.contains(&from)
            };
            if !ours {
                continue;
            }
            let Some((kind, body)) = open(&bytes) else {
                continue;
            };
            match kind {
                ACCEPT => {
                    if !self.accepted && Reader::new(body).varint() == Ok(self.nonce) {
                        self.accepted = true;
                        self.server = from;
                        self.conn.last_heard = now;
                    }
                }
                BYE => {
                    self.closed = true;
                    self.why = Some("The host closed the game.".into());
                }
                DGRAM => {
                    self.conn.last_heard = now;
                    heard.push(Heard::Datagram(body.to_vec()));
                }
                _ if self.accepted => {
                    self.conn.hear(kind, body, now);
                    heard.extend(self.conn.messages().into_iter().map(Heard::Reliable));
                }
                _ => {}
            }
        }
        if !self.accepted && !self.closed {
            self.knock(now);
        }
        if self.accepted && !self.closed {
            let (socket, server) = (&self.socket, self.server);
            self.conn.pump(now, &mut |b| send_to(socket, &b, server));
            if self.conn.dead(now) {
                self.closed = true;
            }
        }
        if self.closed {
            heard.push(Heard::Closed);
        }
        heard
    }

    fn why_closed(&self) -> Option<String> {
        self.why.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_without_end_closes_the_connection() {
        let now = Instant::now();
        let data = |seq: u64, len: u64| {
            let mut w = Writer::new();
            w.varint(seq);
            w.varint(len);
            w.raw(&[0; 100]);
            w.into_bytes()
        };
        let mut conn = Conn::new(now);
        conn.hear(DATA, &data(0, 100), now);
        assert_eq!(conn.messages(), [vec![0; 100]]);
        assert!(!conn.dead(now));
        conn.hear(DATA, &data(1, MAX_MESSAGE + 1), now);
        assert!(conn.messages().is_empty() && conn.dead(now));
        assert_eq!(conn.inbox.capacity(), 0);
    }

    /// Two ends joined by a lossy wire that a test steps by hand.
    fn exchange(lose_every: usize, msgs: &[Vec<u8>]) -> Vec<Vec<u8>> {
        let t0 = Instant::now();
        let (mut a, mut b) = (Conn::new(t0), Conn::new(t0));
        for m in msgs {
            a.queue(m);
        }
        let mut got = vec![];
        let mut n = 0usize;
        for step in 0..400u64 {
            let now = t0 + Duration::from_millis(step * 50);
            let mut to_b = vec![];
            a.pump(now, &mut |p| to_b.push(p));
            for p in to_b {
                n += 1;
                if lose_every > 0 && n % lose_every == 0 {
                    continue;
                }
                let (k, body) = open(&p).unwrap();
                b.hear(k, body, now);
            }
            got.extend(b.messages());
            let mut to_a = vec![];
            b.pump(now, &mut |p| to_a.push(p));
            for p in to_a {
                n += 1;
                if lose_every > 0 && n % lose_every == 0 {
                    continue;
                }
                let (k, body) = open(&p).unwrap();
                a.hear(k, body, now);
            }
            if got.len() == msgs.len() && a.unacked.is_empty() {
                break;
            }
        }
        got
    }

    #[test]
    fn a_large_welcome_fits_the_receive_queue_between_polls() {
        let now = Instant::now();
        let (mut host, mut guest) = (Conn::new(now), Conn::new(now));
        let welcome = vec![7; 128 * 1024];
        host.queue(&welcome);
        // No time elapses for retransmits. Poll and acknowledge each flight.
        for _ in 0..4 {
            let mut bytes = 0;
            host.pump(now, &mut |packet| {
                bytes += packet.len();
                assert!(bytes <= 64 * 1024);
                let (kind, body) = open(&packet).unwrap();
                guest.hear(kind, body, now);
            });
            guest.pump(now, &mut |packet| {
                let (kind, body) = open(&packet).unwrap();
                host.hear(kind, body, now);
            });
        }
        assert_eq!(guest.messages(), [welcome]);
    }

    #[test]
    fn the_stream_arrives_whole_and_in_order_through_loss() {
        let msgs: Vec<Vec<u8>> = (0..40u32)
            .map(|i| {
                (0..(i * 997 % 5000) as usize)
                    .map(|j| (i as usize + j) as u8)
                    .collect()
            })
            .collect();
        assert_eq!(exchange(0, &msgs), msgs);
        assert_eq!(exchange(3, &msgs), msgs, "every third packet lost");
    }

    #[test]
    fn a_game_connects_over_the_loopback_and_both_ways_carry() {
        let mut server = UdpServer::bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let mut link = UdpLink::connect(server.local_addr().unwrap()).unwrap();
        let big: Vec<u8> = (0..20_000u32).map(|i| i as u8).collect();
        link.send(b"hello".to_vec());
        let (mut id, mut said, mut back) = (None, None, vec![]);
        for _ in 0..200 {
            for inc in server.poll() {
                match inc {
                    Incoming::Connected(c) => {
                        id = Some(c);
                        server.send(c, big.clone());
                        server.datagram(c, vec![7, 7]);
                    }
                    Incoming::Message(_, m) => said = Some(m),
                    Incoming::Gone(_) => panic!("gone"),
                }
            }
            back.extend(link.poll());
            if said.is_some() && back.iter().filter(|h| !matches!(h, Heard::Closed)).count() >= 2 {
                break;
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        assert!(id.is_some() && link.accepted());
        assert_eq!(said.as_deref(), Some(&b"hello"[..]));
        assert!(
            back.contains(&Heard::Reliable(big)),
            "20 KB in 19 chunks, whole"
        );
        assert!(back.contains(&Heard::Datagram(vec![7, 7])));
    }

    #[test]
    fn a_long_frame_while_loading_is_not_a_silent_host() {
        // Nobody answers here: a socket that never reads.
        let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut link = UdpLink::find("AB12", None, vec![silent.local_addr().unwrap()])
            .unwrap()
            .without_introducer("no network".into());
        // The first frame comes 40 s after the link was made, the next 40 s later.
        let mut now = Instant::now() + Duration::from_secs(40);
        link.knock(now);
        assert!(!link.closed && link.last_connect == Some(now), "it knocks first");
        now += Duration::from_secs(40);
        link.knock(now);
        assert!(!link.closed, "two long frames are not ten seconds of knocking");
        // A host that really is silent is given up after the usual wait.
        for _ in 0..100 {
            now += Duration::from_millis(100);
            link.knock(now);
        }
        assert!(link.closed);
        let why = link.why.unwrap();
        assert!(why.contains("did not answer") && why.contains("no network"), "{why}");
    }

    #[test]
    fn the_introducer_names_the_host_and_the_player_finds_it() {
        // gamehub's introducer, as a socket in the test.
        let intro = UdpSocket::bind("127.0.0.1:0").unwrap();
        intro.set_nonblocking(true).unwrap();
        let via = intro.local_addr().unwrap();
        let mut server = UdpServer::bind("127.0.0.1:0".parse().unwrap()).unwrap();
        server.introduce(via, "AB12").unwrap();
        // The player knows no address of the host's: only the introducer.
        let mut link = UdpLink::find("AB12", Some(via), vec![]).unwrap();
        link.send(b"hi".to_vec());
        let (mut host_at, mut buf, mut said) = (None, vec![0; 2048], None);
        for _ in 0..400 {
            let _ = server
                .poll()
                .into_iter()
                .map(|i| {
                    if let Incoming::Message(_, m) = i {
                        said = Some(m);
                    }
                })
                .count();
            while let Ok((n, from)) = intro.recv_from(&mut buf) {
                match (buf[2], &buf[3..n]) {
                    (introduce::REGISTER, b"AB12") => {
                        host_at = Some(from);
                        let seen = format!("{from}");
                        intro
                            .send_to(&[b"Si\x02".as_slice(), seen.as_bytes()].concat(), from)
                            .unwrap();
                    }
                    (introduce::JOIN, b"AB12") => {
                        let h = host_at.expect("the host registered first");
                        let to_player = format!("{h}");
                        let to_host = format!("{from}");
                        intro
                            .send_to(&[b"Si\x04".as_slice(), to_player.as_bytes()].concat(), from)
                            .unwrap();
                        intro
                            .send_to(&[b"Si\x04".as_slice(), to_host.as_bytes()].concat(), h)
                            .unwrap();
                    }
                    _ => panic!("unexpected packet to the introducer"),
                }
            }
            let _ = link.poll();
            if said.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_micros(300));
        }
        assert!(
            link.accepted(),
            "the player reached the host the introducer named"
        );
        assert_eq!(said.as_deref(), Some(&b"hi"[..]));
        assert_eq!(server.seen_at(), host_at);
    }
}
