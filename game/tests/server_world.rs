//! The host as the world of the game server: a player joins with their
//! character over the server's own link, sees what is in their circle and
//! nothing beyond, and their intents reach the host.

use solvane_game::host::server::{Brought, HostWorld, SeatNet, Seats, Solvane};
use solvane_game::host::view::world_snap;
use solvane_game::host::{starting_inventory, Born, Host, OpenGround};
use solvane_game::intent::{Intent, PlayerId};
use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter};
use solvane_rules::Rules;
use solvane_server::transport::memory::{self, ClientEnd, ServerEnd};
use solvane_server::{Server, Settings, Standing, View};

const BUILD: &str = "test";

use solvane_rules::test_rules as rules;

fn recruit(r: &Rules, name: &str) -> CharacterSave {
    let (people, class) = ("human", "warrior");
    let mut c = r
        .new_character(
            &NewCharacter {
                name: name.into(),
                people: people.into(),
                class: class.into(),
                deity: r.deities_of(people, class).unwrap()[0].clone(),
                look: Look {
                    body: Body::M,
                    height_m: 1.8,
                    face_seed: 1,
                    persona: Default::default(),
                    face: Default::default(),
                    skin_tone: 0.0,
                    hair: String::new(),
                    beard: String::new(),
                    hair_colour: Some(engine::srgb::Srgb([0x5a, 0x3c, 0x26])),
                    skin_colour: None,
                    brows: String::new(),
                    complexion: String::new(),
                    eye_colour: Some(engine::srgb::Srgb([0x4a, 0x6b, 0x8a])),
                },
                world: "Veridia".into(),
                seed: 3,
            },
            "test",
            0,
        )
        .unwrap();
    c.level = 10;
    c.inventory = starting_inventory(r, class, c.level, PlayerId(1), 3).unwrap();
    c
}

struct Bench {
    host: Host,
    seats: Seats,
    server: Server<Solvane, ServerEnd>,
}

impl Bench {
    fn new() -> Self {
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        host.enable_net_events();
        Bench {
            host,
            seats: Seats::default(),
            server: Server::new(memory::network(), Settings::new(BUILD)),
        }
    }

    fn run(&mut self, views: &mut [&mut View<Solvane, ClientEnd>], ticks: usize) {
        let arrive = |_: &Host, _: PlayerId, _: &solvane_rules::save::CharacterSave| ([0.0, 0.0, 5.0], 0.0);
        for _ in 0..ticks {
            let mut world = HostWorld {
                host: &mut self.host,
                seats: &mut self.seats,
                clock_s: 3600.0,
                arrive: &arrive,
                mover: None,
                server_tick: self.server.tick_count() + 1,
            };
            self.server.tick(&mut world);
            for v in views.iter_mut() {
                v.poll(0.05).expect("good data");
            }
        }
    }
}

fn id(u: usize) -> solvane_server::UnitId {
    solvane_server::UnitId(u as u32)
}

#[test]
fn a_player_joins_sees_the_mob_near_them_and_not_the_one_far_away() {
    let mut b = Bench::new();
    let near = b
        .host
        .spawn_mob("redjaw_guard", 10, [20.0, 0.0, 0.0], 270.0, 0, 0)
        .unwrap();
    let far = b
        .host
        .spawn_mob("redjaw_guard", 10, [2000.0, 0.0, 0.0], 270.0, 0, 0)
        .unwrap();
    let mut v = View::<Solvane, _>::join(
        b.server.net.connect(),
        BUILD,
        "Bea",
        Brought(recruit(rules(), "Bea")),
    );
    b.run(&mut [&mut v], 3);
    assert!(
        matches!(v.standing, Standing::In { .. }),
        "{:?}",
        v.standing
    );
    assert_eq!(v.private(), Some(&SeatNet(PlayerId(1))));
    let bea = b
        .host
        .player(PlayerId(1))
        .expect("Bea plays in the host's world");
    assert_eq!(bea.name, "Bea");
    match &v.unit(id(near)).expect("the near mob is in sight").info {
        Born::Mob { mob } => assert_eq!(mob.creature, "redjaw_guard"),
        other => panic!("{other:?}"),
    }
    assert!(v.unit(id(far)).is_none(), "2 km away is out of the circle");
    assert!(v.shared().is_some());

    // Her intent reaches the host: she targets the mob.
    v.act(Intent::Target(Some(near as u32)));
    b.run(&mut [&mut v], 2);
    let mine = b.host.player(PlayerId(1)).unwrap().unit;
    assert_eq!(b.host.fight().unit(mine).target(), Some(near));
    assert_eq!(
        v.unit(id(mine)).expect("her own unit").state.fight.target,
        Some(near),
        "and her screen hears it back"
    );
}

