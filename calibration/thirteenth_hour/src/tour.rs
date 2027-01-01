//! Somebody on foot in the arch and in Ada's room, with the game's own rules
//! for heading, body and camera, and a walk that leads them over every side.
use super::{
    room::{Side, ENTRANCE, ROOM},
    ArchSite,
};
use engine::prelude::*;

/// As fast as the game's people run.
pub const RUN_MPS: f32 = 5.5;

/// A walker with the follow camera. Mutate only via Walker::step.
pub struct Walker {
    pub id: EntityId,
    upright: Upright,
    pub yaw_deg: f32,
    pitch_deg: f32,
}

/// One frame of the player's hands.
#[derive(Clone, Copy, Default)]
pub struct Hands {
    /// Right and ahead, each -1 to 1.
    pub walk: Vec2,
    /// Degrees.
    pub turn: f32,
    pub look: f32,
    pub jump: bool,
}

impl Walker {
    pub fn enter(world: &mut World, site: ArchSite) -> EngineResult<Self> {
        let at = site.threshold();
        let id = world.spawn_pivot(Place::new(at.x, at.y, at.z));
        world.add_character(id, Character::default().swims().climbs())?;
        Ok(Self {
            id,
            upright: Upright::default(),
            yaw_deg: -90.,
            pitch_deg: -4.,
        })
    }

    pub fn up(&self) -> Vec3 {
        self.upright.up()
    }

    /// How the body stands: its up and its front.
    pub fn stands(&self) -> Quat {
        standing(self.up(), self.yaw_deg)
    }

    pub fn step(
        &mut self,
        world: &mut World,
        hands: Hands,
        dt: f32,
    ) -> EngineResult<()> {
        let feet = world.world_transform(self.id)?.w_axis.truncate();
        self.yaw_deg += self.upright.follow(world.walk_up_at(feet), dt) - hands.turn;
        self.pitch_deg = (self.pitch_deg + hands.look).clamp(-60., 35.);
        let up = self.up();
        let ahead = self.stands() * Vec3::Z;
        let right = ahead.cross(up);
        let walk = hands.walk.clamp_length_max(1.) * RUN_MPS;
        world.walk(self.id, ahead * walk.y + right * walk.x)?;
        if hands.jump {
            world.jump(self.id, 5.)?;
        }
        let pitch = self.pitch_deg.to_radians();
        let forward = ahead * pitch.cos() + up * pitch.sin();
        let pivot = feet + up * 1.52;
        let far = 3.4;
        let room = world
            .cast_sphere_ignoring(pivot, -forward, 0.25, far, self.id)
            .map_or(far, |hit| (hit.distance - 0.1).max(0.6).min(far));
        let eye = super::clear_of_the_ground(world, pivot - forward * room, 0.95);
        world.look_first_person_up(eye, forward, up);
        Ok(())
    }
}

/// Leads a walker from place to place, over whatever lies between.
/// Mutate only via Tour::hands.
pub struct Tour {
    way: Vec<Vec3>,
    next: usize,
}

impl Tour {
    /// From the arch through the window and round every face of the room.
    pub fn visit(site: ArchSite) -> Self {
        let mut way = Self::way_in(site);
        way.extend(Self::all_sides(site));
        Self::new(way)
    }

    /// The same visit, then out onto the landing in ordinary gravity.
    pub fn round_trip(site: ArchSite) -> Self {
        let mut trip = Self::visit(site);
        trip.way.extend(Self::way_in(site).into_iter().rev());
        trip.way.push(site.threshold() + Vec3::X * 1.5);
        trip
    }

    pub fn next_stop(&self) -> usize {
        self.next
    }

    fn new(way: Vec<Vec3>) -> Self {
        Self { way, next: 0 }
    }

    /// From the bowl's landing up the arch, out of the window and through the
    /// porch into the room.
    pub(crate) fn way_in(site: ArchSite) -> Vec<Vec3> {
        let c = site.threshold();
        let foot = Vec3::new(c.x - super::LENGTH - 2., c.y, c.z);
        let mut way = vec![
            foot,
            foot + Vec3::new(-super::RADIUS, super::HEIGHT * 0.5, 0.),
            foot + Vec3::Y * super::HEIGHT,
        ];
        way.extend(
            super::room::passage()
                .into_iter()
                .map(|(p, _)| site.room() + Vec3::new(p.x, super::room::HALF, p.y)),
        );
        way
    }

