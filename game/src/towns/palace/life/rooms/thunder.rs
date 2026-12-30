//! A small storm that sulks under its ceiling: it drifts about, mutters, and
//! its light falls out through the door onto the bridge. It stays high, and
//! its flashes are soft and short, so nothing on the floor is hidden.
use super::*;

const NEAR_M: f32 = super::super::DARK_M;
/// It thinks of a flash this often (s), and has one two times in three.
const BEAT_S: f64 = 6.3;
/// Seconds the sound is behind the light.
const LATE_S: f32 = 0.7;

struct Up {
    puffs: Vec<FxVolumeId>,
    /// In the cloud, and at the door.
    lamps: [LampId; 2],
    drizzle: EmitterId,
}

pub(super) struct Sulk {
    middle: Vec3,
    door: Vec3,
    up: Option<Up>,
    heard: i64,
}

impl Sulk {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let room = &house.decks["storm"];
        let middle = house.origin + room.center;
        Ok(Self { middle, door: middle + vec(0., 3.2, room.half.z + 1.2), up: None, heard: i64::MIN })
    }

    /// It goes round the lamp, up under the beams, over all heads.
    fn cloud(&self, t: f32) -> Vec3 {
        let (a, out) = (t * 0.045, 7. + 1.4 * (t * 0.071).sin());
        self.middle + vec(out * a.sin(), 6.3 + 0.25 * (t * 0.31).sin(), out * a.cos())
    }

    fn puffs(&self, t: f32, flash: f32) -> [FxVolume; 4] {
        let c = self.cloud(t);
        let grey = rgb(84, 90, 118).lerp(rgb(190, 204, 255), 0.75 * flash);
        [(vec(0., 0.1, 0.), 2.1), (vec(1.55, -0.05, 0.4), 1.7), (vec(-1.5, -0.1, -0.35), 1.8), (vec(0.35, 0.55, -0.9), 1.6)]
            .into_iter()
            .enumerate()
            .map(|(i, (by, r))| {
                let swell = 1. + 0.07 * (t * 0.8 + i as f32 * 1.7).sin();
                FxVolume::smoke(c + by, r * swell, grey).density(1.5).detail(1.6).erosion(0.38).turbulence(0.5).flow(vec(0.12, 0.05, 0.1)).seed(40 + i as u32)
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap_or_else(|_| unreachable!("four lumps"))
    }

    /// The beat it is in, and how bright it is `t` seconds into it.
    fn flash(&self, seconds: f64) -> (i64, f32, f32) {
        let n = seconds.div_euclid(BEAT_S) as i64;
        let t = seconds.rem_euclid(BEAT_S) as f32 - 1. - 3. * dice(n, 31);
        if dice(n, 32) > 0.67 {
            return (n, t, 0.);
        }
        // Two soft beats that die away, the second the stronger.
        let beat = |t: f32, long: f32| smoothstep(0., 0.05, t) * (-(t.max(0.)) / long).exp();
        (n, t, (0.55 * beat(t, 0.09) + beat(t - 0.22, 0.2)).min(1.))
    }

    fn lamps(&self, t: f32, flash: f32) -> [Lamp; 2] {
        let blue = rgb(170, 192, 255);
        [
            // Never quite dark inside: it is a storm after all.
            Lamp::point(self.cloud(t) - Y * 0.9, blue, 0.5 + 9. * flash, 15.),
            Lamp::point(self.door, blue, 0.02 + 6. * flash, 13.),
        ]
    }
}

impl Part for Sulk {
    fn enter(&mut self, _: &mut World) -> EngineResult<bool> {
        Ok(true)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        if self.middle.distance(see.eye) > NEAR_M {
            self.leave(world);
            return Ok(());
        }
        // It repeats after a day at the latest: small numbers stay exact.
        let t = see.now.seconds.rem_euclid(86_400.) as f32;
        let (n, since, flash) = self.flash(see.now.seconds);
        let drizzle = |c: Vec3| {
            let water = rgb(176, 196, 226);
            ParticleEmitter::new(c - Y * 1.1)
                .with_silhouette(ParticleSilhouette::SparkStreak)
                .with_blend(ParticleBlend::Alpha)
                .with_shape(ParticleShape::Sphere)
                .with_spread(vec(1.8, 0.2, 1.2))
                .with_velocity(vec(0.1, -5.5, 0.))
                .with_rate(46.)
                .with_lifetime(0.85)
                .with_size(0.02)
                .with_velocity_stretch(0.03)
                .with_color(water.with_alpha(0.5))
                .with_secondary_color(water.with_alpha(0.25))
                .with_lighting(1.)
        };
        if self.up.is_none() {
            let mut puffs = vec![];
            for puff in self.puffs(t, flash) {
                puffs.push(world.fx_volumes_mut().spawn(puff)?);
            }
            let [a, b] = self.lamps(t, flash);
            let lamps = [world.add_lamp(a)?, world.add_lamp(b)?];
            let drizzle = world.particles_mut().start(drizzle(self.cloud(t)))?;
            self.up = Some(Up { puffs, lamps, drizzle });
        }
        let Some(up) = &self.up else { return Ok(()) };
        for (id, puff) in up.puffs.iter().zip(self.puffs(t, flash)) {
            world.fx_volumes_mut().set(*id, puff)?;
        }
        for (id, lamp) in up.lamps.iter().zip(self.lamps(t, flash)) {
            world.set_lamp(*id, lamp)?;
        }
        world.particles_mut().set_emitter_position(up.drizzle, self.cloud(t) - Y * 1.1)?;
        if since > LATE_S && self.heard != n {
            if since < LATE_S + 0.6 && dice(n, 32) <= 0.67 {
                see.heard.push(("palace_sulk_thunder", self.cloud(t)));
            }
            self.heard = n;
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(vec![])
    }

    fn leave(&mut self, world: &mut World) {
        let Some(up) = self.up.take() else { return };
        for id in up.puffs {
            world.fx_volumes_mut().remove(id);
        }
        for id in up.lamps {
            world.remove_lamp(id);
        }
        world.particles_mut().stop_all(&[up.drizzle]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_storm_flashes_seldom_and_never_fast() {
        let sulk = Sulk { middle: Vec3::ZERO, door: Z, up: None, heard: 0 };
        let step = 1. / 60.;
        let (mut bright, mut rises) = (0, vec![]);
        let mut last = 0.;
        for i in 0..60 * 300 {
            let (_, _, f) = sulk.flash(i as f64 * step);
            bright += usize::from(f > 0.1);
            if f > 0.4 && last <= 0.4 {
                rises.push(i as f64 * step);
            }
            last = f;
        }
        assert!((60..60 * 45).contains(&bright), "{bright} bright frames in 5 minutes");
        // Under three a second is what does nobody harm.
        assert!(rises.windows(3).all(|w| w[2] - w[0] > 1.));
    }
}
