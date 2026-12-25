//! Camp life without a GPU: the camps of the game settle on the spots
//! Engine plans for them, their people go about their day and night, notice
//! players sooner or later by what they are doing, go back to their spot
//! after a fight, and a co-op guest sees what each one does. Patrols walk
//! their round in file, stop to look about and wait for one that fights.

use solvane_base::flat;
use solvane_game::camps;
use solvane_game::encounters::{Camp, CreatureLooks, EncountersFile};
use solvane_game::host::{Host, OpenGround, Publisher};
use solvane_game::humanoids::HumanoidSpec;
use solvane_game::intent::PlayerId;
use solvane_game::nav::WalkMap;
use solvane_rules::world_rules::{LifeAct, SpotKind};
use solvane_rules::UnitId;
use std::collections::BTreeSet;

use solvane_rules::test_rules as rules;

fn looks() -> CreatureLooks {
    let mut looks =
        CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
    HumanoidSpec::load(solvane_base::repo::data())
        .unwrap()
        .register(&mut looks);
    looks
}

/// Rolling ground, as camps stand on.
fn ground(x: f32, z: f32) -> f32 {
    1.5 * (x / 30.0).sin() + (z / 40.0).cos()
}

fn camp(json: &str) -> Camp {
    serde_json::from_str(json).unwrap()
}

/// The game's own camps (the Redjaw scouting party), settled.
fn game_camps() -> (Host, Vec<Camp>) {
    let looks = looks();
    let camps = EncountersFile::load(&solvane_base::repo::data().join("encounters.json"))
        .unwrap()
        .camps("suncoast_patch", rules(), &looks)
        .unwrap();
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, camps.clone(), &looks, ground, |x, z, _| {
        Ok(ground(x, z))
    })
    .unwrap();
    (h, camps)
}

/// A host with one camp of `mobs` (JSON) at the origin.
fn one_camp(mobs: &str) -> Host {
    let c = camp(&format!(
        r#"{{ "id": "test", "name": "Test camp", "at": [0.0, 0.0],
             "site": {{ "kind": "bivouac", "seed": 5, "shelters": 2, "totem": true }},
             "mobs": {mobs} }}"#
    ));
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, vec![c], &looks(), ground, |x, z, _| {
        Ok(ground(x, z))
    })
    .unwrap();
    h
}

/// One frame of every mob's body, as the game's main loop carries it out.
fn frame(h: &mut Host, dt: f32) {
    frame_on(h, dt, |_, [x, _, z]| ground(x, z));
}

fn frame_on(h: &mut Host, dt: f32, mut floor: impl FnMut(UnitId, [f32; 3]) -> f32) {
    let units: Vec<UnitId> = h.mobs().map(|m| m.unit).collect();
    for u in units {
        let feet = h.mob(u).unwrap().feet;
        if let Some(o) = h.mob_order(u, dt) {
            let f = o.teleport.unwrap_or(feet);
            let (x, z) = (f[0] + o.velocity[0] * dt, f[2] + o.velocity[2] * dt);
            h.report_mob(u, [x, floor(u, [x, f[1], z]), z], false);
        }
    }
}

/// `seconds` of the world: rules ticks at 20 Hz, bodies at 60.
fn run(h: &mut Host, seconds: f32, mut each: impl FnMut(&Host)) {
    for _ in 0..(seconds * 20.0) as usize {
        h.tick();
        for _ in 0..3 {
            frame(h, 1.0 / 60.0);
        }
        each(h);
    }
}

