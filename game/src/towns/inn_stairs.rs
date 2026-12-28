//! The stairs of Cinderwick's inn, walked as the player walks them.
use super::*;

/// Straight from `a` toward `z`: where a walker is once they came as far (or
/// should have, long ago), and how many times as long they took as on the level.
fn walk(world: &mut World, a: Vec3, z: Vec3, speed: f32) -> EngineResult<(Vec3, f32)> {
    let me = world.spawn(Mesh::box_at((0., 0.9, 0.), (0.4, 1.8, 0.4), engine::color::rgb(1, 1, 1))?);
    world.set_place(me, engine::place::Place::new(a.x, a.y + 0.02, a.z))?;
    world.add_character(me, Character::default().swims().climbs())?;
    let way = (z - a).with_y(0.);
    let level_s = way.length() / speed;
    let (mut feet, mut t) = (a, 0.);
    while (feet - a).dot(way.normalize()) < way.length() && t < level_s * 2. {
        world.walk(me, way.normalize() * speed)?;
        world.tick_physics(1. / 60.);
        t += 1. / 60.;
        feet = world.world_transform(me)?.w_axis.truncate();
    }
    world.despawn(me);
    Ok((feet, t / level_s))
}

/// Bodies read off the drawn rail and joists stood in the flight: a player
/// stuck at the first step on the way up and halfway on the way down (Arnd,
/// 2026-12-28: "very hard to use").
#[test]
#[ignore = "slow: draw Cinderwick on the carved continent and walk its inn"]
fn the_inn_stairs_of_cinderwick_are_walked_up_and_down() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = Arc::new(crate::land::game_continent(&data, crate::land::game_area()?, 8.)?);
    let towns = Arc::new(MapTowns::new(land.clone()));
    let mut world = World::new();
    let mut stream = NearTowns::new(towns.clone());
    let plan = towns.plan_of("cinderwick").unwrap();
    let inn = plan.plan.buildings.iter().find(|b| b.kind == BuildingKind::Inn).unwrap();
    let middle = Vec3::new(inn.cx as f32, inn.floor_y as f32, inn.cz as f32);
    assert_eq!(stream.draw_now(&mut world, middle)?.as_deref(), Some("cinderwick"));
    let inside = plan_interior(inn, InteriorUse::Own);
    assert!(!inside.stairs.is_empty());
    for s in &inside.stairs {
        println!("{s:?}");
        let y = inside.storeys[s.storey].y;
        let at = |x: f64, side: f64, y: f64| {
            let [a, b] = s.at(x, side);
            in_building(inn, a, y, b)
        };
        // Along the middle, close to either side, and slanting across.
        let off = s.w / 2. - 0.45;
        // A slope slows the way up by its steepness, as every hill does. It takes only the
        // climbing part of a slanting way, so that walker comes to the side early and slides along it.
        let steep = (s.riser / s.tread) as f32;
        for (from, to) in [(0., 0.), (off, off), (-off, -off), (off, -off), (-off, off)] {
            let foot = at(-0.4, from, y);
            let head = at(s.run() + 0.4, to, y + s.rise());
            for speed in [1.8, 5., 8.] {
                for (a, z) in [(foot, head), (head, foot)] {
                    let slow = if z.y > a.y { 1.15 + steep * steep } else { 1.05 };
                    let (end, took) = walk(&mut world, a, z, speed)?;
                    println!("{from:.2} to {to:.2} at {speed} m/s, {:+.1} m: {took:.2} of the level's time, {:.2} m off", z.y - a.y, end.distance(z));
                    assert!(end.distance(z) < 0.4 && took <= slow, "stuck at {end} from {a} to {z}");
                }
            }
        }
    }
    Ok(())
}
