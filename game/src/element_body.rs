//! Bodies made of their element: the fire, air and water summons.
//!
//! None of them has legs or plays a clip. Each rises out of its element on
//! the ground (a burning column, a thin funnel of wind, a churning pool) and
//! glides where the game moves it. Its spine, head and arms are a small
//! figure of springs ([`Figure`]) chasing a pose that wanders by noise at
//! unrelated rates, so the motion never repeats: it leans into its travel,
//! overshoots when it stops and trails its arms. Each element layers its
//! own stroke over this motion on the combat clock. The figure's joints carry the element:
//! - fire: Engine effect volumes of flame round a white-hot core, smoke and
//!   haze above, a flickering light and rising embers;
//! - air: cloud and dust volumes spun by a turning flow, a faint lightning
//!   core, leaves caught in a vortex round it;
//! - water: one Engine liquid shape of blobs on the joints, foam and spray
//!   at its base, drops falling from its arms.
//!
//! Looks (colours, sizes) are data: `data/looks/summons.json`.

use solvane_base::flat;
use engine::prelude::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::f32::consts::PI;

/// Bodies are drawn while this close to the camera (metres).
pub const NEAR_M: f32 = 140.0;
/// Seconds to rise when it comes; seconds to fall apart when it dies.
pub const RISE_S: f32 = 0.9;
pub const FALL_S: f32 = 1.8;

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Element {
    Fire,
    Air,
    Water,
}

impl BodyLook {
    fn pose_height(&self, scale: f32) -> f32 {
        self.height_m * self.pose_fraction * scale
    }

    /// "fire", "air" or "water".
    pub fn element_name(&self) -> &'static str {
        match self.element {
            Element::Fire => "fire",
            Element::Air => "air",
            Element::Water => "water",
        }
    }
}

/// How one element body looks (`summons.json` `bodies`). Colours are sRGB.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BodyLook {
    pub element: Element,
    /// Reference height of the authored shape before scaling (metres).
    pub height_m: f32,
    /// Leave space above the moving joints for the visible crest.
    pub pose_fraction: f32,
    /// Main eddy width at the base size. Keep this independent of pose.
    #[serde(default)]
    pub flow_scale_m: f32,
    // Fire.
    #[serde(default)]
    pub flame: [u8; 3],
    #[serde(default)]
    pub heat: f32,
    #[serde(default)]
    pub smoke: [u8; 3],
    #[serde(default)]
    pub light: [u8; 3],
    #[serde(default)]
    pub light_intensity: f32,
    #[serde(default)]
    pub light_range_m: f32,
    #[serde(default)]
    pub embers: [u8; 3],
    // Air.
    #[serde(default)]
    pub cloud: [u8; 3],
    #[serde(default)]
    pub shade: [u8; 3],
    #[serde(default)]
    pub dust: [u8; 3],
    #[serde(default)]
    pub debris: [u8; 3],
    // Water.
    #[serde(default)]
    pub water: [u8; 3],
    #[serde(default)]
    pub absorption: [f32; 3],
    #[serde(default)]
    pub foam: f32,
    #[serde(default)]
    pub spray: [u8; 3],
    #[serde(default)]
    pub drops: [u8; 3],
    // All: the core's light and the eyes.
    #[serde(default)]
    pub core: [u8; 3],
    #[serde(default)]
    pub core_heat: f32,
    pub eyes: [u8; 3],
    pub eyes_heat: f32,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Summons {
    #[allow(dead_code)]
    note: String,
    /// Scale of non-elemental pets relative to their original model.
    pub size: SummonSize,
    /// Standing height, independent of the source model or effect rig.
    pub elemental_height_m: SummonSize,
    pub earth: EarthLook,
    /// The bodies made of their element, by `figure` name.
    pub bodies: BTreeMap<String, BodyLook>,
}

/// A measurement at caster level 1 and at level 50, with a straight line
/// between, and on past 50.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SummonSize {
    pub level_1: f32,
    pub level_50: f32,
}

impl SummonSize {
    pub fn at(&self, level: u32) -> f32 {
        let k = (level.max(1) - 1) as f32 / 49.0;
        self.level_1 + (self.level_50 - self.level_1) * k
    }
}

impl Summons {
    /// Apply one world-space height curve to solid and procedural elementals.
    pub fn scale_at(&self, level: u32, elemental: bool, reference_m: f32) -> f32 {
        if elemental {
            self.elemental_height_m.at(level) / reference_m
        } else {
            self.size.at(level)
        }
    }

    pub fn load(path: &std::path::Path) -> EngineResult<Self> {
        let summons: Self = solvane_base::files::read_json(path).map_err(EngineError::InvalidValue)?;
        for (name, body) in &summons.bodies {
            if body.height_m <= 0. || body.pose_fraction <= 0. || body.pose_fraction > 1. {
                return Err(EngineError::InvalidValue(format!(
                    "{}: {name} needs a positive height_m and pose_fraction in (0, 1]",
                    path.display()
                )));
            }
        }
        Ok(summons)
    }
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct EarthLook {
    pub stone: [u8; 3],
    pub dust: [u8; 3],
}

/// Loose scree at the feet of the animated stone summon. Bursts expire
/// on their own, including after dismissal, leaving no running emitters.
#[derive(Default)]
pub struct EarthFx {
    wait: f32,
    pulse: u32,
}

impl EarthFx {
    /// Lift the intact rig through the fractured ground. Keep the simulation
    /// and loose stones at the real surface throughout the rise.
    pub fn emerge(feet: Vec3, height: f32, age: f32) -> Vec3 {
        let rise = engine::rng::smoothstep(0.06, 0.79, age);
        feet - Vec3::Y * ((1.0 - rise) * height)
    }

    pub fn update(
        &mut self,
        world: &mut World,
        look: &EarthLook,
        feet: Vec3,
        height: f32,
        contact: bool,
        dt: f32,
    ) -> EngineResult<()> {
        if dt <= 0. || crate::fx::viewer_m(world, feet) > NEAR_M {
            return Ok(());
        }
        self.wait -= dt;
        if !contact && self.wait > 0. {
            return Ok(());
        }
        self.pulse = self.pulse.wrapping_add(1);
        let seed = self.pulse ^ feet.x.to_bits().rotate_left(13) ^ feet.z.to_bits();
        self.wait = 0.34 + 0.29 * hash01(seed, 0);
        // Heave one patch of soil at a time. At contact the whole ring
        // breaks loose. Scale launch speed with sqrt(height) under gravity.
        let a = hash01(seed, 1) * 2. * PI;
        let offset = Vec3::new(a.cos(), 0., a.sin()) * 0.36;
        let at = feet + (Vec3::Y * 0.035 + if contact { Vec3::ZERO } else { offset }) * height;
        let radius = if contact { 0.38 } else { 0.075 };
        let spread = Vec3::new(radius, 0.018, radius) * height;
        let speed = height.sqrt() * if contact { 2.35 } else { 1.65 };
        world.particles_mut().burst(
            ParticleEmitter::debris(at, col(look.stone), if contact { 18 } else { 4 }, speed)
                .with_shape(ParticleShape::Ring)
                .with_spread(spread)
                .with_velocity(Vec3::Y * speed)
                .with_velocity_jitter(Vec3::new(0.44, 0.35, 0.44) * speed)
                .with_size(height * if contact { 0.047 } else { 0.033 })
                .with_lifetime(1.05 * height.sqrt())
                .with_seed(seed),
        )?;
        let dust = col(look.dust);
        world.particles_mut().burst(
            ParticleEmitter::new(at)
                .with_burst_count(if contact { 15 } else { 4 })
                .with_shape(ParticleShape::Ring)
                .with_spread(spread)
                .with_silhouette(ParticleSilhouette::Puff)
                .with_blend(ParticleBlend::Alpha)
                .with_color(dust.with_alpha(0.48))
                .with_secondary_color(dust.with_alpha(0.0))
                .with_velocity(Vec3::Y * (0.18 * speed))
                .with_velocity_jitter(Vec3::new(0.29, 0.08, 0.29) * speed)
                .with_turbulence(0.45)
                .with_drag(0.94)
                .with_size(height * if contact { 0.11 } else { 0.069 })
                .with_size_variation(0.5)
                .with_size_over_life(SizeOverLife::Expand)
                .with_lifetime(0.73)
                .with_seed(seed ^ 0x79a),
        )
    }
}

fn col(c: [u8; 3]) -> Color {
    rgb(c[0], c[1], c[2])
}

// ---- Noise that never repeats ----

fn hash01(seed: u32, i: i32) -> f32 {
    engine::rng::hash2i(seed, i, 0x5bd1) as f32 / u32::MAX as f32
}

/// Smooth value noise in -1..1 along `t`.
fn value(seed: u32, t: f32) -> f32 {
    let i = t.floor();
    let f = t - i;
    let u = engine::ease::s_curve(f);
    let a = hash01(seed, i as i32);
    let b = hash01(seed, i as i32 + 1);
    (a + (b - a) * u) * 2.0 - 1.0
}

/// Three octaves at unrelated rates: wanders without a period.
fn wander(seed: u32, t: f32) -> f32 {
    value(seed, t) * 0.62
        + value(seed ^ 0x9e37, t * 2.137 + 11.3) * 0.27
        + value(seed ^ 0x85eb, t * 4.611 + 37.9) * 0.11
}

fn wander3(seed: u32, t: f32) -> Vec3 {
    Vec3::new(
        wander(seed, t),
        wander(seed.wrapping_add(101), t * 1.07 + 3.1),
        wander(seed.wrapping_add(202), t * 0.93 + 7.7),
    )
}

// ---- The figure ----

/// A point that chases a target like a weight on a spring.
#[derive(Default, Clone, Copy)]
struct Spring {
    p: Vec3,
    v: Vec3,
    ready: bool,
}

impl Spring {
    fn step(&mut self, target: Vec3, k: f32, damp: f32, dt: f32) -> Vec3 {
        if !self.ready || target.distance_squared(self.p) > 100.0 {
            *self = Spring {
                p: target,
                v: Vec3::ZERO,
                ready: true,
            };
        }
        let n = (dt / (1.0 / 120.0)).ceil().clamp(1.0, 8.0) as usize;
        let h = dt / n as f32;
        for _ in 0..n {
            let a = (target - self.p) * k - self.v * damp;
            self.v += a * h;
            self.p += self.v * h;
        }
        self.p
    }
}

/// Where the body's parts are this frame (world space).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub base: Vec3,
    pub waist: Vec3,
    pub chest: Vec3,
    pub head: Vec3,
    pub shoulder: [Vec3; 2],
    pub elbow: [Vec3; 2],
    pub hand: [Vec3; 2],
    /// Height of the body now (metres): risen, scaled, collapsing.
    pub height: f32,
    /// Its facing (unit, flat) and its right.
    pub forward: Vec3,
    pub right: Vec3,
    /// Its velocity over the ground (m/s).
    pub velocity: Vec3,
    stroke: Stroke,
    /// 0 standing, 1 fallen apart.
    pub collapse: f32,
}

