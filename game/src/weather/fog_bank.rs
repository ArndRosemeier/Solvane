//! The fog of the land: banks of it with torn tops that go with the wind and change on their way,
//! and clear lanes between them in which one sees far. A thicker weather has more and thicker
//! banks, never an even veil over everything (Arnd, 2026-12-31: fog as a filter felt like a bug).
//! It lies in the low ground, so that hills stand out of it.
use engine::local_fog::{FogBanks, LocalFog, LocalFogId};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_base::srgb::Srgb;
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
/// What each of them does to the light in it (linear).
const FOG: Vec3 = Vec3::new(0.73, 0.78, 0.84);
const DUST: Vec3 = Vec3::new(0.40, 0.31, 0.22);
/// Earth in the air: what a storm blows about where the region names no other colour. It is dull and
/// dark, for the sun in it adds the glow (a redder one turned the whole view orange, a filter again).
pub(super) const EARTH: Srgb = Srgb([150, 138, 124]);
/// So much faster than fog a storm drives its dust along, for each m/s of wind.
const BLOWN: f32 = 2.5;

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
    /// Once a frame: `fog` as the sky has it and how much of it is dust, the colour of that dust,
    /// `wind` in m/s.
    #[allow(clippy::too_many_arguments)]
    pub fn follow(&mut self, world: &mut World, c: &Continent, eye: Vec3, [fog, dust]: [f32; 2], storm: Srgb, wind: f32, dt: f32) -> EngineResult<()> {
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
        self.way += Vec3::new(0.85, 0.0, 0.53) * ((0.5 + (0.8 + BLOWN * dust) * wind) * dt);
        let fog = body(eye, self.foot, thick, tint(dust, storm), self.way);
        match self.shown {
            Some(id) => world.local_fog_mut().set(id, fog)?,
            None => self.shown = Some(world.local_fog_mut().spawn(fog)?),
        }
        let l = world.light().clone();
        world.set_haze(Some(grey(l.color, l.ambient, self.foot, thick, FOG.lerp(dirt(storm), dust))));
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
fn grey(sun: Vec3, sky: f32, foot: f32, thick: f32, air: Vec3) -> Haze {
    let light = (sun * (1.0 - sky) * SUN_SHARE + Vec3::splat(sky * 0.85)) * air;
    let color = Color { r: light.x, g: light.y, b: light.z, a: 1.0 };
    Haze::new(color, HAZE_M / thick).thinning_above(foot, 30.0)
}

/// What a storm of this colour does to the light in it: as `DUST` is to `EARTH`.
fn dirt(storm: Srgb) -> Vec3 {
    let linear = |c: Srgb| {
        let c = Color::from(c);
        Vec3::new(c.r, c.g, c.b)
    };
    DUST * linear(storm) / linear(EARTH)
}

/// The colour of the bank: white fog, or what the storm has in the air.
fn tint(dust: f32, storm: Srgb) -> Color {
    let (fog, earth) = (rgb(222, 229, 236), Color::from(storm));
    let mix = |a: f32, b: f32| a + (b - a) * dust;
    Color { r: mix(fog.r, earth.r), g: mix(fog.g, earth.g), b: mix(fog.b, earth.b), a: 1.0 }
}

fn body(eye: Vec3, foot: f32, thick: f32, color: Color, way: Vec3) -> LocalFog {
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
        .color(color)
        // It comes and goes with the weather.
        .opacity((thick * 6.0).min(1.0))
        .seed(29)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far one sees along the ground from 16 places in 16 directions each, m, sorted: at most 260.
    fn sights(thick: f32) -> Vec<f32> {
        let f = body(Vec3::new(0.0, 52.0, 0.0), 50.0, thick, tint(0.0, EARTH), Vec3::new(400.0, 0.0, 90.0));
        f.validate().unwrap();
        let sight = |k: usize| {
            let from = Vec3::new((k / 64) as f32 * 40.0 - 60.0, 52.0, (k / 16 % 4) as f32 * 40.0 - 60.0);
            let (sin, cos) = (k as f32 * 0.3927).sin_cos();
            let mut left = 3.0;
            let hidden = (1..65).map(|i| i as f32 * 4.0).find(|far| {
                left -= f.density_at(from + Vec3::new(sin, 0.0, cos) * *far) * 4.0;
                left < 0.0
            });
            hidden.unwrap_or(260.0)
        };
        let mut found: Vec<f32> = (0..256).map(sight).collect();
        found.sort_by(f32::total_cmp);
        found
    }

    /// Fog that is as thick wherever one looks is a filter, not fog.
    #[test]
    fn one_sees_far_down_the_lanes_and_not_far_into_the_banks() {
        let (thick, thin) = (sights(1.0), sights(0.3));
        assert!(thick[32] < 60.0 && thick[224] > 2.5 * thick[32], "{} {}", thick[32], thick[224]);
        assert!(thin[128] > 1.3 * thick[128], "{} {}", thin[128], thick[128]);
    }

    #[test]
    fn it_lies_in_the_low_ground_and_hills_stand_out_of_it() {
        let valley: Vec<f32> = (0..24).map(|i| if i % 2 == 0 { 40.0 } else { 70.0 }).collect();
        assert_eq!(low_ground(&valley, 42.0), 40.0);
        assert_eq!(low_ground(&valley, 70.0), 70.0 - FOOT_M);
        let f = body(Vec3::ZERO, 40.0, 1.0, tint(0.0, EARTH), Vec3::ZERO);
        let most = |y: f32| (0..200).map(|i| f.density_at(Vec3::new(i as f32, y, 0.0))).fold(0.0, f32::max);
        assert!(most(42.0) > 0.08 && most(40.0 + HIGH_M[1]) < 0.01);
    }
}
