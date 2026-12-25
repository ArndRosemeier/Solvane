//! Survey the authored mounds before installing a walk-in dungeon.
//! The baseline excludes the proposed cut, including on later reruns.
use solvane_areas::{
    dungeon::{build_single_attempt, DelveArchetype, DelveSpec},
    places::{story_parts, HabitatPocketPlan, PocketKinds},
    pockets::PocketPlan,
};
use solvane_base::flat;
use solvane_game::{land, life_camps};
use std::sync::Arc;

#[test]
#[ignore = "slow: compare all three Barrow entrances on uncut Veridia"]
fn survey_barrow_mounds() {
    let data = land::areas_dir().parent().unwrap().to_owned();
    let base = land::continent(&data, "veridia", Some(land::game_area().unwrap()), 8.).unwrap();
    let pockets = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());
    let field = &pockets
        .pockets
        .iter()
        .find(|p| p.spec.id == "mariners_barrow_field")
        .unwrap()
        .spec;
    let mut land = base.with_pockets(pockets.clone());
    let kinds = PocketKinds::load(&data).unwrap();
    let parts = story_parts(&land, &kinds).unwrap();
    let others = life_camps::story_keep_outs(&data, "veridia").unwrap();
    let mounds: Vec<_> = parts
        .iter()
        .filter(|p| p.kind == "barrow" && p.id.starts_with(&field.id))
        .collect();
    assert_eq!(mounds.len(), 3);
    for m in mounds {
        let dx = m.at[0] - field.at[0];
        let dz = m.at[1] - field.at[1];
        let yaw = dx.atan2(dz);
        let (s, c) = yaw.sin_cos();
        // Compare a cut near the crown with openings at the base of the mound.
        for inset in [5., 10., 14., 0.] {
            let at = [m.at[0] - s * inset, m.at[1] - c * inset];
            let spec = DelveSpec {
                id: "survey".into(),
                name: "Survey".into(),
                region: m.region.clone(),
                town: "valenport".into(),
                theme: "cistern".into(),
                lining: None,
                build: Default::default(),
                // A stand-in for the shared walk-in yard and brow profile only.
                archetype: DelveArchetype::Cistern,
                levels: [6, 9],
                seed: 61302,
                at,
                yaw_deg: yaw.to_degrees().rem_euclid(360.),
            };
            let ground = land.height(at[0], at[1]);
            let cut = build_single_attempt(&spec, ground, spec.seed, 0).unwrap();
            let yard = cut.file().site.yard.at[1];
            land = land.with_dungeons(vec![Arc::new(cut)]);
            let habitat = HabitatPocketPlan::compile(&land, &parts, &kinds, &[]);
            land = land.with_habitat_pockets(Arc::new(habitat));
            let xz = |u: f32, v: f32| [at[0] + u * c + v * s, at[1] + v * c - u * s];
            let mut wet = 0;
            let mut road = 0;
            let mut other = f32::INFINITY;
            let mut cover = f32::INFINITY;
            let mut center = f32::INFINITY;
            for v in (-25..=145).step_by(2) {
                let half: i32 = if v < 45 { 8 } else { 55 };
                for u in (-half..=half).step_by(2) {
                    let [x, z] = xz(u as f32, v as f32);
                    wet += usize::from(land.water_level(x, z).is_some());
                    if v <= 25
                        && land
                            .road_at(x, z)
                            .is_some_and(|r| r.distance < 0.5 * r.width_m + 2.)
                    {
                        road += 1;
                    }
                    for p in &others {
                        if p.id != field.id {
                            other = other.min(flat::dist([x, z], p.at) - p.radius_m);
                        }
                    }
                    if v >= 45 {
                        // Surface relative to yard. Subtract the designed roof elevation for cover.
                        let rise = land.height(x, z) - yard;
                        cover = cover.min(rise);
                        if u.abs() <= 22 {
                            center = center.min(rise);
                        }
                    }
                }
            }
            let h = |v: i32| {
                let [x, z] = xz(0., v as f32);
                land.height(x, z)
            };
            let step = (-24..=4)
                .map(|v| (h(v) - h(v - 1)).abs())
                .fold(0., f32::max);
            println!("{} inset={inset} at={at:.2?} yaw={:.2} yard={yard:.2} step={step:.2} rise0={:.2} rise4={:.2} min_surface_above_yard={cover:.2} central={center:.2} wet={wet} road={road} other={other:.1} region={}",m.id,spec.yaw_deg,h(0)-yard,h(4)-yard,m.region);
            land.habitat_pockets = None;
            land.dungeons.clear();
        }
    }
}

