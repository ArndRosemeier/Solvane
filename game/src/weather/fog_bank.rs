//! The fog of the land: banks of it with torn tops that go with the wind and change on their way,
//! and clear lanes between them in which one sees far. A thicker weather has more and thicker
//! banks, never an even veil over everything (Arnd, 2026-12-31: fog as a filter felt like a bug).
//! It lies in the low ground, so that hills stand out of it.
use engine::local_fog::{FogBanks, LocalFog, LocalFogId};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_rules::sky_sense::thickness;

/// How far one sees into a bank when the fog is thin and when it is thickest, m.
const SEEN_M: [f32; 2] = [90.0, 38.0];
/// How much of the land lies clear between the banks, thin and thickest.
const CLEAR: [f32; 2] = [0.76, 0.5];
/// The mist that is left in a lane, of a bank's.
const LANE: [f32; 2] = [0.02, 0.05];
/// How far it is across a bank, and across the tatters at its edge, m.
const BANK_M: f32 = 100.0;
const TATTERS_M: f32 = 15.0;
/// How high the highest banks stand over the low ground, thin and thickest, m.
const HIGH_M: [f32; 2] = [11.0, 20.0];
/// How wide the body of it is round the eye.
const WIDE_M: f32 = 560.0;
/// It reaches this far down under the low ground (land falls away).
const DOWN_M: f32 = 30.0;
/// The low ground is looked for at so many places round the eye, one a frame.
const LOOKS: usize = 24;
/// The fog's foot is at most this far under or over the ground at the eye: on a hill one stands
/// in the thin top of it, not in none.
const FOOT_M: f32 = 11.0;
/// How fast the foot follows, a second.
const SETTLES: f32 = 0.12;
/// How far off the haze of the air takes what the banks leave, m, in the thickest fog.
const HAZE_M: f32 = 420.0;
/// How much of the sun's light the fog throws to the eye, whichever way one looks.
const SUN_SHARE: f32 = 0.2;

#[derive(Default)]
pub(super) struct FogBank {
    shown: Option<LocalFogId>,
    /// The low ground it lies on, m, and the heights that were found round the eye.
    foot: f32,
    around: Vec<f32>,
    next: usize,
    /// How far the banks have come, m.
    way: Vec3,
}

impl FogBank {
    /// Once a frame: `fog` as the sky has it, `wind` in m/s.
    pub fn follow(&mut self, world: &mut World, c: &Continent, eye: Vec3, fog: f32, wind: f32, dt: f32) -> EngineResult<()> {
        let thick = thickness(fog);
        if thick <= 0.01 {
            self.lift(world);
            return Ok(());
        }
        let ground = |x: f32, z: f32| c.water_level(x, z).unwrap_or(f32::MIN).max(c.height(x, z));
        let here = ground(eye.x, eye.z);
        let look = |k: usize| {
            let (turn, far) = (k as f32 * 2.399, 25.0 + 165.0 * (k as f32 / LOOKS as f32));
            ground(eye.x + turn.sin() * far, eye.z + turn.cos() * far)
        };
        let new = self.shown.is_none() || (here - self.foot).abs() > 2.0 * DOWN_M;
        if new {
            self.around = (0..LOOKS).map(look).collect();
        } else {
            self.next = (self.next + 1) % LOOKS;
            self.around[self.next] = look(self.next);
        }
        let foot = low_ground(&self.around, here);
        self.foot = if new { foot } else { self.foot + (foot - self.foot) * (SETTLES * dt).min(1.0) };
        self.way += Vec3::new(0.85, 0.0, 0.53) * ((0.5 + 0.8 * wind) * dt);
        let fog = body(eye, self.foot, thick, self.way);
        match self.shown {
            Some(id) => world.local_fog_mut().set(id, fog)?,
            None => self.shown = Some(world.local_fog_mut().spawn(fog)?),
        }
        let l = world.light().clone();
        world.set_haze(Some(grey(l.color, l.ambient, self.foot, thick)));
        Ok(())
    }

    /// It is gone.
    pub fn lift(&mut self, world: &mut World) {
        if let Some(id) = self.shown.take() {
            world.local_fog_mut().remove(id);
            world.set_haze(None);
        }
    }
}

