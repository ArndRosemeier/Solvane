use super::*;

fn tunnel(seed: u64) -> Site {
    Site {
        water: Water {
            bed: Vec3::ZERO,
            level: 10.,
            sea: true,
        },
        seed,
        form: Some(Form::Channel),
        yaw: 0.,
    }
}

/// The tunnel as a swimmer meets it: its body and the blocks along its walls.
fn build(world: &mut World, seed: u64) -> EngineResult<()> {
    let (rocks, blocks) = tunnel(seed).lay()?;
    let solid = formations::body(&rocks, Place::default())?.expect("a tunnel has a body");
    let reef = world.spawn(Mesh::new());
    world.add_body(reef, Body::fixed().shape(BodyShape::Solid(solid)))?;
    let Footing::Body(block) = body::grown(&rock::ledge(1)?, 1) else { panic!("no body") };
    world.add_solids(blocks.iter().flat_map(|at| body::solids(&block, at)).collect())?;
    Ok(())
}

/// A table is a model stretched to its size: never so far that its texture
/// smears, and always with its foot well under the sand.
#[test]
fn a_rock_of_the_sea_is_stretched_little_and_stands_in_the_sand() {
    let mut rng = Rng::new(5);
    let mut rock = |wide: f32, height: f32| {
        let bed = Place { stretch: Vec3::new(wide, 1., wide), ..Place::default() };
        let s = formations::table(&mut vec![], bed, &mut rng, height).place.stretch;
        assert!(rock::FOOT_M * s.y > 1.3, "{height} m tall ends {} m under the sand", rock::FOOT_M * s.y);
        assert!(s.min_element() > 0.55 && s.max_element() < 1.6, "{wide} {height}: {s}");
    };
    for i in 0..40 {
        rock(1., 1.3 + i as f32 * 0.0625);
    }
    for (shoulder, height) in (0..8).flat_map(|seed| tunnel(seed).shoulders()) {
        rock(shoulder.stretch.x, height);
    }
}

/// The game finds the models of `formations` by name and variant.
#[test]
#[ignore = "slow: makes every shape of the sea's rock"]
fn every_rock_of_the_sea_has_its_model() -> EngineResult<()> {
    let mut models = vec![];
    formations::prepare(&mut models)?;
    for seed in 0..60 {
        for rock in tunnel(seed).lay()?.0 {
            let (_, _, variants) = models.iter().find(|(k, ..)| k == rock.kind).expect("a model");
            assert!((rock.variant as usize) < variants.len(), "{rock:?}");
        }
    }
    Ok(())
}

#[test]
fn the_swim_lane_has_a_floor_ceiling_and_second_floor() -> EngineResult<()> {
    let mut world = World::new();
    build(&mut world, 868)?;
    world.tick_physics(1. / 60.);
    let at = Vec3::Y * 2.5;
    let floor = world.cast_ray(at, -Vec3::Y, 10.).unwrap().point.y;
    let ceiling = world.cast_ray(at, Vec3::Y, 10.).unwrap().point.y;
    let top = world
        .cast_ray(Vec3::Y * 10., -Vec3::Y, 10.)
        .unwrap()
        .point
        .y;
    assert!(floor > 0. && ceiling - floor > 3.4 && top - ceiling > 1.);
    assert!(world
        .cast_sphere(at - Vec3::Z * 10., Vec3::Z, 0.94, 20.)
        .is_none());
    assert!(world.cast_ray(at, Vec3::X, 5.).is_some());
    Ok(())
}

