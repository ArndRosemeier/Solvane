//! Towns from the world map: each settlement place of
//! `data/world/<continent>/map.json` becomes an Engine [`TownSite`], which
//! `engine::settlement::town::plan_town` lays out and `spawn_town` draws.
//!
//! How a place reads (agreed with the world plan, 2026-12-07):
//! `footprint_m` is the town's radius; `size` names an Engine size
//! (waystation 0, hamlet 1, village 2, town 3, capital 4); `culture` names
//! how its people build ([`WorldMap::town_recipe`]); the gates face the map's roads, so a
//! road line that leaves the footprint is a road out of town ([`road_dirs`]).
//! A place's `wall` walls it (stone or a palisade), its `districts` are
//! quarters of other peoples, its `harbour` names the shore (a harbour is
//! planned only where `TownSite::water` says the sea is: the continent's
//! water function, when it lands). An `orc_fortress` is an orc war town
//! (Grom-Vash: Engine's `Culture::orc_fortress`, with its arena and war
//! dressing); intentional camps and ruins (`orc_camp`,
//! `camp`, `ruin`) give no site.

pub(crate) mod landmarks;
pub(crate) mod palace;
pub use palace::Onlooker;
pub use landmarks::athenaeum::{cellar_light, under_dome};
pub use landmarks::holds::hold_light;
pub(crate) use landmarks::athenaeum::archive_seat;
pub use moment::Moment;
pub(crate) mod canopy;
pub(crate) mod architecture;
mod courts;
mod effects;
mod moment;
mod openings;
#[cfg(test)]
mod inn_stairs;
mod wear;
#[cfg(test)]
mod district_tests;
#[cfg(test)]
mod faults;

use crate::dungeon::delves::treasure::{Cache, CacheLook, Fixed};
use engine::prelude::*;
use engine::settlement::building::WALL_THICK;
use engine::settlement::draw::{
    chimney_tops, prepare_town, HandOver, PreparedTown, SpawnedTown, TownLook,
};
use engine::settlement::farmland::farmland_reach;
use engine::settlement::geom2::point_in_poly;
use engine::settlement::ground::{TownGround, TownGroundStyle, TownPaint};
use engine::settlement::harbour::HarbourSite;
use engine::settlement::interior::{
    enterable, interior_lamps, plan_interior, InteriorFixtureKind, InteriorPlan, InteriorUse,
};
use engine::settlement::solids::town_solids_on;
use engine::settlement::town::plan_town;
use engine::settlement::town::TownPlan;
use engine::settlement::town::{
    BuildingForm, BuildingKind, Culture, District, GroundFn, TownBuilding, TownSite, WallRules,
};
use engine::settlement::town_wall::beacons;
use engine::settlement::town_wall::Rampart;
use solvane_rules::fight::Depths;
use solvane_areas::continent::Continent;
use solvane_areas::height_memo::Remembered;
use solvane_areas::world::{Architecture, Place, TownCulture, WorldMap};
use solvane_base::flat;
use solvane_rules::Rules;
use std::sync::{Arc, OnceLock};

/// Translate the validated style for either a settlement or its quarter.
fn culture(style: &Architecture<'_>) -> Culture {
    let mut c = match style.base() {
        TownCulture::Human => Culture::human(),
        TownCulture::Halfling => Culture::halfling(),
        TownCulture::Coastal => Culture::coastal(),
        TownCulture::Frontier => Culture::frontier(),
        TownCulture::Dwarf => Culture::dwarf(),
        TownCulture::Elf => Culture::elf(),
        TownCulture::Sylvan => Culture {
            name: "sylvan".into(),
            ..Culture::frontier()
        },
        TownCulture::OrcFortress => Culture::orc_fortress(),
    };
    if let Some(p) = style.palette() {
        for (src, dest) in [
            (&p.stones, &mut c.stones),
            (&p.paints, &mut c.paints),
            (&p.washes, &mut c.washes),
            (&p.timbers, &mut c.timbers),
        ] {
            if !src.is_empty() {
                dest.clone_from(src);
            }
        }
        if let Some(share) = p.copper_roofs {
            use engine::settlement::town::RoofCover;
            // Keep the relative mix of the remaining roof materials.
            c.covers.retain(|(kind, _)| *kind != RoofCover::Copper);
            let sum = c.covers.iter().map(|(_, weight)| weight).sum::<f64>();
            if sum > 0. {
                for (_, weight) in &mut c.covers {
                    *weight *= (1. - share) / sum;
                }
            }
            c.covers.retain(|(_, weight)| *weight > 0.);
            if share > 0. || c.covers.is_empty() {
                c.covers.insert(0, (RoofCover::Copper, if sum > 0. { share } else { 1. }));
            }
        }
        c.arcades = p.arcades.unwrap_or(c.arcades);
        c.balconies = p.balconies.unwrap_or(c.balconies);
        c.spires = p.spires.unwrap_or(c.spires);
        c.pointed = p.pointed.unwrap_or(c.pointed);
        c.ashlar = p.ashlar.unwrap_or(c.ashlar);
        c.crested = p.crested.unwrap_or(c.crested);
        c.wall_stairs = p.wall_stairs.unwrap_or(c.wall_stairs);
    }
    c
}

/// The ways (radians, atan2(z, x)) the map's roads leave a town of radius
/// `r` at `place`: where each road line crosses the circle round it.
/// Crossings closer than 25° to one before share its gate.
pub fn road_dirs(map: &WorldMap, place: &Place, r: f64) -> Vec<f64> {
    let (cx, cz) = (place.at[0] as f64, place.at[1] as f64);
    let inside = |p: [f32; 2]| (p[0] as f64 - cx).hypot(p[1] as f64 - cz) < r;
    let mut dirs: Vec<f64> = Vec::new();
    for road in &map.roads {
        for w in road.line.windows(2) {
            let (a, b) = (w[0], w[1]);
            if inside(a) == inside(b) {
                continue;
            }
            // Where the segment meets the circle.
            let (ax, az) = (a[0] as f64 - cx, a[1] as f64 - cz);
            let (dx, dz) = (b[0] as f64 - a[0] as f64, b[1] as f64 - a[1] as f64);
            let (qa, qb, qc) = (
                dx * dx + dz * dz,
                2.0 * (ax * dx + az * dz),
                ax * ax + az * az - r * r,
            );
            let disc = (qb * qb - 4.0 * qa * qc).max(0.0).sqrt();
            let t = [(-qb - disc) / (2.0 * qa), (-qb + disc) / (2.0 * qa)]
                .into_iter()
                .find(|t| (0.0..=1.0).contains(t))
                .unwrap_or(0.5);
            let dir = (az + dz * t).atan2(ax + dx * t);
            let near = dirs.iter().any(|&d| {
                let diff = (d - dir + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                diff.abs() < 25f64.to_radians()
            });
            if !near {
                dirs.push(dir);
            }
        }
    }
    dirs
}

/// A seed for a place from the map's seed and the place's id.
fn place_seed(map: &WorldMap, place: &Place) -> u32 {
    engine::rng::name_hash32(map.seed as u32, &place.id)
}

/// The town site of a settlement place on `height`, or `None` when the
/// place is not a town Engine builds.
pub fn town_site<'a>(map: &WorldMap, place: &Place, height: GroundFn<'a>) -> Option<TownSite<'a>> {
    let recipe = map
        .town_recipe(place)
        .expect("WorldMap::load checked town styles")?;
    let mut site = TownSite::new(
        place_seed(map, place),
        place.at[0] as f64,
        place.at[1] as f64,
        recipe.size,
        height,
    );
    let r = place.footprint_m.map(|f| f as f64);
    site.radius = r;
    let dirs = road_dirs(map, place, r.unwrap_or(120.0) * 1.15);
    if !dirs.is_empty() {
        site.roads = Some(dirs);
    }
    site.culture = culture(&recipe.style);
    if let Some(w) = &place.wall {
        let palisade = w.kind == "palisade";
        site.culture.rampart = if palisade {
            Rampart::Palisade
        } else {
            Rampart::Stone
        };
        site.wall = Some(WallRules {
            out: if palisade { 8.0 } else { 10.0 },
            height: w
                .height_m
                .map_or(if palisade { 4.6 } else { 8.0 }, |h| h as f64),
            every: w
                .towers_every_m
                .map_or(if palisade { 38.0 } else { 55.0 }, |e| e as f64),
        });
    }
    site.districts = recipe
        .quarters
        .into_iter()
        .map(|(q, style)| {
            // A compass bearing (0 north = -z, 90 east = +x) as atan2(z, x).
            let b = (q.bearing_deg as f64).to_radians();
            District {
                culture: culture(&style),
                dir: (-b.cos()).atan2(b.sin()),
                spread: (q.spread_deg as f64).to_radians(),
                from: q.from as f64,
            }
        })
        .collect();
    // Fields, meadows and farmsteads round the town, out to its farm edge.
    site.farmland = recipe.farmland;
    site.harbour = place.harbour.as_ref().map(|h| HarbourSite {
        x: h.at[0] as f64,
        z: h.at[1] as f64,
        dx: h.out[0] as f64,
        dz: h.out[1] as f64,
    });
    Some(site)
}

/// How near (m) the player starts for a town to be drawn behind the loading screen.
pub const NEAR_M: f32 = 900.0;
/// The permanent, host-owned lower sight on the Concord Span.
pub use solvane_rules::quests::fixtures::TIDE_DIAL;
/// How near (m) the player comes before a town starts to be built in the
/// background while the game runs. Once built it waits until the player is
/// within [`NEAR_M`]: drawn earlier, its thousand pieces only cost frames
/// (Solvane 0.114 drew towns from 1800 m: 104 fps fell to 64 on the PC).
pub const PREPARE_M: f32 = 2.0 * NEAR_M;
/// A built town nobody came near is let go past this (m), to free its memory.
const FORGET_M: f32 = PREPARE_M + 300.0;
mod collection;
pub(crate) use collection::distance as view_distance;

/// The chest the fitters left behind their winch, under the road of the
/// Concord Span.
pub(crate) fn concord_cache(land: &Continent, rules: &Rules) -> Result<Option<Cache>, String> {
    let Some(at) = landmarks::Concord::find(land).map(landmarks::Concord::strongbox) else {
        return Ok(None);
    };
    let chest = Fixed {
        id: "concord_strongbox",
        at: at.to_array(),
        yaw_deg: 270.,
        level: 6,
        look: CacheLook::Kept(solvane_areas::dungeon::ChestLook::SeaChest),
        salt: 0x434f4e43,
    };
    chest.fill(land, rules).map(Some)
}

/// The smugglers' pay chest under the sail in Contraband Cove.
pub(crate) fn cove_cache(land: &Continent, rules: &Rules) -> Result<Option<Cache>, String> {
    let Some(at) = landmarks::pay_chest::stands(land) else {
        return Ok(None);
    };
    let chest = Fixed {
        id: "cove_pay_chest",
        at: at.to_array(),
        yaw_deg: 0.,
        level: 7,
        look: CacheLook::PayChest,
        salt: 0x50_41_59,
    };
    chest.fill(land, rules).map(Some)
}

pub(crate) use landmarks::pay_chest::{prepare as pay_chest, HINGE as PAY_CHEST_HINGE, SIZE as PAY_CHEST};

/// The Concord Span by itself, for its calibration scene: everything of it
/// put into `world` at once. Returns its northern foot.
pub fn spawn_concord(world: &mut World, land: &Continent) -> EngineResult<Vec3> {
    let span = landmarks::Concord::find(land)
        .ok_or_else(|| EngineError::InvalidValue("this map has no Concord Span".into()))?;
    let mut art = landmarks::Art::default();
    span.build(&mut art, land)?;
    let mut here = Here::default();
    let mut materials = landmarks::TownMaterials::default();
    for p in std::mem::take(&mut art.lanterns) {
        world.add_lamp(Lamp::point(p, rgb(255, 176, 92), 9.0, 14.0))?;
    }
    while !art.spawn_some(world, &mut here, &mut materials, 64)? {}
    Ok(span.foot())
}

/// One landmark by itself, with its lamps, its fire and its moving parts:
/// for looking at it without a town round it (example `sights`).
pub struct Sight(Here);

impl Sight {
    pub fn spawn(world: &mut World, name: &str, at: engine::prelude::Place) -> EngineResult<Self> {
        if name == "sylvaris_summit" {
            return Self::summit(world, at);
        }
        let mut art = landmarks::Art::default();
        landmarks::sight(name, at, &mut art)?;
        Self::of(world, art)
    }

    /// The summit of Sylvaris and its inverted palace, in the canopy's metres.
    fn summit(world: &mut World, at: engine::prelude::Place) -> EngineResult<Self> {
        let done = canopy::carvings()?;
        let mut materials = landmarks::TownMaterials::default();
        for mesh in done.opaque {
            world.place_prepared(mesh, at)?;
        }
        let (clear, stained) = (materials.glass(world)?, materials.stained(world)?);
        for (panes, glass) in [(done.panes, clear), (done.stained, stained)] {
            for mesh in panes {
                let id = world.place_prepared(mesh, at)?;
                world.set_custom_material(id, glass)?;
                world.set_casts_shadow(id, false)?;
            }
        }
        // The second shutter of the gallery, closed.
        let leaf = canopy::Shutter::prepare()?;
        for s in [-1., 1.] {
            let hinge = at.position + Vec3::new(169., 102.84, 374. + 1.5 * s);
            let place = engine::prelude::Place::new(hinge.x, hinge.y, hinge.z).with_yaw_deg(90. * s);
            for mesh in &leaf.carved {
                world.place_prepared(mesh.clone(), place)?;
            }
            for mesh in &leaf.glass {
                let id = world.place_prepared(mesh.clone(), place)?;
                world.set_custom_material(id, stained)?;
            }
        }
        Ok(Self(Here::default()))
    }

