//! The white stag as a player sees it, and the hoard it leads to: a low
//! chamber of old stones under moss. Where the stag is comes from the host's
//! word and the clock ([`Host::stag`]).
use super::chest::Chest;
use crate::dungeon::landmarks::hewn::{block, stone_of, SPLIT};
use crate::host::Host;
use crate::sounds::{EventMoment, Sounds};
use crate::title::glide;
use engine::mesh::PreparedMesh;
use engine::parallel::Job;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::noise::Rng;
use solvane_base::ease::smoothstep;
use solvane_base::{angle, flat};
use solvane_rules::happenings::{Happening, Kind};
use std::f32::consts::TAU;
use std::path::Path;
use std::sync::Arc;

/// It is there within this of the eye, and gone beyond the second.
const NEAR_M: f32 = 320.0;
const FAR_M: f32 = 380.0;
/// Larger than its brown kin.
const SCALE: f32 = 1.22;
/// It runs with this clip from this pace on, and walks below it.
const RUNS_MPS: f32 = 2.6;
/// How hard it is drawn round to where it wants to face, standing and at a
/// run ([`glide`]): it gathers its turn and lets it run out. It sets off
/// turned to the side, so the pull grows with its pace: at full strength from
/// the first step it spun round in a fifth of a second.
const TURNS: [f32; 2] = [12.0, 80.0];
/// It never comes round faster than this, degrees a second: a quarter turn
/// in under half a second looked as if it spun on a plate.
const TURNS_DPS: f32 = 110.0;
/// One clip runs over into the next this long: up from grazing to a walk.
const FADES_S: f32 = 0.6;
/// And how hard it is tipped to the slope of the ground.
const TIPS: f32 = 200.0;
/// Its feet are on the ground over this much of it, metres: the drawn ground
/// has a corner every metre, and one point of it would jolt the whole body.
const FEET_M: [f32; 5] = [-1.2, -0.6, 0.0, 0.6, 1.2];
/// How far it stands turned towards whoever follows, and from how far it
/// keeps an eye on them.
const SIDEWAYS_DEG: f32 = 62.0;
const LOOKS_M: f32 = 90.0;
/// Whoever is farther round than this is behind it.
const BEHIND_DEG: f32 = 140.0;
/// The heap over its hoard: how many stones, how wide and how high.
const HEAP: usize = 460;
const WIDE_M: f32 = 3.0;
const HIGH_M: f32 = 1.4;

struct Stag {
    entity: EntityId,
    clip: &'static str,
    yaw: f32,
    pitch: f32,
    /// How fast these two change, degrees a second.
    turning: f32,
    tipping: f32,
}

#[derive(Default)]
pub struct Stags {
    loading: Option<Job<EngineResult<AnimatedModel>>>,
    body: Option<Stag>,
    hoard: Option<Hoard>,
    chest: Option<Chest>,
    /// Whose coming was heard, and the last leg it was heard to set out on.
    heard: Option<(String, u32)>,
}

/// The mound, from the moment the stag is out there.
struct Hoard {
    event: String,
    building: Option<Job<EngineResult<Vec<(PreparedMesh, bool)>>>>,
    foot: Vec3,
    entities: Vec<EntityId>,
}