#[test]
#[ignore = "slow: runs the swimming controller through multiple physical reefs in both directions"]
fn swim_through_then_cross_the_roof() -> EngineResult<()> {
    for seed in [2, 3, 7, 9, 38, 421] {
        let mut world = World::new();
        world.set_water_level(Some(WaterLevel::new(|_, _| Some(10.))));
        build(&mut world, seed)?;
        let me = world.spawn(Mesh::new());
        world.set_place(me, Place::new(0., 1.61, -9.))?;
        world.add_character(me, Character::default().swims())?;
        for (height, goal) in [(1.61, 9.), (1.61, -9.), (7., -9.), (7., 9.)] {
            for _ in 0..440 {
                let p = world.character(me).unwrap().feet;
                let dy = height - p.y;
                let dz: f32 = goal - p.z;
                let vertical = if dy.abs() < 0.01 {
                    0.011
                } else {
                    (dy * 4.).clamp(-3., 3.)
                };
                world.walk(me, Vec3::new(0., vertical, (dz * 4.).clamp(-4., 4.)))?;
                world.tick_physics(1. / 60.);
                if dz.abs() < 0.1 && dy.abs() < 0.06 {
                    break;
                }
            }
            let state = world.character(me).unwrap();
            assert!(
                state.swimming && state.feet.distance(Vec3::new(0., height, goal)) < 0.24,
                "seed {seed}, target {height} {goal}, stopped at {:?}",
                state.feet
            );
        }
    }
    Ok(())
}

#[test]
fn corals_and_rock_are_closed_and_clear_of_flicker() -> EngineResult<()> {
    let mut mesa = Mesh::new();
    rock::shelf(&mut mesa, &mut vec![], Place::default(), &mut Rng::new(71), 2.3)?;
    let mut pipe = Mesh::new();
    rock::channel(&mut pipe, &mut vec![], Place::default(), &mut Rng::new(2), true)?;
    for model in [mesa, rock::ledge(1)?, pipe, reef::plates(1)?, reef::plates(2)?] {
        let built = model.build();
        assert!(built.positions.iter().all(|p| p.is_finite()));
        let mut edges = std::collections::HashMap::with_capacity(built.indices.len());
        for tri in built.indices.chunks_exact(3) {
            for i in 0..3 {
                let a = built.positions[tri[i] as usize]
                    .to_array()
                    .map(f32::to_bits);
                let b = built.positions[tri[(i + 1) % 3] as usize]
                    .to_array()
                    .map(f32::to_bits);
                *edges.entry((a, b)).or_insert(0) += 1;
            }
        }
        for (&(a, b), &n) in &edges {
            assert_eq!(n, 1);
            assert_eq!(edges.get(&(b, a)), Some(&1));
        }
        engine::zfight::ZFightCheck::new()
            .with("reef", &model)
            .run()
            .assert_clean();
    }
    Ok(())
}

