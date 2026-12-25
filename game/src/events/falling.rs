//! The streak of a falling star: a burning head, a long broken trail that
//! hangs in the air a while, the light it throws on the land, and the
//! flash and the thrown-up earth where it comes down.
use engine::fx_lines::{FxLine, FxLineId};
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::particles::{
    ParticleBlend, ParticleCollision, ParticleShape, ParticleSilhouette, SizeOverLife,
};
use engine::prelude::*;
use solvane_base::ease::smoothstep;
use solvane_base::flat;
use solvane_rules::happenings::{Happening, Kind, StarDef};
use solvane_rules::rng::Rng;

/// The trail hangs in the air this long after the star is down.
pub const LINGERS_S: f64 = 14.0;
/// Where it comes from: this far away over the ground, this high.
const FROM_M: f32 = 1500.0;
const HIGH_M: f32 = 900.0;
/// The trail's pieces and how much of the way it is long.
const PIECES: usize = 14;
const TRAIL: f32 = 0.3;
const FLASH_S: f32 = 0.9;

pub struct Falling {
    pub id: String,
    /// Where it comes down.
    pub ground: Vec3,
    from: Vec3,
    falls_s: f32,
    /// How bright each piece of the trail is: it breaks up.
    pieces: [f32; PIECES],
    lines: Vec<FxLineId>,
    vapour: Option<FxLineId>,
    head: Option<FxVolumeId>,
    lamp: Option<LampId>,
    landed: bool,
}

/// How long a star has been in the sky (or its trail in the air), if this
/// event is one and it can still be seen.
pub fn seen_for(now: &Happening, star: &StarDef, clock_s: f64) -> Option<f64> {
    let since = clock_s - now.starts_s;
    (now.kind == Kind::FallenStar && (0.0..star.falls_s + LINGERS_S).contains(&since))
        .then_some(since)
}

impl Falling {
    pub fn new(now: &Happening, star: &StarDef) -> Self {
        let mut rng = Rng::new(now.seed() ^ 0xFA11);
        let [x, z] = flat::toward(rng.range([0.0, 360.0]));
        let ground = Vec3::from(now.at);
        Self {
            id: now.id(),
            ground,
            from: ground + Vec3::new(x * FROM_M, HIGH_M, z * FROM_M),
            falls_s: star.falls_s as f32,
            pieces: std::array::from_fn(|_| rng.range([0.35, 1.0])),
            lines: vec![],
            vapour: None,
            head: None,
            lamp: None,
            landed: false,
        }
    }

    pub fn comes_from(&self) -> Vec3 {
        self.from
    }

    /// Where it is after `share` of the fall. It comes in flat and dips.
    pub fn at(&self, share: f32) -> Vec3 {
        let mut p = self.from.lerp(self.ground, share);
        p.y += HIGH_M * 0.22 * (share * std::f32::consts::PI).sin();
        p
    }

    /// `since`: seconds since it was first seen. True once, in the moment
    /// it comes down.
    pub fn update(&mut self, world: &mut World, since: f32) -> EngineResult<bool> {
        let share = since / self.falls_s;
        self.trail(world, share)?;
        self.vapour(world, since, share)?;
        self.light(world, since, share)?;
        let landing = share >= 1.0 && !self.landed;
        if landing {
            self.landed = true;
            // Someone who joins later finds the dust settled.
            if since < self.falls_s + 1.0 {
                self.strike(world)?;
            }
            return Ok(since < self.falls_s + 1.0);
        }
        Ok(false)
    }

    /// The bright pieces right behind the head.
    fn trail(&mut self, world: &mut World, share: f32) -> EngineResult<()> {
        if share >= 1.0 + TRAIL {
            for id in self.lines.drain(..) {
                world.fx_lines_mut().remove(id);
            }
            return Ok(());
        }
        let rise = smoothstep(0.0, 0.12, share);
        for i in 0..PIECES {
            let [near, far] = [i, i + 1].map(|k| (k as f32 / PIECES as f32).powf(1.6) * TRAIL);
            // A gap at the end of each piece, wider the older it is.
            let gap = (far - near) * 0.35 * i as f32 / PIECES as f32;
            let ends = [share - near, share - far + gap].map(|s| s.clamp(0.0, 1.0));
            let age = i as f32 / PIECES as f32;
            let gone = ends[0] - ends[1] < 1e-4;
            let line = FxLine::open(
                vec![
                    self.at(ends[0]),
                    self.at(if gone { ends[0] - 1e-3 } else { ends[1] }),
                ],
                rgb(255, 250, 240).lerp(rgb(110, 170, 255), age.sqrt()),
            )
            .width(3.4 * (1.0 - age) + 0.5)
            .glow(7.0 * (1.0 - age).powi(2) + 0.6)
            .opacity(if gone {
                0.0
            } else {
                rise * self.pieces[i] * (1.0 - age * 0.8)
            });
            match self.lines.get(i) {
                Some(&id) => {
                    if let Some(old) = world.fx_lines_mut().get_mut(id) {
                        *old = line;
                    }
                }
                None => {
                    let id = world.fx_lines_mut().spawn(line)?;
                    self.lines.push(id);
                }
            }
        }
        Ok(())
    }