#[test]
#[ignore = "slow: up to 90 ms here, too close to the 100 ms fast-test limit"]
fn the_games_camps_settle_on_their_spots() {
    let (h, camps) = game_camps();
    let cl = &rules().ai.camp_life;
    let mut walk = WalkMap::open([-400.0, -400.0, 400.0, 400.0]);
    camps::block(&mut walk, &camps::plans(&camps, ground, |_, _| None));
    let sited = camps
        .iter()
        .filter(|c| c.patrol.is_none() && c.site.is_some())
        .count();
    assert!(sited >= 3, "only {sited} camps have a site");
    for (c, def) in camps.iter().enumerate() {
        // A camp without a site (the crabs of the quays) has no spots: each stands where it is put.
        if def.patrol.is_some() || def.site.is_none() {
            continue;
        }
        let spots = h.camp_spots(c);
        let mut held = BTreeSet::new();
        for m in h.mobs().filter(|m| m.camp == c) {
            let life = m.life.as_ref().expect("lives in its camp");
            let s = &spots[life.spot];
            assert_eq!(s.by, Some(m.unit));
            assert!(held.insert(life.spot), "{}: two on one spot", def.id);
            assert_eq!(m.home, s.at);
            assert!(flat::dist(m.feet, s.at) < 1e-3);
            assert!(
                cl.roles[&life.role].day[&s.kind] > 0.0,
                "{}: a {} on a {:?} spot",
                def.id,
                life.role,
                s.kind
            );
        }
        assert_eq!(held.len(), def.mobs.len());
        // Mobs can walk from every spot to every other, round the fire
        // and the logs.
        for a in spots {
            assert!(!walk.blocked(a.at[0], a.at[2]));
            for b in spots {
                assert!(
                    walk.path([a.at[0], a.at[2]], [b.at[0], b.at[2]], 20_000)
                        .is_some(),
                    "{}: no way from a {:?} spot to a {:?} spot",
                    def.id,
                    a.kind,
                    b.kind
                );
            }
        }
    }
}

#[test]
#[ignore = "slow: 162 ms here, over the 100 ms fast-test limit"]
fn a_camp_goes_about_its_day() {
    let (mut h, _) = game_camps();
    h.set_hour(13.0);
    let units: Vec<UnitId> = h
        .mobs()
        .filter(|m| m.life.is_some())
        .map(|m| m.unit)
        .collect();
    let first: Vec<usize> = units
        .iter()
        .map(|u| h.mob(*u).unwrap().life.as_ref().unwrap().spot)
        .collect();
    let mut acts = BTreeSet::new();
    let mut moved = vec![false; units.len()];
    let mut fastest: f32 = 0.0;
    let mut before: Vec<[f32; 3]> = units.iter().map(|u| h.mob(*u).unwrap().feet).collect();
    run(&mut h, 420.0, |h| {
        for (i, u) in units.iter().enumerate() {
            let m = h.mob(*u).unwrap();
            let life = m.life.as_ref().unwrap();
            acts.insert(m.act);
            moved[i] |= life.spot != first[i];
            // It strolls: never faster than its walk (a tick is 0.05 s).
            let step = flat::dist(m.feet, before[i]);
            fastest = fastest.max(step / 0.05 / life.walk_mps);
            before[i] = m.feet;
            // Whatever it does but walk, it does on its spot.
            if m.act != LifeAct::Walk {
                assert!(
                    flat::dist(m.feet, m.home) < 0.45,
                    "{} does {:?} {} m off its spot",
                    m.creature,
                    m.act,
                    flat::dist(m.feet, m.home)
                );
            }
            assert!(life.can.contains(&m.act) || matches!(m.act, LifeAct::Idle | LifeAct::Walk));
        }
        // Nobody shares a spot.
        for c in 0..h.camps().len() {
            let mut held = BTreeSet::new();
            for m in h.mobs().filter(|m| m.camp == c && m.life.is_some()) {
                assert!(held.insert(m.life.as_ref().unwrap().spot));
            }
        }
    });
    assert!(
        moved.iter().all(|m| *m),
        "everyone moved on once: {moved:?}"
    );
    assert!(fastest < 1.05, "walked at {fastest} of its walk speed");
    for a in [LifeAct::Walk, LifeAct::Sit, LifeAct::Watch, LifeAct::Chant] {
        assert!(
            acts.contains(&a),
            "nobody did {a:?} in seven minutes: {acts:?}"
        );
    }
    assert!(!acts.contains(&LifeAct::Sleep) || acts.len() > 4);
}