impl Stags {
    pub fn update(
        &mut self,
        world: &mut World,
        host: &Host,
        sounds: &mut Sounds,
        land: &Arc<Continent>,
        clock_s: f64,
        dt: f32,
    ) -> EngineResult<()> {
        let eye = world.camera().eye();
        let now = host.events().now.as_ref().filter(|n| n.kind == Kind::WhiteStag);
        self.keep_hoard(world, now, land, eye)?;
        let chest = now.map(|n| {
            let (foot, yaw) = chamber(n, land);
            (n.id(), foot, yaw)
        });
        Chest::keep(&mut self.chest, chest, world, host, dt)?;
        let Some((at, way_yaw, mps)) = host.stag().filter(|_| now.is_some_and(|n| clock_s >= n.starts_s)) else {
            return self.gone(world);
        };
        let feet = Vec3::new(at[0], land.drawn_height(at[0], at[1]), at[1]);
        if flat::dist(eye, at) > if self.body.is_some() { FAR_M } else { NEAR_M } {
            return self.gone(world);
        }
        self.come(world, feet, way_yaw)?;
        let follower = (host.players().map(|(_, p)| Vec3::from(p.feet)))
            .min_by(|a, b| a.distance(feet).total_cmp(&b.distance(feet)))
            .filter(|p| p.distance(feet) < LOOKS_M);
        if let Some(body) = &mut self.body {
            body.walk(world, land, feet, way_yaw, mps, follower, dt)?;
        }
        self.hear(world, sounds, eye, feet, now)
    }

    fn come(&mut self, world: &mut World, feet: Vec3, yaw: f32) -> EngineResult<()> {
        if self.body.is_some() {
            return Ok(());
        }
        let Some(job) = &self.loading else {
            self.loading = Some(Job::start("white stag", || Stag::model(&crate::game_root()))?);
            return Ok(());
        };
        if let Some(model) = job.poll() {
            self.loading = None;
            let model = Arc::new(model.map_err(EngineError::InvalidValue)??);
            self.body = Some(Stag::stand(world, model, feet, yaw)?);
        }
        Ok(())
    }

    fn gone(&mut self, world: &mut World) -> EngineResult<()> {
        if let Some(body) = self.body.take() {
            world.despawn(body.entity);
        }
        Ok(())
    }

    /// A call when it first shows, and its hooves as it goes on.
    fn hear(&mut self, world: &mut World, sounds: &mut Sounds, eye: Vec3, feet: Vec3, now: Option<&Happening>) -> EngineResult<()> {
        let Some(now) = now.filter(|_| self.body.is_some()) else {
            return Ok(());
        };
        let this = Some((now.id(), now.leg.to));
        if self.heard != this {
            let known = self.heard.as_ref().is_some_and(|(id, _)| *id == now.id());
            self.heard = this;
            let moment = if known { EventMoment::StagGoes } else { EventMoment::StagCalls };
            sounds.event(world, moment, eye, feet + Vec3::Y * 1.5)?;
        }
        Ok(())
    }

    fn keep_hoard(&mut self, world: &mut World, now: Option<&Happening>, land: &Arc<Continent>, eye: Vec3) -> EngineResult<()> {
        let wanted = now.filter(|n| flat::dist(eye, n.at) < FAR_M);
        if let (None, Some(now)) = (&self.hoard, wanted) {
            let (land, of) = (land.clone(), now.clone());
            self.hoard = Some(Hoard {
                event: now.id(),
                foot: chamber(now, &land).0,
                building: Some(Job::start("old hoard", move || mound(&land, &of))?),
                entities: vec![],
            });
        }
        let Some(h) = &mut self.hoard else {
            return Ok(());
        };
        if let Some(made) = h.building.as_ref().and_then(Job::poll) {
            h.building = None;
            for (mesh, solid) in made.map_err(EngineError::InvalidValue)?? {
                let id = world.place_prepared(mesh, Place::new(h.foot.x, h.foot.y, h.foot.z))?;
                if solid {
                    world.add_body(id, engine::prelude::Body::fixed().shape(BodyShape::Mesh))?;
                }
                h.entities.push(id);
            }
        }
        // It stays after the event until nobody is near to see it go.
        let over = now.is_none_or(|n| n.id() != h.event);
        if h.building.is_none() && flat::dist(eye, h.foot) > if over { NEAR_M * 0.5 } else { FAR_M * 1.1 } {
            for id in std::mem::take(&mut h.entities) {
                world.despawn(id);
            }
            self.hoard = None;
        }
        Ok(())
    }
}

