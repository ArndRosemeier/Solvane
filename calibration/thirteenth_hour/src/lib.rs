//! A dry, isolated test of the upside-down pantry arch. No campaign or save required.
//! The field, the deck triangles and the view all follow the same pair of bends.
mod gallery;
pub mod home;
pub mod room;
pub mod tour;
use engine::prelude::*;
pub use gallery::Gallery;
use std::f32::consts::{FRAC_PI_2, PI};
pub use tour::{Tour, Walker};

const RADIUS: f32 = 5.;
const WALL: f32 = 6.;
const HEIGHT: f32 = RADIUS * 2. + WALL;
const LENGTH: f32 = 11.;
const HALF_WIDTH: f32 = 3.2;
const QUARTER: f32 = RADIUS * FRAC_PI_2;
const TOP: f32 = 2. * QUARTER + WALL;
const START: f32 = -8.;
const STOP: f32 = LENGTH - 1.65;
const FACETS: usize = 32;

/// A station on the walking surface, measured from the first bend.
#[derive(Clone, Copy)]
struct Section {
    feet: Vec3,
    up: Vec3,
}

impl Section {
    fn at(s: f32) -> Self {
        let (x, y, angle) = if s < 0. {
            (s, 0., 0.)
        } else if s < QUARTER {
            (0., 0., s / RADIUS)
        } else if s <= QUARTER + WALL {
            (0., s - QUARTER, FRAC_PI_2)
        } else {
            ((TOP - s).min(0.), WALL, PI - (TOP - s).max(0.) / RADIUS)
        };
        let up = Vec3::new(-angle.sin(), angle.cos(), 0.);
        Self {
            feet: Vec3::new(x, y + RADIUS, 0.) - up * RADIUS,
            up,
        }
    }

    fn point(self, across: f32, high: f32) -> Vec3 {
        self.feet + self.up * high + Vec3::Z * across
    }
}

// Closest point on the axis of the two bends. At a join the flat and curved
// portions have the same normal, so turning around never changes the pull.
fn surface(p: Vec3) -> (Vec3, f32) {
    let y = if p.x < 0. {
        if p.y < HEIGHT * 0.5 {
            RADIUS
        } else {
            RADIUS + WALL
        }
    } else {
        p.y.clamp(RADIUS, RADIUS + WALL)
    };
    let inward = Vec3::new(p.x.min(0.), y, p.z) - p;
    (inward.normalize_or(Vec3::Y), RADIUS - inward.length())
}

fn within(q: Vec3) -> bool {
    q.z.abs() <= HALF_WIDTH + 0.5
        && (-LENGTH - 0.5..=RADIUS + 0.5).contains(&q.x)
        && (-0.5..=HEIGHT + 0.5).contains(&q.y)
}

/// A west-facing, open-ended installation of the calibration arch.
#[derive(Clone, Copy)]
pub struct ArchSite {
    center: Vec3,
}

/// From the arch's foot to the middle of Ada's room, along the world's axes.
/// Her passage begins at the window at the arch's upper end.
const TO_ROOM: Vec3 = Vec3::new(
    LENGTH - room::WINDOW.x,
    HEIGHT - room::HALF,
    -room::WINDOW.y,
);

impl ArchSite {
    /// The heading of whoever walks into it from the landing.
    pub const WAY_IN_DEG: f32 = -90.;

    pub fn west_of(edge: Vec3) -> Self {
        Self {
            center: edge - Vec3::X * LENGTH,
        }
    }
    pub fn place(self) -> Place {
        Place::new(self.center.x, self.center.y, self.center.z).with_yaw_deg(180.)
    }
    /// The middle of Ada's room, which has the world's axes.
    pub fn room(self) -> Vec3 {
        self.center + TO_ROOM
    }
    pub fn contains(self, feet: Vec3) -> bool {
        self.underfoot(feet).is_some()
    }

