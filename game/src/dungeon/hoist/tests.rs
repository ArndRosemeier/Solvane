use super::*;
use solvane_areas::dungeon::Warren;
const ID: &str = "sunken_forge_of_bel_khaz";
fn setup() -> Shaft {
    let data = crate::game_root().join("../data");
    let w = Warren::load(&data.join("dungeons"), ID).unwrap();
    let look = crate::dungeon::DungeonLooks::load(&data.join("looks/dungeons"), ID).unwrap();
    Shaft::new(&w, &look).unwrap()
}
#[test]
fn aligned_on_both_runs_and_clear_on_bends() {
    let shaft = setup();
    let d = &shaft.drive;
    for k in 0..CAGES {
        let phase = d.sample(k as f32 * d.period() + d.cycle.gate_s + 1.);
        assert_eq!(phase.lift, 1.);
        for level in LEVELS {
            for z in [-R, R] {
                assert_eq!(
                    (0..CAGES)
                        .filter(|i| phase.at(*i).distance(v(0., level, z)) < 0.001)
                        .count(),
                    1
                );
            }
        }
    }
    for i in 0..(LOOP * 10.) as usize {
        let a = path(i as f32 / 10.);
        let b = path(i as f32 / 10. + PITCH);
        assert!((a.z - b.z).abs() > 4.5 || (a.y - b.y).abs() > 6.);
    }
    assert!(2. * d.period() < 30.);
}
#[test]
#[ignore = "slow: build Veridia and survey the Ironspine excavation"]
fn ironspine() {
    let c = crate::land::game_continent(
        &crate::game_root().join("../data"),
        crate::land::game_area().unwrap(),
        8.,
    )
    .unwrap();
    let w = c.dungeons.iter().find(|w| w.id() == ID).unwrap();
    let issues = w.problems(|x, z| c.height(x, z));
    assert!(issues.is_empty(), "{issues:?}");
    let o = setup().origin;
    for x in -38..=-5 {
        for z in [-1., 0., 1.] {
            for y in [0.7, 2.4] {
                let p = o + v(x as f32, y, z);
                assert!(w.open(p.to_array()) > 0.15, "rock in the approach {p:?}");
            }
        }
    }
    for pair in (-25..3)
        .map(|i| c.height(w.file().site.yard.at[0] + i as f32, o.z))
        .collect::<Vec<_>>()
        .windows(2)
    {
        assert!((pair[0] - pair[1]).abs() < 0.7, "steep approach {pair:?}");
    }
}
fn rider(world: &mut World, p: Vec3) -> EntityId {
    let id = world.spawn_pivot(place(p + Y * 0.06));
    world.add_character(id, Character::default()).unwrap();
    for _ in 0..40 {
        world.tick_physics(1. / 60.);
    }
    id
}
#[test]
#[ignore = "slow: physical rider through a complete circuit of the installed machine"]
fn round_trip() {
    let mut site = setup();
    let mut w = World::new();
    site.draw_now(&mut w).unwrap();
    let r = rider(&mut w, site.origin + path(0.));
    let deck = w.character_platform(r).unwrap();
    let mut peak = 0f32;
    for _ in 0..(CAGES as f32 * site.drive.period() * 60.) as usize {
        site.advance(&mut w, 1. / 60., false).unwrap();
        w.tick_physics(1. / 60.);
        let c = w.character(r).unwrap();
        let delta = c.feet - site.origin - site.drive.sample(site.elapsed).at(0);
        peak = peak.max(delta.length());
        assert!(
            delta.length() < 0.1 && c.grounded && w.character_platform(r) == Some(deck),
            "lost support at {}s {delta:?} {:?}",
            site.elapsed,
            c.feet
        );
    }
    println!("max difference to chain {peak} m");
    site.active.take().unwrap().remove(&mut w);
    assert!(!w.has_body(deck));
}
#[test]
#[ignore = "slow: walk on, hold the gate, descend and walk off"]
fn boarding() {
    let mut site = setup();
    let mut w = World::new();
    site.draw_now(&mut w).unwrap();
    let r = rider(&mut w, site.origin + v(-5., 0., -R));
    for i in 0..1200 {
        let p = w.character(r).unwrap().feet - site.origin;
        let speed = match i {
            90..=134 => 3.,
            500..=553 => 3.,
            1010..=1120 => -3.,
            _ => 0.,
        };
        w.walk(r, v(speed, 0., 0.)).unwrap();
        site.advance(&mut w, 1. / 60., crossing(p)).unwrap();
        w.tick_physics(1. / 60.);
        if i == 490 {
            assert!(
                crossing(p) && site.drive.sample(site.elapsed).lift > 0.99,
                "{p:?} {}",
                site.elapsed
            );
        }
        if i == 690 {
            assert!(w.character_platform(r).is_some(), "{p:?}");
        }
    }
    let p = w.character(r).unwrap().feet - site.origin;
    assert!((p.y + PITCH).abs() < 0.12 && p.x < -4., "{p:?}");
}

