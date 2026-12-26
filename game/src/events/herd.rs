//! The great migration as a player sees it. Where every beast is follows
//! from the event and the clock ([`Herd`]); here they get their bodies (a
//! crowd for every coat), their feet on the ground, dust and a voice, and
//! they step aside for whoever walks among them. A herd whose time is over
//! stands at the end of its way until nobody looks.
use crate::host::Host;
use crate::livestock::{Livestock, Shelf};
use crate::sounds::{EventMoment, Sounds};
use crate::title::glide;
use engine::herd::Animal;
use engine::parallel::Job;
use engine::particles::{ParticleBlend, ParticleShape, ParticleSilhouette, SizeOverLife};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use solvane_rules::happenings::{Happening, Herd, HerdDef, Kind};
use std::sync::Arc;

/// The herd has bodies within this of the eye, and none beyond the second.
const NEAR_M: f32 = 900.0;
const FAR_M: f32 = 1000.0;
/// It is drawn this far off.
const SEEN_M: f32 = 750.0;
/// Once its time is over it goes when it is this far from the eye.
const LEAVES_M: f32 = 380.0;
/// Bodies that come into the world in one frame.
const A_FRAME: usize = 14;
/// Heights under the way: one every so far.
const STEP_M: f32 = 2.0;
/// A beast slower than this grazes; one faster than the second walks.
const GRAZES_MPS: [f32; 2] = [0.22, 0.34];
/// Room it gives whoever walks among them, and how hard it is drawn aside
/// ([`glide`]).
const ROOM_M: f32 = 4.5;
const ASIDE: f32 = 1.2;
/// Clouds of dust along the column, and how often its hooves are heard.
const CLOUDS: usize = 5;
/// Rain from this strength on keeps the dust down.
const LAYS_DUST: f32 = 0.05;
const HOOVES_S: f64 = 5.5;
const HOOVES_M: f32 = 110.0;

/// The ground under a way, read once.
struct Ground {
    half: usize,
    heights: Vec<f32>,
}

impl Ground {
    fn read(land: &Continent, herd: &Herd, wide_m: f32) -> Self {
        let half = (wide_m * 0.8 / STEP_M).ceil() as usize;
        let rows = (herd.way.long() / STEP_M).ceil() as usize + 2;
        let heights = (0..rows)
            .flat_map(|r| (0..=half * 2).map(move |c| [r as f32 * STEP_M, (c as f32 - half as f32) * STEP_M]))
            .map(|[s, side]| {
                let [x, z] = herd.way.beside(s, side);
                land.drawn_height(x, z)
            })
            .collect();
        Self { half, heights }
    }

    fn at(&self, along: f32, side: f32) -> f32 {
        let wide = self.half * 2 + 1;
        let rows = self.heights.len() / wide;
        let r = (along / STEP_M).clamp(0.0, rows as f32 - 1.001);
        let c = (side / STEP_M + self.half as f32).clamp(0.0, wide as f32 - 1.001);
        let (i, j) = (r as usize, c as usize);
        let (u, v) = (r - i as f32, c - j as f32);
        let h = |i: usize, j: usize| self.heights[i * wide + j];
        let row = |i: usize| h(i, j) + (h(i, j + 1) - h(i, j)) * v;
        row(i) + (row(i + 1) - row(i)) * u
    }
}

/// What the worker makes ready.
struct Made {
    herd: Herd,
    ground: Ground,
    /// The animals, one for every coat, and which each beast is.
    kinds: Vec<Animal>,
    of: Vec<usize>,
}

fn make(land: &Continent, shelf: &Shelf, now: &Happening, def: &HerdDef) -> EngineResult<Made> {
    let herd = Herd::new(now, def);
    let mut names: Vec<(usize, usize)> = vec![];
    let mut kinds = vec![];
    let mut of = vec![];
    for b in &herd.beasts {
        let (coat, animal) = shelf.dressed(&def.animals[b.drove].stock, b.coat)?;
        let known = names.iter().position(|n| *n == (b.drove, coat));
        of.push(known.unwrap_or_else(|| {
            names.push((b.drove, coat));
            kinds.push(animal);
            kinds.len() - 1
        }));
    }
    Ok(Made { ground: Ground::read(land, &herd, def.wide_m), herd, kinds, of })
}

struct Body {
    crowd: CrowdId,
    agent: CrowdAgentId,
    scale: f32,
    aside: f32,
    /// Metres a second it moves aside.
    drifts: f32,
    grazing: bool,
}

