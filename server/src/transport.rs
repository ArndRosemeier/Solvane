//! How bytes get between the server and its players. The server sees a
//! [`Transport`]; a client sees a [`Link`]. [`memory`] joins the two inside
//! one process (single player, tests); [`udp`] joins machines directly,
//! and changes nothing above it.

use crate::game::ClientId;

pub mod introduce;
pub mod udp;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// What the server hears.
#[derive(Clone, Debug, PartialEq)]
pub enum Incoming {
    Connected(ClientId),
    Message(ClientId, Vec<u8>),
    Gone(ClientId),
}

/// The server's side: every player.
pub trait Transport {
    /// What arrived since the last call, in order.
    fn poll(&mut self) -> Vec<Incoming>;
    /// Reliable and in order.
    fn send(&mut self, to: ClientId, bytes: Vec<u8>);
    /// May be lost; a later one makes an earlier one useless.
    fn datagram(&mut self, to: ClientId, bytes: Vec<u8>);
    /// Close a player's connection (refused, or left).
    fn close(&mut self, to: ClientId);
}

/// Any transport, chosen while the game runs (memory alone, the network
/// once a game is opened to others).
impl Transport for Box<dyn Transport> {
    fn poll(&mut self) -> Vec<Incoming> {
        (**self).poll()
    }
    fn send(&mut self, to: ClientId, bytes: Vec<u8>) {
        (**self).send(to, bytes);
    }
    fn datagram(&mut self, to: ClientId, bytes: Vec<u8>) {
        (**self).datagram(to, bytes);
    }
    fn close(&mut self, to: ClientId) {
        (**self).close(to);
    }
}

/// What a client hears.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    Reliable(Vec<u8>),
    Datagram(Vec<u8>),
    Closed,
}

/// A client's side: its connection to the server.
pub trait Link {
    /// Reliable and in order.
    fn send(&mut self, bytes: Vec<u8>);
    /// Sent once: it may be lost, or overtake another.
    fn datagram(&mut self, bytes: Vec<u8>);
    fn poll(&mut self) -> Vec<Heard>;
    /// After [`Heard::Closed`]: why, in words for the player, when the link knows.
    fn why_closed(&self) -> Option<String> {
        None
    }
}

/// Any link, chosen while the game runs.
impl Link for Box<dyn Link> {
    fn send(&mut self, bytes: Vec<u8>) {
        (**self).send(bytes);
    }
    fn datagram(&mut self, bytes: Vec<u8>) {
        (**self).datagram(bytes);
    }
    fn poll(&mut self) -> Vec<Heard> {
        (**self).poll()
    }
    fn why_closed(&self) -> Option<String> {
        (**self).why_closed()
    }
}

pub mod memory {
    //! Server and clients in one process, over channels (the server may run
    //! on its own thread). Counts the bytes each way, and can lose every
    //! n-th datagram to show that positions survive loss.

    use super::*;

    #[derive(Default)]
    struct Shared {
        next: u32,
        to_client: Vec<(ClientId, Sender<Heard>)>,
    }

    /// The server's end.
    pub struct ServerEnd {
        up: Receiver<Incoming>,
        up_tx: Sender<Incoming>,
        shared: Arc<Mutex<Shared>>,
        /// Lose every n-th datagram (None: lose none).
        pub lose_every: Option<u32>,
        sent: u32,
        /// Bytes sent to each player: (reliable, datagrams).
        pub bytes: std::collections::BTreeMap<ClientId, (u64, u64)>,
        /// The largest datagram sent.
        pub largest_datagram: usize,
    }

    /// A client's end.
    pub struct ClientEnd {
        pub id: ClientId,
        up: Sender<Incoming>,
        down: Receiver<Heard>,
    }

    /// A new in-process network: the server's end. Clients join with [`ServerEnd::connect`].
    pub fn network() -> ServerEnd {
        let (up_tx, up) = channel();
        ServerEnd {
            up,
            up_tx,
            shared: Arc::default(),
            lose_every: None,
            sent: 0,
            bytes: Default::default(),
            largest_datagram: 0,
        }
    }

    impl ServerEnd {
        /// A new player's end of the network.
        pub fn connect(&self) -> ClientEnd {
            let (tx, down) = channel();
            let mut s = self.shared.lock().expect("network lock");
            s.next += 1;
            let id = ClientId(s.next);
            s.to_client.push((id, tx));
            let _ = self.up_tx.send(Incoming::Connected(id));
            ClientEnd {
                id,
                up: self.up_tx.clone(),
                down,
            }
        }

        fn deliver(&mut self, to: ClientId, h: Heard) {
            let s = self.shared.lock().expect("network lock");
            if let Some((_, tx)) = s.to_client.iter().find(|(id, _)| *id == to) {
                let _ = tx.send(h);
            }
        }
    }

    impl Transport for ServerEnd {
        fn poll(&mut self) -> Vec<Incoming> {
            self.up.try_iter().collect()
        }
        fn send(&mut self, to: ClientId, bytes: Vec<u8>) {
            self.bytes.entry(to).or_default().0 += bytes.len() as u64;
            self.deliver(to, Heard::Reliable(bytes));
        }
        fn datagram(&mut self, to: ClientId, bytes: Vec<u8>) {
            self.bytes.entry(to).or_default().1 += bytes.len() as u64;
            self.largest_datagram = self.largest_datagram.max(bytes.len());
            self.sent += 1;
            if self.lose_every.is_some_and(|n| self.sent % n.max(1) == 0) {
                return;
            }
            self.deliver(to, Heard::Datagram(bytes));
        }
        fn close(&mut self, to: ClientId) {
            self.deliver(to, Heard::Closed);
            let mut s = self.shared.lock().expect("network lock");
            s.to_client.retain(|(id, _)| *id != to);
        }
    }

    impl Link for ClientEnd {
        fn send(&mut self, bytes: Vec<u8>) {
            let _ = self.up.send(Incoming::Message(self.id, bytes));
        }
        fn datagram(&mut self, bytes: Vec<u8>) {
            self.send(bytes);
        }
        fn poll(&mut self) -> Vec<Heard> {
            self.down.try_iter().collect()
        }
    }

    impl Drop for ClientEnd {
        fn drop(&mut self) {
            let _ = self.up.send(Incoming::Gone(self.id));
        }
    }
}
