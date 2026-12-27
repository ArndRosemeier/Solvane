//! Every town as the game puts it up, with the bodies it gives its things:
//! nobody walks through what looks solid. `FLICKER_TOWN=<id>` checks one.
use super::*;
use engine::world::WorldScan;

#[test]
#[ignore = "slow: builds every town"]
fn nothing_solid_in_a_town_is_walked_through() -> EngineResult<()> {
    let only = engine::env::text("FLICKER_TOWN");
    let data = solvane_base::repo::data();
    let area = crate::land::game_area()?;
    let land = Arc::new(crate::land::game_continent(data, area.clone(), 8.)?);
    let towns = Arc::new(MapTowns::new(land.clone()));
    let earth = crate::land::columns::bare(land.clone(), area);
    let mut faults = 0;
    for t in &towns.towns {
        let id = &land.map.places[t.place].id;
        if only.as_ref().is_some_and(|o| o != id) {
            continue;
        }
        let plan = &towns.plan_of(id).expect("a plan for every town").plan;
        let [x, z] = plan.centre.map(|v| v as f32);
        let feet = Vec3::new(x, land.height(x, z), z);
        let mut world = World::new();
        let sea = land.clone();
        world.set_water_level(Some(WaterLevel::new(move |x, z| sea.water_level(x, z))));
        let began = std::time::Instant::now();
        assert_eq!(NearTowns::new(towns.clone()).draw_now(&mut world, feet)?.as_ref(), Some(id));
        println!("{id}: put up in {:.1} s", began.elapsed().as_secs_f32());
        let scan = WorldScan { max_triangles: 60_000_000, ..Default::default() };
        faults += crate::faults::walk_through(("town", id), &mut world, &|p| earth.solid(p), scan);
    }
    assert_eq!(faults, 0, "things one walks through, printed above");
    Ok(())
}