/// One frame of a guest's copy: what changed in the view, applied.
fn mirror_frame(copy: &mut Host, v: &mut View<Solvane, ClientEnd>) {
    let changes = v.take_changes();
    let events = v.take_events();
    copy.apply_view(v, &changes, events, true, PlayerId(1))
        .expect("the copy takes the view");
}

#[test]
fn a_guest_keeps_a_copy_of_what_is_in_sight_as_it_comes_and_goes() {
    let mut b = Bench::new();
    let near = b
        .host
        .spawn_mob("redjaw_guard", 10, [20.0, 0.0, 0.0], 270.0, 0, 0)
        .unwrap();
    let far = b
        .host
        .spawn_mob("redjaw_guard", 12, [2000.0, 0.0, 0.0], 270.0, 0, 0)
        .unwrap();
    let mut v = View::<Solvane, _>::join(
        b.server.net.connect(),
        BUILD,
        "Bea",
        Brought(recruit(rules(), "Bea")),
    );
    b.run(&mut [&mut v], 3);
    let snap = world_snap(&v).expect("in the world, with her unit in sight");
    let mut copy = Host::from_snapshot(
        rules(),
        OpenGround,
        "Downs",
        vec![],
        None,
        &snap,
        PlayerId(1),
    )
    .expect("a copy from what she sees");
    v.take_changes();
    v.take_events();
    assert!(copy.is_mirror());
    assert_eq!(copy.mob(near).map(|m| m.level), Some(10));
    assert!(copy.mob(far).is_none(), "out of sight: a parked slot");

    // A mob that wakes beside her is made in her copy.
    let woke = b
        .host
        .spawn_mob("redjaw_guard", 11, [-15.0, 0.0, 4.0], 90.0, 0, 0)
        .unwrap();
    b.run(&mut [&mut v], 2);
    mirror_frame(&mut copy, &mut v);
    assert_eq!(copy.mob(woke).map(|m| m.level), Some(11));

    // Her target, set on the host, reaches her copy.
    v.act(Intent::Target(Some(near as u32)));
    b.run(&mut [&mut v], 2);
    mirror_frame(&mut copy, &mut v);
    let mine = copy.player(PlayerId(1)).expect("she is in her copy").unit;
    assert_eq!(copy.fight().unit(mine).target(), Some(near));

    // She walks two kilometres east: the near mobs go, the far one comes.
    v.act(Intent::Moved {
        feet: [1990.0, 0.0, 0.0],
        velocity: [0.0; 3],
        grounded: true,
        yaw_deg: 90.0,
        swimming: false,
        under: false,
        climb: Default::default(),
    });
    b.run(&mut [&mut v], 3);
    mirror_frame(&mut copy, &mut v);
    assert!(copy.mob(near).is_none() && copy.mob(woke).is_none());
    assert_eq!(copy.mob(far).map(|m| m.level), Some(12));
    assert_eq!(copy.mob(far).map(|m| m.feet[0].round()), Some(2000.0));
}

use solvane_game::coop::{memory_hub, HubConfig, Notice, Relay};
use solvane_game::direct::DirectGuest;
use solvane_game::game_server::GameServer;
use solvane_server::transport::udp::UdpLink;

