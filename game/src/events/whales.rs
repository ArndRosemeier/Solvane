//! The whale passage as a player sees it. Where every whale is and what it
//! does follows from the event and the clock ([`Pod`]); here they get their
//! bodies, their breath, white water and a voice.
use crate::host::Host;
use crate::sounds::{EventMoment, Sounds};
use engine::parallel::Job;
use engine::particles::{ParticleBlend, ParticleShape, ParticleSilhouette, SizeOverLife};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use solvane_rules::happenings::{Happening, Kind, Move, Pod, Pose, Whale};
use std::sync::Arc;

/// The pod has bodies within this of the eye, and none beyond the second.
const NEAR_M: f32 = 900.0;
const FAR_M: f32 = 1000.0;
/// How long the model is, and how high its middle lies over its origin.
const MODEL_LONG_M: f32 = 14.0;
const MODEL_MIDDLE_M: f32 = 2.6;
/// The blowhole, over and ahead of the middle of the model, metres.
const BLOWS_AT: Vec3 = Vec3::new(0.0, 1.0, 3.4);
/// Heard this far.
const HEARD_M: f32 = 520.0;
/// A body this near the surface breaks it.
const BREAKS_M: f32 = 2.4;
/// How often it stirs the water, seconds.
const STIRS_S: f32 = 0.22;
/// The dive's clip begins this long into the dive.
const DIVES_AT_S: f32 = 5.6;

struct Body {
    entity: EntityId,
    clip: &'static str,
    /// The last act whose height was shown.
    done: Option<u64>,
    was: Option<(u64, f32)>,
    stirs_s: f32,
}

/// The pod in the world.
struct Shown {
    now: Happening,
    pod: Pod,
    loading: Option<Job<EngineResult<AnimatedModel>>>,
    bodies: Vec<Body>,
}

#[derive(Default)]
pub struct Whales {
    shown: Option<Shown>,
    heard: Option<String>,
}

impl Whales {
    pub fn update(
        &mut self,
        world: &mut World,
        host: &Host,
        sounds: &mut Sounds,
        land: &Continent,
        clock_s: f64,
        dt: f32,
    ) -> EngineResult<()> {
        let eye = world.camera().eye();
        let now = host
            .events()
            .now
            .as_ref()
            .filter(|n| n.kind == Kind::WhalePassage);
        let far = |s: &Shown| flat::dist(eye, s.pod.middle(clock_s)) > FAR_M;
        if let Some(s) = self.shown.take_if(|s| now != Some(&s.now) || far(s)) {
            for b in s.bodies {
                world.despawn(b.entity);
            }
        }
        if let (Some(now), None) = (now.filter(|n| clock_s < n.ends_s), &self.shown) {
            let pod = host
                .rules()
                .events
                .pod(now)
                .ok_or_else(|| EngineError::InvalidValue("whales with no way".into()))?;
            if flat::dist(eye, pod.middle(clock_s)) < NEAR_M {
                let dir = crate::game_root().join("assets/creatures");
                let load = move || {
                    crate::character::load_model(dir.join("creature_great_whale.glb"), &dir)
                };
                let loading = Some(Job::start("great whale", load)?);
                self.shown = Some(Shown {
                    now: now.clone(),
                    pod,
                    loading,
                    bodies: vec![],
                });
            }
        }
        let Some(shown) = &mut self.shown else {
            return Ok(());
        };
        if let Some(model) = shown.loading.as_ref().and_then(Job::poll) {
            shown.loading = None;
            let model = Arc::new(model.map_err(EngineError::InvalidValue)??);
            for _ in &shown.pod.whales {
                let entity = world.spawn_animated_shared(model.clone(), Place::default())?;
                world.play_animation(entity, "Swim")?;
                shown.bodies.push(Body {
                    entity,
                    clip: "Swim",
                    done: None,
                    was: None,
                    stirs_s: 0.0,
                });
            }
            let id = shown.now.id();
            if self.heard.as_ref() != Some(&id) {
                self.heard = Some(id);
                let [x, z] = shown.pod.middle(clock_s);
                sounds.event(world, EventMoment::WhalesPass, eye, Vec3::new(x, eye.y, z))?;
            }
        }
        let sea = land.map.frame.sea_level_m;
        for (whale, body) in shown.pod.whales.iter().zip(&mut shown.bodies) {
            let pose = shown.pod.pose(whale, clock_s);
            let at = shown.pod.way.beside(pose.along_m, pose.side_m);
            let sea = world.water_level_at(at[0], sea, at[1]).unwrap_or(sea);
            let own = Own::new(whale, &pose, at, shown.pod.way.yaw(pose.along_m), sea);
            body.swim(world, whale, &pose, &own)?;
            body.show(world, sounds, &pose, &own, eye, dt)?;
        }
        Ok(())
    }
}

