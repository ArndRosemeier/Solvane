//! The host owns the discoveries and crossings. Build the client scenery
//! off-thread on first approach from inland, open water or the net pier.
mod contract;
mod curios;
mod divers;
mod expedition;
mod kelp;
mod quarter;
mod trail;
pub use expedition::Expedition;
mod fish;
mod reef;
mod shoal;
pub(crate) const SHED: [f32; 2] = [-1804., 3768.];

use engine::{parallel::Job, prelude::*};
use solvane_areas::continent::Continent;
use solvane_base::rng::Rng;
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Site {
    bed: Vec3,
    sea: f32,
}

impl Site {
    fn locate(c: &Continent) -> Option<Self> {
        if c.map.id != "veridia" {
            return None;
        }
        let [beach, z] = c.map.places.iter().find(|p| p.id == "salvage_beach")?.at;
        let x = beach + 90.;
        let sea = c.water_level(x, z)?;
        let bed = Vec3::new(x, c.height(x, z), z);
        (sea - bed.y > 2.5).then_some(Self { bed, sea })
    }

    fn surface(self) -> Vec3 {
        self.bed.with_y(self.sea)
    }
}

/// The same cover in a hosted, dedicated or solo world, even without scenery.
pub fn book(c: &Continent) -> Option<[f32; 3]> {
    Site::locate(c).map(|site| (site.bed + Vec3::Y * contract::COVER_Y).to_array())
}

/// The pier’s wicker basket uses the same forktail as the swimming shoal.
pub(crate) fn forktail() -> EngineResult<Mesh> {
    fish::mesh(0, 0)
}

pub(crate) struct Shallows {
    site: Option<Site>,
    loading: Option<Job<EngineResult<Plan>>>,
    scene: Option<Scene>,
}

impl Shallows {
    pub fn new(c: &Continent) -> Self {
        Self {
            site: Site::locate(c),
            loading: None,
            scene: None,
        }
    }

    pub fn update(
        &mut self,
        world: &mut World,
        land: &Arc<Continent>,
        focus: Vec3,
        dt: f32,
    ) -> EngineResult<()> {
        let Some(site) = self.site else { return Ok(()) };
        let distance = site.surface().distance(focus);
        if self.scene.is_none()
            && self.loading.is_none()
            && (distance < 350. || focus.distance(Vec3::new(-1930., 0., 3460.)) < 185.)
        {
            let land = land.clone();
            self.loading = Some(
                Job::start("Salvage Beach", move || Plan::prepare(&land, site))
                    .map_err(|e| EngineError::InvalidValue(e.to_string()))?,
            );
        }
        if let Some(result) = self.loading.as_ref().and_then(Job::poll) {
            self.loading = None;
            self.scene = Some(result.map_err(EngineError::InvalidValue)??.spawn(world)?);
        }
        if let Some(scene) = &mut self.scene {
            scene.trail.update(world, focus, dt)?;
            if distance < 65. {
                scene.update(world, focus, dt)?;
            }
        }
        Ok(())
    }
}

struct Batch {
    mesh: PreparedMesh,
    places: Vec<Place>,
}

fn instance(
    world: &mut World,
    mesh: PreparedMesh,
    places: &[Place],
    range: f32,
) -> EngineResult<LodId> {
    let id = world.spawn_lod_prepared(vec![(mesh, range)])?;
    for entity in world.lod_levels(id)? {
        world.set_casts_shadow(entity, false)?;
    }
    world.set_lod_places(id, places)?;
    Ok(id)
}

struct Plan {
    trail: trail::Trail,
    site: Site,
    shell: PreparedMesh,
    buoy: PreparedMesh,
    rocks: Vec<Batch>,
    grass: Vec<Batch>,
    poses: Vec<PreparedMesh>,
}