/// What the game tells a body each frame.
pub struct Drive {
    pub feet: Vec3,
    pub yaw_deg: f32,
    /// Size factor (grows with the caster's level).
    pub size: f32,
    pub alive: bool,
    /// Seconds since its last strike began, while one plays.
    pub strike_s: Option<f32>,
    /// How long a strike takes to land (s).
    pub hit_s: f32,
    /// Continuous animation clock, independent of host tick cadence.
    pub time: f32,
    pub dt: f32,
    pub seed: u32,
}

#[derive(Default)]
struct Figure {
    chest: Spring,
    head: Spring,
    hands: [Spring; 2],
    elbows: [Spring; 2],
    last_feet: Option<Vec3>,
    velocity: Vec3,
    last_strike: Option<f32>,
    strikes: u32,
}

/// The springs only animate the resting body. Drive the stroke analytically
/// on the combat clock so the leading edge reaches the foe at hit_s, even
/// when the spring is still following a turn or the frame rate changes.
#[derive(Clone, Copy, Default, Debug)]
struct Stroke {
    arm: usize,
    gather: f32,
    reach: f32,
    sweep: f32,
    contact: bool,
}

impl Figure {
    fn stroke(&mut self, d: &Drive, element: Element) -> Stroke {
        use engine::rng::smoothstep;
        let prev = self.last_strike;
        self.last_strike = d.strike_s.filter(|_| d.alive);
        let Some(t) = self.last_strike else {
            return Stroke::default();
        };
        let start = prev.is_none_or(|old| t < old);
        if start {
            self.strikes = self.strikes.wrapping_add(1);
        }
        let hit = d.hit_s.max(0.001);
        let x = t / hit;
        let (release, linger) = match element {
            Element::Fire => (0.61, 1.04),
            Element::Air => (0.36, 1.08),
            Element::Water => (0.46, 1.2),
        };
        let push = smoothstep(release, 1., x);
        let settle = 1. - smoothstep(linger, 2.2, x);
        Stroke {
            arm: ((self.strikes ^ d.seed) & 1) as usize,
            gather: smoothstep(0., release, x) * (1. - push),
            reach: push * settle,
            sweep: 4. * push * (1. - push),
            contact: t >= hit && (start || prev.is_some_and(|old| old < hit)),
        }
    }

    fn pose(&mut self, d: &Drive, height: f32, collapse: f32, element: Element) -> Pose {
        let s = d.seed.wrapping_mul(97);
        let t = d.time;
        let dt = d.dt.clamp(0., 0.1);
        if let Some(last) = self.last_feet.filter(|_| dt > 0.) {
            let v = (d.feet - last) / dt;
            let v = Vec3::new(v.x, 0.0, v.z);
            let v = if v.length() > 20.0 { Vec3::ZERO } else { v };
            self.velocity += (v - self.velocity) * (1.0 - (-6.0 * dt).exp());
        }
        self.last_feet = Some(d.feet);
        let [sin, cos] = flat::toward(d.yaw_deg);
        let fwd = Vec3::new(sin, 0.0, cos);
        let right = Vec3::new(fwd.z, 0.0, -fwd.x);
        let up = Vec3::Y;
        let h = height;
        let stroke = self.stroke(d, element);
        let Stroke {
            gather,
            reach,
            sweep,
            arm,
            ..
        } = stroke;
        let sign = arm as f32 * 2. - 1.;
        let phase = hash01(s, 7) * 2. * PI;
        let swell = (2.65 * t + phase + 0.7 * wander(s, t * 0.45)).sin();
        let turn = phase + 3.2 * t + 0.65 * wander(s ^ 4, t * 0.7);
        // The three silhouettes have different centres of gravity. Rising
        // heat stretches a flame, a gust coils and a wave draws back low.
        let (lift, sway, twist, spread, drop) = match element {
            Element::Fire => (
                0.047 * wander(s, t * 2.6),
                0.045 * swell,
                0.16 * swell,
                0.178,
                0.345,
            ),
            Element::Air => (
                0.036 * swell,
                0.06 * turn.sin(),
                0.56 * turn.cos(),
                0.207,
                0.29,
            ),
            Element::Water => (
                0.071 * swell,
                -0.119 + 0.078 * (2.65 * t + phase - 0.9).sin(),
                -0.24 * swell,
                0.182,
                0.315,
            ),
        };
        // Spring offsets are relative to the moving base. A sudden change of
        // speed or a teleport cannot tear a limb away from the torso.
        let drift = self.velocity.clamp_length_max(4.5);
        let local = |x: f32, y: f32, z: f32| (right * x + up * y + fwd * z) * h;
        let trunk = self.chest.step(
            local(
                sway + 0.055 * wander(s, t * 0.47),
                0.67 + lift,
                0.028 * wander(s ^ 8, t * 0.6),
            ) + drift * 0.045,
            82.,
            12.,
            dt,
        );
        let surge = match element {
            Element::Fire => local(
                -sign * gather * 0.065,
                0.05 * gather,
                0.14 * reach - 0.09 * gather,
            ),
            Element::Air => local(
                sign * 0.1 * sweep,
                0.05 * sweep,
                0.13 * reach - 0.06 * gather,
            ),
            Element::Water => local(
                0.,
                -0.14 * gather + 0.10 * sweep - 0.07 * reach,
                0.24 * reach - 0.14 * gather,
            ),
        };
        let chest = d.feet + trunk + surge;
        let head = chest
            + self.head.step(
                local(
                    0.032 * wander(s ^ 3, t * 0.85) - sway * 0.55,
                    0.19 + 0.016 * wander(s ^ 9, t * 1.4),
                    0.038 + 0.02 * wander(s ^ 5, t * 0.73),
                ),
                95.,
                12.,
                dt,
            )
            + fwd * (0.045 * reach * h);
        let waist = d.feet.lerp(chest, 0.52) + local(-sway * 0.78, 0., -0.045 - 0.04 * reach);
        let windup = match element {
            Element::Water => 0.,
            Element::Fire => 0.66,
            Element::Air => 1.1,
        };
        let angle = twist + sign * windup * (0.52 * reach - gather);
        let axis = right * angle.cos() + fwd * angle.sin();
        let mut shoulder = [Vec3::ZERO; 2];
        let mut elbow = [Vec3::ZERO; 2];
        let mut hand = [Vec3::ZERO; 2];
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let roll = side * (0.035 * swell + 0.018 * turn.cos());
            shoulder[i] = chest + axis * (side * spread * h) + up * ((0.052 + roll) * h);
            let w = wander3(s ^ (20 + i as u32 * 13), t * (0.77 + 0.19 * i as f32));
            let (fan, curl) = match element {
                Element::Fire => (0.205 + 0.095 * w.x, 0.14 * side * swell),
                Element::Air => (0.225 + 0.125 * side * turn.sin(), 0.137 * side * turn.cos()),
                Element::Water => (0.202 + 0.058 * swell, -0.064 * swell - side * 0.055),
            };
            let rest = self.hands[i].step(
                local(side * fan, -drop + curl + w.y * 0.115, 0.11 + w.z * 0.12) - drift * 0.054,
                46.,
                7.5,
                dt,
            );
            let offset = self.elbows[i].step(
                rest * 0.5
                    + local(side * 0.06, 0.025, -0.085)
                    + wander3(s ^ (40 + i as u32), t * 0.8) * (0.025 * h),
                68.,
                10.,
                dt,
            );
            // Fire lashes sideways, wind unwinds around the spine, and
            // water raises both arms into a crest that breaks forward.
            let (back, end, arc) = match element {
                Element::Water => (
                    local(side * 0.25, 0.13, -0.16),
                    local(side * 0.16, -0.095 + side * 0.08, 0.68 + side * 0.075),
                    local(side * 0.025, 0.135 + side * 0.065, 0.),
                ),
                Element::Fire if i == arm => (
                    local(side * 0.20, 0.14, -0.2),
                    local(-side * 0.15, -0.08, 0.82),
                    local(side * 0.29, 0.10, 0.),
                ),
                Element::Air if i == arm => (
                    local(side * 0.14, -0.05, -0.27),
                    local(-side * 0.13, -0.065, 0.74),
                    local(side * 0.40, -0.04, 0.),
                ),
                _ => (
                    local(side * 0.015, -0.12, 0.19),
                    local(side * 0.20, -0.22, -0.25),
                    Vec3::ZERO,
                ),
            };
            let delta = (back - rest) * gather + (end - rest) * reach;
            hand[i] = shoulder[i] + rest + delta + arc * sweep;
            elbow[i] = shoulder[i] + offset + delta * 0.52 + arc * (0.53 * sweep + 0.41 * reach);
        }
        // Falling apart: down and out.
        let c = collapse;
        let squash = |p: Vec3| {
            let o = p - d.feet;
            let flat = Vec3::new(o.x, 0.0, o.z);
            let flat = match element {
                Element::Fire => flat * (1. - 0.74 * c),
                Element::Water => flat * (1. + 0.92 * c),
                Element::Air => {
                    let a = c * 4.8 * o.y / h.max(0.01);
                    (flat * a.cos() + up.cross(flat) * a.sin()) * (1. - 0.58 * c)
                }
            };
            d.feet + flat + up * (o.y * (1.0 - c * 0.88))
        };
        Pose {
            base: d.feet,
            stroke,
            waist: squash(waist),
            chest: squash(chest),
            head: squash(head),
            shoulder: shoulder.map(squash),
            elbow: elbow.map(squash),
            hand: hand.map(squash),
            height: h * (1.0 - c * 0.88),
            forward: fwd,
            right,
            velocity: self.velocity,
            collapse: c,
        }
    }
}

// ---- Drawing ----

/// A capsule volume from `back` (radius `r_back`) to `front` (`r_front`).
fn span(base: FxVolume, back: Vec3, front: Vec3, r_back: f32, r_front: f32) -> FxVolume {
    let axis = front - back;
    let len = axis.length();
    let r_front = r_front.max(0.01);
    FxVolume {
        center: (back + front) * 0.5,
        radius: r_front,
        axis: if len > 1e-4 { axis / len } else { Vec3::Y },
        half_length: len * 0.5,
        taper: (r_back / r_front).clamp(0.05, 4.0),
        ..base
    }
}

fn ball(base: FxVolume, at: Vec3, r: f32) -> FxVolume {
    FxVolume {
        center: at,
        radius: r.max(0.01),
        half_length: 0.0,
        axis: Vec3::Y,
        taper: 1.0,
        ..base
    }
}

/// The volumes, liquid, light and particles of one body.
#[derive(Default)]
pub struct ElementBody {
    /// An orbiting figure has no ground to wet or scorch.
    aloft: bool,
    figure: Figure,
    volumes: Vec<FxVolumeId>,
    volume_scratch: Vec<FxVolume>,
    liquid: Option<FxLiquidId>,
    /// Water's churning pool: its own liquid, all white water.
    pool: Option<FxLiquidId>,
    lamp: Option<engine::lamps::LampId>,
    emitters: Vec<(EmitterId, At)>,
    emitter_size: f32,
    /// Lightning in the air body.
    lines: Vec<FxLineId>,
    /// Where it last marked the ground (scorch, wet), and how many marks.
    last_mark: Option<Vec3>,
    marks: u32,
    /// 0 gone, 1 fully risen.
    rise: f32,
    /// 0 standing, 1 fallen apart.
    fall: f32,
    pose: Option<Pose>,
}