/// A whale's own frame in the world.
struct Own {
    middle: Vec3,
    turn: Quat,
    yaw: f32,
    scale: f32,
    sea: f32,
}

impl Own {
    fn new(whale: &Whale, pose: &Pose, [x, z]: [f32; 2], yaw: f32, sea: f32) -> Self {
        let turn = Quat::from_euler(
            engine::glam::EulerRot::YXZ,
            yaw.to_radians(),
            -pose.pitch_deg.to_radians(),
            pose.roll_deg.to_radians(),
        );
        Self {
            middle: Vec3::new(x, sea + pose.up_m, z),
            turn,
            yaw,
            scale: whale.long_m / MODEL_LONG_M,
            sea,
        }
    }

    /// `p`, metres of the model from its middle, in the world.
    fn point(&self, p: Vec3) -> Vec3 {
        self.middle + self.turn * (p * self.scale)
    }

    /// The same on the water.
    fn on_sea(&self, p: Vec3) -> Vec3 {
        self.point(p).with_y(self.sea + 0.1)
    }
}

impl Body {
    fn swim(
        &mut self,
        world: &mut World,
        whale: &Whale,
        pose: &Pose,
        own: &Own,
    ) -> EngineResult<()> {
        let clip = match pose.act {
            Some((Move::Dive, t, _)) if t > DIVES_AT_S => "Dive",
            Some((Move::Leap, t, _)) if t > 1.6 => "Breach",
            _ => "Swim",
        };
        if clip != self.clip {
            self.clip = clip;
            world.play_animation(self.entity, clip)?;
            // The greater the slower.
            let pace = if clip == "Swim" {
                14.0 / whale.long_m
            } else {
                1.0
            };
            world.set_animation_speed(self.entity, pace)?;
        }
        let foot = own.point(Vec3::NEG_Y * MODEL_MIDDLE_M);
        let place = Place::new(foot.x, foot.y, foot.z)
            .with_yaw_deg(own.yaw)
            .with_pitch_deg(-pose.pitch_deg)
            .with_roll_deg(pose.roll_deg)
            .with_scale(own.scale);
        world.set_place(self.entity, place)
    }

