use super::*;

#[test]
#[ignore = "slow: build and scan the entire Athenaeum including all four cellars"]
fn no_face_of_the_athenaeum_flickers() -> EngineResult<()> {
    let centre = [-1650., 12.5, 3351.];
    let mut art = Art::default();
    build(&mut art, centre)?;
    // Keep the town's actual transforms, including the separately placed
    // canvases, inscriptions and open book leaves.
    let mut world = World::new();
    for (i, (at, mesh)) in art.near().enumerate() {
        let piece = world.place_prepared(mesh.clone(), at)?;
        world.set_name(piece, format!("gallery {i}"));
    }
    art.archive.unwrap().spawn(&mut world, &mut Here::default())?;
    let found = world.find_z_fighting();
    assert!(found.notes.is_empty(), "{:?}", found.notes);
    println!("{}", found.summary(12));
    found.assert_clean();
    Ok(())
}

#[test]
fn each_wall_has_a_different_story() {
    let works = collection::load().unwrap();
    let mut ids = std::collections::BTreeSet::new();
    for w in works {
        assert!(ids.insert(w.id));
        assert!(!w.caption.trim().is_empty());
    }
    for city in crate::embassies::CITIES {
        assert!(ids.contains(city));
    }
}

/// All one can bump into there, the bodies read off what is drawn too.
fn stand(world: &mut World, art: &mut Art, centre: [f32; 3]) -> EngineResult<()> {
    let floor = archive(centre)[1];
    let cellars = plan::Cellars { centre: archive(centre) };
    art.close(
        &engine::solids::gaps::Gaps::on_land(art.solids.clone(), &|_, _| floor)
            .but_open(&|p| cellars.open(p.to_array()) > 0.),
    )?;
    let bodies: Vec<_> = art.bodies().copied().collect();
    assert!(!bodies.is_empty());
    world.add_solids(bodies)?;
    for (at, h) in &art.solids {
        world.add_collider_box(*at, *h)?;
    }
    Ok(())
}

fn walk(world: &mut World, player: EntityId, goal: Vec3) {
    for _ in 0..180 {
        let feet = world.character(player).unwrap().feet;
        let delta = (goal - feet).with_y(0.);
        if delta.length() < 0.07 {
            assert!(
                (feet.y - goal.y).abs() < 0.27,
                "wrong deck {feet} near {goal}"
            );
            return;
        }
        world.walk(player, delta.normalize() * 2.6).unwrap();
        world.tick_physics(1. / 60.);
    }
    panic!(
        "stopped at {:?} on the way to {goal}",
        world.character(player)
    );
}

#[test]
#[ignore = "slow: build all canvases and walk the two spiral flights both ways in Engine"]
fn from_the_circle_to_the_crown_and_back() -> EngineResult<()> {
    let mut world = World::new();
    let mut art = Art::default();
    let centre = [-1650., 12.5, 3351.];
    build(&mut art, centre)?;
    stand(&mut world, &mut art, centre)?;
    let at = hall_frame(archive(centre));
    let pos = |q| at.to_matrix().transform_point3(q);
    let mut here = Here::default();
    let mut books = art.archive.unwrap().spawn(&mut world, &mut here)?;
    assert!(!books.consult(&mut world, "unknown")?);
    for w in collection::load()? {
        assert!(books.consult(&mut world, &w.title.to_lowercase())?);
    }
    let player = world.spawn(Shape::box_at((0., 0.9, 0.), (0.6, 1.8, 0.6), cream())?);
    world.set_place(player, frame(pos(v(0., 0.05, 43.)), 0.))?;
    world.add_character(player, Character::default())?;
    for _ in 0..20 {
        world.tick_physics(1. / 60.);
    }
    let mut path = vec![
        v(0., 0., 43.),
        v(0., 0., 36.),
        v(0., 0., 30.),
        v(0., 0., 24.),
        v(0., 0., 18.),
        v(0., 0., 12.),
    ];
    path.extend(before_each_painting(0, 0.));
    path.extend([v(0., 0., 12.), v(0., 0., 5.), v(4., 0., 3.), v(7.5, 0., 0.)]);
    for flight in 0..2 {
        let h = flight as f32 * H;
        for i in 0..=48 {
            path.push(p(
                (24 + flight * 48 + i) as f32 * STEP,
                7.53,
                h + H * ((i as f32 - 3.) / 42.).clamp(0., 1.),
            ));
        }
        let sign = if flight == 0 { -1. } else { 1. };
        path.push(v(sign * 11., h + H, 0.));
        path.extend(before_each_painting(flight + 1, sign * PI * 0.5));
        path.push(v(sign * 11., h + H, 0.));
        if flight == 0 {
            path.push(v(-7.53, H, 0.));
        }
    }
    for q in path.iter().chain(path.iter().rev()) {
        walk(&mut world, player, pos(*q));
    }
    Ok(())
}

/// Once round a storey from `start`, stepping up to every painting: the
/// dungeonometer's doorway needs its floor clear.
fn before_each_painting(level: usize, start: f32) -> Vec<Vec3> {
    let ring = R - 4.2;
    let y = level as f32 * H;
    let paintings = plan::Painting::load_all(solvane_base::repo::data(), "veridia").unwrap();
    let mut stops: Vec<(f32, bool)> = (0..=24).map(|k| (k as f32 * TAU / 24., false)).collect();
    for w in &paintings[level * plan::PAINTINGS..][..plan::PAINTINGS] {
        let [x, h, z] = w.before(1.45);
        assert_eq!(h, y);
        stops.push(((x.atan2(z) - start).rem_euclid(TAU), true));
    }
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut path = vec![];
    for (a, painting) in stops {
        path.push(p(start + a, ring, y));
        if painting {
            path.extend([-0.9, 0.9, 0.].map(|s| p(start + a + s / R, R - 1.45, y)));
            path.push(p(start + a, ring, y));
        }
    }
    path
}