impl ElementBody {
    pub(crate) fn aloft() -> Self {
        Self { aloft: true, ..Self::default() }
    }

    pub(crate) fn reset(&mut self, world: &mut World) {
        self.remove(world);
        *self = Self { aloft: self.aloft, ..Self::default() };
    }

    /// The last pose drawn (for labels and effects).
    pub fn pose(&self) -> Option<&Pose> {
        self.pose.as_ref()
    }

    /// Moves and redraws the body. A body far from the camera is taken out
    /// (it rises again when it comes near).
    pub fn update(&mut self, world: &mut World, look: &BodyLook, d: &Drive) -> EngineResult<()> {
        let near = crate::fx::viewer_m(world, d.feet) < NEAR_M;
        if d.alive {
            self.rise = (self.rise + d.dt / RISE_S).min(1.0);
            self.fall = 0.0;
        } else {
            self.fall = (self.fall + d.dt / FALL_S).min(1.0);
        }
        if !near || self.fall >= 1.0 {
            self.remove(world);
            if !near {
                self.rise = 0.0;
            }
            return Ok(());
        }
        let rise = engine::rng::smoothstep(0.0, 1.0, self.rise);
        let collapse = (1.0 - rise).max(engine::rng::smoothstep(0.0, 1.0, self.fall));
        let height = look.pose_height(d.size);
        let pose = self.figure.pose(d, height, collapse, look.element);
        let fade = (1.0 - self.fall).clamp(0.0, 1.0) * rise.max(0.15);
        let mut vols = std::mem::take(&mut self.volume_scratch);
        vols.clear();
        match look.element {
            Element::Fire => fire(&mut vols, look, &pose, d, fade),
            Element::Air => air(&mut vols, look, &pose, d, fade),
            Element::Water => {
                let liquid = water(&mut vols, look, &pose, d, fade);
                let pool = (!self.aloft).then(|| water_pool(look, &pose, d, fade));
                for (slot, shape) in [(&mut self.liquid, Some(liquid)), (&mut self.pool, pool)] {
                    let Some(shape) = shape else { continue };
                    match slot.and_then(|id| world.fx_liquids_mut().get_mut(id)) {
                        Some(l) => *l = shape,
                        None => *slot = Some(world.fx_liquids_mut().spawn(shape)?),
                    }
                }
            }
        }
        eyes(&mut vols, look, &pose, d, fade);
        self.set_volumes(world, &vols, d.seed)?;
        self.volume_scratch = vols;
        let mut lines = Vec::new();
        if look.element == Element::Air {
            storm_lightning(&mut lines, look, &pose, d, fade);
        }
        self.set_lines(world, lines)?;
        if !self.aloft && d.alive && rise > 0.6 {
            self.mark_ground(world, look, &pose, d)?;
        }
        self.light(world, look, &pose, d, fade)?;
        self.particles(world, look, &pose, d)?;
        self.pose = Some(pose);
        Ok(())
    }

    /// Fire scorches the ground it stands on and leaves a burnt trail of
    /// glowing patches; water leaves the ground wet behind it.
    fn mark_ground(
        &mut self,
        world: &mut World,
        look: &BodyLook,
        p: &Pose,
        d: &Drive,
    ) -> EngineResult<()> {
        let h = p.height.max(0.3);
        if self.last_mark.is_some_and(|m| m.distance(p.base) < 0.3 * h) {
            return Ok(());
        }
        self.last_mark = Some(p.base);
        self.marks += 1;
        let n = self.marks as i32;
        let angle = hash01(d.seed ^ 0xdec, n) * 6.283;
        let size = (0.85 + 0.3 * hash01(d.seed ^ 0xded, n)) * h;
        let at = p.base + Vec3::Y * 0.02;
        match look.element {
            Element::Fire => {
                world.spawn_decal(
                    Decal::new(DecalKind::Scorch, at, Vec3::Y, size * 1.4)
                        .angle(angle)
                        .depth(0.5)
                        .lifetime(14.0)
                        .fade(0.4, 6.0),
                )?;
                // A second, darker burn where it stood longest: the char.
                world.spawn_decal(
                    Decal::new(DecalKind::Scorch, at, Vec3::Y, size * 0.75)
                        .angle(angle + 1.3)
                        .depth(0.5)
                        .tint(rgb(20, 16, 14))
                        .lifetime(10.0)
                        .fade(0.3, 5.0),
                )?;
            }
            Element::Water => {
                world.spawn_decal(
                    Decal::new(DecalKind::Splat, at, Vec3::Y, size * 1.1)
                        .angle(angle)
                        .depth(0.5)
                        .tint(rgb(36, 44, 38))
                        .opacity(0.55)
                        .lifetime(10.0)
                        .fade(0.3, 5.0),
                )?;
            }
            Element::Air => {}
        }
        Ok(())
    }

    fn set_lines(&mut self, world: &mut World, lines: Vec<FxLine>) -> EngineResult<()> {
        while self.lines.len() > lines.len() {
            let id = self.lines.pop().expect("longer");
            world.fx_lines_mut().remove(id);
        }
        for (i, l) in lines.into_iter().enumerate() {
            match self.lines.get(i) {
                Some(id) => {
                    if let Some(slot) = world.fx_lines_mut().get_mut(*id) {
                        *slot = l;
                    }
                }
                None => self.lines.push(world.fx_lines_mut().spawn(l)?),
            }
        }
        Ok(())
    }

    fn set_volumes(&mut self, world: &mut World, vols: &[FxVolume], seed: u32) -> EngineResult<()> {
        while self.volumes.len() > vols.len() {
            let id = self.volumes.pop().expect("longer");
            world.fx_volumes_mut().remove(id);
        }
        for (i, v) in vols.iter().enumerate() {
            let v = FxVolume {
                seed: seed.wrapping_mul(31).wrapping_add(i as u32),
                ..*v
            };
            match self.volumes.get(i) {
                Some(id) => {
                    if let Some(slot) = world.fx_volumes_mut().get_mut(*id) {
                        *slot = v;
                    }
                }
                None => self.volumes.push(world.fx_volumes_mut().spawn(v)?),
            }
        }
        Ok(())
    }

    fn light(
        &mut self,
        world: &mut World,
        look: &BodyLook,
        pose: &Pose,
        d: &Drive,
        fade: f32,
    ) -> EngineResult<()> {
        if look.light_intensity <= 0.0 {
            return Ok(());
        }
        // A fire's light breathes with its flames, never on a beat.
        let flicker = 0.78 + 0.22 * wander(d.seed ^ 0x51, d.time * 3.1);
        let lash = pose.stroke.reach;
        let lamp = Lamp::point(
            pose.chest.lerp(pose.hand[pose.stroke.arm], 0.66 * lash),
            col(look.light),
            look.light_intensity * d.size * flicker * fade * (1. + 1.4 * lash),
            look.light_range_m * d.size.sqrt(),
        );
        match self.lamp {
            Some(id) => world.set_lamp(id, lamp)?,
            None => self.lamp = Some(world.add_lamp(lamp)?),
        }
        Ok(())
    }

    fn particles(
        &mut self,
        world: &mut World,
        look: &BodyLook,
        pose: &Pose,
        d: &Drive,
    ) -> EngineResult<()> {
        if !d.alive || self.emitter_size != d.size {
            self.stop_layers(world);
            if !d.alive {
                return Ok(());
            }
            self.emitter_size = d.size;
        }
        if self.emitters.is_empty() {
            for (k, (e, at)) in particle_layers(look, pose, d).into_iter().enumerate() {
                let e = e.with_seed(d.seed.wrapping_mul(13).wrapping_add(k as u32 * 101));
                self.emitters.push((world.particles_mut().start(e)?, at));
            }
        }
        if pose.stroke.contact {
            impact(world, look, pose, d)?;
        }
        // Each layer rides its own part of the body; the loose ones wander
        // between the hands and the chest, never on a beat.
        let pick = wander(d.seed ^ 0x77, d.time * 1.7);
        for &(id, at) in &self.emitters {
            let p = match at {
                At::Base => pose.base,
                At::Low => pose.base + Vec3::Y * pose.height * 0.25,
                At::Chest => pose.chest,
                At::Hand(i) => pose.hand[i],
                At::Loose if pose.stroke.gather + pose.stroke.reach > 0.15 => {
                    pose.hand[pose.stroke.arm]
                }
                At::Loose if pick > 0.35 => pose.hand[0],
                At::Loose if pick < -0.35 => pose.hand[1],
                At::Loose => pose.chest,
            };
            world.particles_mut().set_emitter_position(id, p)?;
        }
        Ok(())
    }

    fn stop_layers(&mut self, world: &mut World) {
        for (id, _) in self.emitters.drain(..) {
            let _ = world.particles_mut().stop(id);
        }
    }

    /// Takes everything out of the world.
    pub fn remove(&mut self, world: &mut World) {
        self.pose = None;
        for id in self.volumes.drain(..) {
            world.fx_volumes_mut().remove(id);
        }
        for id in [self.liquid.take(), self.pool.take()].into_iter().flatten() {
            world.fx_liquids_mut().remove(id);
        }
        if let Some(id) = self.lamp.take() {
            world.remove_lamp(id);
        }
        self.stop_layers(world);
        for id in self.lines.drain(..) {
            world.fx_lines_mut().remove(id);
        }
    }
}

/// A point up the body's spine: 0 its base, 0.35 waist, 0.65 chest, 0.85
/// head, 1 above the head.
fn spine(p: &Pose, u: f32) -> Vec3 {
    let top = p.head + Vec3::Y * 0.1 * p.height;
    let keys = [
        (0.0, p.base),
        (0.35, p.waist),
        (0.65, p.chest),
        (0.85, p.head),
        (1.0, top),
    ];
    for w in keys.windows(2) {
        let ((u0, a), (u1, b)) = (w[0], w[1]);
        if u <= u1 {
            return a.lerp(b, ((u - u0) / (u1 - u0)).clamp(0.0, 1.0));
        }
    }
    top
}