    pub fn threshold(self) -> Vec3 {
        self.center + Vec3::new(LENGTH + 2., 0.05, 0.)
    }
    fn local(self, p: Vec3) -> Vec3 {
        (p - self.center) * Vec3::new(-1., 1., -1.)
    }
    /// Glass one cannot walk through: middle, half size, turned about y.
    pub fn barriers(self) -> Vec<(Place, Vec3)> {
        let at = |p: Vec3, yaw: f32| Place::new(p.x, p.y, p.z).with_yaw_deg(yaw);
        let side = Vec3::new((LENGTH + RADIUS) * 0.5, HEIGHT * 0.5, 0.12);
        let mid = self.center + Vec3::new((LENGTH - RADIUS) * 0.5, HEIGHT * 0.5, 0.);
        let z = Vec3::Z * (HALF_WIDTH + 0.12);
        let mut out = vec![(at(mid + z, 0.), side), (at(mid - z, 0.), side)];
        out.extend(
            room::stops()
                .into_iter()
                .map(|(p, half, yaw)| (at(self.room() + p, yaw), half)),
        );
        out
    }

    /// The arch as it is seen: its floor, its frame, its glass.
    pub fn parts(self) -> EngineResult<(PreparedMesh, [PreparedMesh; 2], Vec<PreparedMesh>)> {
        let (ribs, panes) = Gallery::built(gallery::Ends::Open)?.pieces();
        Ok((deck()?.prepare(), ribs, panes))
    }

    /// The ground of the passage and the room, for feet alone: what is seen
    /// there lies on it. Its place is [`Self::room`].
    pub fn ground(self) -> EngineResult<PreparedMesh> {
        let mut mesh = room::ground()?;
        mesh.append_translated(&room::passage_floor()?, Vec3::ZERO)?;
        Ok(mesh.prepare())
    }
}

/// The one word on which way is up in the arch, its passage and the room, for
/// Engine's characters and for whoever is only drawn there. The game hands it
/// to the world once ([`World::add_walk_surface`]).
impl WalkSurface for ArchSite {
    fn underfoot(&self, p: Vec3) -> Option<Underfoot> {
        let q = self.local(p);
        // In the open window both agree.
        if within(q) {
            let (up, high) = surface(q);
            let up = up * Vec3::new(-1., 1., -1.);
            return Some(Underfoot { up, high });
        }
        room::underfoot(p - self.room())
    }

    /// The room's way in, or the arch's foot.
    fn way_on(&self, feet: Vec3) -> Option<Vec3> {
        let in_room = room::underfoot(feet - self.room()).is_some() && !within(self.local(feet));
        Some(if in_room {
            let (at, up) = room::ROOM.at(room::ENTRANCE, 0., 4.);
            self.room() + at + up * 0.05
        } else {
            self.threshold() - Vec3::X * 2.5
        })
    }
}

/// The eye behind a walker, where the ground rises toward it, moved so far off
/// that ground.
pub fn clear_of_the_ground(world: &World, eye: Vec3, clear: f32) -> Vec3 {
    match world.underfoot(eye) {
        Some(Underfoot { up, high }) if high < clear => eye + up * (clear - high),
        _ => eye,
    }
}

fn samples() -> impl Iterator<Item = f32> {
    std::iter::once(-LENGTH)
        .chain((0..=FACETS).map(|i| QUARTER * i as f32 / FACETS as f32))
        .chain((0..=FACETS).map(|i| QUARTER + WALL + QUARTER * i as f32 / FACETS as f32))
        .chain(std::iter::once(TOP + LENGTH))
}

fn deck() -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let mut last = None;
    for s in samples() {
        let section = Section::at(s);
        let pair = (
            mesh.add_point(section.point(-HALF_WIDTH, 0.))?,
            mesh.add_point(section.point(HALF_WIDTH, 0.))?,
        );
        if let Some((a, b)) = last {
            mesh.add_quad(a, b, pair.1, pair.0)?;
        }
        last = Some(pair);
    }
    mesh.paint_all(rgb(108, 150, 180));
    mesh.set_surface_material(SurfaceMaterial {
        metallic: 0.31,
        roughness: 0.23,
        ..Default::default()
    });
    Ok(mesh)
}

/// The arch alone, as this calibration sets it up.
struct Dry;

impl WalkSurface for Dry {
    fn underfoot(&self, p: Vec3) -> Option<Underfoot> {
        within(p).then(|| {
            let (up, high) = surface(p);
            Underfoot { up, high }
        })
    }
}

/// The only owner of the ground's pull and the walker's local heading.
/// Mutate only via Arch::step and Arch::restart.
pub struct Arch {
    walker: EntityId,
    marker: Option<EntityId>,
    yaw: f32,
    pitch: f32,
    stage: Stage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Outbound,
    Returning,
    Complete,
}