/// The herd in the world.
struct Shown {
    now: Happening,
    building: Option<Job<EngineResult<Made>>>,
    made: Option<Made>,
    crowds: Vec<CrowdId>,
    bodies: Vec<Body>,
    dust: Vec<EmitterId>,
}

#[derive(Default)]
pub struct Herds {
    shown: Option<Shown>,
    /// The herd whose coming was heard, and when its hooves were last.
    heard: Option<String>,
    hooves_s: f64,
}

impl Herds {
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        world: &mut World,
        host: &Host,
        sounds: &mut Sounds,
        land: &Arc<Continent>,
        animals: Option<&Livestock>,
        clock_s: f64,
        dt: f32,
    ) -> EngineResult<()> {
        let eye = world.camera().eye();
        let now = host.events().now.as_ref().filter(|n| n.kind == Kind::Migration);
        let def = &host.rules().events.herd;
        self.leave(world, now, eye, clock_s)?;
        if let (Some(now), None) = (now, &self.shown) {
            if flat::dist(eye, Herd::new(now, def).middle(clock_s)) < NEAR_M {
                let animals = animals.ok_or_else(|| EngineError::InvalidValue("a great herd needs the animals".into()))?;
                let (land, shelf, of, def) = (land.clone(), animals.shelf(), now.clone(), def.clone());
                self.shown = Some(Shown {
                    now: now.clone(),
                    building: Some(Job::start("great herd", move || make(&land, &shelf, &of, &def))?),
                    made: None,
                    crowds: vec![],
                    bodies: vec![],
                    dust: vec![],
                });
            }
        }
        let Some(shown) = &mut self.shown else {
            return Ok(());
        };
        if let Some(made) = shown.building.as_ref().and_then(Job::poll) {
            shown.building = None;
            shown.made = Some(made.map_err(EngineError::InvalidValue)??);
        }
        shown.come(world, clock_s)?;
        let all_here = shown.made.as_ref().is_some_and(|m| m.herd.beasts.len() == shown.bodies.len());
        shown.dusty(world, all_here)?;
        let walkers: Vec<Vec3> = host.players().map(|(_, p)| Vec3::from(p.feet)).collect();
        shown.walk(world, &walkers, clock_s, dt)?;
        self.hear(world, sounds, eye, clock_s)
    }

    /// Take the herd away: it is far off, or it is over and out of sight.
    fn leave(&mut self, world: &mut World, now: Option<&Happening>, eye: Vec3, clock_s: f64) -> EngineResult<()> {
        let gone = self.shown.as_ref().is_some_and(|s| {
            let far = s.made.as_ref().map_or(f32::INFINITY, |m| flat::dist(eye, m.herd.middle(clock_s)));
            let over = now != Some(&s.now);
            (s.made.is_some() || over) && far > if over { LEAVES_M } else { FAR_M }
        });
        if let Some(s) = self.shown.take_if(|_| gone) {
            for id in s.crowds {
                world.remove_crowd(id);
            }
            for id in s.dust {
                world.particles_mut().stop(id)?;
            }
        }
        Ok(())
    }

    /// It is heard once when it sets out, and by its hooves while it passes.
    fn hear(&mut self, world: &mut World, sounds: &mut Sounds, eye: Vec3, clock_s: f64) -> EngineResult<()> {
        let Some((shown, made)) = self.shown.as_ref().and_then(|s| Some((s, s.made.as_ref()?))) else {
            return Ok(());
        };
        let id = shown.now.id();
        let [x, z] = made.herd.middle(clock_s);
        if self.heard.as_ref() != Some(&id) {
            self.heard = Some(id);
            if clock_s < shown.now.ends_s {
                sounds.event(world, EventMoment::HerdComes, eye, Vec3::new(x, eye.y, z))?;
            }
        }
        if clock_s < shown.now.ends_s && !(0.0..HOOVES_S).contains(&(clock_s - self.hooves_s)) {
            // From the beast nearest the ear.
            let near = (made.herd.beasts.iter().step_by(3))
                .map(|b| made.herd.stride(b, clock_s))
                .map(|s| made.herd.way.beside(s.along_m, s.side_m))
                .min_by(|a, b| flat::dist(eye, *a).total_cmp(&flat::dist(eye, *b)));
            if let Some([x, z]) = near.filter(|&p| flat::dist(eye, p) < HOOVES_M) {
                self.hooves_s = clock_s;
                sounds.event(world, EventMoment::HerdPasses, eye, Vec3::new(x, eye.y - 1.5, z))?;
            }
        }
        Ok(())
    }
}

