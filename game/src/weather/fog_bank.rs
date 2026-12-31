//! The fog one stands in: a wide low body of it round the eye, as thick as the weather says
//! there. The haze of the air alone leaves the land clear for kilometres; this hides it.
use engine::local_fog::{LocalFog, LocalFogId};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_rules::sky_sense::thickness;

/// How far one sees in the thickest, m. Things there are all but gone.
const SEEN_M: f32 = 95.0;
/// How wide the body of it is. In thick fog one never sees to its rim.
const WIDE_M: f32 = 520.0;
/// It reaches this far down under the ground at one's feet (land falls away), and up in all.
const DOWN_M: f32 = 30.0;
const HIGH_M: f32 = 110.0;
/// Every so many metres up it is a third as thick: hills stand out of it.
const THINS_M: f32 = 26.0;
/// How fast it follows the ground under the eye up and down, a second.
const SETTLES: f32 = 0.35;

#[derive(Default)]
pub(super) struct FogBank {
    shown: Option<LocalFogId>,
    /// The ground it lies on, m.
    ground: f32,
}

impl FogBank {
    /// Once a frame: `fog` as the sky has it, `wind` in m/s.
    pub fn follow(&mut self, world: &mut World, c: &Continent, eye: Vec3, fog: f32, wind: f32, dt: f32) -> EngineResult<()> {
        let thick = thickness(fog);
        if thick <= 0.01 {
            self.lift(world);
            return Ok(());
        }
        let ground = c.water_level(eye.x, eye.z).unwrap_or(f32::MIN).max(c.height(eye.x, eye.z));
        let jumped = self.shown.is_none() || (ground - self.ground).abs() > DOWN_M;
        self.ground = if jumped { ground } else { self.ground + (ground - self.ground) * (SETTLES * dt).min(1.0) };
        let fog = body(eye, self.ground, thick, wind);
        match self.shown {
            Some(id) => world.local_fog_mut().set(id, fog)?,
            None => self.shown = Some(world.local_fog_mut().spawn(fog)?),
        }
        Ok(())
    }

    /// It is gone.
    pub fn lift(&mut self, world: &mut World) {
        if let Some(id) = self.shown.take() {
            world.local_fog_mut().remove(id);
        }
    }
}

fn body(eye: Vec3, ground: f32, thick: f32, wind: f32) -> LocalFog {
    // As thick as said where one stands, not at the bottom far under one's feet.
    let at_feet = (-DOWN_M / THINS_M).exp();
    LocalFog::new((eye.x, ground - DOWN_M + HIGH_M * 0.5, eye.z), (WIDE_M, HIGH_M, WIDE_M))
        .visibility(SEEN_M * at_feet / thick)
        .falloff(THINS_M)
        .edge(60.0)
        .patchiness(0.35)
        .patch_size(46.0)
        .wind(Vec3::new(0.8, 0.0, 0.5) * (0.4 + 2.0 * wind))
        .forward(0.45)
        .color(rgb(206, 214, 222))
        .seed(29)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fog_is_as_thick_at_ones_feet_as_it_says_and_never_ends_in_sight() {
        let f = body(Vec3::new(10.0, 52.0, -4.0), 50.0, 1.0, 0.3);
        f.validate().unwrap();
        let here = f.density * (-(50.0 - (f.center.y - f.half_size.y)) / f.falloff_m).exp();
        assert!((here * SEEN_M - 3.9).abs() < 0.1, "{here}");
        assert!(f.half_size.x - f.edge_m > 1.5 * SEEN_M);
        assert!(body(Vec3::ZERO, 0.0, 0.2, 0.0).density < f.density * 0.21);
    }
}
