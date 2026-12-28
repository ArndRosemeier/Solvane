//! The server with a small world and players in the same process: what each
//! player sees, what reaches whom, how close the shown world stays to the
//! true one, and how many bytes it takes.

mod toy;

use solvane_base::flat;
use solvane_server::transport::memory::{self, ClientEnd, ServerEnd};
use solvane_server::{Server, Settings, Standing, UnitId, View};
use toy::{Event, Intent, Toy, World};

const BUILD: &str = "0.630";

/// The world and the server that ticks it, as the game holds them.
struct Bench {
    sim: World,
    server: Server<World, ServerEnd>,
}

impl Bench {
    fn tick(&mut self) -> solvane_server::TickStats {
        self.server.tick(&mut self.sim)
    }
}

impl std::ops::Deref for Bench {
    type Target = Server<World, ServerEnd>;
    fn deref(&self) -> &Self::Target {
        &self.server
    }
}

impl std::ops::DerefMut for Bench {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.server
    }
}

fn server(world: World, players: usize) -> Bench {
    let mut s = Settings::new(BUILD);
    s.max_players = players;
    Bench {
        sim: world,
        server: Server::new(memory::network(), s),
    }
}

fn join(s: &Bench, name: &str) -> View<Toy, ClientEnd> {
    View::join(s.net.connect(), BUILD, name, name.to_string())
}

/// Ticks the server `n` times, the views taking in each tick.
fn run(s: &mut Bench, views: &mut [&mut View<Toy, ClientEnd>], n: usize) {
    let dt = 1.0 / s.settings().hz;
    for _ in 0..n {
        s.tick();
        for v in views.iter_mut() {
            v.poll(dt).expect("good data");
        }
    }
}

fn mine(v: &View<Toy, ClientEnd>) -> u32 {
    *v.private().expect("private data")
}

#[test]
fn a_player_sees_only_their_circle_and_units_come_and_go_with_it() {
    let mut s = server(World::new(300, 2000.0, 0.0, 7), 4);
    let mut a = join(&s, "Arn");
    run(&mut s, &mut [&mut a], 2);
    let Standing::In { client, .. } = a.standing else {
        panic!("{:?}", a.standing)
    };
    let me = a.you.expect("own unit");
    let far = s.settings().rates.far_m;
    let seen = |s: &Bench, a: &View<Toy, ClientEnd>| {
        let at = s.sim.viewer_pos(client);
        let should: Vec<UnitId> = s
            .sim
            .bodies
            .iter()
            .filter(|(_, b)| flat::dist(b.motion.pos, at) <= far)
            .map(|(u, _)| *u)
            .collect();
        let has: Vec<UnitId> = a.units().map(|(u, _)| u).collect();
        (should, has)
    };
    let (should, has) = seen(&s, &a);
    assert!(has.contains(&me) && should.len() > 10 && should.len() < 300);
    assert_eq!(should, has);
    // Across the map: the old units leave the view and the new ones enter.
    s.sim.put(client, [900.0, 0.0, 900.0]);
    run(&mut s, &mut [&mut a], 1);
    let (should, has) = seen(&s, &a);
    assert_eq!(should, has);
}

#[test]
fn events_state_and_private_data_reach_only_whom_they_concern() {
    let mut s = server(World::new(0, 10.0, 0.0, 1), 4);
    let (mut a, mut b, mut c) = (join(&s, "Arn"), join(&s, "Bea"), join(&s, "Cid"));
    run(&mut s, &mut [&mut a, &mut b, &mut c], 2);
    let Standing::In { client: cc, .. } = c.standing else {
        panic!()
    };
    s.sim.put(cc, [5000.0, 0.0, 0.0]);
    run(&mut s, &mut [&mut a, &mut b, &mut c], 1);
    for v in [&mut a, &mut b, &mut c] {
        v.take_events();
    }
    let bea = b.you.unwrap();
    a.act(Intent::Hit { unit: bea });
    run(&mut s, &mut [&mut a, &mut b, &mut c], 1);
    let hit = Event::Hit {
        unit: bea,
        amount: 7,
    };
    assert_eq!(a.take_events(), [hit]);
    assert_eq!(b.take_events(), [hit]);
    assert!(c.take_events().is_empty(), "Cid is far away");
    assert_eq!(a.unit(bea).unwrap().state.hp, 93);
    assert_eq!((mine(&a), mine(&b)), (11, 10));
    c.act(Intent::Ring);
    run(&mut s, &mut [&mut a, &mut b, &mut c], 1);
    assert_eq!(a.take_events(), [Event::Bell]);
    assert_eq!(
        (a.shared(), c.shared()),
        (Some(&1), Some(&1)),
        "shared by all, near or far"
    );
}

