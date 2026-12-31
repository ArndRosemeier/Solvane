//! Something large that swims round a pool (`Fitting::Lurker`): a wake that runs over the dark
//! water, a dome of water with foam on it where it is about to come up, and then the beast
//! itself, which bursts out, snaps at the edge and sinks again. Where and when is the host's
//! (`HazardZone::lurker_at`), so nobody is ever struck beside what is drawn.
use crate::dungeon::landmarks::hewn::caught;
use crate::encounters::CreatureLooks;
use engine::fx_lines::{FxLine, FxLineId};
use engine::fx_liquids::{FxLiquid, FxLiquidId, LiquidBlob};
use engine::particles::{ParticleBlend, ParticleMask};
use engine::prelude::*;
use engine::rng::smoothstep;
use solvane_areas::dungeon::{HazardPhase, HazardZone};
use solvane_base::flat;
use std::f32::consts::TAU;

const Y: Vec3 = Vec3::Y;
/// Drawn only while someone is this near its water.
const NEAR_M: f32 = 90.;
/// Its wake: two arms, so long, that open so far.
const WAKE_M: f32 = 9.;
const OPENS: f32 = 0.3;
/// How far its snout comes out of the water, and how steeply it leaps (radians).
const LEAPS_M: f32 = 2.6;
const STEEP: f32 = 0.62;
/// The moment of its lunge that is shown (clip `Attack`, s).
const LUNGE_S: f32 = 0.46;

/// One lurker, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Lurker {
    spec: HazardZone,
    beast: PreparedMesh,
    /// The tip of its snout in its own axes.
    snout: Vec3,
}

impl Lurker {
    pub fn prepare(spec: &HazardZone) -> EngineResult<Self> {
        let wrong = |why: String| EngineError::InvalidValue(format!("lurker {}: {why}", spec.id));
        let creature = spec.keeper.as_deref().ok_or_else(|| wrong("no keeper".into()))?;
        let root = crate::game_root();
        let looks = CreatureLooks::load(&root.join("../data/looks/creatures.json")).map_err(|e| wrong(e.to_string()))?;
        let id = looks.model_for(creature, 0).map_err(|e| wrong(e.to_string()))?;
        let model = &looks.models[id];
        let file = model.path(id, &root.join("assets/creatures"), &root.join("../assets"));
        let beast = caught((&file, &root), "Attack", LUNGE_S, model.scale)?;
        let snout = beast.clone().build().positions.iter().copied().fold(Vec3::splat(f32::MIN), |a, p| if p.z > a.z { p } else { a });
        Ok(Self { spec: spec.clone(), beast: beast.prepare(), snout })
    }

    pub fn place(self, world: &mut World) -> EngineResult<LiveLurker> {
        let beast = world.place_prepared(self.beast, deep(&self.spec))?;
        world.set_passable(beast, true)?;
        Ok(LiveLurker { id: self.spec.id.clone(), spec: self.spec, beast, snout: self.snout, yaw: None, water: None, lines: vec![], stage: 0, near: false })
    }
}

/// Where the beast waits while it does not show itself: far under the floor.
fn deep(spec: &HazardZone) -> Place {
    let [x, y, z] = spec.center;
    Place::new(x, y - 60., z).with_scale(0.01)
}

/// How far it is out of the water at `p` (0..1) of its snatch: up in a moment, down more slowly.
fn out(p: f32) -> f32 {
    smoothstep(0., 0.22, p) * (1. - smoothstep(0.5, 1., p))
}

/// The beast with its snout `up` metres over `spot`, facing `yaw`.
fn leap(spot: Vec3, snout: Vec3, yaw: f32, up: f32) -> Place {
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-STEEP);
    let at = spot + Y * up - turn * snout;
    Place::new(at.x, at.y, at.z).with_rotation(turn)
}

/// A lurker in the world.
pub struct LiveLurker {
    pub id: String,
    spec: HazardZone,
    beast: EntityId,
    snout: Vec3,
    /// Which way it leaps, chosen as it comes up.
    yaw: Option<f32>,
    water: Option<FxLiquidId>,
    lines: Vec<FxLineId>,
    /// 0 quiet or swimming, 1 the water swells, 2 it is there.
    stage: u8,
    near: bool,
}