impl Stag {
    fn model(game: &Path) -> EngineResult<AnimatedModel> {
        let dir = game.join("../assets/wildmesh3d");
        let mut model = crate::character::load_model(dir.join("white-stag.glb"), &dir)?;
        for clip in ["Idle", "Walk", "Run"] {
            model.smooth_clip(clip, true)?;
        }
        Ok(model)
    }

    fn stand(world: &mut World, model: Arc<AnimatedModel>, feet: Vec3, yaw: f32) -> EngineResult<Self> {
        let place = Place::new(feet.x, feet.y, feet.z).with_yaw_deg(yaw).with_scale(SCALE);
        let entity = world.spawn_animated_shared(model, place)?;
        world.play_animation(entity, "Idle")?;
        world.set_animation_blend(entity, FADES_S)?;
        Ok(Self { entity, clip: "Idle", yaw, pitch: 0.0, turning: 0.0, tipping: 0.0 })
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(
        &mut self,
        world: &mut World,
        land: &Continent,
        feet: Vec3,
        way_yaw: f32,
        mps: f32,
        follower: Option<Vec3>,
        dt: f32,
    ) -> EngineResult<()> {
        let stands = mps == 0.0;
        // Standing it shows its side and looks round at who comes.
        let to = match follower.filter(|_| stands) {
            Some(p) => {
                let back = angle::turn_deg(way_yaw, flat::yaw_to(feet, p));
                let faced = angle::turn_deg(way_yaw, self.yaw);
                way_yaw + looks_round(back, faced)
            }
            None => way_yaw,
        };
        let to = self.yaw + angle::turn_deg(self.yaw, to);
        let pull = TURNS[0] + (TURNS[1] - TURNS[0]) * smoothstep(0.0, RUNS_MPS * 1.5, mps);
        let before = self.yaw;
        glide(&mut self.yaw, &mut self.turning, to, pull, dt);
        self.turning = self.turning.clamp(-TURNS_DPS, TURNS_DPS);
        self.yaw = before + (self.yaw - before).clamp(-TURNS_DPS * dt, TURNS_DPS * dt);
        let clip = if stands { "Idle" } else if mps < RUNS_MPS { "Walk" } else { "Run" };
        if clip != self.clip {
            self.clip = clip;
            world.play_animation(self.entity, clip)?;
        }
        let own = world.animation_ground_speed(self.entity, clip)?.filter(|_| !stands);
        world.set_animation_speed(self.entity, own.map_or(1.0, |v| (mps / (v * SCALE).max(0.1)).clamp(0.5, 1.8)))?;
        let (height, slope) = footing(land, feet, self.yaw);
        let tip = -slope.atan().to_degrees();
        glide(&mut self.pitch, &mut self.tipping, tip, TIPS, dt);
        let place = Place::new(feet.x, height, feet.z)
            .with_yaw_deg(self.yaw)
            .with_pitch_deg(self.pitch)
            .with_scale(SCALE);
        world.set_place(self.entity, place)
    }
}

/// How far it stands turned from its way towards somebody `back` degrees
/// round from it, when it has turned `faced` already. Who follows is nearly
/// straight behind, where a step to the side changes left into right: it
/// keeps the side it chose until they are clearly on the other.
fn looks_round(back: f32, faced: f32) -> f32 {
    let behind = back.abs() > BEHIND_DEG && faced.abs() > 1.0;
    let side = if behind { faced } else { back };
    back.abs().min(SIDEWAYS_DEG).copysign(side)
}

/// The ground under the whole of its body: how high, and how much it rises
/// ahead (metres a metre).
fn footing(land: &Continent, feet: Vec3, yaw: f32) -> (f32, f32) {
    let (mut sum, mut lean, mut arms) = (0.0, 0.0, 0.0);
    for d in FEET_M {
        let p = flat::ahead(feet.to_array(), yaw, d);
        let h = land.drawn_height(p[0], p[2]) - feet.y;
        sum += h;
        lean += h * d;
        arms += d * d;
    }
    (feet.y + sum / FEET_M.len() as f32, lean / arms)
}

/// The floor of the chamber and the way it opens: towards the last stand.
pub(super) fn chamber(now: &Happening, land: &Continent) -> (Vec3, f32) {
    let [x, _, z] = now.at;
    let nearest = (now.way.iter()).min_by(|a, b| flat::dist(now.at, **a).total_cmp(&flat::dist(now.at, **b)));
    let yaw = nearest.map_or(0.0, |&p| flat::yaw_to(now.at, p));
    (Vec3::new(x, land.drawn_height(x, z), z), yaw)
}

/// A heap of field stones grown over with moss, thrown against a chamber of
/// slabs, its door stone fallen aside. In metres from the chamber's floor.
pub(super) fn mound(land: &Continent, now: &Happening) -> EngineResult<Vec<(PreparedMesh, bool)>> {
    let mut rng = Rng::new(now.seed() ^ 0x40A2D);
    let (foot, yaw) = chamber(now, land);
    let q = Quat::from_rotation_y(yaw.to_radians());
    let ground = |p: Vec3| land.drawn_height(foot.x + p.x, foot.z + p.z) - foot.y;
    let tilted = |r: Quat| [Vec3::X, Vec3::Y, Vec3::Z].map(|a| q * r * a);
    let grey = |rng: &mut Rng| rgb(158, 155, 144).lerp(rgb(214, 208, 192), rng.f32());

    // The chamber: two side slabs a side, a back, a cap that hangs out.
    let mut slabs = Mesh::new();
    let mut slab = |c: Vec3, half: Vec3, r: Quat, rng: &mut Rng| {
        let shade = grey(rng);
        block(&mut slabs, q * c, tilted(r), half, shade, SPLIT, rng)
    };
    for side in [-1.0f32, 1.0] {
        for (z, high) in [(-0.62f32, 0.86f32), (0.5, 0.78)] {
            let lean = Quat::from_rotation_z(side * rng.range([0.03, 0.12]));
            // Let well into the ground, which may slope.
            slab(Vec3::new(side * 0.98, high - 0.47, z), Vec3::new(0.15, high + 0.25, 0.6), lean, &mut rng)?;
        }
    }
    slab(Vec3::new(0.0, 0.62, -1.24), Vec3::new(0.95, 0.85, 0.14), Quat::from_rotation_x(-0.06), &mut rng)?;
    slab(Vec3::new(0.05, 1.52, -0.05), Vec3::new(1.42, 0.17, 1.42), Quat::from_rotation_x(0.07) * Quat::from_rotation_z(-0.05), &mut rng)?;
    // Its door lies where it fell.
    slab(Vec3::new(1.5, 0.14, 2.1), Vec3::new(0.62, 0.1, 0.85), Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.12), &mut rng)?;
    stone_of("split_granite", 1.8, &mut slabs)?;