    /// Its breath, its splashes and the water it pushes aside.
    #[allow(clippy::too_many_arguments)]
    fn show(
        &mut self,
        world: &mut World,
        sounds: &mut Sounds,
        pose: &Pose,
        own: &Own,
        eye: Vec3,
        dt: f32,
    ) -> EngineResult<()> {
        let size = own.scale;
        self.stirs_s += dt;
        if self.stirs_s > STIRS_S && pose.up_m.abs() < BREAKS_M * size {
            self.stirs_s = 0.0;
            for ahead in [4.0, 0.0, -4.0] {
                let at = own.on_sea(Vec3::Z * ahead);
                if let Some(water) = world.water_mut() {
                    water.disturb(at, 3.4 * size, 0.9);
                }
                throw(world, [wash(at, own, size)])?;
            }
        }
        let Some((act, t, n)) = pose.act else {
            self.was = None;
            return Ok(());
        };
        let was = self.was.replace((n, t)).filter(|w| w.0 == n);
        // Out of the water for the first time in a leap.
        if act == Move::Leap && was.is_some_and(|w| w.1 < 3.4) && t >= 3.4 {
            fountain(world, own.on_sea(Vec3::Z * 2.0), size * 0.6)?;
        }
        if was.is_none_or(|w| w.1 >= act.peak_s()) || t < act.peak_s() || self.done == Some(n) {
            return Ok(());
        }
        self.done = Some(n);
        let heard = eye.distance(own.middle) < HEARD_M;
        let (moment, at) = match act {
            Move::Breath => {
                let at = own
                    .point(BLOWS_AT)
                    .max(Vec3::new(f32::MIN, own.sea, f32::MIN));
                throw(world, blow(at, own, size))?;
                (EventMoment::WhaleBlows, at)
            }
            Move::Dive => {
                let at = own.point(Vec3::NEG_Z * 6.0);
                throw(world, run_off(at, own.on_sea(Vec3::NEG_Z * 4.0), size))?;
                (EventMoment::WhaleDives, at)
            }
            Move::Leap => {
                let at = own.on_sea(Vec3::Z * 1.5);
                fountain(world, at, size * 1.25)?;
                (EventMoment::WhaleFalls, at)
            }
        };
        if heard {
            sounds.event(world, moment, eye, at)?;
        }
        Ok(())
    }
}

/// Throws white water up. Under clouds the sky gives a puff more light than
/// the sea round it shows, so it is lifted less the less sun there is, or it
/// glows in the rain.
fn throw(world: &mut World, water: impl IntoIterator<Item = ParticleEmitter>) -> EngineResult<()> {
    let sun = world
        .physical_sky()
        .map_or(1.0, |s| s.weather.sun.clamp(0.0, 1.0));
    let lift = 0.18 + 0.82 * sun;
    for e in water {
        world
            .particles_mut()
            .burst(e.with_emissive_intensity(e.emissive_intensity() * lift))?;
    }
    Ok(())
}

/// White water. A puff is drawn as dark as smoke, so the mist is lifted well
/// over white (in the sun: [`throw`]); the light it takes is the sky's, or it
/// would glow at dusk.
fn white(at: Vec3, alpha: f32) -> ParticleEmitter {
    ParticleEmitter::new(at)
        .with_silhouette(ParticleSilhouette::Puff)
        .with_blend(ParticleBlend::Alpha)
        .with_shape(ParticleShape::Sphere)
        .with_color(rgb(255, 255, 255).with_alpha(alpha))
        .with_secondary_color(rgb(240, 247, 252).with_alpha(0.0))
        .with_emissive_intensity(2.1)
        .with_lighting(1.0)
        .with_size_variation(0.7)
        .with_size_over_life(SizeOverLife::Expand)
}

/// Drops, thrown and falling.
fn drops(at: Vec3, count: u32, size: f32) -> ParticleEmitter {
    ParticleEmitter::new(at)
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Alpha)
        .with_shape(ParticleShape::Sphere)
        .with_color(rgb(255, 255, 255).with_alpha(0.95))
        .with_secondary_color(rgb(236, 245, 250).with_alpha(0.3))
        .with_emissive_intensity(1.6)
        .with_lighting(1.0)
        .with_acceleration(Vec3::NEG_Y * 9.8)
        .with_velocity_stretch(0.06)
        .with_size(0.2 * size)
        .with_size_variation(0.7)
        .with_burst_count(count)
}

/// Foam along a body that breaks the surface. Some 150 of these puffs lie on
/// each other all the time, so each is thin and barely lifted: brighter ones
/// pile up into cotton wool.
fn wash(at: Vec3, own: &Own, size: f32) -> ParticleEmitter {
    let back = own.turn * Vec3::NEG_Z;
    white(at, 0.07)
        .with_emissive_intensity(1.25)
        .with_velocity(Vec3::new(back.x, 0.2, back.z) * 0.5)
        .with_spread(Vec3::new(1.3, 0.1, 1.3) * size)
        .with_size(0.5 * size)
        .with_lifetime(2.2)
        .with_burst_count(5)
}

