use super::*;

use solvane_areas::dungeon::Warren;

fn underways() -> Warren {
    Warren::new(
        serde_json::from_str(include_str!("../../../../data/dungeons/underways.json")).unwrap(),
    )
    .unwrap()
}

pub(crate) fn round_trip(
    w: &Warren,
    e: &TownEntry,
    height: f32,
    dt: f32,
    ground: impl Fn(f32, f32) -> f32 + Sync,
) -> EngineResult<()> {
    let mut world = World::new();
    let mut l = prepare(w, e, &mut vec![], &mut vec![])?.spawn(&mut world)?;
    for (pier, half) in crate::dungeon::underways::deep::piers(e) {
        world.add_collider_box(pier, half)?;
    }
    let lip = e.depth_m * 0.5;
    let top = e.at[1];
    let bottom = e.landing()[1];
    let mut terrain = VoxelTerrain::new(Default::default());
    assert_eq!(terrain.volume().voxel_size(), 1.);
    terrain.generate(
        Vec3::from_array(e.landing()) - Vec3::splat(4.),
        Vec3::from_array(e.at) + Vec3::splat(4.),
        |p| w.carve(p.to_array(), ground(p.x, p.z) - p.y),
    );
    world.set_voxel_terrain(Some(terrain));
    if e.building.is_some() {
        // Inn deck and foundation at the edge where the climber steps off.
        world.add_collider_box(pose(e, 0., -0.665, lip + 1.), Vec3::new(2., 0.665, 1.))?;
    }
    let walker = Character::default().size(height, 0.35).climbs();
    if e.barred {
        let visitor = world.spawn_pivot(pose(e, 0., 0.05, 0.));
        world.add_character(visitor, walker)?;
        for _ in 0..40 {
            world.tick_physics(dt);
        }
        let state = world.character(visitor).unwrap();
        assert!(state.grounded && (state.feet.y - top).abs() < 0.06);
        world.despawn(visitor);
    }
    let id = world.spawn_pivot(pose(e, 0., -e.drop_m + 0.05, lip - GRIP_INSET));
    world.add_character(id, walker)?;
    for _ in 0..96 {
        world.tick_physics(dt);
    }
    // Rock undulates around the nominal height of the landing.
    let start = world.character(id).unwrap();
    assert!(
        start.grounded && (start.feet.y - bottom).abs() < 0.5,
        "{} {start:?}",
        e.pin
    );
    let [s, c] = flat::toward(e.yaw_deg);
    let mut walk = |speed: f32, seconds: f32, open: bool| -> EngineResult<CharacterState> {
        let order = MoveOrder {
            velocity: [s * speed, 0., c * speed],
            yaw_deg: e.yaw_deg,
            jump_mps: None,
            teleport: None,
            ride: None,
            let_go: false,
        };
        for _ in 0..(seconds / dt) as usize {
            let state = world.character(id).unwrap();
            l.sync(&mut world, open, dt)?;
            if l.walk(&mut world, id, state, &order, height, dt)?.is_none() {
                // Walk off the rounded voxel edge onto the first full
                // metre of ground. Its height can differ from the rim.
                let [_, z] = e.local_xz(state.feet.x, state.feet.z);
                if (speed > 0. && z >= lip + 1.) || (speed < 0. && state.feet.y < bottom + 0.2) {
                    world.walk(id, Vec3::ZERO)?;
                } else {
                    world.walk(id, Vec3::from_array(order.velocity))?;
                }
            }
            world.tick_physics(dt);
            assert!(
                world.character(id).unwrap().fall.y > -3.5,
                "uncontrolled fall at {:?}",
                state.feet
            );
        }
        Ok(world.character(id).unwrap())
    };
    if e.barred {
        let held = walk(2., 10., false)?;
        assert!(
            (held.feet.y - (top - CLEARANCE)).abs() < 0.09,
            "{} {height}m @ {dt}s: {held:?}",
            e.pin
        );
        let resting = walk(0., 1., false)?;
        assert!((held.feet.y - resting.feet.y).abs() < 0.03);
    }
    let duration = e.drop_m / 2. + 4.;
    let on_deck = walk(2., duration, true)?;
    let deck = if e.building.is_some() {
        top
    } else {
        ground(on_deck.feet.x, on_deck.feet.z)
    };
    assert!(
        on_deck.grounded && (on_deck.feet.y - deck).abs() < 0.06,
        "{} {height}m @ {dt}s: {on_deck:?}",
        e.pin
    );
    let down = walk(-2., duration, true)?;
    assert!(
        down.grounded && (down.feet.y - start.feet.y).abs() < 0.06,
        "{} {height}m @ {dt}s: {down:?}",
        e.pin
    );
    Ok(())
}

