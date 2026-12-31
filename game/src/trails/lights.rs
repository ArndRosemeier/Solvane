//! The lights that lead somebody over the land by night (`light` of a trail; docs/overland/trails.md).
//! One hangs at the start of its way. It goes ahead of whoever comes near, and by what it does when they
//! stand still one tells where it leads: a patient one waits, an eager one comes back for them.
//!
//! Where it is follows from where the players are, so each seat works it out for itself.
use engine::particles::EmitterId;
use engine::prelude::*;
use solvane_areas::life::trails::Light;
use solvane_base::ease::smoothstep;
use solvane_base::flat;

/// Somebody within this of it, along its way, has it for a guide (m), and no farther beside the way.
const NEAR_M: f32 = 45.;
const BESIDE_M: f32 = 30.;
/// It keeps so far ahead, and an eager one comes back so near to whoever stands still (m).
const AHEAD_M: f32 = 14.;
const COAXES_M: f32 = 4.5;
/// Who has not moved for so long stands still (s).
const STILL_S: f32 = 2.5;
/// Slower than this is standing (m/s).
const STANDS_MPS: f32 = 0.6;
/// How fast it goes at most, and home when nobody follows (m/s).
const FAST_MPS: f32 = 8.;
const HOME_MPS: f32 = 1.5;
/// An eager one goes out when somebody is this near to its end (m).
const GOES_OUT_M: f32 = 20.;
/// How high it hangs, and how far it sways (m).
const HIGH_M: f32 = 1.4;
const SWAY_M: f32 = 0.5;
/// Seen from here (m); fog hides it sooner.
const SEEN_M: f32 = 260.;
const COLOR: (u8, u8, u8) = (120, 236, 168);

/// Where it is along its way, and how bright.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Hangs {
    along_m: f32,
    bright: f32,
}

/// One light.
#[derive(Debug, Default)]
pub(super) struct Lead {
    hangs: Hangs,
    /// Where whoever it leads stood a moment ago, and how long they have stood there.
    led: Option<(Vec2, f32)>,
    clock_s: f32,
    lit: Option<(LampId, [EmitterId; 2])>,
}

impl Lead {
    /// Once a frame, with everybody's feet.
    pub fn follow(&mut self, way: &[Vec2], kind: Light, feet: &[Vec2], dt: f32) {
        self.clock_s += dt;
        let long = length(way);
        // Who is farthest along, of those it can lead.
        let led = feet.iter().filter_map(|&p| {
            let (beside, along) = nearest(way, p);
            (beside < BESIDE_M && (along - self.hangs.along_m).abs() < NEAR_M).then_some((along, p))
        });
        let led = led.max_by(|a, b| a.0.total_cmp(&b.0));
        self.led = led.map(|(_, p)| match self.led {
            Some((was, still)) if flat::dist(was, p) < STANDS_MPS * dt => (p, still + dt),
            _ => (p, 0.),
        });
        let still = self.led.is_some_and(|(_, s)| s > STILL_S);
        let (goal, fast) = match (led, kind) {
            (Some((along, _)), Light::Eager) if still => (along + COAXES_M, FAST_MPS * 0.4),
            // It never turns back for whoever only walks slowly.
            (Some((along, _)), _) => ((along + AHEAD_M).max(self.hangs.along_m), FAST_MPS),
            (None, _) => (0., HOME_MPS),
        };
        let step = (goal.min(long) - self.hangs.along_m) * (1. - (-1.6 * dt).exp());
        self.hangs.along_m += step.clamp(-fast * dt, fast * dt);
        let last = way.last().copied().unwrap_or_default();
        let nearest_end = feet.iter().map(|&p| flat::dist(p, last)).fold(f32::INFINITY, f32::min);
        let shines = !(kind == Light::Eager && nearest_end < GOES_OUT_M);
        let to = if shines { 1. } else { 0. };
        self.hangs.bright += (to - self.hangs.bright).clamp(-dt / 0.5, dt / 2.);
    }

    /// Where it hangs now, over the ground at that point.
    fn at(&self, way: &[Vec2], ground: &dyn Fn(f32, f32) -> f32) -> Vec3 {
        let (p, t) = (point(way, self.hangs.along_m), self.clock_s);
        let p = p + Vec2::new((t * 0.7).sin(), (t * 0.53 + 1.).cos()) * SWAY_M;
        // At its end it sinks down to what lies there.
        let down = smoothstep(length(way) - 6., length(way), self.hangs.along_m);
        Vec3::new(p.x, ground(p.x, p.y) + HIGH_M - 0.7 * down + 0.18 * (t * 1.3).sin(), p.y)
    }

