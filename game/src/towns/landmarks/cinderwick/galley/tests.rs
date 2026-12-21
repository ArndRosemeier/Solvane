use super::*;
use crate::towns::{landmarks::TownMaterials, Here, MapTowns};
use std::sync::Arc;

fn saved(choice: Option<&str>) -> QuestLog {
    let mut log = QuestLog::default();
    log.done.insert("the_price_of_a_kitchen".into());
    if let Some(id) = choice {
        log.done.insert(id.into());
    }
    log
}

#[test]
fn the_log_opens_only_on_the_sand_in_front_of_the_hatch() {
    let manifest: Manifest = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../data/world/veridia/good_aunt.json"
    )))
    .unwrap();
    let at = Place {
        yaw_degrees: 230.,
        ..Place::new(-1831., 11.85, 3778.)
    };
    let book = Logbook::new(at, manifest.entries).unwrap();
    let foot = |x, y, z| {
        at.to_matrix()
            .transform_point3(Vec3::new(x, y, z))
            .to_array()
    };
    let log = QuestLog::default();
    for p in [
        foot(0.9, 0., -1.2),
        foot(0.9, -2.1, 1.5),
        foot(2.4, 0., 1.6),
        foot(0.9, 0., 3.4),
    ] {
        assert!(book.near(p, &log).is_none());
    }
    for (quests, word) in [
        (log, "Lot 19"),
        (saved(None), "breakfast"),
        (saved(Some("a_debt_in_brass")), "brass slip"),
        (saved(Some("a_place_at_the_table")), "handle"),
    ] {
        let page = book.near(foot(0., 0.05, 2.3), &quests).unwrap();
        assert!(page.subtitle.contains(word), "{page:?}");
    }
}

#[test]
#[ignore = "slow: shape the beach and stream the full galley"]
fn the_good_aunt_keeps_one_footprint_and_each_readers_choice() {
    let data = crate::game_root().join("../data");
    let quests = solvane_rules::quests::QuestBook::load(
        data.join("world/veridia/quests.json"),
        crate::dungeon::host_rules(),
    )
    .unwrap();
    let land = Arc::new(
        crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap(),
    );
    let towns = MapTowns::new(land.clone());
    let at = anchor(&land).unwrap();
    let mut art = Art::default();
    build(&land, &mut art).unwrap();
    let cover = crate::space::TownCover::new(art.cover().collect());
    let blocks = |p: Vec3| cover.blocks(p + Vec3::Y * 0.1, p + Vec3::Y * 2.);
    assert!(blocks(at.position));
    let safe = towns.safe_arrival(at.position.to_array());
    assert!(!blocks(safe.into()));
    assert_eq!(towns.safe_arrival(safe), safe);
    assert!(towns.galley_clear(safe[0], safe[2]));
    let pin = at.position - Vec3::new(4., 0., 3.);
    assert!(!blocks(pin));
    assert_eq!(towns.safe_arrival(pin.to_array()), pin.to_array());
    let mut world = World::new();
    let mut here = Here::default();
    let mut materials = TownMaterials::default();
    let spoon = saved(Some("a_place_at_the_table"));
    loop {
        let done = art
            .spawn_some(&mut world, &mut here, &mut materials, 1)
            .unwrap();
        let log = here.galley.as_mut().unwrap();
        log.sync(&mut world, Some(&spoon)).unwrap();
        for &(id, detail) in &log.pieces {
            assert_eq!(
                world.is_unseen(id),
                matches!(detail, Detail::Wages | Detail::Auction)
            );
        }
        if done {
            break;
        }
    }
    let log = here.galley.as_mut().unwrap();
    for id in log.pages.iter().filter_map(|p| p.after.as_ref()) {
        assert!(quests.quest(id).is_some(), "{id}");
    }
    assert!(log.near(safe, &spoon).is_some());
    assert!(here.wheels.is_empty());
    let ids = log.pieces.clone();
    for (quests, visible) in [
        (QuestLog::default(), vec![Detail::Auction]),
        (saved(None), vec![Detail::Serving]),
        (
            saved(Some("a_debt_in_brass")),
            vec![Detail::Serving, Detail::Wages],
        ),
        (spoon, vec![Detail::Serving, Detail::Spoon]),
    ] {
        log.sync(&mut world, Some(&quests)).unwrap();
        for item in &visible {
            assert!(ids.iter().any(|(_, detail)| detail == item));
        }
        for &(id, detail) in &ids {
            assert_eq!(world.is_unseen(id), !visible.contains(&detail));
        }
        assert_eq!(here.spawned.solids.len(), 1);
    }
    while !here.take_out_some(&mut world, None, None, 1.) {}
    for (id, _) in ids {
        assert!(world.entity(id).is_err());
    }
}