/// A breath: a bushy column that hangs and drifts off.
fn blow(at: Vec3, own: &Own, size: f32) -> [ParticleEmitter; 2] {
    let up = Vec3::new(0.0, 7.5, 0.0) * size + (own.turn * Vec3::Z).with_y(0.0) * 0.8;
    [
        white(at, 0.22)
            .with_velocity(up)
            .with_velocity_jitter(Vec3::new(1.0, 5.5, 1.0) * size)
            .with_spread(Vec3::new(0.15, 0.3, 0.15) * size)
            .with_drag(0.9)
            .with_turbulence(0.7)
            .with_size(0.4 * size)
            .with_lifetime(3.2)
            .with_burst_count(130),
        drops(at, 90, size * 0.6)
            .with_velocity(up)
            .with_velocity_jitter(Vec3::new(1.6, 3.5, 1.6) * size)
            .with_lifetime(1.6),
    ]
}

/// Water running off a fluke, and the smooth print it leaves.
fn run_off(fluke: Vec3, sea: Vec3, size: f32) -> [ParticleEmitter; 2] {
    [
        drops(fluke, 220, size * 0.7)
            .with_spread(Vec3::new(2.2, 0.4, 2.2) * size)
            .with_velocity_jitter(Vec3::new(0.4, 0.6, 0.4))
            .with_lifetime(1.3),
        white(sea, 0.26)
            .with_spread(Vec3::new(2.4, 0.15, 2.4) * size)
            .with_velocity(Vec3::Y * 0.5)
            .with_size(0.8 * size)
            .with_lifetime(3.0)
            .with_burst_count(34),
    ]
}

/// How many tongues of water a splash throws up.
const TONGUES: usize = 11;

/// What a great body throws up as it comes through the surface, or down on
/// it: a crown of tongues, no two as high, drops flung off them, and foam
/// that spreads low over the water.
fn crown(at: Vec3, size: f32) -> Vec<ParticleEmitter> {
    let mut all = vec![white(at, 0.2)
        .with_velocity_jitter(Vec3::new(6.5, 0.25, 6.5) * size)
        .with_spread(Vec3::new(3.0, 0.15, 3.0) * size)
        .with_drag(0.8)
        .with_size(0.9 * size)
        .with_lifetime(4.6)
        .with_burst_count(170)];
    for i in 0..TONGUES {
        let turn =
            (i as f32 + 0.3 * (i as f32 * 2.4).sin()) / TONGUES as f32 * std::f32::consts::TAU;
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let high = 2.6 + 6.4 * (i as f32 * 1.9).sin().powi(2);
        let throw = (out * (2.4 + 2.6 * (i as f32 * 2.7).cos().abs()) + Vec3::Y * high) * size;
        let from = at + out * 1.7 * size;
        let falls =
            |e: ParticleEmitter| e.with_velocity(throw).with_acceleration(Vec3::NEG_Y * 8.6);
        all.push(
            falls(white(from, 0.17))
                .with_velocity_jitter(Vec3::new(0.7, 3.2, 0.7) * size)
                .with_spread(Vec3::new(0.5, 0.2, 0.5) * size)
                .with_size(0.42 * size)
                .with_lifetime(1.8)
                .with_burst_count(34),
        );
        all.push(
            falls(drops(from, 70, size))
                .with_velocity_jitter(Vec3::new(1.5, 4.2, 1.5) * size)
                .with_spread(Vec3::new(0.5, 0.2, 0.5) * size)
                .with_lifetime(2.3),
        );
    }
    all
}

fn fountain(world: &mut World, at: Vec3, size: f32) -> EngineResult<()> {
    if let Some(water) = world.water_mut() {
        water.disturb(at, 9.0 * size, 3.2);
    }
    throw(world, crown(at, size))
}