#[test]
#[ignore = "slow: samples the real coastline, freshwater and dive sites across Veridia"]
fn reef_survey() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let c = crate::land::game_continent(data, crate::land::game_area()?, 8.)?;
    let pockets = solvane_areas::pockets::PocketPlan::load(data, "veridia", &c).unwrap();
    let c = c.with_pockets(std::sync::Arc::new(pockets));
    let [x0, z0, x1, z1] = c.map.bounds;
    let mut sea = [0; 4];
    let mut fresh = [0; 4];
    let mut quarters = [false; 4];
    let mut examples = vec![];
    let mut near: Option<Site> = None;
    let mut schools = [0; 2];
    let start = crate::shallows::book(&c).unwrap();
    let distance = |s: Site| flat::dist(s.water.bed, start);
    for i in ((x0 / CELL) as i64..(x1 / CELL) as i64).step_by(4) {
        for j in ((z0 / CELL) as i64..(z1 / CELL) as i64).step_by(4) {
            if let Some((_, w)) = nursery(&c, i, j) {
                schools[usize::from(w.sea)] += 1;
            }
            let (seed, p) = anchor(c.map.seed, i, j);
            let Some(site) = survey(&c, seed, p, &|_, _| false) else {
                continue;
            };
            let ocean = site.water.sea;
            let totals = if ocean { &mut sea } else { &mut fresh };
            totals[0] += 1;
            assert_eq!(site.form, survey(&c, seed, p, &|_, _| false).unwrap().form);
            assert!(survey(&c, seed, p, &|_, _| true).is_none());
            match site.form {
                Some(Form::Channel) => {
                    if ocean
                        && site.water.depth() < 18.
                        && near.is_none_or(|s| distance(s) > distance(site))
                    {
                        near = Some(site);
                    }
                    totals[1] += 1;
                    quarters[usize::from(p.x > (x0 + x1) * 0.5)
                        + 2 * usize::from(p.y > (z0 + z1) * 0.5)] = true;
                    if examples.len() < 4 || !ocean && totals[1] <= 2 {
                        examples.push((site.water.bed, site.yaw));
                    }
                }
                Some(Form::Table(_)) => totals[2] += 1,
                None => {}
            }
            site.plant(&c, |kind, _, place| {
                totals[3] += 1;
                let at = place.position;
                let w = water(&c, at.x, at.z).unwrap();
                assert!(at.y < w.level);
                assert!(w.sea || kind == GRASS);
            });
        }
    }
    println!("sites / channels / tables / plant groups: sea {sea:?} freshwater {fresh:?} quarters {quarters:?} samples {examples:?}");
    println!("schools {schools:?}, channel near Cinderwick {near:?}");
    assert!(schools.iter().all(|n| *n > 0));
    assert!(quarters.iter().all(|q| *q));
    let site = near.unwrap();
    if let Some(path) = engine::env::path("SOLVANE_REEF_STUDIO") {
        export(&c, site, &path)?;
    }
    assert!(sea[1] > 20 && sea[2] > 20 && fresh[2] > 0 && fresh[3] > 0);
    for f in solvane_rules::quests::dives::finds()
        .iter()
        .filter(|f| f.wet)
    {
        assert!(
            survey(&c, 73, Vec2::from_array(f.at), &|_, _| false).is_none(),
            "{}",
            f.id
        );
    }
    Ok(())
}

/// Export one surveyed site in cave-local coordinates for a close view
/// and a reverse view in the calibration studio.
fn export(c: &Continent, site: Site, path: &std::path::Path) -> EngineResult<()> {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let origin = site.water.bed;
    let reverse = Place::default().with_yaw_deg(-site.yaw).to_matrix();
    let mut write = |mesh: &Mesh, at: Place| {
        let transform = reverse * at.to_matrix();
        let m = mesh.build();
        writeln!(out, "{} {}", m.positions.len(), m.indices.len() / 3).unwrap();
        for (i, p) in m.positions.iter().enumerate() {
            let p = transform.transform_point3(*p);
            let col = m.colors[i];
            writeln!(out, "{} {} {} {} {} {}", p.x, p.z, p.y, col.x, col.y, col.z).unwrap();
        }
        for f in m.indices.chunks_exact(3) {
            writeln!(out, "{} {} {}", f[0], f[2], f[1]).unwrap();
        }
    };
    let (rocks, blocks) = site.lay()?;
    let mut models = vec![];
    prepare(&mut models)?;
    let mut put = |name: &str, seed: u64, at: Place| {
        let (_, _, choices) = models.iter().find(|(k, _, _)| k == name).unwrap();
        write(&choices[seed as usize % choices.len()].0[0].mesh, at);
    };
    for r in rocks {
        put(r.kind, r.variant, Place { position: r.place.position - origin, ..r.place });
    }
    for (k, at) in blocks.into_iter().enumerate() {
        put(LEDGE, k as u64, Place { position: at.position - origin, ..at });
    }
    site.plant(c, |name, seed, mut at| {
        at.position -= origin;
        put(name, seed, at);
    });
    let mut ground = Mesh::new();
    let mut rows = Vec::new();
    for x in -31..=31 {
        let mut row = Vec::new();
        for z in -31..=31 {
            let y = c.height(origin.x + x as f32, origin.z + z as f32) - origin.y;
            let p = ground.add_point(Vec3::new(x as f32, y, z as f32))?;
            ground.set_point_color(p, rgb(166, 154, 119))?;
            row.push(p);
        }
        rows.push(row);
    }
    for pair in rows.windows(2) {
        for j in 0..62 {
            ground.add_quad(pair[0][j], pair[0][j + 1], pair[1][j + 1], pair[1][j])?;
        }
    }
    write(&ground, Place::default());
    Ok(())
}

