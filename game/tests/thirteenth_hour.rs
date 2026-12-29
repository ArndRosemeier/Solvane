//! Test the actual streamed landmark with character collision and the normal well controls.
use engine::prelude::*;
use solvane_game::{
    towns::{MapTowns, NearTowns},
    transit::Ride,
};
use std::sync::Arc;

#[test]
fn palace_consumers_share_one_survey_and_never_switch_gravity_themselves() {
    for source in [
        include_str!("../src/towns.rs"),
        include_str!("../src/towns/palace.rs"),
        include_str!("../src/towns/palace/glass.rs"),
        include_str!("../src/life_camps.rs"),
        include_str!("../src/main.rs"),
        include_str!("../src/play_loop.rs"),
    ] {
        assert!(
            !source.contains("thirteenth_hour.json"),
            "load through WorldMap::palace"
        );
        assert!(
            !source.contains(".set_gravity_field("),
            "mount through Visit::update"
        );
    }
    let flight = thirteenth_hour::walking_frame(Vec3::NEG_Y);
    assert!((flight * Vec3::X + Vec3::X).length() < 0.0001);
    assert!((flight * Vec3::Z - Vec3::Z).length() < 0.0001);
}

fn stand(world: &mut World, feet: Vec3) -> EngineResult<EntityId> {
    let id = world.spawn_pivot(Place::new(feet.x, feet.y + 0.08, feet.z));
    world.add_character(id, Character::default().swims().climbs())?;
    Ok(id)
}

fn ride(world: &mut World, foot: Vec3, lip: Vec3, dir: Vec3) -> EngineResult<()> {
    let me = stand(world, foot)?;
    let lift = Ride {
        ceiling: lip.y + 1.35,
        pulse: false,
        held: true,
    };
    for _ in 0..750 {
        lift.apply(world, me)?;
        world.tick_physics(1. / 60.);
    }
    let top = world.character(me).unwrap().feet;
    assert!(top.y > lip.y, "blocked ascent at {top} to {lip}");
    for _ in 0..95 {
        if (world.character(me).unwrap().feet - lip).dot(dir) < 3.25 {
            lift.apply(world, me)?;
        }
        world.walk(me, dir * 5.)?;
        world.tick_physics(1. / 60.);
    }
    let exit = world.character(me).unwrap().feet;
    assert!(
        (exit.y - lip.y).abs() < 0.22 && (exit - lip).dot(dir) > 6.,
        "exit {exit}, lip {lip}"
    );
    for _ in 0..150 {
        let d = (world.character(me).unwrap().feet - lip).dot(dir);
        if d < 3.25 {
            Ride {
                held: false,
                ..lift
            }
            .apply(world, me)?;
        }
        world.walk(me, if d > 0.1 { -dir * 4. } else { Vec3::ZERO })?;
        world.tick_physics(1. / 60.);
    }
    assert!(
        world.character(me).unwrap().feet.y < lip.y - 0.8,
        "descent blocked at {lip}"
    );
    world.despawn(me);
    Ok(())
}

fn walk(world: &mut World, a: Vec3, b: Vec3) -> EngineResult<()> {
    let me = stand(world, a)?;
    let dir = (b - a).with_y(0.).normalize();
    let mut reached = false;
    for _ in 0..1550 {
        let pos = world.character(me).unwrap().feet;
        if (pos - b).dot(dir) > -0.35 {
            reached = (pos.y - b.y).abs() < 0.3;
            break;
        }
        world.walk(me, dir * 4.1)?;
        world.tick_physics(1. / 60.);
        if pos.y < a.y.min(b.y) - 2. {
            break;
        }
    }
    assert!(reached, "{a} to {b} stopped at {:?}", world.character(me));
    world.despawn(me);
    Ok(())
}