#[derive(Default)]
pub struct Controls {
    pub movement: Vec2,
    pub look: Vec2,
    pub jump: bool,
    pub use_key: bool,
    pub restart: bool,
    pub turn: bool,
    pub overview: bool,
}

impl Arch {
    /// This calibration owns its empty world.
    pub fn install(world: &mut World) -> EngineResult<Self> {
        if world.underfoot(Vec3::ZERO).is_some() {
            return Err(EngineError::InvalidValue(
                "The arch needs its own calibration world".into(),
            ));
        }
        let settings = world.physics_settings();
        world.set_physics_settings(PhysicsSettings {
            ground: PhysicsGround::None,
            ..settings
        })?;
        let floor = world.spawn(deck()?);
        world.add_body(floor, Body::fixed().shape(BodyShape::Mesh))?;
        for sign in [-1., 1.] {
            world.add_collider_box(
                Place::new(0., HEIGHT * 0.5, sign * (HALF_WIDTH + 0.12)),
                Vec3::new(LENGTH + 1., HEIGHT, 0.12),
            )?;
        }
        world.add_collider_box(
            Place::new(-LENGTH - 0.12, HEIGHT * 0.5, 0.),
            Vec3::new(0.12, HEIGHT, HALF_WIDTH),
        )?;
        let walker = world.spawn_pivot(Place::default());
        world.add_walk_surface(Dry);
        let mut arch = Self {
            walker,
            marker: None,
            yaw: 0.,
            pitch: 0.,
            stage: Stage::Outbound,
        };
        arch.restart(world)?;
        Ok(arch)
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    fn ready(&self, world: &World) -> bool {
        let state = world.character(self.walker).expect("arch walker");
        let station = match self.stage {
            Stage::Outbound => TOP + STOP,
            Stage::Returning => -STOP,
            Stage::Complete => return false,
        };
        state.grounded && state.feet.distance(Section::at(station).feet) < 2.35
    }

    pub fn hint(&self, world: &World) -> &'static str {
        match self.stage {
            Stage::Outbound if self.ready(world) => "F    Take the spoon",
            Stage::Outbound => "Find the spoon on the ceiling",
            Stage::Returning if self.ready(world) => "F    Return the spoon",
            Stage::Returning => "Bring the spoon back to the sun",
            Stage::Complete => "Spoon returned    /    R to walk again",
        }
    }

    fn restart(&mut self, world: &mut World) -> EngineResult<()> {
        world.remove_character(self.walker);
        world.set_place(self.walker, Place::new(START, 0.08, 0.))?;
        // All the vertical barriers in this room are smooth glass. Auto-grab
        // would pull a walker off the ceiling when pushing into the end window.
        world.add_character(self.walker, Character::default().swims())?;
        self.yaw = 0.;
        self.pitch = 0.;
        self.stage = Stage::Outbound;
        Ok(())
    }

    fn overview(&mut self, world: &mut World, position: Vec3) -> EngineResult<()> {
        let center = Vec3::new((RADIUS - LENGTH) * 0.5, HEIGHT * 0.5, 0.);
        world.look_at_up(center + Vec3::new(-8., 3., 18.), center, Vec3::Y);
        let id = match self.marker {
            Some(id) => id,
            None => {
                let mut pin = Shape::ball(Vec3::ZERO, 0.42, rgb(255, 73, 28))?;
                pin.set_surface_material(SurfaceMaterial {
                    emission: 1.6,
                    ..Default::default()
                });
                let id = world.spawn(pin);
                world.set_casts_shadow(id, false)?;
                self.marker = Some(id);
                id
            }
        };
        world.set_place(id, Place::new(position.x, position.y, position.z))
    }

