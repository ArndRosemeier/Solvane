use super::*;

#[test]
fn swimmers_split_the_school_then_it_reforms() {
    let site = Site {
        bed: Vec3::new(0., -3., 0.),
        sea: 0.,
    };
    let mut school = shoal::stock(site);
    let far = Vec3::X * 100.;
    for f in &mut school[..4] {
        let (pose, initial) = f.swim(0., 0.04, far);
        let (again, startled) = f.swim(0., 0.04, initial.position);
        assert_eq!(pose, again);
        assert!(initial.position.distance(startled.position) > 0.3);
        for _ in 0..100 {
            f.swim(0., 0.04, far);
        }
        assert!(initial.position.distance(f.swim(0., 0.04, far).1.position) < 0.001);
    }
}

#[test]
fn book_and_shell_have_no_flickering_faces() {
    engine::zfight::ZFightCheck::new()
        .with("contract", &contract::model().unwrap())
        .run()
        .assert_clean();
}

#[test]
#[ignore = "slow: builds Veridia, swims a full circuit and scans the instanced reef"]
fn salvage_beach_dive() {
    use solvane_areas::pockets::PocketPlan;
    let data = solvane_base::repo::data();
    let land = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
    let pockets = Arc::new(PocketPlan::load(data, "veridia", &land).unwrap());
    let land = land.with_pockets(pockets);
    let site = Site::locate(&land).unwrap();
    let cover = Vec3::from_array(book(&land).unwrap());
    assert!((2.3..2.8).contains(&(site.sea - cover.y)));
    let plan = Plan::prepare(&land, site).unwrap();
    for batch in plan.rocks.iter().chain(&plan.grass) {
        assert!(!batch.places.is_empty());
        for place in &batch.places {
            let p = place.position;
            assert_eq!(p.y, land.height(p.x, p.z));
            assert!((p.z - cover.z).abs() > 2.);
            assert!(p.y + place.scale * 0.85 < site.sea);
        }
    }
    let mut world = World::new();
    let mut scene = plan.spawn(&mut world).unwrap();
    scene.update(&mut world, cover, 0.05).unwrap();
    let report = world.find_z_fighting_with(&WorldScan {
        skip_under_terrain: false,
        ..WorldScan::default()
    });
    println!("{} triangles over the reef at {cover:?}", report.triangles);
    assert!(
        report.triangles > 80_000 && report.notes.is_empty(),
        "{:?}",
        report.notes
    );
    report.assert_clean();
    for tick in 0..300 {
        let t = tick as f32 * 0.1;
        let swimmer = site.surface() + Vec3::new(t - 15., -1., 0.);
        for fish in &mut scene.fish {
            let (_, place) = fish.swim(t, 0.1, swimmer);
            let p = place.position;
            let clearance = place.scale * 0.35;
            assert!(
                p.y + clearance < site.sea && p.y - clearance > land.height(p.x, p.z),
                "{p:?}"
            );
        }
    }
}