fn storm_lightning(out: &mut Vec<FxLine>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    let arm = p.stroke.arm;
    let n = (d.time * 14.0) as i32;
    if p.stroke.reach > 0.3 {
        for (i, (a, b)) in [(p.chest, p.elbow[arm]), (p.elbow[arm], p.hand[arm])]
            .into_iter()
            .enumerate()
        {
            out.push(
                FxLine::open(
                    engine::shapes::lightning(a, b, 5, 0.22, d.seed ^ n as u32 ^ i as u32),
                    col(look.core),
                )
                .width(0.012 * h)
                .glow(look.core_heat * 1.6)
                .opacity(fade * p.stroke.reach),
            );
        }
    } else {
        // Lightning in the cloud: on at uneven moments, a new bolt each flicker.
        let flash = wander(d.seed ^ 0x1f1, d.time * 2.3);
        if flash > 0.32 || p.stroke.gather > 0.55 {
            for b in 0..2u32 {
                let a = hash01(d.seed ^ (0xb0 + b), n) * 6.283;
                let from = p.chest + (p.right * a.cos() + p.forward * a.sin()) * 0.12 * h;
                let to = spine(p, 0.3 + 0.5 * hash01(d.seed ^ (0xc0 + b), n))
                    + (p.right * (-a).sin() + p.forward * a.cos()) * 0.2 * h;
                out.push(
                    FxLine::open(
                        engine::shapes::lightning(from, to, 6, 0.35, d.seed ^ n as u32 ^ b),
                        col(look.core),
                    )
                    .width(0.009 * h)
                    .glow(look.core_heat)
                    .opacity(fade),
                );
            }
        }
    }
}

/// Free particles carry the stroke on after the arm starts to retract.
fn impact(world: &mut World, look: &BodyLook, p: &Pose, d: &Drive) -> EngineResult<()> {
    use engine::particles::ParticleMask;
    for i in 0..2 {
        if i != p.stroke.arm && look.element != Element::Water {
            continue;
        }
        let burst = ParticleEmitter::new(p.hand[i])
            .with_burst_count(24)
            .with_spread(Vec3::splat(0.055 * p.height))
            .with_seed(d.seed ^ d.time.to_bits() ^ i as u32)
            .with_size(0.016 * p.height)
            .with_velocity_jitter(Vec3::splat(2.6 * d.size.sqrt()))
            .with_velocity(p.forward * 2.4 + Vec3::Y)
            .with_lifetime(0.48)
            .with_size_over_life(SizeOverLife::Shrink);
        let burst = match look.element {
            Element::Fire => burst
                .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Cinder))
                .with_shape(ParticleShape::Sphere)
                .with_blend(ParticleBlend::Additive)
                .with_size(0.027 * p.height)
                .with_size_variation(0.66)
                .with_spin(5.0)
                .with_drag(0.8)
                .with_color(col(look.core))
                .with_secondary_color(col(look.embers))
                .with_emissive_intensity(4.0)
                .with_acceleration(Vec3::Y * 2.6),
            Element::Air => burst
                .with_silhouette(ParticleSilhouette::Puff)
                .with_shape(ParticleShape::Sphere)
                .with_color(col(look.core).with_alpha(0.43))
                .with_secondary_color(col(look.cloud).with_alpha(0.0))
                .with_size(0.061 * p.height)
                .with_size_variation(0.55)
                .with_size_over_life(SizeOverLife::GrowThenFade)
                .with_turbulence(1.7)
                .with_drag(1.0)
                .with_lifetime(0.36)
                .with_emissive_intensity(1.5),
            Element::Water => burst
                .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Droplet))
                .with_blend(ParticleBlend::Alpha)
                .with_color(col(look.spray))
                .with_secondary_color(col(look.drops))
                .with_acceleration(Vec3::Y * -9.8)
                .with_lifetime(0.75),
        };
        world.particles_mut().burst(burst)?;
    }
    Ok(())
}

/// Which part of the body a particle layer rides.
#[derive(Clone, Copy, Debug)]
enum At {
    Base,
    Low,
    Chest,
    Hand(usize),
    /// Hands or chest, wandering.
    Loose,
}

/// The particle layers over a body's volumes: what makes it seethe.
fn particle_layers(look: &BodyLook, pose: &Pose, d: &Drive) -> Vec<(ParticleEmitter, At)> {
    use engine::particles::ParticleMask;
    let h = look.pose_height(d.size);
    let z = d.size;
    // Emitters persist from the compressed first frame through the
    // whole summon. Scale the spray and sparks for the standing pose.
    match look.element {
        Element::Fire => vec![
            // Cinders glowing in the burnt ground round its tail.
            (
                ParticleEmitter::new(pose.base)
                    .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Cinder))
                    .with_blend(ParticleBlend::Additive)
                    .with_shape(ParticleShape::Ring)
                    .with_spread(Vec3::new(0.35, 0.01, 0.35) * h)
                    .with_velocity(Vec3::Y * 0.15)
                    .with_velocity_jitter(Vec3::new(0.1, 0.1, 0.1))
                    .with_lifetime(1.6)
                    .with_rate(140.0 * z)
                    .with_size(0.010 * h)
                    .with_size_variation(0.6)
                    .with_color(rgb(255, 60, 10))
                    .with_secondary_color(rgb(255, 60, 10))
                    .with_emissive_intensity(1.5)
                    .with_size_over_life(SizeOverLife::FadeInOut),
                At::Base,
            ),
            // Embers flung up and drifting.
            (
                ParticleEmitter::new(pose.chest)
                    .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Cinder))
                    .with_blend(ParticleBlend::Additive)
                    .with_shape(ParticleShape::Sphere)
                    .with_spread(Vec3::new(0.3, 0.45, 0.3) * h)
                    .with_velocity(Vec3::Y * 1.8)
                    .with_velocity_jitter(Vec3::new(1.0, 0.8, 1.0))
                    .with_turbulence(1.6)
                    .with_drag(0.5)
                    .with_lifetime(2.2)
                    .with_rate(70.0 * z)
                    .with_size(0.03)
                    .with_size_variation(0.7)
                    .with_color(col(look.embers))
                    .with_secondary_color(col(look.embers))
                    .with_emissive_intensity(3.0)
                    .with_size_over_life(SizeOverLife::Shrink),
                At::Chest,
            ),
            // Flecks turn and cool as they peel away from the hot hand.
            (
                ParticleEmitter::new(pose.chest)
                    .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Cinder))
                    .with_blend(ParticleBlend::Additive)
                    .with_shape(ParticleShape::Sphere)
                    .with_spread(Vec3::splat(0.08 * h))
                    .with_velocity(Vec3::Y * 2.5)
                    .with_velocity_jitter(Vec3::new(2.2, 1.5, 2.2))
                    .with_acceleration(Vec3::Y * -2.0)
                    .with_lifetime(0.7)
                    .with_rate(18.0 * z)
                    .with_size(0.018 * h)
                    .with_size_variation(0.65)
                    .with_spin(4.6)
                    .with_turbulence(2.4)
                    .with_size_over_life(SizeOverLife::Shrink)
                    .with_color(col(look.core))
                    .with_secondary_color(col(look.embers))
                    .with_emissive_intensity(4.0),
                At::Loose,
            ),
        ],
        Element::Air => {
            let spin = |strength: f32| ParticleForce::Vortex {
                axis: Vec3::Y,
                strength,
            };
            vec![
                // Leaves and twigs caught in it.
                (
                    ParticleEmitter::new(pose.base)
                        .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Leaf))
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Sphere)
                        .with_spread(Vec3::new(0.18, 0.16, 0.18) * h)
                        .with_velocity(Vec3::Y * 0.9)
                        .with_velocity_jitter(Vec3::new(0.8, 0.8, 0.8))
                        .with_force(spin(6.0))
                        .with_drag(0.94)
                        .with_turbulence(1.6)
                        .with_lifetime(1.35)
                        .with_rate(36.0 * z)
                        .with_size(0.05)
                        .with_size_variation(0.6)
                        .with_spin(5.0)
                        .with_lighting(0.7)
                        .with_color(col(look.debris))
                        .with_secondary_color(col(look.debris)),
                    At::Low,
                ),
                // Low curls skim the ground, separate from the rising dust.
                (
                    ParticleEmitter::new(pose.base)
                        .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Wisp))
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Ring)
                        .with_spread(Vec3::new(0.27, 0.012, 0.27) * h)
                        .with_velocity(Vec3::Y * 0.15)
                        .with_velocity_jitter(Vec3::new(0.4, 0.05, 0.4))
                        .with_force(spin(9.0))
                        .with_drag(0.94)
                        .with_lifetime(0.55)
                        .with_rate(56.0 * z)
                        .with_size(0.057 * h)
                        .with_size_variation(0.5)
                        .with_spin(2.8)
                        .with_lighting(0.8)
                        .with_color(col(look.dust).with_alpha(0.19))
                        .with_secondary_color(col(look.dust).with_alpha(0.0))
                        .with_size_over_life(SizeOverLife::FadeInOut),
                    At::Base,
                ),
                // Dust whipped up off the ground in a ring.
                (
                    ParticleEmitter::new(pose.base)
                        .with_silhouette(ParticleSilhouette::Puff)
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Ring)
                        .with_spread(Vec3::new(0.295, 0.025, 0.295) * h)
                        .with_velocity(Vec3::Y * 0.6)
                        .with_velocity_jitter(Vec3::new(0.6, 0.3, 0.6))
                        .with_force(spin(11.0))
                        .with_drag(0.94)
                        .with_turbulence(1.2)
                        .with_lifetime(0.66)
                        .with_rate(38.0 * z)
                        .with_size(0.011 * h)
                        .with_size_variation(0.5)
                        .with_lighting(1.0)
                        .with_color(col(look.dust))
                        .with_secondary_color(col(look.dust))
                        .with_size_over_life(SizeOverLife::Expand),
                    At::Base,
                ),
                // Broad curls turn in the draft and lose opacity as they escape.
                (
                    ParticleEmitter::new(pose.chest)
                        .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Wisp))
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Sphere)
                        .with_spread(Vec3::new(0.32, 0.45, 0.32) * h)
                        .with_velocity(Vec3::Y * 0.2)
                        .with_velocity_jitter(Vec3::new(0.3, 0.1, 0.3))
                        .with_force(spin(9.0))
                        .with_turbulence(1.0)
                        .with_drag(0.9)
                        .with_lifetime(0.4)
                        .with_rate(50.0 * z)
                        .with_size(0.061 * h)
                        .with_size_variation(0.5)
                        .with_spin(3.1)
                        .with_lighting(0.4)
                        .with_emissive_intensity(0.7)
                        .with_color(col(look.cloud).with_alpha(0.13))
                        .with_secondary_color(col(look.cloud).with_alpha(0.0))
                        .with_size_over_life(SizeOverLife::FadeInOut),
                    At::Chest,
                ),
                // Mist streaming off the hands.
                (
                    ParticleEmitter::new(pose.hand[0])
                        .with_silhouette(ParticleSilhouette::Puff)
                        .with_spin(2.2)
                        .with_emissive_intensity(0.6)
                        .with_blend(ParticleBlend::Alpha)
                        .with_spread(Vec3::splat(0.05 * h))
                        .with_velocity_jitter(Vec3::new(0.8, 0.8, 0.8))
                        .with_turbulence(1.4)
                        .with_lifetime(0.68)
                        .with_rate(34.0 * z)
                        .with_size(0.057 * h)
                        .with_size_variation(0.6)
                        .with_lighting(0.4)
                        .with_color(col(look.cloud).with_alpha(0.16))
                        .with_secondary_color(col(look.cloud).with_alpha(0.0))
                        .with_size_over_life(SizeOverLife::FadeInOut),
                    At::Loose,
                ),
                // Static glints of its storm.
                (
                    ParticleEmitter::new(pose.chest)
                        .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Glint))
                        .with_blend(ParticleBlend::Additive)
                        .with_spread(Vec3::splat(0.14 * h))
                        .with_velocity_jitter(Vec3::splat(0.5))
                        .with_force(spin(10.0))
                        .with_lifetime(0.5)
                        .with_rate(18.0 * z)
                        .with_size(0.03)
                        .with_color(col(look.core))
                        .with_secondary_color(col(look.core))
                        .with_emissive_intensity(8.0),
                    At::Chest,
                ),
            ]
        }
        Element::Water => {
            let drops = |at: Vec3, spread: Vec3, up: f32, rate: f32| {
                ParticleEmitter::new(at)
                    .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Droplet))
                    .with_blend(ParticleBlend::Alpha)
                    .with_spread(spread * h)
                    .with_velocity(Vec3::Y * up)
                    .with_velocity_jitter(Vec3::new(1.0, 0.8, 1.0))
                    .with_acceleration(Vec3::Y * -9.0)
                    .with_lifetime(1.0)
                    .with_rate(rate * z)
                    .with_size(0.03)
                    .with_size_variation(0.6)
                    .with_lighting(1.0)
                    .with_color(col(look.drops))
                    .with_secondary_color(col(look.drops))
                    .with_velocity_stretch(0.7)
            };
            vec![
                // Water streaming off the hands.
                (
                    drops(pose.hand[0], Vec3::splat(0.05), 0.4, 40.0),
                    At::Hand(0),
                ),
                (
                    drops(pose.hand[1], Vec3::splat(0.05), 0.4, 40.0),
                    At::Hand(1),
                ),
                // Shed off the body as it moves.
                (
                    drops(pose.chest, Vec3::new(0.25, 0.35, 0.25), 0.8, 30.0),
                    At::Chest,
                ),
                // A splash crown round its pool.
                (
                    drops(pose.base, Vec3::new(0.45, 0.02, 0.45), 2.6, 260.0)
                        .with_size(0.019 * h)
                        .with_shape(ParticleShape::Ring),
                    At::Base,
                ),
                // White spray thrown up all round its foot and falling back.
                (
                    ParticleEmitter::new(pose.base)
                        .with_silhouette(ParticleSilhouette::SoftOrb)
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Ring)
                        .with_spread(Vec3::new(0.3, 0.02, 0.3) * h)
                        .with_velocity(Vec3::Y * 1.6)
                        .with_velocity_jitter(Vec3::new(1.0, 0.8, 1.0))
                        .with_acceleration(Vec3::Y * -9.0)
                        .with_lifetime(0.55)
                        .with_rate(280.0 * z)
                        .with_size(0.013 * h)
                        .with_size_variation(0.7)
                        .with_lighting(0.5)
                        .with_emissive_intensity(0.7)
                        .with_color(rgb(240, 248, 252))
                        .with_secondary_color(rgb(240, 248, 252))
                        .with_size_over_life(SizeOverLife::Shrink),
                    At::Base,
                ),
                // White water churning where it meets the ground.
                (
                    ParticleEmitter::new(pose.base)
                        .with_silhouette(ParticleSilhouette::Puff)
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Ring)
                        .with_spread(Vec3::new(0.3, 0.02, 0.3) * h)
                        .with_velocity(Vec3::Y * 0.35)
                        .with_velocity_jitter(Vec3::new(0.5, 0.25, 0.5))
                        .with_drag(0.9)
                        .with_lifetime(0.8)
                        .with_rate(90.0 * z)
                        .with_size(0.019 * h)
                        .with_size_variation(0.5)
                        .with_spin(1.5)
                        .with_lighting(0.5)
                        .with_emissive_intensity(0.7)
                        .with_color(rgb(245, 250, 252))
                        .with_secondary_color(rgb(245, 250, 252))
                        .with_size_over_life(SizeOverLife::GrowThenFade),
                    At::Base,
                ),
            ]
        }
    }
}

