//! The two optional outings in Veridia’s ordinary quest catalogue.
use super::*;
use crate::LootSource;
use std::{path::PathBuf, sync::OnceLock};

const QUEST: &str = "great_cheese_robbery";
const CORA: &str = "cora_cork";
const PAX: &str = "pax_bell";
const TIZ: &str = "tiz_flux";
const HUNT: &str = "escaped_apprentice";

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn catalogue() -> (&'static Rules, &'static QuestBook) {
    static DATA: OnceLock<(Rules, QuestBook)> = OnceLock::new();
    let (r, b) = DATA.get_or_init(|| {
        let r = Rules::load(data()).unwrap();
        let b = QuestBook::load(data().join("world/veridia/quests.json"), &r).unwrap();
        (r, b)
    });
    (r, b)
}

#[test]
fn the_two_outings_keep_cinderwicks_services_and_posts() {
    let (r, book) = catalogue();
    let mut log = QuestLog::default();
    let who = Speaker { level: 4, ..Default::default() };
    for (id, post, word) in [
        (CORA, "stall:2", "cheese"),
        (PAX, "inn", "wheel"),
        (TIZ, "workshop:2", "snail"),
    ] {
        let p = book.person(id).unwrap();
        assert_eq!(p.town, "cinderwick");
        assert_eq!(p.post, post);
        assert!(book.has_talk(id) && p.topics.contains_key(word));
        let greeting = book.hail(r, &mut log, id, &who).unwrap();
        assert!(greeting.keywords.iter().any(|k| k == word));
    }
    let cora = book.person(CORA).unwrap();
    assert!(cora.independent_merchant());
    assert_eq!(cora.trade.as_deref(), Some("provisioner"));
    assert_eq!(book.person(PAX).unwrap().serves.as_deref(), Some("innkeeper"));
    let tiz = book.person(TIZ).unwrap();
    assert_eq!(tiz.serves.as_deref(), Some("trainer"));
    assert_eq!(tiz.hall.as_deref(), Some("arcane"));
}

#[test]
fn wheel_evidence_then_pax_then_cora_pays_each_character_once() {
    let (r, b) = catalogue();
    let who = Speaker {
        level: 3,
        ..Default::default()
    };
    // A visitor who found the mark before taking the job can inspect it again.
    for visited_first in [false, true] {
        let mut log = QuestLog::default();
        if visited_first {
            assert!(b.on_discovery(&mut log, fixtures::WHEEL).is_empty());
        }
        assert_eq!(b.can_take(&log, QUEST, 2), Err(QuestRefusal::TooLow(3)));
        assert_eq!(
            b.say(r, &mut log, CORA, "cheese", &who)
                .unwrap()
                .offer
                .as_deref(),
            Some(QUEST)
        );
        b.accept(&mut log, QUEST, 3).unwrap();
        assert!(b
            .say(r, &mut log, PAX, "wheel", &who)
            .unwrap()
            .news
            .is_empty());
        assert!(b.on_discovery(&mut log, fixtures::TIDE_DIAL).is_empty());
        b.on_discovery(&mut log, fixtures::WHEEL);
        assert_eq!(log.active[QUEST].step, 1);
        assert!(b.on_discovery(&mut log, fixtures::WHEEL).is_empty());
        assert!(b.hail(r, &mut log, CORA, &who).unwrap().news.is_empty());
        let mut resumed: QuestLog =
            serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap();
        b.say(r, &mut resumed, PAX, "wheel", &who).unwrap();
        assert!(b.quest_pin(&resumed, 3, CORA));
        let paid = b.hail(r, &mut resumed, CORA, &who).unwrap();
        assert!(matches!(&paid.news[..], [News::Completed { quest, reward }]
            if quest == QUEST && reward.coin > 0 && reward.xp > 0.));
        assert!(b.hail(r, &mut resumed, CORA, &who).unwrap().news.is_empty());
        assert_eq!(b.can_take(&resumed, QUEST, 3), Err(QuestRefusal::Done));
        let after = b.say(r, &mut resumed, CORA, "cheese", &who).unwrap();
        assert!(after.offer.is_none());
        assert_eq!(
            after.text,
            b.person(CORA).unwrap().topics["cheese"]
                .after
                .as_deref()
                .unwrap()
        );
    }
}

#[test]
fn the_snail_hunt_is_independent_and_only_one_apprentice_counts() {
    let (r, b) = catalogue();
    let who = Speaker {
        level: 4,
        name: "Rill".into(),
        ..Default::default()
    };
    let mut log = QuestLog::default();
    assert_eq!(b.can_take(&log, HUNT, 3), Err(QuestRefusal::TooLow(4)));
    assert!(b
        .hail(r, &mut log, TIZ, &who)
        .unwrap()
        .keywords
        .iter()
        .any(|k| k == "snail"));
    let offer = b.say(r, &mut log, TIZ, "snail", &who).unwrap();
    assert_eq!(offer.offer.as_deref(), Some(HUNT));
    b.accept(&mut log, HUNT, 4).unwrap();
    assert!(b.on_kill(&mut log, "shaft_rat").is_empty());
    assert!(b.hail(r, &mut log, TIZ, &who).unwrap().news.is_empty());

    // The two outings may share the same trip without sharing credit.
    b.accept(&mut log, QUEST, 4).unwrap();
    b.on_kill(&mut log, "escaped_apprentice");
    assert!(b.on_kill(&mut log, "escaped_apprentice").is_empty());
    assert!(b.quest_pin(&log, 4, TIZ));
    let reply = b.hail(r, &mut log, TIZ, &who).unwrap();
    assert!(matches!(&reply.news[..], [News::Completed {quest, ..}] if quest == HUNT));
    assert_eq!(b.can_take(&log, HUNT, 4), Err(QuestRefusal::Done));
    assert_eq!(log.active[QUEST].step, 0);
}

#[test]
fn every_calling_can_take_the_outings_and_wear_the_gear_at_the_offered_levels() {
    let (r, b) = catalogue();
    let log = QuestLog::default();
    for (id, level) in [(QUEST, 3), (HUNT, 4)] {
        for race in r.races.keys() {
            for class in r.classes_of(race).unwrap() {
                b.can_take(
                    &log,
                    id,
                    Access {
                        level,
                        class,
                        race,
                        ..Default::default()
                    },
                )
                .unwrap();
            }
        }
        let quest = b.quest(id).unwrap();
        for class in r.classes.keys() {
            let gear = r
                .loot(&LootSource::Quest { class, quest }, 0)
                .unwrap()
                .items;
            assert_eq!(gear.len(), 3);
            for g in gear {
                assert!(
                    g.required_level <= level
                        && r.can_use(class, r.base(&g.base).unwrap()).unwrap(),
                    "{class}: {}",
                    g.name
                );
            }
        }
    }
}
