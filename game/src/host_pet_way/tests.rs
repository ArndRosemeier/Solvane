use super::*;
use crate::host::{Intent, Kit, Motion, OpenGround};
use crate::nav::WalkMap;
use solvane_rules::fight::{Depths, FightEvent, PetCommand, Space};
use solvane_rules::test_rules;
use std::sync::Arc;

const ROAD: f32 = 32.0;
const LOW: f32 = 24.0;
const SEA: Depths = Depths { ground: -20.0, float: -1.3 };

/// A road over the sea with a gallery hung below its side, as on the Concord Span: a landing at
/// the road, a stair down along it and the walk, with a gap between them and the road.
fn deck(x: f32, z: f32) -> Option<f32> {
    let within = |w: f32, e: f32, n: f32, s: f32| (w..=e).contains(&x) && (n..=s).contains(&z);
    if within(-6.0, 6.0, 0.0, 60.0) || within(6.0, 10.8, 5.0, 10.0) {
        Some(ROAD)
    } else if within(7.4, 10.8, 10.0, 23.0) {
        Some(ROAD + (LOW - ROAD) * (z - 10.0) / 13.0)
    } else {
        within(7.4, 18.0, 23.0, 50.0).then_some(LOW)
    }
}

struct Span;
impl Space for Span {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        OpenGround.distance(a, b)
    }
    fn ground_y(&self, at: Pos) -> f32 {
        self.depths(at, 1.7).float
    }
    fn depths(&self, [x, y, z]: Pos, _: f32) -> Depths {
        deck(x, z).filter(|h| y >= *h - 0.65).map_or(SEA, Depths::dry)
    }
}

struct Scene {
    h: Host,
    who: PlayerId,
    me: UnitId,
    pet: UnitId,
    /// The longest way the pet went in one tick.
    longest: f32,
}

impl Scene {
    fn on_the_road(feet: Pos, map: bool) -> Self {
        let mut h = Host::new(test_rules(), Span, "Cinderwick", vec![]);
        if map {
            let map = WalkMap::decks([-20.0, 0.0, 20.0, 60.0], std::iter::empty(), deck);
            h.routes.set_built(vec![(ROAD, Arc::new(map))]);
        }
        let who = h.join_as("Ava", Kit::new("magician", "human", 10), feet, 0.0).unwrap();
        let me = h.player(who).unwrap().unit;
        h.fight.set_unhurt(me, true);
        let pet = h.fight.restore_pet(me, "earth_elemental").unwrap();
        let beside = h.pet_side(h.player(who).unwrap(), pet);
        h.fight.set_pos(pet, beside);
        Self { h, who, me, pet, longest: 0.0 }
    }

    fn pet(&self) -> Pos {
        self.h.fight.unit(self.pet).pos()
    }

    /// One tick, after which the pet stands on a deck.
    fn step(&mut self) {
        let before = self.pet();
        self.h.tick();
        let [x, y, z] = self.pet();
        self.longest = self.longest.max(flat::dist(before, self.pet()));
        let floor = deck(x, z).unwrap_or(SEA.float);
        assert!((y - floor).abs() < 0.7, "in the air or the sea at {:?}, before at {before:?}", self.pet());
        assert!(floor > 0.0, "off the bridge at {:?}, before at {before:?}", self.pet());
    }

    /// Sends the pet at a drake in the nest. Seconds until it strikes.
    fn sent_to_the_nest(&mut self) -> Option<f32> {
        let nest = [14.0, LOW, 45.0];
        let drake = self.h.spawn_mob("redjaw_scout", 9, nest, 0.0, 0, 0).unwrap();
        self.h.fight.set_unhurt(drake, true);
        self.h.apply_intent(self.who, Intent::Target(Some(drake as u32)));
        self.h.apply_intent(self.who, Intent::Pet(PetCommand::Attack));
        (0..(30.0 * TICK_HZ) as usize).find_map(|i| {
            // It stays in its nest.
            self.h.report_mob(drake, nest, true);
            self.step();
            let hits = |e: &crate::host::Event| {
                matches!(e, crate::host::Event::Fight(FightEvent::Swing { unit, target }) if (*unit, *target) == (self.pet, drake))
            };
            self.h.take_events().iter().any(|e| hits(&e.event)).then_some(i as f32 / TICK_HZ)
        })
    }

    fn walk(&mut self, feet: Pos) {
        self.h.report_motion(self.who, Motion { feet, grounded: true, ..Motion::default() });
        self.step();
    }
}