    /// Surveyed in the same frame as the wells. Return the rotunda for
    /// cameras authored in the palace's own metres.
    pub fn thirteenth_hour(world: &mut World, land: &Continent) -> EngineResult<(Self, Vec3)> {
        let house = palace::Palace::survey(land).ok_or_else(||
            EngineError::InvalidValue("The Thirteenth Hour needs Cinderwick".into()))?;
        let mut art = landmarks::Art::default();
        art.palace = Some(Box::new(house.build()?));
        let mut sight = Self::of(world, art)?;
        let mut life = palace::Life::prepare(&house)?;
        while !life.enter(world)? {}
        sight.0.life = Some(life);
        Ok((sight, house.origin))
    }

    /// What stands round Solkara's great stair, on the land it is built for.
    pub fn solkara(world: &mut World, land: &Continent) -> EngineResult<Self> {
        let mut art = landmarks::Art::default();
        landmarks::solkara::build(land, &mut art)?;
        Self::of(world, art)
    }

    fn of(world: &mut World, mut art: landmarks::Art) -> EngineResult<Self> {
        let mut here = Here::default();
        let mut materials = landmarks::TownMaterials::default();
        for p in std::mem::take(&mut art.lanterns) {
            here.effects.light(world, Lamp::point(p, rgb(255, 212, 170), 3.5, 9.).flicker(0.15))?;
        }
        while !art.spawn_some(world, &mut here, &mut materials, 64)? {}
        Ok(Self(here))
    }

    /// [`Self::tick`] for a landmark that answers to who looks at it. Returns the sounds that begin.
    pub fn tick_for(
        &mut self,
        world: &mut World,
        dt: f32,
        daylight: f32,
        now: Moment,
        who: palace::Onlooker<'_>,
    ) -> EngineResult<Vec<(&'static str, Vec3)>> {
        let mut heard = vec![];
        self.tick(world, dt, daylight, now)?;
        self.0.live(world, dt, daylight, now, who, &mut heard)?;
        Ok(heard)
    }

    pub fn tick(&mut self, world: &mut World, dt: f32, daylight: f32, now: Moment) -> EngineResult<()> {
        self.0.effects.tick(world, daylight, now)?;
        for wheel in &mut self.0.wheels {
            wheel.advance(world, dt, 0., now)?;
        }
        Ok(())
    }
}

/// How long taking a town out of the world may hold a frame (s).
const LEAVE_S: f32 = 0.002;
/// How thick the dust over a war town is (light lost per metre): a
/// haze that softens its far side, not a fog (Grom-Vash's paint-over).
const DUST_DENSITY: f32 = 0.012;

/// A town of the map, planned once (by whoever asks first: the ground
/// streaming in or the town being drawn) and shared after.
pub struct Planned {
    pub plan: TownPlan,
    // Report misplaced entries through the fallible town preparation step.
    opening_error: Option<String>,
    spans: Vec<courts::StreetSpan>,
    pub(crate) sounds: Option<Arc<crate::sounds::TownSounds>>,
    /// Its streets, yards and fields as ground paint.
    pub ground: TownGround,
    wear: Option<wear::Wear>,
    /// Where its cats climb ([`crate::town_cats::spots`]): found with the
    /// plan, since going through a big town's fence posts takes over
    /// 100 ms, too long for the frame that lets the cats loose.
    pub cat_spots: Vec<engine::cats::CatSpot>,
}

struct MapTown {
    architecture: architecture::Styles,
    /// Index into the map's places.
    place: usize,
    /// How far from the place its streets and fields may reach, m.
    reach: f32,
    planned: OnceLock<Option<Arc<Planned>>>,
    /// Like the immutable plan, survives visual eviction. Mutate only via MapTowns::prepare.
    cover: OnceLock<PreparedCover>,
}

// Mutate only via MapTowns::prepare. Both queries see exactly the same town.
#[derive(engine_shelf::Keep)]
struct PreparedCover {
    sight: crate::space::TownCover,
    walk: Vec<Arc<crate::nav::WalkMap>>,
}

/// How near its home a perched mob still stands on its perch (m).
const PERCH_REACH_M: f32 = 0.6;

/// A mob's height at `feet` over `ground`: its perch's while it is on it.
/// Only a perch lifts a mob. The home of a patrol is a point on the straight
/// line between two places of its way, high over a hollow or inside a hump.
fn standing_y(mob: &crate::host::Mob, feet: [f32; 3], ground: f32) -> f32 {
    if mob.perched && flat::dist(feet, mob.home) < PERCH_REACH_M {
        mob.home[1]
    } else {
        ground
    }
}

/// Arnd (2026-12-27): the drake High Noon walked its round in the air, level
/// with the treetops. A patrol crosses a hollow on the ground of the hollow;
/// only a mob on a perch stands higher than the ground, and only while there.
#[test]
fn a_patrol_crosses_a_hollow_on_the_ground_and_only_a_perch_lifts() {
    use crate::encounters::{Camp, Patrol};
    use crate::host::{Host, LifeLook, OpenGround};
    // Level land at 20 m with a hollow 8 m deep between the two ends of the way.
    let land = |x: f32, _: f32| if (4.0..36.0).contains(&x) { 12.0 } else { 20.0 };
    let floor = |x, z, _: Option<f32>| Ok(land(x, z));
    let post = |id: &str| Camp::post(id.into(), id.into(), [0.0, 0.0], "cliff_harpy".into(), 6);
    let mut perch = post("perch");
    perch.mobs[0].perch_y = Some(26.0);
    let mut host = Host::new(solvane_rules::test_rules(), OpenGround, "Test", vec![]);
    host.spawn_camps(vec![post("round"), perch], floor).unwrap();
    let round = Patrol { route: vec![[0.0, 0.0], [40.0, 0.0]], pause_s: [0.0, 0.0], floors: None };
    host.start_patrol(0, &round, floor, |_| Ok(LifeLook { can: vec![], walk_mps: 2.0 })).unwrap();
    for _ in 0..200 {
        host.tick();
        let (unit, place) = host.mobs().find(|m| m.camp == 0).map(|m| (m.unit, m.home)).unwrap();
        host.report_mob(unit, place, false);
    }
    let of = |camp| host.mobs().find(|m| m.camp == camp).unwrap();
    let walker = of(0);
    let [x, y, z] = walker.home;
    assert!((8.0..32.0).contains(&x) && y > 19.0, "over the hollow by now: {:?}", walker.home);
    assert_eq!(standing_y(walker, walker.home, land(x, z)), 12.0);
    let harpy = of(1);
    assert_eq!(standing_y(harpy, harpy.home, 20.0), 26.0);
    assert_eq!(standing_y(harpy, [3.0, 26.0, 0.0], 20.0), 20.0);
}

/// Every settlement of the map that Engine builds as a town, planned on
/// demand: the same plan draws the town ([`NearTowns`]) and paints its
/// streets and fields into the streamed ground ([`MapTowns::paint`]).
pub struct MapTowns {
    palace: Option<palace::Palace>,
    canopies: Vec<canopy::District>,
    holds: Vec<(solvane_areas::continent::holds::Hold, crate::nav::streets::Streets)>,
    pub(crate) keep: Option<crate::dungeon::keep::Site>,
    /// Thornwall's roofed buildings: their storeys and stairs.
    estate: Option<Arc<crate::dungeon::thornwall::Floors>>,
    concord: Option<landmarks::Concord>,
    galley: Option<engine::prelude::Place>,
    /// The Grand Athenaeum: its storeys, and the ways through them.
    athenaeum: Option<(solvane_areas::cellars::Cellars, crate::nav::streets::Streets)>,
    land: Arc<Continent>,
    /// The ground as drawn, which everybody the game moves stands and walks on.
    ground: Arc<Remembered>,
    towns: Vec<MapTown>,
    // Mutate only via MapTowns::new. Most body queries are far from a port.
    ports: Vec<usize>,
    // Town index and associated Warren index, empty for an ordinary world.
    cellars: Vec<(usize, usize)>,
    steps: Option<(Vec2, Vec2)>,
    // Mutate only via MapTowns::pineward on a planning or loading thread.
    pineward: OnceLock<Option<crate::pineward::Grove>>,
    grove_bounds: Option<(Vec2, f32)>,
}

impl MapTowns {
    /// Use the same map for passage posts, town planning and landmark positions.
    pub fn world_map(&self) -> &WorldMap {
        &self.land.map
    }