impl Shown {
    /// A coat's crowd a frame, then a handful of beasts a frame.
    fn come(&mut self, world: &mut World, clock_s: f64) -> EngineResult<()> {
        let Some(made) = &self.made else {
            return Ok(());
        };
        if let Some(a) = made.kinds.get(self.crowds.len()) {
            let mut profile = CrowdProfile::new(a.idle.clone(), a.walk.clone())
                .walk_speed(a.walk_mps.unwrap_or(1.0))
                .poses(a.graze.first().cloned())
                .near(22.0, 5)
                .far(SEEN_M)
                .shadows_within(90.0);
            profile.blend_s = 0.6;
            if let Some(far) = &a.far {
                profile = profile.far_simplified(far.clone());
            }
            self.crowds.push(world.add_crowd(a.model.clone(), profile)?);
            return Ok(());
        }
        let from = self.bodies.len();
        for (b, &kind) in made.herd.beasts.iter().zip(&made.of).skip(from).take(A_FRAME) {
            let (crowd, (small, big)) = (self.crowds[kind], made.kinds[kind].scale);
            let scale = small + (big - small) * b.size;
            let s = made.herd.stride(b, clock_s);
            let [x, z] = made.herd.way.beside(s.along_m, s.side_m);
            let agent = world.add_crowd_agent(crowd, Place::new(x, made.ground.at(s.along_m, s.side_m), z).with_scale(scale))?;
            self.bodies.push(Body { crowd, agent, scale, aside: 0.0, drifts: 0.0, grazing: false });
        }
        Ok(())
    }

    /// Dry ground gives dust, wet ground none.
    fn dusty(&mut self, world: &mut World, herd_is_here: bool) -> EngineResult<()> {
        let rains = world.physical_sky().is_some_and(|s| s.weather.rain > LAYS_DUST);
        if rains || !herd_is_here {
            for id in self.dust.drain(..) {
                world.particles_mut().stop(id)?;
            }
        } else if self.dust.is_empty() {
            for _ in 0..CLOUDS {
                self.dust.push(world.particles_mut().start(dust())?);
            }
        }
        Ok(())
    }

    fn walk(&mut self, world: &mut World, walkers: &[Vec3], clock_s: f64, dt: f32) -> EngineResult<()> {
        let Some(made) = &self.made else {
            return Ok(());
        };
        let (herd, ground) = (&made.herd, &made.ground);
        for ((beast, body), &kind) in herd.beasts.iter().zip(&mut self.bodies).zip(&made.of) {
            let s = herd.stride(beast, clock_s);
            let home = flat::Frame::new(herd.way.beside(s.along_m, s.side_m), s.yaw_deg);
            let to: f32 = (walkers.iter())
                .map(|&w| gives_way(home.to_own(w), body.aside))
                .sum();
            let to = to.clamp(-ROOM_M, ROOM_M);
            glide(&mut body.aside, &mut body.drifts, to, ASIDE, dt);
            let side = s.side_m + body.aside;
            let [x, z] = herd.way.beside(s.along_m, side);
            let place = Place::new(x, ground.at(s.along_m, side), z).with_yaw_deg(s.yaw_deg).with_scale(body.scale);
            world.set_crowd_agent(body.crowd, body.agent, place, s.mps)?;
            let grazing = s.mps < GRAZES_MPS[usize::from(body.grazing)];
            if grazing != body.grazing {
                body.grazing = grazing;
                let pose = made.kinds[kind].graze.first().filter(|_| grazing);
                world.set_crowd_agent_pose(body.crowd, body.agent, pose.map(String::as_str))?;
            }
        }
        let every = herd.beasts.len() / CLOUDS;
        for (i, &id) in self.dust.iter().enumerate() {
            let s = herd.stride(&herd.beasts[i * every + every / 2], clock_s);
            let [x, z] = herd.way.beside(s.along_m, s.side_m);
            let at = Vec3::new(x, ground.at(s.along_m, s.side_m) + 0.3, z);
            world.particles_mut().set_emitter_position(id, at)?;
        }
        Ok(())
    }
}

