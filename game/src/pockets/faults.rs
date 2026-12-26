//! Every hand-placed small place of Veridia, with the signposts and the
//! milestones, as it stands on its own ground.
use super::*;
use engine::world::WorldScan;
use solvane_areas::{dungeon::Warren, world::WorldMap, Area};

#[test]
#[ignore = "slow: builds every small place of the continent"]
fn no_small_place_hangs_in_the_air_flickers_or_is_walked_through() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").unwrap();
    let area = Arc::new(Area::load(&data.join("areas"), &map.maps[0].id).unwrap());
    let warrens = Warren::load_all(&data.join("dungeons")).unwrap();
    let base = crate::land::continent(&data, "veridia", Some(area), 8.0)?
        .with_dungeons(warrens.into_iter().map(Arc::new).collect());
    let plan = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());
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
    for (name, at, reach) in small.chain(signs).chain(stones) {
        let scan = WorldScan {
            centre: Some(Vec3::new(at[0], land.height(at[0], at[1]), at[1])),
            radius: Some(reach),
            ..Default::default()
        };
        faults += crate::faults::count_round(name, &world, &ground, scan);
        through += crate::faults::walk_through(("small place", name), &mut world, &ground, scan);
    }
    assert_eq!((faults, through), (0, 0), "faults and things one walks through, printed above");
    Ok(())
}
