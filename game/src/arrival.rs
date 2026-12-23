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

/// How long a body put down far away also waits for the land in view round
/// it to be built (not only the ground under its feet) before it stands.
/// Arnd (2026-12-19): "make the coordinate teleport wait for the world to
/// build at the destination so that the player can actually stand".
pub const VIEW_WAIT_S: f32 = 20.0;

/// Whether the solid ground under `at` is loaded (always, without a stream).
fn ground_loaded(world: &World, at: Vec3) -> bool {
    world.stream().is_none_or(|s| s.ground_ready_at(at))
}

/// Whether the land round the camera is built (always, without a stream).
/// A verify run steps a fixed frame, so it builds the stream at once there,
/// as [`Entry::poll`] does.
fn view_built(world: &mut World) -> bool {
    if world.is_verifying() {
        world.prepare_stream(0.4)
    } else {
        world.stream().is_none_or(|s| s.is_ready())
    }
}

fn check_wait(at: Vec3, waited_s: f32) -> EngineResult<()> {
    if waited_s > GROUND_WAIT_S {
        return Err(EngineError::InvalidValue(format!(
            "the ground at {:.0} {:.0} never loaded ({GROUND_WAIT_S} s): the player cannot be put down there",
            at.x, at.z
        )));
    }
    Ok(())
}

// Replacing a character discards its velocity, ground contact and queued jump.
fn attach(world: &mut World, me: EntityId, character: Character) -> EngineResult<()> {
    if !world.is_character(me) {
        world.add_character(me, character)?;
    }
    Ok(())
}

/// Initial arrival. Mutate only via Entry::poll, once per covered frame.
pub struct Entry {
    me: EntityId,
    at: Vec3,
    character: Character,
    since: f32,
    phase: Phase,
}

enum Phase {
    Feet,
    View,
    // Time already offered to Engine's physics at the end of covered frames.
    Physics(f32),
}

impl Entry {
    pub fn new(world: &mut World, me: EntityId, at: Vec3, character: Character, now: f32) -> Self {
        // The swept camera can be in a different voxel block from the feet.
        // Ask for the missing ring once, then return focus to the camera.
        let phase = if ground_loaded(world, at) {
            Phase::View
        } else {
            if let Some(stream) = world.stream_mut() {
                stream.set_focus(Some(at));
            }
            Phase::Feet
        };
        Self {
            me,
            at,
            character,
            since: now,
            phase,
        }
    }

    /// None keeps the cover up. On release report whether the full view loaded.
    pub fn poll(&mut self, world: &mut World, now: f32, dt: f32) -> EngineResult<Option<bool>> {
        // Engine ticks the stream after every update. Only fixed-frame verify
        // runs need the old accelerated stream preparation within their frame budget.
        let ready = if world.is_verifying() && !matches!(self.phase, Phase::Physics(_)) {
            world.prepare_stream(0.4)
        } else {
            world.stream().is_none_or(|s| s.is_ready())
        };
        let ground = ground_loaded(world, self.at);
        self.advance(world, now, dt, ready, ground)
    }

    fn advance(
        &mut self,
        world: &mut World,
        now: f32,
        dt: f32,
        ready: bool,
        ground: bool,
    ) -> EngineResult<Option<bool>> {
        let elapsed = now - self.since;
        world.set_loading_progress(0.90 + 0.10 * (elapsed / 3.0).min(0.95));
        if !ground {
            // If a changed stream withdrew the floor during staging, stop
            // gravity before the next tick, just as on a far teleport.
            if matches!(self.phase, Phase::Physics(_)) {
                world.remove_character(self.me);
                self.phase = Phase::View;
            }
            check_wait(self.at, elapsed)?;
            return Ok(None);
        }
        let view_ready = ready || elapsed >= 30.0;
        match &mut self.phase {
            Phase::Feet => {
                if let Some(stream) = world.stream_mut() {
                    stream.set_focus(None);
                }
                // Read readiness again only after Engine ticks the new focus.
                self.phase = Phase::View;
            }
            Phase::View => {
                // A slow horizon may time out. The player's ground never may.
                if view_ready {
                    attach(world, self.me, self.character)?;
                    self.phase = Phase::Physics(dt);
                }
            }
            Phase::Physics(covered) => {
                // A frame at high refresh may be shorter than a physics step.
                // Count only completed frames. Never step the world manually.
                if *covered >= world.physics_settings().steps_per_second.recip() {
                    return Ok(view_ready.then_some(ready));
                }
                *covered += dt;
            }
        }
        Ok(None)
    }
}