#[test]
fn another_version_a_full_world_and_a_refusal_say_why() {
    let mut s = server(World::new(0, 10.0, 0.0, 1), 1);
    let mut a = join(&s, "Arn");
    let mut old = View::<Toy, _>::join(s.net.connect(), "0.500", "Old", "Old".into());
    run(&mut s, &mut [&mut a, &mut old], 1);
    assert!(matches!(a.standing, Standing::In { .. }));
    assert!(
        matches!(&old.standing, Standing::Out(w) if w.contains("version 0.630")),
        "{:?}",
        old.standing
    );
    let mut late = join(&s, "Late");
    run(&mut s, &mut [&mut late], 1);
    assert!(matches!(&late.standing, Standing::Out(w) if w.contains("full")));
    let mut s = server(World::new(0, 10.0, 0.0, 1), 4);
    let mut banned = View::<Toy, _>::join(s.net.connect(), BUILD, "X", "banned".into());
    run(&mut s, &mut [&mut banned], 1);
    assert_eq!(banned.standing, Standing::Out("Not you.".into()));
    assert_eq!(s.sim.players.len(), 0);
}

#[test]
fn what_a_player_is_shown_stays_close_to_the_world_even_when_datagrams_are_lost() {
    let mut s = server(World::new(150, 600.0, 0.6, 3), 4);
    s.net.lose_every = Some(4);
    let mut a = join(&s, "Arn");
    run(&mut s, &mut [&mut a], 120);
    let rates = s.settings().rates;
    let at = s.sim.viewer_pos(a_client(&a));
    let mut near = 0;
    for (u, unit) in a.units() {
        let truth = s.sim.truth(u);
        let err = flat::dist(unit.motion.shown().0, truth.pos);
        let d = flat::dist(truth.pos, at);
        // Near units: within the drift allowance plus a fifth of a second at
        // a walk and an update lost; far ones twice that.
        let allowed = if d <= rates.near_m { 2.0 } else { 4.0 };
        assert!(
            err <= allowed,
            "unit {u:?} at {d:.0} m shown {err:.2} m off"
        );
        near += usize::from(d <= rates.near_m);
    }
    assert!(near > 3);
}

fn a_client(v: &View<Toy, ClientEnd>) -> solvane_server::ClientId {
    match v.standing {
        Standing::In { client, .. } => client,
        _ => panic!("not in"),
    }
}

#[test]
#[ignore = "slow: 100 to 180 ms on a cloud container (2026-12-20)"]
fn a_calm_world_costs_each_player_under_two_kilobytes_a_second() {
    // Four players spread over a 2 km square of 300 mobs, most of them
    // standing in their camps (a third of the time on the move), 5 s.
    let mut s = server(World::new(300, 2000.0, 0.33, 11), 4);
    let mut views: Vec<_> = (0..4).map(|i| join(&s, &format!("P{i}"))).collect();
    let mut refs: Vec<&mut View<Toy, ClientEnd>> = views.iter_mut().collect();
    run(&mut s, &mut refs, 1);
    for (i, v) in views.iter().enumerate() {
        let c = a_client(v);
        s.sim.put(c, [(i as f32 - 1.5) * 400.0, 0.0, 0.0]);
    }
    s.net.bytes.clear();
    let mut refs: Vec<&mut View<Toy, ClientEnd>> = views.iter_mut().collect();
    run(&mut s, &mut refs, 100);
    for (c, (r, d)) in &s.net.bytes {
        let per_s = (r + d) as f32 / 5.0;
        assert!(
            per_s < 2048.0,
            "{c:?}: {per_s:.0} B/s ({r} reliable, {d} datagrams)"
        );
    }
}

