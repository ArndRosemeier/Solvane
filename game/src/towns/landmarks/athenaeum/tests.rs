use super::*;

#[test]
fn each_wall_has_a_different_story() {
    let works = collection::load().unwrap();
    let mut ids = std::collections::BTreeSet::new();
    for w in works {
        assert!(ids.insert(w.id));
        assert!(!w.reply.trim().is_empty());
    }
    for city in crate::embassies::CITIES {
        assert!(ids.contains(city));
    }
}

fn walk(world: &mut World, player: EntityId, goal: Vec3) {
    for _ in 0..180 {
        let feet = world.character(player).unwrap().feet;
        let delta = (goal - feet).with_y(0.);
        if delta.length() < 0.07 {
            assert!(
                (feet.y - goal.y).abs() < 0.27,
                "wrong deck {feet} near {goal}"
            );
            return;
        }
        world.walk(player, delta.normalize() * 2.6).unwrap();
        world.tick_physics(1. / 60.);
    }
    panic!(
        "stopped at {:?} on the way to {goal}",
        world.character(player)
    );
}

#[test]
#[ignore = "slow: build all canvases and walk the two spiral flights both ways in Engine"]
fn from_the_circle_to_the_crown_and_back() -> EngineResult<()> {
    let mut world = World::new();
    let mut art = Art::default();
    let centre = [-1650., 12.5, 3351.];
    build(&mut art, centre)?;
    for (at, h) in art.solids {
        world.add_collider_box(at, h)?;
    }
    let at = frame(
        Vec3::from_array(archive(centre)) + UP * 0.14,
        ARCHIVE_BEARING.to_radians(),
    );
    let pos = |q| at.to_matrix().transform_point3(q);
    let mut here = Here::default();
    let mut keeper = art.archive.unwrap().spawn(&mut world, &mut here)?;
    assert!(!keeper.consult(&mut world, pos(v(0., H, 3.)))?);
    for x in [-1.69, 0., 1.69] {
        for _ in 0..7 {
            assert!(keeper.consult(&mut world, pos(v(x, 0., 3.)))?);
        }
    }
    let player = world.spawn(Shape::box_at((0., 0.9, 0.), (0.6, 1.8, 0.6), cream())?);
    world.set_place(player, frame(pos(v(0., 0.05, 43.)), 0.))?;
    world.add_character(player, Character::default())?;
    for _ in 0..20 {
        world.tick_physics(1. / 60.);
    }
    let mut path = vec![
        v(0., 0., 43.),
        v(0., 0., 36.),
        v(0., 0., 30.),
        v(0., 0., 24.),
        v(0., 0., 18.),
        v(0., 0., 12.),
        v(0., 0., 5.),
        v(4., 0., 3.),
        v(7.5, 0., 0.),
    ];
    for flight in 0..2 {
        let h = flight as f32 * H;
        for i in 0..=48 {
            path.push(p(
                (24 + flight * 48 + i) as f32 * STEP,
                7.53,
                h + H * ((i as f32 - 3.) / 42.).clamp(0., 1.),
            ));
        }
        let sign = if flight == 0 { -1. } else { 1. };
        path.push(v(sign * 11., h + H, 0.));
        if flight == 0 {
            path.push(v(-7.53, H, 0.));
        }
    }
    for q in path.iter().chain(path.iter().rev()) {
        walk(&mut world, player, pos(*q));
    }
    Ok(())
}

#[test]
fn shelter_follows_the_glass_and_stops_at_the_door() {
    for level in 0..3 {
        assert!(inside(v(R - 1., level as f32 * H + 1.7, 0.)));
    }
    assert!(inside(UP * (3. * H + RISE - 0.5)));
    assert!(!inside(v(0., 1.7, R + 0.9)));
    assert!(!inside(v(R - 0.5, 3. * H + RISE * 0.6, 0.)));
    assert!(!inside(-UP));
}
