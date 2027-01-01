//! Pets on ladders. A pet comes the same way its owner does: over the lip or
//! from the foot onto the rungs, one body behind them, and off again where they
//! got off. How it looks there is `bodies/climbs.rs`; who climbs is told by the
//! place alone ([`crate::dungeon::ladder::pet_rungs`]), so a guest is sent nothing more.
//! On a wall without rungs it waits on the ground until its owner stands again.

use super::{Avatar, Host, TICK_HZ};
use crate::dungeon::ladder::{on_rungs, pet_rungs, rungs_xz, CLEARANCE};
use solvane_base::flat;
use solvane_rules::fight::Pos;
use solvane_rules::UnitId;

/// How fast it climbs: a little faster than any owner (m/s), so it catches up.
const CLIMBS_MPS: f32 = 3.2;
/// How far behind its owner it keeps on the rungs (m).
const GAP_M: f32 = 2.6;
/// From how far off the hatch it comes to the rungs (m).
const COMES_FROM_M: f32 = 9.0;
/// How much under the lip and over the foot it is when it gets on (m).
const GETS_ON_M: f32 = 0.2;

/// `from` towards `to` over the ground, at most `step` metres.
pub(super) fn walks(from: Pos, to: [f32; 2], step: f32) -> Pos {
    let left = flat::dist(from, to);
    let share = (step / left.max(1e-3)).min(1.0);
    [from[0] + (to[0] - from[0]) * share, from[1], from[2] + (to[1] - from[2]) * share]
}

