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
//!
//! Now and then there is trouble (`roads.json` trouble, `Beat::trouble_at`):
//! one comes upon the pair in a fight with raiders, or dead on the road. When
//! and where follows from the clock too. The raiders are a group of their own
//! on the same road, there only while there is a fight.

use super::patrol::PatrolWalk;
use super::{Host, TICK_HZ};
use solvane_areas::life::roads::Found;
use solvane_base::flat;
use solvane_rules::UnitId;

impl PatrolWalk {
    fn length(&self) -> f32 {
        self.route.windows(2).map(|w| flat::dist(w[0], w[1])).sum()
    }

    /// Where it is `metres` along its round: 0 is the first point, its length
    /// the last, twice that when it is back.
    fn on_round(&self, metres: f32) -> Spot {
        let whole = self.length();
        let on = metres.rem_euclid(2.0 * whole);
        let back = on > whole;
        let mut left = if back { 2.0 * whole - on } else { on };
        let mut i = 0;
        while i + 2 < self.route.len() && left > flat::dist(self.route[i], self.route[i + 1]) {
            left -= flat::dist(self.route[i], self.route[i + 1]);
            i += 1;
        }
        let (a, b) = (self.route[i], self.route[i + 1]);
        let t = (left / flat::dist(a, b)).min(1.0);
        Spot {
            at: [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t),
            to: if back { i } else { i + 1 },
            back,
            yaw_deg: if back { flat::yaw_to(b, a) } else { flat::yaw_to(a, b) },
        }
    }

    fn put(&mut self, s: Spot) {
        (self.at, self.to, self.back, self.yaw_deg) = (s.at, s.to, s.back, s.yaw_deg);
    }
}

/// A place on a round, and which way it goes on from there.
struct Spot {
    at: [f32; 3],
    to: usize,
    back: bool,
    yaw_deg: f32,
}

/// Foes begin this far ahead of the pair they fall upon (m along the road).
const FOES_AHEAD_M: f32 = 9.0;
/// Farther than this in a second is a jump, not a walk (m).
const JUMP_M: f32 = 5.0;
/// Nobody jumps to a place this near a player: they would stand there of a sudden.
const UNSEEN_M: f32 = super::sleep::WAKE_M + 40.0;

impl Host {
    /// The trouble there is on `camp`'s road now, if any (`roads.json` trouble).
    fn trouble_on(&self, camp: usize) -> Option<Found> {
        self.camps.get(camp)?.beat.as_ref()?.trouble_at(self.clock_s)
    }

    /// Whether somebody of `camp` can be there now: who falls upon road
    /// guards is there only while there is a fight, and only once they got
    /// to its place unseen.
    pub(super) fn road_slot_out(&self, camp: usize) -> bool {
        if !self.camps.get(camp).and_then(|c| c.beat.as_ref()).is_some_and(|b| b.foes) {
            return true;
        }
        self.trouble_on(camp).is_some_and(|t| !t.dead)
            && (self.by_the_clock(camp).zip(self.patrols.get(&camp))).is_some_and(|(s, walk)| flat::dist(s.at, walk.at) < JUMP_M)
    }

    /// Whether one finds the guards of `camp` dead on their road now.
    pub(super) fn road_dead(&self, camp: usize) -> bool {
        self.camps.get(camp).is_some_and(|c| c.beat.is_some() && c.is_watch()) && self.trouble_on(camp).is_some_and(|t| t.dead)
    }

