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
    let land = Arc::new(land.with_pockets(pockets));
    waters::check_schools(&land).unwrap();
    let site = Site::locate(&land).unwrap();
    let cover = Vec3::from_array(book(&land).unwrap());
    assert!((2.3..2.8).contains(&(site.sea - cover.y)));
    let plan = Plan::prepare(&land, site).unwrap();
    let mut near_wreck = 0;
    let wreck = gardens::wreck().unwrap();
    for batch in plan.rocks.iter().chain(&plan.grass) {
        assert!(!batch.places.is_empty());
        for place in &batch.places {
            let p = place.position;
            assert_eq!(p.y, land.height(p.x, p.z));
            let transform = place.to_matrix();
            for v in &batch.mesh.built().positions {
                let tip = transform.transform_point3(*v);
                assert!((tip.z - cover.z).abs() > 2., "lane blocked at {tip:?}");
                assert!(tip.y < site.sea - 0.35, "breaks the surface at {tip:?}");
            }
            near_wreck += usize::from(solvane_base::flat::dist(p, wreck) < 12.);
            for find in solvane_rules::quests::dives::finds()
                .iter()
                .filter(|f| f.wet)
            {
                assert!(solvane_base::flat::dist(p, find.at) > 1.45, "{}", find.id);
            }
        }
    }
    assert!(near_wreck >= 50);
    let mut world = World::new();
    let mut scene = plan.spawn(&mut world).unwrap();
    scene
        .update(&mut world, Vec3::new(-1740., -2., 3855.), 0.05)
        .unwrap();
    tide::check_beach(&mut world, &land, site).unwrap();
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
    let ground = |p: Vec3| p.y <= land.height(p.x, p.z);
    let sea = land.clone();
    world.set_water_level(Some(WaterLevel::new(move |x, z| sea.water_level(x, z))));
    let through = crate::faults::walk_through(("coast", "coast"), &mut world, &ground, WorldScan::default());
    assert_eq!(through, 0, "things one swims through, printed above");
    for find in solvane_rules::quests::dives::finds().iter().filter(|f| f.kind == "dome") {
        swim_into_the_cabin(&mut world, &land, find);
    }
    let mut school = shoal::stock(site);
    for tick in 0..300 {
        let t = tick as f32 * 0.1;
        let swimmer = site.surface() + Vec3::new(t - 15., -1., 0.);
        for fish in &mut school {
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

/// From open water north of an air dome, along the real bed, in by its door
/// until its handle is in reach of someone without goggles, and out again.
fn swim_into_the_cabin(world: &mut World, land: &Continent, find: &solvane_rules::quests::dives::Find) {
    use solvane_rules::quests::dives;
    let [x, z] = find.at;
    let bed = Vec3::new(x, land.height(x, z), z);
    // The bed itself, in small level plates: this world has no land loaded.
    for i in -6..=6 {
        for j in -18..=6 {
            let (px, pz) = (x + i as f32 * 0.4, z + j as f32 * 0.4);
            let top = land.drawn_height(px, pz);
            world.add_collider_box(Place::new(px, top - 0.25, pz), Vec3::new(0.2, 0.25, 0.2)).unwrap();
        }
    }
    // (Without land a world has a floor at the height of the sea.)
    let physics = engine::physics::PhysicsSettings { ground: engine::physics::PhysicsGround::None, ..world.physics_settings() };
    world.set_physics_settings(physics).unwrap();
    let start = Vec3::new(x, land.drawn_height(x, z - 6.) + 0.3, z - 6.);
    let me = world.spawn_pivot(Place::new(start.x, start.y, start.z));
    world.add_character(me, Character::default().swims()).unwrap();
    let mut swim = |to: Vec3| {
        for _ in 0..360 {
            let v = ((to - world.character(me).unwrap().feet) * 4.).clamp_length_max(2.4);
            world.walk(me, v.with_y(if v.y.abs() < 0.01 { 0.011 } else { v.y })).unwrap();
            world.tick_physics(1. / 60.);
        }
        world.character(me).unwrap().feet
    };
    // Along the bed, and as high over it as the door lets one through.
    for up in [0.1, 0.4] {
        let inside = swim(bed + Vec3::new(0., up, -0.7));
        let handle = bed + Vec3::Y * dives::HANDLE_Y;
        println!("{}: swam to {} of {bed}", find.id, inside - bed);
        assert!(dives::in_dome(inside.to_array(), handle.to_array()), "{}: no air at {}", find.id, inside - bed);
        assert!(inside.distance(handle) < dives::survey_reach(&Default::default()), "{}: out of reach", find.id);
        assert!(swim(start).distance(start) < 0.5, "{}: kept in", find.id);
    }
    world.despawn(me);
}

#[test]
#[ignore = "slow: surveys the coast, builds Veridia and checks the net pier in both directions"]
fn expedition_round_trip() {
    use crate::{
        host::{Host, Motion, OpenGround},
        intent::Intent,
    };
    let data = solvane_base::repo::data();
    let land = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
    let plan = solvane_areas::pockets::PocketPlan::load(data, "veridia", &land).unwrap();
    let land = land.with_pockets(Arc::new(plan));
    let route = Expedition::survey(&land).unwrap();
    assert_eq!(route.0.len(), solvane_rules::quests::dives::finds().len());
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Veridia", vec![]);
    let w = land
        .dungeons
        .iter()
        .find(|w| w.id() == crate::dungeon::underways::ID)
        .unwrap();
    h.install_underways(w).unwrap();
    route.install(&mut h).unwrap();
    let me = h.join("Ada", [0.; 3], 0.);
    let at = |id: &str| route.0.iter().find(|m| m.find.id == id).unwrap().bed;
    for m in &route.0 {
        let p = m.bed;
        let slope = land.slope(p.x, p.z);
        println!("{} {p:?} slope {slope:.2}", m.find.id);
        if m.find.wet {
            assert!(
                land.water_level(p.x, p.z)
                    .is_some_and(|sea| sea - p.y > 2.65),
                "{}",
                m.find.id
            );
        } else if m.find.id != "coast/return" {
            assert!(p.y >= 0. && slope < 0.7, "{}", m.find.id);
        }
    }
    let light = at("coast/light");
    assert!(light.y < at("coast/rim").y - 12.);
    let pier = at("coast/return");
    for y in [0.55, 1.1, 1.7] {
        assert!(w.open((pier + Vec3::Y * y).to_array()) > 0.3);
    }
    for _ in 0..2 {
        let feet = (at("coast/hatch") + Vec3::Y * 0.25).to_array();
        h.put_player(me, feet, 0.);
        h.report_motion(
            me,
            Motion {
                feet,
                swimming: true,
                under: true,
                ..Motion::default()
            },
        );
        assert_eq!(h.near_mechanism(me), Some("coast/hatch"));
        h.apply_intent(me, Intent::Interact("coast/hatch".into()));
        // On the rim of the siphon's neck, not inside it.
        let feet = Vec3::from_array(h.player(me).unwrap().feet);
        assert!((feet - pier - Vec3::Y * quarter::HATCH_TOP).length() < 0.1, "{feet}");
        assert_eq!(h.near_mechanism(me), Some("coast/return"));
        h.apply_intent(me, Intent::Interact("coast/return".into()));
        assert_eq!(
            h.player(me).unwrap().feet,
            at("coast/hatch").with_y(0.).to_array()
        );
    }
}

#[test]
fn the_reef_keeps_warm_colours_up_close_and_fades_to_blue_in_the_distance() {
    // At arm's length under the surface and for the first 10 m of a
    // swim-through. Engine attenuates both incident and reflected light.
    let looks =
        crate::look::LightFile::load(&solvane_base::repo::data().join("looks/light.json")).unwrap();
    for coast in [
        "cinderwick_the_brass_quays",
        "solkara_the_ember_terraces",
        "the_emerald_reef_sea_cliffs",
    ] {
        let w = &looks.water[coast];
        let pass = |channel: usize, path: f32| {
            (-(w.absorption[channel] + w.scatter[channel]) * path).exp()
        };
        assert!(pass(0, 3.) > 0.75 && pass(0, 10.) > 0.45, "{coast}");
        assert!(
            pass(0, 30.) < pass(2, 30.) && pass(2, 30.) < 0.35,
            "{coast}"
        );
        assert!(w.scatter[2] > w.scatter[0] && w.caustics > 1., "{coast}");
    }
    assert!(looks.water["duskhollow_fen"].absorption[0] > 1.);
}

#[test]
#[ignore = "slow: samples the skinned marine creatures in their clips"]
fn tide_pool_poses() -> EngineResult<()> {
    let dir = crate::game_root();
    for (root, file, clips) in [
        (
            crate::bodies::assets(&dir),
            "wildmesh3d/crab.glb",
            ["Idle", "Strafe", "Walk"],
        ),
        (
            dir.join("assets/creatures"),
            "creature_reef_octopus.glb",
            ["Idle", "Walk", "Jet"],
        ),
    ] {
        let model = crate::character::load_model(root.join(file), &root)?;
        for name in clips {
            let clip = model.clips.iter().position(|c| c.name == name).unwrap();
            let duration = model.clips[clip].duration;
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for k in 0..8 {
                let pose =
                    engine::anim::sample_joint_matrices(&model, clip, duration * k as f32 / 8.);
                for mesh in &model.meshes {
                    for (i, p) in mesh.positions.iter().enumerate() {
                        let mut q = Vec3::ZERO;
                        for b in 0..4 {
                            let w = mesh.weights[i][b];
                            if w > 0. {
                                q += pose[mesh.joints[i][b] as usize].transform_point3(*p) * w;
                            }
                        }
                        assert!(q.is_finite());
                        lo = lo.min(q);
                        hi = hi.max(q);
                    }
                }
            }
            assert!(
                duration > 0. && lo.y > -0.035 && hi.y < 0.63,
                "{file} {name} {lo:?} {hi:?}"
            );
            assert!(lo.y < 0.05 && hi.y > 0.28);
            if name == "Jet" {
                assert!(hi.x - lo.x < 0.49, "too wide for the jar");
            }
        }
    }
    Ok(())
}
