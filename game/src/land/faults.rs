//! What the land lays on its tiles (trees, rocks, logs, walls, bridges) at
//! every natural place of Veridia and along its brooks, held against the ground
//! there. `LAND=tor` checks one kind or place (`LAND=brook_7` a brook),
//! `LAND_EVERY=8` each eighth place, from the `LAND_FROM`th on: four runs with
//! `LAND_EVERY=4` and `LAND_FROM=0` to `3` share the places between four cores.
use super::*;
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
        spawn_land(&mut world, &area, Some(&continent), None, false)?;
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

/// `LAND`: only the places with this in their name. `LAND_EVERY=5`: every fifth,
/// from the `LAND_FROM`th on.
fn chosen() -> (String, usize, usize) {
    let only = engine::env::text("LAND").unwrap_or_default();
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
    let places = plan.pockets.iter().filter(|p| p.kind.contains(&only) || p.id.contains(&only));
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
    let courses = rivers.chain(brooks).filter(|(id, _)| id.contains(&only));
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