#[test]
#[ignore = "slow: cross the workers' stair with the hoist disabled"]
fn dry_route() {
    let mut site = setup();
    site.drive.cycle.enabled = false;
    let mut w = World::new();
    site.draw_now(&mut w).unwrap();
    let r = rider(&mut w, site.origin + v(-16., 0., 4.));
    let route = [(-16., 10.), (15., 10.), (15., 14.), (-16., 14.), (-16., 5.)];
    for (x, z) in route
        .into_iter()
        .chain(route.into_iter().rev())
        .chain([(-16., 4.)])
    {
        let target = v(x, 0., z);
        for i in 0..800 {
            let p = w.character(r).unwrap().feet - site.origin;
            let d = target - p.with_y(0.);
            if d.length() < 0.12 {
                break;
            }
            assert!(i < 799, "blocked {p:?} heading for {target:?}");
            w.walk(r, d.normalize() * 3.5).unwrap();
            w.tick_physics(1. / 60.);
        }
        let p = w.character(r).unwrap().feet - site.origin;
        if z == 5. {
            assert!((p.y + PITCH).abs() < 0.15, "{p:?}");
        }
    }
    assert!((w.character(r).unwrap().feet.y - site.origin.y).abs() < 0.15);
}

#[test]
#[ignore = "slow: load host rules and mirror a late join, hold, release and retirement"]
fn shared_brake() {
    use crate::host::{Motion, OpenGround, Publisher};
    let site = setup();
    let rules = solvane_rules::test_rules();
    let mut host = Host::new(rules, OpenGround, "Forge", vec![]);
    site.register(&mut host);
    host.tick();
    assert!(host.hoist_runs.is_empty());
    let step = |p: Vec3| Motion {
        feet: (p + site.origin).to_array(),
        grounded: true,
        ..Default::default()
    };
    let door = v(-2.66, 0., -R);
    let me = host.join("Ash", step(door).feet, 0.);
    for _ in 0..180 {
        host.tick();
    }
    let stopped = host.hoist_runs[0].elapsed(host.tick_count());
    assert!((stopped - 6.65).abs() < 0.051);
    let mut net = Publisher::new();
    let snap = net.snapshot(&host, 0.);
    let mut guest =
        Host::from_snapshot(rules, OpenGround, "Forge", vec![], None, &snap, me).unwrap();
    assert_eq!(guest.hoist_runs, host.hoist_runs);
    host.tick();
    assert!(net.tick(&host, &[], 0.).hoist_runs.is_none());
    host.report_motion(me, step(path(0.)));
    host.tick();
    let delta = net.tick(&host, &[], 0.);
    guest.apply_tick(&delta, me).unwrap();
    assert_eq!(guest.hoist_runs, host.hoist_runs);
    assert!(delta.hoist_runs.is_some());
    let run = guest.hoist_runs[0];
    assert!(run
        .escort(step(path(0.)).feet, 1, guest.tick_count())
        .is_some());
    assert!(!run.inside(run.retreat()));
    host.report_motion(me, step(-Vec3::X * 200.));
    host.tick();
    guest.apply_tick(&net.tick(&host, &[], 0.), me).unwrap();
    assert!(guest.hoist_runs.is_empty());
}

#[test]
fn freight_never_opens_or_holds_the_brake() {
    let mut site = setup();
    for k in 0..CAGES {
        let phase = site.drive.sample(k as f32 * site.drive.period() + 2.);
        let at = phase.at(FREIGHT);
        assert!(!phase.admits(at));
        assert!(!phase.occupied(at - 2.8 * Vec3::X));
    }
    site.drive.cycle.gate_s = 0.;
    let w = Warren::load(&crate::game_root().join("../data/dungeons"), ID).unwrap();
    assert!(site.drive.origin(&w).is_err());
}