impl Host {
    /// Where the pet of `p` goes this tick because of a ladder or a wall.
    /// `None`: nothing of that kind, it follows or fights as ever.
    pub(super) fn pet_climbs(&self, p: &Avatar, id: UnitId, rank: usize) -> Option<Pos> {
        let fight = self.fight();
        // Short ladders bring the queue closer together. Even the last
        // follower must be able to get on before the owner steps off.
        let gap = |length: f32| {
            let count = fight.pets_of(p.unit).count();
            GAP_M.min(length / (count + 1) as f32) * (rank + 1) as f32
        };
        let (pet, at) = (fight.unit(id), fight.unit(id).pos());
        if fight.passages().covers(p.feet) || fight.passages().covers(at) {
            return None;
        }
        let entries = self.town_entries();
        let holding = p.climb.holding();
        if let Some(e) = pet_rungs(entries, at) {
            // Its owner went on without it: it rejoins them as after any journey.
            if !holding && flat::dist(p.feet, e.at) > 24.0 {
                return None;
            }
            if fight.staying(id) || !fight.can_follow(id) {
                return Some(at);
            }
            let (top, foot) = (e.at[1], e.landing()[1]);
            let goal = if holding && on_rungs(e, p.feet) {
                let gap = gap(top - foot);
                p.feet[1] + if at[1] >= p.feet[1] { gap } else { -gap }
            } else if p.feet[1] > (top + foot) * 0.5 {
                top
            } else {
                foot
            };
            let open = !e.barred || self.town_hatch_open(&e.pin);
            let highest = if open { top } else { top - CLEARANCE };
            let by = CLIMBS_MPS / TICK_HZ;
            let y = (at[1] + (goal - at[1]).clamp(-by, by)).clamp(foot, highest);
            let [x, z] = rungs_xz(e);
            return Some([x, y, z]);
        }
        let fights = pet.engaged() && pet.target().is_some_and(|t| fight.unit(t).alive());
        if !holding || fights || fight.staying(id) || !fight.can_follow(id) {
            return None;
        }
        let Some(e) = entries.iter().find(|e| on_rungs(e, p.feet)) else {
            return Some(at);
        };
        let (top, foot) = (e.at[1], e.landing()[1]);
        let above = at[1] > (top + foot) * 0.5;
        let level = if above { top } else { foot };
        if flat::dist(at, e.at) > COMES_FROM_M || (at[1] - level).abs() > 1.5 {
            return None;
        }
        // It lets them get a body's length ahead first.
        let ahead = if above { top - p.feet[1] } else { p.feet[1] - foot };
        if ahead < gap(top - foot) {
            return Some(at);
        }
        let to = rungs_xz(e);
        let next = walks(at, to, fight.speed(id) * 1.15 / TICK_HZ);
        if flat::dist(next, to) > 0.05 {
            return Some(next);
        }
        let y = if above { top - GETS_ON_M } else { foot + GETS_ON_M };
        Some([to[0], y, to[1]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Climbing, Kit, Motion, OpenGround, PlayerId};
    use solvane_areas::dungeon::TownEntry;

    fn grate() -> TownEntry {
        serde_json::from_str(r#"{"pin": "p", "name": "Grate", "at": [100, 8, 50], "width_m": 3, "depth_m": 4, "yaw_deg": 30, "drop_m": 18}"#).unwrap()
    }

    /// The owner on the deck by the grate, the pet beside them.
    fn by_the_grate(e: &TownEntry) -> (Host, PlayerId, UnitId) {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Cinderwick", vec![]);
        h.install_town_entries(std::slice::from_ref(e)).unwrap();
        let me = h.join_as("Ava", Kit::new("necromancer", "human", 9), crate::dungeon::ladder::exit(e), 0.0).unwrap();
        let unit = h.player(me).unwrap().unit;
        let pet = h.fight.restore_pet(unit, "bone_servant").unwrap();
        let beside = h.pet_side(h.player(me).unwrap(), pet);
        h.fight.set_pos(pet, beside);
        (h, me, pet)
    }

    fn at(h: &mut Host, me: PlayerId, feet: Pos, climbing: bool) {
        let climb = Climbing { climbing, wall_yaw_deg: 30.0, ..Climbing::default() };
        h.report_motion(me, Motion { feet, climb, grounded: !climbing, ..Motion::default() });
        h.tick();
    }

    #[test]
    fn a_pet_comes_down_the_rungs_behind_its_owner_and_up_again() {
        let e = grate();
        let (mut h, me, pet) = by_the_grate(&e);
        let [x, z] = rungs_xz(&e);
        let (top, foot) = (e.at[1], e.landing()[1]);
        for down in [true, false] {
            let mut last = h.fight().unit(pet).pos();
            let mut climbed = 0.0;
            for i in 0..=(18.0 / 0.1) as usize {
                let y = if down { top - i as f32 * 0.1 } else { foot + i as f32 * 0.1 };
                at(&mut h, me, [x, y, z], true);
                let p = h.fight().unit(pet).pos();
                let (level, off) = ((p[1] - top).abs().min((p[1] - foot).abs()) < 0.3, flat::dist(p, [x, z]));
                assert!(level || off < 0.05, "it goes up and down on the rungs only: {p:?}");
                assert!((p[1] - y).abs() < 6.0, "it keeps up: {p:?}, its owner at {y}");
                assert!((p[1] - last[1]).abs() < 0.3, "it never jumps: {last:?} to {p:?}");
                climbed += (p[1] - last[1]).abs();
                last = p;
            }
            assert!(climbed > 13.0, "it climbs while its owner does: {climbed}");
            let stands = if down { e.landing() } else { crate::dungeon::ladder::exit(&e) };
            for _ in 0..80 {
                at(&mut h, me, stands, false);
            }
            let p = h.fight().unit(pet).pos();
            assert!((p[1] - stands[1]).abs() < 0.3 && flat::dist(p, stands) < 3.0, "and stands beside them: {p:?}");
        }
    }

    #[test]
    fn a_pet_waits_at_the_foot_of_a_wall() {
        let (mut h, me, pet) = by_the_grate(&grate());
        let (from, was) = (h.player(me).unwrap().feet, h.fight().unit(pet).pos());
        let wall = |y: f32| [from[0] + 30.0, from[1] + y, from[2]];
        h.fight.set_pos(pet, [was[0] + 30.0, was[1], was[2]]);
        for i in 1..40 {
            at(&mut h, me, wall(i as f32 * 0.1), true);
        }
        assert_eq!(h.fight().unit(pet).pos()[1], was[1], "no pet floats up a wall");
        for _ in 0..40 {
            at(&mut h, me, wall(4.0), false);
        }
        assert!((h.fight().unit(pet).pos()[1] - from[1] - 4.0).abs() < 0.3, "it rejoins whoever got up");
    }
}