#[test]
#[ignore = "slow: simulated short and tall capsule round trips through all shafts"]
fn all_six_ladders_reach_the_lip_and_catch_the_return() -> EngineResult<()> {
    let w = underways();
    for e in w.town_entries() {
        for (height, dt) in [(1.15, 1. / 30.), (2.35, 1. / 60.), (1.8, 1. / 144.)] {
            let ground = if e.building.is_some() {
                e.at[1] - 0.57
            } else {
                e.at[1]
            };
            round_trip(&w, e, height, dt, |_, _| ground)?;
        }
    }
    Ok(())
}

#[test]
fn stepping_into_the_hatch_hangs_the_whole_body_on_the_rungs() -> EngineResult<()> {
    let w = underways();
    let e = w
        .town_entries()
        .iter()
        .find(|e| e.pin == "underways_market")
        .unwrap();
    let mut world = World::new();
    // An open grate: the rungs alone, without the fittings' meshes.
    let mut l = Ladder {
        entry: e.clone(),
        lid: world.spawn_pivot(lid_pose(e, 1.)),
        opened: 1.,
        synced: true,
        hold: None,
    };
    let (height, dt) = (1.8, 1. / 30.);
    // Just through the lip, back to the rungs, as when stepping backwards
    // off the deck to climb down.
    let id = world.spawn_pivot(pose(e, 0., -0.2, e.depth_m * 0.5 - GRIP_INSET));
    world.add_character(id, Character::default().size(height, 0.35).climbs())?;
    let order = MoveOrder {
        velocity: [0.; 3],
        yaw_deg: e.yaw_deg,
        jump_mps: None,
        teleport: None,
        ride: None,
        let_go: false,
    };
    for _ in 0..(1.5 / dt) as usize {
        let state = world.character(id).unwrap();
        assert!(l.walk(&mut world, id, state, &order, height, dt)?.is_some());
        world.tick_physics(dt);
        assert!(world.character(id).unwrap().fall.y > -3.5);
    }
    let feet = world.character(id).unwrap().feet.y;
    assert!(
        (feet - hang(e, height)).abs() < 0.06,
        "{feet} vs {}",
        hang(e, height)
    );
    assert!(feet + height < e.at[1], "the head stays under the lip");
    Ok(())
}

#[test]
fn companions_follow_the_climb_and_wait_for_the_latch() {
    use crate::host::{Climbing, Kit, Motion, OpenGround};
    use crate::intent::Intent;

    let mut host = Host::new(
        solvane_rules::test_rules(),
        OpenGround,
        "Cinderwick",
        vec![],
    );
    let e = underways()
        .town_entries()
        .iter()
        .find(|e| e.barred)
        .unwrap()
        .clone();
    host.install_town_entries(std::slice::from_ref(&e)).unwrap();
    let mut join = |name| {
        host.join_as(name, Kit::new("warrior", "goblin", 3), e.landing(), 0.)
            .unwrap()
    };
    let hero = join("Leader");
    let bot = join("Follower");
    let by_lid = join("At the inn");
    host.report_motion(
        by_lid,
        Motion {
            feet: e.at,
            grounded: true,
            ..Default::default()
        },
    );
    let grip = e.depth_m * 0.5 - GRIP_INSET;
    let climb = |offset| Motion {
        feet: pose(&e, 0., offset, grip).position.to_array(),
        climb: Climbing {
            climbing: true,
            wall_yaw_deg: e.yaw_deg,
            ..Default::default()
        },
        ..Default::default()
    };
    for i in 1..=125 {
        host.report_motion(hero, climb((-e.drop_m + i as f32 * 0.1).min(-CLEARANCE)));
        assert!(!host.move_order(hero).unwrap().let_go);
        if let Some(step) = escort(&host, bot, true, 0.05) {
            assert!(step.feet[1] < e.at[1] - CLEARANCE);
            host.report_motion(bot, step);
        }
    }
    assert!(host.player(bot).unwrap().climb.climbing);
    assert!(escort(&host, by_lid, true, 0.05).is_none());
    host.apply_intent(hero, Intent::Interact(e.pin.clone()));
    assert!(host.town_hatch_open(&e.pin));
    let exit = pose(&e, 0., 0., e.depth_m * 0.5 + STEP_OUT)
        .position
        .to_array();
    host.report_motion(
        hero,
        Motion {
            feet: exit,
            grounded: true,
            ..Default::default()
        },
    );
    for _ in 0..60 {
        if let Some(step) = escort(&host, bot, true, 0.05) {
            host.report_motion(bot, step);
        }
    }
    assert_eq!(host.player(bot).unwrap().feet, exit);
    assert!(host.player(bot).unwrap().grounded);
    // Descend once the latch is open. A wait order before boarding
    // must keep a separate companion on the upper floor.
    for i in 1..=(e.drop_m * 10.) as usize {
        host.report_motion(hero, climb(-0.1 * i as f32));
        assert!(escort(&host, by_lid, false, 0.05).is_none());
        if let Some(step) = escort(&host, bot, true, 0.05) {
            host.report_motion(bot, step);
        }
    }
    assert!(host.player(bot).unwrap().climb.climbing);
    host.report_motion(
        hero,
        Motion {
            feet: e.landing(),
            grounded: true,
            ..Default::default()
        },
    );
    for _ in 0..30 {
        if let Some(step) = escort(&host, bot, true, 0.05) {
            host.report_motion(bot, step);
        }
    }
    assert_eq!(host.player(bot).unwrap().feet, e.landing());
    assert!(host.player(bot).unwrap().grounded);
    assert_eq!(
        host.fight().unit(host.player(bot).unwrap().unit).hp(),
        host.fight().max_hp(host.player(bot).unwrap().unit)
    );
}