#[test]
#[ignore = "slow: walk the cut Barrow on Veridia with authored habitat and dressing"]
fn barrow_on_live_land() {
    use solvane_areas::dungeon::{validate_geometry, LightKind, PieceKind};
    use solvane_game::{
        dungeon,
        encounters::{CreatureLooks, EncountersFile},
    };

    let data = land::areas_dir().parent().unwrap().to_owned();
    let base = land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap();
    let pockets = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());
    // Story mounds normally add height *after* the dungeon cut. Exercise that
    // order here. Random habitat and pads are excluded at walk-in dungeons.
    let unshaped = base.with_pockets(pockets.clone());
    let kinds = PocketKinds::load(&data).unwrap();
    let parts = story_parts(&unshaped, &kinds).unwrap();
    let habitat = HabitatPocketPlan::compile(&unshaped, &parts, &kinds, &[]);
    let map = unshaped.with_habitat_pockets(Arc::new(habitat));
    let w = map
        .dungeons
        .iter()
        .find(|w| w.id() == "old_mariners_barrow_delve")
        .unwrap();
    let plan = w.delve().unwrap();
    let [x, y, z] = w.file().site.yard.at;
    let [s, c] = flat::toward(plan.yaw_deg);
    println!("BARROW yard={x:.2},{y:.2},{z:.2} yaw={:.2}", plan.yaw_deg);
    for r in &plan.rooms {
        println!("ROOM {} {:.2?}", r.piece_id, r.center);
    }
    for f in &plan.fixtures {
        println!(
            "FIXTURE {} {:.2?} yaw={:.2} {:?}",
            f.id, f.at, f.yaw_deg, f.kind
        );
    }

    let field = &pockets
        .pockets
        .iter()
        .find(|p| p.spec.id == "mariners_barrow_field")
        .unwrap()
        .spec;
    assert!(field.discoverable && field.lore.is_some());
    let belongs = |kind: &str| {
        parts
            .iter()
            .filter(|p| p.id.starts_with(&field.id) && p.kind == kind)
            .count()
    };
    assert_eq!(belongs("barrow"), 2, "one mound must give way to the cut");
    assert_eq!(belongs("cairn"), 1);
    let [cx, cz] = field.at;
    assert_eq!(w.site_floor(cx, cz), 0., "apron reached cairn");
    let keep = life_camps::story_keep_outs(&data, "veridia").unwrap();
    // `h`: where one walks. A pond on the land lies on thick rock over a passage
    // and reaches nobody in it (Engine: `a_pond_overhead_does_not_flood_a_cave_below`).
    let dry = |a: f32, h: f32, b: f32| {
        let land = map.height(a, b);
        let level = map.water_level(a, b).filter(|_| land < h + 8.);
        assert!(
            level.is_none(),
            "water at {a},{h},{b}: level {level:?}, land {land}"
        );
        for p in &keep {
            if p.id != field.id {
                assert!(
                    flat::dist([a, b], p.at) > p.radius_m,
                    "conflict with {} at {a},{b}",
                    p.id
                );
            }
        }
    };
    let faults = validate_geometry(w, plan, |a, b| map.height(a, b));
    assert!(faults.is_empty(), "{faults:?}");
    let mut previous: Option<f32> = None;
    for v in -28..=4 {
        let a = x + s * v as f32;
        let b = z + c * v as f32;
        let h = map.height(a, b);
        dry(a, h, b);
        if let Some(old) = previous {
            assert!((h - old).abs() < 0.58, "surface step at {v}: {old} -> {h}");
        }
        if v >= 3 {
            let floor = w.dry_floor_below([a, y + 1.5, b], 5.).unwrap();
            assert!(
                (h - floor).abs() < 0.45,
                "surface misses tunnel at {v}: {h} vs {floor}"
            );
        }
        previous = Some(h);
    }

    // Sample the rock floor in both branches, the mouth, the climb to the
    // ship and the shortcut. Deliberately test the two sides of each bend.
    let solids = plan.structural_boxes();
    for piece in &w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &piece.kind else {
            continue;
        };
        let mut last: Option<f32> = None;
        for span in points.windows(2) {
            let n = (flat::dist(span[0], span[1]) * 2.).ceil() as u32;
            assert!(n > 0);
            for i in 0..=n {
                let [a, h, b] = std::array::from_fn(|k| {
                    span[0][k] + (span[1][k] - span[0][k]) * i as f32 / n as f32
                });
                dry(a, h, b);
                let p = [a, h + 1.5, b];
                assert!(
                    w.open([a, h + 3., b]) > 0. && w.open(p) > 0.,
                    "low roof {} {p:?}",
                    piece.id
                );
                assert!(
                    !solids.iter().any(|q| q.contains(p, 0.35)),
                    "blocked {} {p:?}",
                    piece.id
                );
                let feet = w
                    .dry_floor_below(p, 5.)
                    .unwrap_or_else(|| panic!("no floor {} {p:?}", piece.id));
                assert!(
                    (feet - h).abs() < 0.45,
                    "{} {p:?} expected {h} actual {feet}",
                    piece.id
                );
                if let Some(old) = last {
                    assert!(
                        (feet - old).abs() < 0.52,
                        "{} step at {p:?}: {old} -> {feet}",
                        piece.id
                    );
                }
                last = Some(feet);
            }
        }
    }
    let [stair] = plan.stairs.as_slice() else {
        panic!("missing boarding flight")
    };
    let (_, _, steps) = dungeon::delves::stair_world_solids(stair, 2201).unwrap();
    assert_eq!(steps.len(), stair.steps as usize);
    for (place, half) in steps {
        let [a, h, b] = place.position.to_array();
        let top = h + half.y;
        let floor = w
            .dry_floor_below([a, top + 1.5, b], 4.)
            .expect("no rock under tread");
        assert!(
            (floor - top).abs() < 0.45,
            "unsupported tread at {a},{b}: {floor} vs {top}"
        );
    }
    let rules = solvane_rules::test_rules();
    let mut looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
    solvane_game::humanoids::HumanoidSpec::load(&data)
        .unwrap()
        .register(&mut looks);
    let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
    let camps = book.dungeon_camps(w, &rules, &looks).unwrap();
    assert!(camps
        .iter()
        .any(|c| c.mobs.iter().any(|m| m.creature == "bosun_haldrick")));
    for camp in &camps {
        let stand = |[u, v]: [f32; 2], h: f32| {
            let a = camp.at[0] + u;
            let b = camp.at[1] + v;
            let feet = dungeon::camp_floor(&map, a, b, h).unwrap();
            assert!(
                (feet - h).abs() < 0.5 && w.open([a, feet + 2., b]) > 0.,
                "{} unsupported at {a},{b}",
                camp.id
            );
        };
        for mob in &camp.mobs {
            stand(mob.at, camp.y.unwrap());
        }
        if let Some(patrol) = &camp.patrol {
            for (&at, &h) in patrol.route.iter().zip(patrol.floors.as_ref().unwrap()) {
                stand(at, h);
            }
        }
    }
    let props = dungeon::DungeonLooks::for_warren(&data.join("looks/dungeons"), w).unwrap();
    let mut torches = 0;
    for light in w
        .light_spots()
        .into_iter()
        .filter(|l| l.kind == LightKind::Torch)
    {
        let floor = w.dry_floor_below(light.at, 4.).expect("unsupported torch");
        assert!((light.foot()[1] - floor).abs() < 0.002, "{light:?}");
        torches += 1;
    }
    assert!(torches > 0);
    println!(
        "BARROW {} camps, {torches} torches, {} props",
        camps.len(),
        props.dressing.places.len()
    );
}