#[test]
#[ignore = "host party, obstruction timeout, gated transfer and delayed updates"]
fn lower_stop_and_safe_return() {
    use crate::dungeon::delves::DelveRules;
    use crate::host::{OpenGround, Publisher};
    use std::sync::Arc;
    let site = setup();
    let rules = solvane_rules::test_rules();
    let mut host = Host::new(rules, OpenGround, "Forge", vec![]);
    let w = Arc::new(Warren::load(&crate::game_root().join("../data/dungeons"), ID).unwrap());
    DelveRules::from_warrens(&[w]).install(&mut host).unwrap();
    site.register(&mut host);
    let at = |q: Vec3| (site.origin + q).to_array();
    let first = host.join("Oak", at(v(-2.78, 0., -R)), 0.);
    let second = host.join("Elm", at(v(-5., -PITCH, R)), 0.);
    for _ in 0..45 {
        host.tick()
    }
    let mut net = Publisher::new();
    let mut guest = Host::from_snapshot(
        rules,
        OpenGround,
        "Forge",
        vec![],
        None,
        &net.snapshot(&host, 0.),
        first,
    )
    .unwrap();
    let rules = host.fight().passages();
    let on = at(path(0.));
    assert!(rules.covers(on));
    assert!(rules.ceiling(on).is_none());
    assert!(!rules.blocks(at(v(-16., 0., -R)), at(v(12., 0., -R))));
    assert_eq!(host.landings[&second], at(v(-43., -PITCH, 0.)));
    assert!(clock::rejected(&host, at(v(-5., FURNACE, -R)), at(v(0., FURNACE, -R))).is_some());
    for _ in 0..120 {
        host.tick()
    }
    let hold = net.tick(&host, &[], 0.);
    assert!(hold.hoist_runs.is_some());
    for _ in 0..80 {
        host.tick()
    }
    assert!(host.player(first).unwrap().feet[0] < site.origin.x - 4.);
    let free = net.tick(&host, &[], 0.);
    guest.apply_tick(&free, first).unwrap();
    guest.apply_tick(&hold, first).unwrap();
    assert_eq!(guest.hoist_runs, host.hoist_runs);
    host.put_player(second, [9728., 97., -13.], 0.);
    host.apply_intent(second, crate::intent::Intent::Interact(RELEASE.into()));
    for _ in 0..320 {
        host.tick()
    }
    assert!(host.mechanism_open(RELEASE));
    assert!(host.hoist_runs[0].furnace);
    for _ in 0..2 {
        for who in [first, second] {
            host.put_player(who, [0.; 3], 0.);
        }
        host.tick();
        assert!(host.hoist_runs.is_empty());
        assert!(!host.fight().passages().covers(on));
        host.put_player(first, at(v(-6., FURNACE, R)), 0.);
        host.tick();
        host.tick();
        assert!(host.hoist_runs[0].furnace);
        assert_eq!(host.landings[&first], at(v(-43., FURNACE, 0.)));
    }
}

#[test]
#[ignore = "late join on a moving deck and three follower seats over both return turns"]
fn party_on_the_return() {
    use crate::host::{OpenGround, Publisher, TICK_HZ};
    let site = setup();
    let rules = solvane_rules::test_rules();
    let mut host = Host::new(rules, OpenGround, "Forge", vec![]);
    site.register(&mut host);
    let at = |q: Vec3| (site.origin + q).to_array();
    let who = host.join("Oak", at(v(-5., 0., -R)), 0.);
    host.tick();
    let run = host.hoist_runs[0];
    let start = host.tick_count();
    let end = start + (site.drive.period() * TICK_HZ * CAGES as f32).round() as u64;
    let mut joined = false;
    for tick in start..end {
        let deck = site.drive.sample(run.elapsed(tick)).at(0);
        let leader = at(deck);
        if !joined && deck.y < -41. {
            while host.tick_count() < tick {
                host.tick();
            }
            host.put_player(who, leader, 0.);
            let snap = Publisher::new().snapshot(&host, 0.);
            let guest =
                Host::from_snapshot(rules, OpenGround, "Forge", vec![], None, &snap, who).unwrap();
            assert!(guest.fight().passages().covers(leader));
            assert_eq!(guest.hoist_runs[0], run);
            joined = true;
        }
        let mut riders = vec![Vec3::from_array(leader)];
        for seat in 1..=3 {
            let at = Vec3::from_array(run.escort(leader, seat, tick).unwrap());
            assert!((at.y - leader[1]).abs() < 0.01);
            assert!(riders.iter().all(|other| other.distance(at) > 1.));
            riders.push(at);
        }
    }
    assert!(joined);
}

