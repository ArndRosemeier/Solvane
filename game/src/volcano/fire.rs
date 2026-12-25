//! The fire a volcano throws: a fountain in its lake, and glowing bombs
//! that fly in arcs and lie glowing on the cone. All of it follows from the
//! world's clock, so a whole party sees the same bomb fall in the same place.
use super::plume;
use engine::fx_lines::{FxLine, FxLineId};
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::particles::{ParticleBlend, ParticleShape};
use engine::prelude::*;
use solvane_areas::continent::volcano::{Erupts, Volcano};
use solvane_base::ease::smoothstep;
use solvane_rules::rng::Rng;

/// A throw of bombs is one of these long slots of the clock.
const SLOT_S: f64 = 1.6;
/// A bomb's fire is out this long after its throw.
const BURNS_S: f32 = 19.0;
/// One slot in so many throws a few bombs while the volcano is quiet.
const QUIET: u64 = 13;
const MOST: usize = 14;
const FALL: f32 = 9.81;

/// How hard it erupts at a moment, 0 to 1.
pub fn fury(e: &Erupts, clock_s: f64) -> f32 {
    let since = clock_s.rem_euclid(e.every_s);
    if since >= e.lasts_s {
        return 0.0;
    }
    let (t, all) = (since as f32, e.lasts_s as f32);
    smoothstep(0.0, 2.5, t) * (1.0 - smoothstep(all * 0.7, all, t))
}

/// How hard the throw of slot `k` is, 0 for none.
pub fn throw(e: &Erupts, k: i64) -> f32 {
    let strong = fury(e, (k as f64 + 0.5) * SLOT_S);
    if strong > 0.05 {
        return 0.45 + 0.55 * strong;
    }
    if Rng::new(k as u64 ^ 0xB0B5).next_u64() % QUIET == 0 {
        0.4
    } else {
        0.0
    }
}

pub fn slot(clock_s: f64) -> i64 {
    (clock_s / SLOT_S).floor() as i64
}

#[derive(Clone, Copy)]
struct Bomb {
    from: Vec3,
    v: Vec3,
    /// Seconds into its slot that it is thrown, seconds it flies, metres it is wide.
    late: f32,
    flies: f32,
    wide: f32,
}

impl Bomb {
    fn at(&self, t: f32) -> Vec3 {
        let t = t.clamp(0.0, self.flies);
        self.from + self.v * t - Vec3::Y * (0.5 * FALL * t * t)
    }
}

/// The bombs of slot `k`. They come down on the cone, or back in the lake.
fn bombs(v: &Volcano, k: i64) -> Vec<Bomb> {
    let hard = throw(&v.spec.erupts, k);
    let mut rng = Rng::new((k as u64).wrapping_mul(0x9E37_79B9) ^ 0xF1AE);
    let from = vent(v);
    (0..(MOST as f32 * hard).round() as usize)
        .map(|_| {
            let up = rng.range([30.0, 64.0]) * hard.sqrt();
            let [x, z] = solvane_base::flat::toward(rng.range([0.0, 360.0]));
            let out = rng.range([3.0, 21.0]) * hard.sqrt();
            let mut b = Bomb {
                from,
                v: Vec3::new(x * out, up, z * out),
                late: rng.range([0.0, SLOT_S as f32 * if hard > 0.5 { 1.0 } else { 0.25 }]),
                flies: 30.0,
                wide: 0.35 + 1.5 * rng.f32().powi(2),
            };
            // Down to where it meets the cone.
            let mut t = up / FALL;
            while t < 20.0 {
                let p = b.at(t);
                if p.y
                    < v.lava(p.x, p.z)
                        .unwrap_or_else(|| v.raise(v.spec.foot_y_m, p.x, p.z))
                {
                    break;
                }
                t += 0.12;
            }
            b.flies = t;
            b
        })
        .collect()
}

/// Where the fountain plays: on the windward side of the lake, clear of the smoke.
fn vent(v: &Volcano) -> Vec3 {
    let [x, z] = v.spec.at;
    let [x, y, z] = solvane_base::flat::ahead(
        [x, v.spec.lake.y_m, z],
        plume::WIND_DEG + 180.0,
        v.spec.lake.radius_m * 0.42,
    );
    Vec3::new(x, y, z)
}

