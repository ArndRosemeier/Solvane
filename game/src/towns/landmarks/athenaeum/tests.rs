use super::*;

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
    for (at, h) in art.solids {
        world.add_collider_box(at, h)?;
    }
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
        v(0., 0., 5.),
        v(4., 0., 3.),
        v(7.5, 0., 0.),
    ];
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
        if flight == 0 {
            path.push(v(-7.53, H, 0.));
        }
    }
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
    assert!(!inside(-UP));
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
    assert_eq!(
        volumes,
        ["the low roads", "fire and ice", "beyond the pass"]
    );
    assert_eq!(hail.keywords[6..], ["bell", "answer"]);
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
