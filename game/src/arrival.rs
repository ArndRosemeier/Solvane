//! A player put down far away at once (getting up at home after dying, a
//! guest put where the host says). The ground streams in round the camera
//! over a few frames; a character put there before it is loaded stands on
//! nothing and falls through the world (Arnd, 2026-12-08: "After being
//! slain, I spawn such that I fall below the world"). So the body waits
//! where it was put, out of the physics, until the solid ground under it is
//! loaded, then it is a walking character again.

use engine::prelude::*;

/// How long the ground may take to load under a body put down far away.
/// Past it the game stops with an error: a world whose ground never comes
/// is broken, and a player falling forever would hide it.
pub const GROUND_WAIT_S: f32 = 60.0;

/// Whether the solid ground under `at` is loaded (always, without a stream).
pub fn ground_loaded(world: &World, at: Vec3) -> bool {
    world.stream().is_none_or(|s| s.ground_ready_at(at))
}

/// A body that waits for the ground under it.
#[derive(Debug, Default)]
pub struct Arrival {
    waiting: Option<Waiting>,
}

#[derive(Debug)]
struct Waiting {
    at: Vec3,
    character: Character,
    waited_s: f32,
}

impl Arrival {
    /// Whether the body is waiting for its ground (no walking, no jumping).
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// `me` has just been put at `at` (feet). If the ground there is not
    /// loaded (`ground`), it leaves the physics until it is; `character`
    /// is how it walks again then.
    pub fn put(
        &mut self,
        world: &mut World,
        me: EntityId,
        at: Vec3,
        ground: bool,
        character: Character,
    ) -> EngineResult<()> {
        if ground {
            // (Put again while waiting, and the ground is there already.)
            if self.waiting.take().is_some() {
                world.add_character(me, character)?;
            }
            return Ok(());
        }
        if world.is_character(me) {
            world.remove_character(me);
        }
        self.waiting = Some(Waiting {
            at,
            character,
            waited_s: 0.0,
        });
        Ok(())
    }

    /// Every frame: `ground` says whether the ground under the waiting body
    /// is loaded now. Returns whether it is still waiting.
    pub fn tick(
        &mut self,
        world: &mut World,
        me: EntityId,
        ground: bool,
        dt: f32,
    ) -> EngineResult<bool> {
        let Some(w) = self.waiting.as_mut() else {
            return Ok(false);
        };
        if !ground {
            w.waited_s += dt;
            if w.waited_s > GROUND_WAIT_S {
                return Err(EngineError::InvalidValue(format!(
                    "the ground at {:.0} {:.0} never loaded ({GROUND_WAIT_S} s): the player cannot be put down there",
                    w.at.x, w.at.z
                )));
            }
            return Ok(true);
        }
        let w = self.waiting.take().expect("waiting");
        world.add_character(me, w.character)?;
        Ok(false)
    }

    /// Where the waiting body is held, if it waits.
    pub fn held_at(&self) -> Option<Vec3> {
        self.waiting.as_ref().map(|w| w.at)
    }
}

/// How far over the feet [`out_of_the_ground`] looks for the ground.
pub const OUT_OF_GROUND_M: f32 = 1.5;