#[test]
#[ignore = "slow: camp and rules fixture took 120 ms on a cold start"]
fn stalled_scout_releases_its_spot_and_resumes_a_real_walk() {
    let mut h = one_camp(r#"[{ "creature": "redjaw_scout", "level": 9, "role": "folk" }]"#);
    let u = h.mobs().next().unwrap().unit;
    let m = h.mob(u).unwrap();
    let old = m.life.as_ref().unwrap().spot;
    let mut feet = m.home;
    feet[0] += 32.;
    // Every attempted stride gets shunted left then right by a solid.
    for i in 0..55 {
        let x = feet[0] + if i % 2 == 0 { 0.02 } else { -0.02 };
        h.report_mob(u, [x, feet[1], feet[2]], true);
        h.tick();
        if h.mob(u).unwrap().life.as_ref().unwrap().spot != old {
            break;
        }
    }
    let next = h.mob(u).unwrap().life.as_ref().unwrap().spot;
    assert_ne!(old, next);
    assert_eq!(h.camp_spots(0)[old].by, None);
    assert_eq!(h.camp_spots(0)[next].by, Some(u));
    let before = h.mob(u).unwrap().feet;
    run(&mut h, 0.5, |_| {});
    assert!(flat::dist(h.mob(u).unwrap().feet, before) > 0.25);
}

#[test]
#[ignore = "slow: three minutes of camp life, 130-160 ms at opt-level 0"]
fn at_night_the_camp_sleeps_and_the_watch_stands() {
    let mut h = one_camp(
        r#"[ { "creature": "redjaw_scout", "level": 9, "role": "folk" },
             { "creature": "redjaw_scout", "level": 9, "role": "folk" },
             { "creature": "redjaw_pup", "level": 8, "role": "young" },
             { "creature": "redjaw_scout", "level": 9, "role": "guard" },
             { "creature": "redjaw_bone_cackler", "level": 9, "role": "shaman" } ]"#,
    );
    h.set_hour(14.0);
    run(&mut h, 30.0, |_| {});
    h.set_hour(23.5);
    // Dusk turns everyone in within turn_within_s, then the walk to bed.
    run(&mut h, 150.0, |_| {});
    let mut asleep = 0;
    for m in h.mobs() {
        let life = m.life.as_ref().unwrap();
        let kind = h.camp_spots(0)[life.spot].kind;
        match life.role.as_str() {
            "guard" => {
                assert_ne!(kind, SpotKind::Sleep);
                assert_ne!(m.act, LifeAct::Sleep);
            }
            // Its staff is too tall to lie down with: it has no sleep clip.
            "shaman" => assert_ne!(m.act, LifeAct::Sleep),
            _ => asleep += (m.act == LifeAct::Sleep && kind == SpotKind::Sleep) as usize,
        }
    }
    assert!(asleep >= 2, "{asleep} of 3 asleep at half past eleven");
}