    /// Draw it where it is.
    pub fn show(&mut self, world: &mut World, way: &[Vec2], ground: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
        let at = self.at(way, ground);
        if self.hangs.bright < 0.05 || world.camera().eye().distance(at) > SEEN_M {
            self.put_out(world)?;
            return Ok(());
        }
        let Some((lamp, glows)) = self.lit else {
            let (r, g, b) = COLOR;
            let lamp = world.add_lamp(Lamp::point(at, rgb(r, g, b), 2.6, 11.).flicker(0.12))?;
            let glows = [core(at), halo(at)].map(|e| world.particles_mut().start(e));
            let [a, b] = glows;
            self.lit = Some((lamp, [a?, b?]));
            return Ok(());
        };
        world.set_lamp_position(lamp, at)?;
        for id in glows {
            world.particles_mut().set_emitter_position(id, at)?;
        }
        Ok(())
    }

    pub fn put_out(&mut self, world: &mut World) -> EngineResult<()> {
        let Some((lamp, glows)) = self.lit.take() else { return Ok(()) };
        world.remove_lamp(lamp);
        glows.into_iter().try_for_each(|id| world.particles_mut().stop(id))
    }
}

/// The small bright heart. As it goes, it leaves a few breaths of light behind.
fn core(at: Vec3) -> ParticleEmitter {
    glow(at).with_spread(Vec3::splat(0.03)).with_rate(14.).with_lifetime(0.9).with_size(0.3).with_emissive_intensity(1.6)
}

/// The shine in the damp air round it, which carries it over the bog.
fn halo(at: Vec3) -> ParticleEmitter {
    glow(at).with_spread(Vec3::splat(0.08)).with_rate(5.).with_lifetime(1.2).with_size(2.2).with_emissive_intensity(0.07)
}

fn glow(at: Vec3) -> ParticleEmitter {
    let (r, g, b) = COLOR;
    ParticleEmitter::new(at)
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Additive)
        .with_velocity(Vec3::Y * 0.12)
        .with_velocity_jitter(Vec3::splat(0.05))
        .with_acceleration(Vec3::ZERO)
        .with_turbulence(0.0)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_color(rgb(r, g, b))
        .with_secondary_color(rgb(r, g, b))
}

fn length(way: &[Vec2]) -> f32 {
    way.windows(2).map(|w| flat::dist(w[0], w[1])).sum()
}

/// The place so many metres along the way.
fn point(way: &[Vec2], mut along: f32) -> Vec2 {
    for w in way.windows(2) {
        let long = flat::dist(w[0], w[1]);
        if along < long {
            return w[0].lerp(w[1], along / long);
        }
        along -= long;
    }
    way.last().copied().unwrap_or_default()
}

/// How far beside the way `p` is, and how far along it.
fn nearest(way: &[Vec2], p: Vec2) -> (f32, f32) {
    let (mut best, mut before) = ((f32::INFINITY, 0.), 0.);
    for w in way.windows(2) {
        let (long, (off, t)) = (flat::dist(w[0], w[1]), flat::to_line(p, w[0], w[1]));
        if off < best.0 {
            best = (off, before + t * long);
        }
        before += long;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way() -> Vec<Vec2> {
        (0..41).map(|i| Vec2::new(i as f32 * 5., 0.)).collect()
    }

    /// Somebody walks so far along the way beside a light, then stands for a while.
    fn walked(kind: Light, to_m: f32, stands_s: f32) -> Lead {
        let (way, mut l, dt) = (way(), Lead::default(), 0.05);
        let mut x = 0.;
        while x < to_m {
            x += 5. * dt;
            l.follow(&way, kind, &[Vec2::new(x, 3.)], dt);
        }
        (0..(stands_s / dt) as usize).for_each(|_| l.follow(&way, kind, &[Vec2::new(x, 3.)], dt));
        l
    }

    #[test]
    fn a_light_goes_ahead_and_only_the_eager_one_comes_back() {
        for kind in [Light::Patient, Light::Eager] {
            let ahead = walked(kind, 80., 0.).hangs.along_m - 80.;
            assert!((6.0..15.).contains(&ahead), "{kind:?}: {ahead}");
        }
        let ahead = |kind| walked(kind, 80., 12.).hangs.along_m - 80.;
        assert!(ahead(Light::Patient) > 12. && ahead(Light::Eager) < 6., "{} {}", ahead(Light::Patient), ahead(Light::Eager));
    }

    #[test]
    fn it_goes_home_alone_and_the_eager_one_goes_out_at_its_end() {
        let way = way();
        let mut l = walked(Light::Patient, 80., 0.);
        (0..3000).for_each(|_| l.follow(&way, Light::Patient, &[], 0.05));
        assert!(l.hangs.along_m < 1.);
        let (waits, hungry) = (walked(Light::Patient, 190., 5.), walked(Light::Eager, 190., 5.));
        assert!(waits.hangs.along_m > 195. && waits.hangs.bright > 0.9);
        assert_eq!(hungry.hangs.bright, 0.);
    }

    /// An emitter that Engine refuses stops the game where such a light comes near.
    #[test]
    fn it_can_shine() {
        for e in [core(Vec3::ZERO), halo(Vec3::ZERO)] {
            e.validate().unwrap();
        }
    }
}
