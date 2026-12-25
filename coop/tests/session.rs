//! Co-op sessions with a toy game: a host and guests in one process over the in-memory relay,
//! and (ignored by default) the same over a real gamehub:
//!   GAMEHUB_TEST_URL=http://127.0.0.1:8490 GAMEHUB_TEST_APP=demo GAMEHUB_TEST_KEY=... \
//!     cargo test -p solvane_coop -- --include-ignored

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use solvane_coop::gamehub::{Client, Config, MemoryRelay, Transport};
use solvane_coop::{listings, Game, Guest, GuestEvent, Host, HostEvent, HostOptions, Seat};

// ---- a toy game: units with health, intents that hit them ----

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum Intent {
    Attack { target: u32 },
    Wave,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum Ev {
    Hit { by: Seat, target: u32, amount: i32 },
    Died { unit: u32 },
    Waved { by: Seat },
    Heated { by: f32 },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct World {
    hp: BTreeMap<u32, i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Character {
    name: String,
    level: u32,
    kills: u32,
}

// Events print and compare when the marker does (derives put their bounds on it).
#[derive(Debug, Clone, PartialEq)]
struct Toy;
impl Game for Toy {
    type Intent = Intent;
    type Event = Ev;
    type Snapshot = World;
    type Character = Character;
}

impl World {
    fn new() -> Self {
        World {
            hp: (1..=5).map(|id| (id, 30)).collect(),
        }
    }
    /// The host's one place where intents change the world.
    fn apply_intent(&mut self, seat: Seat, intent: &Intent) -> Vec<Ev> {
        match intent {
            Intent::Attack { target } => match self.hp.get(target) {
                Some(&hp) if hp > 0 => {
                    let amount = 10.min(hp);
                    let mut ev = vec![Ev::Hit {
                        by: seat,
                        target: *target,
                        amount,
                    }];
                    if hp - amount == 0 {
                        ev.push(Ev::Died { unit: *target });
                    }
                    self.apply_events(&ev);
                    ev
                }
                _ => Vec::new(),
            },
            Intent::Wave => vec![Ev::Waved { by: seat }],
        }
    }
    /// What a guest does with the event stream (and what the host's events did).
    fn apply_events(&mut self, events: &[Ev]) {
        for e in events {
            if let Ev::Hit { target, amount, .. } = e {
                *self.hp.get_mut(target).expect("unit") -= amount;
            }
        }
    }
}

fn rules_session() -> solvane_rules::world_rules::Session {
    solvane_rules::test_rules().session.clone()
}

fn options() -> HostOptions {
    let mut o = HostOptions::from_rules(&rules_session(), "0.030", "Suncoast Downs");
    o.host = "Host".into();
    o
}

fn hero(name: &str) -> Character {
    Character {
        name: name.into(),
        level: 7,
        kills: 0,
    }
}

/// A host game loop in miniature: poll, apply intents, publish the tick.
struct HostGame<T: Transport> {
    host: Host<Toy, T>,
    world: World,
    tick: u64,
    seen: Vec<HostEvent<Toy>>,
    /// The rules tick: 50 ms (20 Hz) over a real relay, every step in memory.
    tick_every: Duration,
    last_tick: Instant,
}

impl<T: Transport> HostGame<T> {
    fn new(host: Host<Toy, T>) -> Self {
        Self::ticking(host, Duration::ZERO)
    }
    fn ticking(host: Host<Toy, T>, tick_every: Duration) -> Self {
        HostGame {
            host,
            world: World::new(),
            tick: 0,
            seen: Vec::new(),
            tick_every,
            last_tick: Instant::now(),
        }
    }
    fn step(&mut self) {
        if self.last_tick.elapsed() < self.tick_every {
            return;
        }
        self.last_tick = Instant::now();
        let mut events = Vec::new();
        let mut need_snapshot = false;
        for e in self.host.poll() {
            match &e {
                HostEvent::Intent { seat, intent } => {
                    events.extend(self.world.apply_intent(*seat, intent))
                }
                HostEvent::NeedSnapshot => need_snapshot = true,
                _ => {}
            }
            self.seen.push(e);
        }
        self.tick += 1;
        self.host.publish(self.tick, &events).unwrap();
        // At the tick boundary: the snapshot holds this tick's events, the next tick does not.
        if need_snapshot {
            self.host.snapshot(self.tick, self.world.clone()).unwrap();
        }
    }
}

/// A guest game loop in miniature: a mirror of the world built from the snapshot and ticks.
struct GuestGame<T: Transport> {
    guest: Guest<Toy, T>,
    world: Option<World>,
    tick: u64,
    acked: u64,
    seen: Vec<GuestEvent<Toy>>,
}

impl<T: Transport> GuestGame<T> {
    fn new(guest: Guest<Toy, T>) -> Self {
        GuestGame {
            guest,
            world: None,
            tick: 0,
            acked: 0,
            seen: Vec::new(),
        }
    }
    fn step(&mut self) {
        for e in self.guest.poll() {
            match &e {
                GuestEvent::Snapshot { tick, snapshot } => {
                    self.world = Some(snapshot.clone());
                    self.tick = *tick;
                }
                GuestEvent::Tick {
                    tick,
                    events,
                    acked,
                } => {
                    assert_eq!(*tick, self.tick + 1, "ticks arrive in order, none missing");
                    self.tick = *tick;
                    self.world
                        .as_mut()
                        .expect("snapshot first")
                        .apply_events(events);
                    if let Some(a) = acked {
                        assert!(*a >= self.acked, "acks never go back");
                        self.acked = *a;
                    }
                }
                _ => {}
            }
            self.seen.push(e);
        }
    }
}

fn run<T: Transport>(
    host: &mut HostGame<T>,
    guests: &mut [&mut GuestGame<T>],
    until: impl Fn(&HostGame<T>, &[&mut GuestGame<T>]) -> bool,
) {
    let end = Instant::now() + Duration::from_secs(10);
    while !until(host, guests) {
        assert!(Instant::now() < end, "timed out; host saw {:?}", host.seen);
        host.step();
        for g in guests.iter_mut() {
            g.step();
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn code_of<T: Transport>(host: &mut HostGame<T>) -> String {
    run(host, &mut [], |h, _| h.host.code().is_some());
    host.host.code().unwrap().to_string()
}

/// The whole flow on any transport: open, join, intents, mirrored world, acks, character home,
/// closing warning, host gone.
fn session<T: Transport>(connect: &dyn Fn(&str) -> Client<T>, tick_every: Duration) {
    let mut host = HostGame::ticking(Host::open(connect("Host"), options()), tick_every);
    let code = code_of(&mut host);
    assert!(matches!(host.seen[0], HostEvent::Opened { .. }));

    let mut a = GuestGame::new(Guest::join(connect("Ann"), &code, "0.030", hero("Ann")));
    run(&mut host, &mut [&mut a], |_, g| {
        g[0].world.is_some() && g[0].guest.seat().is_some()
    });
    assert_eq!(a.guest.seat(), Some(Seat(1)));
    assert!(host.seen.iter().any(|e| *e
        == HostEvent::GuestJoined {
            seat: Seat(1),
            name: "Ann".into(),
            character: hero("Ann")
        }));

    // Intents: each comes out on the host with the guest's seat; the guest's mirror matches.
    for _ in 0..3 {
        a.guest.send_intent(&Intent::Attack { target: 2 }).unwrap();
    }
    let n = a.guest.send_intent(&Intent::Wave).unwrap();
    run(&mut host, &mut [&mut a], |_, g| g[0].acked == n);
    assert_eq!(
        a.world.as_ref(),
        Some(&host.world),
        "the guest's world follows the host's"
    );
    assert_eq!(host.world.hp[&2], 0);
    assert!(a.seen.iter().any(
        |e| matches!(e, GuestEvent::Tick { events, .. } if events.contains(&Ev::Died { unit: 2 }))
    ));

    // A guest may send an intent every frame: they go out in batches under the relay's rate
    // limit, and every one arrives, once, in order.
    let before = host.seen.len();
    let mut last = 0;
    for _ in 0..200 {
        last = a.guest.send_intent(&Intent::Wave).unwrap();
    }
    run(&mut host, &mut [&mut a], |_, g| g[0].acked == last);
    let waves = host.seen[before..]
        .iter()
        .filter(|e| {
            matches!(
                e,
                HostEvent::Intent {
                    seat: Seat(1),
                    intent: Intent::Wave
                }
            )
        })
        .count();
    assert_eq!(waves, 200);
    assert!(!a
        .guest
        .client()
        .closed()
        .is_some_and(|r| r.contains("rate")));

    // A second guest arrives late and catches up from a fresh snapshot.
    let mut b = GuestGame::new(Guest::join(connect("Bo"), &code, "0.030", hero("Bo")));
    run(&mut host, &mut [&mut a, &mut b], |_, g| {
        g[1].guest.seat().is_some() && g[1].world.is_some()
    });
    assert_eq!(b.guest.seat(), Some(Seat(2)));
    b.guest.send_intent(&Intent::Attack { target: 3 }).unwrap();
    a.guest.send_intent(&Intent::Attack { target: 3 }).unwrap();
    run(&mut host, &mut [&mut a, &mut b], |h, g| {
        h.world.hp[&3] == 10
            && g[0].world.as_ref() == Some(&h.world)
            && g[1].world.as_ref() == Some(&h.world)
    });
    assert_eq!(
        host.host.guests(),
        vec![(Seat(1), "Ann".into()), (Seat(2), "Bo".into())]
    );

    // What a character gains goes home with it.
    let grown = Character {
        kills: 1,
        ..hero("Ann")
    };
    host.host.send_character(Seat(1), &grown).unwrap();
    run(&mut host, &mut [&mut a, &mut b], |_, g| {
        g[0].seen.contains(&GuestEvent::Character(grown.clone()))
    });

    // Bo leaves; a new guest gets the freed seat.
    b.guest.leave();
    run(&mut host, &mut [&mut a], |h, _| {
        h.seen.contains(&HostEvent::GuestLeft { seat: Seat(2) })
    });
    let mut c = GuestGame::new(Guest::join(connect("Cy"), &code, "0.030", hero("Cy")));
    run(&mut host, &mut [&mut a, &mut c], |_, g| {
        g[1].guest.seat().is_some()
    });
    assert_eq!(c.guest.seat(), Some(Seat(2)));

    // A guest on another build is refused by the host.
    let mut old = GuestGame::new(Guest::join(connect("Old"), &code, "0.029", hero("Old")));
    run(&mut host, &mut [&mut old], |_, g| g[0].guest.is_over());
    assert!(
        matches!(&old.seen[..], [GuestEvent::Refused { reason }] if reason.contains("0.029")),
        "{:?}",
        old.seen
    );

    // The host quits: warning from session.json, then everyone goes home. No migration.
    let warning = host.host.close();
    assert_eq!(warning, rules_session().host_leaves.warning);
    run(&mut host, &mut [&mut a, &mut c], |_, g| {
        g.iter().all(|g| {
            g.seen
                .contains(&GuestEvent::HostClosing { seconds: warning })
        })
    });
    host.host.leave();
    run(&mut host, &mut [&mut a, &mut c], |_, g| {
        g.iter().all(|g| g.guest.is_over())
    });
    for g in [&a, &c] {
        assert_eq!(
            g.seen
                .iter()
                .filter(|e| matches!(e, GuestEvent::HostGone | GuestEvent::Lost { .. }))
                .count(),
            1
        );
        assert!(g.seen.contains(&GuestEvent::HostGone), "{:?}", g.seen);
    }
}

#[test]
#[ignore = "slow: 125 ms here, over the 100 ms fast-test limit"]
fn session_in_memory() {
    let relay = MemoryRelay::new();
    session(&|name| relay.connect(Some(name)), Duration::ZERO);
}

#[test]
fn the_party_is_capped_by_session_json() {
    let relay = MemoryRelay::new();
    let max = rules_session().party.max_players as usize;
    let mut host = HostGame::new(Host::open(relay.connect(Some("Host")), options()));
    let code = code_of(&mut host);
    let mut guests: Vec<GuestGame<_>> = (0..max)
        .map(|i| {
            GuestGame::new(Guest::join(
                relay.connect(Some("G")),
                &code,
                "0.030",
                hero(&format!("G{i}")),
            ))
        })
        .collect();
    let mut refs: Vec<&mut GuestGame<_>> = guests.iter_mut().collect();
    run(&mut host, &mut refs, |_, g| {
        g.iter()
            .all(|g| g.guest.seat().is_some() || g.guest.is_over())
    });
    let seated = guests.iter().filter(|g| g.guest.seat().is_some()).count();
    assert_eq!(seated, max - 1, "host + {} guests", max - 1);
    let refused = guests.iter().find(|g| g.guest.is_over()).unwrap();
    assert_eq!(
        refused.seen,
        vec![GuestEvent::Refused {
            reason: "room_full".into()
        }]
    );
}

#[test]
fn a_guest_resyncs_when_the_relay_history_is_cut() {
    // Small history: the relay asks the host for snapshots, and a late joiner starts from one.
    let relay = MemoryRelay::with_history_limit(8, 1 << 20);
    let mut host = HostGame::new(Host::open(relay.connect(Some("Host")), options()));
    let code = code_of(&mut host);
    let mut a = GuestGame::new(Guest::join(
        relay.connect(Some("Ann")),
        &code,
        "0.030",
        hero("Ann"),
    ));
    run(&mut host, &mut [&mut a], |_, g| g[0].world.is_some());
    for _ in 0..30 {
        a.guest.send_intent(&Intent::Wave).unwrap();
        host.step();
        a.step();
    }
    let snapshots = host
        .seen
        .iter()
        .filter(|e| **e == HostEvent::NeedSnapshot)
        .count();
    assert!(
        snapshots >= 3,
        "the relay asked for fresh snapshots ({snapshots})"
    );
    let mut b = GuestGame::new(Guest::join(
        relay.connect(Some("Bo")),
        &code,
        "0.030",
        hero("Bo"),
    ));
    a.guest.send_intent(&Intent::Attack { target: 1 }).unwrap();
    run(&mut host, &mut [&mut a, &mut b], |h, g| {
        h.world.hp[&1] == 20 && g.iter().all(|g| g.world.as_ref() == Some(&h.world))
    });
}

#[test]
fn a_guest_that_misses_a_tick_asks_for_a_snapshot() {
    let relay = MemoryRelay::new();
    let mut host = HostGame::new(Host::open(relay.connect(Some("Host")), options()));
    let code = code_of(&mut host);
    let mut a = GuestGame::new(Guest::join(
        relay.connect(Some("Ann")),
        &code,
        "0.030",
        hero("Ann"),
    ));
    run(&mut host, &mut [&mut a], |_, g| g[0].world.is_some());
    // As if the relay had dropped tick n+1: the guest skips n+2 and asks for a snapshot.
    host.tick += 1;
    host.step();
    a.step();
    let asked = host.seen.len();
    a.guest.send_intent(&Intent::Attack { target: 4 }).unwrap();
    run(&mut host, &mut [&mut a], |h, g| {
        h.world.hp[&4] == 20 && g[0].world.as_ref() == Some(&h.world)
    });
    assert!(host.seen[asked..].contains(&HostEvent::NeedSnapshot));
}

/// A number that is none goes out as `null` and does not read as a number.
#[test]
fn a_tick_a_guest_cannot_read_ends_its_session_and_says_why() {
    let relay = MemoryRelay::new();
    let mut host = HostGame::new(Host::open(relay.connect(Some("Host")), options()));
    let code = code_of(&mut host);
    let mut a = GuestGame::new(Guest::join(
        relay.connect(Some("Ann")),
        &code,
        "0.030",
        hero("Ann"),
    ));
    run(&mut host, &mut [&mut a], |_, g| g[0].world.is_some());
    host.tick += 1;
    host.host
        .publish(host.tick, &[Ev::Heated { by: f32::NAN }])
        .unwrap();
    run(
        &mut host,
        &mut [&mut a],
        |_, g| matches!(g[0].seen.last(), Some(GuestEvent::Lost { reason }) if reason.contains("tick")),
    );
}

#[test]
fn the_lobby_lists_solvane_worlds() {
    let relay = MemoryRelay::new();
    let mut host = HostGame::new(Host::open(relay.connect(Some("Host")), options()));
    code_of(&mut host);
    let mut other = relay.connect(Some("Other game"));
    other.create(solvane_coop::gamehub::RoomSpec::new("Tank duel"));
    let mut watcher = relay.connect(None);
    watcher.watch_lobby(true);
    watcher.poll();
    assert_eq!(watcher.lobby().len(), 2);
    let worlds = listings(watcher.lobby(), "0.030");
    assert_eq!(worlds.len(), 1);
    assert!(
        worlds[0].compatible
            && worlds[0].meta.world == "Suncoast Downs"
            && worlds[0].meta.open == 3
            && worlds[0].meta.host == "Host"
            && worlds[0].players == 1
            && worlds[0].max_players == 4
    );
    assert!(!listings(watcher.lobby(), "0.031")[0].compatible);
}

#[test]
#[ignore = "needs a gamehub: set GAMEHUB_TEST_URL, GAMEHUB_TEST_APP, GAMEHUB_TEST_KEY"]
fn session_over_a_real_gamehub() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"));
    let (url, app, key) = (
        var("GAMEHUB_TEST_URL"),
        var("GAMEHUB_TEST_APP"),
        var("GAMEHUB_TEST_KEY"),
    );
    let sim_hz = rules_session().net.sim_hz;
    session(
        &|name| Client::connect(&Config::new(&app).url(&url).key(&key).name(name)),
        Duration::from_secs_f32(1.0 / sim_hz),
    );
}