/// Measures bytes and tick time for many players. Slow: run by hand with
/// `cargo test -p solvane_server --release -- --ignored --nocapture`.
#[test]
#[ignore = "slow: a load table for 8 to 64 players"]
fn load_table() {
    // (players, share of mobs on the move, metres the players are spread over)
    let rows = [
        (8, 0.33, 3600.0),
        (16, 0.33, 3600.0),
        (32, 0.33, 3600.0),
        (64, 0.33, 3600.0),
        (32, 0.8, 3600.0),
        (256, 0.33, 3600.0),
        (64, 0.33, 100.0),
    ];
    for (players, busy, spread) in rows {
        let mut s = server(World::new(4000, 4000.0, busy, 5), players);
        let mut views: Vec<_> = (0..players).map(|i| join(&s, &format!("P{i}"))).collect();
        let mut refs: Vec<&mut View<Toy, ClientEnd>> = views.iter_mut().collect();
        run(&mut s, &mut refs, 1);
        let mut rng = solvane_base::rng::Rng::raw(players as u64);
        for v in &views {
            let pos = [(rng.f32() - 0.5) * spread, 0.0, (rng.f32() - 0.5) * spread];
            s.sim.put(a_client(v), pos);
        }
        s.net.bytes.clear();
        let t = std::time::Instant::now();
        let mut refs: Vec<&mut View<Toy, ClientEnd>> = views.iter_mut().collect();
        let dt = 1.0 / s.settings().hz;
        let mut tick_s = 0.0;
        for _ in 0..400 {
            let t0 = std::time::Instant::now();
            s.tick();
            tick_s += t0.elapsed().as_secs_f64();
            for v in refs.iter_mut() {
                v.poll(dt).unwrap();
            }
        }
        let total: u64 = s.net.bytes.values().map(|(r, d)| r + d).sum();
        println!(
            "{players:>3} players over {spread:>4} m, {:.0}% of mobs on the move: {:>5.0} B/s per player, {:.2} ms per tick (whole run {:.1} s)",
            busy * 100.0,
            total as f64 / 20.0 / players as f64,
            tick_s * 1000.0 / 400.0,
            t.elapsed().as_secs_f64()
        );
    }
}

#[test]
fn an_id_given_to_another_mob_shows_the_new_mob_not_the_old_one() {
    let mut s = server(World::new(1, 10.0, 0.0, 2), 4);
    let mut a = join(&s, "Arn");
    run(&mut s, &mut [&mut a], 2);
    let mob = *s.sim.bodies.keys().next().unwrap();
    s.sim.bodies.get_mut(&mob).unwrap().hp = 40;
    run(&mut s, &mut [&mut a], 1);
    assert_eq!(a.unit(mob).unwrap().state.hp, 40);
    // In one tick the camp sleeps and another wakes 30 m off with that id.
    s.sim.recycle(mob, "wolf", [30.0, 0.0, 0.0]);
    run(&mut s, &mut [&mut a], 1);
    let u = a.unit(mob).expect("the new mob is shown");
    assert_eq!(u.info.name, "wolf");
    assert_eq!(u.state.hp, 100);
    assert!(
        flat::dist(u.motion.shown().0, [30.0, 0.0, 0.0]) < 0.1,
        "no glide from the old place"
    );
}

#[test]
fn many_moving_units_go_in_datagrams_small_enough_to_cross_the_internet_whole() {
    // 400 mobs all walking within the circle: about 5 KB of positions a tick.
    let mut s = server(World::new(400, 500.0, 1.0, 9), 4);
    s.net.lose_every = Some(5);
    let mut a = join(&s, "Arn");
    run(&mut s, &mut [&mut a], 60);
    let largest = s.net.largest_datagram;
    assert!(
        largest > 600 && largest <= solvane_server::protocol::DATAGRAM_MAX,
        "{largest} bytes"
    );
    let at = s.sim.viewer_pos(a_client(&a));
    for (u, unit) in a.units() {
        let truth = s.sim.truth(u);
        if flat::dist(truth.pos, at) <= 120.0 {
            let err = flat::dist(unit.motion.shown().0, truth.pos);
            assert!(err <= 2.0, "unit {u:?} shown {err:.2} m off");
        }
    }
}