    /// The transverse axis stays fixed across both quarter turns. Never
    /// derive heading from a shortest arc through the antipode of +Y.
    pub fn step(&mut self, world: &mut World, cmd: Controls) -> EngineResult<()> {
        if cmd.restart {
            self.restart(world)?;
        }
        let state = world.character(self.walker).expect("arch walker");
        let up = state.up;
        if cmd.turn {
            self.yaw += PI;
            self.pitch = 0.;
        }
        self.yaw += cmd.look.x.to_radians();
        self.pitch = (self.pitch + cmd.look.y.to_radians()).clamp(-1.35, 1.35);
        let ahead =
            Quat::from_rotation_z((-up.x).atan2(up.y)) * Quat::from_rotation_y(self.yaw) * Vec3::X;
        let right = ahead.cross(up);
        let input = cmd.movement.clamp_length_max(1.);
        world.walk(self.walker, (ahead * input.y + right * input.x) * 3.6)?;
        if cmd.jump {
            world.jump(self.walker, 4.)?;
        }
        let feet = world.world_transform(self.walker)?.w_axis.truncate();
        if cmd.overview {
            self.overview(world, feet + up * 1.1)?;
        } else {
            if let Some(marker) = self.marker.take() {
                world.despawn(marker);
            }
            // Look into the bend. Project the next normal along the sightline so
            // looking across the rail or along a flat keeps the view level.
            let next = surface(feet + ahead * 2.7).0;
            let lift = (-next.dot(ahead)).clamp(0., 0.5);
            let pitch = (self.pitch + lift).clamp(-1.35, 1.35);
            let eye = feet + up * 1.56;
            world.look_first_person_up(eye, Quat::from_axis_angle(right, pitch) * ahead, up);
        }
        if world.is_verifying() {
            let (normal, gap) = surface(state.feet);
            world.check(
                "feet follow the arch",
                gap.abs() < 0.12 && normal.dot(up) > 0.99,
            );
            if !cmd.overview {
                world.check(
                    "camera follows local up",
                    world.camera().up().dot(up) > 0.99,
                );
            }
        }
        if cmd.use_key && self.ready(world) {
            self.stage = match self.stage {
                Stage::Outbound => Stage::Returning,
                Stage::Returning | Stage::Complete => Stage::Complete,
            };
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_arch_owns_its_pull_and_both_turns() -> EngineResult<()> {
        for caller in [include_str!("main.rs"), include_str!("gallery.rs")] {
            for primitive in [
                ".add_walk_surface(",
                ".add_character(",
                ".walk(",
                ".look_first_person_up(",
                ".set_place(",
            ] {
                assert!(!caller.contains(primitive), "only Arch owns {primitive}");
            }
        }
        let mut world = World::new();
        Arch::install(&mut world)?;
        assert!(Arch::install(&mut world).is_err());
        for s in samples() {
            let section = Section::at(s);
            let here = world.underfoot(section.point(1., 0.9)).expect("in the arch");
            assert!(here.up.distance(section.up) < 0.001 && (here.high - 0.9).abs() < 0.001);
        }
        assert!(world.underfoot(Vec3::new(0., 2., HALF_WIDTH + 1.)).is_none());
        Ok(())
    }

    /// A friend's body has only a place to go by: it stands on every facet
    /// of the arch as the walker who is really there does, facing the way
    /// they walk.
    #[test]
    fn a_friend_stands_on_the_surface_all_the_way_round() {
        let site = ArchSite::west_of(Vec3::new(-1500., 90., 3480.));
        let turned = |v: Vec3| v * Vec3::new(-1., 1., -1.);
        for s in samples().filter(|s| (-LENGTH..=TOP + LENGTH).contains(s)) {
            let on = Section::at(s);
            let up = site
                .up_at(site.center + turned(on.feet))
                .expect("in the arch");
            assert!(up.dot(turned(on.up)) > 0.999, "{s}: {up}");
            for yaw in [0., 90., 200.] {
                let stands = standing(up, yaw);
                assert!((stands * Vec3::Y).dot(up) > 0.999, "{s}: {stands}");
            }
        }
        // Heading west goes on along the surface: up the wall, then back east overhead.
        let on = |from: Vec3, to: Vec3, yaw: f32| yaw + carried(from, to);
        let wall = on(Vec3::Y, Vec3::X, -90.);
        assert!((standing(Vec3::X, wall) * Vec3::Z).y > 0.999);
        let top = on(Vec3::X, Vec3::NEG_Y, wall);
        assert!((standing(Vec3::NEG_Y, top) * Vec3::Z).x > 0.999);
        assert!(site.up_at(site.threshold()).is_none());
    }

    #[test]
    fn stopping_and_reversing_on_either_bend() -> EngineResult<()> {
        let mut world = World::new();
        let mut arch = Arch::install(&mut world)?;
        for frames in [200, 425] {
            let mut travel = |steps, movement| -> EngineResult<_> {
                for _ in 0..steps {
                    arch.step(
                        &mut world,
                        Controls {
                            movement,
                            use_key: true,
                            ..Default::default()
                        },
                    )?;
                    world.tick_physics(1. / 60.);
                }
                Ok(world.character(arch.walker).unwrap())
            };
            travel(frames, Vec2::Y)?;
            let stop = travel(15, Vec2::ZERO)?;
            let still = travel(60, Vec2::ZERO)?;
            assert!(
                stop.grounded && still.grounded && stop.feet.distance(still.feet) < 0.06,
                "{stop:?} -> {still:?}"
            );
            assert!(stop.up.y.abs() > 0.35 && stop.up.x < -0.35, "{stop:?}");
            let back = travel(45, -Vec2::Y)?;
            assert!(back.feet.y < stop.feet.y - 0.8 && back.grounded, "{back:?}");
            assert_eq!(arch.stage(), Stage::Outbound);
            arch.step(
                &mut world,
                Controls {
                    restart: true,
                    ..Default::default()
                },
            )?;
            assert!(
                world
                    .character(arch.walker)
                    .unwrap()
                    .feet
                    .distance(Section::at(START).feet)
                    < 0.1
            );
        }
        Ok(())
    }

    #[test]
    fn a_ceiling_jump_cannot_take_the_spoon_in_midair() -> EngineResult<()> {
        let mut world = World::new();
        let mut arch = Arch::install(&mut world)?;
        for _ in 0..700 {
            arch.step(
                &mut world,
                Controls {
                    movement: Vec2::Y,
                    ..Default::default()
                },
            )?;
            world.tick_physics(1. / 60.);
        }
        assert!(arch.ready(&world), "{:?}", world.character(arch.walker));
        let mut height = 0.0_f32;
        for frame in 0..85 {
            arch.step(
                &mut world,
                Controls {
                    jump: frame == 0,
                    use_key: frame == 20,
                    ..Default::default()
                },
            )?;
            world.tick_physics(1. / 60.);
            let state = world.character(arch.walker).unwrap();
            height = height.max(HEIGHT - state.feet.y);
            assert!(state.up.y < -0.99);
        }
        assert!(height > 0.5 && arch.ready(&world));
        assert_eq!(arch.stage(), Stage::Outbound);
        arch.step(
            &mut world,
            Controls {
                use_key: true,
                ..Default::default()
            },
        )?;
        assert_eq!(arch.stage(), Stage::Returning);
        arch.step(
            &mut world,
            Controls {
                restart: true,
                ..Default::default()
            },
        )?;
        assert_eq!(arch.stage(), Stage::Outbound);
        Ok(())
    }

    #[test]
    fn walk_upside_down_then_return() -> EngineResult<()> {
        let mut w = World::new();
        let mut a = Arch::install(&mut w)?;
        let mut crossed = [false; 3];
        let mut n = 0;
        for sign in [1., -1.] {
            for _ in 0..800 {
                let cmd = Controls {
                    movement: Vec2::Y * sign,
                    use_key: true,
                    ..Default::default()
                };
                a.step(&mut w, cmd)?;
                w.tick_physics(1. / 60.);
                n += 1;
                let state = w.character(a.walker).unwrap();
                let (normal, gap) = surface(state.feet);
                if n > 15 {
                    assert!(
                        gap.abs() < 0.12 && normal.dot(state.up) > 0.99,
                        "frame {n}, gap {gap}, {state:?}"
                    );
                    assert!(w.camera().up().dot(state.up) > 0.99);
                }
                for (i, axis) in [Vec3::Y, Vec3::NEG_X, Vec3::NEG_Y].iter().enumerate() {
                    if state.grounded && state.up.dot(*axis) > 0.999 {
                        crossed[i] = true;
                    }
                }
                if sign > 0. && a.stage() == Stage::Returning || a.stage() == Stage::Complete {
                    break;
                }
            }
            assert_eq!(
                a.stage(),
                if sign > 0. {
                    Stage::Returning
                } else {
                    Stage::Complete
                },
                "{:?}",
                w.character(a.walker)
            );
        }
        assert_eq!(crossed, [true; 3]);
        Ok(())
    }
}
