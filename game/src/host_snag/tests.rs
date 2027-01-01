use super::*;
use crate::host::{Mechanism, OpenGround};
use crate::nav::WayBetween;
use crate::land::{BODY_RADIUS_M, land_walk_map, ordered_step};
use engine::prelude::{Vec3, World};
use engine::solids::Solid;

/// Each body goes where its orders say, among the solids of `world`, as the play loop does it.
struct Scene {
    h: Host,
    world: World,
    mob: UnitId,
    /// Whether it is given maps of the land's solids when it asks.
    maps: bool,
    frame: u32,
    /// The longest step it made in one frame, and its teleports.
    longest: f32,
    put: u32,
}

impl Scene {
    /// A scout at `at` after somebody who stands at `foe` and does not move.
    fn chase(solids: Vec<Solid>, at: Pos, foe: Pos) -> Self {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
        let mob = h.spawn_mob("redjaw_scout", 9, at, 0., usize::MAX, 0).unwrap();
        let me = h.join("Ava", foe, 0.);
        let foe = h.players[&me].unit;
        h.apply_intent(me, crate::intent::Intent::Cheat(crate::intent::Cheat::God(true)));
        h.fight.aggro(mob, foe);
        let mut world = World::new();
        world.add_solids(solids).unwrap();
        Self { h, world, mob, maps: true, frame: 0, longest: 0., put: 0 }
    }

    fn feet(&self) -> Pos {
        self.h.mobs[&self.mob].feet
    }

    fn step(&mut self) {
        let dt = 1. / 60.;
        if self.frame % 3 == 0 {
            self.h.tick();
        }
        self.frame += 1;
        let feet = Vec3::from_array(self.feet());
        let o = self.h.mob_order(self.mob, dt).unwrap();
        let (next, held) = match o.teleport {
            Some(t) => {
                self.put += 1;
                (Vec3::from_array(t), false)
            }
            None => ordered_step(&self.world, feet, &o, dt, |_| 0.),
        };
        if o.teleport.is_none() {
            self.longest = self.longest.max(feet.distance(next));
        }
        self.h.report_mob(self.mob, next.to_array(), held);
        if self.maps && held && self.h.wants_land_map(self.mob, next.to_array()) {
            self.h.add_land_map(std::sync::Arc::new(land_walk_map(&self.world, next, |_, _| 0.)));
        }
    }

    /// Runs for `s` seconds, or until the mob has its foe in front of it.
    fn run(&mut self, s: f32) -> bool {
        for _ in 0..(s * 60.) as u32 {
            self.step();
            if self.h.has_its_foe(self.mob) {
                return true;
            }
        }
        false
    }
}

/// Three walls round the south side: whoever comes from inside is held in the bag.
fn bag() -> Vec<Solid> {
    vec![
        Solid::cuboid([0., 1., 5.], [3., 1., 0.4], 0.),
        Solid::cuboid([-3., 1., 2.5], [0.4, 1., 2.9], 0.),
        Solid::cuboid([3., 1., 2.5], [0.4, 1., 2.9], 0.),
    ]
}

/// The stuck mob of 2026-12-27: something solid that no map of its ways knows.
#[test]
fn a_chaser_held_by_what_no_map_knows_slips_through() {
    let mut s = Scene::chase(bag(), [0., 0., 0.], [0., 0., 14.]);
    s.maps = false;
    assert!(!s.run(1.5), "nobody runs through a wall at once");
    assert!(s.feet()[2] < 4.6, "it was held: {:?}", s.feet());
    assert!(s.run(6.), "it got to its foe, not only to {:?}", s.feet());
    assert!(s.longest < 0.25, "it walked, without a jump: {} m", s.longest);
}

/// With a map of the bag it goes round, and cheats nobody.
#[test]
fn a_chaser_that_knows_a_way_round_takes_it() {
    let mut s = Scene::chase(bag(), [0., 0., 0.], [0., 0., 14.]);
    for _ in 0..600 {
        s.step();
        let inside = s.world.solid_blocks(Vec3::from_array(s.feet()), BODY_RADIUS_M - 0.01);
        assert!(!inside, "in the wall at {:?}", s.feet());
        if s.h.has_its_foe(s.mob) {
            return;
        }
    }
    panic!("it never came: {:?}", s.feet());
}