/// Arnd (2026-12-28): a pet sent at the drakes under the bridge never got there.
#[test]
fn a_pet_sent_under_the_bridge_takes_the_stair() {
    let mut s = Scene::on_the_road([3.0, ROAD, 45.0], true);
    let took = s.sent_to_the_nest().expect("it strikes the drake");
    assert!(took > 8.0, "that is the way round by the stair, not {took} s");
    assert!(s.longest < 0.6, "it walked, without a leap: {} m", s.longest);
}

#[test]
fn a_pet_that_knows_no_way_comes_across_after_a_while() {
    let mut s = Scene::on_the_road([3.0, ROAD, 45.0], false);
    let took = s.sent_to_the_nest().expect("it strikes the drake");
    assert!((TO_FOE_S..TO_FOE_S + 6.0).contains(&took), "after {took} s");
}

#[test]
fn a_pet_follows_down_the_stair_and_up_again_and_never_over_the_edge() {
    // With the drop at its heel side.
    let mut s = Scene::on_the_road([5.6, ROAD, 40.0], true);
    let mut way = vec![[5.6, 40.0], [-5.6, 40.0], [5.0, 7.5], [9.1, 7.5], [9.1, 24.0], [14.0, 45.0]];
    for _ in 0..2 {
        for leg in way.windows(2) {
            let n = (flat::dist(leg[0], leg[1]) / (5.0 / TICK_HZ)).ceil();
            for i in 0..=n as usize {
                let t = i as f32 / n;
                let [x, z] = [0, 1].map(|k| leg[0][k] + (leg[1][k] - leg[0][k]) * t);
                s.walk([x, deck(x, z).unwrap(), z]);
            }
        }
        let feet = s.h.player(s.who).unwrap().feet;
        for _ in 0..60 {
            s.walk(feet);
        }
        let apart = s.h.fight.distance(s.me, s.pet);
        assert!(apart < 2.5, "{apart} m from its owner at {feet:?}, at {:?}", s.pet());
        way.reverse();
    }
}

/// Arnd (2026-12-28): the drakes chased him off the bridge, fell into the sea and were lost.
/// Right under its nest a mob is not at home.
#[test]
fn a_drake_in_the_sea_under_its_nest_gets_home() {
    let mut h = Host::new(test_rules(), Span, "Cinderwick", vec![]);
    let nest = [14.0, LOW, 45.0];
    let drake = h.spawn_mob("redjaw_scout", 9, nest, 0.0, 0, 0).unwrap();
    let m = h.mobs.get_mut(&drake).unwrap();
    (m.feet, m.water, m.returning) = ([10.0, SEA.float, 45.0], Some(true), true);
    h.fight.set_pos(drake, [10.0, SEA.float, 45.0]);
    let home = (0..(20.0 * TICK_HZ) as usize).any(|_| {
        h.tick();
        crate::standalone::move_mobs(&mut h, 1.0 / TICK_HZ, &|_, at| Span.depths(at, 1.6));
        !h.mob(drake).unwrap().returning
    });
    let m = h.mob(drake).unwrap();
    assert!(home && (m.feet[1] - LOW).abs() < 0.1, "at {:?}, returning: {}", m.feet, m.returning);
}

/// Its owner is one room on, behind the rock: the way there is twice as long as the line.
#[test]
fn a_pet_and_a_companion_go_round_by_the_rooms_of_a_den() {
    use crate::nav::caves::tests::{den, in_den};
    let mut h = Host::new(test_rules(), OpenGround, "Warrens", vec![]);
    h.share_cave_ways(den());
    let there = [28.0, 0.0, 12.0];
    let who = h.join_as("Ava", Kit::new("magician", "human", 10), there, 0.0).unwrap();
    let me = h.player(who).unwrap().unit;
    let pet = h.fight.restore_pet(me, "earth_elemental").unwrap();
    h.fight.set_pos(pet, [12.0, 0.0, 12.0]);
    let mut longest = 0.0f32;
    for _ in 0..12 * 60 {
        let before = h.fight.unit(pet).pos();
        h.tick();
        let at = h.fight.unit(pet).pos();
        assert!(in_den(at), "the pet is in the rock at {at:?}");
        longest = longest.max(flat::dist(before, at));
    }
    let left = flat::dist(h.fight.unit(pet).pos(), there);
    assert!(left < 4.0 && longest < 1.0, "{left} m from its owner, {longest} m in one tick");
    // (A companion asks for its next corner like this: `coop_tactics.rs`.)
    let mut at = [12.0, 0.0, 12.0];
    for _ in 0..400 {
        let to = h.route_steer_below(me, at, there, false);
        at = walks(at, [to[0], to[2]], 0.25);
        assert!(in_den(at), "the companion is in the rock at {at:?}");
    }
    assert!(flat::dist(at, there) < 0.5, "{at:?}");
}