#[test]
fn a_player_plays_over_udp_on_the_loopback() {
    use solvane_server::transport::udp::{UdpLink, UdpServer};
    let mut sim = World::new(50, 300.0, 0.5, 4);
    let net = UdpServer::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let addr = net.local_addr().unwrap();
    let mut server: Server<World, UdpServer> = Server::new(net, Settings::new(BUILD));
    let link = UdpLink::connect(addr).unwrap();
    let mut a = View::<Toy, _>::join(link, BUILD, "Arn", "Arn".to_string());
    for _ in 0..300 {
        server.tick(&mut sim);
        a.poll(0.05).unwrap();
        if matches!(a.standing, Standing::In { .. }) && a.units().count() > 10 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_micros(300));
    }
    assert!(
        matches!(a.standing, Standing::In { .. }),
        "{:?}",
        a.standing
    );
    assert!(a.units().count() > 10, "the mobs in the circle arrived");
    let me = a.you.unwrap();
    let (mut up, mut down) = (vec![], vec![]);
    for _ in 0..300 {
        a.say(vec![3; 60]);
        server.say(UnitId(77), &[4]);
        std::thread::sleep(std::time::Duration::from_micros(300));
        up.extend(server.listen());
        a.poll(0.0).unwrap();
        down.extend(a.take_voices());
        if !up.is_empty() && !down.is_empty() {
            break;
        }
    }
    assert_eq!(up.first(), Some(&(me, vec![3; 60])));
    assert_eq!(down.first(), Some(&(UnitId(77), vec![4])));
}

/// Who a client heard since the last call, and the first byte of each piece.
fn heard(v: &mut View<Toy, ClientEnd>) -> Vec<(UnitId, u8)> {
    v.poll(0.0).expect("good data");
    v.take_voices()
        .into_iter()
        .map(|(u, p)| (u, p[0]))
        .collect()
}

#[test]
fn a_voice_reaches_everyone_else_at_once_and_never_its_speaker() {
    let mut s = server(World::new(0, 100.0, 0.0, 2), 4);
    let (mut a, mut b, mut c) = (join(&s, "Arn"), join(&s, "Bea"), join(&s, "Cid"));
    a.say(vec![9]);
    run(&mut s, &mut [&mut a, &mut b, &mut c], 2);
    let (arn, bea) = (a.you.unwrap(), b.you.unwrap());
    assert!(s.listen().is_empty(), "nobody speaks before they are in");
    // No tick passes: a voice does not wait for one, an intent does.
    a.say(vec![1; 80]);
    a.act(Intent::Hit { unit: bea });
    assert_eq!(s.listen(), vec![(arn, vec![1; 80])]);
    assert_eq!(heard(&mut a), vec![]);
    assert_eq!(heard(&mut b), vec![(arn, 1)]);
    assert_eq!(heard(&mut c), vec![(arn, 1)]);
    // The player at the server's own screen speaks to all.
    s.say(bea, &[2]);
    assert_eq!(
        (heard(&mut a), heard(&mut c)),
        (vec![(bea, 2)], vec![(bea, 2)])
    );
    let before = b.unit(bea).unwrap().state.hp;
    run(&mut s, &mut [&mut a, &mut b, &mut c], 1);
    assert!(
        b.unit(bea).unwrap().state.hp < before,
        "the intent waited for its tick"
    );
}

#[test]
fn a_player_who_floods_the_world_with_voice_is_cut_down_and_one_who_talks_is_not() {
    let mut s = server(World::new(0, 100.0, 0.0, 2), 4);
    let (mut a, mut b) = (join(&s, "Arn"), join(&s, "Bea"));
    run(&mut s, &mut [&mut a, &mut b], 2);
    // Fifty pieces a second, for ten seconds of ticks.
    let mut got = 0;
    for i in 0..500 {
        a.say(vec![1; 70]);
        if i % 5 == 0 {
            run(&mut s, &mut [&mut a, &mut b], 2);
            got += b.take_voices().len();
        }
    }
    run(&mut s, &mut [&mut a, &mut b], 1);
    assert_eq!(got + b.take_voices().len(), 500);
    for _ in 0..5000 {
        a.say(vec![1; 70]);
    }
    s.listen();
    assert!(heard(&mut b).len() <= 40);
}
