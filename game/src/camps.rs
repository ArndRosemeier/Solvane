//! Mob camps that are places: a cook fire, hide lean-tos, a bone totem,
//! standing stones (`encounters.json`: a camp with a `site`).
//!
//! Engine lays a camp out from its seed (`settlement::camp`) and says where
//! its people sit, sleep and keep watch. This file is the seam between that
//! plan and the game: the host settles the camp's mobs on those spots
//! ([`spawn`], Engine-free), the land wears its ground bare and keeps trees
//! off it ([`CampGrounds`]), mobs walk round its fire and logs ([`block`]),
//! and the world gets its meshes, colliders, flames, smoke, light and
//! crackle ([`dress`]).

use crate::encounters::{Camp, CampSite, CreatureLooks, Patrol};
use crate::host::{Host, LifeLook, Mob, Spot};
use crate::nav::WalkMap;
use engine::prelude::*;
use engine::settlement::camp::{plan_bivouac, BivouacSite, CampPlan, CampSpotKind};
use engine::settlement::draw::{spawn_camp, spawn_camp_solids};
use solvane_areas::noise;
use solvane_rules::world_rules::SpotKind;

/// How weathered a camp's wood and hides look (0 new .. 1 old).
const AGE: f32 = 0.45;
/// Trees and rocks keep this far outside a camp's own ground (m).
const CLEAR_M: f32 = 2.5;
/// A gnoll's half width, for the ways round a camp's solids (m).
const WALKER_M: f32 = 0.3;

/// The plan of `camp`'s site on ground `height`; `None` for a camp that is
/// no place.
pub fn plan(camp: &Camp, height: &(dyn Fn(f64, f64) -> f64 + Sync)) -> Option<CampPlan> {
    match camp.site.as_ref()? {
        CampSite::Bivouac {
            seed,
            shelters,
            totem,
            stones,
        } => {
            let mut site = BivouacSite::new(
                *seed,
                camp.at[0] as f64,
                camp.at[1] as f64,
                *shelters,
                height,
            );
            site.totem = *totem;
            site.stones = *stones;
            Some(plan_bivouac(&site))
        }
    }
}

/// The plan's spots as the host keeps them.
pub fn spots(plan: &CampPlan) -> Vec<Spot> {
    plan.spots
        .iter()
        .map(|s| {
            let kind = match s.kind {
                CampSpotKind::Sit => SpotKind::Sit,
                CampSpotKind::Sleep => SpotKind::Sleep,
                CampSpotKind::Guard => SpotKind::Guard,
                CampSpotKind::Cook => SpotKind::Cook,
                CampSpotKind::Chant => SpotKind::Chant,
                CampSpotKind::Stand => SpotKind::Stand,
            };
            Spot::new(
                kind,
                [s.x as f32, s.y as f32, s.z as f32],
                (s.yaw as f32).to_degrees(),
            )
        })
        .collect()
}

/// What mob `m`'s model can do in a camp (`looks/creatures.json` `life`).
pub fn life_look(looks: &CreatureLooks, m: &Mob) -> Result<LifeLook, String> {
    let models = looks.models_of(&m.creature).map_err(|e| e.to_string())?;
    let model = &looks.models[&models[m.variant % models.len()]];
    Ok(LifeLook {
        can: model.life.keys().copied().collect(),
        walk_mps: model.walk_mps * model.scale,
    })
}

/// The plans of the camps that are places, on ground `height`.
pub fn plans(camps: &[Camp], height: impl Fn(f32, f32) -> f32 + Sync) -> Vec<CampPlan> {
    let ground = |x: f64, z: f64| height(x as f32, z as f32) as f64;
    camps.iter().filter_map(|c| plan(c, &ground)).collect()
}

/// Puts `camps` in the host's world, settles the mobs of every camp that
/// is a place on its spots, sets the patrols on their way and lets the
/// camps that may sleep (`Camp::sleeps`) sleep while nobody is near. `height(x, z)` is the land the places
/// are built on; `floor(x, z, y)` is where a mob stands (`Host::spawn_camps`).
pub fn spawn(
    host: &mut Host,
    camps: Vec<Camp>,
    looks: &CreatureLooks,
    height: impl Fn(f32, f32) -> f32 + Sync,
    floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
) -> Result<(), String> {
    let ground = |x: f64, z: f64| height(x as f32, z as f32) as f64;
    let plans: Vec<Option<CampPlan>> = camps.iter().map(|c| plan(c, &ground)).collect();
    let first = host.camps().len();
    let patrols: Vec<Option<Patrol>> = camps.iter().map(|c| c.patrol.clone()).collect();
    let sleepy: Vec<usize> = (camps.iter().enumerate())
        .filter(|(_, c)| c.sleeps)
        .map(|(i, _)| first + i)
        .collect();
    host.spawn_camps(camps, &floor)?;
    for (i, p) in plans.iter().enumerate() {
        if let Some(p) = p {
            host.settle_camp(first + i, spots(p), |m| life_look(looks, m))?;
        }
    }
    for (i, p) in patrols.iter().enumerate() {
        if let Some(p) = p {
            host.start_patrol(
                first + i,
                p,
                |x, z| floor(x, z, None),
                |m| life_look(looks, m),
            )?;
        }
    }
    // The world plan's camps sleep until a player comes near.
    host.let_camps_sleep(sleepy);
    Ok(())
}

