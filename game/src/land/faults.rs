//! What the land lays on its tiles (trees, rocks, logs, walls, bridges) at
//! every natural place of Veridia and along its brooks, held against the ground
//! there. `LAND=tor` checks one kind or place (`LAND=brook_7` a brook),
//! `LAND_EVERY=8` each eighth place, from the `LAND_FROM`th on: four runs with
//! `LAND_EVERY=4` and `LAND_FROM=0` to `3` share the places between four cores.
use super::*;
use crate::faults::Only;
use engine::world::WorldScan;
use solvane_areas::places::HabitatPocketPlan;

/// The game's land with its natural places, ready to lay a spot of it.
struct Laid {
    world: World,
    continent: Arc<Continent>,
    heights: Remembered,
    plan: Arc<HabitatPocketPlan>,
}

impl Laid {
    fn new() -> EngineResult<Self> {
        let (area, unshaped, life) = crate::faults::living_land()?;
        let pads = crate::life_camps::camp_pads(&life.camps);
        let plan = HabitatPocketPlan::compile(&unshaped, &life.pockets, &life.kinds, &pads);
        let plan = Arc::new(plan);
        let unshaped = Arc::into_inner(unshaped).expect("nobody else holds the continent");
        let continent = Arc::new(unshaped.with_habitat_pockets(plan.clone()));
        let mut world = World::new();
        spawn_land(&mut world, &area, Some(&continent), None, true)?;
        let heights = Remembered::new(continent.clone());
        Ok(Self {
            world,
            continent,
            heights,
            plan,
        })
    }

    /// The faults of what the land lays within `reach` metres of a spot.
    fn faults(&mut self, name: &str, at: Vec3, reach: f32) -> EngineResult<usize> {
        self.world.lay_stream_tiles(Vec2::new(at.x, at.z), reach + 12.)?;
        let (c, heights) = (&self.continent, &self.heights);
        let ground = |p: Vec3| {
            p.y <= heights.drawn_height(p.x, p.z)
                || c.water_level(p.x, p.z).is_some_and(|w| p.y <= w)
        };
        let scan = WorldScan {
            centre: Some(at),
            radius: Some(reach),
            max_triangles: 16_000_000,
            ..Default::default()
        };
        Ok(crate::faults::count_round(name, &self.world, &ground, scan))
    }
}

impl Laid {
    /// What one can walk or swim through of what the land lays within `reach`
    /// metres of a spot.
    fn walked_through(&mut self, name: &str, at: Vec3, reach: f32) -> EngineResult<usize> {
        self.world.lay_stream_tiles(Vec2::new(at.x, at.z), reach + 12.)?;
        let sea = self.continent.clone();
        self.world.set_water_level(Some(WaterLevel::new(move |x, z| sea.water_level(x, z))));
        let heights = &self.heights;
        let ground = |p: Vec3| p.y <= heights.drawn_height(p.x, p.z);
        let scan = WorldScan {
            centre: Some(at),
            radius: Some(reach),
            max_triangles: 40_000_000,
            ..Default::default()
        };
        Ok(crate::faults::walk_through(("land", name), &mut self.world, &ground, scan))
    }
}

/// `LAND`: only the places with this in their name. `LAND_EVERY=5`: every fifth,
/// from the `LAND_FROM`th on.
fn chosen() -> (Only, usize, usize) {
    let only = Only::part("LAND");
    let number = |name| engine::env::number::<usize>(name);
    let (from, every) = (number("LAND_FROM"), number("LAND_EVERY"));
    (only, from.unwrap_or(0), every.unwrap_or(1))
}

#[test]
#[ignore = "slow: loads the land's models and lays hundreds of places"]
fn nothing_the_land_lays_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    let mut laid = Laid::new()?;
    let (only, from, every) = chosen();
    let plan = laid.plan.clone();
    let places = plan.pockets.iter().filter(|p| only.wants(&format!("{} {}", p.kind, p.id)));
    let mut faults = 0;
    for p in places.skip(from).step_by(every) {
        let at = Vec3::new(p.at[0], p.center_y, p.at[1]);
        faults += laid.faults(&format!("{} {}", p.kind, p.id), at, p.radius_m + 8.)?;
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}

