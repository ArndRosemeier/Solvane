//! The host owns the discoveries and crossings. Build the client scenery
//! off-thread on first approach from inland, open water or the net pier.
mod bounce;
mod jellies;
mod night;
mod contract;
mod curios;
mod divers;
mod expedition;
mod gardens;
pub(crate) mod kelp;
pub(crate) mod quarter;
mod trail;
pub use expedition::Expedition;
mod fish;
pub(crate) mod reef;
pub(crate) mod skin;
mod rays;
mod shoal;
mod tide;
mod swimmers;
mod turtles;
mod waters;
mod whales;
pub(crate) const SHED: [f32; 2] = [-1804., 3768.];

use engine::{
    parallel::Job,
    prelude::*,
    solids::fit::{fit, FittedBox},
};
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

/// The coin box of the drowned toll gate, where this land has the street.
pub(crate) fn toll_cache(
    c: &Continent,
    rules: &solvane_rules::Rules,
) -> Result<Option<crate::dungeon::delves::treasure::Cache>, String> {
    if Site::locate(c).is_none() {
        return Ok(None);
    }
    let bell = solvane_rules::quests::dives::finds().iter().find(|f| f.kind == "bell");
    bell.map(|f| quarter::toll::takings(c, f.at, rules)).transpose()
}

/// The pier’s wicker basket uses the same forktail as the swimming shoal.
pub(crate) fn forktail() -> EngineResult<Mesh> {
    fish::mesh(0, 0)
}

/// One of the shoals' fish in one pose of its swim, a metre long, for water
/// elsewhere.
pub(crate) fn a_fish(species: usize, phase: usize) -> EngineResult<Mesh> {
    fish::mesh(species, phase)
}

pub(crate) struct Shallows {
    waters: waters::Waters,
    site: Option<Site>,
    loading: Option<Job<EngineResult<Plan>>>,
    scene: Option<trail::Motion>,
}

impl Shallows {
    pub fn new(c: &Continent) -> Self {
        Self {
            waters: Default::default(),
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
        self.waters.update(world, land, self.site, focus, dt)?;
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
            scene.update(world, focus, dt)?;
        }
        Ok(())
    }
}

/// What a swimmer meets in a thing of this scenery. Every model says it when
/// it is made ready: the air dome and the finds on the beach were drawn, had
/// no body, and everybody went through them.
#[derive(Clone, Copy)]
enum Touch {
    /// It stops whoever comes. Its body is read off the model itself, so many
    /// metres fine: a doorway stays open when it is wider than two of them.
    Firm(f32),
    /// It gives way: weed, sea fans.
    Soft,
}

/// Copies of one model that stay where they are put.
struct Batch {
    mesh: PreparedMesh,
    body: Vec<FittedBox>,
    places: Vec<Place>,
}

impl Batch {
    /// Reads the body off the mesh: on a worker, never in a frame.
    fn new(mesh: Mesh, touch: Touch, places: Vec<Place>) -> Self {
        let mesh = mesh.prepare();
        let body = match touch {
            Touch::Firm(cell) => fit(mesh.built(), cell),
            Touch::Soft => vec![],
        };
        Self { mesh, body, places }
    }

    fn spawn(self, world: &mut World, range: f32) -> EngineResult<()> {
        let mut solids = Vec::with_capacity(self.body.len() * self.places.len());
        for place in &self.places {
            for part in &self.body {
                let (at, half) = part.at(place);
                if at.pitch_degrees == 0. && at.roll_degrees == 0. {
                    solids.push(Solid::cuboid(at.position, half, at.yaw_degrees));
                } else {
                    // (A solid stands upright. What has toppled is a box.)
                    world.add_collider_box(at, half)?;
                }
            }
        }
        world.add_solids(solids)?;
        let soft = self.body.is_empty();
        let id = lay(world, self.mesh, &self.places, range)?;
        passable(world, id, soft)
    }
}

fn lay(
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

/// Tells the finder of walk-through things that this one gives way on purpose.
fn passable(world: &mut World, id: LodId, soft: bool) -> EngineResult<()> {
    for level in world.lod_levels(id)? {
        world.set_passable(level, soft)?;
    }
    Ok(())
}

/// Copies of something small that gets its places later and moves: fish,
/// bubbles, starfish. Nobody bumps into them.
fn adrift(world: &mut World, mesh: PreparedMesh, range: f32) -> EngineResult<LodId> {
    let id = lay(world, mesh, &[], range)?;
    passable(world, id, true)?;
    Ok(id)
}

struct Plan {
    trail: trail::Trail,
    shell: Batch,
    buoy: Batch,
    rocks: Vec<Batch>,
    grass: Vec<Batch>,
}

impl Plan {
    fn prepare(c: &Continent, site: Site) -> EngineResult<Self> {
        let gardens = gardens::Gardens::plant(c, site)?;
        let p = site.bed;
        let shell = Place::new(p.x, p.y, p.z).with_yaw_deg(-90.);
        let buoy = Place::new(p.x, site.sea, p.z);
        Ok(Self {
            trail: trail::Trail::prepare(c)?,
            rocks: gardens.rock,
            grass: gardens.grass,
            shell: Batch::new(contract::model()?, Touch::Firm(0.2), vec![shell]),
            buoy: Batch::new(reef::buoy()?, Touch::Firm(0.2), vec![buoy]),
        })
    }

    fn spawn(self, world: &mut World) -> EngineResult<trail::Motion> {
        self.shell.spawn(world, 55.)?;
        self.buoy.spawn(world, 145.)?;
        for rock in self.rocks {
            rock.spawn(world, 55.)?;
        }
        for patch in self.grass {
            patch.spawn(world, 40.)?;
        }
        self.trail.spawn(world)
    }
}

#[cfg(test)]
mod tests;