    pub fn new(land: Arc<Continent>) -> MapTowns {
        let towns: Vec<_> = land
            .map
            .places
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let recipe = land.map
                    .town_recipe(p)
                    .expect("WorldMap::load checked town styles")?;
                let r = p.footprint_m.unwrap_or(120.0) as f64;
                // Streets run a little past the farm edge (plan_town).
                let reach = (r + farmland_reach(r) * 1.25 + 40.0) as f32;
                Some(MapTown {
                    architecture: architecture::Styles::new(&recipe),
                    place: i,
                    reach,
                    planned: OnceLock::new(),
                    cover: OnceLock::new(),
                })
            })
            .collect();
        let ports = towns
            .iter()
            .enumerate()
            .filter_map(|(k, t)| land.map.places[t.place].harbour.is_some().then_some(k))
            .collect();
        let grove_bounds = towns.iter().find_map(|t| {
            let p = &land.map.places[t.place];
            (p.id == crate::pineward::TOWN).then(|| (Vec2::from_array(p.at), t.reach))
        });
        let cellars = land.dungeons.iter().enumerate()
            .filter(|(_, w)| !w.town_entries().is_empty())
            .filter_map(|(i, w)| towns.iter().position(|t| land.map.places[t.place].id == w.file().place)
                .map(|k| (k, i)))
            .collect();
        MapTowns {
            palace: palace::Palace::survey(&land),
            cellars,
            grove_bounds,
            holds: land.holds.iter().map(|&site| {
                let lanes = site.streets().into_iter()
                    .map(|line| line.into_iter().map(Vec3::from_array).collect()).collect();
                (site, crate::nav::streets::Streets::new(Vec3::ZERO, lanes))
            }).collect(),
            ground: Arc::new(Remembered::new(land.clone())),
            canopies: land.groves.iter().map(|&g| canopy::District::new(g, &land)).collect(),
            keep: crate::dungeon::keep::Site::find(&land),
            estate: land.estate().map(|e| Arc::new(crate::dungeon::thornwall::Floors::new(e))),
            concord: landmarks::Concord::find(&land),
            galley: landmarks::galley::anchor(&land),
            athenaeum: land.cellars().map(|&hall| {
                let lanes = hall.lanes().into_iter()
                    .map(|line| line.into_iter().map(Vec3::from_array).collect()).collect();
                (hall, crate::nav::streets::Streets::new(Vec3::ZERO, lanes))
            }),
            ports,
            steps: landmarks::step_bounds(&land),
            land,
            towns,
            pineward: OnceLock::new(),
        }
    }

    /// Reserve the hull, hanging sign and apron before scattering rocks and trees.
    pub(crate) fn galley_clear(&self, x: f32, z: f32) -> bool {
        self.galley.is_some_and(|at| {
            let p = at.position;
            (x - p.x).powi(2) + (z - p.z).powi(2) < 4. * 4.
        })
    }

    /// Reject distant tiles and saved positions before asking for a town plan.
    pub(crate) fn near_pineward(&self, min: Vec2, max: Vec2) -> bool {
        self.grove_bounds
            .is_some_and(|(at, r)| at.distance_squared(at.clamp(min, max)) < r * r)
    }

    pub(crate) fn pineward(&self) -> Option<&crate::pineward::Grove> {
        self.pineward
            .get_or_init(|| {
                let town = self.plan_of(crate::pineward::TOWN)?;
                crate::pineward::Grove::plan(&town.plan, &self.land)
            })
            .as_ref()
    }

    /// A straight, controller-driven check from the road or a staircase landing.
    pub fn pineward_walk(&self, route: &str) -> Option<(Vec3, Vec3, f32)> {
        let g = self.pineward()?;
        if let Some(walk) = g.upper_walk(route) {
            return Some(walk);
        }
        let stairs = route != "road";
        let (mut from, mut to) = g.walk(stairs);
        if route == "inside" {
            to = g.inside();
        }
        from.y = self.land.height(from.x, from.z) + 0.05;
        if !stairs {
            to.y = self.land.height(to.x, to.z);
        }
        Some((from, to, g.approach().1))
    }

    /// For the offline atlas baker. Reuse the physical walks so neither
    /// the minimap nor the paper chart needs a second set of roads.
    pub fn district_walks(&self) -> EngineResult<Vec<Vec<[f32; 2]>>> {
        let mut lines = Vec::new();
        for district in &self.canopies {
            lines.extend(district.chart()?);
        }
        for (_, network) in &self.holds {
            lines.extend(network.walks().map(|l| l.iter().map(|p| [p.x, p.z]).collect()));
        }
        Ok(lines)
    }

    /// Atlas segments in world metres. The flag marks the road open to walkers.
    pub fn concord_road(&self) -> impl Iterator<Item = ([f32; 2], [f32; 2], f32, bool)> {
        self.concord.into_iter().flat_map(landmarks::Concord::road)
    }

    /// Where one stands to strike the war gong, in a world with a Grom-Vash.
    pub fn war_gong(&self) -> Option<[f32; 3]> {
        self.land.map.places.iter().any(|p| p.id == "grom_vash").then(|| landmarks::war_gong(&self.land))
    }

    /// The pointer axle used for the pilot's optional observation.
    pub fn concord_dial(&self) -> Option<[f32; 3]> {
        self.concord.map(landmarks::Concord::dial)
    }

    /// Exact footprints, including the passages below raised decks.
    pub(crate) fn paved(&self, x: f32, z: f32) -> bool {
        if self.holds.iter().any(|(site, _)| site.paved(x, z)) {
            return true;
        }
        let p = Vec2::new(x, z);
        if self
            .steps
            .is_some_and(|(lo, hi)| p.cmpge(lo).all() && p.cmple(hi).all())
        {
            return true;
        }
        if self.near_pineward(p, p) && self.pineward().is_some_and(|g| g.over_deck(x, z)) {
            return true;
        }
        self.ports.iter().any(|&k| {
            let t = &self.towns[k];
            let at = self.land.map.places[t.place].at;
            (x - at[0]).abs().max((z - at[1]).abs()) <= t.reach
                && self.planned(k).is_some_and(|town| {
                    town.plan
                        .harbour
                        .as_ref()
                        .and_then(|h| h.floor(x.into(), z.into()))
                        .is_some()
                })
        })
    }

    /// Recheck the same approaches on arrival and eviction, including portals.
    fn stream_distance(&self, near: &[Vec3], k: usize) -> f32 {
        let town = &self.land.map.places[self.towns[k].place];
        let mut centre = view_distance(town.at, near);
        if let Some(d) = self.canopies.iter().find(|d| d.site.town == self.towns[k].place) {
            let [x, _, z] = d.site.origin;
            centre = centre.min(view_distance([x, z + 180.], near));
        }
        if let Some((site, _)) = self.holds.iter().find(|(h, _)| h.town == self.towns[k].place) {
            let [x, _, z] = site.point(0., solvane_areas::continent::holds::HEART);
            centre = centre.min(view_distance([x, z], near));
        }
        self.concord.map_or(centre, |span| {
            centre.min(span.stream_distance(&town.id, near))
        })
    }

    /// During play only read plans published by the town or tile worker.
    /// Loading a saved position may also be the first visit to the town.
    fn harbour_floor(&self, [x, y, z]: [f32; 3], loading: bool) -> Option<f32> {
        self.ports.iter().find_map(|&k| {
            let t = &self.towns[k];
            let p = &self.land.map.places[t.place];
            if (x - p.at[0]).abs().max((z - p.at[1]).abs()) > t.reach {
                return None;
            }
            if loading && t.planned.get().is_none() {
                self.planned(k)?;
            }
            let town = t.planned.get()?.as_ref()?;
            let h = town.plan.harbour.as_ref()?;
            let deck = h.floor(x.into(), z.into())? as f32;
            // Keep a swimmer beneath an open pier there. Old saves can be
            // inside solid stone where the promenade used to lack a floor.
            if y < deck - 0.6
                && !engine::settlement::geom2::point_in_poly(&h.quay, x.into(), z.into())
            {
                return None;
            }
            Some(deck.max(self.land.height(x, z)))
        })
    }

    pub(crate) fn canopy_arrival(&self, id: &str) -> Result<Vec3, String> {
        self.canopies.iter()
            .find(|d| self.land.map.places[d.site.town].id == id)
            .ok_or_else(|| format!("No upper crossing in {id}"))?
            .arrival().map_err(|e| e.to_string())
    }

    /// The player belongs to the town above the river only while they are
    /// on a built walk. The same x,z in the ravine is still wilderness.
    pub fn district_at(&self, feet: [f32; 3]) -> Option<&Place> {
        if self.palace.as_ref().and_then(|h| h.floor(feet)).is_some() {
            return self.land.map.places.iter().find(|p| p.id == "cinderwick");
        }
        if let Some((site, _)) = self.holds.iter().find(|(h, _)| h.contains(feet[0], feet[2])) {
            return Some(&self.land.map.places[site.town]);
        }
        self.canopies.iter().find_map(|d| {
            d.network(feet)?;
            Some(&self.land.map.places[d.site.town])
        })
    }

    /// Hand off between the ordinary street map and a multilevel district
    /// at its real entrance. Never force a cold plan while steering.
    pub(crate) fn street_route(&self, feet: [f32;3], goal: [f32;3]) -> (Option<&crate::nav::streets::Streets>, [f32;3]) {
        if let Some(house) = &self.palace {
            if let Some(net) = house.network(feet).filter(|_| house.network(goal).is_some()) {
                return (Some(net), goal);
            }
        }
        let raised = self.canopies.iter().map(|d| (d.site.entry, d.network(feet), d.network(goal)));
        let ground = self.holds.iter().filter_map(|(h, net)| {
            let inside = |p: [f32; 3]| h.contains(p[0], p[2]);
            // Open plazas extend past the furthest lane. There the ordinary
            // walk raster can find a path around the hearth and piers.
            if (inside(feet) && !net.within_reach(feet)) || (inside(goal) && !net.within_reach(goal)) {
                return None;
            }
            Some((h.entry, inside(feet).then_some(net), inside(goal).then_some(net)))
        });
        // Up to the galleries by one stair, down to the cellars by the other.
        let hall = self.athenaeum.iter().map(|(hall, net)| {
            let off = |p| hall.off_the_ground(p);
            let up = if off(feet) { feet } else { goal }[1] > hall.paving();
            (hall.stairs_from_ground(up), off(feet).then_some(net), off(goal).then_some(net))
        });
        for (entry, from, to) in raised.chain(ground).chain(hall) {
            match (from, to) {
                (Some(net), Some(_)) => return (Some(net), goal),
                (Some(net), None) if Vec3::from_array(feet).distance(Vec3::from_array(entry)) > 1. => return (Some(net), entry),
                (None, Some(_)) => return (None, entry),
                _ => {}
            }
        }
        (None, goal)
    }

    pub fn well_name(&self, feet: [f32; 3]) -> Option<&'static str> {
        let p = Vec3::from_array(feet);
        self.well_sites()
            .flat_map(|(wells, _)| wells)
            .find(|w| w.holds(p))
            .map(|w| w.name)
    }

    pub(crate) fn passages(&self) -> solvane_rules::passage::Passages {
        let mut net = solvane_rules::passage::Passages::default();
        for (_, fields) in self.well_sites() {
            net.include(fields);
        }
        net
    }

    fn canopy_floor(&self, feet: [f32; 3], loading: bool) -> Option<f32> {
        self.canopies.iter().find_map(|d| d.floor(feet, loading))
    }

    /// Never wait for the background town planner while playing.
    fn raised_floor(&self, feet: [f32; 3], body: Option<f32>) -> Option<f32> {
        if let Some(deck) = self.palace.as_ref().and_then(|p| p.floor(feet)) {
            return Some(deck);
        }
        if let Some(y) = self.entry_floor(feet, false, body) {
            return Some(y);
        }
        self.keep
            .and_then(|site| site.stair_floor(feet))
            .or_else(|| self.land.cloister()?.crypt_floor(feet[0],feet[2]))
            .or_else(|| self.estate.as_ref()?.floor(feet))
            .or_else(|| self.pineward.get().and_then(Option::as_ref).and_then(|g| g.floor(feet)))
            .or_else(|| self.concord.and_then(|span| span.floor(feet)))
            .or_else(|| self.athenaeum.as_ref()?.0.deck(feet))
            .or_else(|| self.canopy_floor(feet, false))
            .or_else(|| self.harbour_floor(feet, false))
    }

    /// Surface camps can stand on a built floor above the terrain. Explicit
    /// underground heights still select the camp's own carved storey.
    pub fn camp_floor(&self, x: f32, z: f32, y: Option<f32>) -> Result<f32, String> {
        if let Some(y) = y {
            if let Some(house) = self.palace.as_ref().filter(|h| h.network([x,y,z]).is_some()) {
                return house.floor([x,y,z]).ok_or_else(|| format!("No palace deck at {x},{y},{z}"));
            }
            if let Some(deck) = self.canopy_floor([x,y,z], true) { return Ok(deck); }
            if let Some(deck) = self.keep.and_then(|k|k.stair_floor([x,y,z])).filter(|h|(*h-y).abs()<3.) {
                return Ok(deck);
            }
            if let Some(storey) = self.estate.as_ref().and_then(|e| e.floor([x, y, z])) {
                return Ok(storey);
            }
            // The road of the Concord Span, or the gallery that hangs under it.
            if let Some(deck) = self.concord.and_then(|span| span.floor([x, y, z])).filter(|h| (*h - y).abs() < 3.) {
                return Ok(deck);
            }
            return crate::dungeon::camp_floor(&self.land, x, z, y);
        }
        let terrain = self.ground.drawn_height(x, z);
        Ok(self.raised_floor([x, terrain, z], None).unwrap_or(terrain))
    }

    /// The same height for placing, moving and checking bodies.
    pub fn body_y(&self, [x, y, z]: [f32; 3], tall: f32) -> f32 {
        let _kept = self.ground.scope();
        self.raised_floor([x, y, z], Some(tall))
            .unwrap_or_else(|| crate::dungeon::body_y(&self.land, x, z, y, tall))
    }

    /// How low and how high the feet of a body `tall` metres high can be: on the
    /// ground and afloat ([`Self::body_y`]).
    pub fn depths(&self, [x, y, z]: [f32; 3], tall: f32) -> Depths {
        let _kept = self.ground.scope();
        match self.raised_floor([x, y, z], Some(tall)) {
            Some(float) => {
                let ground = self.raised_floor([x, y, z], None).unwrap_or(float);
                Depths { ground: ground.min(float), float }
            }
            None => crate::dungeon::depths(&self.land, x, z, y, tall),
        }
    }

    /// [`Self::depths`] for a mob, which may stand on a perch.
    pub fn mob_depths(&self, mob: &crate::host::Mob, feet: [f32; 3], tall: f32) -> Depths {
        let water = self.depths(feet, tall);
        if mob.seabed {
            return water;
        }
        let float = standing_y(mob, feet, water.float);
        Depths { ground: water.ground.min(float), float }
    }

    /// Where a mob rests. It can live on a perch above the terrain, swim at the surface
    /// or wait along the bottom. In a fight it leaves that height (`Host::mob_depth`).
    pub fn mob_y(&self, mob: &crate::host::Mob, feet: [f32; 3], tall: f32) -> f32 {
        if mob.seabed {
            return self.ground_under(feet);
        }
        standing_y(mob, feet, self.body_y(feet, tall))
    }

    /// The roof of the dungeon over a body with its feet at `at` that reaches `round` (m).
    pub fn drawn_roof(&self, at: [f32; 3], round: f32) -> Option<f32> {
        crate::dungeon::drawn_roof(&self.land, at, round)
    }

    pub fn ground_under(&self, [x, y, z]: [f32; 3]) -> f32 {
        let _kept = self.ground.scope();
        self.raised_floor([x, y, z], None)
            .unwrap_or_else(|| crate::dungeon::ground_under(&self.land, x, z, y))
    }

    /// During a load the roofs and the physical floors are not in the world yet.
    pub fn restore_floor(&self, feet: [f32; 3]) -> f32 {
        // Keep the address intact for safe_arrival to put a newly upright
        // capsule on the connected landing at the foot of the arch.
        if self.inverted_arch().is_some_and(|s|s.contains(feet.into())) {
            return feet[1];
        }
        if let Some(deck) = self.palace.as_ref().and_then(|p| p.floor(feet)) {
            return deck;
        }
        if let Some(y) = self.entry_floor(feet, true, None) {
            return y;
        }
        // A saved traveller inside a shaft can resume at that height.
        // In particular, do not drop a transfer rider through both floors.
        if self.well_sites().any(|(_, fields)| fields.ceiling(feet).is_some())
        {
            return feet[1];
        }
        let at = Vec2::new(feet[0], feet[2]);
        if self.near_pineward(at, at) {
            self.pineward();
        }
        self.canopy_floor(feet, true)
            .or_else(|| self.harbour_floor(feet, true))
            .unwrap_or_else(|| self.ground_under(feet))
    }

    /// The `k`th town, planned on the continent's ground and water.
    fn planned(&self, k: usize) -> Option<Arc<Planned>> {
        let t = &self.towns[k];
        t.planned
            .get_or_init(|| {
                let land = &self.land;
                let place = &land.map.places[t.place];
                let height = |x: f64, z: f64| land.height(x as f32, z as f32) as f64;
                let depth = |x: f64, z: f64| {
                    land.water_level(x as f32, z as f32)
                        .map_or(-1.0, |w| (w - land.height(x as f32, z as f32)) as f64)
                };
                let mut site = town_site(&land.map, place, &height)?;
                site.water = Some(&depth);
                let mut plan = plan_town(&site);
                let spans = t.architecture.plan_streets(&mut plan, &site, place);
                let opening_error = self.cut_floors(k, &mut plan).err();
                let ground = TownGround::new(&plan, TownGroundStyle::for_plan(&plan));
                let cat_spots = crate::town_cats::spots(&plan, land);
                Some(Arc::new(Planned {
                    opening_error,
                    spans,
                    wear: wear::Wear::bake(&place.id, &plan),
                    sounds: crate::sounds::TownSounds::prepare(&plan, |x, z| land.height(x, z)),
                    plan,
                    ground,
                    cat_spots,
                }))
            })
            .clone()
    }

    /// Prepare collision and combat sight together, off the play thread.
    /// PreparedTown consumes its private boxes during handover. Reuse the
    /// same Engine recipe once per plan, including its open interiors.
    fn prepare(
        &self,
        k: usize,
        planned: &Planned,
        mut look: TownLook,
    ) -> EngineResult<(PreparedTown, Option<landmarks::Art>, InsideLights)> {
        use solvane_areas::world::LocalWork::*;
        if let Some(reason) = &planned.opening_error {
            return Err(EngineError::InvalidValue(reason.clone()));
        }
        let work = self.land.map.places[self.towns[k].place].local_work;
        // Kept masonry at working ports and refuges. At the old-town default
        // pale lichen covers even the dressed stone around the entrances.
        if self.towns[k].architecture.coiled
            || matches!(work, Some(Ferry | RainGarden | Shipwrights | Hearth | HotSprings))
        {
            look.age = look.age.min(0.10);
        }
        let id = &self.land.map.places[self.towns[k].place].id;
        let print = self.land.craters().print().and(format!("{look:?}").as_bytes());
        let print = match self.land.map.palace() {
            Some(palace) if id == "cinderwick" => palace.with_survey(print),
            _ => print,
        };
        let (town, art, lights, cover) =
            crate::shelf::fetch(&format!("town {id}"), print, || self.build(k, planned, work, look))?;
        if let Some(d) = self.canopies.iter().find(|d| d.site.town == self.towns[k].place) {
            d.make_walkable()?;
        }
        self.towns[k].cover.get_or_init(|| cover);
        Ok((town, art, lights))
    }

    /// What moves in the palace over the town `k`, if there is one: never
    /// from the shelf, so its parts may hold what only a worker can make.
    fn prepare_life(&self, k: usize) -> EngineResult<Option<palace::Life>> {
        let over = self.land.map.places[self.towns[k].place].id == "cinderwick";
        self.palace.as_ref().filter(|_| over).map(palace::Life::prepare).transpose()
    }

    /// All of [`Self::prepare`], anew.
    fn build(
        &self,
        k: usize,
        planned: &Planned,
        work: Option<solvane_areas::world::LocalWork>,
        look: TownLook,
    ) -> EngineResult<(PreparedTown, Option<landmarks::Art>, InsideLights, PreparedCover)> {
        let (id, plan) = (&self.land.map.places[self.towns[k].place].id, &planned.plan);
        let height = |x: f64, z: f64| self.land.height(x as f32, z as f32) as f64;
        let town = prepare_town(plan, &height, look, true)?;
        let mut lights = InsideLights::of(plan);
        let mut art = if let Some(d) = self.canopies.iter().find(|d| d.site.town == self.towns[k].place) {
            Some(landmarks::Art::canopy(d.prepare(&self.land)?))
        } else if id == crate::pineward::TOWN {
            self.pineward().map(|g| g.prepare(&self.land)).transpose()?
        } else {
            landmarks::Art::prepare(id, plan, &self.land)?
        };
        landmarks::circle::prepare(id, &self.land, &mut art)?;
        self.towns[k].architecture.prepare(plan, &planned.spans, work, &mut art)?;
        if let Some(art) = &mut art {
            let town = town_solids_on(plan, look.interiors, &height);
            art.close_gaps(town, &self.land)?;
            if let Some(house) = self.palace.as_ref().filter(|_| id == "cinderwick") {
                art.palace = Some(Box::new(house.build()?));
            }
        }
        if let Some(h) = &art {
            lights.cottage_lamps.extend_from_slice(&h.lamps);
            lights.lanterns.extend_from_slice(&h.lanterns);
            lights.steam.extend_from_slice(&h.steam);
            lights.doors.extend_from_slice(&h.doors);
        }
        let solids = town_solids_on(plan, look.interiors, &height);
        let floor = |x, z| {
            self.concord
                .and_then(|span| span.deck(x, z))
                .unwrap_or_else(|| self.ground_under([x, self.land.height(x, z), z]))
        };
        let mut cover = art.as_ref()
            .unwrap_or(&landmarks::Art::default())
            .prepare_cover(solids, floor);
        self.guard_drops(k, &mut cover);
        if let Some((span, art)) = self.concord.zip(art.as_ref()).filter(|_| id == "cinderwick") {
            cover.walk.push(Arc::new(span.walk_map(art)));
        }
        Ok((town, art, lights, cover))
    }

    /// Never start or wait for a town build in a mob's movement order.
    /// On a deck over the water its own map counts, under it and beside it those of the ground.
    pub(crate) fn walk_at(&self, feet: [f32; 3]) -> Option<&Arc<crate::nav::WalkMap>> {
        let maps = || self.towns.iter().filter_map(|t| t.cover.get()).flat_map(|c| &c.walk);
        maps().find(|map| map.on_deck(feet) == Some(true)).or_else(|| {
            maps().find(|map| map.on_deck(feet).is_none() && map.inside(feet[0], feet[2]))
        })
    }

    /// A sight query never starts or waits for town preparation.
    pub(crate) fn blocks_sight(&self, a: Vec3, b: Vec3) -> bool {
        self.towns
            .iter()
            .any(|t| t.cover.get().is_some_and(|c| c.sight.blocks(a, b)))
    }

    /// Read only the stream bounds here. Planning and post resolution run
    /// on a worker even for towns outside the local rendering bubble.
    pub(crate) fn guest_town(&self, guests: &[Vec3], known: &std::collections::BTreeSet<String>) -> Option<String> {
        self.towns.iter().enumerate()
            .map(|(k, t)| (k, &self.land.map.places[t.place].id))
            .filter(|(_, id)| !known.contains(*id))
            .map(|(k, id)| (self.stream_distance(guests, k), id))
            .filter(|(distance, _)| *distance <= NEAR_M)
            .min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id.clone())
    }

    pub(crate) fn service_posts(&self, id: &str, book: &solvane_rules::quests::QuestBook)
        -> Result<Vec<(String, [f32; 3])>, String>
    {
        if book.people_of(id).next().is_none() { return Ok(vec![]); }
        let town = self.plan_of(id).ok_or_else(|| format!("No plan for {id}"))?;
        crate::townsfolk::town_posts(&town.plan, book, id, self.world_map())?
            .into_iter().map(|(person, post)| {
                let [x, z, _] = post.spot;
                let y = post.height(Some(&town.plan), &|x,z| self.land.height(x,z))
                    .map_err(|e| e.to_string())?;
                Ok((person.id, [x as f32, y, z as f32]))
            }).collect()
    }

    /// The plan of the town at the map place `id` (planned on first use).
    pub fn plan_of(&self, id: &str) -> Option<Arc<Planned>> {
        let places = &self.land.map.places;
        let k = self.towns.iter().position(|t| places[t.place].id == id)?;
        self.planned(k)
    }

    /// [`Self::plan_of`] if it is there already.
    pub fn known_plan(&self, id: &str) -> Option<Arc<Planned>> {
        let places = &self.land.map.places;
        let town = self.towns.iter().find(|t| places[t.place].id == id)?;
        town.planned.get()?.clone()
    }

    /// The nearest town whose reach holds (x, z).
    fn town_at(&self, x: f32, z: f32) -> Option<Arc<Planned>> {
        let places = &self.land.map.places;
        let k = self
            .towns
            .iter()
            .enumerate()
            .map(|(k, t)| {
                let p = &places[t.place];
                (k, (p.at[0] - x).hypot(p.at[1] - z), t.reach)
            })
            .filter(|&(_, d, reach)| d < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))?
            .0;
        self.planned(k)
    }

    /// What the towns lay on the ground at (x, z): streets, yards, fields;
    /// `None` outside every town's reach.
    pub fn paint(&self, x: f32, z: f32) -> Option<TownPaint> {
        let t = self.town_at(x, z)?;
        let mut paint = t.ground.paint(x as f64, z as f64);
        if t.ground.field(x as f64, z as f64).is_some() {
            // The town's fields end where the sea's sand begins.
            let sand = self.land.beach(x, z, self.land.height(x, z), 0.0);
            let (mine, bare) = (1.0 - sand, TownPaint::default());
            paint = TownPaint {
                paved: paint.paved * mine,
                gravel: paint.gravel * mine,
                earth: paint.earth * mine,
                ruts: paint.ruts * mine,
                green: paint.green * mine + bare.green * sand,
                grain: paint.grain * mine,
                wild: paint.wild * mine,
            };
        }
        if let Some(wear) = &t.wear {
            wear.apply(x, z, &mut paint);
        }
        if landmarks::clears(x, z) {
            // The mill yard cuts into a generated field. Mow the meadow
            // and take out the crop without erasing the riverbank.
            paint.grain = 0.;
            paint.wild = 0.;
            let wear = landmarks::worn(x, z);
            paint.green = paint.green.min(0.65) * (1. - wear);
            paint.earth = paint.earth.max(wear * 0.86);
        }
        Some(paint)
    }

    /// Within `margin` of the great Concord bridge's walls. What grew there
    /// would stand in the road at either foot.
    pub fn on_span(&self, x: f32, z: f32, margin: f32) -> bool {
        self.concord.is_some_and(|span| span.covers(x, z, margin))
    }

    /// True where a town keeps the land clear of wild trees and rocks:
    /// inside its farm edge (fields, yards, streets).
    pub fn farmed(&self, x: f32, z: f32) -> bool {
        self.town_at(x, z)
            .is_some_and(|t| point_in_poly(&t.plan.farmland.edge, x as f64, z as f64))
    }
}

