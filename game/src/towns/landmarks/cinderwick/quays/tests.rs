use super::*;

fn bills() -> Vec<Bill> {
    let path = solvane_base::repo::data().join("world/veridia/quay_rounds.json");
    solvane_base::files::read_json(&path).unwrap()
}

fn site(kind: Kind) -> Stand {
    Stand::new(
        bills().into_iter().find(|r| r.kind == kind).unwrap(),
        Place::default(),
    )
    .unwrap()
}

#[test]
fn shared_clock_includes_arrivals_mid_show_without_repeating_calls_at_midnight() {
    let mut landing = site(Kind::Landing);
    assert_eq!(landing.performance(20.99, |_| false), None);
    let stamp = landing.performance(21., |_| false).unwrap();
    assert_eq!(landing.performance(25.99, |_| false), Some(stamp));
    assert_eq!(landing.performance(26., |_| false), None);
    assert_eq!(landing.call(stamp, [0., -27., 0.], 0), None);
    assert!(landing.call(stamp, [0.; 3], 0).is_some());
    assert_eq!(landing.call(stamp, [0.; 3], 0), None);
    let later = landing.performance(45.75, |_| false).unwrap();
    assert!(landing.call(later, [0.; 3], 0).is_some());
    for (kind, hour) in [
        (Kind::Catch, 5.),
        (Kind::Shade, 9.),
        (Kind::Trial, 13.),
        (Kind::Shift, 17.),
    ] {
        let mut stand = site(kind);
        assert!(stand.performance(hour, |_| false).is_some());
        assert_eq!(stand.performance(hour + 3., |_| false), None);
    }
}

#[test]
fn wrack_survives_an_inn_skip_or_late_arrival_then_washes_away() {
    let squall = |hour: f32| (8.0..10.).contains(&hour);
    let mut stand = site(Kind::Wrack);
    assert_eq!(stand.performance(9.9, squall), None);
    let cleared = stand.performance(10., squall).unwrap();
    assert_eq!(site(Kind::Wrack).performance(12.99, squall), Some(cleared));
    assert_eq!(stand.performance(13., squall), None);
}

#[test]
fn shift_keeps_each_readers_choice_and_leaves_a_trace_after_supper() {
    let mut rounds = Rounds(vec![site(Kind::Shift)]);
    let foot = [1., 0., 0.];
    assert!(rounds.near(foot).unwrap().body.contains("five until eight"));
    assert!(rounds.near([1., -12., 0.]).is_none());
    for (quest, meal) in [
        ("the_price_of_a_kitchen", "stew"),
        ("a_debt_in_brass", "Onion soup"),
        ("a_place_at_the_table", "red pepper"),
    ] {
        let mut log = QuestLog::default();
        log.done.insert("the_price_of_a_kitchen".into());
        log.done.insert(quest.into());
        let index = rounds.0[0].page(Some(&log));
        rounds.0[0].live = Some(index);
        assert!(rounds.near(foot).unwrap().body.contains(meal));
    }
}

#[test]
#[ignore = "slow: build Veridia and the whole port, then run all six rounds"]
fn all_quay_rounds_assemble_at_the_actual_landmarks() {
    use crate::towns::{landmarks::TownMaterials, Here, MapTowns};
    use std::sync::Arc;
    let data = solvane_base::repo::data();
    let land =
        Arc::new(crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap());
    let weather = WeatherFile::load(&data.join("world/veridia/weather.json")).unwrap();
    let plan = MapTowns::new(land.clone()).plan_of("cinderwick").unwrap();
    let mut art = Art::prepare("cinderwick", &plan.plan, &land)
        .unwrap()
        .unwrap();
    let mut world = World::new();
    let mut here = Here::default();
    let mut materials = TownMaterials::default();
    while !art
        .spawn_some(&mut world, &mut here, &mut materials, 128)
        .unwrap()
    {}
    let rounds = here.rounds.as_mut().unwrap();
    assert_eq!(rounds.0.len(), 6);
    for stand in &rounds.0 {
        assert!(!stand.props.is_empty());
        println!("{:?} {:?}", stand.kind, stand.at.position);
        assert_eq!(
            rounds.near(stand.at.position.to_array()).unwrap().id,
            stand.trace.id
        );
    }
    let mut seen = Vec::new();
    for i in 0..24 * 6 * 8 {
        rounds
            .tick(&mut world, i as f32 / 6., &weather, &land, None)
            .unwrap();
        for stand in &rounds.0 {
            if stand.live.is_some() && !seen.contains(&stand.kind) {
                seen.push(stand.kind);
            }
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
}

#[test]
fn the_two_green_flashes_repeat_and_dinner_clears_after_the_shift() -> EngineResult<()> {
    let mut world = World::new();
    let mut rounds = Rounds(vec![site(Kind::Landing), site(Kind::Shift)]);
    let mut add = |index, part| -> EngineResult<_> {
        let id = world.spawn(Shape::box_at((0., 0., 0.), (0.1, 0.1, 0.1), rgb(0, 0, 0))?);
        rounds.register(&mut world, id, Place::default(), index, part)?;
        assert!(world.is_unseen(id));
        Ok(id)
    };
    let lens = add(0, Part::Flash)?;
    let stew = add(1, Part::Dinner(1))?;
    let soup = add(1, Part::Dinner(2))?;
    let landing = &mut rounds.0[0];
    for (time, flash) in [
        (21., true),
        (21.006, false),
        (21.01, true),
        (21.02, false),
        (24., true),
        (26., false),
    ] {
        let live = landing.performance(time, |_| false).map(|_| 0);
        landing.props[0].sync(&mut world, live, time)?;
        assert_eq!(!world.is_unseen(lens), flash, "at {time}");
    }
    let inn = &mut rounds.0[1];
    for (time, meal) in [(17., 1), (18., 2), (20., 2)] {
        let live = inn.performance(time, |_| false).map(|_| meal);
        for piece in &mut inn.props {
            piece.sync(&mut world, live, time)?;
        }
        assert_eq!(!world.is_unseen(stew), time == 17.);
        assert_eq!(!world.is_unseen(soup), time == 18.);
    }
    Ok(())
}