/// A body that waits for the ground under it.
#[derive(Debug, Default)]
pub struct Arrival {
    // Mutate only via Arrival::put and Arrival::tick.
    waiting: Option<Waiting>,
    /// Whether the stream loads round the waiting feet ([`Self::focus`]).
    aimed: bool,
}

#[derive(Debug)]
struct Waiting {
    at: Vec3,
    /// Where it was put ([`Arrival::put`]): set again, out of the rock,
    /// when it stands.
    place: Option<Place>,
    character: Character,
    waited_s: f32,
    /// Put down far off: it waits, up to [`VIEW_WAIT_S`], for the land in
    /// view as well, and for how long it has.
    view: Option<f32>,
    /// Held while the camera looks far off ([`Arrival::hold_for_view`]).
    for_view: bool,
}

impl Arrival {
    /// Whether the body is waiting for its ground (no walking, no jumping).
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// A body just set at `place`. Onto unloaded ground it leaves the
    /// physics until its ground and the land round it are built; then (or
    /// at once, on loaded ground) it stands on top of the rock there, should
    /// the feet be in it: the land's height at a point is not always where
    /// the streamed rock is (a cliff's blocks stand out of the wall, a bed
    /// juts over it), and a body started inside the rock fell through it
    /// and on for ever (Arnd, 2026-12-19, teleporting by coordinates:
    /// "sometimes i just fall through the world").
    pub fn put(
        &mut self,
        world: &mut World,
        me: EntityId,
        place: Place,
        character: Character,
    ) -> EngineResult<()> {
        let at = place.position;
        if ground_loaded(world, at) {
            self.waiting = None;
            stand(world, me, place, 0.05)?;
            return attach(world, me, character);
        }
        self.hold(world, me, at, character);
        if let Some(w) = self.waiting.as_mut() {
            w.place = Some(place);
            w.view = Some(0.0);
        }
        Ok(())
    }

    /// A body falling in the rock of the land (it went through the ground:
    /// see [`buried`]) is put on top of it, as a new character with no fall
    /// speed. Whether it was. One that stands, climbs or swims is left: it
    /// is held by something else (a built floor over sunk rock).
    pub fn rescue(
        &mut self,
        world: &mut World,
        me: EntityId,
        place: Place,
        character: Character,
    ) -> EngineResult<bool> {
        let falling = world
            .character(me)
            .is_some_and(|s| !s.grounded && !s.climbing && !s.swimming);
        if self.waiting() || !falling || !buried(world, place.position) {
            return Ok(false);
        }
        // (No room above: left, not taken out every frame.)
        if !stand(world, me, place, RESCUE_ABOVE_M)? {
            return Ok(false);
        }
        if world.is_character(me) {
            world.remove_character(me);
        }
        attach(world, me, character)?;
        Ok(true)
    }

    fn hold(&mut self, world: &mut World, me: EntityId, at: Vec3, character: Character) {
        if world.is_character(me) {
            world.remove_character(me);
        }
        self.waiting = Some(Waiting {
            at,
            place: None,
            character,
            waited_s: 0.0,
            view: None,
            for_view: false,
        });
    }

    /// Keeps the body where it stands, out of the physics, while the camera
    /// looks far off (a `SOLVANE_TOUR`): the ground streams round the camera,
    /// so the ground under the body goes coarse and then away, and a walking
    /// character sank 0.6 m into it and then fell through the world. Call it
    /// every frame the view is away; [`Self::release_view`] lets it stand
    /// again once its ground is loaded.
    pub fn hold_for_view(
        &mut self,
        world: &mut World,
        me: EntityId,
        at: Vec3,
        character: Character,
    ) {
        if self.waiting.is_none() {
            self.hold(world, me, at, character);
        }
        if let Some(w) = self.waiting.as_mut() {
            w.for_view = true;
        }
    }

    /// The camera is back with the body: it stands again once its ground is loaded.
    pub fn release_view(&mut self) {
        if let Some(w) = self.waiting.as_mut() {
            w.for_view = false;
        }
    }

    /// Restore the character as soon as its ground (and, put down far
    /// off, the land in view) arrives.
    pub fn tick(&mut self, world: &mut World, me: EntityId, dt: f32) -> EngineResult<()> {
        let done = self.advance(world, me, dt, ground_loaded, view_built);
        self.aim(world);
        done
    }

