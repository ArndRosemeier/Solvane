//! Veterans without a GPU (`data/veterans.json`, game/src/host_veterans.rs):
//! now and then a mob of the world's camps comes as its veteran, with its
//! own name and a tougher sheet; it leaves its camp's spots, walks the
//! camp's ring, and is its old self once that ends (a slain one's keepsake
//! and its next roll: host_veterans.rs). A co-op guest sees the same
//! veteran under the same name.

use solvane_base::flat;
use solvane_game::camps;
use solvane_game::encounters::{Camp, CreatureLooks};
use solvane_game::host::{Host, OpenGround, Publisher};
use solvane_rules::data::Rank;
use solvane_rules::{Rules, UnitId};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::OnceLock;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| Rules::load(data()).unwrap())
}

fn looks() -> CreatureLooks {
    CreatureLooks::load(&data().join("looks/creatures.json")).unwrap()
}

/// A ring of `n` points `r` metres round (x, z).
fn ring(at: [f32; 2], r: f32, n: usize) -> Vec<[f32; 3]> {
    (0..n)
        .map(|k| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            [at[0] + r * a.sin(), 0.0, at[1] + r * a.cos()]
        })
        .collect()
}

/// A camp of `json`, with a small ring of 6 points 14 m round it.
fn camp(json: &str) -> Camp {
    let mut c: Camp = serde_json::from_str(json).unwrap();
    c.roam = ring(c.at, RING_M, 6);
    c
}

/// A bivouac of two Redjaw scouts at the origin, with a ring.
fn bivouac() -> Host {
    let c = camp(
        r#"{ "id": "test", "name": "Test camp", "at": [0.0, 0.0],
             "site": { "kind": "bivouac", "seed": 5, "shelters": 2, "totem": true },
             "mobs": [ { "creature": "redjaw_scout", "level": 9, "role": "folk" },
                       { "creature": "redjaw_scout", "level": 9, "role": "folk" } ] }"#,
    );
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, vec![c], &looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
    h
}

/// One frame of every mob's body, as the game's main loop carries it out.
fn frame(h: &mut Host, dt: f32) {
    let units: Vec<UnitId> = h.mobs().map(|m| m.unit).collect();
    for u in units {
        let feet = h.mob(u).unwrap().feet;
        if let Some(o) = h.mob_order(u, dt) {
            let f = o.teleport.unwrap_or(feet);
            let (x, z) = (f[0] + o.velocity[0] * dt, f[2] + o.velocity[2] * dt);
            h.report_mob(u, [x, 0.0, z], false);
        }
    }
}

const RING_M: f32 = 14.0;

#[test]
fn a_veteran_leaves_its_spot_walks_the_ring_and_is_its_old_self_once_it_ends() {
    let mut h = bivouac();
    let u = h.mobs().map(|m| m.unit).min().unwrap();
    let plain_hp = h.fight().max_hp(u);
    assert!(
        h.mob(u).unwrap().life.is_some(),
        "an ordinary camp mob lives at its spots"
    );
    assert!(h.can_be_veteran(u));
    h.make_veteran(u, 11).unwrap();
    let m = h.mob(u).unwrap();
    let name = m.name.clone();
    assert_eq!(m.rank, Rank::Veteran);
    assert_ne!(name, "Redjaw scout");
    assert_eq!(h.fight().unit(u).sheet().name, name);
    assert!(h.fight().max_hp(u) > plain_hp * 1.5);
    assert!(m.life.is_none(), "out of its camp's life");
    let ring = ring([0.0, 0.0], RING_M, 6);
    // It walks the ring: it reaches several of its points and keeps near it.
    let mut reached = BTreeSet::new();
    for _ in 0..(90.0 * 20.0) as usize {
        h.tick();
        for _ in 0..3 {
            frame(&mut h, 1.0 / 60.0);
        }
        let feet = h.mob(u).unwrap().feet;
        assert!(
            flat::dist(feet, [0.0; 3]) < RING_M + 3.0,
            "strayed to {feet:?}"
        );
        if let Some(i) = ring.iter().position(|p| flat::dist(*p, feet) < 1.5) {
            reached.insert(i);
        }
    }
    assert!(reached.len() >= 3, "reached ring points {reached:?}");
    // Its camp mate stays at home.
    let other = h.mobs().find(|m| m.unit != u).unwrap();
    assert!(other.life.is_some() && other.veteran.is_none());
    h.end_veteran(u);
    let m = h.mob(u).unwrap();
    assert_eq!((m.rank, m.name.as_str()), (Rank::Standard, "Redjaw scout"));
    assert!(m.life.is_some() && h.roam_of(u).is_none());
    assert!((h.fight().max_hp(u) - plain_hp).abs() < 1e-3);
}