/// The buildings of a town one can walk into (inns, shops, workshops,
/// temples, halls): the ones Engine draws open and furnished.
pub fn open_buildings(plan: &TownPlan) -> impl Iterator<Item = &TownBuilding> {
    plan.buildings
        .iter()
        .filter(|b| b.form == BuildingForm::Framed && enterable(b))
}

/// A point of a building's own frame in the world: `a` along its front,
/// `y` over its ground floor, `b` into the house from its middle.
pub fn in_building(b: &TownBuilding, a: f64, y: f64, into: f64) -> Vec3 {
    let into = b.crescent().map(a, into);
    let (ux, uz) = (b.angle.cos(), b.angle.sin());
    Vec3::new(
        (b.cx + ux * a + b.vx * into) as f32,
        (b.floor_y + y) as f32,
        (b.cz + uz * a + b.vz * into) as f32,
    )
}

/// A clear opening in metres. The sill centre is at floor height. Yaw
/// points into the room, clockwise from +Z as for the walking controller.
#[derive(Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
pub struct DoorSite {
    pub at: Vec3,
    pub yaw_deg: f32,
    pub width: f32,
    pub height: f32,
}

impl DoorSite {
    // Engine's front wall runs from the exterior to the inner face b0.
    // Centre the hinge in that reveal, clear of the lining inside.
    fn framed(b: &TownBuilding, inside: &InteriorPlan) -> Option<Self> {
        let g = inside.storeys.first()?;
        Some(Self {
            at: in_building(b, 0., g.y, g.b0 - WALL_THICK / 2.),
            yaw_deg: flat::yaw_of([b.vx, b.vz]) as f32,
            width: (2. * inside.door_w) as f32,
            height: inside.door_h as f32,
        })
    }
}

/// Where a walk into an open building starts and what it walks towards.
pub struct WayIn {
    /// Out in the street, `out_m` before the door, at street height.
    pub start: [f32; 3],
    /// Facing the door, degrees.
    pub yaw_deg: f32,
    /// The door's sill (on the ground floor).
    pub door: [f32; 3],
    /// The direction into the house (unit, level).
    pub into: [f32; 3],
}

/// The way into the first open building of `kind` in a plan, starting
/// `out_m` before its door. A house one walks straight up to comes first:
/// door steps along the wall (Engine's `Style::side_steps`) turn at a
/// landing, which a walk straight at the door cannot.
pub fn way_in(plan: &TownPlan, kind: BuildingKind, out_m: f64) -> Option<WayIn> {
    let of_kind = || open_buildings(plan).filter(|b| b.kind == kind);
    let b = of_kind().find(|b| b.style.side_steps == 0).or_else(|| of_kind().next())?;
    let inside = plan_interior(b, InteriorUse::Own);
    let door = DoorSite::framed(b, &inside)?;
    let into = Vec3::new(b.vx as f32, 0., b.vz as f32);
    let mut start = door.at - into * out_m as f32;
    start.y = (b.door_ground_y + 0.1) as f32;
    Some(WayIn {
        start: start.to_array(),
        yaw_deg: door.yaw_deg,
        door: door.at.to_array(),
        into: into.to_array(),
    })
}

/// The light inside an open building: a fire in every hearth, forge and
/// oven, and a lamp in each lantern hung from the beams.
fn light_inside(world: &mut World, lights: &InsideLights, here: &mut Here) -> EngineResult<()> {
    for &at in &lights.fires {
        here.effects
            .light(world, Lamp::fire(at).intensity(6.).range(9.))?;
        here.effects
            .add(world, ParticleEmitter::flames(at, 0.35), 70.)?;
    }
    for &at in &lights.cottage_lamps {
        here.effects.light(
            world,
            Lamp::point(at, Color::rgb(255, 230, 200), 0.62, 3.8).flicker(0.08),
        )?;
    }
    for &at in &lights.lanterns {
        here.effects.light(
            world,
            Lamp::point(at, Color::rgb(255, 212, 170), 3.5, 9.).flicker(0.15),
        )?;
    }
    Ok(())
}

/// Where the fires burn and the lanterns hang in a town's open buildings
/// (world metres). Working it out furnishes every open building again, so
/// it is done where the town is built, not on the frame that lights it.
#[derive(Clone, Debug, Default, engine_shelf::Keep)]
pub struct InsideLights {
    pub fires: Vec<Vec3>,
    pub lanterns: Vec<Vec3>,
    cottage_lamps: Vec<Vec3>,
    steam: Vec<Vec3>,
    // Collect thresholds on the same worker pass, without planning another interior.
    doors: Vec<DoorSite>,
}

impl InsideLights {
    pub fn of(plan: &TownPlan) -> InsideLights {
        let mut out = InsideLights::default();
        for b in open_buildings(plan) {
            let inside = plan_interior(b, InteriorUse::Own);
            out.doors.extend(DoorSite::framed(b, &inside));
            for f in inside.fixtures.iter().filter(|f| {
                matches!(
                    f.kind,
                    InteriorFixtureKind::Hearth
                        | InteriorFixtureKind::Forge
                        | InteriorFixtureKind::Oven
                )
            }) {
                out.fires
                    .push(in_building(b, f.a, inside.storeys[f.storey].y + 0.35, f.b));
            }
            for (storey, l) in interior_lamps(&inside) {
                out.lanterns
                    .push(in_building(b, l[0], inside.storeys[storey].y + l[1], l[2]));
            }
        }
        out
    }
}

/// The daylight that falls in through the windows of the open buildings:
/// their panes glow with the day and go dark at night; and the lamp light
/// in the windows of the houses, which comes on as the day goes
/// (`daylight` 0..1).
pub fn set_window_daylight(world: &mut World, daylight: f32) -> EngineResult<()> {
    let daylight = daylight.clamp(0.0, 1.0);
    world.set_glow_channel(crate::glow::DAYLIT_PANES, daylight.max(0.02), None)?;
    world.set_glow_channel(
        crate::glow::LAMPLIT_WINDOWS,
        1.0 - daylight,
        Some(Color::rgb(255, 178, 102)),
    )
}

/// A town built on its own thread: its plan and the town ready to spawn
/// (none where the map's place gives no town).
type TownBuild = std::thread::JoinHandle<EngineResult<Option<Built>>>;

/// What a town's thread hands back.
struct Built {
    planned: Arc<Planned>,
    town: PreparedTown,
    art: Option<landmarks::Art>,
    lights: InsideLights,
    /// Its farm animals, read and made ready on the thread too.
    herds: Option<crate::livestock::Planting>,
    /// What moves in the palace over it.
    life: Option<palace::Life>,
}