#[test]
#[ignore = "slow: builds Veridia and Cinderwick, rides every well and walks both stairs"]
fn thirteenth_hour_quay_and_storeys() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let land = Arc::new(solvane_game::land::game_continent(
        &data,
        solvane_game::land::game_area()?,
        8.,
    )?);
    let towns = Arc::new(MapTowns::new(land.clone()));
    let town = land
        .map
        .places
        .iter()
        .find(|p| p.id == "cinderwick")
        .unwrap();
    let datum = land.height(town.at[0], town.at[1]);
    let plan = land.map.palace().unwrap();
    let origin = Vec3::from_array(plan.origin(town.at, datum));
    let deck = |k: &str| origin + Vec3::from_array(plan.local(k, 0., 0.));
    let mut world = World::new();
    let mut stream = NearTowns::new(towns.clone());
    assert_eq!(
        stream.draw_now(&mut world, origin)?.as_deref(),
        Some("cinderwick")
    );
    for v in &town.venues {
        let [x, y, z] = town.venue_position(v);
        let post = [x, datum + y, z];
        assert!(
            (towns.restore_floor(post) - post[1]).abs() < 0.1,
            "{}",
            v.id
        );
        assert!(
            !world.solid_blocks(Vec3::from_array(post) + Vec3::Y * 0.08, 0.28),
            "blocked {}",
            v.id
        );
    }
    for (room, x, z, id, _) in &plan.encounters {
        let p = origin + Vec3::from_array(plan.local(room, *x, *z));
        assert_eq!(towns.camp_floor(p.x, p.z, Some(p.y)).unwrap(), p.y, "{id}");
        assert!(
            !world.solid_blocks(p + Vec3::Y * 0.08, 0.38),
            "blocked {id}"
        );
    }
    for ((name, base, lip), (_, foot)) in plan.wells.iter().zip(towns.palace_landings()) {
        let p = Vec3::from_array(foot);
        if base.is_none() {
            for dx in [-4., 0., 4.] {
                for dz in [-4., 0., 4.] {
                    let (x, z) = (p.x + dx, p.z + dz);
                    let h = land.drawn_height(x, z);
                    assert!(
                        land.water_level(x, z).is_none_or(|y| h > y),
                        "wet approach {name}"
                    );
                    assert!(
                        !world.solid_blocks(Vec3::new(x, h + 0.1, z), 0.38),
                        "quay obstructed {name} {x} {z}"
                    );
                }
            }
        }
        let top = deck(lip);
        let mid = p.lerp(top, 0.5).to_array();
        assert_eq!(towns.well_name(mid), Some(name.as_str()));
        assert_eq!(towns.restore_floor(mid), mid[1]);
        let dir = plan
            .ways
            .iter()
            .flat_map(|way| way.windows(2))
            .find_map(|s| {
                if &s[0] == lip {
                    Some(deck(&s[1]) - top)
                } else if &s[1] == lip {
                    Some(deck(&s[0]) - top)
                } else {
                    None
                }
            })
            .unwrap()
            .normalize();
        ride(&mut world, p, top, dir)?;
    }
    for pair in plan.ways.iter().flat_map(|way| way.windows(2)) {
        let (mut a, mut b) = (deck(&pair[0]), deck(&pair[1]));
        let dir = (b - a).with_y(0.).normalize();
        // The middle of a lift is open. The ride above covers the transfer.
        if plan.wells.iter().any(|w| w.2 == pair[0]) {
            a += dir * 4.5;
        }
        if plan.wells.iter().any(|w| w.2 == pair[1]) {
            b -= dir * 4.5;
        }
        walk(&mut world, a, b)?;
        walk(&mut world, b, a)?;
    }
    // Whoever keeps pushing against a railing stands there and does not bob.
    let me = stand(&mut world, deck("dawn"))?;
    for i in 0..240 {
        world.walk(me, Vec3::X * 5.)?;
        world.tick_physics(1. / 60.);
        let s = world.character(me).unwrap();
        assert!(i < 90 || s.grounded && !s.climbing, "at the railing: {s:?}");
    }
    world.remove_character(me);
    let site = towns.inverted_arch().unwrap();
    let me = stand(&mut world, site.threshold())?;
    let mut visit = thirteenth_hour::Visit::default();
    for dir in [-Vec3::X, Vec3::X] {
        for _ in 0..790 {
            visit.update(
                &mut world,
                me,
                Character::default().swims().climbs(),
                Some(site),
            )?;
            let s = world.character(me).unwrap();
            world.walk(me, thirteenth_hour::walking_frame(s.up) * dir * 3.6)?;
            world.tick_physics(1. / 60.);
            // Friends see the same: their picture goes by the place alone.
            let now = world.character(me).unwrap();
            if let Some(up) = site.up_at(now.feet).filter(|_| now.grounded) {
                assert!(up.dot(now.up) > 0.98, "a friend sees {up}: {now:?}");
            }
            if dir.x > 0. && !site.contains(s.feet) {
                break;
            }
        }
        let s = world.character(me).unwrap();
        assert!(s.grounded && s.up.y * dir.x > 0.99, "arch {s:?}");
        if dir.x < 0. {
            assert!((s.feet.y - site.threshold().y - 16.).abs() < 0.2, "{s:?}");
            assert_eq!(
                towns.safe_arrival(s.feet.to_array()),
                site.threshold().to_array()
            );
        }
    }
    assert!(!world.has_gravity_field());
    Ok(())
}
