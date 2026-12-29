//! Translate the walker’s movement into the host’s movement report.
use super::{CharacterState, Motion, Vec3};
use solvane_game::host::{Jump, LadderStep};

/// Spring once under Engine gravity with the same upward speed as a plain
/// jump. Replace only the vertical component so the impulses never stack.
pub(super) fn jump(world: &mut super::World, me: super::EntityId, jump: Jump) -> super::EngineResult<()> {
    match jump {
        Jump::Takeoff(speed) => { world.jump(me, speed)?; }
        Jump::Spring(speed) => {
            if let Some(s) = world.character(me) {
                if !s.grounded && !s.swimming && !s.climbing && !s.mantling && !s.floating {
                    let rise = s.fall.dot(s.up);
                    world.push_character(me, s.up * (speed - rise).max(0.))?;
                }
            }
        }
    }
    Ok(())
}

pub(super) fn report(feet: Vec3, state: CharacterState, platform_velocity: Vec3, step: Option<LadderStep>) -> Motion {
    Motion {
        feet: feet.to_array(),
        grounded: state.grounded,
        velocity: (thirteenth_hour::walking_frame(state.up).inverse() * (state.velocity - platform_velocity)).to_array(),
        swimming: state.swimming,
        under: state.head_under,
        climb: solvane_game::host::Climbing {
            climbing: state.climbing,
            mantling: state.mantling,
            wall_yaw_deg: solvane_game::host::yaw_into_wall(
                state.wall_normal.x,
                state.wall_normal.z,
            ),
            off_wall: state.off_wall,
            step,
        },
    }
}

#[test]
#[ignore = "slow: loads game rules and rides a moving deck through a full descent"]
fn riding_is_neither_running_nor_a_fall() {
    use engine::prelude::*;
    use solvane_game::host::{Event, Host, Kit, OpenGround};
    use solvane_game::intent::Intent;

    // Include the floating-point precision of a distant continent.
    let x = 9620.;
    let mut world = World::new();
    let half = Vec3::new(1.5, 0.15, 1.5);
    let deck = world.spawn(Mesh::box_at(Vec3::ZERO, half * 2., rgb(100, 100, 100)).unwrap());
    world.set_place(deck, Place::new(x, 19.85, 0.)).unwrap();
    world
        .add_body(deck, Body::kinematic().shape(BodyShape::Box(half)))
        .unwrap();
    let rider = world.spawn_pivot(Place::new(x, 20.1, 0.));
    world.add_character(rider, Character::default()).unwrap();
    for _ in 0..40 {
        world.tick_physics(1. / 60.);
    }
    let mut host = Host::new(crate::test_rules(), OpenGround, "Lift", vec![]);
    let who = host
        .join_as(
            "Ava",
            Kit::new("shaman", "orc", 16),
            world.character(rider).unwrap().feet.to_array(),
            0.,
        )
        .unwrap();
    let hero = host.player(who).unwrap().unit;
    let hp = host.fight().unit(hero).hp();
    host.take_events();
    for frame in 1..=240 {
        let t = frame as f32 / 240.;
        world
            .set_place(deck, Place::new(x + 8. * t, 19.85 - 16. * t, 0.))
            .unwrap();
        world.tick_physics(1. / 60.);
        let state = world.character(rider).unwrap();
        let m = report(state.feet, state, world.character_platform_velocity(rider), None);
        assert!(m.grounded && state.velocity.x > 1.9);
        if frame == 240 {
            host.apply_intent(who, Intent::UseAbility("call_spirit_wolf".into()));
        }
        host.report_motion(who, m);
        assert!(host.player(who).unwrap().speed_mps < 0.001);
    }
    let at = host.player(who).unwrap().feet;
    assert!((at[0] - x - 8.).abs() < 0.01 && (at[1] - 4.).abs() < 0.05);
    assert_eq!(host.fight().unit(hero).hp(), hp);
    assert!(!host
        .take_events()
        .iter()
        .any(|e| matches!(e.event, Event::Landed { .. })));

    // A cast requiring stillness survives the ride and breaks when we walk.
    assert!(host
        .fight()
        .unit(hero)
        .cast_bar(host.fight().time())
        .is_some());
    world.walk(rider, Vec3::X * 2.).unwrap();
    world.tick_physics(1. / 60.);
    let state = world.character(rider).unwrap();
    host.report_motion(
        who,
        report(state.feet, state, world.character_platform_velocity(rider), None),
    );
    assert!(host.player(who).unwrap().speed_mps > 1.9);
    assert!(host
        .fight()
        .unit(hero)
        .cast_bar(host.fight().time())
        .is_none());
}

#[test]
#[ignore = "slow: run two real Engine jumps to landing"]
fn cloud_step_springs_at_the_apex_without_warping_or_shielding_a_fall() {
    use engine::prelude::*;
    use solvane_game::host::{Host, Kit, OpenGround};
    use solvane_game::intent::Intent;

    let mut world = World::new();
    let half = Vec3::new(4., 0.15, 4.);
    let floor = world.spawn(Mesh::box_at(Vec3::ZERO, half * 2., rgb(100, 100, 100)).unwrap());
    world.set_place(floor, Place::new(0., -0.15, 0.)).unwrap();
    world.add_body(floor, Body::kinematic().shape(BodyShape::Box(half))).unwrap();
    let actor = world.spawn_pivot(Place::new(0., 0.1, 0.));
    world.add_character(actor, Character::default()).unwrap();
    for _ in 0..40 {
        world.tick_physics(1. / 60.);
    }
    let mut h = Host::new(crate::test_rules(), OpenGround, "Lift", vec![]);
    let who = h.join_as("Ava", Kit::new("monk", "human", 25),
        world.character(actor).unwrap().feet.to_array(), 0.).unwrap();
    h.apply_intent(who, Intent::UseAbility("cloud_step".into()));
    h.tick();
    let mut heights = [0.0_f32; 2];
    for (i, top) in heights.iter_mut().enumerate() {
        let mut used = false;
        for frame in 0..120 {
            let state = world.character(actor).unwrap();
            let step = i == 1 && !used && !state.grounded && state.velocity.y < 0.1;
            if frame == 0 || step {
                h.apply_intent(who, Intent::Jump);
            }
            if let Some(action) = h.move_order(who).unwrap().jump {
                used |= matches!(action, Jump::Spring(_));
                jump(&mut world, actor, action).unwrap();
                assert_eq!(world.character(actor).unwrap().feet, state.feet);
            }
            world.tick_physics(1. / 60.);
            let s = world.character(actor).unwrap();
            h.report_motion(who, report(s.feet, s, Vec3::ZERO, None));
            *top = top.max(s.feet.y);
        }
        assert_eq!(used, i == 1);
        assert!(world.character(actor).unwrap().grounded);
    }
    let ratio = heights[1] / heights[0];
    assert!((1.7..2.2).contains(&ratio), "{heights:?}");
}