/// Herds put down a frame while a town comes in (each is a few animals
/// added to their crowds: well under a millisecond).
const HERDS_A_FRAME: usize = 3;

/// The last steps of a town coming in, one a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Last {
    Lights,
    Livestock,
    Cats,
    Smoke,
}

/// Where a map town stands on its way into the world.
enum Stage {
    /// Not near yet.
    Far,
    /// Being built on a thread of its own.
    Building(TownBuild),
    /// Built: waiting for someone to come within [`NEAR_M`].
    Ready(Box<Built>),
    /// Built: coming into the world a few pieces a frame.
    Arriving(Box<Built>, Box<Here>),
    /// Its houses stand: lamps, animals and smoke follow, a step a frame.
    Finishing(Box<Built>, Box<Here>, Last),
    /// In the world, with everything it put there.
    Drawn(Box<Here>),
    /// Past [`FORGET_M`] from everyone: being taken out of the world, a
    /// slice a frame (a capital is thousands of pieces).
    Leaving(Box<Here>),
}

/// What a drawn town put into the world, to take it all out again when
/// everyone has gone far ([`FORGET_M`]): its pieces, insides and colliders,
/// its lamps, fires, smoke and dust, its farm animals and its cats. Without
/// this a town once drawn stayed for good, and a capital alone held some
/// 4 GB of the GPU's memory long after the player had left it (NIGHTSTAR,
/// 2026-12-11: Valenport filled its 8 GB and every frame waited).
#[derive(Default)]
struct Here {
    canopy_solids: Option<engine::prelude::SolidsId>,
    falls: Vec<engine_waterfalls::ActiveFall>,
    // Mutate only via NearTowns::publish. Released with the town's other handles.
    doors: Vec<DoorSite>,
    spawned: SpawnedTown,
    wheels: Vec<landmarks::Wheel>,
    tide: landmarks::TideDial,
    galley: Option<Box<landmarks::galley::Logbook>>,
    rounds: Option<Box<landmarks::quays::Rounds>>,
    reader: Option<landmarks::athenaeum::Reader>,
    effects: effects::Effects,
    // What its landmarks sound like. Mutate only via Art::spawn_some.
    voices: Vec<(&'static str, Vec3)>,
    strikes: Vec<landmarks::Strike>,
    door_links: Vec<Option<OpeningId>>,
    cottages: Vec<RoomId>,
    fogs: Vec<LocalFogId>,
    herds: Vec<HerdId>,
    cats: Option<CatTownId>,
    // Pools and basins: Engine still water, taken out with the lamps.
    still: Vec<engine::water::StillWaterId>,
    // What moves in the palace over Cinderwick.
    life: Option<palace::Life>,
}

impl Here {
    /// A frame of the palace's own life.
    fn live(
        &mut self,
        world: &mut World,
        dt: f32,
        daylight: f32,
        now: Moment,
        who: palace::Onlooker<'_>,
        heard: &mut Vec<(&'static str, Vec3)>,
    ) -> EngineResult<()> {
        let Some(life) = &mut self.life else { return Ok(()) };
        let eye = world.camera().eye();
        life.step(world, &mut palace::life::Seen { dt, now, daylight, eye, who, heard })
    }

    /// Something that glows in a shader of its own and throws no shadow.
    fn shine(&mut self, world: &mut World, mesh: PreparedMesh, at: engine::Place, look: CustomMaterialId) -> EngineResult<()> {
        let id = world.place_prepared(mesh, at)?;
        self.spawned.panes.push(id);
        world.set_custom_material(id, look)?;
        world.set_casts_shadow(id, false)?;
        world.set_exterior(id, true)
    }

    /// Takes up to `budget` seconds' worth of the town out of the world;
    /// true once all of it is gone. Pieces go first, a slice at a time; the
    /// rest (lamps, smoke, animals) is cheap and goes in the last slice.
    fn take_out_some(
        &mut self,
        world: &mut World,
        livestock: Option<&mut crate::livestock::Livestock>,
        cats: Option<&mut crate::town_cats::TownCats>,
        budget: f32,
    ) -> bool {
        let start = std::time::Instant::now();
        let spent = || start.elapsed().as_secs_f32() >= budget;
        while let Some(id) = self.spawned.sets.pop() {
            world.despawn_lod(id);
            if spent() {
                return false;
            }
        }
        // A capital has thousands of panes and collider boxes: sliced too.
        while let Some(e) = self.spawned.panes.pop() {
            world.despawn(e);
            if spent() {
                return false;
            }
        }
        while let Some(c) = self.spawned.solids.pop() {
            world.remove_collider_box(c);
            if spent() {
                return false;
            }
        }
        if let Some(id) = self.canopy_solids.take() {
            world.remove_solids(id);
        }
        for fall in self.falls.drain(..) {
            fall.remove(world);
        }
        while let Some(life) = &mut self.life {
            if life.leave(world) {
                self.life = None;
            }
            if spent() {
                return false;
            }
        }
        self.effects.remove(world);
        for (_, room) in std::mem::take(&mut self.spawned.rooms) {
            world.remove_room(room);
        }
        for room in self.cottages.drain(..) {
            world.remove_room(room);
        }
        self.spawned.doors.clear();
        for w in self.still.drain(..) {
            // Already gone (the world was reset) is fine: it is out either way.
            let _ = world.remove_still_water(w);
        }
        for f in self.fogs.drain(..) {
            world.local_fog_mut().remove(f);
        }
        if let Some(l) = livestock {
            l.remove(world, self.herds.drain(..));
        }
        if let (Some(c), Some(id)) = (cats, self.cats.take()) {
            c.remove(world, id);
        }
        true
    }
}

/// What the hand-over of towns has cost the frames so far ([`NearTowns::arrivals`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arrivals {
    /// Towns that came in while the game ran.
    pub towns: u32,
    /// Frames that took a slice of a town in.
    pub frames: u32,
    /// The longest of those slices, ms.
    pub worst_slice_ms: f32,
    /// The longest of the last steps, ms: lighting the open buildings,
    /// planting the farm animals, letting the cats loose, smoke and beacons.
    pub last_steps_ms: [f32; 4],
}

/// The map's towns: those near the start drawn behind the loading screen
/// ([`NearTowns::draw_now`]), the others built in the background as the
/// player comes near and handed to the world a few pieces a frame
/// ([`NearTowns::update`]), so that no frame waits for a town. A drawn town
/// is taken out again, a slice a frame, once everyone is past [`FORGET_M`].
pub struct NearTowns {
    towns: Arc<MapTowns>,
    /// How far each of `towns` is.
    stage: Vec<Stage>,
    collector: collection::Collector,
    arrivals: Arrivals,
    /// The farm animals planted with each town drawn.
    livestock: Option<crate::livestock::Livestock>,
    /// The cats let loose in each town drawn.
    cats: Option<crate::town_cats::TownCats>,
    /// Where fires burn inside each drawn town's open buildings, by town
    /// ([`NearTowns::fires_inside`]).
    fires: std::collections::HashMap<usize, Vec<Vec3>>,
    /// What landmarks struck since [`NearTowns::take_struck`].
    struck: Vec<(&'static str, Vec3)>,
    /// Where the errand the local player follows leads next, if it is one spot.
    pub lead: Option<Vec3>,
    /// Towns taken out of the world since [`NearTowns::take_gone`] (place ids).
    gone: Vec<String>,
    materials: landmarks::TownMaterials,
    /// Hands towns over as fast as behind a loading screen, whatever a frame
    /// then takes: for a picture sweep, which waits for them anyway.
    pub hurried: bool,
}

impl NearTowns {
    /// Draws the towns of `towns` (shared with the ground that paints them).
    pub fn new(towns: Arc<MapTowns>) -> NearTowns {
        let stage = towns.towns.iter().map(|_| Stage::Far).collect();
        NearTowns {
            towns,
            stage,
            collector: collection::Collector::default(),
            arrivals: Arrivals::default(),
            livestock: None,
            cats: None,
            fires: Default::default(),
            struck: Vec::new(),
            lead: None,
            gone: Vec::new(),
            materials: Default::default(),
            hurried: false,
        }
    }

    /// Local conversation. The player's choice of volume is private, like reading a book.
    pub fn consult_archive(&mut self, world: &mut World, topic: &str) -> EngineResult<bool> {
        for stage in &mut self.stage {
            if let Stage::Drawn(here) = stage {
                if let Some(reader) = &mut here.reader {
                    return reader.consult(world, topic);
                }
            }
        }
        Ok(false)
    }

    /// Leaving towns have already stopped ticking before eviction removes
    /// the first mesh. Never address a wheel after its town unloads.
    pub fn tick_landmarks(
        &mut self,
        world: &mut World,
        dt: f32,
        dial_open: bool,
        daylight: f32,
        observer: Option<&crate::host::Avatar>,
        now: Moment,
    ) -> EngineResult<()> {
        for stage in &mut self.stage {
            // Synchronise the sight as each piece arrives. Other machinery
            // starts only once the town has finished its normal handover.
            let (here, running) = match stage {
                Stage::Drawn(here) => (here, dt),
                Stage::Arriving(_, here) | Stage::Finishing(_, here, _) => (here, 0.),
                _ => continue,
            };
            here.effects.tick(world, daylight, now)?;
            self.struck.extend(here.strikes.iter_mut().filter_map(|s| s.heard(now)));
            if let Some(log) = &mut here.galley {
                log.sync(world, observer.map(|p| &p.kit.quests))?;
            }
            let tide = here.tide.advance(dial_open, dt);
            for wheel in &mut here.wheels {
                wheel.advance(world, running, tide, now)?;
            }
            let who = palace::Onlooker {
                feet: observer.map(|p| Vec3::from_array(p.feet)),
                lead: self.lead,
                quests: observer.map(|p| &p.kit.quests),
            };
            here.live(world, running, daylight, now, who, &mut self.struck)?;
        }
        Ok(())
    }

    /// Use the same time and regional forecast on both sides of a visit.
    pub fn tick_quays(
        &mut self,
        world: &mut World,
        time_hours: f32,
        weather: &crate::weather::WeatherFile,
        observer: Option<&crate::host::Avatar>,
    ) -> EngineResult<Option<String>> {
        for stage in &mut self.stage {
            if let Stage::Drawn(here) = stage {
                if let Some(rounds) = &mut here.rounds {
                    return rounds.tick(world, time_hours, weather, &self.towns.land, observer);
                }
            }
        }
        Ok(None)
    }

    pub fn quay_notice(&self, observer: Option<&crate::host::Avatar>) -> Option<&crate::pockets::Inspectable> {
        let p = observer.filter(|p| p.dead_since.is_none())?;
        self.stage.iter().find_map(|stage| match stage {
            Stage::Drawn(here) => here.rounds.as_ref()?.near(p.feet),
            _ => None,
        })
    }

    /// Only the outside of the serving board offers the cook’s log.
    pub fn galley_log(&self, observer: Option<&crate::host::Avatar>) -> Option<&crate::pockets::Inspectable> {
        let p = observer.filter(|p| p.dead_since.is_none())?;
        self.stage.iter().find_map(|stage| match stage {
            Stage::Drawn(here) => here.galley.as_ref()?.near(p.feet, &p.kit.quests),
            _ => None,
        })
    }

    /// Only complete towns participate. No work is deferred to the first
    /// visitor, and the sites disappear as soon as removal starts.
    pub fn door_sites(&self) -> impl Iterator<Item = &DoorSite> {
        self.stage.iter().flat_map(|stage| match stage {
            Stage::Drawn(here) => here.doors.as_slice(),
            _ => &[],
        })
    }

    pub(crate) fn linked_doors(&self) -> impl Iterator<Item = (&DoorSite, Option<OpeningId>)> {
        self.stage
            .iter()
            .filter_map(|s| match s {
                Stage::Drawn(here) => Some(here.doors.iter().zip(here.door_links.iter().copied())),
                _ => None,
            })
            .flatten()
    }

    fn publish(&mut self, k: usize, mut here: Box<Here>, inside: InsideLights) {
        // Engine portals are at the facade. The leaf is half a wall
        // thickness further inside. Match once rather than every tick.
        here.door_links = inside
            .doors
            .iter()
            .map(|site| {
                here.spawned
                    .doors
                    .iter()
                    .find(|(sill, _)| sill.distance_squared(site.at) < 0.5 * 0.5)
                    .map(|&(_, id)| id)
            })
            .collect();
        here.doors = inside.doors;
        self.fires.insert(k, inside.fires);
        self.stage[k] = Stage::Drawn(here);
    }

    /// Where fires burn inside the open buildings of a drawn town (world
    /// metres): its hearths, forges and ovens; empty before it is drawn.
    pub fn fires_inside(&self, place: &str) -> &[Vec3] {
        let places = &self.towns.land.map.places;
        (self.towns.towns.iter())
            .position(|t| places[t.place].id == place)
            .and_then(|k| self.fires.get(&k))
            .map_or(&[], Vec::as_slice)
    }

