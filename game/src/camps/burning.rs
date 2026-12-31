//! Which camp fires are seen to burn. Engine runs at most 1024 emitters at once and the world has
//! hundreds of fires, so only those within reach of the eye have flames, smoke and, at night, a glow.
use super::{smoke_over, CampFire, Hue, PILLAR_SMOKE};
use engine::particles::EmitterId;
use engine::prelude::*;
use std::collections::BTreeMap;

/// How far each part is seen, m. A beacon's smoke stands over the land.
const FLAMES_M: f32 = 350.0;
const SMOKE_M: f32 = 500.0;
const PILLAR_M: f32 = 2500.0;
const GLOW_M: f32 = 500.0;
/// What burns goes on until it is so much farther off, so that nothing flickers at the edge.
const KEEPS: f32 = 1.15;
/// It looks about this often, s.
const EVERY_S: f32 = 0.5;
/// How bright one of the six orbs is that make a fire's glow, in linear light: a night's land has
/// about 0.02, a day's about 1.
const GLOW: f32 = 0.09;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Flames,
    Smoke,
    Glow,
}

/// The fires of all camps that stand.
#[derive(Debug, Default)]
pub struct Burning {
    fires: Vec<CampFire>,
    lit: BTreeMap<(usize, Part), EmitterId>,
    /// Until it looks again, s.
    wait_s: f32,
}

impl Burning {
    pub(super) fn add(&mut self, fire: CampFire) {
        self.fires.push(fire);
    }

    /// Once a frame: `night` as [`crate::lantern::night`] has it.
    pub fn follow(&mut self, world: &mut World, night: bool, dt: f32) -> EngineResult<()> {
        self.wait_s -= dt;
        if self.wait_s > 0.0 {
            return Ok(());
        }
        self.wait_s = EVERY_S;
        let eye = world.camera().eye();
        for (i, f) in self.fires.iter().enumerate() {
            let far = f.pos.distance(eye);
            for part in [Part::Flames, Part::Smoke, Part::Glow] {
                let lit = self.lit.get(&(i, part)).copied();
                let shows = far < f.reach(part, night) * if lit.is_some() { KEEPS } else { 1.0 };
                match lit {
                    None if shows => {
                        self.lit.insert((i, part), world.particles_mut().start(f.emitter(part))?);
                    }
                    Some(id) if !shows => {
                        world.particles_mut().stop(id)?;
                        self.lit.remove(&(i, part));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

impl CampFire {
    /// How far off `part` is seen now, m; 0: it has none.
    fn reach(&self, part: Part, night: bool) -> f32 {
        match part {
            Part::Flames => FLAMES_M,
            Part::Smoke if self.smoke_scale >= PILLAR_SMOKE => PILLAR_M,
            Part::Smoke if self.smoke_scale > 0.01 => SMOKE_M,
            Part::Glow if night => GLOW_M,
            _ => 0.0,
        }
    }

    fn emitter(&self, part: Part) -> ParticleEmitter {
        match part {
            Part::Flames => self.flames(),
            Part::Smoke => smoke_over(self),
            Part::Glow => self.glow(),
        }
    }

    /// The glow in the air round it: at night it carries the fire over the land, where the flames
    /// are a dot.
    fn glow(&self) -> ParticleEmitter {
        let color = match self.hue {
            Hue::Warm => rgb(255, 122, 34),
            Hue::Cold => rgb(112, 190, 255),
            Hue::Venom => rgb(130, 255, 120),
            Hue::Rift => rgb(178, 118, 255),
        };
        ParticleEmitter::new(self.pos + Vec3::Y * 0.9)
            .with_silhouette(ParticleSilhouette::SoftOrb)
            .with_blend(ParticleBlend::Additive)
            .with_spread(Vec3::splat(0.15))
            .with_velocity(Vec3::ZERO)
            .with_velocity_jitter(Vec3::ZERO)
            .with_acceleration(Vec3::ZERO)
            .with_turbulence(0.0)
            .with_rate(1.5)
            .with_lifetime(4.0)
            .with_size(2.6 + 2.0 * self.flame_scale.min(1.5))
            .with_size_over_life(SizeOverLife::FadeInOut)
            .with_color(color)
            .with_secondary_color(color)
            .with_emissive_intensity(GLOW)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fire(x: f32, hue: Hue, scale: f32) -> CampFire {
        let pos = Vec3::new(x, 0.0, 0.0);
        CampFire { pos, flames: true, flame_scale: scale, smoke_scale: scale, intensity: 3.0, range: 9.0, hue }
    }

    /// An emitter that Engine refuses stops the game where such a camp comes near.
    #[test]
    fn every_camp_fire_can_burn() {
        for hue in [Hue::Warm, Hue::Cold, Hue::Venom, Hue::Rift] {
            for scale in [0.3, 1.0, 3.0] {
                for part in [Part::Flames, Part::Smoke, Part::Glow] {
                    fire(0.0, hue, scale).emitter(part).validate().unwrap();
                }
            }
        }
    }

    /// 1.320 stopped at its start: one emitter more for every fire of the world was too many.
    #[test]
    fn a_world_full_of_fires_burns_only_round_the_eye() {
        let mut world = World::new();
        let mut b = Burning::default();
        (0..2000).for_each(|i| b.add(fire(i as f32 * 60.0, Hue::Warm, 1.0)));
        world.look_first_person((0.0, 2.0, 0.0), 0.0, 0.0);
        b.follow(&mut world, true, 1.0).unwrap();
        let at_night = b.lit.len();
        assert!((15..40).contains(&at_night), "{at_night}");
        b.follow(&mut world, false, 1.0).unwrap();
        assert!(b.lit.len() < at_night && b.lit.keys().all(|(_, p)| *p != Part::Glow));
        world.look_first_person((60_000.0, 2.0, 0.0), 0.0, 0.0);
        b.follow(&mut world, false, 1.0).unwrap();
        assert!(b.lit.keys().all(|(i, _)| (980..1020).contains(i)));
    }
}