/// How far aside a beast wants to go for somebody at `[across, ahead]` of its
/// place in the column, when it is `aside` of that place already: so far that
/// they pass at arm's length. It asks from the place, not from where it has
/// gone, or it would come back as soon as it was out of the way.
fn gives_way([across, ahead]: [f32; 2], aside: f32) -> f32 {
    let room = (ROOM_M * ROOM_M - ahead * ahead).max(0.0).sqrt();
    // Right in its way it goes on to the side it chose.
    let from = if across.abs() < 1.0 && aside != 0.0 {
        aside
    } else {
        across
    };
    (room - across.abs()).max(0.0).copysign(from)
}

/// Dust over the backs of the herd.
fn dust() -> ParticleEmitter {
    ParticleEmitter::new(Vec3::ZERO)
        .with_silhouette(ParticleSilhouette::Puff)
        // It takes the sky's light: added up, it would glow.
        .with_blend(ParticleBlend::Alpha)
        .with_shape(ParticleShape::Sphere)
        .with_velocity(Vec3::new(0.3, 0.5, 0.1))
        .with_spread(Vec3::new(1.2, 0.3, 1.2))
        .with_color(rgb(168, 158, 142).with_alpha(0.11))
        .with_secondary_color(rgb(164, 156, 144).with_alpha(0.0))
        .with_size(2.6)
        .with_size_variation(0.5)
        .with_size_over_life(SizeOverLife::Expand)
        .with_turbulence(0.4)
        .with_lifetime(7.0)
        .with_rate(5.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beast_steps_aside_once_and_stays_there_while_somebody_passes() {
        let (mut aside, mut speed) = (0.0, 0.0);
        let mut moved = vec![];
        // Somebody stands still, a little to its left, and it walks past.
        for i in 0..900 {
            let ahead = 8.0 - i as f32 / 60.0;
            let to = gives_way([0.6, ahead], aside);
            glide(&mut aside, &mut speed, to, ASIDE, 1.0 / 60.0);
            moved.push(speed);
        }
        let turns = moved.windows(2).filter(|w| w[0] * w[1] < 0.0).count();
        assert_eq!(turns, 1, "out and back, no more");
        assert!(moved.iter().all(|v| v.abs() < 1.6));
        assert_eq!(gives_way([5.0, 0.0], 0.0), 0.0);
    }

    /// A minute of the great migration, with somebody who walks through it.
    #[test]
    #[ignore = "slow: a hundred beasts for a minute"]
    fn no_beast_of_the_great_herd_jumps_or_shakes() {
        use crate::roaming::{land, Watched, DT};
        let (rules, land) = (solvane_rules::test_rules(), land());
        let line = flat::Frame::new([3700.0, -350.0], 70.0);
        let way: Vec<[f32; 2]> = (-28..=28)
            .map(|i| line.to_world([(i as f32 * 0.4).sin() * 14.0, i as f32 * 30.0]))
            .collect();
        let lasts = rules.events.kinds[&Kind::Migration].lasts_s;
        let at = [way[0][0], land.height(way[0][0], way[0][1]), way[0][1]];
        let now = Happening {
            kind: Kind::Migration,
            at,
            way,
            leg: Default::default(),
            starts_s: 0.0,
            ends_s: lasts,
            level: 12,
        };
        let animals = Livestock::load(solvane_base::repo::game()).unwrap();
        let made = make(&land, &animals.shelf(), &now, &rules.events.herd).unwrap();
        let mut shown = Shown {
            now,
            building: None,
            made: Some(made),
            crowds: vec![],
            bodies: vec![],
            dust: vec![],
        };
        let mut seen = Watched::new();
        for i in 0..3600 {
            let clock_s = lasts * 0.5 + f64::from(i) * f64::from(DT);
            let herd = &shown.made.as_ref().unwrap().herd;
            let beside = (i as f32 * 0.004).sin() * 12.0;
            let [x, z] = herd.way.beside(
                herd.stride(&herd.beasts[3], lasts * 0.5).along_m + 20.0,
                beside,
            );
            let feet = Vec3::new(x, land.drawn_height(x, z), z);
            seen.from(feet + Vec3::Y * 1.7);
            shown.come(&mut seen.world, clock_s).unwrap();
            shown.walk(&mut seen.world, &[feet], clock_s, DT).unwrap();
            seen.frame();
        }
        assert!(shown.bodies.len() > 30);
        seen.calm("the great herd", 0);
    }
}