impl LiveLurker {
    /// Once a frame. The sound that begins now, if one does.
    pub fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let eye = world.camera().eye();
        let near = eye.distance(Vec3::from_array(self.spec.center)) < NEAR_M;
        if !near && !self.near {
            return Ok(None);
        }
        self.near = near;
        let spot = Vec3::from_array(self.spec.lurker_spot(time));
        // The host says `Dormant` also when nobody swims there any more: then its clock says otherwise.
        let quiet = phase == HazardPhase::Dormant && self.spec.phase_at(time) != HazardPhase::Dormant;
        let stage = match phase {
            HazardPhase::Warning(_) if near => 1,
            HazardPhase::Active(_) if near => 2,
            _ => 0,
        };
        self.wake(world, if near && stage == 0 && !quiet { self.trail(time) } else { vec![] })?;
        self.swell(world, spot, if near { phase } else { HazardPhase::Dormant }, time)?;
        match phase {
            HazardPhase::Active(p) if near => {
                let yaw = *self.yaw.get_or_insert_with(|| flat::yaw_to(spot, eye).to_radians());
                world.set_place(self.beast, leap(spot, self.snout, yaw, out(p) * (LEAPS_M + 1.4) - 1.4))?;
            }
            _ if self.yaw.take().is_some() => world.set_place(self.beast, deep(&self.spec))?,
            _ => {}
        }
        let begun = stage > self.stage;
        self.stage = stage;
        if !begun {
            return Ok(None);
        }
        if stage == 2 {
            world.particles_mut().burst(spray(spot, 260, 5.4, self.spec.radius_m * 0.55))?;
            world.particles_mut().burst(spray(spot, 90, 8.2, self.spec.radius_m * 0.25))?;
        }
        Ok(Some((if stage == 2 { "lurker_snatches" } else { "lurker_swells" }, spot + Y)))
    }

    /// Two arms of broken water behind it, and the ring that its back pushes up.
    fn trail(&self, time: f32) -> Vec<(Vec<Vec3>, f32)> {
        let at = |t: f32| Vec3::from_array(self.spec.lurker_at(t.max(0.)));
        let here = at(time);
        // The way it came: where it has just been, within this leg.
        let leg = time - time.rem_euclid(self.spec.period_s);
        let way = (0..14).map(|i| at((time - i as f32 * 0.14).max(leg))).collect::<Vec<_>>();
        let speed = way[0].distance(way[1]) / 0.14;
        if speed < 0.4 {
            return vec![];
        }
        let bright = smoothstep(0.4, 3., speed);
        let mut arms = vec![];
        for side in [-1., 1.] {
            for (k, opens) in [(0, OPENS), (1, OPENS * 0.55)] {
                let mut far = 0.;
                let points = (way.windows(2))
                    .map(|w| {
                        let step = w[1] - w[0];
                        far += step.length();
                        let across = Vec3::new(-step.z, 0., step.x).normalize_or_zero() * side;
                        let ripple = 0.03 * (far * 3.1 - time * 5. + k as f32).sin();
                        w[1] + across * (0.35 + far.min(WAKE_M) * opens) + Y * (0.04 + ripple)
                    })
                    .collect();
                arms.push((points, bright * if k == 0 { 1. } else { 0.55 }));
            }
        }
        // Its bow wave.
        let ahead = (way[0] - way[1]).normalize_or_zero();
        let aside = Vec3::new(-ahead.z, 0., ahead.x);
        let bow = (-6..=6).map(|i| i as f32 / 6. * 1.25).map(|a| here + (ahead * a.cos() * 0.9 + aside * a.sin()) * 1.1 + Y * 0.07).collect();
        arms.push((bow, bright));
        arms
    }

    fn wake(&mut self, world: &mut World, arms: Vec<(Vec<Vec3>, f32)>) -> EngineResult<()> {
        if arms.is_empty() {
            for id in self.lines.drain(..) {
                world.fx_lines_mut().remove(id);
            }
            return Ok(());
        }
        for (i, (points, bright)) in arms.into_iter().enumerate() {
            match self.lines.get(i).and_then(|id| world.fx_lines_mut().get_mut(*id)) {
                Some(line) => {
                    line.points = points;
                    line.opacity = 0.34 * bright;
                }
                None => {
                    let line = FxLine::open(points, rgb(196, 214, 214)).width(0.16).glow(0.5).opacity(0.34 * bright);
                    self.lines.push(world.fx_lines_mut().spawn(line)?);
                }
            }
        }
        Ok(())
    }

    /// The dome that rises over its spot, then the crown of water it throws up.
    fn swell(&mut self, world: &mut World, spot: Vec3, phase: HazardPhase, time: f32) -> EngineResult<()> {
        let blobs = match phase {
            HazardPhase::Dormant => vec![],
            HazardPhase::Warning(p) => dome(spot, smoothstep(0., 0.95, p), time),
            HazardPhase::Active(p) => crown(spot, p, self.spec.radius_m),
        };
        if blobs.is_empty() {
            if let Some(id) = self.water.take() {
                world.fx_liquids_mut().remove(id);
            }
            return Ok(());
        }
        let fades = if let HazardPhase::Active(p) = phase { 1. - smoothstep(0.55, 0.95, p) } else { 1. };
        let liquid = FxLiquid { blobs, ..FxLiquid::water() }
            .blend(0.5)
            .color(rgb(96, 132, 138))
            .absorption(Vec3::new(1.1, 0.62, 0.56))
            .ripple(0.07, 3.2)
            .foam(0.85)
            .flow(Y * 0.8)
            .opacity(fades);
        match self.water {
            Some(id) => world.fx_liquids_mut().set(id, liquid)?,
            None => self.water = Some(world.fx_liquids_mut().spawn(liquid)?),
        }
        Ok(())
    }
}

