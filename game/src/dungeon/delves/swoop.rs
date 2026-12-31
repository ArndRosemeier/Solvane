//! The spot a winged beast sweeps over (vent `swoop`, docs/dungeons/swoops.md): its shadow glides
//! up the line of its flight while rime creeps over the ground, then its breath comes down and
//! lies there as long as it harms. The beast itself is a mob's body (`bodies/sweeps.rs`); both
//! follow the host's one hazard clock.
use crate::bodies::sweeps::along;
use engine::decals::{Decal, DecalId, DecalKind};
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::particles::{ParticleBlend, ParticleMask, ParticleSilhouette};
use engine::prelude::*;
use engine::rng::smoothstep;
use solvane_areas::dungeon::{Flies, HazardPhase, HazardZone, SWOOP_LASTS_S, SWOOP_WARNS_S};
use solvane_base::flat;

const Y: Vec3 = Vec3::Y;
/// It is drawn only while someone is this near.
const NEAR_M: f32 = 110.;
/// The shadow from wing tip to wing tip (m), and its texels.
const SPAN_M: f32 = 11.;
const TEXELS: usize = 192;

/// One spot, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Swept {
    id: String,
    center: Vec3,
    radius_m: f32,
    flies: Flies,
}

/// How far a point lies inside the shape of a beast on the wing, seen from below: head up,
/// `x` from -1 to 1 across the wings, `y` the same along the body. Below 0 is outside.
fn winged(x: f32, y: f32) -> f32 {
    let x = x.abs();
    // The body with neck and tail: thick at the chest.
    let thick = 0.1 * smoothstep(-0.95, 0.05, y) * (1. - smoothstep(0.3, 0.62, y)) + 0.035 * smoothstep(-0.95, -0.8, y);
    let body = if (-0.95..0.86).contains(&y) { thick.max(0.035) - x } else { -0.2 };
    let head = 0.075 - (x * x + (y - 0.82).powi(2) * 0.5).sqrt();
    // A wing: a front edge that bends back from the wrist, and a hem scalloped between the fingers.
    let front = 0.34 + 0.24 * smoothstep(0., 0.45, x) - 0.5 * smoothstep(0.45, 1., x);
    let hem = -0.24 + 0.3 * x + 0.09 * (x * 3.5 * std::f32::consts::TAU * 0.5).sin().abs();
    let wing = (front - y).min(y - hem).min((0.98 - x) * 0.8);
    body.max(head).max(wing)
}

/// The shadow, soft at its edge: black, with how dark it is as alpha.
fn shadow() -> Vec<u8> {
    let half = TEXELS as f32 * 0.5;
    let mut out = vec![0; TEXELS * TEXELS * 4];
    for (i, texel) in out.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % TEXELS) as f32 + 0.5 - half, half - (i / TEXELS) as f32 - 0.5);
        let dark = smoothstep(-0.02, 0.07, winged(x / half, y / half));
        texel.copy_from_slice(&[4, 7, 12, (dark * 255.) as u8]);
    }
    out
}

/// The one picture of a shadow that all spots of a world share.
#[derive(Default)]
pub struct Shadow(Option<DecalKind>);

impl Shadow {
    fn kind(&mut self, world: &mut World) -> EngineResult<DecalKind> {
        if self.0.is_none() {
            self.0 = Some(world.add_decal_image(&shadow(), TEXELS, TEXELS, 0.9)?);
        }
        Ok(self.0.expect("made above"))
    }
}

impl Swept {
    pub fn prepare(h: &HazardZone, floor: &dyn Fn(f32, f32) -> Option<f32>) -> EngineResult<Self> {
        let c = Vec3::from_array(h.center);
        let flies = h.flies.clone().ok_or_else(|| EngineError::InvalidValue(format!("nobody sweeps over {}", h.id)))?;
        Ok(Self { id: h.id.clone(), center: c.with_y(floor(c.x, c.z).unwrap_or(c.y)), radius_m: h.radius_m, flies })
    }

