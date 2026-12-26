//! How bodies go over the ground in a running game: frames at 60 Hz, the
//! fight at 20 Hz. None may jump, shake or turn from one frame to the next.
use super::*;
use crate::bodies::heading::Heading;
use engine::glam::Vec3;
use crate::intent::Cheat;
use engine::jitter::Track;
use solvane_rules::test_rules as rules;

const DT: f32 = 1.0 / 60.0;

/// A body as the game draws it.
struct Drawn {
    track: Track,
    heading: Heading,
}

#[test]
fn no_body_of_a_fight_jumps_or_shakes() {
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    let me = h.join("Ava", [0.0; 3], 0.0);
    let mine = h.player(me).unwrap().unit;
    h.apply_intent(me, Intent::Cheat(Cheat::God(true)));
    let mobs = ["redjaw_scout", "grey_timber_wolf", "redjaw_guard", "redjaw_scout"];
    for (i, kind) in mobs.iter().enumerate() {
        let u = h.spawn_mob(kind, 9, [i as f32 * 3.0 - 5.0, 0.0, 22.0], 180.0, 0, i).unwrap();
        h.set_girth(u, [0.45, 0.6, 1.2, 0.45][i]);
        h.fight.aggro(u, mine);
    }
    let mut bodies: BTreeMap<UnitId, Drawn> = BTreeMap::new();
    let mut found = vec![];
    for f in 0..(40.0 / DT) as usize {
        // It runs in bends, stands and fights, and runs back.
        let t = f as f32 * DT;
        let way = (t % 10.0).min(6.0) * 6.0;
        let feet = [(way * 0.21).sin() * 9.0, 0.0, if (t / 10.0) as u32 % 2 == 0 { way } else { 36.0 - way }];
        h.report_motion(me, Motion { feet, grounded: true, ..Default::default() });
        if f % 3 == 0 {
            h.tick();
        }
        let units: Vec<UnitId> = h.mobs().map(|m| m.unit).collect();
        for u in units {
            let Some(o) = h.mob_order(u, DT) else { continue };
            let at = Vec3::from(o.teleport.unwrap_or(h.mob(u).unwrap().feet)) + Vec3::from(o.velocity) * DT;
            h.report_mob(u, at.to_array(), false);
            let b = bodies.entry(u).or_insert_with(|| Drawn { track: Track::new(1.6), heading: Heading::new(o.yaw_deg) });
            let before = b.track.finds().iter().map(|f| f.times).sum::<u32>();
            b.track.step(at, b.heading.turn(o.yaw_deg, DT), DT);
            if b.track.finds().iter().map(|f| f.times).sum::<u32>() > before {
                found.push(format!("{} {u} at {t:.2} s: {:?}", h.mob(u).unwrap().creature, b.track.finds()));
            }
        }
    }
    assert!(found.is_empty(), "{} faults:\n{}", found.len(), found[..found.len().min(12)].join("\n"));
}

/// A guest's bodies follow what the host sends twenty times a second.
#[test]
fn a_guest_sees_no_jerks_either() {
    let runs = |t: f32| {
        let way = (t % 6.0).min(4.0) * 5.0;
        [(way * 0.3).sin() * 6.0, 0.0, way + (t / 6.0).floor() * 20.0]
    };
    let mut track = Track::new(1.8);
    let mut heading = Heading::new(0.0);
    let (mut body, mut told) = (runs(0.0), (runs(0.0), 0.0f32, 0.0f32));
    for f in 0..(24.0 / DT) as usize {
        let t = f as f32 * DT;
        if f % 3 == 0 {
            let (was, now) = (runs(t - 0.05), runs(t));
            let mps = flat::dist(was, now) * TICK_HZ;
            told = (now, if mps > 0.1 { flat::yaw_to(was, now) } else { told.1 }, mps);
        }
        let o = follow(body, told.0, told.1, told.2, DT);
        body = std::array::from_fn(|i| o.teleport.unwrap_or(body)[i] + o.velocity[i] * DT);
        track.step(Vec3::from(body), heading.turn(told.1, DT), DT);
    }
    assert!(track.finds().is_empty(), "{:?}", track.finds());
}