pub struct Fire {
    thrown: Vec<(i64, Vec<Bomb>)>,
    lines: Vec<FxLineId>,
    fountain: Option<FxVolumeId>,
    jet: Option<(EmitterId, bool)>,
    glow: Option<FxVolumeId>,
    lamp: Option<LampId>,
    /// The fire's light in the smoke while it erupts.
    under: Vec<FxVolumeId>,
}

impl Fire {
    pub fn new() -> Self {
        Self {
            thrown: vec![],
            lines: vec![],
            fountain: None,
            jet: None,
            glow: None,
            lamp: None,
            under: vec![],
        }
    }

    pub fn update(&mut self, world: &mut World, v: &Volcano, clock_s: f64) -> EngineResult<()> {
        let now = slot(clock_s);
        let first = slot(clock_s - f64::from(BURNS_S));
        self.thrown.retain(|(k, _)| (first..=now).contains(k));
        for k in first..=now {
            if self.thrown.iter().all(|(t, _)| *t != k) {
                self.thrown.push((k, bombs(v, k)));
            }
        }
        self.bombs(world, clock_s)?;
        self.fountain(world, v, clock_s)
    }

    fn bombs(&mut self, world: &mut World, clock_s: f64) -> EngineResult<()> {
        let mut used = 0;
        for (k, bombs) in &self.thrown {
            let since = (clock_s - *k as f64 * SLOT_S) as f32;
            for b in bombs {
                let t = since - b.late;
                if !(0.0..BURNS_S).contains(&t) {
                    continue;
                }
                let lies = t > b.flies;
                let cool = 1.0 - smoothstep(b.flies * 0.6, BURNS_S, t);
                let head = b.at(t);
                // In the air it draws a streak; on the ground it is a clot.
                let tail = if lies {
                    head + Vec3::new(b.wide * 0.6, 0.15, 0.0)
                } else {
                    b.at(t - 0.24) + Vec3::Y * 0.01
                };
                let line = FxLine::open(
                    vec![head, tail],
                    rgb(255, 122, 34).lerp(rgb(255, 44, 8), 1.0 - cool * cool),
                )
                .width(b.wide * if lies { 0.8 } else { 1.0 })
                .glow(0.5 + 2.6 * cool * cool)
                .opacity(cool.sqrt());
                match self.lines.get(used) {
                    Some(&id) => {
                        if let Some(old) = world.fx_lines_mut().get_mut(id) {
                            *old = line;
                        }
                    }
                    None => self.lines.push(world.fx_lines_mut().spawn(line)?),
                }
                used += 1;
            }
        }
        for id in self.lines.drain(used..) {
            world.fx_lines_mut().remove(id);
        }
        Ok(())
    }

    /// The fountain, the glow over the lake and the light it throws up
    /// into the smoke.
    fn fountain(&mut self, world: &mut World, v: &Volcano, clock_s: f64) -> EngineResult<()> {
        let hard = fury(&v.spec.erupts, clock_s);
        let t = clock_s.rem_euclid(3600.0) as f32;
        let leap = 1.0 + 0.16 * (t * 2.3).sin() + 0.12 * (t * 5.1).sin();
        let high = (9.0 + 86.0 * hard) * leap;
        let foot = vent(v);
        // Hot gas round the root of the jet.
        let fire = FxVolume::fire(foot + Vec3::Y * high * 0.5, 3.4 + 13.0 * hard)
            .capsule(Vec3::NEG_Y, high * 0.95)
            .taper(0.45)
            .heat(9.0)
            .flow(Vec3::Y * (9.0 + 22.0 * hard))
            .erosion(0.6)
            .seed(7);
        self.jet(world, foot, hard)?;
        let [x, z] = v.spec.at;
        let over = Vec3::new(x, v.spec.lake.y_m + 16.0, z);
        let glow = FxVolume::glow(over, v.spec.rim_m * 1.05, rgb(255, 74, 18))
            .density(0.5)
            .heat(0.07 + 0.25 * hard)
            .flow(Vec3::Y * 5.0)
            .erosion(0.4);
        for (id, volume) in [(&mut self.fountain, fire), (&mut self.glow, glow)] {
            match id {
                Some(id) => world.fx_volumes_mut().set(*id, volume)?,
                None => *id = Some(world.fx_volumes_mut().spawn(volume)?),
            }
        }
        let lamp = Lamp::point(
            over + Vec3::Y * 105.0 * hard,
            rgb(255, 112, 40),
            1700.0 * (1.0 + 7.0 * hard) * leap,
            420.0,
        );
        match self.lamp {
            Some(id) => world.set_lamp(id, lamp)?,
            None => self.lamp = Some(world.add_lamp(lamp)?),
        }
        self.redden(world, v, hard * leap)
    }

