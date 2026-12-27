//! Every built landmark of Veridia as it stands on its own ground.
use super::*;
use engine::world::{World, WorldScan};
use solvane_areas::{continent::Continent, dungeon::Warren, world::WorldMap, Area};
use std::sync::Arc;

fn land() -> EngineResult<Continent> {
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").unwrap();
    let area = Arc::new(Area::load(&data.join("areas"), &map.maps[0].id).unwrap());
    let warrens = Warren::load_all(&data.join("dungeons")).unwrap();
    let base = crate::land::continent(&data, "veridia", Some(area), 8.0)?
        .with_dungeons(warrens.into_iter().map(Arc::new).collect());
    let plan = Arc::new(solvane_areas::pockets::PocketPlan::load(&data, "veridia", &base).unwrap());
    Ok(base.with_pockets(plan))
}

/// A pillar on a slope hovered a metre over its own base: the base stood on
/// the lowest ground under it, the pillar on the ground in the middle.
#[test]
#[ignore = "slow: plans the whole continent and lays every landmark"]
fn no_monument_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    let land = land()?;
    let plan = MonumentPlan::load(&solvane_base::repo::data(), "veridia", &land).unwrap();
    let looks = Looks::load(&crate::land::textures_dir())?;
    let carved = |p: Vec3| {
        let open = land.dungeons.iter().map(|w| w.open(p.to_array()));
        open.fold(f32::NEG_INFINITY, f32::max)
    };
    let ground = |p: Vec3| {
        let water = land.water_level(p.x, p.z).unwrap_or(f32::MIN);
        p.y <= land.drawn_height(p.x, p.z).max(water)
    };
    let mut faults = 0;
    for m in build(&plan, &looks, &carved)? {
        let mut world = World::new();
        for (mesh, place) in m.meshes {
            let id = world.spawn(mesh);
            world.set_place(id, place)?;
        }
        faults += crate::faults::count_round(&m.place, &world, &ground, WorldScan::default());
    }
    assert_eq!(faults, 0, "faults, printed above");
    Ok(())
}