/// A shaft near the shore goes down past the level of the sea. The water of
/// the land goes by levels, so it once stood in the sea cave's ladder shaft.
#[test]
#[ignore = "slow: loads the land's models and lays the water at every shaft"]
fn no_sea_stands_in_a_shaft_from_the_land_to_a_dungeon() -> EngineResult<()> {
    let laid = Laid::new()?;
    let stream = laid.world.stream().expect("the land streams");
    let mut wet = Vec::new();
    for e in laid.continent.dungeons.iter().flat_map(|w| w.town_entries()) {
        let [x, top, z] = e.at;
        let water = stream.lay_water(Vec2::new(x, z));
        let sea = laid.continent.map.frame.sea_level_m;
        for y in [top - 1., sea - 0.5, sea - 3.] {
            if y > e.landing()[1] && water.surface_at(Vec3::new(x, y, z)).is_some() {
                wet.push(format!("{} at {y}", e.pin));
            }
        }
        // The sea itself is still there.
        if e.pin == "underways_sea_cave" {
            assert!(water.total_volume() > 1.0e4, "the sea is gone: {}", water.total_volume());
        }
    }
    assert!(wet.is_empty(), "{wet:?}");
    Ok(())
}

/// Stones, driftwood, rushes and ferns along running water: every river and
/// every brook at three points of its course.
#[test]
#[ignore = "slow: loads the land's models and lays the banks of every brook"]
fn nothing_along_running_water_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    let mut laid = Laid::new()?;
    let (only, from, every) = chosen();
    let continent = laid.continent.clone();
    let rivers = continent.map.rivers.iter().map(|r| (&r.id, &r.line));
    let brooks = continent.map.brooks.iter().map(|b| (&b.id, &b.line));
    let courses = rivers.chain(brooks).filter(|(id, _)| only.wants(id));
    let mut faults = 0;
    for (id, line) in courses.skip(from).step_by(every) {
        for k in 1..4 {
            let [x, z] = line[line.len() * k / 4];
            let at = Vec3::new(x, continent.drawn_height(x, z), z);
            faults += laid.faults(&format!("{id} {k}/4"), at, 40.)?;
        }
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}

/// One spot in each of the great places under the sea, where most grows, and
/// on the ordinary floor between them.
const SEA: [(&str, [f32; 2]); 12] = [
    ("sea reef", [-2412., 3640.]),
    ("sea drop-off", [-2473., 3660.]),
    ("sea kelp", [-2722., 60.]),
    ("sea lagoon", [2314., 6320.]),
    ("sea arch", [-1622., 2172.]),
    ("sea night reef", [-2130., 4507.]),
    ("sea whale valley", [6196., 950.]),
    ("sea wreck", [-2400., 3290.]),
    ("sea floor", [-1650., 3900.]),
    ("sea street", [-1750., 3890.]),
    ("sea shore", [-1800., 3850.]),
    ("beach", [-1850., 3790.]),
];

/// Every stone and every coral lies in the sand, whatever the floor does
/// under it: in the great places, and all along the coasts.
#[test]
#[ignore = "slow: loads the land's models and lays the floor of the sea at dozens of places"]
fn nothing_on_the_floor_of_the_sea_hangs_in_the_water() -> EngineResult<()> {
    let mut laid = Laid::new()?;
    let (only, from, every) = chosen();
    let c = laid.continent.clone();
    // (The drowned street's houses aren't in this world, only what grows on them.)
    let places = SEA.iter().filter(|(id, _)| *id != "sea street");
    let mut spots: Vec<_> = places.map(|(id, at)| (id.to_string(), *at)).collect();
    // The coasts all round, where one dives.
    let [x0, z0, x1, z1] = c.map.bounds;
    let mut along = solvane_base::rng::Rng::new(0x5EA);
    while spots.len() < 60 {
        let at = [along.range([x0, x1]), along.range([z0, z1])];
        let deep = c.water_level(at[0], at[1]).map_or(0., |w| w - c.height(at[0], at[1]));
        if (2.0..16.).contains(&deep) {
            spots.push((format!("coast {}", spots.len()), at));
        }
    }
    spots.retain(|(name, _)| only.wants(name));
    let mut faults = 0;
    for (name, [x, z]) in spots.into_iter().skip(from).step_by(every) {
        let at = Vec3::new(x, c.drawn_height(x, z), z);
        laid.world.lay_stream_tiles(Vec2::new(x, z), 40.)?;
        let heights = &laid.heights;
        let ground = |p: Vec3| p.y <= heights.drawn_height(p.x, p.z);
        let scan = WorldScan {
            centre: Some(at),
            radius: Some(28.),
            max_triangles: 40_000_000,
            ..Default::default()
        };
        faults += crate::faults::hanging(&name, &laid.world, &ground, scan);
    }
    assert_eq!(faults, 0, "things that hang in the water, printed above");
    Ok(())
}