    // The heap thrown against it: thick at the back and the sides, fallen
    // away before the mouth, the cap left bare.
    let mut heap = Mesh::new();
    let (wave, lump) = (rng.range([0.0, TAU]), rng.range([0.0, TAU]));
    for i in 0..HEAP {
        let turn = rng.range([0.0, TAU]);
        let up = (i as f32 / HEAP as f32).powf(0.9);
        let uneven = 1.0 + 0.16 * (turn * 2.0 + wave).sin() + 0.09 * (turn * 5.0 + lump).sin();
        // Two in five lie deeper, so nothing is seen through between the outer ones.
        let deep = if i % 5 < 2 { rng.range([0.62, 0.9]) } else { rng.range([0.93, 1.06]) };
        let out = WIDE_M * uneven * (1.0 - 0.62 * up * up).max(0.0).sqrt() * deep;
        let p = Vec3::new(turn.sin() * out, 0.0, turn.cos() * out);
        // The mouth and the way to it, and the chamber itself.
        let mouth = p.z > 0.2 && p.x.abs() < 1.25 + 0.3 * p.z;
        if mouth || (p.x.abs() < 1.05 && p.z.abs() < 1.35) {
            continue;
        }
        let world = q * p;
        let c = world.with_y(ground(world).min(0.25) * (1.0 - up) + HIGH_M * up - 0.08);
        let big = rng.range([0.18, 0.32]) + if rng.f32() < 0.15 { 0.2 } else { 0.0 };
        let half = Vec3::new(big * rng.range([0.9, 1.6]), big * rng.range([0.52, 0.8]), big * rng.range([0.8, 1.2]));
        let lean = Quat::from_rotation_y(turn + rng.range([-0.4, 0.4])) * Quat::from_rotation_x((1.0 - up) * 0.6 + rng.range([-0.3, 0.3]));
        let shade = grey(&mut rng);
        block(&mut heap, c, tilted(lean), half, shade, SPLIT, &mut rng)?;
    }
    // Some have rolled off into the grass.
    for _ in 0..46 {
        let (turn, out) = (rng.range([0.0, TAU]), WIDE_M + 0.2 + 3.4 * rng.f32().powi(2));
        let p = Vec3::new(turn.sin() * out, 0.0, turn.cos() * out);
        let big = rng.range([0.07, 0.24]);
        let half = Vec3::new(big * 1.2, big * rng.range([0.5, 0.8]), big);
        let world = q * p;
        let c = world.with_y(ground(world) + half.y * 0.35);
        let lean = Quat::from_rotation_y(rng.range([0.0, TAU])) * Quat::from_rotation_x(rng.range([-0.3, 0.3]));
        let shade = grey(&mut rng);
        block(&mut heap, c, tilted(lean), half, shade, SPLIT, &mut rng)?;
    }
    stone_of("split_granite", 1.3, &mut heap)?;
    for m in [&mut slabs, &mut heap] {
        m.set_growth(Growth { moss: 0.42, lichen: 0.3, stains: 0.25 })?;
    }
    Ok(vec![(slabs.prepare(), true), (heap.prepare(), true)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_its_side_while_somebody_walks_straight_behind() {
        let first = looks_round(179.9, 0.0);
        assert_eq!(first, SIDEWAYS_DEG);
        for back in [-179.9, 179.9, -178.0, -150.0] {
            assert_eq!(looks_round(back, first * 0.5), first);
        }
        assert_eq!(looks_round(-120.0, first), -SIDEWAYS_DEG);
        assert_eq!(looks_round(20.0, first), 20.0);
    }

    /// Seven times it sees somebody come near, runs on and stands again.
    #[test]
    #[ignore = "slow: the land and its stag"]
    fn the_white_stag_neither_jumps_nor_shakes() {
        use crate::roaming::{land, Watched, DT};
        use solvane_rules::happenings::Leg;
        let (land, rules) = (land(), solvane_rules::test_rules());
        let def = &rules.events.stag;
        let line = flat::Frame::new([3700.0, -350.0], 70.0);
        let at = |along: f32| line.to_world([(along * 0.02).sin() * 14.0, along]);
        let on = |p: [f32; 2]| Vec3::new(p[0], land.drawn_height(p[0], p[1]), p[1]);
        let mut seen = Watched::new();
        let model = Arc::new(Stag::model(solvane_base::repo::game()).unwrap());
        let mut stag = Stag::stand(&mut seen.world, model, on(at(0.0)), 70.0).unwrap();
        for i in 0..60 * 7 * 20 {
            let clock_s = f64::from(i) * f64::from(DT);
            // It sets off out of another moment of its rest each time.
            let to = (clock_s / 19.3) as u32;
            let (along, mps) = def.stride(Leg { to, left_s: f64::from(to) * 19.3 }, clock_s);
            let feet = on(at(along));
            let follower = on(at(along - 14.0));
            let yaw = flat::yaw_to(at(along), at(along + 1.0));
            seen.from(follower + Vec3::Y * 1.7);
            stag.walk(&mut seen.world, &land, feet, yaw, mps, Some(follower), DT).unwrap();
            seen.frame();
        }
        seen.calm("the white stag", 0);
    }
}