/// Mobs walk round what stands in the camps (fires, logs, totems, stones).
pub fn block(walk: &mut WalkMap, plans: &[CampPlan]) {
    for p in plans {
        for s in p.solids() {
            let r = s.radius as f32 + WALKER_M;
            walk.block_box([s.foot[0] as f32, s.foot[2] as f32], [r, r], 0.0);
        }
    }
    // Its spots are made to be stood on, also the bed beside a post.
    for p in plans {
        for s in &p.spots {
            walk.open_at(s.x as f32, s.z as f32);
        }
    }
}

/// The ground of the camps, for the land: worn bare where it is trodden,
/// no trees or rocks on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CampGrounds {
    /// Trodden circles: x, z, radius (m).
    trodden: Vec<[f32; 3]>,
    /// Each camp's own ground: x, z, radius (m).
    own: Vec<[f32; 3]>,
}

impl CampGrounds {
    pub fn new(plans: &[CampPlan]) -> Self {
        let mut g = CampGrounds::default();
        for p in plans {
            for t in &p.trodden {
                g.trodden.push([t[0] as f32, t[1] as f32, t[2] as f32]);
            }
            let reach = p
                .pieces
                .iter()
                .map(|q| (q.x - p.centre[0]).hypot(q.z - p.centre[1]))
                .fold(p.radius, f64::max);
            g.own
                .push([p.centre[0] as f32, p.centre[1] as f32, reach as f32]);
        }
        g
    }

    /// How bare the ground is worn at (x, z): 0 untouched .. 1 bare earth.
    /// Ragged at the edge, so no camp sits on a drawn circle.
    pub fn worn(&self, x: f32, z: f32) -> f32 {
        let mut w: f32 = 0.0;
        for t in &self.trodden {
            let d = (x - t[0]).hypot(z - t[1]);
            if d > t[2] + 2.0 {
                continue;
            }
            let ragged = noise::fbm2(0xCA3B, x * 0.45, z * 0.45, 3) * 0.9;
            let edge = t[2] + ragged;
            w = w.max(1.0 - noise::smoothstep(edge - 1.6, edge + 0.4, d));
        }
        w
    }

    /// Whether (x, z) is a camp's own ground (no wild trees or rocks).
    pub fn clear(&self, x: f32, z: f32) -> bool {
        self.own
            .iter()
            .any(|c| (x - c[0]).hypot(z - c[1]) < c[2] + CLEAR_M)
    }
}

/// What [`dress`] put into the world.
#[derive(Debug, Default)]
pub struct CampDress {
    /// Where the fires burn.
    pub fires: Vec<Vec3>,
    pub solids: usize,
}

/// Builds the camps in the world: meshes (near and far), colliders, and at
/// each fire flames, smoke that shows from afar and firelight (its sound:
/// `Sounds::add_emitter("campfire", ..)` at each of `CampDress::fires`).
pub fn dress(
    world: &mut World,
    plans: &[CampPlan],
    height: &(dyn Fn(f64, f64) -> f64 + Sync),
) -> EngineResult<CampDress> {
    let mut out = CampDress::default();
    for p in plans {
        spawn_camp(world, p, height, AGE)?;
        out.solids += spawn_camp_solids(world, p)?.len();
        for f in p.fires() {
            let at = Vec3::new(f[0] as f32, f[1] as f32, f[2] as f32);
            world
                .particles_mut()
                .start(ParticleEmitter::flames(at, 0.45))?;
            world
                .particles_mut()
                .start(ParticleEmitter::smoke(at + Vec3::Y * 0.7, 0.5))?;
            world.add_lamp(Lamp::fire(at + Vec3::Y * 0.8).intensity(7.0).range(11.0))?;
            out.fires.push(at);
        }
    }
    Ok(out)
}