/// A tongue of flame from `root` to `root + reach`: two segments whose
/// middle and tip whip sideways on their own quick noise, so it licks and
/// curls instead of standing as a cone.
fn tongue(
    out: &mut Vec<FxVolume>,
    flame: FxVolume,
    d: &Drive,
    key: u32,
    root: Vec3,
    reach: Vec3,
    r0: f32,
) {
    let len = reach.length().max(0.001);
    let dir = reach / len;
    let side = dir.cross(Vec3::Z).normalize_or(Vec3::X);
    let other = dir.cross(side);
    let w = |k: u32, rate: f32| wander(d.seed ^ (0x9100 + key * 16 + k), d.time * rate);
    let bend = side * w(0, 2.7) + other * w(1, 2.2);
    let mid = root + (reach * 0.54 + bend * (0.32 * len));
    let tip = root + reach + (side * w(2, 4.1) + other * w(3, 3.6) - bend * 0.42) * 0.38 * len;
    let stream = |tangent: Vec3| flame.flow(flame.flow * 0.65 + tangent.normalize_or_zero() * 0.55);
    out.push(span(stream(mid - root), root, mid, r0, r0 * 0.52));
    // Thin at the tip, so the cooled edge shows as a dim red lick, not a crust.
    out.push(span(
        stream(tip - mid)
            .erosion(0.96)
            .density(flame.density * 0.39)
            .opacity(flame.opacity * 0.68),
        mid,
        tip,
        r0 * 0.52,
        r0 * 0.15,
    ));
}

/// Chaotic flicker: 1 ± `amount`, at its own rate per part.
fn flick(d: &Drive, part: u32, rate: f32, amount: f32) -> f32 {
    1.0 + amount
        * wander(
            d.seed.wrapping_mul(7).wrapping_add(part * 131),
            d.time * rate,
        )
}

// Keep the eyes on the moving face. Even short-lived particles leave
// a second pair behind during the rise and the release of a stroke.
fn eyes(out: &mut Vec<FxVolume>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    // A slow blink-like dimming now and then, never on a beat.
    let lid = (0.75 + 0.25 * wander(d.seed ^ 0xe1e, d.time * 0.9)).clamp(0.4, 1.0);
    // Seat the embers within the hood even in profile. The water and
    // wind faces have wider crests and need more separation.
    let (depth, spacing) = match look.element {
        Element::Fire => (0.132, 0.038),
        Element::Air => (0.12, 0.049),
        Element::Water => (0.133, 0.053),
    };
    for side in [-1., 1.] {
        let at =
            p.head + (p.forward * depth + p.right * (side * spacing) + Vec3::Y * 0.008) * p.height;
        // A halo keeps the eyes visible against bright water.
        if look.element == Element::Water {
            out.push(ball(
                FxVolume::glow(at, 0.05, col(look.eyes))
                    .heat(look.eyes_heat * 0.15 * lid)
                    .density(0.8)
                    .detail(1.5)
                    .erosion(0.4)
                    .opacity(fade),
                at,
                0.037 * h,
            ));
        }
        // Compact cores stay visible through the cloud and spray.
        out.push(ball(
            FxVolume::glow(at, 0.02, col(look.eyes))
                .heat(look.eyes_heat * 2.35 * lid)
                .flow(Vec3::Y * 0.06)
                .density(1.4)
                .detail(1.5)
                .erosion(0.1)
                .opacity(fade),
            at,
            0.024 * h,
        ));
    }
}