fn listen(host: &mut Host) -> (GameServer, Relay) {
    let relay = Relay::new();
    let cfg = HubConfig {
        url: String::new(),
        app: "solvane".into(),
        key: "k".into(),
        introducer: String::new(),
        game_port: 0,
    };
    let options = solvane_coop::HostOptions {
        room_name: "Arn's game".into(),
        public: true,
        max_players: 4,
        leave_warning: 10.0,
        build: BUILD.into(),
        world: "Veridia".into(),
        host: "Arn".into(),
    };
    let mut server = GameServer::new(BUILD, 4);
    server
        .open(host, &cfg, memory_hub(&relay, "Arn"), options)
        .expect("the world opens to others");
    (server, relay)
}

fn connect(server: &GameServer) -> DirectGuest {
    let port = server.port().expect("listening");
    let link = UdpLink::connect(([127, 0, 0, 1], port).into()).unwrap();
    DirectGuest::over(Box::new(link), BUILD, recruit(rules(), "Bea"))
}

#[test]
fn a_friend_joins_a_hosted_game_over_udp_and_gets_a_copy_of_the_world() {
    let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
    host.join("Arn", [0.0, 0.0, 0.0], 0.0);
    let near = host
        .spawn_mob("redjaw_guard", 10, [20.0, 0.0, 0.0], 270.0, 0, 0)
        .unwrap();
    let (mut server, _relay) = listen(&mut host);
    let mut guest = connect(&server);
    let mut copy = Host::new(rules(), OpenGround, "Joining", vec![]);
    let (mut news, mut seen) = (vec![], vec![]);
    for _ in 0..300 {
        server.tick(&mut host, 3600.0);
        news.extend(server.take_notices());
        seen.extend(guest.poll(&mut copy, |snap, me| {
            Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, snap, me)
        }));
        if copy.is_mirror() && news.iter().any(|n| matches!(n, Notice::Opened { .. })) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_micros(300));
    }
    assert!(
        seen.contains(&Notice::Welcome { who: PlayerId(1) }),
        "{seen:?}"
    );
    assert!(news
        .iter()
        .any(|n| matches!(n, Notice::Joined { name, .. } if name == "Bea")));
    assert!(
        news.iter().any(|n| matches!(n, Notice::Opened { .. })),
        "listed: {news:?}"
    );
    assert!(
        copy.mob(near).is_some(),
        "the mob beside the host is in her copy"
    );
    assert!(copy.player(PlayerId(0)).is_some(), "and so is the host");
    assert_eq!(server.guests(), 1);
}

/// Ticks the host and its guests over UDP until `done`, a second at most. Why each
/// guest that is out went out, else None.
fn play_until(server: &mut GameServer, host: &mut Host, guests: &mut [(DirectGuest, Host)], done: impl Fn(&GameServer, &[Option<String>]) -> bool) -> Vec<Option<String>> {
    let mut out = vec![None; guests.len()];
    for _ in 0..2000 {
        server.tick(host, 3600.0);
        for ((g, copy), why) in guests.iter_mut().zip(&mut out) {
            for n in g.poll(copy, |snap, me| Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, snap, me)) {
                if let Notice::Over { reason } = n {
                    *why = Some(reason);
                }
            }
        }
        if done(server, &out) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_micros(300));
    }
    out
}