    /// Guard `unit` of `camp` was just put on the road: dead, if that is how
    /// one finds them this time. Nobody has earned anything by it.
    pub(super) fn lies_on_the_road(&mut self, camp: usize, unit: UnitId) {
        if !self.road_dead(camp) {
            return;
        }
        let now = self.time_s();
        self.fight.lay_dead(unit);
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.dead_since = Some(now);
        }
    }

    /// Dead guards lie as long as their turn of trouble lasts.
    pub(super) fn road_bodies(&self) -> Vec<UnitId> {
        let dead = self.patrols.keys().filter(|&&c| self.road_dead(c));
        dead.filter_map(|c| self.camp_mobs.get(c)).flatten().copied().collect()
    }

    /// Where the world's clock has a pair of guards. Their foes are where the
    /// fight is, and wait at the road's end while there is none.
    fn by_the_clock(&self, c: usize) -> Option<Spot> {
        let (beat, walk) = (self.camps[c].beat.as_ref()?, self.patrols.get(&c)?);
        let on = match self.trouble_on(c) {
            Some(t) => t.on + if beat.foes { FOES_AHEAD_M } else { 0.0 },
            None if beat.foes => 0.0,
            None => {
                let round = 2.0 * walk.length() as f64;
                (beat.phase as f64 * round + self.clock_s * walk.walk_mps as f64).rem_euclid(round) as f32
            }
        };
        Some(walk.on_round(on))
    }

    /// A pair of road guards just came into reach: it is where the world's
    /// clock says.
    pub(super) fn beat_installed(&mut self, c: usize) {
        if let Some((spot, walk)) = self.by_the_clock(c).zip(self.patrols.get_mut(&c)) {
            walk.put(spot);
        }
    }

    /// Pairs that nobody is near walk on, once a second. One that is not where
    /// the clock has it (it fought, or trouble begins or ends) gets there as
    /// soon as nobody can see it.
    pub(super) fn beat_tick(&mut self) {
        if !self.tick.is_multiple_of(TICK_HZ as u64) {
            return;
        }
        let asleep: Vec<usize> = (self.patrols.keys().copied())
            .filter(|&c| self.camps[c].beat.is_some() && self.camp_asleep(c))
            .collect();
        for c in asleep {
            let Some((spot, walk)) = self.by_the_clock(c).zip(self.patrols.get_mut(&c)) else {
                continue;
            };
            if flat::dist(spot.at, walk.at) > JUMP_M && self.players.values().any(|p| flat::dist(p.feet, spot.at) < UNSEEN_M) {
                continue;
            }
            walk.put(spot);
            self.refresh_patrol_cell(c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Intent, LifeLook, Motion, OpenGround};
    use super::*;
    use crate::encounters::{Camp, CampMob, Patrol};
    use solvane_areas::life::roads::{Beat, Trouble};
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
            beat: Some(Beat { road: "test".into(), line, reach_m: 25.0, phase, from: Population::Low, trouble: Trouble { every_s: 1000.0, ..Default::default() }, foes: false }),
            lantern: true,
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
        for second in 1..=200 {
            h.set_clock(100.0 + second as f64);
            (0..TICK_HZ as usize).for_each(|_| h.tick());
        }
        // 160 m to the end, and 120 m back.
        let p = h.patrol(c).unwrap();
        assert!((p.at[0] - 480.0).abs() < 2.0 && p.back, "{:?}", p.at);
        assert!((p.yaw_deg.abs() - 90.0).abs() < 0.1 && h.camp_asleep(c));
        let (h, c) = host_with(pair(0.25), 300.0);
        assert!((h.patrol(c).unwrap().at[0] - 480.0).abs() < 0.1, "a new start finds it there too");
    }

    #[test]
    fn nobody_sees_a_pair_jump_or_raiders_appear() {
        let (mut h, c) = host_with(pair(0.25), 100.0);
        let me = h.join("Ava", [480.0, 0.0, 240.0], 0.0);
        stand(&mut h, me, [480.0, 0.0, 240.0]);
        let at = h.patrol(c).unwrap().at;
        // The clock is turned: they would be 40 m on, 240 m from a player.
        h.set_clock(300.0);
        (0..TICK_HZ as usize).for_each(|_| h.tick());
        assert_eq!(h.patrol(c).unwrap().at, at);
        stand(&mut h, me, [480.0, 0.0, 270.0]);
        (0..TICK_HZ as usize).for_each(|_| h.tick());
        assert!((h.patrol(c).unwrap().at[0] - 480.0).abs() < 0.1);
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

    /// Always trouble: `dead` of 1 finds the pair dead, 0 finds it fighting.
    fn troubled(dead: f32) -> Host {
        let trouble = Trouble { every_s: 1000.0, chance: 1.0, dead, foes_over: 1 };
        let mut guards = pair(0.0);
        guards.beat.as_mut().unwrap().trouble = trouble;
        let mut foes = Camp { id: "road_test_0_foes".into(), lantern: false, ..guards.clone() };
        foes.beat.as_mut().unwrap().foes = true;
        for m in &mut foes.mobs {
            m.creature = "redjaw_scout".into();
            m.level = 9;
        }
        let on = guards.beat.as_ref().unwrap().trouble_at(0.0).unwrap().on;
        let (mut h, _) = host_with(guards, 0.0);
        let looks = foes.mobs.iter().map(|_| LifeLook { can: vec![], walk_mps: 1.4 }).collect();
        h.register_sleepy_camp(foes, None, looks, |_, _, _| Ok(0.0)).unwrap();
        let me = h.join("Ava", [on, 0.0, 150.0], 0.0);
        stand(&mut h, me, [on, 0.0, 150.0]);
        for _ in 0..(TICK_HZ as usize * 2) {
            h.tick();
        }
        h
    }

    #[test]
    fn now_and_then_they_are_in_a_fight_or_dead() {
        let h = troubled(0.0);
        let fighting = |id: &str| h.mobs().filter(|m| m.creature.contains(id)).filter(|m| h.fight().unit(m.unit).engaged()).count();
        assert_eq!((fighting("cartel"), fighting("redjaw")), (2, 2));

        let h = troubled(1.0);
        assert_eq!((lying(&h), h.mobs().count()), (2, 2), "two dead guards, and nobody else");
    }

    fn lying(h: &Host) -> usize {
        h.mobs().filter(|m| !m.gone() && m.dead_since.is_some() && m.creature.contains("cartel")).count()
    }

    #[test]
    #[ignore = "slow: 90 seconds of play"]
    fn the_dead_of_the_road_lie_there_for_long() {
        let mut h = troubled(1.0);
        for _ in 0..(TICK_HZ as usize * 90) {
            h.tick();
        }
        assert_eq!(lying(&h), 2, "they lie there longer than one who fell in a fight");
    }

    /// A guest who joins sees the same: which of them has the lantern, who lies dead.
    #[test]
    fn a_guest_sees_the_lantern_and_the_dead() {
        for dead in [0.0, 1.0] {
            let mut h = troubled(dead);
            let mut net = crate::host::Publisher::new();
            let me = h.join("Bo", [0.0, 0.0, 200.0], 0.0);
            let snap = net.snapshot(&h, 0.0);
            let guest = Host::from_snapshot(h.rules, OpenGround, "Downs", vec![], None, &snap, me).unwrap();
            let seen = |h: &Host| {
                let mut all: Vec<_> = h.mobs().map(|m| (m.creature.clone(), m.lantern, h.fight().unit(m.unit).alive())).collect();
                all.sort();
                all
            };
            assert_eq!(seen(&guest), seen(&h));
            assert_eq!(seen(&guest).iter().filter(|(_, lantern, _)| *lantern).count(), 1);
        }
    }

    /// How the ten peoples stand with every owner of a road when they begin:
    /// nobody's home, nor the way out of the first town, lies on roads whose
    /// guards hunt them. `--nocapture` prints the table.
    #[test]
    fn nobody_is_hunted_off_the_roads_of_their_home() {
        use solvane_areas::{life::roads::{Roads, NOBODY}, world::WorldMap};
        use solvane_rules::society::Guards;
        let (rules, data) = (rules(), solvane_base::repo::data());
        let map = WorldMap::load(&data, "Veridia").unwrap();
        let roads = Roads::load(&data, &map).unwrap();
        // The worst that any class of the people meets.
        let hunts = |race: &str, owner: &str| {
            rules.classes.keys().any(|class| {
                let standing = rules.starting_standing(race, class, None, owner).unwrap();
                rules.tier_of(standing).guards == Guards::Attack
            })
        };
        println!("{:28}{}", "", rules.races.keys().map(|r| format!("{r:>10}")).collect::<String>());
        for owner in roads.owners.keys() {
            let line: String = rules.races.keys().map(|r| format!("{:>10}", if hunts(r, owner) { "HUNTED" } else { "." })).collect();
            println!("{owner:28}{line}");
        }
        let mut shut = vec![];
        for place in map.places.iter().filter(|p| p.kind == "settlement") {
            // Whose road begins at the gate.
            let near = place.footprint_m.unwrap_or(60.0) + 40.0;
            let owners: Vec<&str> = (map.roads.iter())
                .filter_map(|r| {
                    let ends = [r.line[0], *r.line.last().unwrap()].map(|p| flat::dist(p, place.at) < near);
                    let on = &roads.roads[&r.id].stretches;
                    match ends {
                        [true, _] => on.first(),
                        [_, true] => on.last(),
                        _ => None,
                    }
                })
                .map(|s| s.owner.as_str())
                .collect();
            for race in rules.races.keys() {
                let home = place.id == "cinderwick" || place.people.as_deref() == Some(race.as_str());
                let open = |o: &&str| **o == *NOBODY || !hunts(race, o);
                let ways = owners.iter().filter(|o| open(o)).count();
                // From the first town every road is open; from home at least one.
                let need = if place.id == "cinderwick" { owners.len() } else { 1 };
                if home && !owners.is_empty() && ways < need {
                    shut.push(format!("{race} at {} ({owners:?})", place.id));
                }
            }
        }
        assert!(shut.is_empty(), "no way out: {shut:#?}");
    }
}