/// A hedge all round without a gate: the map says that there is no way.
#[test]
fn a_chaser_shut_in_by_a_hedge_comes_through_it() {
    let side = |x: f32, z: f32, yaw| Solid::cuboid([x, 0.9, z], [12., 0.9, 0.6], yaw);
    let ring = vec![side(0., 12., 0.), side(0., -12., 0.), side(12., 0., 90.), side(-12., 0., 90.)];
    let mut s = Scene::chase(ring, [0., 0., 0.], [3., 0., 22.]);
    assert!(s.run(15.), "still shut in at {:?}", s.feet());
    assert!(s.longest < 0.25, "it walked, without a jump: {} m", s.longest);
}

/// It stands inside a rock (put there, or the rock came later).
#[test]
fn a_chaser_inside_a_rock_comes_out() {
    let rock = vec![Solid::post([0., -0.5, 0.], 2.5, 3.), Solid::cuboid([1., 1., 1.], [2., 1., 2.], 30.)];
    let mut s = Scene::chase(rock, [0.3, 0., 0.2], [0., 0., 12.]);
    assert!(s.run(8.), "still in it at {:?}", s.feet());
}

#[test]
fn a_closed_gate_is_never_slipped_through() {
    let wall = |x: f32| Solid::cuboid([x, 1.5, 6.], [10., 1.5, 0.3], 0.);
    let gate = Solid::cuboid([0., 1.5, 6.], [1.5, 1.5, 0.1], 0.);
    let mut s = Scene::chase(vec![wall(-11.4), wall(11.4), gate], [0., 0., 0.], [0., 0., 12.]);
    s.maps = false;
    s.h.install_mechanism(Mechanism::grate("bars", [0., 0., 6.], 0., 3., 3.)).unwrap();
    assert!(!s.run(12.));
    assert!(s.feet()[2] < 6., "through the bars: {:?}", s.feet());
}

/// Under a rock's top there is no free ground to come out on.
#[test]
fn a_foe_on_a_rock_draws_nobody_into_it() {
    let mut s = Scene::chase(vec![Solid::post([0., -0.5, 10.], 4., 5.)], [0., 0., 0.], [0., 4.5, 10.]);
    s.run(10.);
    let d = flat::dist(s.feet(), [0., 0., 10.]);
    assert!(d >= 4. + BODY_RADIUS_M - 0.01, "in the rock, {d} m from its middle");
}

/// Whoever can hit over a fence stays on its side.
#[test]
fn a_foe_in_reach_over_a_fence_is_fought_from_there() {
    let fence = Solid::cuboid([0., 0.5, 5.], [20., 0.5, 0.05], 0.);
    let mut s = Scene::chase(vec![fence], [0., 0., 0.], [0., 0., 5.8]);
    s.run(10.);
    for _ in 0..300 {
        s.step();
    }
    assert!(s.feet()[2] < 5., "over the fence at {:?}", s.feet());
}

/// Walking home it slips through too. Where that is no use (its home is in the middle of a
/// thing too large to look through), it is put there.
#[test]
fn a_mob_always_gets_home() {
    let home = [0., 0., 30.];
    let walled: Vec<Solid> = bag();
    let buried = vec![Solid::post([0., -0.5, 30.], 9., 5.)];
    for (solids, put) in [(walled, 0), (buried, 1)] {
        let mut s = Scene::chase(solids, [0., 0., 0.], [0., 0., 200.]);
        s.maps = false;
        s.h.fight.reset(s.mob);
        let m = s.h.mobs.get_mut(&s.mob).unwrap();
        (m.home, m.returning) = (home, true);
        for _ in 0..60 * 25 {
            s.step();
        }
        assert!(flat::dist(s.feet(), home) < 1.05, "at {:?}", s.feet());
        assert!(!s.h.mobs[&s.mob].returning);
        assert_eq!(s.put, put);
    }
}