/// A friend's game of another version hears which one it needs, and a world that is
/// full (the host and three friends) says so; whoever is in stays in.
#[test]
fn another_version_and_a_fifth_player_are_told_why_they_cannot_join() {
    let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
    host.join("Arn", [0.0, 0.0, 0.0], 0.0);
    let (mut server, _relay) = listen(&mut host);
    let joining = || Host::new(rules(), OpenGround, "Joining", vec![]);
    let port = server.port().expect("listening");
    let link = UdpLink::connect(([127, 0, 0, 1], port).into()).unwrap();
    let old = DirectGuest::over(Box::new(link), "0.001", recruit(rules(), "Old"));
    let mut guests = vec![(old, joining())];
    let out = play_until(&mut server, &mut host, &mut guests, |_, out| out[0].is_some());
    assert_eq!(out[0].as_deref(), Some("This world runs version test; your game is version 0.001."));
    assert_eq!(server.guests(), 0);

    let mut guests: Vec<_> = (0..3).map(|_| (connect(&server), joining())).collect();
    let out = play_until(&mut server, &mut host, &mut guests, |s, _| s.guests() == 3);
    assert_eq!((server.guests(), out), (3, vec![None; 3]));
    guests.push((connect(&server), joining()));
    let out = play_until(&mut server, &mut host, &mut guests, |_, out| out[3].is_some());
    assert_eq!(out, [None, None, None, Some("This world is full.".to_string())]);
    assert_eq!(server.guests(), 3);

    // One goes home: there is room again.
    guests.truncate(3);
    guests[1].0.leave();
    guests.remove(1);
    play_until(&mut server, &mut host, &mut guests, |s, _| s.guests() == 2);
    guests.push((connect(&server), joining()));
    let out = play_until(&mut server, &mut host, &mut guests, |s, _| s.guests() == 3);
    assert_eq!((server.guests(), out), (3, vec![None; 3]));
}

/// Party chat over a real connection: what is typed and what is said, both ways.
#[test]
fn friends_hear_and_read_each_other_over_udp() {
    use solvane_game::host::Event;
    use solvane_voice::{Listener, Speaker, Talk, RATE};
    let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
    host.join("Arn", [0.0, 0.0, 0.0], 0.0);
    let (mut server, _relay) = listen(&mut host);
    let mut guest = connect(&server);
    let mut copy = Host::new(rules(), OpenGround, "Joining", vec![]);
    let make = |snap: &_, me| Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, snap, me);
    let mut turn = |server: &mut GameServer, host: &mut Host, guest: &mut DirectGuest| {
        server.tick(host, 3600.0);
        guest.poll(&mut copy, make);
        std::thread::sleep(std::time::Duration::from_micros(300));
        let read = |e: &solvane_game::host::Stamped| match &e.event {
            Event::PartyChat { name, text, .. } => Some(format!("{name}: {text}")),
            _ => None,
        };
        let at_hers: Vec<_> = copy.take_events().iter().filter_map(read).collect();
        let at_his: Vec<_> = host.take_events().iter().filter_map(read).collect();
        (at_his, at_hers, copy.is_mirror())
    };
    for _ in 0..300 {
        if turn(&mut server, &mut host, &mut guest).2 {
            break;
        }
    }
    let arn = host.player(PlayerId(0)).unwrap().unit;
    let bea = host.player(PlayerId(1)).expect("she is in").unit;

    // Typed: each reads both lines.
    host.apply_intent(PlayerId(0), Intent::PartyChat("Over here".into()));
    guest.act(&mut Host::new(rules(), OpenGround, "Hers", vec![]), Intent::PartyChat("Coming".into()));
    let (mut his, mut hers) = (vec![], vec![]);
    for _ in 0..40 {
        let (a, b, _) = turn(&mut server, &mut host, &mut guest);
        his.extend(a);
        hers.extend(b);
        if his.len() == 2 && hers.len() == 2 {
            break;
        }
    }
    let both = ["Bea: Coming", "Arn: Over here"];
    for lines in [&his, &hers] {
        assert!(lines.len() == 2 && both.iter().all(|l| lines.iter().any(|m| m == l)), "{lines:?}");
    }

    // Said: a buzz, held key, a fifth of a second. No tick runs meanwhile.
    let buzz: Vec<f32> = (0..RATE / 5).map(|i| ((i as f32 * 0.02).sin() + (i as f32 * 0.06).sin()) * 0.1).collect();
    let mut pieces = vec![];
    Speaker::new(1).unwrap().hear(&buzz, Talk::Held, |p| pieces.push(p.to_vec())).unwrap();
    let (mut at_his, mut at_hers) = (vec![], vec![]);
    for piece in &pieces {
        guest.say(piece.clone());
        server.say(arn, piece);
    }
    for _ in 0..40 {
        // (Her link sends and hears when it is polled.)
        guest.poll(&mut copy, make);
        at_his.extend(server.listen());
        at_hers.extend(guest.take_voices());
        if at_his.len() == pieces.len() && at_hers.len() == pieces.len() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_micros(300));
    }
    for (heard, speaker) in [(at_his, bea), (at_hers, arn)] {
        assert!(heard.iter().all(|(unit, _)| *unit == speaker));
        let mut ear = Listener::new().unwrap();
        heard.iter().for_each(|(_, piece)| ear.take(piece));
        let mut sound = vec![0.0; RATE as usize / 5];
        ear.fill(&mut sound);
        assert!(sound.iter().any(|s| s.abs() > 0.02), "{} pieces of {}", heard.len(), pieces.len());
    }
}

