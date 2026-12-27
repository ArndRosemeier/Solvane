//! Translate the walker’s movement into the host’s movement report.
use super::{CharacterState, Motion, Vec3};
use solvane_game::host::LadderStep;

pub(super) fn report(feet: Vec3, state: CharacterState, platform_velocity: Vec3, step: Option<LadderStep>) -> Motion {
    Motion {
        feet: feet.to_array(),
        grounded: state.grounded,
        velocity: (state.velocity - platform_velocity).to_array(),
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