#[test]
fn underways_guests_get_a_floor_on_the_leaders_side_of_the_hatch() {
    use crate::host::{Motion, OpenGround};
    use crate::intent::Intent;

    let w = underways();
    let mut h = Host::new(
        solvane_rules::test_rules(),
        OpenGround,
        "Cinderwick",
        vec![],
    );
    h.install_town_entries(w.town_entries()).unwrap();
    let hero = h.join("Wick", [0.; 3], 0.);
    let move_to = |h: &mut Host, feet| {
        h.report_motion(
            hero,
            Motion {
                feet,
                ..Default::default()
            },
        );
    };
    for e in w.town_entries() {
        let lip = e.depth_m * 0.5;
        let mut high = exit(e);
        high[1] += 0.05;
        let mut low = e.landing();
        low[1] += 0.05;
        let off = e.world_xz(3.5, 0.);
        // At the foot and top of the climb, a lateral guest offset is rock.
        move_to(
            &mut h,
            pose(e, 0., -e.drop_m + 2., lip - GRIP_INSET)
                .position
                .to_array(),
        );
        assert_eq!(h.guest_landing(hero, off), Some(low));
        let high_rung = pose(e, 0., -CLEARANCE, lip - GRIP_INSET)
            .position
            .to_array();
        move_to(&mut h, high_rung);
        if e.barred {
            assert_eq!(h.guest_landing(hero, off), Some(low));
            h.apply_intent(hero, Intent::Interact(e.pin.clone()));
            assert!(h.town_hatch_open(&e.pin));
        }
        assert_eq!(h.guest_landing(hero, off), Some(high));
        // A leader clear of the opening may still have the ordinary
        // beside/behind offset intersect its edge. Leave safe offsets alone.
        move_to(&mut h, high);
        let edge = e.world_xz(e.width_m * 0.5 + 0.1, 0.);
        assert_eq!(h.guest_landing(hero, edge), Some(high));
        assert_eq!(h.guest_landing(hero, off), None);
        for (pier, _) in crate::dungeon::underways::deep::piers(e) {
            assert_eq!(
                h.guest_landing(hero, [pier.position.x, pier.position.z]),
                Some(high)
            );
        }
        move_to(&mut h, [high[0], high[1] + 3., high[2]]);
        assert_eq!(h.guest_landing(hero, edge), None);
    }
}

/// A rung lamp hangs from the rail, never in the air beside the ladder:
/// rail, collar, arm, cap and body each touch the next.
#[test]
fn every_rung_lamp_is_clamped_to_its_rail() {
    use super::art::{rung_lamp, RAIL_HALF, RAIL_X};
    let touch = |(a, sa): (Vec3, Vec3), (b, sb): (Vec3, Vec3)| {
        ((a - b).abs() - (sa + sb) * 0.5).max_element() <= 1e-4
    };
    let rail_z = 1.82;
    for y in [-1.25, -16.] {
        let rail = (
            Vec3::new(RAIL_X, y, rail_z),
            Vec3::new(2. * RAIL_HALF.x, 40., 2. * RAIL_HALF.z),
        );
        let [collar, arm, cap, body] = rung_lamp(y, rail_z);
        assert!(touch(rail, collar), "the collar grips the rail");
        assert!(touch(collar, arm) && touch(arm, cap) && touch(cap, body));
        assert!(touch(arm, body), "the arm reaches the lamp");
        let (inner, outer) = (body.0.x - body.1.x * 0.5, body.0.x + body.1.x * 0.5);
        assert!(inner > RAIL_X + RAIL_HALF.x, "the lamp clears the rail");
        assert!(outer < 1.0, "inside the narrowest shaft");
    }
}