/// Feet put down at once (out of a portal's far end) on top of the solid
/// ground, should they be in it: a character started inside the ground
/// cannot move at all and never stands (Arnd, 2026-12-10, out of the Gate
/// on Beacon Hill's slope: "stuck, can't move at all", "says that I am in
/// the air"). The loaded colliders say where the ground is (a ray down from
/// [`OUT_OF_GROUND_M`] over the feet, about head high); `land_y` (the land's height there)
/// where none are loaded.
pub fn out_of_the_ground(world: &World, me: EntityId, feet: Vec3, land_y: f32) -> Vec3 {
    let ground = world
        .cast_ray_ignoring(
            feet + Vec3::Y * OUT_OF_GROUND_M,
            -Vec3::Y,
            OUT_OF_GROUND_M * 2.0,
            me,
        )
        .map_or(land_y, |hit| hit.point.y);
    if ground > feet.y && ground - feet.y <= OUT_OF_GROUND_M {
        Vec3::new(feet.x, ground + 0.02, feet.z)
    } else {
        feet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn player(world: &mut World, at: Vec3) -> EntityId {
        let me = world
            .spawn(Shape::box_at((0.0, 0.9, 0.0), (0.6, 1.8, 0.6), rgb(200, 150, 100)).unwrap());
        world.set_place(me, Place::new(at.x, at.y, at.z)).unwrap();
        world.add_character(me, Character::default()).unwrap();
        me
    }

    fn feet(world: &World, me: EntityId) -> Vec3 {
        world.world_transform(me).unwrap().w_axis.truncate()
    }

    /// Arnd (2026-12-08): got up at home after dying and fell below the
    /// world, as the ground there had not streamed in yet. Now the body
    /// waits where it was put until the ground is there, then stands on it.
    #[test]
    fn a_player_put_where_the_ground_is_not_loaded_waits_for_it() {
        let mut world = World::new();
        let me = player(&mut world, Vec3::new(0.0, 0.05, 0.0));
        // Home, far off: no ground there yet.
        let home = Vec3::new(400.0, 12.0, -300.0);
        world
            .set_place(me, Place::new(home.x, home.y + 0.05, home.z))
            .unwrap();
        let mut arrival = Arrival::default();
        arrival
            .put(&mut world, me, home, false, Character::default())
            .unwrap();
        for _ in 0..120 {
            assert!(arrival.tick(&mut world, me, false, DT).unwrap());
            world.tick_physics(DT);
        }
        assert!(
            feet(&world, me).y > home.y,
            "it did not fall: {}",
            feet(&world, me)
        );
        // The ground comes in: it walks again and stands on it.
        let ground = world
            .spawn(Shape::box_at((0.0, 0.0, 0.0), (20.0, 0.2, 20.0), rgb(90, 120, 70)).unwrap());
        world
            .set_place(ground, Place::new(home.x, home.y - 0.1, home.z))
            .unwrap();
        world
            .add_body(
                ground,
                Body::fixed().shape(BodyShape::Box(Vec3::new(10.0, 0.1, 10.0))),
            )
            .unwrap();
        assert!(!arrival.tick(&mut world, me, true, DT).unwrap());
        assert!(world.is_character(me));
        for _ in 0..60 {
            world.tick_physics(DT);
        }
        let f = feet(&world, me);
        assert!(
            (f.y - home.y).abs() < 0.1,
            "standing on the ground at home: {f}"
        );
        assert!(world.character(me).is_some_and(|s| s.grounded));
    }

    /// Ground already loaded: nothing waits, it stays a character.
    #[test]
    fn a_player_put_on_loaded_ground_walks_on() {
        let mut world = World::new();
        let me = player(&mut world, Vec3::ZERO);
        let mut arrival = Arrival::default();
        arrival
            .put(
                &mut world,
                me,
                Vec3::new(5.0, 0.0, 5.0),
                true,
                Character::default(),
            )
            .unwrap();
        assert!(!arrival.waiting() && world.is_character(me));
    }

    /// A ground that never comes is an error, not a player falling forever.
    #[test]
    fn ground_that_never_loads_is_an_error() {
        let mut world = World::new();
        let me = player(&mut world, Vec3::ZERO);
        let mut arrival = Arrival::default();
        arrival
            .put(
                &mut world,
                me,
                Vec3::new(900.0, 0.0, 0.0),
                false,
                Character::default(),
            )
            .unwrap();
        assert!(arrival
            .tick(&mut world, me, false, GROUND_WAIT_S - 1.0)
            .unwrap());
        assert!(arrival.tick(&mut world, me, false, 2.0).is_err());
    }

    /// A walker put `depth` into a hillside (16 degrees, like Beacon Hill
    /// where the Gate opens; triangles, like the streamed ground), walking
    /// uphill for a second: how far it got and whether it stands.
    fn walked_from_inside_a_slope(lift: bool, depth: f32) -> (f32, bool) {
        let mut world = World::new();
        // Rising 0.28 m per metre towards -Z.
        let y = |z: f32| -0.28 * z;
        let mut hill = Mesh::new();
        let p = [(-20.0, 20.0), (20.0, 20.0), (20.0, -20.0), (-20.0, -20.0)]
            .map(|(x, z)| hill.add_point(Vec3::new(x, y(z), z)).unwrap());
        hill.add_quad(p[0], p[1], p[2], p[3]).unwrap();
        let hill = world.spawn(hill);
        world
            .add_body(hill, Body::fixed().shape(BodyShape::Mesh))
            .unwrap();
        // The game's walker: it swims and climbs.
        let me = world
            .spawn(Shape::box_at((0.0, 0.9, 0.0), (0.6, 1.8, 0.6), rgb(200, 150, 100)).unwrap());
        world.set_place(me, Place::new(0.0, 20.0, 0.0)).unwrap();
        world
            .add_character(me, Character::default().swims().climb(Climb::default()))
            .unwrap();
        let mut feet = Vec3::new(0.0, y(3.0) - depth, 3.0);
        if lift {
            feet = out_of_the_ground(&world, me, feet, y(feet.z));
        }
        world
            .set_place(me, Place::new(feet.x, feet.y, feet.z))
            .unwrap();
        for _ in 0..60 {
            world.walk(me, Vec3::new(0.0, 0.0, -4.0)).unwrap();
            world.tick_physics(DT);
        }
        let grounded = world.character(me).is_some_and(|s| s.grounded);
        (feet.distance(super::tests::feet(&world, me)), grounded)
    }

    /// Arnd (2026-12-10): out of the Gate onto Beacon Hill the feet were
    /// 0.66 m inside the hillside (his save: feet 64.25, ground about
    /// 64.9) and the character could not move. Put on top, it walks.
    #[test]
    fn a_walker_out_of_a_portal_into_a_hillside_stands_on_it_and_walks() {
        for depth in [0.0, 0.15, 0.66, 1.2] {
            let (moved, grounded) = walked_from_inside_a_slope(true, depth);
            assert!(
                moved > 2.0 && grounded,
                "{depth} m in: walked {moved} m, grounded {grounded}"
            );
        }
    }

    #[test]
    #[ignore = "shows the bug: Engine's controller started in the ground"]
    fn a_walker_left_in_the_hillside_is_stuck() {
        for d in [0.0, 0.05, 0.15, 0.3, 0.45, 0.66, 0.9] {
            let (moved, grounded) = walked_from_inside_a_slope(false, d);
            println!("depth {d}: walked {moved} m, grounded {grounded}");
            assert!(moved > 2.0 && grounded);
        }
    }
}