    pub fn place(self, world: &mut World, shadow: &mut Shadow) -> EngineResult<LiveSwoop> {
        let shadow = shadow.kind(world)?;
        Ok(LiveSwoop { spot: self, shadow, marks: vec![], breath: vec![], flakes: vec![], stage: 0, rime: 0., told_s: 0. })
    }
}

/// How much rime lies there (0..1): it creeps in under the shadow and is thickest while it harms.
fn rime(phase: HazardPhase) -> f32 {
    match phase {
        HazardPhase::Dormant => 0.,
        HazardPhase::Warning(p) => 0.85 * smoothstep(0.12, 0.9, p),
        HazardPhase::Active(_) => 1.,
    }
}

/// How thick the breath lies there.
fn breath(phase: HazardPhase) -> f32 {
    match phase {
        HazardPhase::Active(p) => smoothstep(0., 0.16, p) * (1. - smoothstep(0.78, 1., p)),
        _ => 0.,
    }
}

/// A spot in the world.
pub struct LiveSwoop {
    spot: Swept,
    shadow: DecalKind,
    marks: Vec<DecalId>,
    breath: Vec<FxVolumeId>,
    flakes: Vec<EmitterId>,
    /// 0 quiet, 1 the shadow comes, 2 the breath lies.
    stage: u8,
    rime: f32,
    told_s: f32,
}

impl LiveSwoop {
    pub fn id(&self) -> &str {
        &self.spot.id
    }

