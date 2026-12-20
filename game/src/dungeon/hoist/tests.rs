use super::*;
use solvane_areas::dungeon::Warren;
const ID: &str = "sunken_forge_of_bel_khaz";
fn setup() -> Shaft {
    let data = crate::game_root().join("../data");
    let w = Warren::load(&data.join("dungeons"), ID).unwrap();
    let look = crate::dungeon::DungeonLooks::load(&data.join("looks/dungeons"), ID).unwrap();
    Shaft::new(&w, &look.hoist.unwrap()).unwrap()
}
#[test]
fn aligned_on_both_runs_and_clear_on_bends() {
    let shaft = setup();
    let d = &shaft.drive;
    for k in 0..CAGES {
        let phase = d.sample(k as f32 * d.period() + d.gate_s + 1.);
        assert_eq!(phase.lift, 1.);
        for level in LEVELS {
            for z in [-R, R] {
                assert_eq!(
                    (0..CAGES)
                        .filter(|i| phase.at(*i).distance(v(0., level, z)) < 0.001)
                        .count(),
                    1
                );
            }
        }
    }
    for i in 0..960 {
        let a = path(i as f32 / 10.);
        let b = path(i as f32 / 10. + PITCH);
        assert!((a.z - b.z).abs() > 4.5 || (a.y - b.y).abs() > 6.);
    }
    assert!(2. * d.period() < 30.);
}
#[test]
#[ignore = "slow: build Veridia and survey the Ironspine excavation"]
fn ironspine() {
    let c = crate::land::game_continent(
        &crate::game_root().join("../data"),
        crate::land::game_area().unwrap(),
        8.,
    )
    .unwrap();
    let w = c.dungeons.iter().find(|w| w.id() == ID).unwrap();
    let issues = w.problems(|x, z| c.height(x, z));
    assert!(issues.is_empty(), "{issues:?}");
    let o = setup().origin;
    for x in -38..=-5 {
        for z in [-1., 0., 1.] {
            for y in [0.7, 2.4] {
                let p = o + v(x as f32, y, z);
                assert!(w.open(p.to_array()) > 0.15, "rock in the approach {p:?}");
            }
        }
    }
    for pair in (-25..3)
        .map(|i| c.height(w.file().site.yard.at[0] + i as f32, o.z))
        .collect::<Vec<_>>()
        .windows(2)
    {
        assert!((pair[0] - pair[1]).abs() < 0.7, "steep approach {pair:?}");
    }
}
fn rider(world: &mut World, p: Vec3) -> EntityId {
    let id = world.spawn_pivot(place(p + Y * 0.06));
    world.add_character(id, Character::default()).unwrap();
    for _ in 0..40 {
        world.tick_physics(1. / 60.);
    }
    id
}
#[test]
#[ignore = "slow: physical rider through a complete circuit of the installed machine"]
fn round_trip() {
    let mut site = setup();
    let mut w = World::new();
    site.draw_now(&mut w).unwrap();
    let r = rider(&mut w, site.origin + path(0.));
    let deck = w.character_platform(r).unwrap();
    let mut peak = 0f32;
    for _ in 0..(CAGES as f32 * site.drive.period() * 60.) as usize {
        site.advance(&mut w, 1. / 60., false).unwrap();
        w.tick_physics(1. / 60.);
        let c = w.character(r).unwrap();
        let delta = c.feet - site.origin - site.drive.sample(site.elapsed).at(0);
        peak = peak.max(delta.length());
        assert!(
            delta.length() < 0.1 && c.grounded && w.character_platform(r) == Some(deck),
            "lost support at {}s {delta:?} {:?}",
            site.elapsed,
            c.feet
        );
    }
    println!("max difference to chain {peak} m");
    site.active.take().unwrap().remove(&mut w);
    assert!(!w.has_body(deck));
}
#[test]
#[ignore = "slow: walk on, hold the gate, descend and walk off"]
fn boarding() {
    let mut site = setup();
    let mut w = World::new();
    site.draw_now(&mut w).unwrap();
    let r = rider(&mut w, site.origin + v(-5., 0., -R));
    for i in 0..1200 {
        let p = w.character(r).unwrap().feet - site.origin;
        let speed = match i {
            90..=134 => 3.,
            500..=553 => 3.,
            1010..=1120 => -3.,
            _ => 0.,
        };
        w.walk(r, v(speed, 0., 0.)).unwrap();
        site.advance(&mut w, 1. / 60., crossing(p)).unwrap();
        w.tick_physics(1. / 60.);
        if i == 490 {
            assert!(
                crossing(p) && site.drive.sample(site.elapsed).lift > 0.99,
                "{p:?} {}",
                site.elapsed
            );
        }
        if i == 690 {
            assert!(w.character_platform(r).is_some(), "{p:?}");
        }
    }
    let p = w.character(r).unwrap().feet - site.origin;
    assert!((p.y + PITCH).abs() < 0.12 && p.x < -4., "{p:?}");
}

#[test]
#[ignore = "slow: cross the workers' stair with the hoist disabled"]
fn dry_route() {
    let mut site = setup();
    site.drive.enabled = false;
    let mut w = World::new();
    site.draw_now(&mut w).unwrap();
    let r = rider(&mut w, site.origin + v(-16., 0., 4.));
    let route = [(-16., 10.), (15., 10.), (15., 14.), (-16., 14.), (-16., 5.)];
    for (x, z) in route
        .into_iter()
        .chain(route.into_iter().rev())
        .chain([(-16., 4.)])
    {
        let target = v(x, 0., z);
        for i in 0..800 {
            let p = w.character(r).unwrap().feet - site.origin;
            let d = target - p.with_y(0.);
            if d.length() < 0.12 {
                break;
            }
            assert!(i < 799, "blocked {p:?} heading for {target:?}");
            w.walk(r, d.normalize() * 3.5).unwrap();
            w.tick_physics(1. / 60.);
        }
        let p = w.character(r).unwrap().feet - site.origin;
        if z == 5. {
            assert!((p.y + PITCH).abs() < 0.15, "{p:?}");
        }
    }
    assert!((w.character(r).unwrap().feet.y - site.origin.y).abs() < 0.15);
}
