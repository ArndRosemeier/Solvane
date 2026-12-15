//! Bodies made of their element: the fire, air and water summons.
//!
//! None of them has legs or plays a clip. Each rises out of its element on
//! the ground (a burning column, a thin funnel of wind, a churning pool) and
//! glides where the game moves it. Its spine, head and arms are a small
//! figure of springs ([`Figure`]) chasing a pose that wanders by noise at
//! unrelated rates, so the motion never repeats: it leans into its travel,
//! overshoots when it stops, its arms trail and flail, a strike flings one
//! arm at the foe. The figure's joints carry the element:
//! - fire: Engine effect volumes of flame round a white-hot core, smoke and
//!   haze above, a flickering light and rising embers;
//! - air: cloud and dust volumes spun by a turning flow, a faint lightning
//!   core, leaves caught in a vortex round it;
//! - water: one Engine liquid shape of blobs on the joints, foam and spray
//!   at its base, drops falling from its arms.
//!
//! Looks (colours, sizes) are data: `data/looks/summons.json`.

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
    /// Standing height at caster level 1 (metres).
    pub height_m: f32,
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
    /// How a summon grows with its caster's level.
    pub size: SummonSize,
    /// The bodies made of their element, by `figure` name.
    pub bodies: BTreeMap<String, BodyLook>,
}

/// A summon's scale at caster level 1 and at level 50; a straight line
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
    pub fn load(path: &std::path::Path) -> EngineResult<Self> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            EngineError::InvalidValue(format!("cannot read {}: {e}", path.display()))
        })?;
        serde_json::from_str(&text)
            .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))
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
    let u = f * f * (3.0 - 2.0 * f);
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
    /// Which arm the current strike uses (changes per strike).
    striking: usize,
    strike_seen: bool,
    strikes: u32,
}

