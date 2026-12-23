//! Every camp and station of Veridia as it stands on its own ground: nothing
//! hangs in the air, no two faces share a plane. `CAMP=<part of an id>`
//! checks those alone.
use super::*;
use engine::world::{FloatScan, WorldScan};
use solvane_areas::{dungeon::Warren, pockets::PocketPlan, world::WorldMap, Area};

#[test]
#[ignore = "slow: plans the world's camps and dresses each of them"]
fn no_camp_hangs_in_the_air_or_flickers() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let rules = Box::leak(Box::new(solvane_rules::test_rules().clone()));
    let mut looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
    crate::humanoids::HumanoidSpec::load(&data)
        .unwrap()
        .register(&mut looks);
    let map = WorldMap::load(&data, "veridia").unwrap();
    let area = Arc::new(Area::load(&data.join("areas"), &map.maps[0].id).unwrap());
    let warrens = Warren::load_all(&data.join("dungeons")).unwrap();
    let base = crate::land::continent(&data, "veridia", Some(area.clone()), 8.0)?
        .with_dungeons(warrens.into_iter().map(Arc::new).collect());
    let pockets = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());
    let continent = Arc::new(base.with_pockets(pockets));
    let land = crate::ambient::CritterLand {
        area: area.clone(),
        continent: continent.clone(),
    };
    let (life, _) = crate::life_camps::fixed_camps(&data, &land, rules, &looks).unwrap();
    let authored = crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let mut camps = authored.sources(&area.map.id);
    camps.extend(life.camps);
    let only = engine::env::text("CAMP").unwrap_or_default();
    camps.retain(|c| c.site.is_some() && c.id.contains(&only));

    let height = |x: f64, z: f64| continent.height(x as f32, z as f32) as f64;
    // Lily pads and wreckage lie on the water.
    let ground = |p: Vec3| {
        let water = continent.water_level(p.x, p.z).unwrap_or(f32::MIN);
        p.y <= continent.height(p.x, p.z).max(water)
    };
    let mut props = BTreeMap::new();
    let mut faults = 0;
    // The stations come after the camps and have no id of their own.
    let names = camps.iter().map(|c| c.id.as_str());
    let plans = world_plans(&camps, &continent);
    println!("{} camps and stations", plans.len());
    for (plan, name) in plans.iter().zip(names.chain(std::iter::repeat("station"))) {
        let one = std::slice::from_ref(plan);
        let prepared = prepare(one, &height, &continent)?;
        for batch in &prepared.batches {
            let Batch::Prop(key, _) = batch else { continue };
            if let (false, Some(rel)) = (props.contains_key(key), prop_rel_path(key)) {
                let root = crate::pockets::props_dir();
                let parts = crate::pockets::load_scene_prop(&root.join(rel), &root, key)?;
                props.insert(*key, parts);
            }
        }
        let mut world = World::new();
        prepared.spawn(&mut world, Some(props.clone()))?;
        let hanging = world.find_floating_with(&FloatScan {
            ground: Some(&ground),
            ..Default::default()
        });
        for i in hanging.hanging().filter(|i| i.size() > 0.1) {
            faults += usize::from(i.nearest.is_none_or(|n| n > 0.05));
            println!(
                "{name}: {:.2} hangs at {:.1}, {} triangles, next {:?}, ground {:?} below",
                i.hi - i.lo,
                i.centre(),
                i.triangles,
                i.nearest,
                i.drop
            );
        }
        let flicker = world.find_z_fighting_with(&WorldScan::default());
        for s in flicker.spots(2.).iter().filter(|s| s.area > 0.02) {
            faults += 1;
            println!("{name}: {:.2} m² flickers at {:.2}", s.area, s.at);
        }
    }
    assert_eq!(faults, 0, "faults printed above");
    Ok(())
}