impl Plan {
    fn prepare(c: &Continent, site: Site) -> EngineResult<Self> {
        let mut rng = Rng::new(1931);
        let mut rocks = Vec::new();
        let mut grass = Vec::new();
        for seed in 1..=4 {
            rocks.push(Batch {
                mesh: reef::outcrop(seed)?.prepare(),
                places: Vec::new(),
            });
            grass.push(Batch {
                mesh: reef::grass(seed)?.prepare(),
                places: Vec::new(),
            });
        }
        // The channel opens west, all the way to the Good Aunt. Keep
        // everything rooted outside the swimming and ascent lanes.
        for side in [-1., 1.] {
            for i in 0..15 {
                let x = site.bed.x - 13. + 1.48 * i as f32 + rng.range([-0.25, 0.25]);
                let z = site.bed.z + side * rng.range([3.35, 5.25]);
                let place = Place::new(x, c.height(x, z), z)
                    .with_yaw_deg(rng.range([0., 360.]))
                    .with_scale(rng.range([0.72, 1.18]));
                rocks[rng.count([0, 3]) as usize].places.push(place);
            }
            for _ in 0..19 {
                let x = site.bed.x + rng.range([-20., 8.]);
                let z = site.bed.z + side * rng.range([2.6, 6.6]);
                for _ in 0..6 {
                    let x = x + rng.range([-0.76, 0.76]);
                    let z = z + rng.range([-0.48, 0.48]);
                    let place = Place::new(x, c.height(x, z), z)
                        .with_yaw_deg(rng.range([-30., 30.]))
                        .with_scale(rng.range([0.66, 1.16]));
                    grass[rng.count([0, 3]) as usize].places.push(place);
                }
            }
        }
        let mut poses = Vec::new();
        for species in 0..3 {
            for phase in 0..fish::PHASES {
                poses.push(fish::mesh(species, phase)?.prepare());
            }
        }
        Ok(Self {
            site,
            trail: trail::Trail::prepare(c)?,
            rocks,
            grass,
            poses,
            shell: contract::model()?.prepare(),
            buoy: reef::buoy()?.prepare(),
        })
    }

    fn spawn(self, world: &mut World) -> EngineResult<Scene> {
        let p = self.site.bed;
        instance(
            world,
            self.shell,
            &[Place::new(p.x, p.y, p.z).with_yaw_deg(-90.)],
            55.,
        )?;
        instance(
            world,
            self.buoy,
            &[Place::new(p.x, self.site.sea, p.z)],
            145.,
        )?;
        for rock in self.rocks {
            instance(world, rock.mesh, &rock.places, 55.)?;
        }
        let mut grass = Vec::new();
        for patch in self.grass {
            grass.push((
                instance(world, patch.mesh, &patch.places, 40.)?,
                patch.places,
            ));
        }
        let mut poses = Vec::new();
        for mesh in self.poses {
            poses.push((instance(world, mesh, &[], 40.)?, Vec::new()));
        }
        Ok(Scene {
            trail: self.trail.spawn(world)?,
            grass,
            poses,
            fish: shoal::stock(self.site),
            elapsed: 0.,
            time: 0.,
        })
    }
}

struct Scene {
    trail: trail::Motion,
    grass: Vec<(LodId, Vec<Place>)>,
    poses: Vec<(LodId, Vec<Place>)>,
    fish: Vec<shoal::Fish>,
    time: f32,
    elapsed: f32,
}

impl Scene {
    fn update(&mut self, world: &mut World, focus: Vec3, dt: f32) -> EngineResult<()> {
        self.elapsed += dt;
        if self.elapsed < 1. / 25. {
            return Ok(());
        }
        let step = std::mem::take(&mut self.elapsed).min(0.15);
        self.time += step;
        for (id, patch) in &mut self.grass {
            for tuft in patch.iter_mut() {
                tuft.roll_degrees =
                    9. * (self.time * 1.35 + tuft.position.x * 0.68 + tuft.position.z * 0.2).sin();
            }
            world.set_lod_places(*id, patch)?;
        }
        for (_, batch) in &mut self.poses {
            batch.clear();
        }
        for f in &mut self.fish {
            let (index, place) = f.swim(self.time, step, focus);
            self.poses[index].1.push(place);
        }
        for (id, batch) in &self.poses {
            world.set_lod_places(*id, batch)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