impl Figure {
    fn pose(&mut self, d: &Drive, height: f32, collapse: f32) -> Pose {
        let s = d.seed.wrapping_mul(97);
        let t = d.time;
        let dt = d.dt.max(1e-4);
        if let Some(last) = self.last_feet {
            let v = (d.feet - last) / dt;
            let v = Vec3::new(v.x, 0.0, v.z);
            let v = if v.length() > 20.0 { Vec3::ZERO } else { v };
            self.velocity += (v - self.velocity) * (1.0 - (-6.0 * dt).exp());
        }
        self.last_feet = Some(d.feet);
        let yaw = d.yaw_deg.to_radians();
        let fwd = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let right = Vec3::new(fwd.z, 0.0, -fwd.x);
        let up = Vec3::Y;
        let h = height;
        // Local offsets (right, up, forward) to world.
        let at = |o: Vec3| d.feet + right * o.x + up * o.y + fwd * o.z;
        // A strike: wind up, fling, recover. Alternate arms, sometimes both.
        let strike = d.strike_s.map(|st| {
            if !self.strike_seen {
                self.strike_seen = true;
                self.strikes = self.strikes.wrapping_add(1);
                self.striking = (hash01(s ^ self.strikes, 3) * 2.0) as usize % 2;
            }
            let total = (d.hit_s * 2.2).max(0.4);
            (st / total).clamp(0.0, 1.0)
        });
        if strike.is_none() {
            self.strike_seen = false;
        }
        let k = strike.unwrap_or(0.0);
        let hit = d.hit_s / (d.hit_s * 2.2).max(0.4);
        // Pulled back before the blow, thrown out at it, eased home after.
        let fling = if k <= 0.0 {
            0.0
        } else if k < hit {
            -0.35 * (k / hit * PI).sin()
        } else {
            ((k - hit) / (1.0 - hit) * PI).sin().max(0.0) + if k < hit + 0.08 { 0.6 } else { 0.0 }
        }
        .clamp(-0.4, 1.0);
        let lunge = fling.max(0.0);
        // Leaning into its travel; restless all the time.
        let vl = Vec3::new(self.velocity.dot(right), 0.0, self.velocity.dot(fwd));
        let lean = (vl * 0.07).clamp(Vec3::splat(-0.3), Vec3::splat(0.3));
        let unrest = 1.0 + 0.6 * (wander(s ^ 7, t * 0.11) * 0.5 + 0.5);
        let chest_t = at(Vec3::new(
            wander(s, t * 0.37) * 0.07 * h * unrest + lean.x * h,
            0.70 * h + wander(s + 1, t * 0.53) * 0.035 * h,
            wander(s + 2, t * 0.31) * 0.06 * h * unrest + lean.z * h + lunge * 0.14 * h,
        ));
        let chest = self.chest.step(chest_t, 34.0, 7.5, dt);
        let head_t = chest
            + up * (0.22 * h)
            + right * (wander(s + 3, t * 0.61) * 0.05 * h)
            + fwd * (0.04 * h + wander(s + 4, t * 0.47) * 0.035 * h + lunge * 0.06 * h);
        let head = self.head.step(head_t, 52.0, 8.0, dt);
        let waist = d.feet.lerp(chest, 0.55)
            + right * (wander(s + 5, t * 0.43) * 0.05 * h)
            + fwd * (wander(s + 6, t * 0.39) * 0.04 * h);
        let mut shoulder = [Vec3::ZERO; 2];
        let mut elbow = [Vec3::ZERO; 2];
        let mut hand = [Vec3::ZERO; 2];
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            shoulder[i] = chest + right * (side * 0.22 * h) + up * (0.07 * h);
            let w = wander3(s + 20 + i as u32 * 13, t * (0.55 + 0.17 * i as f32));
            let rest = shoulder[i]
                + right * (side * (0.1 + w.x.abs() * 0.1) * h)
                + up * ((-0.36 + w.y * 0.16) * h)
                + fwd * ((0.15 + w.z * 0.12) * h)
                // Trailing behind when it moves.
                - self.velocity * 0.05 * h;
            let mut target = rest;
            if strike.is_some() && i == self.striking {
                let reach = shoulder[i] + fwd * (0.78 * h) + up * (0.04 * h);
                let back = shoulder[i] - fwd * (0.18 * h) + up * (0.12 * h);
                target = if fling < 0.0 {
                    rest.lerp(back, -fling / 0.4)
                } else {
                    rest.lerp(reach, fling)
                };
            }
            // Arms are loose: a soft spring that overshoots and flails.
            let (k_hand, damp) = if strike.is_some() && i == self.striking {
                (90.0, 9.0)
            } else {
                (22.0, 4.2)
            };
            hand[i] = self.hands[i].step(target, k_hand, damp, dt);
            let mid = shoulder[i].lerp(hand[i], 0.5) + right * (side * 0.07 * h)
                - up * (0.02 * h)
                - fwd * (0.06 * h)
                + wander3(s + 40 + i as u32, t * 0.8) * 0.03 * h;
            elbow[i] = self.elbows[i].step(mid, 60.0, 9.0, dt);
        }
        // Falling apart: down and out.
        let c = collapse;
        let squash = |p: Vec3| {
            let o = p - d.feet;
            let flat = Vec3::new(o.x, 0.0, o.z) * (1.0 + c * 0.7);
            d.feet + flat + up * (o.y * (1.0 - c * 0.88))
        };
        Pose {
            base: d.feet,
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
    figure: Figure,
    volumes: Vec<FxVolumeId>,
    liquid: Option<FxLiquidId>,
    /// Water's churning pool: its own liquid, all white water.
    pool: Option<FxLiquidId>,
    lamp: Option<engine::lamps::LampId>,
    emitters: Vec<(EmitterId, At)>,
    /// Lines of light and wind: the air body's streaks and lightning.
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
    /// The last pose drawn (for labels and effects).
    pub fn pose(&self) -> Option<&Pose> {
        self.pose.as_ref()
    }

    /// Moves and redraws the body. A body far from the camera is taken out
    /// (it rises again when it comes near).
    pub fn update(&mut self, world: &mut World, look: &BodyLook, d: &Drive) -> EngineResult<()> {
        let near = world.camera().eye().distance(d.feet) < NEAR_M;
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
        let height = look.height_m * d.size;
        let pose = self.figure.pose(d, height, collapse);
        let fade = (1.0 - self.fall).clamp(0.0, 1.0) * rise.max(0.15);
        let mut vols = Vec::new();
        match look.element {
            Element::Fire => fire(&mut vols, look, &pose, d, fade),
            Element::Air => air(&mut vols, look, &pose, d, fade),
            Element::Water => water_mist(&mut vols, look, &pose, d, fade),
        }
        eyes(&mut vols, look, &pose, d, fade);
        self.set_volumes(world, &vols, d.seed)?;
        let mut lines = Vec::new();
        swirl_lines(&mut lines, look, &pose, d, fade);
        self.set_lines(world, lines)?;
        if look.element == Element::Water {
            let (liquid, pool) = water(look, &pose, d, fade);
            for (slot, shape) in [(&mut self.liquid, liquid), (&mut self.pool, pool)] {
                match slot.and_then(|id| world.fx_liquids_mut().get_mut(id)) {
                    Some(l) => *l = shape,
                    None => *slot = Some(world.fx_liquids_mut().spawn(shape)?),
                }
            }
        }
        if d.alive && rise > 0.6 {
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
        let lamp = Lamp::point(
            pose.chest,
            col(look.light),
            look.light_intensity * d.size * flicker * fade,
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
        if !d.alive {
            if !self.emitters.is_empty() {
                let ids: Vec<EmitterId> = self.emitters.iter().map(|(id, _)| *id).collect();
                world.particles_mut().stop_all(&ids);
                self.emitters.clear();
            }
            return Ok(());
        }
        if self.emitters.is_empty() {
            for (k, (e, at)) in particle_layers(look, pose, d).into_iter().enumerate() {
                let e = e.with_seed(d.seed.wrapping_mul(13).wrapping_add(k as u32 * 101));
                self.emitters.push((world.particles_mut().start(e)?, at));
            }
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
                At::Joint(j) => joint(pose, j),
                At::Eye(side) => {
                    let h = pose.height;
                    pose.head
                        + pose.forward * (0.18 * h)
                        + pose.right * (side as f32 * 2.0 - 1.0) * 0.055 * h
                        + Vec3::Y * 0.01 * h
                }
                At::Loose if pick > 0.35 => pose.hand[0],
                At::Loose if pick < -0.35 => pose.hand[1],
                At::Loose => pose.chest,
            };
            world.particles_mut().set_emitter_position(id, p)?;
        }
        Ok(())
    }

    /// Takes everything out of the world.
    pub fn remove(&mut self, world: &mut World) {
        for id in self.volumes.drain(..) {
            world.fx_volumes_mut().remove(id);
        }
        for id in [self.liquid.take(), self.pool.take()].into_iter().flatten() {
            world.fx_liquids_mut().remove(id);
        }
        if let Some(id) = self.lamp.take() {
            world.remove_lamp(id);
        }
        if !self.emitters.is_empty() {
            let ids: Vec<EmitterId> = self.emitters.iter().map(|(id, _)| *id).collect();
            world.particles_mut().stop_all(&ids);
            self.emitters.clear();
        }
        for id in self.lines.drain(..) {
            world.fx_lines_mut().remove(id);
        }
    }
}

/// Whether the spiral streaks are drawn (off: they looked like wire).
const SWIRL_STRANDS: bool = false;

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

/// How far from the spine the swirl runs at `u` (share of the height).
fn girth(element: Element, u: f32) -> f32 {
    match element {
        // Fire: a burning patch, a column, broad shoulders.
        Element::Fire => {
            0.34 - 0.2 * engine::rng::smoothstep(0.0, 0.3, u)
                + 0.12 * (1.0 - ((u - 0.65) * 4.0).powi(2)).max(0.0)
        }
        // Air: a thin funnel widening into the body.
        Element::Air => {
            0.38 - 0.33 * engine::rng::smoothstep(0.0, 0.22, u)
                + 0.2 * engine::rng::smoothstep(0.2, 0.62, u)
        }
        // Water: a wide pool, a column, the chest.
        Element::Water => {
            0.36 - 0.24 * engine::rng::smoothstep(0.0, 0.25, u)
                + 0.1 * engine::rng::smoothstep(0.35, 0.65, u)
        }
    }
}

/// Streaks spiralling round the body: ribbons of flame, lines of wind,
/// threads of water. Each strand rises on its own clock and turns at a
/// wandering rate, so the swirl never repeats. Air also crackles with
/// lightning now and then.
fn swirl_lines(out: &mut Vec<FxLine>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    let (color, glow, width, opacity, strands) = match look.element {
        Element::Fire => (col(look.flame), look.heat * 0.12, 0.007, 0.7, 12u32),
        Element::Air => (col(look.cloud), 0.9, 0.005, 0.5, 18),
        Element::Water => (col(look.spray), 0.7, 0.004, 0.45, 12),
    };
    let s = d.seed.wrapping_mul(71);
    // The strands read as wire coils (Arnd, 2026-12-15): kept for later
    // trials, drawn for none of the bodies now.
    let strands = if SWIRL_STRANDS { strands } else { 0 };
    for k in 0..strands {
        let clock = d.time * (0.35 + 0.09 * hash01(s, k as i32 * 3)) + hash01(s, k as i32) * 5.0;
        let life = clock.fract();
        let n = clock.floor() as i32;
        // Each life starts somewhere new along the body and climbs.
        let u0 = hash01(s ^ k, n) * 0.6 + life * 0.35;
        let span_u = 0.06 + 0.12 * hash01(s ^ 0x5a, n + k as i32);
        let arc = 0.3 + 0.35 * hash01(s ^ 0x5b, n + k as i32);
        let dir = if hash01(s ^ 0x77, k as i32) > 0.5 {
            1.0
        } else {
            -1.0
        };
        let turn = d.time * (2.2 + 0.9 * wander(s ^ (0x400 + k), d.time * 0.25)) * dir
            + hash01(s ^ 0x99, n + 7 * k as i32) * 6.283;
        let env = engine::rng::smoothstep(0.0, 0.2, life)
            * (1.0 - engine::rng::smoothstep(0.7, 1.0, life));
        let pts: Vec<Vec3> = (0..14)
            .map(|i| {
                let f = i as f32 / 13.0;
                let u = (u0 + span_u * f).min(1.0);
                let a = turn + f * 6.283 * arc * dir;
                let rad = girth(look.element, u)
                    * h
                    * (1.0 + 0.25 * wander(s ^ (0x500 + k), d.time * 0.6 + f * 2.0));
                spine(p, u) + (p.right * a.cos() + p.forward * a.sin()) * rad
                    - p.velocity * 0.06 * h * u
            })
            .collect();
        out.push(
            FxLine::open(pts, color)
                .width(width * h * (0.6 + 0.8 * hash01(s ^ 0x31, n + k as i32)))
                .glow(glow)
                .opacity(fade * env * opacity),
        );
    }
    if look.element == Element::Air {
        // Lightning in the cloud: on at uneven moments, a new bolt each flicker.
        let flash = wander(d.seed ^ 0x1f1, d.time * 2.3);
        if flash > 0.05 {
            let n = (d.time * 14.0) as i32;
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

/// Which part of the body a particle layer rides.
#[derive(Clone, Copy, Debug)]
enum At {
    Base,
    Low,
    Chest,
    Hand(usize),
    /// One of the body's points (`joint`).
    Joint(usize),
    /// An eye (0 left, 1 right).
    Eye(usize),
    /// Hands or chest, wandering.
    Loose,
}

/// The points a particle body is spun round: spine, shoulders, arms, the
/// middles between them. With its girth there (share of the height).
const JOINTS: usize = 15;
fn joint(p: &Pose, j: usize) -> Vec3 {
    match j {
        0 => spine(p, 0.06),
        1 => spine(p, 0.2),
        2 => p.waist,
        3 => p.waist.lerp(p.chest, 0.5),
        4 => p.chest,
        5 => p.head,
        6 => p.shoulder[0],
        7 => p.shoulder[1],
        8 => p.shoulder[0].lerp(p.elbow[0], 0.5),
        9 => p.shoulder[1].lerp(p.elbow[1], 0.5),
        10 => p.elbow[0],
        11 => p.elbow[1],
        12 => p.elbow[0].lerp(p.hand[0], 0.6),
        13 => p.elbow[1].lerp(p.hand[1], 0.6),
        _ => p.head + Vec3::Y * 0.07 * p.height,
    }
}
fn joint_girth(j: usize) -> f32 {
    [
        0.2, 0.13, 0.11, 0.14, 0.16, 0.09, 0.08, 0.08, 0.065, 0.065, 0.055, 0.055, 0.045, 0.045,
        0.06,
    ][j]
}

/// The body itself, drawn again in particles: one emitter on each of its
/// points, short-lived sprites the size of the body there, carried off by
/// its flow and spun about the point. The body moves on and leaves them,
/// so its edges stream and boil instead of standing as a shape.
fn body_particles(look: &BodyLook, pose: &Pose, d: &Drive) -> Vec<(ParticleEmitter, At)> {
    use engine::particles::ParticleMask;
    let h = pose.height.max(0.5);
    let z = d.size;
    // Not on the head itself (5) or above it (14): the face must read.
    (0..JOINTS)
        // Fire's body is its flame volumes: sprites on top only wash it out.
        .filter(|_| look.element != Element::Fire)
        .filter(|&j| j != 5 && j != 14)
        .map(|j| {
            let g = joint_girth(j);
            let at = joint(pose, j);
            let e = ParticleEmitter::new(at)
                .with_shape(ParticleShape::Sphere)
                .with_spread(Vec3::splat(g * 0.8 * h))
                .with_force(ParticleForce::Vortex {
                    axis: Vec3::Y,
                    strength: 6.0 + 4.0 * hash01(d.seed ^ 0x6a, j as i32),
                })
                .with_size(g * 1.3 * h)
                .with_size_variation(0.4)
                .with_spin(3.0)
                .with_rate((40.0 + 400.0 * g) * z);
            let e = match look.element {
                Element::Fire => e
                    .with_spread(Vec3::splat(g * 1.0 * h))
                    .with_size(g * 1.6 * h)
                    .with_rate((5.0 + 70.0 * g) * z)
                    .with_silhouette(ParticleSilhouette::Fire)
                    // Alpha, not additive: overlapping licks stay orange
                    // and opaque instead of adding up to a white haze.
                    .with_blend(ParticleBlend::Alpha)
                    .with_velocity(Vec3::Y * 1.3 * z.sqrt())
                    .with_velocity_jitter(Vec3::new(0.9, 0.5, 0.9))
                    .with_turbulence(1.6)
                    .with_lifetime(0.55)
                    .with_color(col(look.flame))
                    .with_secondary_color(col(look.embers))
                    .with_emissive_intensity(look.heat * 0.3)
                    .with_size_over_life(SizeOverLife::GrowThenFade),
                // Streaks of wind: soft specks drawn out along their speed
                // as the vortex whips them round, so the body is motion.
                Element::Air => e
                    // Engine stretches only the streak sprite along its speed.
                    .with_silhouette(ParticleSilhouette::SparkStreak)
                    .with_blend(ParticleBlend::Alpha)
                    .with_size(g * 0.6 * h)
                    .with_force(ParticleForce::Vortex {
                        axis: Vec3::Y,
                        strength: 90.0 + 30.0 * hash01(d.seed ^ 0x6b, j as i32),
                    })
                    // Round, not up: the vortex gives them their speed.
                    .with_velocity(Vec3::Y * 0.15)
                    .with_velocity_jitter(Vec3::new(0.3, 0.1, 0.3))
                    .with_velocity_stretch(0.025)
                    .with_turbulence(0.6)
                    .with_drag(0.9)
                    .with_lifetime(0.35)
                    .with_rate((30.0 + 300.0 * g) * z)
                    .with_lighting(0.4)
                    .with_emissive_intensity(0.7)
                    .with_color(col(look.cloud))
                    .with_secondary_color(col(look.cloud))
                    .with_size_over_life(SizeOverLife::FadeInOut),
                Element::Water => e
                    .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Droplet))
                    .with_blend(ParticleBlend::Alpha)
                    .with_size(0.025)
                    .with_rate((10.0 + 60.0 * g) * z)
                    .with_velocity(Vec3::Y * -0.3)
                    .with_velocity_jitter(Vec3::splat(0.3))
                    .with_acceleration(Vec3::Y * -6.0)
                    .with_lifetime(0.7)
                    .with_lighting(1.0)
                    .with_color(col(look.drops))
                    .with_secondary_color(col(look.drops))
                    .with_velocity_stretch(0.6),
            };
            (e, At::Joint(j))
        })
        .collect()
}

/// The particle layers over a body's volumes: what makes it seethe.
fn particle_layers(look: &BodyLook, pose: &Pose, d: &Drive) -> Vec<(ParticleEmitter, At)> {
    use engine::particles::ParticleMask;
    let h = pose.height.max(0.5);
    let z = d.size;
    let mut layers = body_particles(look, pose, d);
    // The eyes: a steady stream of tiny short-lived glows, so they burn
    // bright through flame, mist or water.
    for side in 0..2 {
        layers.push((
            ParticleEmitter::new(pose.head)
                .with_silhouette(ParticleSilhouette::SoftOrb)
                .with_blend(ParticleBlend::Additive)
                .with_spread(Vec3::splat(0.004 * h))
                .with_velocity_jitter(Vec3::splat(0.02))
                .with_lifetime(0.12)
                .with_rate(90.0)
                .with_size(0.045 * h)
                .with_size_variation(0.2)
                .with_color(col(look.eyes))
                .with_secondary_color(col(look.eyes))
                .with_emissive_intensity(look.eyes_heat * 0.08)
                .with_size_over_life(SizeOverLife::FadeInOut),
            At::Eye(side),
        ));
    }
    layers.extend(match look.element {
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
                    .with_size(0.03 * h)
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
            // Sparks that streak off when it moves or strikes.
            (
                ParticleEmitter::new(pose.chest)
                    .with_silhouette(ParticleSilhouette::SparkStreak)
                    .with_blend(ParticleBlend::Additive)
                    .with_shape(ParticleShape::Sphere)
                    .with_spread(Vec3::splat(0.08 * h))
                    .with_velocity(Vec3::Y * 2.5)
                    .with_velocity_jitter(Vec3::new(2.2, 1.5, 2.2))
                    .with_acceleration(Vec3::Y * -2.0)
                    .with_lifetime(0.7)
                    .with_rate(18.0 * z)
                    .with_size(0.015)
                    .with_velocity_stretch(0.12)
                    .with_color(col(look.embers))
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
                        .with_spread(Vec3::new(0.5, 0.55, 0.5) * h)
                        .with_velocity(Vec3::Y * 0.9)
                        .with_velocity_jitter(Vec3::new(0.8, 0.8, 0.8))
                        .with_force(spin(12.0))
                        .with_turbulence(1.6)
                        .with_lifetime(2.4)
                        .with_rate(90.0 * z)
                        .with_size(0.07)
                        .with_size_variation(0.6)
                        .with_spin(5.0)
                        .with_lighting(0.7)
                        .with_color(col(look.debris))
                        .with_secondary_color(col(look.debris)),
                    At::Low,
                ),
                // Dust streaks spun flat round its foot: the whirl on the ground.
                (
                    ParticleEmitter::new(pose.base)
                        .with_silhouette(ParticleSilhouette::SparkStreak)
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Ring)
                        .with_spread(Vec3::new(0.38, 0.02, 0.38) * h)
                        .with_velocity(Vec3::Y * 0.15)
                        .with_velocity_jitter(Vec3::new(0.4, 0.05, 0.4))
                        .with_force(spin(55.0))
                        .with_lifetime(0.9)
                        .with_rate(260.0 * z)
                        .with_size(0.03 * h)
                        .with_size_variation(0.5)
                        .with_velocity_stretch(0.07)
                        .with_lighting(0.8)
                        .with_color(col(look.dust))
                        .with_secondary_color(col(look.dust))
                        .with_size_over_life(SizeOverLife::FadeInOut),
                    At::Base,
                ),
                // Dust whipped up off the ground in a ring.
                (
                    ParticleEmitter::new(pose.base)
                        .with_silhouette(ParticleSilhouette::Puff)
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Ring)
                        .with_spread(Vec3::new(0.4, 0.03, 0.4) * h)
                        .with_velocity(Vec3::Y * 0.6)
                        .with_velocity_jitter(Vec3::new(0.6, 0.3, 0.6))
                        .with_force(spin(8.0))
                        .with_turbulence(1.2)
                        .with_lifetime(1.8)
                        .with_rate(18.0 * z)
                        .with_size(0.08 * h)
                        .with_size_variation(0.5)
                        .with_lighting(1.0)
                        .with_color(col(look.dust))
                        .with_secondary_color(col(look.dust))
                        .with_size_over_life(SizeOverLife::Expand),
                    At::Base,
                ),
                // Wisps of mist spun round its body, stretched by their speed.
                (
                    ParticleEmitter::new(pose.chest)
                        .with_silhouette(ParticleSilhouette::SparkStreak)
                        .with_blend(ParticleBlend::Alpha)
                        .with_shape(ParticleShape::Sphere)
                        .with_spread(Vec3::new(0.32, 0.45, 0.32) * h)
                        .with_velocity(Vec3::Y * 0.2)
                        .with_velocity_jitter(Vec3::new(0.3, 0.1, 0.3))
                        .with_force(spin(80.0))
                        .with_turbulence(1.0)
                        .with_drag(0.9)
                        .with_lifetime(0.4)
                        .with_rate(80.0 * z)
                        .with_size(0.035 * h)
                        .with_size_variation(0.5)
                        .with_velocity_stretch(0.03)
                        .with_lighting(0.4)
                        .with_emissive_intensity(0.7)
                        .with_color(col(look.cloud))
                        .with_secondary_color(col(look.cloud))
                        .with_size_over_life(SizeOverLife::FadeInOut),
                    At::Chest,
                ),
                // Mist streaming off the hands.
                (
                    ParticleEmitter::new(pose.hand[0])
                        .with_silhouette(ParticleSilhouette::SparkStreak)
                        .with_velocity_stretch(0.05)
                        .with_emissive_intensity(0.6)
                        .with_blend(ParticleBlend::Alpha)
                        .with_spread(Vec3::splat(0.05 * h))
                        .with_velocity_jitter(Vec3::new(0.8, 0.8, 0.8))
                        .with_turbulence(1.4)
                        .with_lifetime(0.9)
                        .with_rate(50.0 * z)
                        .with_size(0.03 * h)
                        .with_lighting(0.4)
                        .with_color(col(look.cloud))
                        .with_secondary_color(col(look.cloud))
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
                        .with_size(0.06 * h)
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
                        .with_rate(420.0 * z)
                        .with_size(0.022 * h)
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
                        .with_rate(220.0 * z)
                        .with_size(0.12 * h)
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
    });
    layers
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
    let mid = root + reach * 0.5 + (side * w(0, 2.7) + other * w(1, 2.2)) * 0.18 * len;
    let tip = root + reach + (side * w(2, 4.1) + other * w(3, 3.6)) * 0.35 * len;
    out.push(span(flame, root, mid, r0, r0 * 0.62));
    // Thin at the tip, so the cooled edge shows as a dim red lick, not a crust.
    out.push(span(
        flame.erosion(0.86).density(flame.density * 0.4),
        mid,
        tip,
        r0 * 0.62,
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

fn eyes(out: &mut Vec<FxVolume>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    // Just in front of the body's surface, so neither flame nor water hides them.
    let face = p.head + p.forward * (0.17 * h);
    // A slow blink-like dimming now and then, never on a beat.
    let lid = (0.75 + 0.25 * wander(d.seed ^ 0xe1e, d.time * 0.9)).clamp(0.4, 1.0);
    for side in [-1.0f32, 1.0] {
        let at = face + p.right * (side * 0.055 * h) + Vec3::Y * (0.01 * h);
        // Water and wind have no dark face to set the eyes off: a halo.
        if look.element != Element::Fire {
            out.push(ball(
                FxVolume::glow(at, 0.05, col(look.eyes))
                    .heat(look.eyes_heat * 0.15 * lid)
                    .density(0.8)
                    .detail(1.5)
                    .erosion(0.4)
                    .opacity(fade),
                at,
                0.05 * h,
            ));
        }
        // A hot core, small: the eyes are slits in the dark face, not lamps.
        out.push(ball(
            FxVolume::glow(at, 0.02, col(look.eyes))
                .heat(look.eyes_heat * lid)
                .density(1.4)
                .detail(1.5)
                .erosion(0.1)
                .opacity(fade),
            at,
            0.03 * h,
        ));
    }
}

fn fire(out: &mut Vec<FxVolume>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    // Flames rise and stream back from its travel.
    let flow = Vec3::Y * (1.3 + 0.4 * d.size) - p.velocity * 0.55;
    let flame = FxVolume::fire(p.chest, 0.3)
        .color(col(look.flame))
        .heat(look.heat)
        .flow(flow)
        .detail(2.0)
        .turbulence(1.0)
        .density(3.0)
        .opacity(fade);
    let f = |part: u32, rate: f32, amount: f32| flick(d, part, rate, amount);
    // A tail of flame out of the burning ground, swelling into the body.
    out.push(span(
        flame.erosion(0.7),
        p.base + Vec3::Y * 0.02 * h,
        p.waist,
        0.07 * h * f(1, 1.3, 0.3),
        0.12 * h * f(2, 1.1, 0.15),
    ));
    // The ground it stands in burns: small licks of flame round its tail,
    // each flaring and dying down on its own.
    for k in 0..5u32 {
        let a = k as f32 * 1.2566 + 0.6 * wander(d.seed ^ (0x7c0 + k), d.time * 0.17);
        let reach = (0.16 + 0.07 * wander(d.seed ^ (0x7d0 + k), d.time * 0.3)) * h;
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
        flame.erosion(0.58),
        p.waist,
        p.chest + Vec3::Y * 0.03 * h,
        0.12 * h,
        0.21 * h * f(3, 0.9, 0.1),
    ));
    // Broad shoulders.
    out.push(span(
        flame.erosion(0.62),
        p.shoulder[0],
        p.shoulder[1],
        0.12 * h,
        0.12 * h * f(4, 1.2, 0.12),
    ));
    // Head: a hood of flame, licking up and back at its crown.
    out.push(ball(
        flame.erosion(0.6),
        p.head - p.forward * 0.03 * h + Vec3::Y * 0.02 * h,
        0.15 * h * f(5, 1.1, 0.08),
    ));
    let tip = p.head + Vec3::Y * (0.32 * h * f(6, 1.7, 0.35)) - p.forward * (0.1 * h)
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
    let face = p.head + p.forward * 0.1 * h - Vec3::Y * 0.015 * h;
    out.push(span(
        FxVolume::smoke(p.head, 0.1, rgb(14, 8, 5))
            .density(5.0)
            .detail(1.6)
            .erosion(0.25)
            .turbulence(0.5)
            .flow(Vec3::Y * 0.3)
            .opacity(fade),
        face - p.right * 0.035 * h,
        face + p.right * 0.035 * h,
        0.075 * h,
        0.075 * h,
    ));
    // Arms: thick upper arms, forearms, and hands that are bunches of flame.
    for i in 0..2 {
        let u = i as u32;
        out.push(span(
            flame.erosion(0.62),
            p.shoulder[i],
            p.elbow[i],
            0.075 * h,
            0.06 * h * f(10 + u, 1.4, 0.15),
        ));
        out.push(span(
            flame.erosion(0.66),
            p.elbow[i],
            p.hand[i],
            0.06 * h,
            0.065 * h,
        ));
        out.push(ball(
            flame.erosion(0.72).heat(look.heat * 1.1),
            p.hand[i] + Vec3::Y * 0.03 * h,
            0.1 * h * f(12 + u, 2.1, 0.25),
        ));
    }
    // Tongues licking up off the shoulders and out of the hands, each
    // with its own length and lean, so the outline burns upward.
    for i in 0..2 {
        let u = i as u32;
        let out_side = (p.shoulder[i] - p.chest).normalize_or_zero();
        let sway = |k: u32, t: f32| wander(d.seed ^ (0x7a0 + k), d.time * t);
        let from = p.shoulder[i] + Vec3::Y * 0.04 * h;
        let len = 0.2 * h * f(40 + u, 2.3, 0.45);
        tongue(
            out,
            flame.erosion(0.8),
            d,
            8 + u,
            from,
            Vec3::Y * len
                + out_side * (0.06 + 0.04 * sway(u, 1.1)) * h
                + p.forward * 0.03 * h * sway(u + 2, 0.8),
            0.075 * h,
        );
        let from = p.hand[i] + Vec3::Y * 0.05 * h;
        let len = 0.24 * h * f(44 + u, 2.6, 0.5);
        tongue(
            out,
            flame.erosion(0.8).heat(look.heat * 1.1),
            d,
            10 + u,
            from,
            Vec3::Y * len + out_side * 0.05 * h * sway(u + 4, 1.3) - p.velocity * 0.06 * h,
            0.07 * h,
        );
    }
    // A yellow glow inside the torso, so its middle burns hotter than its rind.
    out.push(span(
        FxVolume::glow(p.chest, 0.1, col(look.core))
            .heat(look.heat * 0.9)
            .density(0.8)
            .detail(1.6)
            .erosion(0.4)
            .flow(flow)
            .opacity(fade),
        p.waist - Vec3::Y * 0.05 * h,
        p.chest,
        0.07 * h,
        0.1 * h,
    ));
    // Tongues streaming off its back, each its own length.
    for k in 0..2u32 {
        let root = if k == 0 {
            p.chest - p.forward * 0.1 * h
        } else {
            p.waist - p.forward * 0.08 * h
        };
        let lean =
            (p.right * wander(d.seed ^ (0x700 + k), d.time * 0.9) - p.forward * 0.6) * 0.12 * h;
        let len = 0.2 * h * f(30 + k, 1.9, 0.5);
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
            .density(0.14)
            .flow(Vec3::Y * 1.0 - p.velocity * 0.4)
            .turbulence(0.8)
            .erosion(0.8)
            .opacity(fade * 0.8),
        crown,
        crown + Vec3::Y * 0.45 * h - p.velocity * 0.1 * h,
        0.08 * h,
        0.2 * h,
    ));
    out.push(ball(
        FxVolume::shimmer(crown, 0.3, 0.9).opacity(fade),
        crown + Vec3::Y * 0.1 * h,
        0.3 * h,
    ));
}

fn air(out: &mut Vec<FxVolume>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    // The flow turns about the body at a wandering rate: wind spun round it.
    let spin = d.time * (2.6 + 0.8 * wander(d.seed ^ 0xa1, d.time * 0.2));
    let swirl = Vec3::new(spin.cos(), 0.0, spin.sin());
    let f = |part: u32, rate: f32, amount: f32| flick(d, part, rate, amount);
    let cloud = FxVolume::frost(p.chest, 0.3)
        .color(col(look.cloud))
        .density(0.16)
        .turbulence(1.0)
        .erosion(0.9)
        .detail(2.4)
        .flow(swirl * 1.6 + Vec3::Y * 0.9 - p.velocity * 0.4)
        .opacity(fade);
    // The funnel: a thin twisting stem widening into the body.
    let stem = p.base + p.right * (wander(d.seed ^ 0x31, d.time * 0.9) * 0.05 * h);
    out.push(span(
        cloud.density(0.2).flow(swirl * 2.6 + Vec3::Y * 1.6),
        stem,
        p.waist,
        0.035 * h,
        0.12 * h * f(1, 0.9, 0.2),
    ));
    // Dust whipped up where it touches the ground.
    out.push(span(
        FxVolume::smoke(p.base, 0.3, col(look.dust))
            .density(0.35)
            .flow(swirl * 2.0 + Vec3::Y * 0.5)
            .turbulence(0.9)
            .erosion(0.85)
            .detail(3.5)
            .opacity(fade * 0.9),
        p.base,
        p.base + Vec3::Y * 0.07 * h,
        0.34 * h * f(2, 0.7, 0.25),
        0.26 * h,
    ));
    // A torso of churning cloud: a few billows that drift round the chest.
    for k in 0..3u32 {
        let w = wander3(d.seed.wrapping_add(300 + k * 17), d.time * 0.45);
        let at =
            p.chest.lerp(p.waist, 0.25 * k as f32) + (p.right * w.x + p.forward * w.z) * 0.07 * h;
        out.push(ball(
            cloud.color(if k == 1 {
                col(look.shade)
            } else {
                col(look.cloud)
            }),
            at,
            (0.16 - 0.025 * k as f32) * h * f(3 + k, 0.8, 0.15),
        ));
    }
    out.push(span(
        cloud,
        p.shoulder[0],
        p.shoulder[1],
        0.09 * h,
        0.09 * h,
    ));
    // Head of cloud.
    out.push(ball(cloud.density(0.32), p.head, 0.16 * h * f(8, 1.0, 0.1)));
    // A pale inner light, so the wind reads bright against any sky.
    let veil = FxVolume::glow(p.chest, 0.3, col(look.cloud))
        .heat(1.6)
        .density(0.35)
        .detail(2.5)
        .erosion(0.85)
        .turbulence(1.0)
        .flow(swirl * 1.8 + Vec3::Y * 1.0)
        .opacity(fade);
    out.push(span(veil, p.waist, p.chest, 0.12 * h, 0.2 * h));
    out.push(ball(veil.heat(1.4).density(0.6), p.head, 0.11 * h));
    // Arms of spiralling wind, streaming out to the hands.
    for i in 0..2 {
        let u = i as u32;
        let along = (p.hand[i] - p.shoulder[i]).normalize_or_zero();
        out.push(span(
            cloud.flow(along * 2.2 + swirl * 1.2).erosion(0.8),
            p.shoulder[i],
            p.elbow[i],
            0.08 * h,
            0.06 * h,
        ));
        out.push(span(
            cloud.flow(along * 2.6 + swirl).erosion(0.85),
            p.elbow[i],
            p.hand[i],
            0.06 * h,
            0.05 * h * f(10 + u, 1.6, 0.3),
        ));
    }
    // Lightning in the cloud: a dim core that flares now and then.
    let flash = engine::rng::smoothstep(0.55, 0.9, wander(d.seed ^ 0x1f1, d.time * 2.3));
    out.push(ball(
        FxVolume::glow(p.chest, 0.1, col(look.core))
            .heat(look.core_heat * (0.35 + 2.2 * flash))
            .density(0.5)
            .detail(6.0)
            .erosion(0.6)
            .opacity(fade),
        p.chest,
        0.12 * h,
    ));
}

/// Spray and mist round the water body (its liquid is [`water`]).
fn water_mist(out: &mut Vec<FxVolume>, look: &BodyLook, p: &Pose, d: &Drive, fade: f32) {
    let h = p.height.max(0.3);
    let churn = 0.6 + 0.4 * wander(d.seed ^ 0x2c, d.time * 0.7).abs();
    out.push(span(
        FxVolume::frost(p.base, 0.5)
            .color(col(look.spray))
            .density(0.28 * churn)
            .flow(Vec3::Y * 0.8 - p.velocity * 0.3)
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

/// The water body: a pool, a rising column, chest, head and arms, and a
/// few drops thrown off as it moves. At most 24 blobs (Engine's limit).
fn water(look: &BodyLook, p: &Pose, d: &Drive, fade: f32) -> (FxLiquid, FxLiquid) {
    let h = p.height.max(0.3);
    let s = d.seed.wrapping_mul(53);
    let t = d.time;
    let mut pool = Vec::new();
    let mut blobs = Vec::new();
    // The churning pool, a liquid of its own (all white water): flat
    // lenses sliding about under it, and humps that heave up and sink back,
    // each on its own clock.
    for k in 0..4u32 {
        let w = wander3(s + k * 7, t * 0.6);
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
    // The column, thin at the waist, swelling into the chest.
    blobs.push(LiquidBlob::capsule(
        p.base + Vec3::Y * 0.08 * h,
        p.waist,
        0.2 * h,
        0.1 * h,
    ));
    blobs.push(LiquidBlob::capsule(p.waist, p.chest, 0.1 * h, 0.16 * h));
    blobs.push(LiquidBlob::capsule(
        p.shoulder[0],
        p.shoulder[1],
        0.09 * h,
        0.09 * h,
    ));
    // Head: a wave cresting back over itself.
    // The face sits low in it; the crest rises behind and curls forward
    // over the brow, its lip swaying on its own.
    let sway = p.right * (0.03 * h * wander(s ^ 0xc5, t * 0.8));
    let crown = p.head + Vec3::Y * 0.17 * h - p.forward * 0.05 * h + sway;
    let lip =
        crown + p.right * (0.13 + 0.03 * wander(s ^ 0xc6, t * 1.3)) * h + p.forward * 0.03 * h
            - Vec3::Y * 0.05 * h
            + sway * 0.6;
    blobs.push(LiquidBlob::capsule(
        p.head - p.forward * 0.03 * h - Vec3::Y * 0.04 * h,
        crown,
        0.1 * h,
        0.04 * h,
    ));
    blobs.push(LiquidBlob::capsule(crown, lip, 0.045 * h, 0.022 * h));
    for i in 0..2 {
        blobs.push(LiquidBlob::capsule(
            p.shoulder[i],
            p.elbow[i],
            0.075 * h,
            0.06 * h,
        ));
        blobs.push(LiquidBlob::capsule(
            p.elbow[i],
            p.hand[i],
            0.06 * h,
            0.065 * h,
        ));
    }
    // Drops flung off the arms and falling back: each lives a moment on
    // its own clock, so the spray never repeats.
    // Water pouring off each forearm into the pool: a thin stream that
    // sways and thins as it falls.
    for i in 0..2 {
        let from = p.hand[i].lerp(p.elbow[i], 0.35) - Vec3::Y * 0.03 * h;
        let drift = (p.right * wander(s ^ (0xd0 + i as u32), t * 1.1)
            + p.forward * wander(s ^ (0xd4 + i as u32), t * 0.9))
            * 0.05
            * h
            - p.velocity * 0.08 * h;
        let mid = from - Vec3::Y * 0.22 * h + drift * 0.5;
        let end = Vec3::new(from.x, p.base.y + 0.02 * h, from.z) + drift;
        blobs.push(LiquidBlob::capsule(from, mid, 0.03 * h, 0.018 * h));
        blobs.push(LiquidBlob::capsule(mid, end, 0.018 * h, 0.012 * h));
    }
    for k in 0..4u32 {
        let clock = t * (0.9 + 0.13 * k as f32) + hash01(s, k as i32) * 7.0;
        let life = clock.fract();
        let n = clock.floor() as i32;
        let from = p.hand[(k % 2) as usize].lerp(p.elbow[(k % 2) as usize], hash01(s ^ k, n) * 0.8);
        let out_dir = Vec3::new(
            hash01(s ^ 0x11, n + k as i32 * 31) - 0.5,
            0.6,
            hash01(s ^ 0x22, n + k as i32 * 31) - 0.5,
        ) - p.velocity * 0.15;
        let pos = from + out_dir * life * 0.5 * h - Vec3::Y * life * life * 0.6 * h;
        let r = 0.03 * h * (1.0 - life) + 0.008 * h;
        if pos.y > p.base.y + r {
            blobs.push(LiquidBlob::ball(pos, r));
        }
    }
    blobs.truncate(engine::MAX_LIQUID_BLOBS);
    pool.truncate(engine::MAX_LIQUID_BLOBS);
    let a = look.absorption;
    let pool = FxLiquid {
        blobs: pool,
        blend: 0.07 * h,
        color: col(look.water),
        absorption: Vec3::new(a[0], a[1], a[2]),
        refraction: 0.55,
        ripple: 0.02 * h,
        // Fine: the foam lace is a froth of small cells, not big floes.
        detail: 16.0,
        flow: Vec3::Y * 0.4,
        foam: 1.0,
        glow: Vec3::new(0.03, 0.11, 0.13),
        opacity: fade.clamp(0.0, 1.0),
        seed: d.seed ^ 0x9001,
    };
    let body = FxLiquid {
        blobs,
        blend: 0.065 * h,
        color: col(look.water),
        absorption: Vec3::new(a[0], a[1], a[2]),
        // Less than real water: full bending turns the meadow behind into
        // dark green camouflage on it; this keeps it reading as clear water.
        refraction: 0.55,
        // Fine ripples: big swells mirror the meadow in green blotches.
        ripple: 0.008 * h,
        detail: 9.0,
        flow: Vec3::Y * (0.9 * d.size.sqrt()) - p.velocity * 0.3,
        foam: (look.foam * (1.0 + 0.6 * p.collapse)).min(1.0),
        // A faint light of its own, so its depths stay aqua, not murky.
        glow: Vec3::new(0.03, 0.11, 0.13),
        opacity: fade.clamp(0.0, 1.0),
        seed: d.seed,
    };
    (body, pool)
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
    fn element_bodies_load_and_their_motion_never_repeats() {
        let path =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/looks/summons.json");
        let file = Summons::load(&path).unwrap();
        assert_eq!(file.size.at(1), 1.0);
        assert!((file.size.at(50) - 2.0).abs() < 1e-5);
        for e in ["fire", "air", "water"] {
            assert!(file.bodies[e].height_m > 1.0, "{e} has a height");
        }
        // Over a minute the hands never come back to the same place and
        // speed together (a loop would): sample the figure each half second.
        let mut fig = Figure::default();
        let mut seen: Vec<(Vec3, Vec3)> = Vec::new();
        let mut t = 0.0;
        for step in 0..3600 {
            let p = fig.pose(&drive(t), 2.0, 0.0);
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
    fn a_strike_flings_an_arm_toward_its_facing() {
        let mut fig = Figure::default();
        let mut rest = Pose::default();
        for i in 0..60 {
            rest = fig.pose(&drive(i as f32 / 60.0), 2.0, 0.0);
        }
        let mut reach = 0.0f32;
        for i in 0..40 {
            let mut d = drive(1.0 + i as f32 / 60.0);
            d.strike_s = Some(i as f32 / 60.0);
            let p = fig.pose(&d, 2.0, 0.0);
            let fwd = p.forward;
            let a = (p.hand[0] - p.chest)
                .dot(fwd)
                .max((p.hand[1] - p.chest).dot(fwd));
            reach = reach.max(a);
        }
        let before = (rest.hand[0] - rest.chest)
            .dot(rest.forward)
            .max((rest.hand[1] - rest.chest).dot(rest.forward));
        // A quarter of its height further forward than its hanging hands.
        assert!(
            reach > before + 0.25 * 2.0,
            "reach {reach} vs rest {before}"
        );
    }
}