    /// Over the room's six sides and back to where it began, past all that
    /// stands there: ahead, overhead, behind beside the porch, then over the
    /// two walls and twice across a corner.
    pub(crate) fn all_sides(site: ArchSite) -> Vec<Vec3> {
        let stops: [(Side, &[(f32, f32)]); 9] = [
            (ENTRANCE, &[(0., 4.)]),
            (Side::NORTH, &[(0.4, 5.4), (0., 0.), (0., -6.)]),
            (Side::FLOOR, &[(0.6, 5.2), (2.2, 3.4), (1.9, 0.4), (1.6, -2.4), (0.75, -5.)]),
            (Side::SOUTH, &[(-0.75, -5.6), (1.4, -4.), (1.6, -2.2), (2.1, 1.6), (4.2, 3.4), (6., 3.6)]),
            // The corner where floor, wall and north meet, straight across it.
            (Side::WEST, &[(-5., 3.8), (-2.4, 3.6), (-1.6, 0.), (2.4, -1.7), (2.45, -3.6), (2.5, -5.), (4.4, -5.3), (8.7, -8.7)]),
            (Side::FLOOR, &[(-8.2, 8.2), (-3., 6.), (0., 4.8), (2.2, 3.4), (3.9, 0.), (6., -1.)]),
            (Side::EAST, &[(1.2, -5.), (2., 0.), (2., 3.), (-0.6, 3.4), (-4.6, 3.9), (-8.7, 8.7)]),
            (Side::NORTH, &[(4.4, 6.4), (3.2, 4.4), (0.3, 5.)]),
            (ENTRANCE, &[(0., 4.), (0., 0.)]),
        ];
        (stops.into_iter())
            .flat_map(|(side, at)| at.iter().map(move |&(u, v)| ROOM.at(side, u, v).0))
            .map(|p| site.room() + p)
            .collect()
    }

    /// What the hands of somebody who `stands` like this do to get on.
    /// `None` once they are there.
    pub fn hands(&mut self, stands: Quat, feet: Vec3) -> Option<Hands> {
        let up = stands * Vec3::Y;
        while (*self.way.get(self.next)?).distance(feet) < 0.9 {
            self.next += 1;
        }
        let to = self.way[self.next] - feet;
        let flat = (to - up * to.dot(up)).normalize_or_zero();
        let ahead = stands * Vec3::Z;
        let off = up
            .dot(ahead.cross(flat))
            .atan2(ahead.dot(flat))
            .to_degrees();
        Some(Hands {
            walk: Vec2::Y * if off.abs() < 50. { 1. } else { 0. },
            turn: -off.clamp(-2., 2.),
            ..Default::default()
        })
    }
}