fn fire(out: &mut Vec<FxVolume>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    // Flames rise and stream back from its travel.
    let flow = Vec3::Y * (0.84 * d.size.sqrt());
    let flame = FxVolume::fire(p.chest, 0.3)
        .color(col(look.flame))
        .heat(look.heat)
        .flow(flow)
        .flow_scale_m(look.flow_scale_m * d.size)
        .detail(2.85)
        .turbulence(1.42)
        .density(0.64)
        .opacity(fade);
    let f = |part: u32, rate: f32, amount: f32| flick(d, part, rate, amount);
    // A tail of flame out of the burning ground, swelling into the body.
    out.push(span(
        flame.erosion(0.7),
        p.base + Vec3::Y * 0.02 * h,
        p.waist,
        0.07 * h * f(1, 1.3, 0.3),
        0.145 * h * f(2, 1.1, 0.15),
    ));
    // The ground it stands in burns: small licks of flame round its tail,
    // each flaring and dying down on its own.
    for k in 0..2u32 {
        let a = k as f32 * PI + 0.6 * wander(d.seed ^ (0x7c0 + k), d.time * 0.17);
        let reach = (0.21 + 0.09 * wander(d.seed ^ (0x7d0 + k), d.time * 0.3)) * h;
        let at = p.base + Vec3::new(a.cos(), 0.0, a.sin()) * reach;
        let len = (0.1 * h * f(52 + k, 2.4, 0.6)).max(0.02 * h);
        tongue(
            out,
            flame.erosion(0.84).heat(look.heat * 0.8),
            d,
            k,
            at,
            Vec3::Y * len - p.velocity * 0.04 * h,
            0.04 * h,
        );
    }
    // Torso and chest: the bulk of it, full, its edges breaking.
    out.push(span(
        flame.erosion(0.77),
        p.waist,
        p.chest + Vec3::Y * 0.03 * h,
        0.143 * h,
        0.194 * h * f(3, 0.9, 0.1),
    ));
    // Broad shoulders.
    out.push(span(
        flame.erosion(0.62),
        p.shoulder[0],
        p.shoulder[1],
        0.094 * h,
        0.094 * h * f(4, 1.2, 0.12),
    ));
    // Head: a hood of flame, licking up and back at its crown.
    out.push(ball(
        flame.erosion(0.6),
        p.head - p.forward * 0.005 * h + Vec3::Y * 0.02 * h,
        0.212 * h * f(5, 1.1, 0.08),
    ));
    let tip = p.head + Vec3::Y * (0.34 * h * f(6, 1.7, 0.58)) - p.forward * (0.1 * h)
        + p.velocity * -0.05 * h;
    let crest = p.head + Vec3::Y * 0.06 * h - p.forward * 0.05 * h;
    tongue(
        out,
        flame.erosion(0.75),
        d,
        12,
        crest,
        tip - crest,
        0.11 * h,
    );
    // The face in the hood: a dark smouldering hollow the eyes burn out of.
    // An oval wider than tall, standing proud of the hood's flames.
    let face = p.head + p.forward * 0.091 * h;
    out.push(span(
        FxVolume::smoke(p.head, 0.1, rgb(14, 8, 5))
            .density(1.05)
            .flow_scale_m(look.flow_scale_m * d.size * 0.85)
            .detail(2.6)
            .erosion(0.54)
            .turbulence(0.87)
            .flow(Vec3::Y * 0.3)
            .opacity(fade),
        face - p.right * 0.023 * h,
        face + p.right * 0.023 * h,
        0.082 * h,
        0.096 * h,
    ));
    // A rolling front of heat travels into the hand. The trailing edge
    // fans away from the swing and is drawn back through the elbow.
    for i in 0..2 {
        let lash = if i == p.stroke.arm {
            p.stroke.reach
        } else {
            0.
        };
        let ripple = (d.time * 5.2 + i as f32 * PI).sin();
        let arch = Vec3::Y * (0.08 * ripple + 0.23 * lash) + p.right * (0.047 * ripple);
        bend(
            p.shoulder[i],
            p.elbow[i] + arch * h,
            p.hand[i],
            [
                0.106,
                0.073 + 0.02 * lash,
                0.056 + 0.018 * ripple,
                0.088 + 0.048 * lash,
            ],
            |a, b, r, s| {
                out.push(span(
                    flame.erosion(0.72).heat(look.heat * (1. + 0.65 * lash)),
                    a,
                    b,
                    r * h,
                    s * h,
                ))
            },
        );
    }
    // Tongues licking up off the shoulders and out of the hands, each
    // with its own length and lean, so the outline burns upward.
    for i in 0..2 {
        let u = i as u32;
        let out_side = (p.shoulder[i] - p.chest).normalize_or_zero();
        let sway = |k: u32, t: f32| wander(d.seed ^ (0x7a0 + k), d.time * t);
        let from = p.shoulder[i] + Vec3::Y * 0.04 * h;
        let len = 0.19 * h * f(40 + u, 2.3, 0.91);
        tongue(
            out,
            flame.erosion(0.8),
            d,
            8 + u,
            from,
            Vec3::Y * len
                + out_side * (0.15 + 0.26 * sway(u, 1.1)) * h
                + p.forward * 0.03 * h * sway(u + 2, 0.8),
            0.105 * h,
        );
        let from = p.hand[i] + Vec3::Y * 0.05 * h;
        let lash = if i == p.stroke.arm {
            p.stroke.reach
        } else {
            0.
        };
        let len = 0.197 * h * f(44 + u, 2.6, 0.7);
        tongue(
            out,
            flame.erosion(0.8).heat(look.heat * 1.1),
            d,
            10 + u,
            from,
            Vec3::Y * len + out_side * (0.17 * sway(u + 4, 1.3) + 0.21 * lash) * h
                - p.velocity * 0.06 * h
                - p.forward * 0.45 * h * lash,
            (0.09 + 0.05 * lash) * h,
        );
    }
    // The outer edge of the lash folds back on itself, leaving an
    // open crescent below the arm through the hit and recovery.
    let i = p.stroke.arm;
    let strength = p.stroke.reach;
    let side = p.right * (2. * i as f32 - 1.);
    let hook = p.hand[i] + (side * 0.34 - Vec3::Y * 0.44 + p.forward * 0.32) * h;
    let tail = p.hand[i]
        - (Vec3::Y * (0.24 + 0.07 * f(92, 2.4, 0.6)) + p.forward * 0.55 + side * 0.13) * h;
    bend(
        p.hand[i],
        hook,
        tail,
        [0.082, 0.071, 0.059, 0.046, 0.029, 0.006],
        |a, b, r, s| {
            out.push(span(
                flame.opacity(fade * strength).heat(look.heat * 1.54),
                a,
                b,
                r * h,
                s * h,
            ))
        },
    );
    // A yellow glow inside the torso, so its middle burns hotter than its rind.
    out.push(span(
        FxVolume::glow(p.chest, 0.1, col(look.core))
            .heat(look.heat * 0.53)
            .density(0.8)
            .detail(1.6)
            .flow_scale_m(look.flow_scale_m * d.size * 0.68)
            .erosion(0.4)
            .flow(flow)
            .opacity(fade),
        p.waist - Vec3::Y * 0.05 * h,
        p.chest,
        0.07 * h,
        0.1 * h,
    ));
    // Two flames climb opposite sides of its body.
    for k in 0..2u32 {
        let a = d.time * 3.4 + k as f32 * PI + wander(d.seed, d.time * 0.7);
        let root = p.waist + (p.right * a.cos() + p.forward * a.sin()) * 0.088 * h;
        let lean = (p.right * (a + 1.65).cos() + p.forward * (a + 1.65).sin()) * 0.30 * h;
        let len = 0.35 * h * f(30 + k, 1.9, 0.5);
        tongue(
            out,
            flame.erosion(0.82),
            d,
            13 + k,
            root,
            Vec3::Y * len + lean - p.velocity * 0.05 * h,
            0.09 * h,
        );
    }
    // The white-hot heart, close under the front of its chest.
    out.push(ball(
        FxVolume::glow(p.chest, 0.1, col(look.core))
            .heat(look.core_heat * f(20, 2.0, 0.25))
            .density(1.0)
            .detail(2.0)
            .flow_scale_m(look.flow_scale_m * d.size * 0.5)
            .erosion(0.25)
            .flow(Vec3::Y * 0.3)
            .opacity(fade),
        p.chest + p.forward * 0.1 * h - Vec3::Y * 0.02 * h,
        0.1 * h,
    ));
    // Soot rising off its crown, and the air bending above it.
    let crown = p.head + Vec3::Y * 0.25 * h;
    out.push(span(
        FxVolume::smoke(crown, 0.3, col(look.smoke))
            .density(0.24)
            .flow_scale_m(look.flow_scale_m * d.size * 1.6)
            .flow(Vec3::Y * 0.66)
            .turbulence(0.8)
            .erosion(0.8)
            .opacity(fade * 0.8),
        crown,
        crown + Vec3::Y * 0.45 * h - p.velocity * 0.1 * h,
        0.08 * h,
        0.2 * h,
    ));
    out.push(ball(
        FxVolume::shimmer(crown, 0.3, 0.9)
            .flow_scale_m(look.flow_scale_m * d.size)
            .opacity(fade),
        crown + Vec3::Y * 0.1 * h,
        0.3 * h,
    ));
}

/// A quadratic Bézier piece. Adjacent segments share end radii
/// even at full extension.
fn bend<const N: usize>(
    a: Vec3,
    b: Vec3,
    c: Vec3,
    widths: [f32; N],
    mut draw: impl FnMut(Vec3, Vec3, f32, f32),
) {
    let curve = |u: f32| a.lerp(b, u).lerp(b.lerp(c, u), u);
    let mut last = a;
    for (i, pair) in widths.windows(2).enumerate() {
        let next = curve((i + 1) as f32 / (N - 1) as f32);
        draw(last, next, pair[0], pair[1]);
        last = next;
    }
}

fn air(out: &mut Vec<FxVolume>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    let charge = p.stroke.gather + p.stroke.reach;
    // Modulate phase, never elapsed time times a varying speed. The
    // latter makes the cloud spin faster the longer the session runs.
    let spin = d.time * 3.65
        + 0.75 * wander(d.seed ^ 0xa1, d.time * 0.55)
        + hash01(d.seed, 82) * 2. * PI
        + 1.45 * p.stroke.reach
        - 0.72 * p.stroke.gather;
    let radial = |a: f32| p.right * a.cos() + p.forward * a.sin();
    let cloud = FxVolume::frost(p.chest, 0.3)
        .color(col(look.cloud))
        .density(0.22)
        .turbulence(0.87)
        .erosion(0.83)
        .detail(3.25)
        .flow_scale_m(look.flow_scale_m * d.size)
        .flow(Vec3::Y * 0.62)
        .opacity(fade);
    // Flow along each changing curve. The moving texture traces the
    // spiral through the shoulder and uncurls into the gust at contact.
    let ribbon = |a: Vec3, b: Vec3| cloud.flow((b - a).normalize_or_zero() * 0.92);
    // Opposed banks of cloud fold around an open funnel, one dark and
    // heavy, one pale and breaking up. Lift them into the shoulders.
    for side in [0., PI] {
        let bank = if side == 0. {
            cloud
        } else {
            cloud.color(col(look.shade)).density(0.32)
        };
        let point = |i: usize| {
            let u = i as f32 / 8.;
            let a = spin + side - 10.1 * u;
            let r = 0.023 + u * (0.083 + u * (0.125 + 0.035 * charge)) + 0.025 * u * (a * 2.).sin();
            let at = spine(p, 0.749 * u) + radial(a) * r * h + Vec3::Y * (0.035 * u * a.sin() * h);
            (at, (0.045 + u * (0.106 + 0.028 * a.cos())) * h)
        };
        let mut last = point(0);
        for i in 1..=8 {
            let next = point(i);
            let tangent = (next.0 - last.0).normalize_or_zero();
            out.push(span(
                bank.flow(tangent * 0.84),
                last.0,
                next.0,
                last.1,
                next.1,
            ));
            last = next;
        }
    }
    out.push(span(
        FxVolume::smoke(p.base, 0.3, col(look.dust))
            .density(0.32)
            .flow_scale_m(look.flow_scale_m * d.size)
            .flow(Vec3::Y * 0.6)
            .turbulence(0.9)
            .erosion(0.85)
            .detail(3.5)
            .opacity(fade),
        p.base,
        p.base + Vec3::Y * 0.08 * h,
        0.32 * h,
        0.18 * h,
    ));
    out.push(span(
        cloud,
        p.shoulder[0],
        p.shoulder[1],
        0.12 * h,
        0.12 * h,
    ));
    out.push(ball(
        cloud.color(col(look.shade)).density(0.64),
        p.head,
        0.189 * h,
    ));
    // A shearing skirt at the foot.
    let skirt = |v: f32| {
        p.base
            + (radial(spin * 1.35 - 2.55 * v) * (0.24 + 0.085 * v) + Vec3::Y * (0.122 * v + 0.035))
                * h
    };
    bend(
        skirt(0.),
        skirt(0.5) + radial(spin * 1.35 - 1.275) * 0.18 * h,
        skirt(1.),
        [0.012, 0.036, 0.049, 0.043, 0.029, 0.009],
        |a, b, r, s| out.push(span(ribbon(a, b).density(0.18), a, b, r * h, s * h)),
    );
    // Send the upper curl out along the arm as a horizontal vortex.
    // Reuse the same five volumes all the way through contact.
    let gust = |v: f32| {
        let orbit =
            spine(p, 0.71) + (radial(spin - 3.65 * v) * 0.253 + Vec3::Y * (v - 0.5) * 0.22) * h;
        let a = spin * 2. - v * 5.7;
        let rim = (p.right * a.cos() + Vec3::Y * a.sin()) * (0.15 - 0.065 * v) * h;
        orbit.lerp(
            p.shoulder[p.stroke.arm].lerp(p.hand[p.stroke.arm], v) + rim,
            p.stroke.reach,
        )
    };
    for i in 0..5 {
        let u = i as f32 * 0.2;
        let (a, b) = (gust(u), gust(u + 0.2));
        let width = |u: f32| (0.023 + 0.056 * (u * PI).sin()) * h;
        out.push(span(ribbon(a, b), a, b, width(u), width(u + 0.2)));
    }
    // A swept-back plume rolls over the head.
    let curl = p.right * (-0.22 + 0.16 * (spin * 0.81).sin()) - p.forward * 0.19;
    bend(
        p.head,
        p.head + (Vec3::Y * 0.2 + curl * 0.45) * h,
        p.head + (curl + Vec3::Y * (0.19 + 0.082 * spin.cos())) * h,
        [0.155, 0.134, 0.063],
        |a, b, r, s| out.push(span(ribbon(a, b), a, b, r * h, s * h)),
    );
    for i in 0..2 {
        let gust = if i == p.stroke.arm { charge } else { 0. };
        let bow = (radial(spin + i as f32 * PI) * 0.16
            + Vec3::Y * (0.13 * (spin + i as f32 * PI).sin()))
            * h;
        bend(
            p.shoulder[i],
            p.elbow[i] + bow,
            p.hand[i],
            [0.101, 0.068, 0.048 + 0.037 * gust, 0.017 + 0.035 * gust],
            |a, b, r, s| out.push(span(ribbon(a, b), a, b, r * h, s * h)),
        );
    }
    let flash = engine::rng::smoothstep(0.28, 0.6, wander(d.seed ^ 0x1f1, d.time * 2.3));
    out.push(span(
        FxVolume::glow(p.chest, 0.1, col(look.core))
            .heat(look.core_heat * (0.48 + 1.8 * flash + charge))
            .flow_scale_m(look.flow_scale_m * d.size * 0.54)
            .flow(Vec3::Y * 0.72)
            .density(0.75)
            .detail(3.0)
            .erosion(0.38)
            .opacity(fade),
        p.waist,
        p.chest + p.forward * 0.09 * h,
        0.039 * h,
        0.116 * h,
    ));
}

