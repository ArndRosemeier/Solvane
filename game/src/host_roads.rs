//! Road guards on the host: the pairs that walk a road for its owner
//! (`data/world/<map>/roads.json`, planned by `solvane_areas::life::roads`).
//!
//! A pair is a patrol ([`PatrolWalk`]) with a [`Beat`]: it belongs to its
//! owner's watch, so it fights every monster, outlaw and enemy of the owner
//! that comes near its road, meets a player by their standing, and goes back
//! to its walk (host_factions.rs, `watch_notice`). What this file adds is
//! that it is really under way: where a pair is follows from the world's
//! clock, whether anybody is near or not. So one meets it somewhere else
//! each time, and every start of the same world agrees where.

use super::patrol::PatrolWalk;
use super::{Host, TICK_HZ};
use solvane_base::flat;

impl PatrolWalk {
    fn length(&self) -> f32 {
        self.route.windows(2).map(|w| flat::dist(w[0], w[1])).sum()
    }

    /// How far it is on its round: 0 at the first point, its length at the
    /// last, twice that when it is back.
    fn on_round(&self) -> f32 {
        let before: f32 = self.route[..=self.to].windows(2).map(|w| flat::dist(w[0], w[1])).sum();
        let left = flat::dist(self.at, self.route[self.to]);
        if self.back {
            2.0 * self.length() - (before + left)
        } else {
            before - left
        }
    }

    /// Puts it `metres` along its round ([`Self::on_round`]), facing its way.
    fn put_on_round(&mut self, metres: f32) {
        let whole = self.length();
        let on = metres.rem_euclid(2.0 * whole);
        self.back = on > whole;
        let mut left = if self.back { 2.0 * whole - on } else { on };
        let last = self.route.len() - 2;
        for i in 0..=last {
            let (a, b) = (self.route[i], self.route[i + 1]);
            let long = flat::dist(a, b);
            if left <= long || i == last {
                let t = (left / long).min(1.0);
                self.at = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
                self.to = if self.back { i } else { i + 1 };
                self.yaw_deg = if self.back { flat::yaw_to(b, a) } else { flat::yaw_to(a, b) };
                return;
            }
            left -= long;
        }
    }
}

impl Host {
    /// A pair of road guards just came into reach: it is where the world's
    /// clock says.
    pub(super) fn beat_installed(&mut self, c: usize) {
        let (Some(beat), Some(walk)) = (&self.camps[c].beat, self.patrols.get_mut(&c)) else {
            return;
        };
        let round = 2.0 * walk.length() as f64;
        let on = (beat.phase as f64 * round + self.clock_s * walk.walk_mps as f64).rem_euclid(round);
        walk.put_on_round(on as f32);
    }

    /// Pairs that nobody is near walk on, once a second.
    pub(super) fn beat_tick(&mut self) {
        if !self.tick.is_multiple_of(TICK_HZ as u64) {
            return;
        }
        let asleep: Vec<usize> = (self.patrols.keys().copied())
            .filter(|&c| self.camps[c].beat.is_some() && self.camp_asleep(c))
            .collect();
        for c in asleep {
            if let Some(walk) = self.patrols.get_mut(&c) {
                walk.put_on_round(walk.on_round() + walk.walk_mps);
            }
            self.refresh_patrol_cell(c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Intent, LifeLook, Motion, OpenGround};
    use super::*;
    use crate::encounters::{Camp, CampMob, Patrol};
    use solvane_areas::life::roads::Beat;
    use solvane_areas::overland_cells::Population;
    use solvane_rules::test_rules as rules;

    /// A pair on a straight road of 600 m along +X.
    fn pair(phase: f32) -> Camp {
        let mob = |creature: &str, at| CampMob { creature: creature.into(), level: 12, at, ..Camp::post(String::new(), String::new(), [0.0; 2], creature.into(), 12).mobs[0].clone() };
        let line = vec![[0.0, 0.0], [200.0, 0.0], [400.0, 0.0], [600.0, 0.0]];
        Camp {
            id: "road_test_0".into(),
            name: "Road guards".into(),
            sleeps: true,
            patrol: Some(Patrol { route: line.clone(), pause_s: [5.0, 5.0], floors: None }),
            mobs: vec![mob("cartel_road_guard", [0.0, 0.0]), mob("cartel_road_archer", [1.3, 0.8])],
            beat: Some(Beat { road: "test".into(), line, reach_m: 25.0, phase, from: Population::Low }),
            ..Camp::empty()
        }
    }

    fn host_with(camp: Camp, clock: f64) -> (Host, usize) {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        h.set_clock(clock);
        let looks = camp.mobs.iter().map(|_| LifeLook { can: vec![], walk_mps: 1.4 }).collect();
        let c = h.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0)).unwrap();
        (h, c)
    }

    fn stand(h: &mut Host, who: super::super::PlayerId, feet: [f32; 3]) {
        h.report_motion(who, Motion { feet, grounded: true, velocity: [0.0; 3], ..Default::default() });
    }

    #[test]
    fn a_pair_is_where_the_clock_says_and_walks_on_unseen() {
        let (mut h, c) = host_with(pair(0.25), 100.0);
        // A quarter of 1200 m, and 100 s at 1.4 m/s.
        assert!((h.patrol(c).unwrap().at[0] - 440.0).abs() < 0.1);
        for _ in 0..(TICK_HZ as usize * 200) {
            h.tick();
        }
        // 160 m to the end, and 120 m back.
        let p = h.patrol(c).unwrap();
        assert!((p.at[0] - 480.0).abs() < 2.0 && p.back, "{:?}", p.at);
        assert!((p.yaw_deg.abs() - 90.0).abs() < 0.1 && h.camp_asleep(c));
        let (h, c) = host_with(pair(0.25), 300.0);
        assert!((h.patrol(c).unwrap().at[0] - 480.0).abs() < 0.1, "a new start finds it there too");
    }

    #[test]
    fn they_fight_what_comes_near_the_road_and_leave_the_rest() {
        let (mut h, c) = host_with(pair(0.0), 0.0);
        let me = h.join("Ava", [30.0, 0.0, 60.0], 0.0);
        h.apply_intent(me, Intent::Target(None));
        stand(&mut h, me, [30.0, 0.0, 60.0]);
        h.tick();
        let guards: Vec<_> = h.mobs().filter(|m| m.camp == c).map(|m| m.unit).collect();
        assert_eq!(guards.len(), 2, "they wake as a player comes near");
        // A gnoll 32 m beside the road is let be, one 15 m beside it is not.
        let far = h.spawn_mob("redjaw_scout", 9, [0.0, 0.0, -32.0], 0.0, 90, 0).unwrap();
        h.tick();
        assert!(guards.iter().all(|g| !h.fight().unit(*g).engaged()));
        let near = h.spawn_mob("redjaw_scout", 9, [0.0, 0.0, -15.0], 0.0, 91, 0).unwrap();
        h.tick();
        assert!(guards.iter().all(|g| h.fight().unit(*g).target() == Some(near)));
        assert!(!h.fight().unit(far).engaged());
    }
}
