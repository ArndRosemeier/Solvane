//! The works of the house: the hands of its four dials, the wheels behind
//! them, the rings over the crown and the sun that swings in the sun stair.
//! Everything goes by the world's clock. Before the supper the clock is wrong
//! on purpose: it has waited 37 years for a thirteenth hour that never ends.
use super::*;
use crate::towns::canopy::carving::{bend, rib, tapered};
use dial::{Hands, Peace};
use gears::{Works, KINDS};
use std::f32::consts::TAU;

mod dial;
mod gears;
mod heavens;

/// Out of sight behind the haze of the town below.
const SEEN_M: f32 = 700.;

fn gold() -> Color {
    rgb(204, 155, 88)
}
fn ink() -> Color {
    rgb(24, 29, 50)
}
fn light() -> Color {
    rgb(255, 215, 141)
}

fn at(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

/// Parts of one thing in metal and in light, joined to one mesh.
#[derive(Default)]
struct Piece {
    metal: Mesh,
    glow: Mesh,
}

impl Piece {
    fn join(mut self, metallic: f32) -> EngineResult<PreparedMesh> {
        self.metal.set_surface_material(SurfaceMaterial { metallic, roughness: 0.8 - metallic * 0.78, ..Default::default() });
        self.glow.set_surface_material(SurfaceMaterial { emission: 1.6, ..Default::default() });
        self.metal.append_translated(&self.glow, Vec3::ZERO)?;
        Ok(self.metal.prepare())
    }
}

/// Something that happens again and again, always `at_s` into its `period_s`.
struct Beat {
    period_s: f64,
    at_s: f64,
    last: Option<i64>,
}

impl Beat {
    fn new(period_s: f64, at_s: f64) -> Self {
        Self { period_s, at_s, last: None }
    }

    /// True in the frame it happens. Whoever arrives later missed it.
    fn falls(&mut self, seconds: f64) -> bool {
        let n = ((seconds - self.at_s) / self.period_s).floor() as i64;
        self.last.replace(n).is_some_and(|last| n == last + 1)
    }
}

pub(super) struct Clockwork {
    origin: Vec3,
    cast: Cast,
    dials: Vec<dial::Dial>,
    /// The first of its rings in `cast`, and of the pendulum.
    rings: usize,
    pendulum: usize,
    works: Works,
    wheels: Vec<Mesh>,
    sets: Vec<EntityId>,
    trail: Vec<engine::fx_lines::FxLineId>,
    peace: Peace,
    clang: Beat,
    swing: Beat,
}

impl Clockwork {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let mut cast = Cast::default();
        let tower = house.origin + house.decks["clock"].center;
        let dials = dial::raise(&mut cast, tower)?;
        let rings = heavens::orrery(&mut cast, house.origin + house.decks["crown"].center)?;
        let pendulum = heavens::pendulum(&mut cast, house.origin)?;
        let decks = |key: &str| (house.origin + house.decks[key].center, house.decks[key].half);
        let works = Works::set(house.origin, &decks, &mut cast)?;
        let wheels = KINDS.iter().map(gears::wheel).collect::<EngineResult<_>>()?;
        Ok(Self {
            origin: house.origin,
            cast,
            dials,
            rings,
            pendulum,
            works,
            wheels,
            sets: vec![],
            trail: vec![],
            peace: Peace::default(),
            clang: Beat::new(dial::WAIT_S, dial::CLANG_S),
            swing: Beat::new(heavens::SWING_S * 0.5, 0.),
        })
    }

    fn sound(&mut self, see: &mut Seen<'_>) {
        let seconds = see.now.seconds;
        // Asked every frame, or the next one would count as missed.
        let (clang, swing) = (self.clang.falls(seconds), self.swing.falls(seconds));
        if clang && !self.peace.made() {
            let near = self.dials.iter().map(|d| d.at).min_by(|a, b| a.distance(see.eye).total_cmp(&b.distance(see.eye)));
            see.heard.extend(near.map(|p| ("palace_hand", p)));
        }
        if swing {
            see.heard.push(("palace_swing", self.origin + heavens::bob(seconds)));
        }
    }
}

impl Part for Clockwork {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        if let Some(wheel) = self.wheels.pop() {
            let id = world.spawn_instanced(wheel);
            world.set_casts_shadow(id, false)?;
            world.set_exterior(id, true)?;
            world.set_passable(id, true)?;
            // Popped from the end: kept in the order of KINDS.
            self.sets.insert(0, id);
            return Ok(false);
        }
        if self.trail.is_empty() {
            for (width, glow, _) in heavens::TRAIL {
                let line = FxLine::open(vec![self.origin; heavens::TRAIL_POINTS], light()).width(width).glow(glow);
                self.trail.push(world.fx_lines_mut().spawn(line)?);
            }
        }
        self.cast.enter(world, 3)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let hub = self.origin + Y * 80.;
        if see.eye.distance(hub) > SEEN_M {
            return Ok(());
        }
        let seconds = see.now.seconds;
        self.peace.step(see.who.done(FINALE), see.dt);
        let hands = Hands::waiting(seconds).toward(Hands::telling(see.now.hours), self.peace.0);
        for d in &self.dials {
            d.point(world, &self.cast, hands)?;
        }
        for k in 0..heavens::RINGS {
            self.cast.put(world, self.rings + k, heavens::ring(k, self.origin, seconds))?;
        }
        self.cast.put(world, self.pendulum, heavens::hang(self.origin, seconds))?;
        for (id, (_, _, every_s)) in self.trail.iter().zip(heavens::TRAIL) {
            let line = world.fx_lines_mut().get_mut(*id).ok_or(EngineError::UnknownEntity)?;
            for (k, p) in line.points.iter_mut().enumerate() {
                *p = self.origin + heavens::bob(seconds - every_s * k as f64);
            }
        }
        for (id, places) in self.sets.iter().zip(self.works.turned(see.eye, seconds, hands)) {
            world.set_instances(*id, places)?;
        }
        self.sound(see);
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        None // The dials and the great rings tell the town the hour.
    }

    fn leave(&mut self, world: &mut World) {
        self.cast.leave(world);
        for id in self.sets.drain(..) {
            world.despawn(id);
        }
        for id in self.trail.drain(..) {
            world.fx_lines_mut().remove(id);
        }
    }

    fn voices(&self) -> Vec<(&'static str, Vec3)> {
        // Among the wheels under the dials: faint in the gallery, clear in the
        // clock room and still there at the supper table.
        vec![("palace_works", self.dials[0].at.lerp(self.dials[2].at, 0.5) - Y * 6.)]
    }
}