/// How far it is from random spots of the sea floor to the nearest thing on
/// it, and how much lies about them.
#[test]
#[ignore = "slow: looks round two thousand spots of the whole sea of Veridia"]
fn the_sea_floor_is_lively_almost_everywhere() -> EngineResult<()> {
    let data = solvane_base::repo::data();
    let c = crate::land::game_continent(data, crate::land::game_area()?, 8.)?;
    let pockets = solvane_areas::pockets::PocketPlan::load(data, "veridia", &c).unwrap();
    let c = c.with_pockets(std::sync::Arc::new(pockets));
    let c = &c;
    let [x0, z0, x1, z1] = c.map.bounds;
    let mut rng = Rng::new(5);
    let free = |_: f32, _: f32| true;
    let mut spots = vec![];
    // Half of them where players dive first, half anywhere.
    while spots.len() < 600 {
        let near = spots.len() % 2 == 0;
        let (x, z) = if near {
            (rng.range([-1900., -1600.]), rng.range([3760., 4020.]))
        } else {
            (rng.range([x0, x1]), rng.range([z0, z1]))
        };
        if let Some(w) = water(c, x, z).filter(|w| w.sea && w.depth() > 2.5 && w.depth() < 30.) {
            spots.push((near, w));
        }
    }
    let t = std::time::Instant::now();
    let looked: Vec<_> = spots
        .iter()
        .map(|(near, w)| {
            let at = Vec2::new(w.bed.x, w.bed.z);
            let (mut reefs, mut all) = (f32::MAX, f32::MAX);
            let mut count = 0;
            for i in -1..=1 {
                for j in -1..=1 {
                    let cell = (at / CELL).floor().as_i64vec2() + engine::glam::I64Vec2::new(i, j);
                    let (seed, p) = anchor(c.map.seed, cell.x, cell.y);
                    if let Some(site) = survey(c, seed, p, &|_, _| false) {
                        site.plant(c, |_, _, place| reefs = reefs.min(flat::dist(place.position, w.bed)));
                    }
                }
            }
            floor::lay(c, at - 6., at + 6., &free, &mut |_, _, place| {
                let d = flat::dist(place.position, w.bed);
                all = all.min(d);
                count += usize::from(d < 6.);
            });
            (*near, w.bed, reefs, all.min(reefs), count)
        })
        .collect();
    let took = t.elapsed();
    for near in [true, false] {
        let of = |k: usize| {
            let mut v: Vec<f32> =
                looked.iter().filter(|l| l.0 == near).map(|l| if k == 0 { l.2 } else { l.3 }).collect();
            v.sort_by(f32::total_cmp);
            let empty = v.iter().filter(|d| **d > 5.).count() * 100 / v.len();
            (v[v.len() / 2], v[v.len() * 9 / 10], empty)
        };
        let things: usize = looked.iter().filter(|l| l.0 == near).map(|l| l.4).sum();
        println!(
            "near the brass coast {near}: nearest thing (median, 9 in 10, % over 5 m): reefs alone {:?}, with the floor {:?}; {} things within 6 m",
            of(0),
            of(1),
            things / 300
        );
        assert!(of(1).2 <= 4, "too much bare sand");
    }
    println!("{took:?} for {} looks", looked.len());
    for (_, bed, reefs, ..) in looked.iter().filter(|l| l.0 && l.2 > 9.).take(12) {
        println!("bare before: {bed:?}, {reefs:.1} m");
    }
    let t = std::time::Instant::now();
    let mut n = std::collections::BTreeMap::new();
    for i in -4..4 {
        for j in -4..4 {
            let min = Vec2::new(-1750. + i as f32 * 64., 3900. + j as f32 * 64.);
            floor::lay(c, min, min + 64., &free, &mut |k, _, _| *n.entry(k).or_insert(0) += 1);
        }
    }
    println!("64 tiles of 64 m round the drowned street: {:?}, {n:?}", t.elapsed());
    Ok(())
}