    /// Light the smoke from below, `hard` as it erupts, less farther up.
    fn redden(&mut self, world: &mut World, v: &Volcano, hard: f32) -> EngineResult<()> {
        if hard <= 0.0 {
            for id in self.under.drain(..) {
                world.fx_volumes_mut().remove(id);
            }
            return Ok(());
        }
        const LIT: [f32; 5] = [0.0, 0.1, 0.22, 0.36, 0.52];
        for k in 0..LIT.len() - 1 {
            let ((low, _), (high, r)) = (plume::at(v, LIT[k]), plume::at(v, LIT[k + 1]));
            let way = high - low;
            let far = LIT[k] / LIT[LIT.len() - 1];
            let light = FxVolume::glow(
                (low + high) * 0.5 - Vec3::Y * r * 0.3,
                r * 0.85,
                rgb(255, 70, 20),
            )
            .capsule(way, way.length())
            .density(0.5)
            .heat(0.3 * hard * (1.0 - far).powf(1.5))
            .flow(way.normalize_or(Vec3::Y) * 11.0)
            .turbulence(0.7)
            .erosion(0.5)
            .seed(80 + k as u32);
            match self.under.get(k) {
                Some(&id) => world.fx_volumes_mut().set(id, light)?,
                None => self.under.push(world.fx_volumes_mut().spawn(light)?),
            }
        }
        Ok(())
    }

    /// Gobs of melt that leap up and fall back in the lake, low while it is
    /// quiet and high while it erupts.
    fn jet(&mut self, world: &mut World, foot: Vec3, hard: f32) -> EngineResult<()> {
        let strong = hard > 0.12;
        if let Some((id, was)) = self.jet {
            if was == strong {
                return Ok(());
            }
            world.particles_mut().stop(id)?;
        }
        let (high, size, rate) = if strong {
            (92.0, 1.5, 420.0)
        } else {
            (10.0, 0.5, 110.0)
        };
        // Slow at the top, back down after twice the way up.
        let up = (2.0 * FALL * high).sqrt();
        let jet = ParticleEmitter::new(foot + Vec3::Y * 0.4)
            .with_shape(ParticleShape::Sphere)
            .with_blend(ParticleBlend::Additive)
            .with_velocity(Vec3::Y * up * 0.9)
            .with_velocity_jitter(Vec3::new(0.15, 0.2, 0.15) * up)
            .with_acceleration(Vec3::NEG_Y * FALL)
            .with_turbulence(0.0)
            .with_velocity_stretch(0.03)
            .with_spread(Vec3::splat(size * 1.6))
            .with_color(rgb(255, 176, 74))
            .with_secondary_color(rgb(255, 70, 16))
            .with_size(size)
            .with_size_variation(0.7)
            .with_emissive_intensity(5.0)
            .with_lifetime(1.9 * up / FALL)
            .with_rate(rate);
        self.jet = Some((world.particles_mut().start(jet)?, strong));
        Ok(())
    }

    pub fn end(self, world: &mut World) -> EngineResult<()> {
        if let Some((id, _)) = self.jet {
            world.particles_mut().stop(id)?;
        }
        for id in self.lines {
            world.fx_lines_mut().remove(id);
        }
        for id in self.fountain.into_iter().chain(self.glow).chain(self.under) {
            world.fx_volumes_mut().remove(id);
        }
        if let Some(id) = self.lamp {
            world.remove_lamp(id);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const E: Erupts = Erupts {
        every_s: 540.0,
        lasts_s: 40.0,
    };

    #[test]
    fn it_erupts_by_the_clock_and_grumbles_between() {
        assert!(fury(&E, 540.0 * 7.0 + 15.0) > 0.99);
        assert_eq!(fury(&E, 540.0 * 7.0 + 41.0), 0.0);
        let quiet = (100..330).filter(|k| throw(&E, *k) > 0.0).count();
        assert!((6..40).contains(&quiet), "{quiet} throws while quiet");
    }
}