/// Two stood at arm's length with a post between them, and neither could strike (a wolf pup
/// under the stairs of Pineward, 2026-12-18): it comes on until it sees whom it fights.
#[test]
fn a_foe_in_reach_but_out_of_sight_is_not_waited_for() {
    /// Nobody sees across z = 6, but for who stands right before it.
    struct Screen;
    impl solvane_rules::fight::Space for Screen {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            flat::dist(a, b)
        }
        fn sees(&self, a: Pos, b: Pos) -> bool {
            (a[2] < 6.) == (b[2] < 6.) || (a[2] - b[2]).abs() < 1.2
        }
    }
    let mut s = Scene::chase(vec![], [0., 0., 5.], [0., 0., 6.9]);
    s.h.fight.set_space(Screen);
    let (mob, foe) = (s.mob, s.h.fight.unit(s.mob).target().unwrap());
    assert!(!s.h.fight.sees(mob, foe) && s.h.fight.gap(mob, foe) < 2.);
    assert!(s.run(5.), "it stands and waits at {:?}", s.feet());
}

/// Whom it chases stands two rooms on. Seconds until it is there, on the den's floors all the way.
fn runs_through_the_den(s: &mut Scene, most_s: f32) -> Option<f32> {
    for i in 0..(most_s * 60.) as u32 {
        s.step();
        assert!(crate::nav::caves::tests::in_den(s.feet()), "in the rock at {:?}", s.feet());
        if s.h.has_its_foe(s.mob) {
            return Some(i as f32 / 60.);
        }
    }
    None
}

fn in_the_den() -> Scene {
    let mut s = Scene::chase(vec![], [2., 0., 14.], [62., 0., 2.]);
    s.h.share_cave_ways(crate::nav::caves::tests::den());
    s
}

#[test]
#[ignore = "slow: a whole chase through a den, about 100 ms"]
fn a_chaser_crosses_a_den_room_by_room() {
    let mut s = in_the_den();
    let WayBetween::Metres(m) = s.h.way_between(s.feet(), [62., 0., 2.]) else { panic!("there is a way") };
    assert!((75.0..90.0).contains(&m), "{m}");
    let took = runs_through_the_den(&mut s, 40.).unwrap_or_else(|| panic!("it got only to {:?}", s.feet()));
    let run = s.h.fight.speed(s.mob);
    assert!(took < m / run * 1.25 + 1., "{took} s for {m} m at {run} m/s");
}

#[test]
fn a_door_in_a_den_stops_a_chaser_until_it_opens() {
    let mut s = in_the_den();
    let door = Mechanism::grate("bars", [44., 0., 14.5], 90., 3., 3.);
    s.h.install_mechanism(door).unwrap();
    assert_eq!(s.h.way_between(s.feet(), [62., 0., 2.]), WayBetween::Shut);
    assert_eq!(runs_through_the_den(&mut s, 6.), None);
    assert!(s.feet()[0] < 44., "through the bars: {:?}", s.feet());
}

#[test]
#[ignore = "slow: a whole chase into a den, about 100 ms"]
fn a_chaser_from_outside_comes_in_by_the_mouth() {
    use crate::nav::caves::tests::{den, in_den, DEN_MOUTH};
    let mut s = Scene::chase(vec![], [-12., 0., -8.], [30., 0., 14.]);
    s.h.share_cave_ways(den());
    let mut inside = false;
    for _ in 0..40 * 60 {
        s.step();
        if !inside && in_den(s.feet()) {
            inside = true;
            // (These walls are as thin as paper: beside one it counts as in. Straight on it would
            // cross one 9 m from the mouth.)
            assert!(flat::dist(s.feet(), DEN_MOUTH) < 4., "through the rock at {:?}", s.feet());
        }
        assert!(!inside || in_den(s.feet()), "in the rock at {:?}", s.feet());
        if s.h.has_its_foe(s.mob) {
            return;
        }
    }
    panic!("it got only to {:?}", s.feet());
}
