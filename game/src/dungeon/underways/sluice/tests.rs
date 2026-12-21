use super::*;
use crate::{
    host::{OpenGround, Publisher},
    intent::Intent,
};

fn chamber() -> (Warren, Site, Host) {
    let w = Warren::new(
        serde_json::from_str(include_str!(
            "../../../../../data/world/veridia/underways.json"
        ))
        .unwrap(),
    )
    .unwrap();
    let site = Site::locate(&w).unwrap();
    let mut host = Host::new(
        crate::dungeon::host_rules(),
        OpenGround,
        "Cinderwick",
        vec![],
    );
    install(&mut host, &w).unwrap();
    (w, site, host)
}

fn approach(s: Site) -> Vec3 {
    let (a, b) = s.yaw.to_radians().sin_cos();
    Vec3::new(a, 0., b)
}

#[test]
fn shared_valve_unlocks_the_low_route_once() {
    let (w, s, mut h) = chamber();
    assert_eq!(w.water_level(s.float.x, s.float.z), Some(s.float.y));
    let shore = s.wheel - Z * 1.4;
    let floor = w.dry_floor_below(shore.to_array(), 2.).unwrap();
    let operator = h.join("Wick", shore.with_y(floor).to_array(), 0.);
    let at = s.sill + Y * 0.45 + approach(s) * 1.4;
    let scout = h.join("Rill", at.to_array(), 0.);
    assert_eq!(
        h.mechanism_at(operator, s.wheel.to_array()),
        Some((VALVE, true))
    );
    assert_eq!(
        h.mechanism_hint(scout),
        Some("Opened by the brass sluice valve")
    );
    h.apply_intent(scout, Intent::Interact(VALVE.into()));
    h.apply_intent(scout, Intent::Interact(GRILLE.into()));
    assert!(!h.mechanism_open(VALVE) && !h.mechanism_open(GRILLE));
    h.apply_intent(operator, Intent::Interact(VALVE.into()));
    assert_eq!(h.mechanism_hint(scout), Some("Unlock door"));
    h.apply_intent(scout, Intent::Interact(GRILLE.into()));
    h.apply_intent(operator, Intent::Interact(VALVE.into()));
    assert_eq!(h.opened_fixtures(), [VALVE, GRILLE]);
}

#[test]
fn the_high_walk_always_has_a_return_release() {
    let (w, s, mut h) = chamber();
    let bypass = w
        .file()
        .pieces
        .iter()
        .find(|p| p.id == "maintenance")
        .unwrap();
    let PieceKind::Tunnel { points, .. } = &bypass.kind else {
        panic!()
    };
    for pair in points.windows(2) {
        for n in 0..=10 {
            let at = Vec3::from_array(pair[0]).lerp(Vec3::from_array(pair[1]), n as f32 * 0.1);
            assert!(at.distance(s.sill) > s.half.x + 1.);
            assert!(w.dry_floor_below((at + Y).to_array(), 2.).is_some());
        }
    }
    let at = s.sill + Y * 0.45 - approach(s) * 1.4;
    let walker = h.join("Rill", at.to_array(), 0.);
    h.apply_intent(walker, Intent::Interact(GRILLE.into()));
    assert_eq!(h.opened_fixtures(), [GRILLE]);
}

#[test]
#[ignore = "prepares weathered metal textures and simulates physical collision"]
fn the_moving_grille_and_its_body_clear_together() -> EngineResult<()> {
    let (w, s, mut h) = chamber();
    let mut world = World::new();
    let mut entities = vec![];
    let mut gate = Prepared::prepare(&w)?
        .unwrap()
        .spawn(&mut world, &mut entities)?;
    let normal = approach(s);
    let at = s.sill + Y * 0.45 + normal * 1.4;
    let walker = h.join("Rill", at.to_array(), 0.);
    let operator = h.join("Wick", (s.wheel - Z - Y).to_array(), 0.);
    let blocked = |world: &World| world.cast_ray(at + Y, -normal, 3.).is_some();
    let dt = 1. / 60.;
    gate.sync(&mut world, &h, dt)?;
    world.tick_physics(dt);
    assert!(blocked(&world));
    h.apply_intent(operator, Intent::Interact(VALVE.into()));
    gate.sync(&mut world, &h, dt)?;
    assert!(gate.turn > 0. && gate.lift == 0.);
    h.apply_intent(walker, Intent::Interact(GRILLE.into()));
    gate.sync(&mut world, &h, dt)?;
    assert!(gate.lift > 0. && gate.lift < 1.);
    for _ in 0..60 {
        gate.sync(&mut world, &h, dt)?;
        world.tick_physics(dt);
    }
    assert_eq!(gate.lift, 1.);
    assert!(!blocked(&world));
    assert!(world.world_transform(gate.float)?.w_axis.y > s.float.y + 1.);
    let snapshot = Publisher::new().snapshot(&h, 0.);
    let mut mirror = Host::from_snapshot(
        crate::dungeon::host_rules(),
        OpenGround,
        "Cinderwick",
        vec![],
        None,
        &snapshot,
        walker,
    )
    .unwrap();
    install(&mut mirror, &w).unwrap();
    let mut late = World::new();
    let mut restored = Prepared::prepare(&w)?
        .unwrap()
        .spawn(&mut late, &mut vec![])?;
    restored.sync(&mut late, &mirror, 0.)?;
    assert_eq!((restored.turn, restored.lift), (1., 1.));
    late.tick_physics(dt);
    assert!(!blocked(&late));
    Ok(())
}
