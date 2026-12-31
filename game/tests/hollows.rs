use solvane_base::flat;
use solvane_game::{land, life_camps};

#[test]
#[ignore = "slow: survey candidate sites over the full continent"]
fn survey_hollows() {
    let data = land::areas_dir().parent().unwrap().to_owned();
    let land = land::continent(&data, "veridia", Some(land::game_area().unwrap()), 8.).unwrap();
    let keep = life_camps::story_keep_outs(&data, "veridia").unwrap();
    let sites =
        solvane_areas::dungeon::survey(&data.join("world/veridia/hollows.json"), &land, &keep)
            .unwrap();
    for w in sites {
        let [x, y, z] = w.file().site.yard.at;
        println!(
            "ANCHOR {} {x} {z} {} {y} {}",
            w.id(),
            w.hollow().unwrap().yaw_deg,
            w.file().pieces.len()
        );
    }
}

#[test]
#[ignore = "slow: samples the full starter terrain and every carved passage"]
fn starter_hollows_are_accessible_on_the_live_land() {
    use solvane_areas::dungeon::PieceKind;
    let data = land::areas_dir().parent().unwrap().to_owned();
    let map = land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap();
    let keep = life_camps::story_keep_outs(&data, "veridia").unwrap();
    let rules = solvane_rules::test_rules();
    let mut looks =
        solvane_game::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
    solvane_game::humanoids::HumanoidSpec::load(&data)
        .unwrap()
        .register(&mut looks);
    let book =
        solvane_game::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let mut themes = std::collections::BTreeSet::new();
    let mut bad = vec![];
    for w in &map.dungeons {
        let Some(h) = w.hollow() else { continue };
        themes.insert(&h.theme);
        let camps = book.dungeon_camps(w, &rules, &looks).unwrap();
        assert!((2..=12).contains(&camps.len()), "{}: {} camps", w.id(), camps.len());
        // One rare guest at most: a reworked cave has its master at home for good.
        assert!(camps.iter().filter(|c| !c.named.is_empty()).count() <= 1, "{}", w.id());
        for camp in &camps {
            for m in &camp.mobs {
                let x = camp.at[0] + m.at[0];
                let z = camp.at[1] + m.at[1];
                let y = camp.y.unwrap();
                let feet = solvane_game::dungeon::camp_floor(&map, x, z, y).unwrap();
                assert!((feet - y).abs() < 0.5 && w.open([x, feet + 2., z]) > 0.0);
            }
        }
        let opts = solvane_game::dungeon::DungeonLooks::for_warren(&data.join("looks/dungeons"), w)
            .unwrap();
        let [x, y, z] = w.file().site.yard.at;
        println!(
            "{} {x},{y},{z} {} props {}",
            w.id(),
            h.yaw_deg,
            opts.dressing.places.len()
        );
        let faults = w.problems(|x, z| map.height(x, z));
        if !faults.is_empty() {
            bad.push(format!("{} {faults:?}", w.id()));
        }
        for mouth in w.mouths() {
            let ([x, _, z], [s, c]) = (mouth.at, mouth.axis);
            let mut last = None;
            for i in -28..=4 {
                let (a, b) = (x + i as f32 * s, z + i as f32 * c);
                let floor = map.height(a, b);
                assert!(map.water_level(a, b).is_none());
                if let Some(prev) = last {
                    let diff: f32 = floor - prev;
                    assert!(diff.abs() < 0.58, "{} at {i} approach step {diff}", mouth.id);
                }
                last = Some(floor);
            }
        }
        for d in &w.file().pieces {
            let PieceKind::Tunnel { points, .. } = &d.kind else {
                continue;
            };
            let mut last_floor: Option<f32> = None;
            for link in points.windows(2) {
                for i in 0..=50 {
                    let [a, b, c] = std::array::from_fn(|j| {
                        link[0][j] + (link[1][j] - link[0][j]) * i as f32 / 50.
                    });
                    assert!(
                        w.open([a, b + 1.5, c]) > 0. && w.open([a, b + 3., c]) > 0.,
                        "{} {} blocked {i}",
                        w.id(),
                        d.id
                    );
                    let floor = w
                        .floor_below([a, b + 1.5, c], 6.)
                        .expect("support under passage");
                    // A window high over a room is a drop one jumps down, and has no step. Nor has
                    // the end of a slip under the water it runs into.
                    let wet = w.file().pools.iter().any(|p| b < p.level && flat::dist([a, c], p.at) < p.radius_m + 20.);
                    if b - floor > if wet { 0.4 } else { 2. } {
                        last_floor = None;
                        continue;
                    }
                    assert!(
                        (floor - b).abs() < 0.45,
                        "{} {} floor at {i} is {} instead of {}",
                        w.id(),
                        d.id,
                        floor,
                        b
                    );
                    if let Some(y) = last_floor {
                        assert!(
                            (floor - y).abs() < 0.52,
                            "{} {} step at {i}: {y} to {floor}",
                            w.id(),
                            d.id
                        );
                    }
                    last_floor = Some(floor);
                    // A passage cut under the level of a pool of the file is meant to be swum.
                    let swum = w.file().pools.iter().any(|p| b < p.level && flat::dist([a, c], p.at) < p.radius_m + 20.);
                    assert!(
                        swum || map.water_level(a, c).is_none(),
                        "{} wet tunnel {}",
                        w.id(),
                        d.id
                    );
                    assert!(
                        keep.iter().all(|p| flat::dist([a, c], p.at) > p.radius_m),
                        "story conflict {}",
                        w.id()
                    );
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert_eq!(themes.len(), 4);
}