    /// Where the land must load while the body waits: round its feet. The
    /// stream loads the ring of blocks round the camera's block, and the
    /// ground counts as loaded when the ring round the feet's block is: with
    /// the camera behind the body over a block's edge, part of that ring was
    /// never asked for and the wait ran out (Arnd, 2026-12-20, through the
    /// Gate to the Frost-Thane: "the ground at 4614 -6410 never loaded").
    /// None while nothing waits, or while the camera looks far off on purpose.
    pub fn focus(&self) -> Option<Vec3> {
        self.waiting.as_ref().filter(|w| !w.for_view).map(|w| w.at)
    }

    /// Points the stream at [`Self::focus`], and back at the camera when
    /// the wait is over (only then: [`Entry`] aims it at startup).
    fn aim(&mut self, world: &mut World) {
        let focus = self.focus();
        if focus.is_none() && !self.aimed {
            return;
        }
        if let Some(stream) = world.stream_mut() {
            stream.set_focus(focus);
        }
        self.aimed = focus.is_some();
    }

    fn advance(
        &mut self,
        world: &mut World,
        me: EntityId,
        dt: f32,
        loaded: impl FnOnce(&World, Vec3) -> bool,
        built: impl FnOnce(&mut World) -> bool,
    ) -> EngineResult<()> {
        let Some(w) = self.waiting.as_mut() else {
            return Ok(());
        };
        if w.for_view {
            return Ok(());
        }
        if !loaded(world, w.at) {
            w.waited_s += dt;
            return check_wait(w.at, w.waited_s);
        }
        // A slow horizon may time out. The player's ground never may.
        if let Some(view_s) = w.view.as_mut() {
            if *view_s < VIEW_WAIT_S && !built(world) {
                *view_s += dt;
                return Ok(());
            }
        }
        if let Some(place) = w.place {
            stand(world, me, place, 0.05)?;
        }
        attach(world, me, w.character)?;
        self.waiting = None;
        Ok(())
    }
}

/// Sets the body at `place`, or on top of the rock there should a body
/// standing at `place` be in it ([`out_of_the_rock`]).
fn stand(world: &mut World, me: EntityId, place: Place, above: f32) -> EngineResult<bool> {
    let feet = out_of_the_rock(world, place.position, above);
    let moved = feet != place.position;
    if moved {
        crate::gnote!(
            "solvane: put down in the rock at {:.0} {:.1} {:.0}: stands on it {:.1} m higher",
            feet.x,
            place.position.y,
            feet.z,
            feet.y - place.position.y
        );
        world.set_place(
            me,
            Place {
                position: feet,
                ..place
            },
        )?;
    }
    Ok(moved)
}

/// Whether the land's streamed rock is solid at `p` (never without it).
fn rock(world: &World, p: Vec3) -> bool {
    world.voxel_terrain().is_some_and(|t| t.is_solid(p))
}

/// How high over the ground a body that fell through the floor is put
/// ([`Arrival::rescue`]): a bit above sure ground, so it lands on it
/// (Arnd, 2026-12-19: "make falling through the floor make the player
/// teleport up to a bit above sure ground").
pub const RESCUE_ABOVE_M: f32 = 0.5;

/// Whether a body standing at `feet` has its middle in the rock of the land,
/// from the knees to the chest: it went through the ground (no walker
/// stands so, however steep the wall beside it).
pub fn buried(world: &World, feet: Vec3) -> bool {
    [0.5, 0.9, 1.3]
        .iter()
        .all(|h| rock(world, feet + Vec3::Y * *h))
}

/// How far over the feet [`out_of_the_rock`] looks closely for room to
/// stand, and how far in coarser steps (a body that fell a long way
/// through the land).
pub const OUT_OF_ROCK_M: f32 = 80.0;
pub const OUT_OF_ROCK_FAR_M: f32 = 2000.0;

/// Feet `above` the top of the land's rock, should a body standing at
/// `feet` be in it (feet, middle or head): the first place above where it
/// fits, down onto the rock under that. Unchanged where it fits, or with no
/// room above.
pub fn out_of_the_rock(world: &World, feet: Vec3, above: f32) -> Vec3 {
    lift_out(feet, |p| rock(world, p), above)
}

