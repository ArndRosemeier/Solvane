//! Every camp and station of Veridia as it stands on its own ground: nothing
//! hangs in the air, no two faces share a plane, nobody walks through it. `CAMP=<part of an id>`
//! checks those alone.
use super::*;

#[test]
#[ignore = "slow: plans the world's camps and dresses each of them"]
fn no_camp_hangs_in_the_air_flickers_or_is_walked_through() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let (area, continent, life) = crate::faults::living_land()?;
    let authored = crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let mut camps = authored.sources(&area.map.id);
    camps.extend(life.camps);
    let only = engine::env::text("CAMP").unwrap_or_default();
    camps.retain(|c| c.site.is_some() && c.id.contains(&only));

    let height = |x: f64, z: f64| continent.drawn_height(x as f32, z as f32) as f64;
    // Lily pads and wreckage lie on the water.
    let ground = |p: Vec3| {
        let water = continent.water_level(p.x, p.z).unwrap_or(f32::MIN);
        p.y <= continent.drawn_height(p.x, p.z).max(water)
    };
    let mut props = CampProps::default();
    let (mut faults, mut through, mut files) = (0, 0, vec![]);
    // The stations come after the camps and have no id of their own.
    let names = camps.iter().map(|c| c.id.as_str());
    let fronts = solvane_areas::fronts::Front::load_all(&data.join("world/veridia"), &continent.map).unwrap();
    let plans = world_plans(&camps, &fronts, &continent);
    println!("{} camps and stations", plans.len());
    for (plan, name) in plans.iter().zip(names.chain(std::iter::repeat("station"))) {
        let one = std::slice::from_ref(plan);
        let prepared = prepare(one, &height, &continent)?;
        for batch in &prepared.batches {
            let Batch::Prop(key, _) = batch else { continue };
            if let (false, Some(rel)) = (props.meshes.contains_key(key), prop_rel_path(key)) {
                let root = crate::pockets::props_dir();
                let parts = crate::pockets::load_scene_prop(&root.join(rel), &root, key)?;
                props.meshes.insert(*key, parts);
                files.push((*key, rel));
            }
        }
        props.bodies = PropBodies::of_files(&files, &props.meshes)?;
        let mut world = World::new();
        prepared.spawn(&mut world, Some(props.clone()))?;
        faults += crate::faults::count(name, &world, &ground);
        through += crate::faults::walk_through(("camp", name), &mut world, &ground, Default::default());
    }
    assert_eq!((faults, through), (0, 0), "faults and things one walks through, printed above");
    Ok(())
}
