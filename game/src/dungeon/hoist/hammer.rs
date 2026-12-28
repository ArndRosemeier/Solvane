//! The forge beat is decorative. Only the anvil is solid, so a moving
//! hammer cannot trap a player or alter combat on another client.
use super::*;
use engine_waterfalls::{ActiveFall, PreparedFall};

struct Prepared {
    head: PreparedMesh,
    fall: PreparedFall,
    blow: Sound,
}
impl Prepared {
    fn new(base: Place) -> EngineResult<Self> {
        let mut m = Mesh::new();
        for (y, size, tint) in [
            (0.58, v(4., 1.16, 2.7), foundry::iron()),
            (1.23, v(4.5, 0.27, 3.), foundry::brass()),
            (2.34, v(4.25, 2., 2.85), foundry::copper()),
            (3.4, v(4.55, 0.26, 3.1), foundry::brass()),
            (7., v(1.7, 7., 1.7), foundry::iron()),
        ] {
            m.add_box(Y * y, size, tint)?;
        }
        for x in [-1.6, -0.8, 0., 0.8, 1.6] {
            m.add_box(v(x, 2.34, 0.), v(0.14, 1.96, 3.), foundry::brass())?;
        }
        let behind = base.to_matrix().transform_vector3(-Vec3::Z);
        let fall = Waterfall {
            ends: engine_waterfalls::Ends::POOLS,
            lip: base.position + behind * 7. + Y * 13.,
            direction: Vec2::new(-behind.x, -behind.z),
            width: 9.,
            drop_m: 12.75,
            speed: 0.93,
            seed: 1331,
        }
        .prepare()?;
        Ok(Self {
            head: foundry::metal(m)?,
            fall,
            blow: installation::strike(57., 0.48)?,
        })
    }
}
struct Active {
    head: EntityId,
    light: LampId,
    fall: ActiveFall,
    blow: Sound,
}
pub(super) struct Hammer {
    base: Place,
    job: Option<Job<EngineResult<Prepared>>>,
    active: Option<Active>,
    beat: f32,
}
impl Hammer {
    pub fn new(base: Place) -> Self {
        Self {
            base,
            job: None,
            active: None,
            beat: 0.,
        }
    }
    pub fn sync(
        &mut self,
        world: &mut World,
        eye: Vec3,
        dt: f32,
        water: &mut Option<Arc<WaterfallMaterial>>,
        calibration: bool,
    ) -> EngineResult<()> {
        let mut pose = self.base;
        let p = pose.position;
        if p.distance_squared(eye) > 125. * 125. {
            if let Some(a) = self.active.take() {
                world.despawn(a.head);
                world.remove_lamp(a.light);
                a.fall.remove(world);
            }
            return Ok(());
        }
        if self.active.is_none() {
            let parts = if calibration {
                Prepared::new(pose)?
            } else if let Some(job) = &self.job {
                let Some(result) = job.poll() else {
                    return Ok(());
                };
                self.job = None;
                result.map_err(bad)??
            } else {
                self.job =
                    Some(Job::start("drop hammer", move || Prepared::new(pose)).map_err(bad)?);
                return Ok(());
            };
            let water = water_for(water, world)?;
            self.active = Some(Active {
                fall: water.install(world, parts.fall)?,
                head: world.place_prepared(parts.head, pose)?,
                light: world.add_lamp(Lamp::point(p + Y * 4.5, foundry::hot(), 1., 19.))?,
                blow: parts.blow,
            });
        }
        let a = self.active.as_ref().unwrap();
        let t = self.beat;
        self.beat = (t + dt).rem_euclid(5.);
        if t > self.beat {
            world.play_sound_at(&a.blow, p + Y * 4.);
        }
        let pull = ((self.beat - 0.64) / 3.2).clamp(0., 1.);
        let drop = ((self.beat - 4.16) / 0.84).clamp(0., 1.);
        pose.position += Y * (4.05 + 5.9 * (engine::ease::s_curve(pull) - drop * drop));
        world.set_place(a.head, pose)?;
        world.set_lamp(
            a.light,
            Lamp::point(
                p + Y * 4.45,
                foundry::hot(),
                2. + 78. * (-self.beat * 4.6).exp(),
                26.,
            ),
        )
    }
}