    /// Once a frame. The sound that begins now, if one does.
    pub fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let c = self.spot.center;
        let near = world.camera().eye().distance(c) < NEAR_M;
        let stage = match phase {
            _ if !near => 0,
            HazardPhase::Dormant => 0,
            HazardPhase::Warning(_) => 1,
            HazardPhase::Active(_) => 2,
        };
        // The rime melts slowly once the breath is gone.
        let dt = (time - self.told_s).clamp(0., 0.1);
        self.told_s = time;
        self.rime = if near { rime(phase).max(self.rime - dt / 3.) } else { 0. };
        self.lay(world, phase, near)?;
        self.breathe(world, if near { breath(phase) } else { 0. }, time)?;
        if stage == self.stage {
            return Ok(None);
        }
        let begun = stage > self.stage;
        self.stage = stage;
        world.particles_mut().stop_all(&std::mem::take(&mut self.flakes));
        if stage == 2 {
            for e in self.snow() {
                self.flakes.push(world.particles_mut().start(e)?);
            }
        }
        let name = if stage == 2 { "swoop_breath" } else { "swoop_cry" };
        Ok(begun.then_some((name, c + Y * if stage == 2 { 2. } else { 14. })))
    }

    /// The rime on the ground, and the shadow on its way.
    fn lay(&mut self, world: &mut World, phase: HazardPhase, near: bool) -> EngineResult<()> {
        for id in self.marks.drain(..) {
            world.remove_decal(id);
        }
        let (c, r) = (self.spot.center, self.spot.radius_m);
        if self.rime > 0.01 {
            for (turn, part, dim) in [(0.4, 2.1, 1.), (2.3, 1.7, 1.), (4.1, 1.35, 0.9)] {
                let ice = Decal::new(DecalKind::Frost, c, Y, r * part).depth(1.6).angle(turn);
                self.marks.push(world.spawn_decal(ice.opacity(self.rime * dim).tint(rgb(138, 196, 250)))?);
            }
        }
        let since_s = match phase {
            HazardPhase::Warning(p) => p * SWOOP_WARNS_S,
            HazardPhase::Active(p) => SWOOP_WARNS_S + p * SWOOP_LASTS_S,
            HazardPhase::Dormant => return Ok(()),
        };
        let k = along(since_s);
        if !near || !(-2.6..1.6).contains(&k) {
            return Ok(());
        }
        let lane = Vec3::new(self.spot.flies.lane[0], 0., self.spot.flies.lane[1]);
        // High up it is large and pale; it closes in as the beast comes down.
        let low = 1. - (k.abs() / 2.4).min(1.);
        let mark = Decal::new(self.shadow, c + lane * k, Y, SPAN_M * (1.5 - 0.5 * low)).depth(3.);
        let mark = mark.angle(flat::yaw_of(lane).to_radians()).opacity(0.45 + 0.45 * low);
        self.marks.push(world.spawn_decal(mark)?);
        Ok(())
    }

    /// The bank that lies where it harms, and the stream out of the air that feeds it.
    fn breathe(&mut self, world: &mut World, lies: f32, time: f32) -> EngineResult<()> {
        if lies <= 0.01 {
            for id in self.breath.drain(..) {
                world.fx_volumes_mut().remove(id);
            }
            return Ok(());
        }
        let (c, r) = (self.spot.center, self.spot.radius_m);
        let lane = Vec3::new(self.spot.flies.lane[0], 0., self.spot.flies.lane[1]).normalize_or(Vec3::Z);
        let sway = Vec3::new((time * 0.9).sin(), 0., (time * 1.2).cos()) * 0.06;
        let bank = |at: Vec3, size: f32, seed| {
            FxVolume::smoke(at, size, rgb(196, 224, 248))
                .flow(lane * 2.2 + Y * 0.1)
                .density(0.3 * lies)
                .erosion(0.5)
                .opacity((0.66 * lies).min(0.66))
                .seed(seed)
        };
        let volumes = [bank(c + sway + Y * 0.5, r * (0.45 + 0.55 * lies), 11), bank(c + lane * r * 0.4 - sway + Y * 0.9, r * 0.55 * lies.max(0.1), 12)];
        for (i, v) in volumes.into_iter().enumerate() {
            match self.breath.get(i) {
                Some(id) => world.fx_volumes_mut().set(*id, v)?,
                None => self.breath.push(world.fx_volumes_mut().spawn(v)?),
            }
        }
        Ok(())
    }

    /// Ice that drives down along the line of flight and whirls over the ground.
    fn snow(&self) -> [ParticleEmitter; 2] {
        let (c, r) = (self.spot.center, self.spot.radius_m);
        let lane = Vec3::new(self.spot.flies.lane[0], 0., self.spot.flies.lane[1]).normalize_or(Vec3::Z);
        let ice = |from: Vec3, mask, size: f32, rate: f32, color: Color| {
            ParticleEmitter::new(from)
                .with_silhouette(ParticleSilhouette::Animated(mask))
                .with_blend(ParticleBlend::Alpha)
                .with_turbulence(2.2)
                .with_lifetime(0.9)
                .with_rate(rate)
                .with_size(size)
                .with_size_variation(0.5)
                .with_lighting(0.7)
                .with_color(color)
                .with_secondary_color(color)
        };
        [
            ice(c - lane * r * 0.7 + Y * 4., ParticleMask::Wisp, 0.9, 60., rgba(216, 236, 255, 90)).with_spread(Vec3::new(r * 0.5, 0.8, r * 0.5)).with_velocity(lane * 9. - Y * 4.5),
            ice(c + Y * 0.8, ParticleMask::Wisp, 0.12, 140., rgba(244, 250, 255, 235)).with_spread(Vec3::new(r * 0.7, 0.7, r * 0.7)).with_velocity(lane * 5. + Y * 0.6),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shadow_has_wings_a_head_and_nothing_at_its_corners() {
        assert!(winged(0., 0.) > 0.05 && winged(0.7, 0.2) > 0. && winged(-0.7, 0.2) > 0. && winged(0., 0.8) > 0.);
        assert!([(0.95, 0.9), (0.9, -0.9), (0.4, 0.9), (0.4, -0.7)].iter().all(|&(x, y)| winged(x, y) < -0.02));
        let k = |phase| (rime(phase), breath(phase));
        assert_eq!(k(HazardPhase::Dormant), (0., 0.));
        assert!(k(HazardPhase::Warning(0.8)).0 > 0.6 && k(HazardPhase::Warning(1.)).1 == 0., "rime first, no breath yet");
        assert!(k(HazardPhase::Active(0.5)).1 > 0.9);
    }
}