/// Where the fog lies: as low as the lower third of the land round `here`, but not far from it.
fn low_ground(around: &[f32], here: f32) -> f32 {
    let mut found = around.to_vec();
    found.sort_by(f32::total_cmp);
    found[found.len() / 3].clamp(here - FOOT_M, here + FOOT_M)
}

/// What is left of the light where banks no longer hide anything, far off: only so much that the
/// land beyond the drawn fog is lost in it. Near things keep their colours.
fn grey(sun: Vec3, sky: f32, foot: f32, thick: f32) -> Haze {
    let light = (sun * (1.0 - sky) * SUN_SHARE + Vec3::splat(sky * 0.85)) * Vec3::new(0.73, 0.78, 0.84);
    let color = Color { r: light.x, g: light.y, b: light.z, a: 1.0 };
    Haze::new(color, HAZE_M / thick).thinning_above(foot, 30.0)
}

/// How much of something at `at` shows through the banks before it (0..1). Effects that are drawn
/// over the fog (a column of steam) take this much of their strength, or they would shine out of it.
pub fn shows_through(world: &World, at: Vec3) -> f32 {
    const STEPS: usize = 10;
    let eye = world.camera().eye();
    let step = (at - eye) / STEPS as f32;
    let banks = world.local_fog().iter().map(|(_, f)| f).filter(|f| f.banks.is_some());
    let lost: f32 = banks.map(|f| (0..STEPS).map(|i| f.density_at(eye + step * (i as f32 + 0.5))).sum::<f32>()).sum();
    (-lost * step.length()).exp()
}

fn body(eye: Vec3, foot: f32, thick: f32, way: Vec3) -> LocalFog {
    let at = |[thin, most]: [f32; 2]| thin + (most - thin) * thick;
    let high = at(HIGH_M);
    let tall = DOWN_M + high * 1.6;
    LocalFog::new((eye.x, foot - DOWN_M + tall * 0.5, eye.z), (WIDE_M, tall, WIDE_M))
        .visibility(at(SEEN_M))
        .edge(80.0)
        .patchiness(0.7)
        .patch_size(TATTERS_M)
        .wind(Vec3::ZERO)
        .drift(way)
        .banks(FogBanks { size_m: BANK_M, clear: at(CLEAR), lane: at(LANE), high_m: high, foot_m: DOWN_M })
        .forward(0.35)
        .color(rgb(222, 229, 236))
        // It comes and goes with the weather.
        .opacity((thick * 6.0).min(1.0))
        .seed(29)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far one sees along the ground from many places, m: at most 260.
    fn sights(thick: f32) -> Vec<f32> {
        let f = body(Vec3::new(10.0, 52.0, -4.0), 50.0, thick, Vec3::new(400.0, 0.0, 90.0));
        f.validate().unwrap();
        let mut found: Vec<f32> = (0..64)
            .map(|k| {
                let (sin, cos) = (k as f32 * 0.098).sin_cos();
                let mut left = 3.0;
                (1..65).map(|i| i as f32 * 4.0).find(|far| {
                    left -= f.density_at(Vec3::new(10.0 + sin * far, 52.0, -4.0 + cos * far)) * 4.0;
                    left < 0.0
                }).unwrap_or(260.0)
            })
            .collect();
        found.sort_by(f32::total_cmp);
        found
    }

    /// Fog that is as thick wherever one looks is a filter, not fog.
    #[test]
    fn one_sees_far_down_the_lanes_and_not_far_into_the_banks() {
        let (thick, thin) = (sights(1.0), sights(0.3));
        assert!(thick[8] < 80.0 && thick[56] > 1.8 * thick[8], "{thick:?}");
        assert!(thin[32] > 1.3 * thick[32], "{thin:?}");
    }

    #[test]
    fn it_lies_in_the_low_ground_and_hills_stand_out_of_it() {
        let valley: Vec<f32> = (0..24).map(|i| if i % 2 == 0 { 40.0 } else { 70.0 }).collect();
        assert_eq!(low_ground(&valley, 42.0), 40.0);
        assert_eq!(low_ground(&valley, 70.0), 70.0 - FOOT_M);
        let f = body(Vec3::ZERO, 40.0, 1.0, Vec3::ZERO);
        let most = |y: f32| (0..200).map(|i| f.density_at(Vec3::new(i as f32, y, 0.0))).fold(0.0, f32::max);
        assert!(most(42.0) > 0.08 && most(40.0 + HIGH_M[1]) < 0.01);
    }
}