/// The way down through all four galleries: round each one along its
/// pictures, then on by the next flight.
fn way_down() -> Vec<Vec3> {
    const STAIRS: f32 = 7.53;
    let ring = R - 4.2;
    // In by the door, then left along the pictures to the head of the stairs.
    let mut path: Vec<_> = (0..=6).map(|k| p((96 - 4 * k) as f32 * STEP, ring, 0.)).collect();
    path.push(p(72. * STEP, STAIRS, 0.));
    for level in (-(plan::FLOORS as i32)..0).rev() {
        let (foot, y) = (plan::foot(level), level as f32 * H);
        path.extend((0..=plan::FLIGHT).rev().map(|i| {
            p((foot + i) as f32 * STEP, STAIRS, y + H * i as f32 / plan::FLIGHT as f32)
        }));
        let join = plan::landing(level).start + 3;
        path.push(p(join as f32 * STEP, STAIRS, y));
        path.extend((0..=plan::SLICES).step_by(4).map(|i| p((join + i) as f32 * STEP, ring, y)));
        path.push(p(join as f32 * STEP, STAIRS, y));
    }
    path
}

#[test]
#[ignore = "slow: builds all canvases and walks every gallery under the hall both ways in Engine"]
fn down_to_the_last_dark_and_back_past_every_picture() -> EngineResult<()> {
    let mut world = World::new();
    let mut art = Art::default();
    // High up: a world without land has a floor of its own at height 0.
    let centre = [-1650., 40., 3351.];
    build(&mut art, centre)?;
    stand(&mut world, &mut art, centre)?;
    let at = hall_frame(archive(centre));
    let pos = |q| at.to_matrix().transform_point3(q);
    let player = world.spawn(Shape::box_at((0., 0.9, 0.), (0.6, 1.8, 0.6), cream())?);
    world.set_place(player, frame(pos(v(0., 0.05, 12.)), 0.))?;
    world.add_character(player, Character::default())?;
    let path = way_down();
    for q in path.iter().chain(path.iter().rev()) {
        walk(&mut world, player, pos(*q));
    }
    Ok(())
}

#[test]
fn shelter_follows_the_glass_and_stops_at_the_door() {
    for level in 0..3 {
        assert!(inside(v(R - 1., level as f32 * H + 1.7, 0.)));
    }
    assert!(inside(UP * (3. * H + RISE - 0.5)));
    assert!(!inside(v(0., 1.7, R + 0.9)));
    assert!(!inside(v(R - 0.5, 3. * H + RISE * 0.6, 0.)));
    // The cellars under it are as dry, and end with their floor.
    assert!(inside(UP * (1.7 - plan::FLOORS as f32 * H)));
    assert!(!inside(UP * (-(plan::FLOORS as f32) * H - 1.5)));
}

#[test]
fn tivik_can_discuss_every_canvas_from_the_desk() {
    use crate::host::{interaction_distance, TALK_M};
    use solvane_rules::quests::{QuestBook, QuestLog, Speaker};

    let data = crate::game_root().join("../data");
    let map = solvane_areas::world::WorldMap::load(&data, "veridia").unwrap();
    let seat = archive_seat(&map).unwrap();
    let hall = hall_frame(solvane_areas::embassies::archive_site(&map).unwrap());
    for x in [-1.69, 0., 1.69] {
        let visitor = hall.to_matrix().transform_point3(v(x, 0., 3.2));
        let distance = |p: Vec3| interaction_distance(p.to_array(), seat.position.to_array());
        assert!(distance(visitor) < TALK_M);
        assert!(distance(visitor + UP * H) > TALK_M);
    }

    let rules = solvane_rules::test_rules();
    let book = QuestBook::load(data.join("world/veridia/quests.json"), rules).unwrap();
    assert!(book.has_talk("tivik"));
    assert_eq!(book.person("tivik").unwrap().post, "archive");
    let who = Speaker {
        name: "Reader".into(),
        class: "monk".into(),
        people: "human".into(),
        level: 1,
    };
    let mut log = QuestLog::default();
    let hail = book.hail(rules, &mut log, "tivik", &who).unwrap();
    let works = collection::load().unwrap();
    // His hail opens three doors into history, then the three painted volumes.
    assert_eq!(hail.keywords[..3], ["the ages", "heartland", "far shores"]);
    let volumes = &hail.keywords[3..6];
    assert_eq!(volumes, ["the low roads", "fire and ice", "beyond the pass"]);
    assert_eq!(hail.keywords[6..], ["the dark galleries", "dungeonometer", "bell", "answer", "drawer"]);
    // Under them the floors of the cellars, each by the name on its pier.
    let below = Gallery::load(&data, "veridia").unwrap();
    let galleries = book.say(rules, &mut log, "tivik", "the dark galleries", &who).unwrap();
    for (i, floor) in below.floors.iter().enumerate() {
        assert_eq!(galleries.keywords[i], floor.to_lowercase());
        let words = book.say(rules, &mut log, "tivik", floor, &who).unwrap().keywords.len();
        assert!(words >= plan::BAYS, "{floor} leaves out a picture");
    }
    for (volume, floor) in volumes.iter().zip(works.chunks_exact(6)) {
        let index = book.say(rules, &mut log, "tivik", volume, &who).unwrap();
        for work in floor {
            let key = work.title.to_lowercase();
            assert!(index.keywords.contains(&key), "{key}");
            let answer = book.say(rules, &mut log, "tivik", &key, &who).unwrap();
            assert!(answer.keywords.contains(volume));
        }
    }
}