#[test]
fn a_veteran_of_a_patrol_walks_on_in_its_file() {
    let c: Camp = serde_json::from_str(
        r#"{ "id": "walkers", "name": "Patrol", "at": [0.0, 0.0],
             "patrol": { "route": [[0.0, 0.0], [30.0, 0.0], [30.0, 40.0]], "pause_s": [4.0, 6.0] },
             "mobs": [ { "creature": "redjaw_scout", "level": 9 },
                       { "creature": "redjaw_scout", "level": 9, "at": [1.2, 2.2] } ] }"#,
    )
    .unwrap();
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, vec![c], &looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
    let u = h.mobs().map(|m| m.unit).max().unwrap();
    assert!(h.can_be_veteran(u));
    h.make_veteran(u, 3).unwrap();
    assert_eq!(h.mob(u).unwrap().rank, Rank::Veteran);
    assert!(h.roam_of(u).is_none(), "no ring of its own");
    let start = h.mob(u).unwrap().feet;
    for _ in 0..(20.0 * 20.0) as usize {
        h.tick();
        for _ in 0..3 {
            frame(&mut h, 1.0 / 60.0);
        }
    }
    let m = h.mob(u).unwrap();
    assert!(
        flat::dist(m.feet, start) > 5.0,
        "it walked on with the patrol"
    );
    assert!(flat::dist(m.feet, m.home) < 4.0, "at its place in the file");
}

#[test]
fn about_two_in_a_hundred_come_as_veterans_and_only_where_they_may() {
    let mut camps_ = Vec::new();
    for i in 0..60 {
        let mut c = camp(&format!(
            r#"{{ "id": "pack{i}", "name": "Pack", "at": [{x}.0, 0.0],
                 "mobs": [ {{ "creature": "grey_timber_wolf", "level": 5 }},
                           {{ "creature": "grey_timber_wolf", "level": 5, "at": [2.0, 1.0] }},
                           {{ "creature": "grey_timber_wolf", "level": 5, "at": [-2.0, 1.0] }},
                           {{ "creature": "grey_timber_wolf", "level": 5, "at": [0.0, 2.5] }},
                           {{ "creature": "grey_timber_wolf", "level": 5, "at": [1.0, -2.0] }} ] }}"#,
            x = i * 200
        ));
        // Every third camp has no room to roam: no veterans there.
        if i % 3 == 0 {
            c.roam.clear();
        }
        camps_.push(c);
    }
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, camps_, &looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
    let veterans: Vec<_> = h.mobs().filter(|m| m.veteran.is_some()).collect();
    // 200 mobs may be veterans: about 4 of them are.
    assert!(
        (1..=12).contains(&veterans.len()),
        "{} veterans",
        veterans.len()
    );
    assert!(veterans
        .iter()
        .all(|m| m.camp % 3 != 0 && m.rank == Rank::Veteran));
    assert!(veterans.iter().all(|m| h.roam_of(m.unit).is_some()));
}

#[test]
fn a_guest_sees_the_hosts_veteran_under_the_same_name() {
    let mut host = bivouac();
    let me = host.join("Ava", [0.0; 3], 0.0);
    let u = host.mobs().map(|m| m.unit).min().unwrap();
    let mut publisher = Publisher::new();
    let snap = publisher.snapshot(&host, 0.0);
    let mut guest =
        Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
    assert!(guest.mob(u).unwrap().veteran.is_none());
    host.make_veteran(u, 99).unwrap();
    host.tick();
    let tick = publisher.tick(&host, &[], 0.0);
    guest.apply_tick(&tick, me).unwrap();
    let (gm, hm) = (guest.mob(u).unwrap(), host.mob(u).unwrap());
    assert_eq!(
        (gm.veteran, &gm.name, gm.rank),
        (hm.veteran, &hm.name, hm.rank)
    );
    assert_eq!(guest.fight().unit(u).sheet().name, hm.name);
    // A guest joining later gets it from the snapshot.
    let late = Host::from_snapshot(
        rules(),
        OpenGround,
        "Downs",
        vec![],
        None,
        &publisher.snapshot(&host, 0.0),
        me,
    )
    .unwrap();
    assert_eq!(late.mob(u).unwrap().name, hm.name);
}