#[test]
fn a_sleeper_notices_late_and_a_guard_early() {
    // A Lv 9 scout notices a Lv 10 player at 11.5 m (ai.json aggro): asleep
    // at 0.45 of that, on watch at 1.25.
    let mut h = one_camp(r#"[ { "creature": "redjaw_scout", "level": 9, "role": "folk" } ]"#);
    h.set_hour(1.0);
    let gnoll = h.mobs().next().unwrap().unit;
    let mut slept = false;
    for _ in 0..40 {
        run(&mut h, 10.0, |_| {});
        if h.mob_act(gnoll) == LifeAct::Sleep {
            slept = true;
            break;
        }
    }
    assert!(slept, "it went to bed");
    let at = h.mob(gnoll).unwrap().feet;
    let me = h.join("Ava", [at[0] + 8.0, at[1], at[2]], 0.0);
    run(&mut h, 2.0, |_| {});
    assert!(
        !h.fight().unit(gnoll).engaged(),
        "8 m from a sleeper is safe"
    );
    h.put_player(me, [at[0] + 4.0, at[1], at[2]], 0.0);
    run(&mut h, 0.5, |_| {});
    assert!(h.fight().unit(gnoll).engaged(), "4 m wakes it");
    assert_eq!(h.mob_act(gnoll), LifeAct::Idle, "a fight ends its sleep");

    let mut h = one_camp(r#"[ { "creature": "redjaw_scout", "level": 9, "role": "guard" } ]"#);
    h.set_hour(13.0);
    let gnoll = h.mobs().next().unwrap().unit;
    let mut watching = false;
    for _ in 0..600 {
        run(&mut h, 1.0, |_| {});
        if h.mob_act(gnoll) == LifeAct::Watch {
            watching = true;
            break;
        }
    }
    assert!(watching, "the guard stood watch");
    let at = h.mob(gnoll).unwrap().feet;
    h.join("Ava", [at[0] + 13.0, at[1], at[2]], 0.0);
    run(&mut h, 0.2, |_| {});
    assert!(
        h.fight().unit(gnoll).engaged(),
        "a guard on watch sees 13 m"
    );
}

#[test]
fn after_a_fight_it_goes_back_to_its_spot_and_its_life() {
    let mut h = one_camp(r#"[ { "creature": "redjaw_scout", "level": 9, "role": "folk" } ]"#);
    h.set_hour(13.0);
    run(&mut h, 20.0, |_| {});
    let gnoll = h.mobs().next().unwrap().unit;
    let at = h.mob(gnoll).unwrap().home;
    let me: PlayerId = h.join("Ava", [at[0] + 3.0, at[1], at[2]], 0.0);
    run(&mut h, 0.5, |_| {});
    assert!(h.fight().unit(gnoll).engaged());
    // The player is gone in a blink: it runs after, gives up and walks home.
    h.put_player(me, [at[0] + 400.0, at[1], at[2]], 0.0);
    let mut left_home: f32 = 0.0;
    let mut back = false;
    for _ in 0..240 {
        run(&mut h, 1.0, |_| {});
        let m = h.mob(gnoll).unwrap();
        left_home = left_home.max(flat::dist(m.feet, at));
        let settled = !matches!(m.act, LifeAct::Idle | LifeAct::Walk);
        if left_home > 20.0 && settled {
            back = true;
            break;
        }
    }
    let m = h.mob(gnoll).unwrap();
    assert!(
        back,
        "it took up its life again (ran {left_home} m, now {:?})",
        m.act
    );
    assert!(flat::dist(m.feet, m.home) < 0.45, "on its spot");
    assert!(!m.returning && !h.fight().unit(gnoll).engaged());
}

#[test]
#[ignore = "slow: 354 ms here, over the 100 ms fast-test limit"]
fn a_guest_sees_what_each_one_does() {
    let (mut h, _) = game_camps();
    h.set_hour(13.0);
    h.join("Hostling", [300.0, 0.0, 300.0], 0.0);
    let guest = h.join("Guest", [300.0, 0.0, 302.0], 0.0);
    h.enable_net_events();
    let mut publisher = Publisher::new();
    let snap = publisher.snapshot(&h, 0.0);
    let mut mirror =
        Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, guest).unwrap();
    let same = |h: &Host, mirror: &Host| {
        h.mobs()
            .all(|m| mirror.mob(m.unit).is_some_and(|g| g.act == m.act))
    };
    assert!(same(&h, &mirror));
    let mut seen = BTreeSet::new();
    for _ in 0..(120 * 20) {
        h.tick();
        for _ in 0..3 {
            frame(&mut h, 1.0 / 60.0);
        }
        let events = h.take_net_events();
        let t = publisher.tick(&h, &events, 0.0);
        mirror.apply_tick(&t, guest).unwrap();
        assert!(same(&h, &mirror), "the guest's copy fell behind");
        for m in mirror.mobs() {
            seen.insert(m.act);
            let o = mirror.follow_order(m.unit, m.feet, 1.0 / 60.0).unwrap();
            assert_eq!(o.act, m.act);
        }
    }
    assert!(seen.len() >= 3, "the guest saw only {seen:?}");
}

/// Waypoints alone miss the follower swinging into the rock as the file
/// wheels on the dry ledge between the cistern channel and the vault wall.
#[test]
#[ignore = "slow: walk both cistern patrol members out and back on the carved floor"]
fn cistern_rounds_keep_both_walkers_on_the_dry_ledge() {
    use solvane_areas::{continent::Continent, dungeon::Warren, world::WorldMap};
    use solvane_game::{dungeon, host::TICK_HZ, land::BODY_RADIUS_M};
    use std::sync::Arc;

    let w = Arc::new(
        Warren::load(
            &solvane_base::repo::data().join("dungeons"),
            "gnollcrag_warrens",
        )
        .unwrap(),
    );
    let map = Continent::new(
        WorldMap::load(solvane_base::repo::data(), "veridia").unwrap(),
        None,
        32.,
    )
    .with_dungeons(vec![w.clone()]);
    let book = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
    let camp = book.maps[w.id()]
        .camps
        .iter()
        .find(|c| c.id == "gnollcrag_cistern_rounds")
        .unwrap();
    let mut host = Host::new(rules(), OpenGround, w.id(), vec![]);
    camps::spawn(
        &mut host,
        vec![camp.clone()],
        &looks(),
        |x, z| map.height(x, z),
        |x, z, y| dungeon::camp_floor(&map, x, z, y.unwrap()),
    )
    .unwrap();
    let units: Vec<_> = host.patrol(0).unwrap().file.iter().map(|f| f.0).collect();
    assert_eq!(units.len(), 2);
    // A file is set down at its leader's height, far from any player: the
    // first frame puts each on the floor under its own feet.
    host.tick();
    frame_on(&mut host, 1. / TICK_HZ, |_, [x, y, z]| {
        dungeon::ground_under(&map, x, z, y)
    });
    let mut returning = false;
    while host.time_s() < 360. {
        host.tick();
        for _ in 0..3 {
            frame_on(&mut host, 1. / (3. * TICK_HZ), |unit, [x, last_y, z]| {
                let y = dungeon::ground_under(&map, x, z, last_y);
                // Recheck support from the new feet. The movement query can
                // keep the previous height when a walker runs into rock.
                let floor = w.dry_floor_below([x, y + 1.5, z], 5.);
                assert!(
                    floor.is_some_and(|f| (f - y).abs() < 0.3),
                    "walker {unit} at ({x}, {y}, {z}) over {floor:?}"
                );
                assert!(
                    (y - last_y).abs() < 0.3,
                    "walker {unit} stepped from {last_y} to {y} at ({x}, {z})"
                );
                // The carved field includes the chamber's stone pillars.
                for up in [0.6, 1., 1.5, 2.] {
                    assert!(
                        w.open([x, y + up, z]) >= BODY_RADIUS_M,
                        "walker {unit} meets rock at ({x}, {y}, {z}) + {up}"
                    );
                }
                y
            });
        }
        let p = host.patrol(0).unwrap();
        for &u in &units {
            let m = host.mob(u).unwrap();
            assert!(
                flat::dist(m.feet, m.home) < 1.5,
                "{} fell behind",
                m.creature
            );
        }
        if returning && !p.back && !p.standing(host.time_s()) {
            return;
        }
        returning |= p.back;
    }
    panic!("cistern patrol never completed the round trip");
}

/// Every starter cave and delve pack that walks a passage out of its room
/// (Arnd, 2026-12-20: a few patrols to keep a player watching) goes out and
/// comes back with its whole file on the carved floor, clear of the rock.
#[test]
#[ignore = "slow: walks every cave and delve walker out and back on the carved floor"]
fn cave_walkers_go_out_and_back_on_the_carved_floor() {
    use solvane_areas::dungeon::Warren;
    use solvane_game::{host::TICK_HZ, land::BODY_RADIUS_M};

    let book = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
    let veridia = solvane_base::repo::data().join("world/veridia");
    let mut caves = Warren::hollows_flat(&veridia.join("hollows.json"), 55.).unwrap();
    caves.extend(Warren::delves_flat(&veridia.join("delves.json"), 55.).unwrap());
    // And every patrol of the hand-built dungeons.
    caves.extend(Warren::load_all(&solvane_base::repo::data().join("dungeons")).unwrap());
    // DUNGEON=<id> walks one place alone.
    let only = std::env::var("DUNGEON").ok();
    let mut walkers = 0;
    let mut bad = std::collections::BTreeMap::new();
    for w in caves
        .iter()
        .filter(|w| only.as_ref().is_none_or(|o| o == w.id()))
    {
        let generated = w.hollow().is_some() || w.delve().is_some();
        let camps = book.dungeon_camps(w, rules(), &looks()).unwrap();
        // A generated room's pacing (across the room, not from its middle)
        // has its own test.
        // A hand-built patrol out in an open gorge walks the land, not the carve.
        let carved = |c: &Camp, p: &solvane_game::encounters::Patrol| {
            let floors = p.floors.as_ref().unwrap();
            (p.route.iter().zip(floors)).all(|(q, f)| {
                w.floor_below([c.at[0] + q[0], f + 2., c.at[1] + q[1]], 8.)
                    .is_some()
            })
        };
        let walks = |c: &&Camp| {
            c.patrol.as_ref().is_some_and(|p| {
                if generated {
                    p.route[0] == [0., 0.]
                } else {
                    carved(c, p)
                }
            })
        };
        for camp in camps.iter().filter(walks) {
            walkers += 1;
            // Awake without a player near.
            let mut camp = camp.clone();
            camp.sleeps = false;
            let mut host = Host::new(rules(), OpenGround, w.id(), vec![]);
            camps::spawn(
                &mut host,
                vec![camp.clone()],
                &looks(),
                |_, _| 55.,
                // As `dungeon::camp_floor` and `dungeon::ground_under` ask the carve.
                |x, z, y| {
                    let y = y.unwrap();
                    w.floor_below([x, y + 2., z], 8.)
                        .ok_or_else(|| format!("no floor at {x} {z}"))
                },
            )
            .unwrap();
            let units: Vec<_> = host.patrol(0).unwrap().file.iter().map(|f| f.0).collect();
            let mut returning = false;
            let mut done = false;
            while host.time_s() < 900. && !done {
                host.tick();
                for _ in 0..3 {
                    frame_on(&mut host, 1. / (3. * TICK_HZ), |unit, [x, last_y, z]| {
                        let y = w.floor_below([x, last_y + 1.5, z], 5.).unwrap_or(last_y);
                        assert!(
                            (y - last_y).abs() < 0.6,
                            "{}: {unit} stepped from {last_y} to {y} at ({x}, {z})",
                            camp.id
                        );
                        // Out on a ledge the land is levelled: nothing but sky over it.
                        let ledge = w.open_floor(x, z);
                        // A lump of the floor beside the shins is stepped over;
                        // the body itself needs its whole width.
                        for (up, need) in [
                            (0.6, 0.25),
                            (1., BODY_RADIUS_M - 0.1),
                            (1.5, BODY_RADIUS_M - 0.1),
                        ] {
                            if w.open([x, y + up, z]) < need && ledge.is_none_or(|f| y + up <= f) {
                                bad.entry(camp.id.clone()).or_insert_with(|| {
                                    format!("{unit} meets rock at ({x}, {y}, {z}) + {up}")
                                });
                            }
                        }
                        y
                    });
                }
                let p = host.patrol(0).unwrap();
                for &u in &units {
                    let m = host.mob(u).unwrap();
                    assert!(
                        flat::dist(m.feet, m.home) < 1.5,
                        "{}: {} fell behind",
                        camp.id,
                        m.creature
                    );
                }
                done = returning && !p.back && !p.standing(host.time_s());
                returning |= p.back;
            }
            assert!(done, "{} never came back", camp.id);
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
    assert!(only.is_some() || walkers >= 30, "only {walkers} walkers");
}

/// A patrol of two scouts on a three-point round over rolling ground.
fn one_patrol() -> Host {
    let c = camp(
        r#"{ "id": "prowl", "name": "Prowl", "at": [0.0, 0.0],
             "patrol": { "route": [[0.0, 0.0], [30.0, 0.0], [30.0, 40.0]], "pause_s": [4.0, 6.0] },
             "mobs": [ { "creature": "redjaw_scout", "level": 9 },
                       { "creature": "redjaw_scout", "level": 9, "at": [1.2, 2.2] } ] }"#,
    );
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, vec![c], &looks(), ground, |x, z, _| {
        Ok(ground(x, z))
    })
    .unwrap();
    h
}

#[test]
#[ignore = "slow: 104 ms here, over the 100 ms fast-test limit"]
fn the_games_patrols_walk_their_round_on_open_ground() {
    let (h, camps) = game_camps();
    let walk = WalkMap::from_area(
        &solvane_areas::Area::load(&solvane_base::repo::data().join("areas"), "suncoast_patch")
            .unwrap(),
        [-500.0, -500.0, 500.0, 500.0],
        0.5,
    );
    let mut walk = walk;
    let plans = camps::plans(&camps, ground, |_, _| None);
    camps::block(&mut walk, &plans);
    let mut patrols = 0;
    for (c, def) in camps.iter().enumerate() {
        let Some(p) = h.patrol(c) else { continue };
        patrols += 1;
        assert_eq!(p.file.len(), def.mobs.len());
        for w in p.route.windows(2) {
            assert!(
                walk.clear([w[0][0], w[0][2]], [w[1][0], w[1][2]]),
                "{}: a wall or a camp across its way from {:?} to {:?}",
                def.id,
                w[0],
                w[1]
            );
        }
        // Not through a camp: clear of its ground by a few metres.
        for (site, plan) in camps.iter().filter(|s| s.site.is_some()).zip(&plans) {
            for w in p.route.windows(2) {
                let (a, b) = ([w[0][0], w[0][2]], [w[1][0], w[1][2]]);
                let d = seg_dist(a, b, [plan.centre[0] as f32, plan.centre[1] as f32]);
                assert!(
                    d >= plan.radius as f32 + 3.0,
                    "{} walks {d:.1} m from the middle of {} (its ground: {:.1} m)",
                    def.id,
                    site.id,
                    plan.radius
                );
            }
        }
    }
    assert!(patrols > 0, "the Downs have a patrol");
}

fn seg_dist(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
    flat::dist([a[0] + dx * t, a[1] + dz * t], p)
}

#[test]
#[ignore = "slow: 100 to 180 ms on a cloud container (2026-12-20)"]
fn a_patrol_walks_its_round_in_file_and_looks_about() {
    let mut h = one_patrol();
    let route = h.patrol(0).unwrap().route.clone();
    let units: Vec<UnitId> = h.patrol(0).unwrap().file.iter().map(|f| f.0).collect();
    let mut reached = vec![false; route.len()];
    let mut back_at_start = false;
    let mut acts = BTreeSet::new();
    let mut worst_gap: f32 = 0.0;
    run(&mut h, 220.0, |h| {
        let p = h.patrol(0).unwrap();
        for (i, r) in route.iter().enumerate() {
            if flat::dist(p.at, *r) < 0.05 {
                reached[i] = true;
                if i == 0 && reached[2] {
                    back_at_start = true;
                }
            }
        }
        for u in &units {
            let m = h.mob(*u).unwrap();
            acts.insert(m.act);
            worst_gap = worst_gap.max(flat::dist(m.feet, m.home));
        }
        // The two walk side by side, not on top of each other.
        let (a, b) = (h.mob(units[0]).unwrap(), h.mob(units[1]).unwrap());
        assert!(
            flat::dist(a.feet, b.feet) > 1.0,
            "they walk into each other"
        );
    });
    assert!(
        reached.iter().all(|r| *r),
        "it reached every point: {reached:?}"
    );
    assert!(back_at_start, "it turned at the end and came back");
    assert!(
        acts.contains(&LifeAct::Walk) && acts.contains(&LifeAct::Watch),
        "{acts:?}"
    );
    assert!(worst_gap < 1.5, "a mob fell {worst_gap} m behind its place");
}

#[test]
/// Its walkers move at an even walk between points, every frame: the file's
/// places move in rules steps, and a walker that caught up with each step
/// and stood until the next flicked its legs between walk and stand
/// (Arnd, 2026-12-11: "patrolling gnolls just jitter their legs").
fn a_patrol_walks_at_an_even_pace_between_its_points() {
    // At 60 and at 140 frames a second (a fast PC draws several frames
    // between two rules steps).
    for n in [3, 7] {
        even_pace(n);
    }
}

fn even_pace(frames_per_tick: usize) {
    let mut h = one_patrol();
    let units: Vec<UnitId> = h.patrol(0).unwrap().file.iter().map(|f| f.0).collect();
    let walk = h.patrol(0).unwrap().walk_mps;
    // Into its stride first.
    run(&mut h, 3.0, |_| {});
    let (mut frames, mut uneven) = (0, 0);
    let mut worst = (f32::MAX, 0.0f32);
    for _ in 0..(22.0 * 20.0) as usize {
        let before = h.patrol(0).unwrap().at;
        h.tick();
        let moved = flat::dist(h.patrol(0).unwrap().at, before) * 20.0;
        for _ in 0..frames_per_tick {
            frame(&mut h, 1.0 / 20.0 / frames_per_tick as f32);
            // Mid-leg only: the head walks on, straight (not a corner's wheel).
            if (moved - walk).abs() > 0.01 {
                continue;
            }
            for u in &units {
                let s = h.mob(*u).unwrap().speed_mps;
                frames += 1;
                worst = (worst.0.min(s), worst.1.max(s));
                if s < walk * 0.7 || s > walk * 1.4 {
                    uneven += 1;
                }
            }
        }
    }
    assert!(frames > 1000, "it walked mid-leg in {frames} frames");
    assert!(
        uneven * 100 <= frames,
        "{frames_per_tick} frames a step: {uneven} of {frames} walking frames off its {walk} m/s pace (slowest {}, fastest {})",
        worst.0,
        worst.1
    );
}

#[test]
fn a_patrol_waits_for_its_fight_and_goes_on_after() {
    let mut h = one_patrol();
    run(&mut h, 12.0, |_| {});
    let units: Vec<UnitId> = h.patrol(0).unwrap().file.iter().map(|f| f.0).collect();
    let at = h.mob(units[0]).unwrap().feet;
    let me: PlayerId = h.join("Ava", [at[0] + 3.0, at[1], at[2] + 3.0], 0.0);
    run(&mut h, 0.5, |_| {});
    assert!(
        units.iter().all(|u| h.fight().unit(*u).engaged()),
        "pulling one pulls the patrol"
    );
    let held = h.patrol(0).unwrap().at;
    run(&mut h, 3.0, |_| {});
    assert!(
        flat::dist(h.patrol(0).unwrap().at, held) < 1e-3,
        "it waits while they fight"
    );
    // The player is gone: they give up, walk back to their places, go on.
    h.put_player(me, [at[0] + 400.0, at[1], at[2]], 0.0);
    let mut on = false;
    for _ in 0..240 {
        run(&mut h, 1.0, |_| {});
        if flat::dist(h.patrol(0).unwrap().at, held) > 5.0 {
            on = true;
            break;
        }
    }
    assert!(on, "the patrol went on after the fight");
    for u in &units {
        assert!(!h.fight().unit(*u).engaged() && !h.mob(*u).unwrap().returning);
    }
}

#[test]
fn a_patrol_with_a_site_or_no_way_is_refused() {
    let file = |patrol: &str, extra: &str| -> String {
        let f: EncountersFile = serde_json::from_str(&format!(
            r#"{{ "note": "", "maps": {{ "m": {{ "camps": [ {{ "id": "p", "name": "P", "at": [0.0, 0.0], {extra}
                 "patrol": {patrol},
                 "mobs": [ {{ "creature": "redjaw_scout", "level": 9 }} ] }} ] }} }} }}"#
        ))
        .unwrap();
        f.camps("m", rules(), &looks()).unwrap_err().0
    };
    let e = file(r#"{ "route": [[0.0, 0.0]], "pause_s": [1.0, 2.0] }"#, "");
    assert!(e.contains("route"), "{e}");
    let e = file(
        r#"{ "route": [[0.0, 0.0], [9.0, 0.0]], "pause_s": [1.0, 2.0] }"#,
        r#""site": { "kind": "bivouac", "seed": 1, "shelters": 1 },"#,
    );
    assert!(e.contains("without a site"), "{e}");
}

