use super::*;
use crate::encounters::{Camp, Patrol};
use crate::host::{Kit, LifeLook, OpenGround, Publisher};
use solvane_rules::{fight::Depths, test_rules};

const HIGH: f32 = 45.0;

/// A drake sets out 200 m off, over flat ground, and passes 10 m beside a player at the middle.
fn sky() -> (Host, usize, PlayerId) {
    let mut h = Host::new(test_rules(), OpenGround, "Downs", vec![]);
    let who = h.join_as("Ava", Kit::new("warrior", "human", 14), [0.0; 3], 0.0).unwrap();
    let route = vec![[0.0, 0.0], [0.0, 200.0], [0.0, 900.0]];
    let camp = Camp {
        crosses: true,
        flies: vec![HIGH; 3],
        patrol: Some(Patrol { route, pause_s: [0.0, 0.0], floors: None }),
        ..Camp::post("great/a/1".into(), "Drake".into(), [10.0, -200.0], "great_drake".into(), 14)
    };
    let ready = Host::prepare_camp(test_rules(), camp, None, vec![LifeLook { can: vec![], walk_mps: 1.5 }], &|_, _, _| Ok(0.0)).unwrap();
    let c = h.install_camp(ready);
    h.sets_out(c);
    h.keep_awake(c);
    (h, c, who)
}

fn step(h: &mut Host) {
    h.tick();
    crate::standalone::move_mobs(h, 1.0 / TICK_HZ, &|_, _| Depths::dry(0.0));
}

fn drake(h: &Host) -> &Mob {
    h.mobs().find(|m| m.creature == "great_drake").expect("it is there")
}

#[test]
fn it_comes_down_on_whoever_stays_in_the_open_and_flies_on_after_the_fight() {
    let (mut h, _, who) = sky();
    let me = h.players[&who].unit;
    let (mut warned, mut landed, mut copied) = (0.0, false, false);
    let mut publisher = Publisher::new();
    for _ in 0..(40.0 * TICK_HZ) as usize {
        let was = drake(&h).feet;
        step(&mut h);
        let m = drake(&h);
        assert!(flat::dist(was, m.feet) * TICK_HZ < STOOP_MPS * 1.3 && (was[1] - m.feet[1]) * TICK_HZ < 40.0, "it jumps");
        warned += f32::from(u8::from(flat::dist(m.feet, [0.0; 3]) < HUNTS_M)) / TICK_HZ;
        if let Some(w) = m.wing.filter(|w| w.stoops && w.y < 30.0 && !copied) {
            let snap = publisher.snapshot(&h, 0.0);
            let copy = Host::from_snapshot(h.rules, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
            let seen = copy.mobs[&m.unit].wing.expect("a guest sees it come down");
            assert!(seen.stoops && (seen.y - w.y).abs() < 0.1);
            copied = true;
        }
        if m.wing.is_none() {
            landed = true;
            break;
        }
        assert!(!h.fight.unit(m.unit).engaged(), "it does not fight from up there");
    }
    assert!(landed && copied && warned > LOOKS_S, "warned for {warned} s");
    step(&mut h);
    let m = drake(&h);
    let unit = m.unit;
    assert!(m.feet[1] < 1.5 && h.fight.unit(unit).target() == Some(me), "on the ground, and at her");
    // She is gone: it takes wing, does not come down on her again, and goes on its way.
    h.put_player(who, [900.0, 0.0, -900.0], 0.0);
    for _ in 0..(30.0 * TICK_HZ) as usize {
        step(&mut h);
    }
    let m = drake(&h);
    assert!(m.wing.is_some_and(|w| w.y > HIGH - 2.0) && m.aloft, "it stays on the ground: {:?} {:?}", m.wing, m.feet);
    h.put_player(who, [m.feet[0], 0.0, m.feet[2] + 40.0], 0.0);
    for _ in 0..(12.0 * TICK_HZ) as usize {
        step(&mut h);
        assert!(!drake(&h).wing.unwrap().stoops, "never twice on the same one");
    }
}

#[test]
fn it_leaves_whoever_is_under_cover_alone() {
    let (mut h, c, who) = sky();
    h.set_covered(BTreeSet::from([who]));
    for _ in 0..(30.0 * TICK_HZ) as usize {
        step(&mut h);
        assert!(drake(&h).wing.is_some_and(|w| !w.stoops));
    }
    assert!(h.patrols[&c].at[2] > 100.0, "it flew past");
}

#[test]
fn struck_dead_in_the_air_it_falls() {
    let (mut h, _, _) = sky();
    step(&mut h);
    let unit = drake(&h).unit;
    assert!(drake(&h).feet[1] > HIGH - 1.0);
    h.cheat_wound(unit, 0.0);
    for _ in 0..(4.0 * TICK_HZ) as usize {
        step(&mut h);
    }
    let m = &h.mobs[&unit];
    assert!(m.wing.is_none() && m.feet[1] < 0.1, "{:?} {:?}", m.wing, m.feet);
}