    /// The lasting sounds of a drawn town's landmarks: kinds of
    /// `ambience.emitters` in data/sounds.json, and where.
    pub fn voices_of(&self, place: &str) -> &[(&'static str, Vec3)] {
        let places = &self.towns.land.map.places;
        (self.towns.towns.iter().zip(&self.stage))
            .find_map(|(t, stage)| match stage {
                Stage::Drawn(here) if places[t.place].id == place => Some(here.voices.as_slice()),
                _ => None,
            })
            .unwrap_or(&[])
    }

    /// What the landmarks struck since the last call, and where: names of
    /// `ambience.landmarks` in data/sounds.json.
    pub fn take_struck(&mut self) -> Vec<(&'static str, Vec3)> {
        std::mem::take(&mut self.struck)
    }

    /// Plants each town's farm animals as it is drawn (and leaves the
    /// still hens of the dressing out: live ones walk there).
    pub fn with_livestock(mut self, livestock: crate::livestock::Livestock) -> NearTowns {
        self.livestock = Some(livestock);
        self
    }

    /// Lets each town's cats loose as it is drawn.
    pub fn with_cats(mut self, cats: crate::town_cats::TownCats) -> NearTowns {
        self.cats = Some(cats);
        self
    }

    /// Walks the towns' animals on by `dt`; the cats watch the player's
    /// `feet` and nap more in `daylight` (0..1).
    pub fn tick_animals(
        &mut self,
        world: &mut World,
        dt: f32,
        feet: Vec3,
        daylight: f32,
    ) -> EngineResult<()> {
        if let Some(l) = self.livestock.as_mut() {
            let ground = &self.towns.ground;
            l.tick(world, dt, &|x, z| ground.drawn_height(x, z))?;
        }
        if let Some(c) = self.cats.as_mut() {
            c.tick(world, dt, feet, daylight)?;
        }
        Ok(())
    }

    /// What the towns' animals need made before the first town is drawn:
    /// call it while loading.
    pub fn prepare_animals(&mut self, world: &mut World) -> EngineResult<bool> {
        match self.cats.as_mut() {
            Some(c) => c.prepare_one(world),
            None => Ok(true),
        }
    }

    /// The towns' cats, when let loose.
    pub fn cats(&self) -> Option<&crate::town_cats::TownCats> {
        self.cats.as_ref()
    }

    /// The towns' animals, when planted.
    pub fn livestock(&self) -> Option<&crate::livestock::Livestock> {
        self.livestock.as_ref()
    }

    /// The plan of the map town at `place` (a place id), planned once.
    pub fn planned_of(&self, place: &str) -> Option<Arc<Planned>> {
        let places = &self.towns.land.map.places;
        let k = (self.towns.towns.iter()).position(|t| places[t.place].id == place)?;
        self.towns.planned(k)
    }

    /// The towns, to paint into the ground ([`crate::land::spawn_land`]).
    pub fn map(&self) -> Arc<MapTowns> {
        self.towns.clone()
    }

    /// How a town is drawn: inns, shops, temples and halls stand open,
    /// furnished inside (and every house, wall and piece of furniture is solid).
    fn look(&self) -> TownLook {
        TownLook {
            hens: self.livestock.is_none(),
            interiors: true,
            lit_windows: true,
            ..TownLook::default()
        }
    }

    /// How far town `k` is from the nearest of `near` (m, on the map).
    fn dist(&self, near: &[Vec3], k: usize) -> f32 {
        self.towns.stream_distance(near, k)
    }

    /// The town nearest to any of `near` (within `reach`) that is still far.
    fn nearest_far(&self, near: &[Vec3], reach: f32) -> Option<usize> {
        (0..self.stage.len())
            .filter(|&k| matches!(self.stage[k], Stage::Far) && self.dist(near, k) < reach)
            .min_by(|&a, &b| self.dist(near, a).total_cmp(&self.dist(near, b)))
    }

    /// Queue the same single worker used in play, once the true spawn is
    /// known. No world handles or uploads until draw_near, after the land.
    pub fn prepare_start(&mut self, feet: Vec3) -> EngineResult<()> {
        if !self.busy() && !self.stage.iter().any(|s| matches!(s, Stage::Ready(_))) {
            if let Some(k) = self.nearest_far(&[feet], NEAR_M) {
                self.start_build(k)?;
            }
        }
        Ok(())
    }

    fn start_build(&mut self, k: usize) -> EngineResult<()> {
        debug_assert!(matches!(self.stage[k], Stage::Far));
        let (towns, look) = (self.towns.clone(), self.look());
        let shelf = self.livestock.as_ref().map(|l| l.shelf());
        let build = engine::parallel::spawn_background("solvane-town", move || {
            let _timed = crate::loading::timeline::span(format!("town {k}"));
            let Some(planned) = towns.planned(k) else {
                return Ok(None);
            };
            let (town, art, lights) = towns.prepare(k, &planned, look)?;
            // The animal models are read here, not in a frame.
            let herds = (shelf.as_ref())
                .map(|s| s.prepare(&planned.plan))
                .transpose()?;
            Ok(Some(Built {
                life: towns.prepare_life(k)?,
                planned,
                town,
                art,
                lights,
                herds,
            }))
        })
        .map_err(|e| EngineError::InvalidValue(format!("a town's thread: {e}")))?;
        self.stage[k] = Stage::Building(build);
        Ok(())
    }

    /// Whether a town is being handed over: that is enough for a frame.
    pub fn arriving(&self) -> bool {
        self.stage.iter().any(|s| matches!(s, Stage::Arriving(..) | Stage::Finishing(..)))
    }

    /// Only wait for towns the arrival camera can see. An old town
    /// unloading elsewhere must not hold up the new one.
    pub fn ready_near(&self, feet: Vec3) -> bool {
        self.missing_near(feet).is_none()
    }

    /// The first town near `feet` that is not in yet.
    pub fn missing_near(&self, feet: Vec3) -> Option<String> {
        let k = (0..self.stage.len()).find(|&k| {
            !matches!(self.stage[k], Stage::Drawn(_)) && self.dist(&[feet], k) < NEAR_M
        })?;
        let town = self.towns.towns[k].place;
        Some(self.towns.land.map.places[town].id.clone())
    }

    fn pending_near(&self, feet: Vec3) -> bool {
        self.stage.iter().enumerate().any(|(k, stage)| match stage {
            Stage::Far | Stage::Ready(_) => self.dist(&[feet], k) < NEAR_M,
            Stage::Building(_) | Stage::Arriving(..) | Stage::Finishing(..) => true,
            Stage::Drawn(_) | Stage::Leaving(_) => false,
        })
    }

    /// Behind the loading screen: brings every town within [`NEAR_M`] of
    /// `feet` into the world, built on its own thread as when one walks up
    /// to a town, and handed over in big slices for about `budget` a call,
    /// so the loading screen keeps moving (a capital drawn in one go held
    /// one frame for 17 s on the laptop). Returns the towns that came in
    /// with this call, and whether every town near `feet` is in.
    pub fn draw_near(
        &mut self,
        world: &mut World,
        feet: Vec3,
        budget: std::time::Duration,
    ) -> EngineResult<(Vec<String>, bool)> {
        // A wilderness start must not wait for a distant town that only
        // qualifies for speculative preparation during ordinary play.
        if !self.pending_near(feet) {
            return Ok((Vec::new(), true));
        }
        let t = std::time::Instant::now();
        // (Behind the title room the frames are seen.)
        let covered = world.loading_shown();
        let slice = if covered { Self::loading_slice(budget) } else { HandOver::default() };
        let mut came = Vec::new();
        let done = loop {
            // One slice of an arriving town a call where the frame is seen:
            // the renderer uploads it in the next one. (Behind the loading
            // screen it uploads over as many frames as it needs.)
            let sliced = (self.stage.iter()).any(|s| matches!(s, Stage::Arriving(..)));
            came.extend(self.update_slice(world, &[feet], Some(slice))?);
            if !self.pending_near(feet) {
                break true;
            }
            let building =
                (self.stage.iter()).any(|s| matches!(s, Stage::Building(b) if !b.is_finished()));
            if building || (sliced && !covered) || t.elapsed() >= budget {
                break false;
            }
        };
        Ok((came, done))
    }

    /// Draws the nearest town within [`NEAR_M`] of `feet` not yet drawn, in
    /// one go, holding the frame (tests; the game uses
    /// [`NearTowns::draw_near`]). Returns its place id.
    pub fn draw_now(&mut self, world: &mut World, feet: Vec3) -> EngineResult<Option<String>> {
        let Some(k) = self.nearest_far(&[feet], NEAR_M) else {
            return Ok(None);
        };
        let towns = self.towns.clone();
        let Some(planned) = towns.planned(k) else {
            self.stage[k] = Stage::Drawn(Box::default());
            return Ok(None);
        };
        // In one go (with the ground: the fences and hedges round the back
        // yards too), keeping what went in so it can come out again.
        let mut here = Box::<Here>::default();
        let all = HandOver {
            seconds: f32::INFINITY,
            vertices: usize::MAX,
            solids: usize::MAX,
        };
        let (mut town, art, lights) = towns.prepare(k, &planned, self.look())?;
        if let Some(mut h) = art {
            while !h.spawn_some(world, &mut here, &mut self.materials, all.solids)? {}
        }
        if let Some(mut life) = towns.prepare_life(k)? {
            while !life.enter(world)? {}
            here.voices.extend(life.voices());
            here.life = Some(life);
        }
        while !town.spawn_some(world, &mut here.spawned, all)? {}
        for step in [Last::Lights, Last::Livestock, Last::Cats, Last::Smoke] {
            self.finish(world, &planned, &lights, step, &mut here)?;
        }
        self.publish(k, here, lights);
        Ok(Some(towns.land.map.places[towns.towns[k].place].id.clone()))
    }

    pub fn tune_wells(&mut self, world: &mut World, now: f32) -> EngineResult<()> {
        if let Some(id) = self.materials.ascension {
            let phase = crate::sylvaris::resonance(now);
            if self.materials.resonance != Some(phase) {
                world.set_material_param(id, 0, [phase as f32, 0., 0., 0.])?;
                self.materials.resonance = Some(phase);
            }
        }
        Ok(())
    }

    /// The canvases of the Athenaeum come alive round `chest`, if one may
    /// walk into them.
    pub fn wake_pictures(&mut self, world: &mut World, chest: Option<Vec3>) -> EngineResult<()> {
        match self.materials.oils {
            Some(id) => world.set_material_param(id, 0, crate::pictures::woken_by(chest)),
            None => Ok(()),
        }
    }

    /// Brings the towns within [`NEAR_M`] of any of `near` (the player,
    /// the far ends of open portals) into the world without holding a frame
    /// up: one at a time, the nearest first, built on a thread of its own
    /// (ahead of time, from [`PREPARE_M`]; one built town waits at most) and
    /// then handed over a few pieces a frame. Call it once a frame.
    /// Returns a town's place id on the frame its last piece is in.
    pub fn update(&mut self, world: &mut World, near: &[Vec3]) -> EngineResult<Option<String>> {
        let covered = world.loading_shown() || self.hurried;
        let slice = covered.then(|| Self::loading_slice(std::time::Duration::from_millis(24)));
        self.update_slice(world, near, slice)
    }

    // One covered handover budget shared by world entry and portal travel.
    fn loading_slice(budget: std::time::Duration) -> HandOver {
        HandOver {
            seconds: budget.as_secs_f32(),
            vertices: 1_500_000,
            solids: 4096,
        }
    }

    /// `slice` is how much of a town one call hands over; `None` while the
    /// game plays: what this frame has time to spare for, and nothing in a
    /// frame without any.
    fn update_slice(
        &mut self,
        world: &mut World,
        near: &[Vec3],
        slice: Option<HandOver>,
    ) -> EngineResult<Option<String>> {
        self.collector.update(world, near, || {
            self.stage
                .iter()
                .enumerate()
                .filter_map(|(k, s)| {
                    matches!(s, Stage::Drawn(_))
                        .then(|| (k, self.towns.land.map.places[self.towns.towns[k].place].at))
                })
                .collect()
        });
        self.let_go(world, near);
        let busy = (self.stage.iter()).position(|s| {
            matches!(
                s,
                Stage::Building(_) | Stage::Arriving(..) | Stage::Finishing(..)
            )
        });
        let Some(k) = busy else {
            // A built town comes in once someone is near; one nobody came
            // near is let go.
            let ready: Vec<usize> = (0..self.stage.len())
                .filter(|&k| matches!(self.stage[k], Stage::Ready(_)))
                .collect();
            if let Some(&k) = (ready.iter())
                .filter(|&&k| self.dist(near, k) < NEAR_M)
                .min_by(|&&a, &&b| self.dist(near, a).total_cmp(&self.dist(near, b)))
            {
                let Stage::Ready(mut built) = std::mem::replace(&mut self.stage[k], Stage::Far)
                else {
                    unreachable!("a ready town")
                };
                // From whoever is nearest to it.
                let at = self.towns.land.map.places[self.towns.towns[k].place].at;
                let from = (near.iter().copied())
                    .min_by(|p, q| {
                        let d = |n: &Vec3| flat::dist(at, n);
                        d(p).total_cmp(&d(q))
                    })
                    .unwrap_or_default();
                built.town.nearest_first(from.x as f64, from.z as f64);
                self.stage[k] = Stage::Arriving(built, Box::default());
                return Ok(None);
            }
            let mut waiting = false;
            for k in ready {
                if self.dist(near, k) > FORGET_M {
                    self.stage[k] = Stage::Far;
                } else {
                    waiting = true;
                }
            }
            // With a town waiting, only one that is near already is built.
            let reach = if waiting {
                NEAR_M
            } else {
                self.collector.prepare_m()
            };
            if let Some(k) = self.nearest_far(near, reach) {
                self.start_build(k)?;
            }
            return Ok(None);
        };
        // (One still being built hands nothing over yet.)
        let building = matches!(self.stage[k], Stage::Building(_));
        let slice = slice.or_else(|| if building { Some(HandOver::default()) } else { HandOver::spare(world) });
        let Some(slice) = slice else { return Ok(None) };
        match std::mem::replace(&mut self.stage[k], Stage::Far) {
            Stage::Building(build) if !build.is_finished() => {
                self.stage[k] = Stage::Building(build);
            }
            Stage::Building(build) => {
                let built = build.join().map_err(|_| {
                    EngineError::InvalidValue("a town's thread panicked".to_string())
                })??;
                // (No town at this place: it stays as drawn, with nothing to draw.)
                if let Some(built) = built {
                    self.stage[k] = Stage::Ready(Box::new(built));
                }
            }
            Stage::Arriving(mut built, mut here) => {
                let t = std::time::Instant::now();
                let done = self.arrive_some(world, &mut built, &mut here, slice)?;
                let ms = t.elapsed().as_secs_f32() * 1000.0;
                self.arrivals.frames += 1;
                self.arrivals.worst_slice_ms = self.arrivals.worst_slice_ms.max(ms);
                self.stage[k] = if done {
                    Stage::Finishing(built, here, Last::Lights)
                } else {
                    Stage::Arriving(built, here)
                };
            }
            Stage::Finishing(mut built, mut here, step) => {
                let t = std::time::Instant::now();
                let mut more = false;
                match (step, built.herds.as_mut(), self.livestock.as_mut()) {
                    // A few herds a frame, all made ready on the town's thread.
                    (Last::Livestock, Some(herds), Some(l)) => {
                        let land = self.towns.ground.clone();
                        let ground = |x: f32, z: f32| land.drawn_height(x, z);
                        more =
                            !l.plant_some(world, herds, &ground, HERDS_A_FRAME, &mut here.herds)?;
                    }
                    _ => self.finish(world, &built.planned, &built.lights, step, &mut here)?,
                }
                world.spend_spare(t);
                let ms = t.elapsed().as_secs_f32() * 1000.0;
                let worst = &mut self.arrivals.last_steps_ms[step as usize];
                *worst = worst.max(ms);
                self.arrivals.frames += 1;
                if more {
                    self.stage[k] = Stage::Finishing(built, here, step);
                    return Ok(None);
                }
                let next = match step {
                    Last::Lights => Last::Livestock,
                    Last::Livestock => Last::Cats,
                    Last::Cats => Last::Smoke,
                    Last::Smoke => {
                        self.arrivals.towns += 1;
                        self.publish(k, here, built.lights);
                        let towns = &self.towns;
                        return Ok(Some(towns.land.map.places[towns.towns[k].place].id.clone()));
                    }
                };
                self.stage[k] = Stage::Finishing(built, here, next);
            }
            other => self.stage[k] = other,
        }
        Ok(None)
    }

    /// A slice of a town's arrival: its landmark, what lives there, then the
    /// town itself; true once all of it is in.
    fn arrive_some(
        &mut self,
        world: &mut World,
        built: &mut Built,
        here: &mut Here,
        slice: HandOver,
    ) -> EngineResult<bool> {
        let t = std::time::Instant::now();
        // (Nobody looks: a frame may be long.)
        let hurried = self.hurried;
        let more = || hurried && t.elapsed().as_secs_f32() < 0.25;
        if let Some(art) = built.art.as_mut() {
            let mut all = art.spawn_some(world, here, &mut self.materials, slice.solids)?;
            while !all && more() {
                all = art.spawn_some(world, here, &mut self.materials, slice.solids)?;
            }
            if all {
                built.art = None;
            }
        } else if let Some(mut life) = built.life.take() {
            let mut all = life.enter(world)?;
            while !all && more() {
                all = life.enter(world)?;
            }
            if all {
                here.voices.extend(life.voices());
                here.life = Some(life);
            } else {
                built.life = Some(life);
            }
        } else {
            return built.town.spawn_some(world, &mut here.spawned, slice);
        }
        world.spend_spare(t);
        Ok(false)
    }

    /// Takes towns out of the world that everyone of `near` is past
    /// [`FORGET_M`] from: one town at a time, a slice of [`LEAVE_S`] a
    /// frame. A town left this way is built again in the background when
    /// someone comes back within [`PREPARE_M`].
    fn let_go(&mut self, world: &mut World, near: &[Vec3]) {
        if let Some(k) = (0..self.stage.len()).find(|&k| matches!(self.stage[k], Stage::Leaving(_)))
        {
            let Stage::Leaving(mut here) = std::mem::replace(&mut self.stage[k], Stage::Far) else {
                unreachable!("a leaving town")
            };
            if here.take_out_some(world, self.livestock.as_mut(), self.cats.as_mut(), LEAVE_S) {
                self.fires.remove(&k);
                let towns = &self.towns;
                self.gone
                    .push(towns.land.map.places[towns.towns[k].place].id.clone());
            } else {
                self.stage[k] = Stage::Leaving(here);
            }
            return;
        }
        // A portal may have opened or the player returned since the snapshot.
        let far = self
            .collector
            .take(|k| {
                matches!(self.stage[k], Stage::Drawn(_))
                    .then(|| self.towns.stream_distance(near, k))
            })
            .or_else(|| {
                // Normal distance expiry still works without a reported GPU budget.
                (0..self.stage.len()).find(|&k| {
                    matches!(self.stage[k], Stage::Drawn(_)) && self.dist(near, k) > FORGET_M
                })
            });
        if let Some(k) = far {
            if let Stage::Drawn(here) = std::mem::replace(&mut self.stage[k], Stage::Far) {
                self.stage[k] = Stage::Leaving(here);
            }
        }
    }

    /// The towns taken out of the world since the last call (place ids):
    /// their folk and sounds go with them.
    pub fn take_gone(&mut self) -> Vec<String> {
        std::mem::take(&mut self.gone)
    }

    /// The same driver-budget signal used to retire distant towns.
    pub fn vram_pressure(&self) -> bool {
        self.collector.under_pressure()
    }

    /// How many towns stand in the world now (drawn or still finishing).
    pub fn drawn(&self) -> usize {
        (self.stage.iter())
            .filter(|s| {
                matches!(
                    s,
                    Stage::Drawn(_) | Stage::Arriving(..) | Stage::Finishing(..)
                )
            })
            .count()
    }

    /// What towns coming in while the game ran have cost its frames.
    pub fn arrivals(&self) -> Arrivals {
        self.arrivals
    }

    /// True while a town is being built or handed over.
    pub fn busy(&self) -> bool {
        (self.stage.iter()).any(|s| {
            matches!(
                s,
                Stage::Building(_) | Stage::Arriving(..) | Stage::Finishing(..)
            )
        })
    }

    /// One of the things a town gets once its houses stand: the fires and
    /// lamps in its open buildings, its farm animals, its cats, chimney
    /// smoke and the wall's beacons.
    fn finish(
        &mut self,
        world: &mut World,
        planned: &Planned,
        lights: &InsideLights,
        step: Last,
        here: &mut Here,
    ) -> EngineResult<()> {
        let plan = &planned.plan;
        match step {
            Last::Lights => light_inside(world, lights, here)?,
            Last::Livestock => {
                if let Some(l) = self.livestock.as_mut() {
                    let ground = &self.towns.ground;
                    l.plant(world, plan, &|x, z| ground.drawn_height(x, z), &mut here.herds)?;
                }
            }
            Last::Cats => {
                if let Some(c) = self.cats.as_mut() {
                    here.cats = Some(c.plant(world, plan, &planned.cat_spots)?.0);
                }
            }
            Last::Smoke => {
                for (i, &tip) in lights.steam.iter().enumerate() {
                    let steam = ParticleEmitter::smoke(tip, 2.2)
                        .with_velocity(Vec3::new(0.35, 3.2, 0.45))
                        .with_color(rgba(242, 231, 211, 172))
                        .with_secondary_color(rgba(203, 202, 221, 55))
                        .with_lifetime(4.5)
                        .with_rate(4.)
                        .with_seed(i as u32 + 302);
                    here.effects.add(world, steam, 240.)?;
                }
                for (k, c) in chimney_tops(plan).into_iter().enumerate() {
                    if k % 3 == 0 {
                        let at = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
                        here.effects.add(
                            world,
                            ParticleEmitter::smoke(at, 0.9).with_rate(6.),
                            175.,
                        )?;
                    }
                }
                if let Some(w) = &plan.wall {
                    for b in beacons(w) {
                        let at = Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32);
                        here.effects
                            .add(world, ParticleEmitter::flames(at, 0.8), 150.)?;
                        here.effects.add(
                            world,
                            ParticleEmitter::smoke(at + Vec3::Y * 0.8, 0.5),
                            185.,
                        )?;
                        here.effects.light(world, Lamp::fire(at + Vec3::Y * 0.4))?;
                    }
                }
                // A war town's braziers: flames in each, a lamp in every other one,
                // and red dust hanging low over its streets.
                if let Some(f) = &plan.fortress {
                    let [cx, cz] = plan.centre;
                    let ground = self.towns.land.height(cx as f32, cz as f32);
                    let r = plan.radius as f32;
                    let fog = world.local_fog_mut().spawn(
                        LocalFog::haze(
                            (cx as f32, ground + 7.0, cz as f32),
                            (r * 2.4, 18.0, r * 2.4),
                        )
                        .ellipsoid()
                        .density(DUST_DENSITY)
                        .color(Color::rgb(196, 138, 98))
                        .falloff(5.0)
                        .edge(r * 0.4)
                        .patchiness(0.45)
                        .patch_size(18.0)
                        .wind((1.2, 0.0, 0.4))
                        .seed(f.seed as u32),
                    )?;
                    here.fogs.push(fog);
                    for (k, b) in f.fires().into_iter().enumerate() {
                        let at = Vec3::new(b[0] as f32, b[1] as f32 + 0.2, b[2] as f32);
                        here.effects
                            .add(world, ParticleEmitter::flames(at, 0.45), 100.)?;
                        if k % 2 == 0 {
                            here.effects.light(
                                world,
                                Lamp::fire(at + Vec3::Y * 0.3).intensity(4.).range(8.),
                            )?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    

    fn map() -> WorldMap {
        WorldMap::load(
            solvane_base::repo::data(),
            "veridia",
        )
        .expect("the Veridia map loads")
    }

    #[test]
    fn the_rotated_inn_door_fits_the_opening_in_engines_front_wall() {
        use engine::settlement::{building::house_shape, rng::Rng, town::make_building};
        let site = TownSite::new(1, 0., 0., 2., &|_, _| 3.);
        let b = make_building(
            0,
            BuildingKind::Inn,
            7.,
            6.,
            0.,
            -1.,
            1.,
            0.,
            5.,
            4.,
            false,
            false,
            false,
            1,
            &site,
            &mut Rng::new(3),
        );
        let house = house_shape(&b);
        let ground = &house.storeys[0];
        let gap = ground
            .walls
            .iter()
            .flat_map(|w| &w.opens)
            .find(|o| o.door)
            .unwrap();
        let door = DoorSite::framed(&b, &plan_interior(&b, InteriorUse::Own)).unwrap();
        assert_eq!(door.yaw_deg, 90.);
        assert_eq!(door.width, (gap.s1 - gap.s0) as f32);
        assert_eq!(door.at.x, (b.cx + ground.front + WALL_THICK / 2.) as f32);
        assert_eq!(door.at.z, b.cz as f32);
        let lintel = (b.floor_y + ground.y0 + gap.t1) as f32;
        assert!((door.at.y + door.height - lintel).abs() < 0.001);
    }

    #[test]
    fn body_placement_uses_prepared_town_floors() {
        let game = concat!(include_str!("main.rs"), include_str!("play_loop.rs"));
        assert!(game.contains(".body_y("));
        assert!(!game.contains("dungeon::body_y("));
        // Pets stand on the floor the game hands them: the towns' floors.
        assert!(game.contains("pets.draw(world, &host, &creature_models, &|p, h| map_towns.depths(p, h)"));
        let pets = include_str!("pet_bodies.rs");
        assert!(!pets.contains("dungeon::body_y(") && !pets.contains("dungeon::depths("));
        let space = include_str!("space.rs");
        assert!(space.contains("self.towns.body_y(pos, PET_TALL_M)") && space.contains("self.towns.depths(pos, tall)"));
    }

    #[test]
    fn town_sites_use_the_same_style_for_the_whole_map() {
        let map: WorldMap = serde_json::from_str(include_str!(
            "../../areas/tests/fixtures/town_palette.json"
        ))
        .unwrap();
        let site = town_site(&map, &map.places[0], &|_, _| 0.).unwrap();
        let quarter = &site.districts[0].culture;
        assert_eq!(site.culture.paints, [[25, 80, 95]]);
        assert_eq!(quarter.paints, site.culture.paints);
        assert_eq!(quarter.arcades, 1.);
        assert_eq!(site.culture.covers, Culture::coastal().covers);
        assert_eq!(quarter.covers, Culture::dwarf().covers);

        // Only the adapter may construct a base style. Planning must use
        // the validated resolution for every district, without filtering.
        let source = include_str!("towns.rs");
        let site = source
            .split("pub fn town_site")
            .nth(1)
            .unwrap()
            .split("Some(site)")
            .next()
            .unwrap();
        assert!(site.contains(".town_recipe(place)"));
        assert!(!site.contains("filter_map"));
        for sibling in [
            site,
            include_str!("townsfolk.rs"),
            include_str!("towns/landmarks.rs"),
        ] {
            assert!(!sibling.contains("Culture::"));
            assert!(!sibling.contains(".palette()"));
            assert!(!sibling.contains(".crested"));
        }
    }

    #[test]
    fn every_town_of_a_known_people_becomes_a_site_with_its_roads() {
        let map = map();
        let flat = |_: f64, _: f64| 0.0;
        let mut built = 0;
        let mut crested = Vec::new();
        for p in map.places.iter().filter(|p| p.kind == "settlement") {
            let known = map.town_recipe(p).unwrap().is_some();
            let site = town_site(&map, p, &flat);
            assert_eq!(site.is_some(), known, "{}", p.id);
            if let Some(s) = site {
                built += 1;
                if s.culture.crested {
                    crested.push(p.id.as_str());
                }
                let roads = s.roads.as_ref().map_or(0, |r| r.len());
                assert!(roads >= 1, "{} has no road out", p.id);
                assert_eq!(s.radius, p.footprint_m.map(|f| f as f64));
            }
        }
        assert_eq!(crested, ["solkara"]);
        assert!(built >= 6, "only {built} towns");
        let oak = map.places.iter().find(|p| p.id == "oakhaven").unwrap();
        let site = town_site(&map, oak, &flat).unwrap();
        assert_eq!(site.culture.name, "frontier");
        assert_eq!(site.size, 3.0);
        assert_eq!(site.culture.rampart, Rampart::Palisade);
        assert!(site.wall.is_some());
        let val = map.places.iter().find(|p| p.id == "valenport").unwrap();
        let site = town_site(&map, val, &flat).unwrap();
        assert_eq!(site.culture.rampart, Rampart::Stone);
        assert!(site.harbour.is_some());
        assert_eq!(site.districts.len(), val.districts.len());
        // Valenport's tall door steps keep to the house walls, in every quarter (Arnd, 2026-12-17).
        assert!(site.culture.wall_stairs && site.districts.iter().all(|d| d.culture.wall_stairs));
        assert!(!town_site(&map, oak, &flat).unwrap().culture.wall_stairs);
        // A quarter at bearing 90 (east) lies along +x.
        let q = District {
            culture: Culture::dwarf(),
            dir: {
                let b = 90f64.to_radians();
                (-b.cos()).atan2(b.sin())
            },
            spread: 0.5,
            from: 0.3,
        };
        assert!(q.dir.abs() < 1e-9);
    }

    #[test]
    #[ignore = "slow: builds a full starting town"]
    fn entry_prepares_only_nearby_towns_and_publishes_once() {
        let land = Arc::new(Continent::new(map(), None, 16.0));
        let mut towns = NearTowns::new(Arc::new(MapTowns::new(land.clone())));
        let mut world = World::new();
        let oak = land.map.places.iter().find(|p| p.id == "oakhaven").unwrap();
        let feet = Vec3::new(oak.at[0], 0., oak.at[1]);
        let outside = (1..80)
            .map(|i| feet + Vec3::X * (i as f32 * 125.))
            .find(|at| {
                towns.nearest_far(&[*at], NEAR_M).is_none()
                    && towns.nearest_far(&[*at], PREPARE_M).is_some()
            })
            .expect("a town in the preload ring");
        let budget = std::time::Duration::from_millis(100);
        assert!(towns.ready_near(outside));
        assert!(!towns.ready_near(feet));
        towns.prepare_start(outside).unwrap();
        assert_eq!(
            towns.draw_near(&mut world, outside, budget).unwrap(),
            (vec![], true)
        );
        assert!(!towns.busy());
        let before = world.entity_count();
        towns.prepare_start(feet).unwrap();
        towns.prepare_start(feet).unwrap();
        assert_eq!(
            towns
                .stage
                .iter()
                .filter(|s| matches!(s, Stage::Building(_)))
                .count(),
            1
        );
        assert_eq!(world.entity_count(), before);
        assert_eq!(towns.drawn(), 0);
        let mut came = Vec::new();
        let start = std::time::Instant::now();
        loop {
            let (next, done) = towns.draw_near(&mut world, feet, budget).unwrap();
            came.extend(next);
            if done {
                break;
            }
            assert!(start.elapsed().as_secs() < 300);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(came, ["oakhaven"]);
        assert!(towns.ready_near(feet));
        assert!(world.entity_count() > before);
        assert_eq!(
            towns.draw_near(&mut world, feet, budget).unwrap(),
            (vec![], true)
        );
        assert!(!towns.busy());
    }

    /// A town everyone has gone far from leaves the world whole: its
    /// pieces, panes, lamps and dust, and comes back when someone returns.
    /// (Before 2026-12-11 a drawn town stayed for good: Valenport held ~4 GB
    /// of the laptop's GPU memory wherever the player went.)
    #[test]
    #[ignore = "slow"]
    fn a_town_everyone_left_goes_out_of_the_world_and_comes_back() {
        let land = Arc::new(Continent::new(map(), None, 16.0));
        let mut towns = NearTowns::new(Arc::new(MapTowns::new(land.clone())));
        let mut world = World::new();
        let (entities, lamps) = (world.entity_count(), world.lamps().count());
        let oak = land.map.places.iter().find(|p| p.id == "oakhaven").unwrap();
        let feet = Vec3::new(oak.at[0], 0.0, oak.at[1]);
        let drawn = towns.draw_now(&mut world, feet).unwrap();
        assert_eq!(drawn.as_deref(), Some("oakhaven"));
        let oak_plan = towns.planned_of("oakhaven").unwrap();
        let doors: Vec<_> = towns.door_sites().copied().collect();
        assert_eq!(doors.len(), open_buildings(&oak_plan.plan).count() + 6);
        for b in open_buildings(&oak_plan.plan) {
            let path = way_in(&oak_plan.plan, b.kind, 3.).unwrap();
            assert!(doors
                .iter()
                .any(|d| d.at.to_array() == path.door && d.yaw_deg == path.yaw_deg));
        }
        assert!(world.entity_count() > entities + 100, "the town is drawn");
        let hearth = towns.fires_inside("oakhaven")[0];
        world.look_orbit(hearth, 0., 1., 0.5);
        towns.tick_landmarks(&mut world, 0., false, 0., None, Moment::default()).unwrap();
        assert!(world.lamps().count() > lamps, "its lamps are lit");
        assert_eq!(
            towns.linked_doors().filter(|(_, r)| r.is_some()).count(),
            doors.len()
        );
        // A new settlement can fill any gap along the road. Go beyond
        // the easternmost town so the test always crosses the eviction radius.
        let east = land.map.places.iter()
            .filter(|p| p.kind == "settlement")
            .map(|p| p.at[0])
            .fold(feet.x, f32::max);
        let away = Vec3::new(east + FORGET_M + 100., feet.y, feet.z);
        let mut gone = vec![];
        for _ in 0..100_000 {
            towns.update(&mut world, &[away]).unwrap();
            gone.extend(towns.take_gone());
            if !gone.is_empty() {
                break;
            }
        }
        assert_eq!(gone, ["oakhaven"]);
        assert_eq!(towns.door_sites().count(), 0);
        assert_eq!(world.entity_count(), entities, "every piece and pane left");
        assert_eq!(world.room_count(), (0, 0, 0));
        assert_eq!(world.lamps().count(), lamps, "every lamp went out");
        assert_eq!(towns.drawn(), 0);
        assert!(towns.fires_inside("oakhaven").is_empty());
        // Back again: it is built anew and comes in.
        let mut back = None;
        for _ in 0..1_000_000 {
            back = towns.update(&mut world, &[feet]).unwrap();
            if back.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(back.as_deref(), Some("oakhaven"));
        assert!(towns.door_sites().copied().eq(doors));
        assert!(world.entity_count() > entities + 100, "the town is back");
    }

    #[test]
    #[ignore = "slow"]
    fn oakhaven_paints_its_streets_and_fields_into_the_ground() {
        let land = Arc::new(Continent::new(map(), None, 16.0));
        let towns = MapTowns::new(land.clone());
        let oak = land.map.places.iter().find(|p| p.id == "oakhaven").unwrap();
        let (cx, cz) = (oak.at[0], oak.at[1]);
        let (mut street, mut grain, mut farmed) = (0, 0, 0);
        for i in -60..=60 {
            for j in -60..=60 {
                let (x, z) = (cx + i as f32 * 6.0, cz + j as f32 * 6.0);
                let p = towns.paint(x, z).expect("inside Oakhaven's reach");
                street += (p.paved + p.gravel + p.earth > 0.5) as u32;
                grain += (p.grain > 0.5) as u32;
                farmed += towns.farmed(x, z) as u32;
            }
        }
        assert!(street > 100, "only {street} street points");
        assert!(grain > 100, "only {grain} grain points");
        assert!(farmed > grain, "{farmed} farmed points");
        assert!(towns.paint(cx + 3000.0, cz + 3000.0).is_none());
    }

    #[test]
    #[ignore = "slow: builds Veridia with pockets and the walled town plans"]
    fn veridia_approaches_and_field_tracks_clear_the_actual_walls() {
        use engine::settlement::{town::StreetKind, town_wall::lane_clear};
        use solvane_areas::pockets::PocketPlan;
        let data = solvane_base::repo::data();
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let pockets = PocketPlan::load(&data, "veridia", &land).unwrap();
        let land = Arc::new(land.with_pockets(Arc::new(pockets)));
        let towns = MapTowns::new(land.clone());
        let mut approaches = 0;
        for place in &land.map.places {
            if place.wall.is_none() && place.size.as_deref() != Some("capital") {
                continue;
            }
            let town = towns.plan_of(&place.id).unwrap();
            let wall = town.plan.wall.as_ref().unwrap();
            let name = &place.id;
            let radius = place.footprint_m.unwrap_or(120.) as f64;
            // Map paint follows the country road. A gate on a different
            // generated street is no help to someone following those ruts.
            for dir in road_dirs(&land.map, place, radius * 1.15) {
                let (x, z) = (place.at[0] as f64, place.at[1] as f64);
                let end = [x + 2. * radius * dir.cos(), z + 2. * radius * dir.sin()];
                assert!(
                    lane_clear(wall, &[x, z, end[0], end[1]], 0.6),
                    "{name} at {dir}"
                );
                approaches += 1;
            }
            for g in &wall.gates {
                let street = &town.plan.streets[g.road];
                assert!(lane_clear(wall, &street.pts, 0.6), "{name} gate {}", g.road);
            }
            let mut tracks = 0;
            for street in &town.plan.streets {
                if street.kind == StreetKind::Path {
                    assert!(
                        lane_clear(wall, &street.pts, street.width / 2. + 0.6),
                        "{name} field track {:?}",
                        street.pts
                    );
                    tracks += 1;
                }
            }
            assert!(tracks > 0, "{name} lost all field paths");
        }
        assert!(approaches >= 6);
    }

    #[test]
    #[ignore = "slow: builds Solkara on the island terrain"]
    fn solkara_builds_both_kinds_of_crested_front() {
        use engine::settlement::town::Crest;
        let data = solvane_base::repo::data();
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let towns = MapTowns::new(Arc::new(land));
        let town = towns.plan_of("solkara").unwrap();
        let houses = &town.plan.buildings;
        let count = |kind| houses.iter().filter(|b| b.style.crest == Some(kind)).count();
        let basalt = count(Crest::Basalt);
        let sunstone = count(Crest::Sunstone);
        eprintln!(
            "Solkara has {basalt} basalt and {sunstone} sunstone fronts among {} buildings",
            houses.len()
        );
        assert!(basalt > 0 && sunstone > 0);
        assert!(basalt + sunstone > houses.len() / 2);
        check_ember_coil(&town.plan);
        check_thresholds(&town.plan);
    }

    fn check_thresholds(plan: &engine::settlement::town::TownPlan) {
        use engine::settlement::{interior::enterable, solids::town_solids};
        let solids = town_solids(plan, true);
        eprintln!(
            "{} solids {} fixtures {} open buildings",
            solids.len(),
            plan.fixtures.len(),
            plan.buildings.iter().filter(|b| enterable(b)).count()
        );
        // Walk a player-width corridor across each sill from the street.
        for b in plan.buildings.iter().filter(|b| enterable(b)) {
            for j in -5..=2 {
                let v = -b.hv + j as f64 * 0.2;
                let x = b.cx + v * b.vx;
                let z = b.cz + v * b.vz;
                for q in &solids {
                    let [cx, cy, cz] = q.center;
                    if (b.floor_y + 1. - cy).abs() >= q.half[1] {
                        continue;
                    }
                    let [a, d] = flat::Frame::new([cx, cz], q.yaw_deg)
                        .to_own([x, z])
                        .map(f64::abs);
                    assert!(
                        a > q.half[0] + 0.28 || d > q.half[2] + 0.28,
                        "door {} blocked at {j} by {q:?}",
                        b.id
                    );
                }
            }
        }
    }

    fn check_ember_coil(plan: &engine::settlement::town::TownPlan) {
        use engine::settlement::{
            geom2::point_in_poly,
            town::{dist_to_line, dist_to_poly, StreetKind},
        };
        let lanes: Vec<_> = plan
            .streets
            .iter()
            .filter(|s| s.kind == StreetKind::Lane)
            .collect();
        assert_eq!(lanes.len(), 1);
        assert_eq!(
            plan.streets
                .iter()
                .filter(|s| s.kind == StreetKind::Road)
                .count(),
            4
        );
        let lane = &lanes[0].pts;
        assert_eq!(lane[..2], plan.centre);
        let [x, z] = plan.centre;
        let mut last = 0.;
        let mut arc = 0.;
        for pair in lane[2..].windows(4).step_by(2) {
            let (a, b) = (pair[0] - x, pair[1] - z);
            let (c, d) = (pair[2] - x, pair[3] - z);
            assert!(a.hypot(b) > last);
            last = a.hypot(b);
            arc += (a * d - b * c).atan2(a * c + b * d);
        }
        assert!(arc > 3. * std::f64::consts::TAU);
        for b in &plan.buildings {
            let [dx, dz, _] = b.door;
            assert!(b.poly.len() > 8 && b.crescent().map(b.hu, -b.hv) < -b.hv - 0.9);
            assert_eq!(b.crescent().map(0., -b.hv), -b.hv);
            assert!(
                dist_to_line(lane, dx, dz) < 7.,
                "door {} off the spiral",
                b.id
            );
            assert!(b.floor_y - b.door_ground_y < 1., "high threshold {}", b.id);
            for s in &plan.streets {
                for p in b.poly.chunks_exact(2) {
                    assert!(
                        dist_to_line(&s.pts, p[0], p[1]) > s.width * 0.5,
                        "street intersects {}",
                        b.id
                    );
                }
            }
            for other in plan.buildings.iter().filter(|other| other.id != b.id) {
                for p in b.poly.chunks_exact(2) {
                    assert!(!point_in_poly(&other.poly, p[0], p[1]));
                    assert!(
                        dist_to_poly(&other.poly, p[0], p[1]) > 1.,
                        "tight gap {} / {}",
                        b.id,
                        other.id
                    );
                }
            }
            for f in &plan.fixtures {
                assert!((f.x - dx).hypot(f.z - dz) > 1.2, "blocked door {}", b.id);
            }
        }
    }

    #[test]
    #[ignore = "slow"]
    fn every_town_on_the_map_plans_with_its_gates_on_its_roads() {
        let map = map();
        let flat = |_: f64, _: f64| 0.0;
        for p in map.places.iter().filter(|p| p.kind == "settlement") {
            let Some(site) = town_site(&map, p, &flat) else {
                continue;
            };
            let plan = engine::settlement::town::plan_town(&site);
            assert!(plan.buildings.len() > 5, "{} is nearly empty", p.id);
            if let Some(w) = &plan.wall {
                assert!(!w.gates.is_empty(), "{}'s wall has no gate", p.id);
            }
            assert_eq!(
                plan.wall.is_some(),
                p.wall.is_some() || p.size.as_deref() == Some("capital"),
                "{}",
                p.id
            );
        }
    }
}