#[test]
#[ignore = "survey walkable headroom between the fitted deck and all three dry drifts"]
fn connected_dry_approaches() {
    let w = Warren::load(&crate::game_root().join("../data/dungeons"), ID).unwrap();
    let o = setup().origin;
    for level in LEVELS {
        for x in -86..=-10 {
            for z in [-1., 0., 1.] {
                for h in [0.8, 2.45] {
                    let p = o + v(x as f32 * 0.5, level + h, z);
                    assert!(w.open(p.to_array()) > 0.15, "blocked station at {p:?}");
                }
            }
        }
    }
}

#[test]
#[ignore = "host ticks with a late companion at the amber gate"]
fn missed_gate_waits_then_rejoins_at_the_correct_level() {
    use crate::host::{Motion, OpenGround};
    let site = setup();
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Forge", vec![]);
    site.register(&mut h);
    let at = |q: Vec3| (site.origin + q).to_array();
    let upper = at(v(-6., 0., -R));
    let lower = at(v(-6., -PITCH, -R));
    let lead = h.join("Ada", upper, 0.);
    let bot = h.join("Oak", upper, 0.);
    h.tick();
    h.tick();
    let run = h.hoist_runs[0];
    let mut route = party::Transfer::default();
    let mut boarded = false;
    let mut rejoined = false;
    for _ in 0..1100 {
        h.tick();
        let phase = run.phase(h.tick_count());
        let t = run.elapsed(h.tick_count());
        if t < 6.2 {
            continue;
        }
        let lead_at = if t < site.drive.period() + 1. {
            at(phase.at(0))
        } else if t < site.drive.period() + 4. {
            lower
        } else {
            at(v(-44., -PITCH, 0.))
        };
        h.put_player(lead, lead_at, 0.);
        let at = route
            .follow(&h, bot, true)
            .expect("no mid-shaft navigation");
        h.report_motion(
            bot,
            Motion {
                feet: at,
                grounded: true,
                ..Default::default()
            },
        );
        assert_eq!(h.player(bot).unwrap().feet, at);
        let q = run.local(at);
        if q.x > -2.45 {
            if !boarded {
                assert!(t > site.drive.period() && phase.lift > 0.95);
                boarded = true;
            }
        } else if boarded {
            assert!((q.y + PITCH).abs() < 0.01);
            rejoined = true;
            break;
        } else {
            assert!(q.y.abs() < 0.01);
        }
    }
    assert!(boarded && rejoined);
}

impl Shaft {
    /// Include the same fixed decks and rails that installation puts in the
    /// physics world. The tunnel cuts continue out into the shaft over air.
    pub(crate) fn survey_solids(&self) -> Vec<(Place, Vec3)> {
        let mut solids = foundry::Foundry::build().unwrap().solids;
        for (pose, _) in &mut solids {
            pose.position += self.origin;
        }
        solids
    }
}
/// No two front faces of the drum or the machine share a plane and overlap,
/// docked with the gates up or between landings.
#[test]
#[ignore = "slow: builds the drum and the machine three times and checks 160 000 triangles"]
fn no_face_of_the_shaft_flickers() {
    let shaft = setup();
    let d = &shaft.drive;
    for t in [0., d.cycle.gate_s + 1., d.period() - d.cycle.travel_s * 0.5] {
        let mut check = engine::zfight::ZFightCheck::new();
        for (name, mesh, to) in installation::scene(d.sample(t)).unwrap() {
            check.add_built(name, &mesh.build(), to);
        }
        check.run().assert_clean();
    }
}
/// At any frame rate the shown chain moves every frame and stays within a
/// tick of the host's clock, though the host ticks only 20 times a second.
#[test]
fn the_chain_glides_between_host_ticks() {
    let tick = 1. / crate::host::TICK_HZ;
    for fps in [30., 75., 144.] {
        let mut shaft = setup();
        let dt = 1. / fps;
        let (mut now, mut goal) = (0f32, 0f32);
        for _ in 0..(fps * 6.) as usize {
            now += dt;
            if now - goal >= tick {
                goal += tick;
            }
            let step = shaft.display_step(goal, dt);
            assert!(step > dt * 0.5, "{fps} fps: the chain stalled ({step})");
            shaft.elapsed += step;
            assert!(
                (shaft.elapsed - now).abs() < tick * 1.5,
                "{fps} fps: {} vs {now}",
                shaft.elapsed
            );
        }
        // A held gate: the goal stops, and so does the chain within a tick.
        for _ in 0..30 {
            shaft.elapsed += shaft.display_step(goal, dt);
        }
        assert!(shaft.elapsed <= goal + tick + 0.0001);
    }
}
