use super::*;
use crate::{
    host::{OpenGround, Publisher},
    intent::Intent,
};

fn site() -> Warren {
    Warren::load(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/dungeons"),
        ID,
    )
    .unwrap()
}

#[test]
fn the_controls_have_a_dry_approach_and_leave_the_market_cut_clear() {
    let w = site();
    let grate = w
        .town_entries()
        .iter()
        .find(|e| e.pin == "underways_market")
        .unwrap();
    let [x, y, z] = SIGNAL_AT;
    assert!(!grate.contains(x - 0.21, z));
    assert!((grate.at[1] - y).abs() < 0.05);
    assert!(Vec3::from_array(grate.at).distance(Vec3::from_array(SIGNAL_AT)) + 0.94 < 4.3);
    for [x, y, z] in [
        BLOOM_AT, FERRY_AT, SHUTTER_AT, HEART_AT, GROWERS_AT, FLUMES_AT,
    ] {
        let floor = w.dry_floor_below([x, y + 1., z], 2.);
        assert!(
            floor.is_some_and(|f| (y - f).abs() < 0.7),
            "no floor at {x}, {y}, {z}, found {floor:?}"
        );
    }
    for warden in procession::STATUES {
        let x = warden.button().x;
        assert!(w.dry_floor_below([x, -73., 3520.], 2.).is_some());
        assert!(w.open(warden.button().to_array()) > 0.);
    }
    let g = STRONGROOM;
    assert!(w.open((g.sill + Y * g.half.y * 2.).to_array()) < 0.);
    for sign in [-1., 1.] {
        assert!(w.open((g.sill + Y + Z * sign * g.half.x).to_array()) < 0.);
    }
}

#[test]
#[ignore = "prepares weathered metal textures and simulates physical collision"]
fn the_shortcuts_and_strongroom_move_with_their_bodies_and_restore_open() -> EngineResult<()> {
    let w = site();
    let mut h = Host::new(
        crate::dungeon::host_rules(),
        OpenGround,
        "Cinderwick",
        vec![],
    );
    h.install_underways(&w).unwrap();
    let mut world = World::new();
    let mut scene = Prepared::prepare(&w, &mut vec![])?.spawn(&mut world, &mut vec![])?;
    let dt = 1. / 60.;
    let gates = [GATES[0], GATES[1], STRONGROOM];
    let blocked = |world: &World, gate: Gate| {
        let at = gate.sill + Y * 1.65 + Vec3::X * 1.4;
        world.cast_ray(at, -Vec3::X, 3.).is_some()
    };
    let who = h.join("Wick", SIGNAL_AT, 0.);
    scene.sync(&mut world, &h, dt)?;
    world.tick_physics(dt);
    for gate in gates {
        assert!(blocked(&world, gate));
        let at = gate.sill + Vec3::X * 1.4 + Y * 0.5;
        h.put_player(who, at.to_array(), 0.);
        h.apply_intent(who, Intent::Interact(gate.id.into()));
        assert!(h.mechanism_open(gate.id));
    }
    scene.sync(&mut world, &h, dt)?;
    assert!(scene.gates.iter().all(|m| m.lift > 0. && m.lift < 1.));
    for _ in 0..68 {
        scene.sync(&mut world, &h, dt)?;
        world.tick_physics(dt);
    }
    assert!(gates.iter().all(|&g| !blocked(&world, g)));
    let snapshot = Publisher::new().snapshot(&h, 0.);
    let mut mirror = Host::from_snapshot(
        crate::dungeon::host_rules(),
        OpenGround,
        "Cinderwick",
        vec![],
        None,
        &snapshot,
        who,
    )
    .unwrap();
    mirror.install_underways(&w).unwrap();
    let mut late = World::new();
    let mut restored = Prepared::prepare(&w, &mut vec![])?.spawn(&mut late, &mut vec![])?;
    restored.sync(&mut late, &mirror, 0.)?;
    late.tick_physics(dt);
    assert!(restored.gates.iter().all(|m| m.lift == 1.));
    assert!(gates.iter().all(|&g| !blocked(&late, g)));
    Ok(())
}