/// The standalone server (`solvane-server`): no player at a screen, a player
/// joins over UDP and stands where the arrival says, and the server's own
/// mover walks the mob that comes for them on the ground it is given.
#[test]
fn a_player_joins_a_standalone_server_and_its_mobs_walk_on_the_ground() {
    use solvane_game::coop::{memory_hub, HubConfig, Notice, Relay};
    use solvane_game::direct::DirectGuest;
    use solvane_game::game_server::GameServer;
    use solvane_game::standalone::ServerLoop;
    use solvane_server::transport::udp::UdpLink;

    let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
    let mob = host
        .spawn_mob("redjaw_guard", 10, [40.0, 0.0, 6.0], 270.0, 0, 0)
        .unwrap();
    host.set_xp_rate(solvane_rules::XpRate::Fast.times()); // `--xp 1.5`
    let relay = Relay::new();
    let cfg = HubConfig {
        url: String::new(),
        app: "solvane".into(),
        key: "k".into(),
        introducer: String::new(),
        game_port: 0,
    };
    let options = solvane_coop::HostOptions {
        room_name: "Downs server".into(),
        public: true,
        max_players: 4,
        leave_warning: 10.0,
        build: BUILD.into(),
        world: "Veridia".into(),
        host: "a server".into(),
    };
    let mut server = GameServer::new(BUILD, 4).standalone();
    server
        .open(&mut host, &cfg, memory_hub(&relay, "Downs server"), options)
        .expect("the server opens to players");
    let port = server.port().expect("listening");
    let mut world = ServerLoop {
        host,
        server,
        overland: None,
        // The land here stands two metres up.
        ground: Box::new(|_, _| solvane_rules::fight::Depths::dry(2.0)),
        arrive: Box::new(|_, _, _| ([30.0, 2.0, 6.0], 90.0)),
        clock_s: 3600.0,
        sky_speed: 1.0,
        keep: None,
    };
    let link = UdpLink::connect(([127, 0, 0, 1], port).into()).unwrap();
    let mut guest = DirectGuest::over(Box::new(link), BUILD, recruit(rules(), "Bea"));
    let mut copy = Host::new(rules(), OpenGround, "Joining", vec![]);
    let (mut news, mut seen) = (vec![], vec![]);
    for _ in 0..400 {
        news.extend(world.tick().unwrap());
        seen.extend(guest.poll(&mut copy, |snap, me| {
            Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, snap, me)
        }));
        if copy.is_mirror() && world.host.mob(mob).is_some_and(|m| m.feet[1] == 2.0) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_micros(300));
    }
    assert!(
        seen.contains(&Notice::Welcome { who: PlayerId(1) }),
        "{seen:?}"
    );
    assert!(news
        .iter()
        .any(|n| matches!(n, Notice::Joined { name, .. } if name == "Bea")));
    let bea = world.host.player(PlayerId(1)).expect("Bea is in the world");
    assert_eq!(bea.feet, [30.0, 2.0, 6.0], "she stands where the arrival said");
    assert!(world.host.player(PlayerId(0)).is_none(), "nobody plays at a screen");
    assert!(copy.player(PlayerId(0)).is_none());
    let m = world.host.mob(mob).unwrap();
    assert!(
        m.feet[1] == 2.0 && m.feet[0] < 40.0,
        "the guard walks towards her on the ground: {:?}",
        m.feet
    );
    assert_eq!(world.players(), vec!["Bea".to_string()]);
    assert_eq!(copy.xp_rate(), 1.5, "her screen knows the server's XP rate");
}