#[test]
/// Humanoid faction mobs (dressed MetaHumans) walk a patrol like any mob.
fn a_humanoid_war_party_walks_its_round() {
    let mut looks = looks();
    solvane_game::humanoids::HumanoidSpec::load(solvane_base::repo::data())
        .unwrap()
        .register(&mut looks);
    let c = camp(
        r#"{ "id": "wp", "name": "War party", "at": [0.0, 0.0],
             "patrol": { "route": [[0.0, 0.0], [30.0, 0.0], [30.0, 40.0]], "pause_s": [4.0, 6.0] },
             "mobs": [ { "creature": "blood_fang_raider", "level": 6 },
                       { "creature": "blood_fang_raider", "level": 6, "at": [1.2, 2.2] } ] }"#,
    );
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, vec![c], &looks, ground, |x, z, _| Ok(ground(x, z))).unwrap();
    let a = h.patrol(0).unwrap().at;
    run(&mut h, 20.0, |_| {});
    let p = h.patrol(0).unwrap();
    assert!(flat::dist(a, p.at) > 5.0);
}

/// A road patrol's route has a point every 25 m: it walks through those
/// and stops to look round only at its ends and real corners.
#[test]
fn a_road_patrol_walks_through_its_bends() {
    let c = camp(
        r#"{ "id": "road", "name": "Road patrol", "at": [0.0, 0.0],
             "patrol": { "route": [[0.0, 0.0], [12.0, 0.0], [25.0, 1.5], [37.0, 1.5], [50.0, 0.0]], "pause_s": [8.0, 8.0] },
             "mobs": [ { "creature": "redjaw_scout", "level": 9 } ] }"#,
    );
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, vec![c], &looks(), ground, |x, z, _| {
        Ok(ground(x, z))
    })
    .unwrap();
    let speed = h.patrol(0).unwrap().walk_mps;
    // The walk to the far end, with no stops on the way.
    let mut t = 0.0;
    while h.patrol(0).unwrap().at[0] <= 49.0 {
        run(&mut h, 0.5, |_| {});
        t += 0.5;
        assert!(t < 50.0 / speed + 4.0, "it stopped on the way: {t:.1} s");
    }
}
