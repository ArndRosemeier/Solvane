//! What the sunlit sand throws back into a gate of rock: a few lamps without
//! shadows that go with the daylight, so that the corals on its dim inside
//! keep their colours. At night they are out.
use engine::prelude::*;

/// How bright one is at noon, and how far it reaches, m.
const BRIGHT: f32 = 3.4;
const REACH_M: f32 = 15.;

#[derive(Default)]
pub(super) struct Bounce {
    lamps: Vec<LampId>,
    at: Vec<Vec3>,
}

fn lamp(at: Vec3, day: f32) -> Lamp {
    Lamp::point(at, rgb(214, 236, 240), BRIGHT * day, REACH_M)
}

impl Bounce {
    pub(super) fn settle(&mut self, world: &mut World, at: Vec<Vec3>) -> EngineResult<()> {
        for id in self.lamps.drain(..) {
            world.remove_lamp(id);
        }
        self.at = at;
        self.lamps = self.at.iter().map(|p| world.add_lamp(lamp(*p, 0.))).collect::<EngineResult<_>>()?;
        self.update(world)
    }

    pub(super) fn update(&self, world: &mut World) -> EngineResult<()> {
        if self.lamps.is_empty() {
            return Ok(());
        }
        let sky = world.physical_sky();
        let day = sky.map_or(1., |s| crate::ambient::daylight(s.hour) * s.weather.sun.clamp(0.3, 1.));
        self.lamps.iter().zip(&self.at).try_for_each(|(id, at)| world.set_lamp(*id, lamp(*at, day)))
    }
}