/// Spray and mist round the water body (its liquid is [`water`]).
fn water_mist(out: &mut Vec<FxVolume>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    let churn = 0.6 + 0.4 * wander(d.seed ^ 0x2c, d.time * 0.7).abs();
    out.push(span(
        FxVolume::frost(p.base, 0.5)
            .color(col(look.spray))
            .density(0.125 * churn)
            .flow_scale_m(look.flow_scale_m * d.size * 0.7)
            .flow(Vec3::Y * 0.8)
            .turbulence(0.9)
            .erosion(0.85)
            .detail(4.0)
            .opacity(fade),
        p.base,
        p.base + Vec3::Y * 0.22 * h,
        0.34 * h,
        0.2 * h,
    ));
}

/// A pool only exists under a body that stands on the ground.
fn water_pool(look: &BodyLook, p: &Pose, d: &Drive, fade: f32) -> FxLiquid {
    let h = p.height.max(0.3);
    let s = d.seed.wrapping_mul(53);
    let t = d.time;
    let mut pool = Vec::with_capacity(18);
    // The churning pool, a liquid of its own (all white water): flat
    // lenses sliding about under it, and humps that heave up and sink back,
    // each on its own clock.
    for k in 0..4u32 {
        let w = wander3(s.wrapping_add(k * 7), t * 0.6);
        let c = p.base + (p.right * w.x + p.forward * w.z) * 0.2 * h - Vec3::Y * 0.04 * h;
        let dir = (p.right * w.y + p.forward * (1.0 - w.y.abs())).normalize_or_zero();
        let r = 0.07 * h * (1.0 + 0.5 * p.collapse);
        pool.push(LiquidBlob::capsule(
            c - dir * 0.3 * h * (1.0 + p.collapse),
            c + dir * 0.3 * h * (1.0 + p.collapse),
            r,
            r * 0.8,
        ));
    }
    for k in 0..8u32 {
        let clock = t * (0.7 + 0.11 * k as f32) + hash01(s ^ 0x9a, k as i32) * 5.0;
        let n = clock.floor() as i32;
        let life = clock.fract();
        let a = hash01(s ^ 0x9b, n * 8 + k as i32) * 6.283;
        let reach = (0.18 + 0.22 * hash01(s ^ 0x9c, n * 8 + k as i32)) * h;
        let heave = (life * std::f32::consts::PI).sin();
        let at = p.base
            + (p.right * a.cos() + p.forward * a.sin()) * reach
            + Vec3::Y * (heave * 0.06 - 0.03) * h;
        pool.push(LiquidBlob::ball(at, 0.04 * h * (0.4 + 0.6 * heave)));
    }
    // Three sheets of water rush in from different directions, bank
    // around the foot and climb into the waist. The pool is a single
    // refractive surface, including during formation.
    if d.alive && d.time < RISE_S {
        let k = engine::rng::smoothstep(0., RISE_S, d.time);
        let full = look.pose_height(d.size);
        let swell = (PI * k).sin();
        for i in 0..3 {
            let angle = i as f32 * (2. * PI / 3.) + k * 2.4;
            let at = |turn: f32, reach: f32, lift: f32| {
                let (sin, cos) = (angle + turn).sin_cos();
                p.base + ((p.right * cos + p.forward * sin) * reach + Vec3::Y * lift) * full
            };
            let r = full * (0.004 + 0.069 * swell);
            let edge = at(-0.88, 0.81 - 0.6 * k, 0.012);
            let middle = at(-0.36, 0.49 - 0.29 * k, 0.018 + 0.11 * swell);
            let lip = at(0., 0.25 - 0.14 * k, 0.03 + 0.36 * k);
            pool.push(LiquidBlob::capsule(edge, middle, r * 0.4, r));
            pool.push(LiquidBlob::capsule(middle, lip, r, r * 0.64));
        }
    }
    let a = look.absorption;
    FxLiquid {
        blobs: pool,
        blend: 0.07 * h,
        color: col(look.water),
        absorption: Vec3::new(a[0], a[1], a[2]),
        refraction: 0.97,
        ripple: 0.02 * h,
        // Fine: the foam lace is a froth of small cells, not big floes.
        detail: 16.0,
        flow: Vec3::Y * 0.35,
        flow_scale_m: look.flow_scale_m * d.size * 0.65,
        foam: 1.0,
        glow: Vec3::new(0.004, 0.048, 0.086),
        opacity: fade.clamp(0.0, 1.0),
        seed: d.seed ^ 0x9001,
    }
}