#[test]
#[ignore = "real UDP, two joins, missed polls and disconnect during a hoist hold"]
fn bel_khaz_udp() {
    use solvane_areas::dungeon::Warren;
    use solvane_game::dungeon::{hoist::Shaft, DungeonLooks};
    use solvane_game::host::Publisher;
    let data = solvane_game::game_root().join("../data");
    let id = "sunken_forge_of_bel_khaz";
    let w = Warren::load(&data.join("dungeons"), id).unwrap();
    let look = DungeonLooks::load(&data.join("looks/dungeons"), id).unwrap();
    let drive = look.hoist.as_ref().unwrap();
    let site = Shaft::new(&w, &look).unwrap();
    let mut host = Host::new(rules(), OpenGround, "Forge", vec![]);
    site.register(&mut host);
    let who = host.join("Arn", [9766., 129., -145.], 0.);
    let (mut server, _relay) = listen(&mut host);
    let mut guest = connect(&server);
    let mut copy = Host::new(rules(), OpenGround, "Joining", vec![]);
    let mirror = |snap: &solvane_game::host::WorldSnap, me| {
        Host::from_snapshot(rules(), OpenGround, "Forge", vec![], None, snap, me)
    };
    let mut net = Publisher::new();
    for frame in 0..250 {
        server.tick(&mut host, 3600.);
        if frame % 4 == 0 {
            guest.poll(&mut copy, mirror);
        }
        if copy.is_mirror() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_micros(300));
    }
    assert!(copy.is_mirror());
    let visitor = guest.me().unwrap();
    let q = [9769.3, 129., -145.09];
    host.put_player(visitor, q, 0.);
    let t = host.tick_count();
    for _ in t..180 {
        server.tick(&mut host, 3600.);
        if host.tick_count() % 4 == 0 {
            guest.poll(&mut copy, mirror);
        }
    }
    let before = net.snapshot(&host, 0.).hoist_runs;
    assert_eq!(before.len(), 1);
    // A held gate is a safe place to disconnect. Departure must resume.
    guest.leave();
    for _ in 0..40 {
        server.tick(&mut host, 3600.);
        if server.guests() == 0 {
            break;
        }
    }
    assert_eq!(server.guests(), 0);
    for _ in 0..80 {
        server.tick(&mut host, 3600.);
    }
    let after = net.snapshot(&host, 0.).hoist_runs;
    assert_ne!(before, after);
    let elapsed = after[0].elapsed(host.tick_count());
    let deck = (site.origin + drive.sample(elapsed).at(0)).to_array();
    assert!(deck[1] < 128. && deck[1] > 114.);
    host.put_player(who, deck, 0.);
    let mut late = connect(&server);
    let mut copy = Host::new(rules(), OpenGround, "Joining", vec![]);
    for _ in 0..100 {
        server.tick(&mut host, 3600.);
        late.poll(&mut copy, mirror);
        if copy.is_mirror() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_micros(300));
    }
    assert!(copy.is_mirror());
    let p = host.player(late.me().unwrap()).unwrap();
    assert_eq!(p.feet, [9729., 129., -140.]);
    let current =
        (site.origin + drive.sample(after[0].elapsed(copy.tick_count())).at(0)).to_array();
    assert!(copy.fight().passages().covers(current));
}