/// Whatever looks solid stops who comes: trees, rocks and logs on the land,
/// rock and coral on the bed of the sea.
#[test]
#[ignore = "slow: loads the land's models and lays hundreds of places"]
fn nothing_solid_the_land_lays_is_walked_through() -> EngineResult<()> {
    let mut laid = Laid::new()?;
    let (only, from, every) = chosen();
    let (plan, c) = (laid.plan.clone(), laid.continent.clone());
    let mut spots: Vec<(String, Vec3, f32)> = (plan.pockets.iter())
        .map(|p| (format!("{} {}", p.kind, p.id), Vec3::new(p.at[0], p.center_y, p.at[1]), p.radius_m + 8.))
        .collect();
    for (id, [x, z]) in SEA {
        spots.push((id.into(), Vec3::new(x, c.drawn_height(x, z), z), 28.));
    }
    spots.retain(|(name, ..)| only.wants(name));
    let mut faults = 0;
    for (name, at, reach) in spots.into_iter().skip(from).step_by(every) {
        faults += laid.walked_through(&name, at, reach)?;
    }
    assert_eq!(faults, 0, "things one walks through, printed above");
    Ok(())
}

/// The beds of monstera, heliconias and bananas in the Verdant Rim: rooted on
/// level ground and on the slope, and only the banana's stalk stops a walker.
#[test]
#[ignore = "slow: loads the land's models and lays the jungle"]
fn the_jungles_plants_stand_in_the_ground() -> EngineResult<()> {
    let mut laid = Laid::new()?;
    let mut faults = 0;
    for [x, z] in [[1066., 6510.], [1294., 6514.], [652., 6569.], [1512., 6312.]] {
        let at = Vec3::new(x, laid.continent.drawn_height(x, z), z);
        let name = format!("jungle {x:.0} {z:.0}");
        faults += laid.faults(&name, at, 24.)?;
        faults += laid.walked_through(&name, at, 24.)?;
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}

/// The wood of giants round Vael-Root: they stand in the ground however it
/// falls, and one walks round their feet and not into them.
#[test]
#[ignore = "slow: loads the land's models and lays the wood of giants"]
fn the_giants_stand_in_the_ground_and_stop_a_walker() -> EngineResult<()> {
    let mut laid = Laid::new()?;
    let bare = columns::bare(laid.continent.clone(), crate::land::game_area()?);
    // The wood between the city and the crags to the west.
    let (min, max) = ([7000., -1160.], [7700., -900.]);
    let giants = bare.giants_in(&laid.continent, min, max);
    let spots = laid.continent.giant_spots(min, max);
    println!("{} giants on {} spots", giants.len(), spots.len());
    assert!(giants.len() * 2 > spots.len(), "too many spots are bare");
    let mut faults = 0;
    // The steepest ground, and some of the rest.
    let fall = |g: &giants::Giant| laid.continent.drawn_height(g.place.position.x, g.place.position.z) - g.place.position.y;
    let mut chosen = giants.clone();
    chosen.sort_by(|a, b| fall(b).total_cmp(&fall(a)));
    for g in chosen[..3].iter().chain(chosen.iter().skip(3).step_by(16)) {
        let p = g.place.position;
        let name = format!("giant {:.0} {:.0}", p.x, p.z);
        faults += laid.faults(&name, p, 16.)?;
        faults += laid.walked_through(&name, p, 16.)?;
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}

/// The wood round Vael-Root is full of ferns, sprigs and brush one walks
/// through. Feet were set down on their leaves, so the body rose and fell as
/// over steps on ground that looks level.
#[test]
#[ignore = "slow: builds the land's models and the ground of a wood"]
fn undergrowth_holds_no_foot() -> EngineResult<()> {
    let mut laid = Laid::new()?;
    let (mut asked, mut held) = (0, 0);
    for [x, z] in [[7526.7f32, -1156.2f32], [7640., -1060.]] {
        let eye = Vec3::new(x, laid.heights.drawn_height(x, z) + 1.7, z);
        laid.world.look_first_person(eye, 0., 0.);
        laid.world.prepare_stream(120.);
        for k in 0..900 {
            let p = Vec3::new(x + (k % 30) as f32 - 15., 0., z + (k / 30) as f32 - 15.);
            let ground = laid.heights.drawn_height(p.x, p.z);
            // (Beside a rock or a trunk a foot may stand on it.)
            if !laid.world.solids_near(p.with_y(ground), 1.5).is_empty() {
                continue;
            }
            asked += 1;
            let under = laid.world.ground_below(p.with_y(ground + 0.5), 1.);
            held += usize::from(under.is_some_and(|y| y > ground + 0.05));
        }
    }
    assert!(asked > 600, "too little open ground to tell: {asked} points");
    assert!(held * 20 < asked, "a foot is held off the ground at {held} of {asked} points");
    Ok(())
}

/// Where a region's wild plants stand thickest among a few hundred seeded
/// points: one under its trees, one in the open, one with a small tree.
fn planted(laid: &Laid, region: usize) -> Vec<(String, Vec3)> {
    let c = &laid.continent;
    let r = &c.map.regions[region];
    let Some(under) = c.recipes.recipes[region]
        .as_ref()
        .and_then(|rc| rc.scatter.as_ref())
        .and_then(|s| s.understory.as_ref())
    else {
        return vec![];
    };
    let mut rng = solvane_base::rng::Rng::new(region as u64 + 0x9147);
    let mut points: Vec<[f32; 2]> = vec![];
    for _ in 0..40_000 {
        let [x0, z0, x1, z1] = c.map.bounds;
        let at = [rng.range([x0, x1]), rng.range([z0, z1])];
        if c.map.region_at(at).id == r.id
            && c.map.on_land(at)
            && c.water_level(at[0], at[1]).is_none()
            && c.map.places.iter().all(|p| {
                solvane_base::flat::dist(p.at, at) > p.footprint_m.unwrap_or(0.) + 40.
            })
            && c.slope(at[0], at[1]) < 0.4
        {
            points.push(at);
        }
        if points.len() == 60 {
            break;
        }
    }
    let seed = c.map.seed;
    let shade = |[x, z]: [f32; 2]| foliage::forest(seed, x, z, c.wooded_look(region).trees);
    let most = |of: &dyn Fn([f32; 2]) -> f32| {
        points.iter().copied().max_by(|a, b| of(*a).total_cmp(&of(*b)))
    };
    let bed = |at: [f32; 2]| foliage::clump(seed, &understory::UNDERSTORY, at[0], at[1], 15., 0.45);
    let group = |at: [f32; 2]| foliage::clump(seed, &understory::SMALL_TREES, at[0], at[1], 70., 0.45);
    let mut out = vec![];
    let mut spot = |what: &str, wanted: bool, at: Option<[f32; 2]>| {
        if let Some([x, z]) = at.filter(|_| wanted) {
            out.push((format!("{} {what}", r.id), Vec3::new(x, c.drawn_height(x, z), z)));
        }
    };
    spot("shade", !under.kinds.is_empty(), most(&|at| shade(at) + bed(at)));
    spot("open", !under.open.is_empty(), most(&|at| bed(at) - shade(at)));
    spot("trees", !under.trees.is_empty(), most(&|at| group(at) - 0.3 * shade(at)));
    out
}

impl Laid {
    /// How many wild plants within `reach` metres of a spot look solid and
    /// stop nobody.
    fn plants_walked_through(&mut self, name: &str, at: Vec3, reach: f32) -> EngineResult<usize> {
        self.world.lay_stream_tiles(Vec2::new(at.x, at.z), reach + 12.)?;
        let heights = &self.heights;
        let ground = |p: Vec3| p.y <= heights.drawn_height(p.x, p.z);
        let found = self.world.find_walk_through_with(&engine::walk_through::WalkThroughScan {
            world: WorldScan {
                centre: Some(at),
                radius: Some(reach),
                max_triangles: 40_000_000,
                ..Default::default()
            },
            ground: Some(&ground),
            ..Default::default()
        });
        let plant = |s: &engine::walk_through::Spot| {
            let of = found.source_name(s.source);
            understory::range(of.rsplit_once(' ').map_or(of, |(kind, _)| kind)).is_some()
        };
        let mut faults = 0;
        for s in found.spots.iter().filter(|s| plant(s)) {
            faults += 1;
            println!("{name}: one walks through {} at {:.1}", found.source_name(s.source), s.centre());
        }
        Ok(faults)
    }
}

/// The wild plants of every region: none hangs, flickers or lets one through
/// that looks solid. `LAND=fen` for one region.
#[test]
#[ignore = "slow: loads the land's models and lays three places in every region"]
fn no_wild_plant_hangs_flickers_or_is_walked_through() -> EngineResult<()> {
    let mut laid = Laid::new()?;
    let (only, from, every) = chosen();
    let mut spots: Vec<_> = (0..laid.continent.map.regions.len()).flat_map(|r| planted(&laid, r)).collect();
    spots.retain(|(name, _)| only.wants(name));
    let mut faults = 0;
    for (name, at) in spots.into_iter().skip(from).step_by(every) {
        println!("spot {name}: {:.0},{:.0}", at.x, at.z);
        faults += laid.faults(&name, at, 20.)? + laid.plants_walked_through(&name, at, 20.)?;
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}