fn lift_out(feet: Vec3, solid: impl Fn(Vec3) -> bool, above: f32) -> Vec3 {
    const STEP: f32 = 0.25;
    let at = |y: f32| Vec3::new(feet.x, y, feet.z);
    let fits = |y: f32| [0.1, 0.9, 1.7].iter().all(|h| !solid(at(y + h)));
    if fits(feet.y) {
        return feet;
    }
    let mut y = feet.y;
    while !fits(y) {
        y += if y - feet.y < OUT_OF_ROCK_M {
            STEP
        } else {
            2.0
        };
        if y - feet.y > OUT_OF_ROCK_FAR_M {
            return feet;
        }
    }
    // Down from there onto the rock: it lies between the first solid
    // sample and the air over it.
    let mut ground = y + 0.1;
    while !solid(at(ground)) {
        ground -= STEP;
        if y - ground > OUT_OF_ROCK_M {
            return at(y);
        }
    }
    let mut air = ground + STEP;
    for _ in 0..10 {
        let mid = (ground + air) * 0.5;
        if solid(at(mid)) {
            ground = mid;
        } else {
            air = mid;
        }
    }
    at(air + above)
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

    #[test]
    fn entry_covers_the_first_physics_step() {
        let mut world = World::new();
        let me = player(&mut world, Vec3::ZERO);
        world.remove_character(me);
        // No terrain stream and a display twice as fast as physics.
        let dt = 0.5 / world.physics_settings().steps_per_second;
        let mut entry = Entry::new(&mut world, me, Vec3::ZERO, Character::default(), 0.0);
        for n in 1..=2 {
            assert_eq!(entry.poll(&mut world, n as f32 * dt, dt).unwrap(), None);
            assert!(world.is_character(me));
            world.tick_physics(dt);
        }
        let state = world.character(me).unwrap();
        assert_ne!(state.gravity, Vec3::ZERO);
        assert!(state.feet.x.abs() + state.feet.z.abs() < 1e-4);
        assert_eq!(entry.poll(&mut world, 3. * dt, dt).unwrap(), Some(true));
        assert_eq!(world.character(me), Some(state), "kept the same controller");

        let main = concat!(include_str!("main.rs"), include_str!("play_loop.rs"));
        for bypass in [
            ".prepare_stream(",
            ".add_character(",
            ".tick_physics(",
            ".ground_ready_at(",
        ] {
            assert!(!main.contains(bypass), "{bypass} bypasses arrival");
        }
        let mut code = main;
        for step in [
            "g.poll(host",
            "world.loading_uploads_pending()",
            "session.guest() && !host.is_mirror()",
            "arrival::Entry::new(",
            "if !art_ready || sounds.loading()?",
            "if w.busy()",
            "loading.poll(world,",
            "let Some(ready) = release else",
            "world.hide_loading(",
            "host.move_order(who)",
        ] {
            code = code
                .split_once(step)
                .unwrap_or_else(|| panic!("missing or out of order: {step}"))
                .1;
        }
    }

    #[test]
    fn entry_never_times_out_the_players_ground() {
        let mut world = World::new();
        let me = player(&mut world, Vec3::ZERO);
        world.remove_character(me);
        let mut entry = Entry::new(&mut world, me, Vec3::ZERO, Character::default(), 1.);
        entry.phase = Phase::Feet;
        assert_eq!(
            entry.advance(&mut world, 31., DT, true, false).unwrap(),
            None
        );
        assert!(!world.is_character(me));
        assert!(entry
            .advance(&mut world, 2. + GROUND_WAIT_S, DT, true, false)
            .is_err());
        assert!(!world.is_character(me));

        // The feet ring can be ready before the swept camera's ring.
        let mut entry = Entry::new(&mut world, me, Vec3::ZERO, Character::default(), 1.);
        entry.phase = Phase::Feet;
        assert_eq!(entry.advance(&mut world, 2., DT, true, true).unwrap(), None);
        assert_eq!(
            entry.advance(&mut world, 30.99, DT, false, true).unwrap(),
            None
        );
        assert!(!world.is_character(me));
        assert_eq!(
            entry.advance(&mut world, 31., DT, false, true).unwrap(),
            None
        );
        assert!(world.is_character(me));
        world.tick_physics(DT);
        assert_eq!(
            entry
                .advance(&mut world, 31. + DT, DT, false, true)
                .unwrap(),
            Some(false)
        );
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
        arrival.hold(&mut world, me, home, Character::default());
        for _ in 0..120 {
            arrival
                .advance(&mut world, me, DT, |_, _| false, |_| true)
                .unwrap();
            assert!(arrival.waiting());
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
        arrival.tick(&mut world, me, DT).unwrap();
        assert!(!arrival.waiting());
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

    /// A tour's camera far off: the body stays put out of the physics,
    /// even over loaded ground and past the ground wait, and stands again
    /// once the view comes back.
    #[test]
    fn a_body_held_for_a_far_view_stays_until_released() {
        let mut world = World::new();
        let me = player(&mut world, Vec3::new(0.0, 0.05, 0.0));
        let at = feet(&world, me);
        let mut arrival = Arrival::default();
        for _ in 0..3 {
            arrival.hold_for_view(&mut world, me, at, Character::default());
            arrival
                .advance(&mut world, me, GROUND_WAIT_S, |_, _| true, |_| true)
                .unwrap();
            assert!(arrival.waiting() && !world.is_character(me));
        }
        arrival.release_view();
        arrival
            .advance(&mut world, me, DT, |_, _| true, |_| true)
            .unwrap();
        assert!(!arrival.waiting() && world.is_character(me));
    }

    /// The land loads round the waiting feet, not round the camera, until
    /// the body stands (Arnd, 2026-12-20: the Gate to the Frost-Thane put
    /// the feet a block east of the camera, and that ground never came).
    #[test]
    fn the_land_loads_round_a_waiting_body_until_it_stands() {
        let mut world = World::new();
        let me = player(&mut world, Vec3::ZERO);
        let at = Vec3::new(4614.0, 92.0, -6410.0);
        let mut arrival = Arrival::default();
        assert_eq!(arrival.focus(), None);
        arrival.hold(&mut world, me, at, Character::default());
        assert_eq!(arrival.focus(), Some(at));
        // The ground is in, the land in view not yet: still round the feet.
        arrival.waiting.as_mut().unwrap().view = Some(0.0);
        arrival
            .advance(&mut world, me, DT, |_, _| true, |_| false)
            .unwrap();
        assert_eq!(arrival.focus(), Some(at));
        arrival
            .advance(&mut world, me, DT, |_, _| true, |_| true)
            .unwrap();
        assert_eq!(arrival.focus(), None);
        // A tour looks far off on purpose: the camera keeps the stream.
        arrival.hold_for_view(&mut world, me, at, Character::default());
        assert_eq!(arrival.focus(), None);
        // The game's tick is what points the stream.
        let src = include_str!("arrival.rs");
        let tick = src.split_once("pub fn tick(").unwrap().1;
        assert!(tick[..tick.find("\n    }").unwrap()].contains("self.aim(world)"));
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
                Place::new(5.0, 0.0, 5.0),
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
        arrival.hold(
            &mut world,
            me,
            Vec3::new(900.0, 0.0, 0.0),
            Character::default(),
        );
        arrival
            .advance(&mut world, me, GROUND_WAIT_S - 1.0, |_, _| false, |_| true)
            .unwrap();
        assert!(arrival
            .advance(&mut world, me, 2.0, |_, _| false, |_| true)
            .is_err());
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
    /// about 0.6 m inside the hillside and the character could not move
    /// (the streamed ground holds it; a plain triangle slope here does not,
    /// so the gate demo with SOLVANE_GATE_SINK shows the bug). Put on top,
    /// it walks.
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

    /// A column of rock up to `top`, with a roof from `roof.0` to `roof.1`.
    fn column(top: f32, roof: Option<(f32, f32)>) -> impl Fn(Vec3) -> bool {
        move |p: Vec3| p.y < top || roof.is_some_and(|(a, b)| p.y > a && p.y < b)
    }

    #[test]
    fn feet_in_the_rock_are_put_on_top_of_it_and_others_are_left() {
        // Fits: left as it is, on the ground or in the air over it.
        for y in [10.0, 10.02, 14.0] {
            let feet = Vec3::new(3.0, y, -2.0);
            assert_eq!(lift_out(feet, column(10.0, None), 0.05), feet);
        }
        // In the rock, shallow or deep: on its top.
        for y in [9.8, 9.0, 4.0, -30.0] {
            let up = lift_out(Vec3::new(3.0, y, -2.0), column(10.0, None), 0.05);
            assert!(
                (up.y - 10.05).abs() < 0.01 && up.x == 3.0 && up.z == -2.0,
                "{y}: {up}"
            );
        }
        // Under a roof too low to stand under: on top of the roof.
        let up = lift_out(
            Vec3::new(0.0, 10.0, 0.0),
            column(10.0, Some((11.0, 13.0))),
            0.05,
        );
        assert!((up.y - 13.05).abs() < 0.01, "{up}");
        // Fallen far through it: still on its top.
        let up = lift_out(Vec3::new(0.0, -400.0, 0.0), column(10.0, None), 0.05);
        assert!((up.y - 10.05).abs() < 0.01, "{up}");
        // Rock as far as it looks: left, not put into the sky.
        let feet = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(lift_out(feet, column(5000.0, None), 0.05), feet);
    }

    /// A world of streamed-like rock: a voxel block whose top is at 10 m.
    fn rock_world() -> World {
        let mut world = World::new();
        let mut terrain = VoxelTerrain::new(engine::advanced::Volume::new(1.0));
        terrain.generate(
            Vec3::new(-16.0, -16.0, -16.0),
            Vec3::new(16.0, 16.0, 16.0),
            |p| 10.0 - p.y,
        );
        world.set_voxel_terrain(Some(terrain));
        world
    }

    /// Arnd (2026-12-19), teleporting by coordinates: "sometimes i just
    /// fall through the world". The land's height there was under the
    /// streamed rock, so the body started inside the rock, with no ground
    /// under it but the rock's far side. Put out of it, it stands on top.
    #[test]
    fn a_player_put_inside_the_rock_stands_on_top_of_it() {
        let mut world = rock_world();
        let me = player(&mut world, Vec3::new(0.0, 10.05, 0.0));
        for _ in 0..10 {
            world.tick_physics(DT);
        }
        let mut arrival = Arrival::default();
        let into = Place::new(2.0, 7.0, 1.0);
        world.set_place(me, into).unwrap();
        assert!(buried(&world, into.position));
        arrival
            .put(&mut world, me, into, Character::default())
            .unwrap();
        for _ in 0..30 {
            world.tick_physics(DT);
        }
        let f = feet(&world, me);
        assert!((f.y - 10.0).abs() < 0.2, "on top of the rock: {f}");
        assert!(world.character(me).is_some_and(|s| s.grounded));
        assert!(!buried(&world, f));

        // One that got into the rock anyway is taken out and stands.
        world.set_place(me, into).unwrap();
        world.tick_physics(DT);
        let into = Place::new(2.0, feet(&world, me).y, 1.0);
        assert!(arrival
            .rescue(&mut world, me, into, Character::default())
            .unwrap());
        for _ in 0..30 {
            world.tick_physics(DT);
        }
        let f = feet(&world, me);
        assert!((f.y - 10.0).abs() < 0.2, "rescued onto the rock: {f}");
        assert!(!arrival
            .rescue(
                &mut world,
                me,
                Place::new(f.x, f.y, f.z),
                Character::default()
            )
            .unwrap());
    }

    /// Put down far off, the body waits for the land in view as well as its
    /// ground, but a slow horizon never holds it past [`VIEW_WAIT_S`].
    #[test]
    fn a_far_put_waits_for_the_land_in_view_but_not_for_ever() {
        let mut world = World::new();
        let me = player(&mut world, Vec3::ZERO);
        let mut arrival = Arrival::default();
        arrival.hold(
            &mut world,
            me,
            Vec3::new(900.0, 0.0, 0.0),
            Character::default(),
        );
        arrival.waiting.as_mut().unwrap().view = Some(0.0);
        arrival
            .advance(&mut world, me, DT, |_, _| true, |_| false)
            .unwrap();
        assert!(arrival.waiting() && !world.is_character(me));
        arrival
            .advance(&mut world, me, VIEW_WAIT_S, |_, _| true, |_| false)
            .unwrap();
        assert!(arrival.waiting());
        arrival
            .advance(&mut world, me, DT, |_, _| true, |_| false)
            .unwrap();
        assert!(!arrival.waiting() && world.is_character(me));
        // Built at once: no wait past the ground.
        arrival.hold(
            &mut world,
            me,
            Vec3::new(900.0, 0.0, 0.0),
            Character::default(),
        );
        arrival.waiting.as_mut().unwrap().view = Some(0.0);
        arrival
            .advance(&mut world, me, DT, |_, _| true, |_| true)
            .unwrap();
        assert!(!arrival.waiting());
    }
}