/// The ground of the whole way with its glass and its up, for tests and for
/// the scene.
pub fn build(world: &mut World, site: ArchSite) -> EngineResult<()> {
    let settings = world.physics_settings();
    world.set_physics_settings(PhysicsSettings {
        ground: PhysicsGround::None,
        ..settings
    })?;
    let landing = site.threshold() - Vec3::Y * 0.3;
    world.add_collider_box(
        Place::new(landing.x + 1., landing.y, landing.z),
        Vec3::new(3., 0.25, 4.),
    )?;
    let deck = world.place_prepared(super::deck()?.prepare(), site.place())?;
    let room = site.room();
    let ground = world.place_prepared(site.ground()?, Place::new(room.x, room.y, room.z))?;
    for id in [deck, ground] {
        world.add_body(id, Body::fixed().shape(BodyShape::Mesh))?;
        world.set_unseen(id, true)?;
    }
    for (place, half) in site.barriers() {
        world.add_collider_box(place, half)?;
    }
    world.add_walk_surface(site);
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::room::SIDES;

    const DT: f32 = 1. / 60.;

    pub(crate) struct Walk {
        pub world: World,
        pub site: ArchSite,
        pub me: Walker,
        seen: Option<(Quat, Quat)>,
        /// The most the body and the view turned in one frame, without what
        /// the hands turned them (degrees).
        most: [f32; 2],
    }

    impl Walk {
        pub fn new() -> EngineResult<Self> {
            let mut world = World::new();
            // As far from the origin as the palace is.
            let site = ArchSite::west_of(Vec3::new(-1514., 121., 3450.));
            build(&mut world, site)?;
            let me = Walker::enter(&mut world, site)?;
            Ok(Self {
                world,
                site,
                me,
                seen: None,
                most: [0.; 2],
            })
        }

        fn step(&mut self, hands: Hands) -> EngineResult<CharacterState> {
            self.me.step(&mut self.world, hands, DT)?;
            let cam = self.world.camera();
            let view = Quat::from_mat4(&cam.view_matrix());
            let now = (self.me.stands(), view);
            if let Some(last) = self.seen.replace(now) {
                let deg = |a: Quat, b: Quat| a.angle_between(b).to_degrees() - hands.turn.abs();
                self.most[0] = self.most[0].max(deg(last.0, now.0));
                self.most[1] = self.most[1].max(deg(last.1, now.1));
            }
            self.world.tick_physics(DT);
            Ok(self.world.character(self.me.id).unwrap())
        }

        /// Runs and jumps about for `frames` with hands that know no way and
        /// frames of any length, and now and then somebody else makes the
        /// character anew. Where it hung in the air for a second.
        pub fn wander(&mut self, seed: u64, frames: usize) -> EngineResult<Vec<(Vec3, String)>> {
            let mut dice = engine::rng::SplitMix64::new(seed);
            let mut roll = move || (dice.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
            let (mut hands, mut left, mut air, mut found) = (Hands::default(), 0, 0., vec![]);
            let (mut was, mut back) = (Vec3::ZERO, 0);
            for _ in 0..frames {
                if left == 0 {
                    left = 5 + (roll() * 80.) as usize;
                    hands.walk = Vec2::new(roll() * 2. - 1., 1.3 - roll() * 1.6);
                    hands.turn = (roll() - 0.5) * 5.;
                }
                left -= 1;
                hands.jump = roll() < 0.03;
                if roll() < 0.001 {
                    self.world.remove_character(self.me.id);
                    self.world.add_character(self.me.id, Character::default().swims().climbs())?;
                }
                let dt = if roll() < 0.05 { 0.1 } else { 0.005 + roll() * 0.02 };
                self.me.step(&mut self.world, hands, dt)?;
                self.world.tick_physics(dt);
                let now = self.world.character(self.me.id).unwrap();
                let moved = now.feet.distance(was);
                was = now.feet;
                air = if now.grounded || moved > 0.02 { 0. } else { air + dt };
                let at = now.feet - self.site.room();
                if now.put_back > back {
                    found.push((at, format!("put back {now:?}")));
                }
                back = now.put_back;
                if air > 1. {
                    found.push((at, format!("{at:.2} {now:?}")));
                    air = 0.;
                }
                // Out of the window and through the arch's glass end, which
                // the palace closes and this world does not.
                if !self.site.contains(now.feet) {
                    let (back, up) = ROOM.at(ENTRANCE, 0., 4.);
                    let back = self.site.room() + back + up * 0.05;
                    self.world.set_place(self.me.id, Place::new(back.x, back.y, back.z))?;
                }
            }
            Ok(found)
        }

        /// Follows the way; how many frames it took.
        pub fn follow(&mut self, way: Vec<Vec3>) -> EngineResult<usize> {
            let mut tour = Tour::new(way);
            let mut lost = 0;
            for frame in 0..6000 {
                let feet = self.world.character(self.me.id).unwrap().feet;
                let Some(hands) = tour.hands(self.me.stands(), feet) else {
                    return Ok(frame);
                };
                let now = self.step(hands)?;
                if let Some(Underfoot { up, high }) = self.world.underfoot(now.feet) {
                    assert!(
                        high.abs() < 0.1,
                        "{high} m over the ground at stop {}: {now:?}",
                        tour.next
                    );
                    assert!(up.dot(now.up) > 0.995, "{up} at {now:?}");
                    assert!(self.world.camera().up().dot(up) > 0.98);
                }
                lost = if now.grounded { 0 } else { lost + 1 };
                assert!(lost < 4, "in the air at stop {}: {now:?}", tour.next);
            }
            panic!(
                "never came to stop {}: {:?}",
                tour.next,
                self.world.character(self.me.id)
            );
        }
    }

    #[test]
    fn visits_share_the_same_six_sides_before_the_way_home() {
        let site = ArchSite::west_of(Vec3::ZERO);
        let mut visit = Tour::visit(site);
        let home = Tour::round_trip(site);
        assert!(home.way.starts_with(&visit.way));
        assert_eq!(home.way.last(), Some(&(site.threshold() + Vec3::X * 1.5)));
        let room = &visit.way[Tour::way_in(site).len()..];
        for normal in [Vec3::X, Vec3::Y, Vec3::Z, -Vec3::X, -Vec3::Y, -Vec3::Z] {
            assert!(room.iter().any(|&p| site.underfoot(p).is_some_and(|s| s.up.dot(normal) > 0.999)));
        }
        let first = visit.way[0];
        let _ = visit.hands(Quat::IDENTITY, first);
        assert_eq!(visit.next_stop(), 1);
    }

    /// From the landing over all six sides, twice across a corner, and back
    /// down to the landing. Nothing jolts, and one stands upright again.
    #[test]
    fn six_floors_and_home_again() -> EngineResult<()> {
        let mut walk = Walk::new()?;
        let site = walk.site;
        let way_in = Tour::way_in(site);
        walk.follow(way_in.clone())?;
        walk.follow(Tour::all_sides(site))?;
        let mut home = way_in;
        home.reverse();
        home.push(site.threshold() + Vec3::X * 1.5);
        walk.follow(home)?;
        let end = walk.world.character(walk.me.id).unwrap();
        assert!(
            end.up.y > 0.9999 && walk.world.underfoot(end.feet).is_none(),
            "{end:?}"
        );
        // A run over a curve of 5 m turns body and view by 1.05 degrees a frame.
        println!("most in a frame, body and view: {:?}", walk.most);
        assert!(walk.most[0] < 1.6 && walk.most[1] < 1.6, "{:?}", walk.most);
        Ok(())
    }

    /// Halfway up a wall one can stop, turn round, walk sideways and go back.
    #[test]
    fn a_stop_and_a_turn_on_a_curve() -> EngineResult<()> {
        let mut walk = Walk::new()?;
        walk.follow(Tour::way_in(walk.site))?;
        walk.follow(vec![walk.site.room() + ROOM.at(ENTRANCE, 0., 9.8).0])?;
        let feet = |w: &Walk| w.world.character(w.me.id).unwrap().feet;
        let hands = |walk: Vec2, turn: f32| Hands {
            walk,
            turn,
            ..Default::default()
        };
        let mut go = |n: usize, h: Hands| -> EngineResult<Vec3> {
            for _ in 0..n {
                let now = walk.step(h)?;
                assert!(now.grounded, "{now:?}");
            }
            Ok(feet(&walk))
        };
        go(20, hands(Vec2::ZERO, 0.))?;
        let stop = go(1, hands(Vec2::ZERO, 0.))?;
        assert!(go(120, hands(Vec2::ZERO, 0.))?.distance(stop) < 0.02);
        // Right round on the spot, then sideways along the curve and back.
        assert!(go(180, hands(Vec2::ZERO, 2.))?.distance(stop) < 0.02);
        let aside = go(60, hands(Vec2::X, 0.))?;
        assert!(
            (aside.y - stop.y).abs() < 0.1 && aside.distance(stop) > 4.,
            "{stop} {aside}"
        );
        assert!(go(60, hands(Vec2::NEG_X, 0.))?.distance(stop) < 0.2);
        // Backwards down to the level again.
        let back = go(60, hands(Vec2::NEG_Y, 0.))?;
        assert!(
            back.y > walk.site.room().y + crate::room::HALF - 0.1,
            "{back}"
        );
        assert!(walk.most[0] < 1.6 && walk.most[1] < 1.6, "{:?}", walk.most);
        Ok(())
    }

    /// Whoever jumps comes down on the side they left or, over a curve, a
    /// little further along it, and nobody hangs in the middle of the room.
    #[test]
    fn a_jump_comes_down_and_the_middle_lets_go() -> EngineResult<()> {
        let mut walk = Walk::new()?;
        walk.follow(Tour::way_in(walk.site))?;
        let room = walk.site.room();
        for (name, side) in SIDES {
            for (v, run) in [(0., 0.), (-3., 1.), (-6.5, 1.)] {
                let (at, up) = ROOM.at(side, 5., v);
                // Room to turn over in, from the side before.
                let at = room + at + up * 2.5;
                walk.world
                    .set_place(walk.me.id, Place::new(at.x, at.y, at.z))?;
                for _ in 0..110 {
                    walk.step(Hands::default())?;
                }
                let mut air = 0;
                for frame in 0..110 {
                    let now = walk.step(Hands {
                        walk: Vec2::Y * run,
                        jump: frame == 0,
                        ..Default::default()
                    })?;
                    air += usize::from(!now.grounded);
                }
                let now = walk.world.character(walk.me.id).unwrap();
                assert!(
                    now.grounded && (30..90).contains(&air),
                    "{name} {v}: {air}, {now:?}"
                );
            }
        }
        for off in [Vec3::ZERO, Vec3::new(1., 1., 1.), Vec3::new(-2., 2., 0.1)] {
            let at = room + off;
            walk.world
                .set_place(walk.me.id, Place::new(at.x, at.y, at.z))?;
            for _ in 0..150 {
                walk.step(Hands::default())?;
            }
            assert!(walk.world.character(walk.me.id).unwrap().grounded, "{off}");
        }
        Ok(())
    }
}