/// Water heaved up by a back under it: a low wide hill, and small heads of bubbles on it.
fn dome(spot: Vec3, high: f32, time: f32) -> Vec<LiquidBlob> {
    let (r, h) = (3.4, 0.08 + 0.72 * high);
    let mut out = vec![LiquidBlob::ball(spot + Y * (h - r), r)];
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let beat = ((time * (1.1 + 0.13 * i as f32) + i as f32 * 0.37).fract() * TAU * 0.5).sin();
        let far = 0.35 + 1.5 * (i as f32 / 9.);
        let at = spot + Vec3::new(a.sin() * far, h - far * far / (2. * r), a.cos() * far);
        out.push(LiquidBlob::ball(at, 0.05 + 0.24 * beat * high));
    }
    out
}

/// The wall of water round it as it comes up, falling outwards at `p` (0..1) of the snatch.
fn crown(spot: Vec3, p: f32, reach: f32) -> Vec<LiquidBlob> {
    let t = p * 1.3;
    let mut crown: Vec<_> = (0..11)
        .map(|i| {
            let a = (i as f32 + 0.3 * (i * i) as f32 % 0.7) / 11. * TAU;
            let lively = 0.75 + 0.5 * ((i * 7) % 5) as f32 / 4.;
            let way = Vec3::new(a.sin(), 0., a.cos());
            let foot = spot + way * (1.1 + reach * 0.45 * t) - Y * 0.2;
            let top = spot + way * (1.2 + reach * 0.75 * t) + Y * (5.6 * lively * t - 4.9 * t * t).max(-0.4);
            LiquidBlob::capsule(foot, top, 0.42 * (1. - 0.5 * p), 0.2 * (1. - 0.4 * p))
        })
        .collect();
    crown.push(LiquidBlob::ball(spot - Y * (2.6 - 0.5 * out(p)), 3.));
    crown
}

/// Drops thrown up at `spot`, `up` m/s fast.
fn spray(spot: Vec3, n: u32, up: f32, wide: f32) -> ParticleEmitter {
    ParticleEmitter::new(spot + Y * 0.3)
        .with_mode(ParticleMode::Burst)
        .with_burst_count(n)
        .with_silhouette(ParticleSilhouette::Animated(ParticleMask::Droplet))
        .with_blend(ParticleBlend::Alpha)
        .with_spread(Vec3::new(wide, 0.3, wide))
        .with_velocity(Y * up)
        .with_velocity_jitter(Vec3::new(3.2, up * 0.4, 3.2))
        .with_acceleration(Y * -9.8)
        .with_lifetime(1.5)
        .with_size(0.055)
        .with_size_variation(0.6)
        .with_velocity_stretch(0.5)
        .with_lighting(1.)
        .with_color(rgba(206, 222, 224, 190))
        .with_secondary_color(rgba(206, 222, 224, 120))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leaps_with_its_snout_over_its_spot_and_its_tail_in_the_water() {
        let (spot, snout) = (Vec3::new(4., -98.5, 2.), Vec3::new(0.1, 1.2, 4.8));
        for yaw in [0., 1.3] {
            let place = leap(spot, snout, yaw, 2.).to_matrix();
            assert!(place.transform_point3(snout).distance(spot + Y * 2.) < 0.01);
            let tail = place.transform_point3(Vec3::new(0., 0.6, -5.));
            assert!(tail.y < spot.y - 2.5, "{tail}");
            let ahead = Vec3::new(yaw.sin(), 0., yaw.cos());
            assert!((spot - tail).dot(ahead) > 5., "it comes from the water toward whom it wants");
        }
        assert!(out(0.3) > 0.95 && out(0.) == 0. && out(1.) < 0.01, "there as it strikes");
    }
}
