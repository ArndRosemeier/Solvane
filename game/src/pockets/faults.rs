//! Every hand-placed small place of Veridia, with the signposts and the
//! milestones, as it stands on its own ground.
use super::*;
use engine::world::WorldScan;
use solvane_areas::{continent::Continent, dungeon::Warren, world::WorldMap, Area};

/// The continent without its small places, and their plan on it.
fn bare_land() -> EngineResult<(Continent, Arc<PocketPlan>)> {
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").unwrap();
    let area = Arc::new(Area::load(&data.join("areas"), &map.maps[0].id).unwrap());
    let warrens = Warren::load_all(&data.join("dungeons")).unwrap();
    let base = crate::land::continent(&data, "veridia", Some(area), 8.0)?
        .with_dungeons(warrens.into_iter().map(Arc::new).collect());
    let plan = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());
    Ok((base, plan))
}

/// What a place does to the land fades toward its rim, a road and a river: it
/// is never cut off.
#[test]
#[ignore = "slow: plans the whole continent"]
fn no_small_place_cuts_a_step_into_the_land() -> EngineResult<()> {
    const STEP_M: f32 = 0.25;
    let (bare, _) = bare_land()?;
    let (base, plan) = bare_land()?;
    let land = base.with_pockets(plan.clone());
    let mut steep = vec![];
    for p in &plan.pockets {
        let [x0, z0, x1, z1] = p.bbox;
        // How much steeper the land got: a cliff that stood there before is
        // no fault of the place, nor is one that it lowers.
        let steeper = |x: f32, z: f32, to: [f32; 2]| {
            let rise = |land: &Continent| (land.height(to[0], to[1]) - land.height(x, z)).abs();
            rise(&land) - rise(&bare)
        };
        let (mut worst, mut at) = (0f32, [0.0; 2]);
        for i in 0..((x1 - x0) / 1.5) as i32 {
            for j in 0..((z1 - z0) / 1.5) as i32 {
                let (x, z) = (x0 + i as f32 * 1.5, z0 + j as f32 * 1.5);
                let rise = steeper(x, z, [x + STEP_M, z]).max(steeper(x, z, [x, z + STEP_M]));
                if rise > worst {
                    (worst, at) = (rise, [x, z]);
                }
            }
        }
        println!(
            "{}: at most {worst:.2} m in {STEP_M} m, at {at:?}",
            p.spec.id
        );
        // The rims of the spring's basins are steep on purpose.
        if worst > 0.4 && !matches!(p.spec.kind, PocketKind::SteamingTerraces) {
            steep.push(p.spec.id.clone());
        }
    }
    assert!(
        steep.is_empty(),
        "these cut a step into the land: {steep:?}"
    );
    Ok(())
}

#[test]
#[ignore = "slow: builds every small place of the continent"] // SMALL_PLACE=harts_shed for one
fn no_small_place_hangs_in_the_air_flickers_or_is_walked_through() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let (base, plan) = bare_land()?;
    let land = base.with_pockets(plan.clone());

    let mut assets = PocketAssets::prepare(&crate::land::textures_dir(), &props_dir())?;
    assets.signposts = crate::signs::prepare(&plan.wayfinding.signposts, &data)?;
    let mut world = World::new();
    PocketWorld::spawn(&mut world, plan.clone(), Some(&assets), &|x, z| {
        land.drawn_height(x, z)
    })?;
    // Reeds and wreckage stand in the water.
    let ground = |p: Vec3| {
        let water = land.water_level(p.x, p.z).or(plan.water_level(p.x, p.z));
        let water = water.unwrap_or(f32::MIN);
        p.y <= land.drawn_height(p.x, p.z).max(water)
    };
    let small = plan.pockets.iter().map(|p| {
        let reach = p.spec.radius_m * p.spec.aspect.max(1.) + 15.;
        (p.spec.id.as_str(), p.spec.at, reach)
    });
    let way = &plan.wayfinding;
    let signs = way.signposts.iter().map(|s| (s.id.as_str(), s.at, 6.));
    let stones = way.milestones.iter().map(|m| (m.id.as_str(), m.at, 4.));
    let (mut faults, mut through) = (0, 0);
    // SMALL_PLACE=<part of a name> looks at those alone, in seconds.
    let only = engine::env::text("SMALL_PLACE").unwrap_or_default();
    let all = small.chain(signs).chain(stones);
    for (name, at, reach) in all.filter(|(name, ..)| name.contains(&only)) {
        let scan = WorldScan {
            centre: Some(Vec3::new(at[0], land.height(at[0], at[1]), at[1])),
            radius: Some(reach),
            ..Default::default()
        };
        faults += crate::faults::count_round(name, &world, &ground, scan);
        through += crate::faults::walk_through(("small place", name), &mut world, &ground, scan);
    }
    assert_eq!(
        (faults, through),
        (0, 0),
        "faults and things one walks through, printed above"
    );
    Ok(())
}
