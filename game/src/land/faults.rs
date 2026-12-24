//! What the land lays on its tiles (trees, rocks, logs, walls, bridges) at
//! every natural place of Veridia, held against the ground there. `LAND=tor`
//! checks one kind or place, `LAND_EVERY=8` each eighth place.
use super::*;
use engine::world::WorldScan;
use solvane_areas::places::HabitatPocketPlan;

#[test]
#[ignore = "slow: loads the land's models and lays hundreds of places"]
fn nothing_the_land_lays_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    let (area, unshaped, life) = crate::faults::living_land()?;
    let pads = crate::life_camps::camp_pads(&life.camps);
    let plan = HabitatPocketPlan::compile(&unshaped, &life.pockets, &life.kinds, &pads);
    let plan = Arc::new(plan);
    let unshaped = Arc::into_inner(unshaped).expect("nobody else holds the continent");
    let continent = Arc::new(unshaped.with_habitat_pockets(plan.clone()));
    let mut world = World::new();
    spawn_land(&mut world, &area, Some(&continent), None, false)?;

    let only = engine::env::text("LAND").unwrap_or_default();
    let every = engine::env::number::<usize>("LAND_EVERY").unwrap_or(1);
    let ground = |p: Vec3| {
        let water = continent.water_level(p.x, p.z).unwrap_or(f32::MIN);
        p.y <= continent.drawn_height(p.x, p.z).max(water)
    };
    let mut faults = 0;
    let places = plan.pockets.iter().filter(|p| p.kind.contains(&only) || p.id.contains(&only));
    for p in places.step_by(every) {
        let reach = p.radius_m + 8.;
        world.lay_stream_tiles(Vec2::from(p.at), reach + 12.)?;
        let scan = WorldScan {
            centre: Some(Vec3::new(p.at[0], p.center_y, p.at[1])),
            radius: Some(reach),
            max_triangles: 16_000_000,
            ..Default::default()
        };
        let name = format!("{} {}", p.kind, p.id);
        faults += crate::faults::count_round(&name, &world, &ground, scan);
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}
