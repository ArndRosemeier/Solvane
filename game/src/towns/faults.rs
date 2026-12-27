//! Every town as the game puts it up, with the bodies it gives its things:
//! nobody walks through what looks solid. `FLICKER_TOWN=<id>` checks one.
use super::*;
use engine::world::WorldScan;

/// Puts up every town the run wants, each in a world of its own, and shows it.
fn each_town(mut show: impl FnMut(&str, &mut World, &Arc<MapTowns>) -> EngineResult<()>) -> EngineResult<()> {
    let only = crate::faults::Only::whole("FLICKER_TOWN");
    let land = Arc::new(crate::land::game_continent(solvane_base::repo::data(), crate::land::game_area()?, 8.)?);
    let towns = Arc::new(MapTowns::new(land.clone()));
    for t in &towns.towns {
        let id = &land.map.places[t.place].id;
        if !only.wants(id) {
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
        show(id, &mut world, &towns)?;
    }
    Ok(())
}

#[test]
#[ignore = "slow: builds every town"]
fn nothing_solid_in_a_town_is_walked_through() -> EngineResult<()> {
    let area = crate::land::game_area()?;
    let mut faults = 0;
    each_town(|id, world, towns| {
        let earth = crate::land::columns::bare(towns.land.clone(), area.clone());
        let scan = WorldScan { max_triangles: 60_000_000, ..Default::default() };
        faults += crate::faults::walk_through(("town", id), world, &|p| earth.solid(p), scan);
        Ok(())
    })?;
    assert_eq!(faults, 0, "things one walks through, printed above");
    Ok(())
}

/// Arnd (2026-12-27): a harpy on the Concord Span was stuck. She stood in the
/// yard of the fallen foremast, which had become solid. Every creature that
/// lives at a town or on its landmarks stands clear and can walk away.
#[test]
#[ignore = "slow: builds every town"]
fn no_creature_stands_inside_a_towns_things() -> EngineResult<()> {
    use crate::land::BODY_RADIUS_M;
    let book = crate::encounters::EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
    let camps = book.sources(&crate::land::game_area()?.map.id);
    assert!(!camps.is_empty(), "the open land has camps of its own");
    let mut faults = vec![];
    each_town(|id, world, towns| {
        let mut near = 0;
        for camp in &camps {
            for i in 0..camp.mobs.len() {
                let ([x, z], y) = camp.home(i);
                let floor = towns.camp_floor(x, z, y).map_err(EngineError::InvalidValue)?;
                let feet = Vec3::new(x, floor, z);
                if world.solids_near(feet, 6.).is_empty() {
                    continue;
                }
                near += 1;
                let far = (0..16).map(|k| {
                    let way = Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 16.) * Vec3::Z;
                    world.slide(feet, feet + way * 4., BODY_RADIUS_M).distance(feet)
                });
                let far = far.fold(0., f32::max);
                let inside = world.solid_blocks(feet, BODY_RADIUS_M);
                if inside || far < 3. {
                    let free = world.free_place(feet, BODY_RADIUS_M) - feet;
                    let who = &camp.mobs[i].creature;
                    faults.push(format!("{id}: {} mob {i} ({who}) at {feet:.1}: inside {inside}, gets {far:.1} m away, free at {free:.2} from there", camp.id));
                }
            }
        }
        println!("{id}: {near} creatures beside its things");
        Ok(())
    })?;
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}