/// The water body: a rising column, chest, head and arms, and a
/// few drops thrown off as it moves. At most 24 blobs (Engine's limit).
fn water(
    out: &mut Vec<FxVolume>,
    look: &BodyLook,
    p: &Pose,
    d: &Drive,
    fade: f32,
) -> FxLiquid {
    let h = p.height.max(0.3);
    water_mist(out, look, p, d, fade);
    let froth = FxVolume::frost(p.head, 0.1)
        .color(col(look.spray))
        .flow(Vec3::Y * 0.68)
        .density(0.23)
        .flow_scale_m(look.flow_scale_m * d.size * 0.45)
        .detail(3.2)
        .erosion(0.91)
        .turbulence(1.3)
        .opacity(fade);
    let s = d.seed.wrapping_mul(53);
    let t = d.time;
    let mut blobs = Vec::with_capacity(engine::MAX_LIQUID_BLOBS);
    // The column, thin at the waist, swelling into the chest.
    blobs.push(LiquidBlob::capsule(
        p.base + Vec3::Y * 0.08 * h,
        p.waist,
        0.2 * h,
        0.1 * h,
    ));
    blobs.push(LiquidBlob::capsule(p.waist, p.chest, 0.098 * h, 0.138 * h));
    blobs.push(LiquidBlob::capsule(
        p.shoulder[0],
        p.shoulder[1],
        0.09 * h,
        0.09 * h,
    ));
    // The mass under the face climbs into an overhanging breaker. Wind
    // up by pulling the lip back, then throw it out over the leading edge.
    let surge = p.stroke.reach - 0.5 * p.stroke.gather;
    let sway = 0.07 * (t * 2.65 + hash01(s, 2) * 2. * PI).sin();
    let crown = p.head + (Vec3::Y * 0.231 + p.right * (0.072 + sway) - p.forward * 0.04) * h;
    let lip = p.head
        + (p.right * (0.298 + sway)
            + p.forward * (0.12 + 0.24 * surge)
            + Vec3::Y * (0.036 + 0.065 * wander(s ^ 0xc6, t * 1.3) - surge * 0.105))
            * h;
    blobs.push(LiquidBlob::capsule(
        p.chest - p.forward * 0.075 * h,
        p.head,
        0.15 * h,
        0.122 * h,
    ));
    bend(
        p.head - p.right * 0.06 * h,
        crown + Vec3::Y * 0.065 * h,
        lip,
        [0.13, 0.096, 0.073, 0.018],
        |a, b, r, s| blobs.push(LiquidBlob::capsule(a, b, r * h, s * h)),
    );
    // Wind tears white water off the same curve as the liquid lip.
    bend(
        p.head - p.right * 0.133 * h + Vec3::Y * 0.063 * h,
        crown + Vec3::Y * 0.193 * h,
        lip,
        [0.014, 0.043, 0.051, 0.018],
        |a, b, r, s| out.push(span(froth, a, b, r * h, s * h)),
    );
    // A bow wave bulges along each arm as the swell rolls forward.
    for i in 0..2 {
        let crest = p.stroke.sweep;
        let swell = 0.025 * (1. + (t * 4. - i as f32 * PI).sin());
        bend(
            p.shoulder[i],
            p.elbow[i] + Vec3::Y * (0.09 + 0.135 * crest) * h,
            p.hand[i],
            [
                0.084,
                0.046 + swell + 0.016 * crest,
                0.052 + 0.027 * crest,
                0.038 + 0.026 * p.stroke.reach,
            ],
            |a, b, r, s| blobs.push(LiquidBlob::capsule(a, b, r * h, s * h)),
        );
    }
    // A second current wraps round the column and climbs to the
    // breaking lip. Let the hollow between the two catch the sky.
    let twist = t * 2.2 + hash01(s, 7) * 2. * PI;
    let current = |u: f32| {
        let a = twist - 5.5 * u;
        spine(p, 0.61 * u)
            + (p.right * a.cos() + p.forward * a.sin()) * (0.142 + 0.06 * (1. - u)) * h
    };
    for k in 0..3 {
        let u = k as f32 / 3.;
        blobs.push(LiquidBlob::capsule(
            current(u),
            current(u + 1. / 3.),
            (0.058 - 0.032 * u) * h,
            (0.047 - 0.031 * u) * h,
        ));
    }
    // Water pouring off each forearm into the pool: a thin stream that
    // sways and thins as it falls.
    for i in 0..2 {
        let from = p.hand[i].lerp(p.elbow[i], 0.35) - Vec3::Y * 0.03 * h;
        let drift = (p.right * wander(s ^ (0xd0 + i as u32), t * 1.1)
            + p.forward * wander(s ^ (0xd4 + i as u32), t * 0.9))
            * 0.05
            * h
            - p.velocity * 0.08 * h;
        let free = (p.stroke.gather + p.stroke.reach + p.stroke.sweep).min(1.0);
        let floor = Vec3::new(from.x, p.base.y + 0.02 * h, from.z);
        let end = floor.lerp(from - (Vec3::Y * 0.12 + p.forward * 0.09) * h, free) + drift;
        let mid = from.lerp(end, 0.47) + p.right * (0.022 * h * (t * 5. + i as f32).sin());
        blobs.push(LiquidBlob::capsule(from, mid, 0.03 * h, 0.018 * h));
        blobs.push(LiquidBlob::capsule(mid, end, 0.018 * h, 0.012 * h));
    }
    // A third sheet catches up with the two surging arms. It starts
    // inside the torso, rolls up over them, then breaks at contact.
    let reach = p.stroke.reach;
    let front = |i: usize| p.chest.lerp(p.hand[i], reach);
    let wave = front(0).lerp(front(1), 0.5) + (Vec3::Y * 0.29 + p.forward * 0.22) * h * reach;
    if reach > 0.01 {
        bend(
            front(0),
            wave,
            front(1),
            [0.058, 0.103, 0.087, 0.036],
            |a, b, r, s| {
                blobs.push(LiquidBlob::capsule(a, b, r * h, s * h));
            },
        );
    }
    let lip_offset = (Vec3::Y * 0.056 + p.forward * 0.054) * h;
    bend(
        front(0),
        wave + 2. * lip_offset,
        front(1),
        [0.019, 0.057, 0.051, 0.018],
        |a, b, r, s| {
            out.push(span(froth.opacity(fade * reach), a, b, r * h, s * h));
        },
    );
    // A bead detaches from the crest as it turns over.
    let life = (t * 1.6 + hash01(s, 23)).fract();
    let bead = lip + (p.right * 0.085 + p.forward * 0.048 - Vec3::Y * life * 0.37) * life * h;
    blobs.push(LiquidBlob::ball(bead, (0.026 - 0.02 * life) * h));
    debug_assert!(blobs.len() <= engine::MAX_LIQUID_BLOBS);
    let a = look.absorption;
    FxLiquid {
        blobs,
        blend: 0.065 * h,
        color: col(look.water),
        absorption: Vec3::new(a[0], a[1], a[2]),
        // Less than real water: full bending turns the meadow behind into
        // dark green camouflage on it; this keeps it reading as clear water.
        refraction: 0.97,
        // Fine ripples: big swells mirror the meadow in green blotches.
        ripple: 0.018 * h,
        detail: 9.5,
        flow: Vec3::new(0.08, 0.28, 0.05) * d.size.sqrt(),
        flow_scale_m: look.flow_scale_m * d.size,
        foam: (look.foam * (1.0 + 0.6 * p.collapse)).min(1.0),
        // A faint light of its own, so its depths stay aqua, not murky.
        glow: Vec3::new(0.004, 0.048, 0.086),
        opacity: fade.clamp(0.0, 1.0),
        seed: d.seed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(t: f32) -> Drive {
        Drive {
            feet: Vec3::new(3.0, 0.0, 4.0),
            yaw_deg: 30.0,
            size: 1.0,
            alive: true,
            strike_s: None,
            hit_s: 0.5,
            time: t,
            dt: 1.0 / 60.0,
            seed: 5,
        }
    }

    #[test]
    fn elemental_height_is_independent_of_the_source_and_other_pets_keep_their_scale() {
        let path =
            solvane_base::repo::data().join("looks/summons.json");
        let looks = Summons::load(&path).unwrap();
        for reference in looks.bodies.values().map(|b| b.height_m).chain([2.12]) {
            for (level, height) in [(1, 1.2), (25, 1.2 + 1.2 * 24. / 49.), (50, 2.4)] {
                let scale = looks.scale_at(level, true, reference);
                assert!((scale * reference - height).abs() < 1e-5);
                assert_eq!(
                    looks.scale_at(level, false, reference),
                    looks.size.at(level)
                );
            }
        }
    }

    #[test]
    fn earth_heaves_once_at_contact_and_leaves_no_emitter_running() {
        let path =
            solvane_base::repo::data().join("looks/summons.json");
        let looks = Summons::load(&path).unwrap();
        let mut world = World::new();
        let mut earth = EarthFx::default();
        for contact in [false, true, false] {
            earth
                .update(&mut world, &looks.earth, Vec3::ZERO, 1.2, contact, 0.016)
                .unwrap();
        }
        assert_eq!(earth.pulse, 2);
        assert_eq!(world.particles_mut().running(), 0);
    }

    #[test]
    fn element_bodies_load_and_their_motion_never_repeats() {
        let path =
            solvane_base::repo::data().join("looks/summons.json");
        let file = Summons::load(&path).unwrap();
        assert_eq!(file.size.at(1), 1.0);
        assert!((file.size.at(50) - 2.0).abs() < 1e-5);
        for e in ["fire", "air", "water"] {
            assert!(file.bodies[e].height_m > 1.0, "{e} has a height");
            assert!(file.bodies[e].flow_scale_m > 0.0, "{e} has moving detail");
        }
        // Over a minute the hands never come back to the same place and
        // speed together (a loop would): sample the figure each half second.
        let mut fig = Figure::default();
        let mut seen: Vec<(Vec3, Vec3)> = Vec::new();
        let mut t = 0.0;
        for step in 0..3600 {
            let p = fig.pose(&drive(t), 2.0, 0.0, Element::Fire);
            if step % 30 == 0 && step > 120 {
                let key = (p.hand[0], p.hand[1]);
                assert!(
                    seen.iter()
                        .all(|(a, b)| a.distance(key.0) + b.distance(key.1) > 0.004),
                    "the arms returned to an earlier pose at {t:.1} s"
                );
                seen.push(key);
            }
            // Head above chest above waist, all off the ground.
            assert!(p.head.y > p.chest.y && p.chest.y > p.waist.y && p.waist.y > 0.2);
            t += 1.0 / 60.0;
        }
    }

    #[test]
    fn each_stroke_lands_once_on_the_combat_clock() {
        for element in [Element::Water, Element::Fire, Element::Air] {
            for hz in [24, 30, 60, 120] {
                let mut fig = Figure::default();
                let mut first_arm = None;
                for hit_s in [0.45, 0.31] {
                    let mut contacts = 0;
                    for i in 0..=(hit_s * 2.2 * hz as f32).floor() as i32 {
                        let t = i as f32 / hz as f32;
                        let mut d = drive(t);
                        d.dt = 1. / hz as f32;
                        d.hit_s = hit_s;
                        d.strike_s = Some(t);
                        let p = fig.pose(&d, 2., 0., element);
                        let st = p.stroke;
                        if st.contact {
                            contacts += 1;
                            assert!(t >= hit_s && t - hit_s < d.dt);
                            if let Some(first) = first_arm {
                                assert_ne!(st.arm, first);
                            }
                            first_arm = Some(st.arm);
                            for j in 0..2 {
                                let forward = (p.hand[j] - p.shoulder[j]).dot(p.forward);
                                assert_eq!(
                                    forward > 0.58 * p.height,
                                    element == Element::Water || st.arm == j,
                                    "{element:?} at {hz} Hz"
                                );
                            }
                            // Repeating a frame must not emit a second burst.
                            assert!(!fig.stroke(&d, element).contact);
                        }
                    }
                    assert_eq!(contacts, 1);
                }
            }
        }
    }

    #[test]
    fn persistent_spray_and_dust_scale_with_the_caster_during_the_rise() {
        let path =
            solvane_base::repo::data().join("looks/summons.json");
        let looks = Summons::load(&path).unwrap();
        for look in looks.bodies.values() {
            // Keep the anchors identical to isolate emitter profiles from motion.
            let profiles = |height, level| {
                let pose = Pose {
                    height,
                    ..Pose::default()
                };
                let mut d = drive(0.);
                d.size = looks.scale_at(level, true, look.height_m);
                particle_layers(look, &pose, &d)
                    .into_iter()
                    .map(|(e, _)| e)
                    .collect::<Vec<_>>()
            };
            let rising = profiles(0.25, 1);
            assert_eq!(rising, profiles(look.height_m, 1));
            assert_ne!(rising, profiles(0.25, 50));
        }
    }

    #[test]
    fn orbiting_elements_have_no_pool_or_marks_even_when_they_reappear() {
        let data = solvane_base::repo::data();
        let looks = Summons::load(&data.join("looks/summons.json")).unwrap();
        let creatures = crate::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let rules = solvane_rules::test_rules();
        let mut world = World::new();
        let mut seen = 0;
        for spell in rules.classes.keys().flat_map(|c| rules.class_spells(c)) {
            for s in &spell.effects.statuses {
                let Some(solvane_rules::data::Pastime::Orbit { creature, scale, .. }) = s.pastime.as_deref() else { continue };
                let id = &creatures.models_of(creature).unwrap()[0];
                let Some(kind) = &creatures.models[id].figure else { continue };
                let look = &looks.bodies[kind];
                let mut body = ElementBody::aloft();
                for t in [0.0, 0.1, 0.4, 1.0, 2.0, 3.0, 0.0] {
                    let mut d = drive(t);
                    d.size = *scale;
                    d.dt = if t == 0.0 { 0.0 } else { 0.4 };
                    body.update(&mut world, look, &d).unwrap();
                    assert!(body.pool.is_none() && body.marks == 0);
                    assert_eq!(body.liquid.is_some(), look.element == Element::Water);
                    if t == 3.0 {
                        body.reset(&mut world);
                    }
                }
                body.remove(&mut world);
                assert!(world.fx_volumes().is_empty() && world.fx_liquids().is_empty());
                seen += 1;
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn effects_stay_bounded_from_rise_through_strike_and_removal() {
        let path =
            solvane_base::repo::data().join("looks/summons.json");
        let looks = Summons::load(&path).unwrap();
        let mut world = World::new();
        for look in looks.bodies.values() {
            let mut body = ElementBody::default();
            for frame in 0..42 {
                let t = frame as f32 * 0.1;
                let mut d = drive(t);
                d.dt = 0.1;
                d.seed = u32::MAX;
                d.size = looks.scale_at(if frame < 5 { 1 } else { 50 }, true, look.height_m);
                d.feet.x += if frame < 12 { t * 4. } else { -21. };
                d.strike_s = (12..23).contains(&frame).then_some(t - 1.2);
                d.alive = frame < 23;
                body.update(&mut world, look, &d).unwrap();
                if let Some(p) = body.pose() {
                    assert!(p
                        .hand
                        .iter()
                        .all(|hand| hand.distance(p.base) < look.height_m * d.size * 2.));
                }
                assert!(world.particles_mut().running() <= 6);
                assert!(world.fx_volumes().len() <= 40);
                assert!(world.fx_liquids().len() <= 2);
                for v in &body.volume_scratch {
                    v.validate().unwrap();
                }
            }
            assert!(world.fx_volumes().is_empty());
            assert!(world.fx_liquids().is_empty());
            assert!(world.fx_lines().is_empty());
            assert_eq!(world.particles_mut().running(), 0);
            assert!(body.pose().is_none());
        }
    }
}