    /// The thin line it leaves in the air, which spreads and fades.
    fn vapour(&mut self, world: &mut World, since: f32, share: f32) -> EngineResult<()> {
        let left = 1.0 - ((since - self.falls_s) / LINGERS_S as f32).clamp(0.0, 1.0);
        let end = share.clamp(0.02, 1.0);
        let points = (0..=24).map(|i| self.at(end * i as f32 / 24.0)).collect();
        let line = FxLine::open(points, rgb(150, 178, 214))
            .width(2.0 + 5.0 * (1.0 - left))
            .glow(0.35)
            .opacity(0.32 * left * left);
        match self.vapour {
            Some(id) => {
                if let Some(old) = world.fx_lines_mut().get_mut(id) {
                    *old = line;
                }
            }
            None => self.vapour = Some(world.fx_lines_mut().spawn(line)?),
        }
        Ok(())
    }

    /// The burning head with its light, then the flash on the ground.
    fn light(&mut self, world: &mut World, since: f32, share: f32) -> EngineResult<()> {
        let flash = 1.0 - ((since - self.falls_s) / FLASH_S).clamp(0.0, 1.0);
        if share >= 1.0 && flash <= 0.0 {
            self.dark(world);
            return Ok(());
        }
        let at = if share < 1.0 {
            self.at(share)
        } else {
            self.ground + Vec3::Y * 4.0
        };
        let (size, strength) = if share < 1.0 {
            (5.0, smoothstep(0.0, 0.1, share))
        } else {
            (9.0 + 16.0 * (1.0 - flash), flash * flash)
        };
        let glow = FxVolume::glow(at, size, rgb(190, 218, 255))
            .density(0.5)
            .heat(5.0)
            .opacity(strength);
        match self.head {
            Some(id) => world.fx_volumes_mut().set(id, glow)?,
            None => self.head = Some(world.fx_volumes_mut().spawn(glow)?),
        }
        let lamp = Lamp::point(at, rgb(170, 205, 255), 900.0 * strength, 320.0);
        match self.lamp {
            Some(id) => world.set_lamp(id, lamp)?,
            None => self.lamp = Some(world.add_lamp(lamp)?),
        }
        Ok(())
    }

    /// Earth, stones and dust thrown up where it strikes.
    fn strike(&self, world: &mut World) -> EngineResult<()> {
        let at = self.ground + Vec3::Y * 0.6;
        let clods = ParticleEmitter::new(at)
            .with_silhouette(ParticleSilhouette::Chunk)
            .with_blend(ParticleBlend::Alpha)
            .with_shape(ParticleShape::Cone)
            .with_velocity(Vec3::Y * 19.0)
            .with_spread(Vec3::new(9.0, 6.0, 9.0))
            .with_acceleration(Vec3::Y * -9.8)
            .with_color(rgb(74, 58, 44))
            .with_secondary_color(rgb(112, 100, 86))
            .with_size(0.34)
            .with_size_variation(0.7)
            .with_collision(ParticleCollision {
                bounce: 0.2,
                friction: 0.7,
            })
            .with_lifetime(6.0)
            .with_burst_count(150);
        let dust = ParticleEmitter::new(at)
            .with_silhouette(ParticleSilhouette::Puff)
            // Dust takes the sky's light: added up, it would glow.
            .with_blend(ParticleBlend::Alpha)
            .with_shape(ParticleShape::Ring)
            .with_velocity(Vec3::Y * 3.4)
            .with_spread(Vec3::new(7.0, 2.4, 7.0))
            .with_drag(0.9)
            .with_color(rgb(128, 114, 98).with_alpha(0.3))
            .with_secondary_color(rgb(92, 84, 78).with_alpha(0.0))
            .with_size(3.6)
            .with_size_variation(0.5)
            .with_size_over_life(SizeOverLife::Expand)
            .with_lifetime(9.0)
            .with_burst_count(56);
        let sparks = ParticleEmitter::new(at)
            .with_silhouette(ParticleSilhouette::SparkStreak)
            .with_shape(ParticleShape::Cone)
            .with_blend(ParticleBlend::Additive)
            .with_velocity(Vec3::Y * 22.0)
            .with_spread(Vec3::new(14.0, 9.0, 14.0))
            .with_acceleration(Vec3::Y * -9.8)
            .with_color(rgb(210, 230, 255))
            .with_secondary_color(rgb(120, 170, 255))
            .with_size(0.12)
            .with_emissive_intensity(6.0)
            .with_lifetime(2.6)
            .with_burst_count(160);
        for e in [clods, dust, sparks] {
            world.particles_mut().burst(e)?;
        }
        Ok(())
    }

    fn dark(&mut self, world: &mut World) {
        if let Some(id) = self.head.take() {
            world.fx_volumes_mut().remove(id);
        }
        if let Some(id) = self.lamp.take() {
            world.remove_lamp(id);
        }
    }

    pub fn end(mut self, world: &mut World) -> EngineResult<()> {
        self.dark(world);
        for id in self.lines.drain(..).chain(self.vapour.take()) {
            world.fx_lines_mut().remove(id);
        }
        Ok(())
    }
}

/// Every other event began with a star coming down on it, dust and all.
#[test]
fn a_star_falls_for_a_fallen_star_alone() {
    let star = &solvane_rules::test_rules().events.star;
    for kind in Kind::ALL {
        let now = Happening {
            kind,
            at: [0.0; 3],
            way: vec![],
            leg: Default::default(),
            starts_s: 100.0,
            ends_s: 900.0,
            level: 1,
        };
        assert_eq!(
            seen_for(&now, star, 101.0).is_some(),
            kind == Kind::FallenStar,
            "{}",
            kind.id()
        );
        assert_eq!(
            seen_for(&now, star, 99.0).or(seen_for(&now, star, 700.0)),
            None
        );
    }
}
