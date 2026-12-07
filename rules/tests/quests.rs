//! Quests and named people: the content loads and is consistent, and a
//! quest runs from hail to hand-in with its rewards.

use solvane_rules::quests::{
    keywords, News, QuestBook, QuestFile, QuestLog, QuestRefusal, Speaker,
};
use solvane_rules::Rules;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| Rules::load(data()).expect("data/ loads"))
}

fn book() -> QuestBook {
    QuestBook::load(data().join("world/veridia/quests.json"), rules())
        .expect("Veridia's quests load")
}

fn me(level: u32) -> Speaker {
    Speaker {
        name: "Ysra".into(),
        class: "Paladin".into(),
        people: "Human".into(),
        level,
    }
}

#[test]
fn veridia_quests_load_and_every_keyword_leads_somewhere() {
    let b = book();
    assert!(b.file.quests.len() >= 7);
    // Every text a person says names only keywords they answer (checked on load);
    // the hail always offers at least one way on.
    for p in &b.file.people {
        assert!(
            !keywords(&p.hail).is_empty(),
            "{} says nothing to follow",
            p.id
        );
    }
}

#[test]
fn keywords_are_found_in_order_and_lower_case() {
    assert_eq!(
        keywords("The [Redjaws] and the [cacklers], the [redjaws] again."),
        vec!["redjaws".to_string(), "cacklers".to_string()]
    );
}

#[test]
fn a_kill_quest_runs_from_hail_to_hand_in() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let hail = b.hail(r, &mut log, "maren_holt", &me(9)).unwrap();
    assert!(hail.keywords.contains(&"redjaws".to_string()));
    assert!(hail.text.contains("Ysra"), "{{name}} is filled in");
    let offer = b.say(r, &mut log, "maren_holt", "Redjaws", &me(9)).unwrap();
    assert_eq!(offer.offer.as_deref(), Some("redjaws_by_the_road"));
    assert_eq!(
        b.accept(&mut log, "redjaws_by_the_road", 9),
        Ok(News::Accepted {
            quest: "redjaws_by_the_road".into()
        })
    );
    assert_eq!(
        b.accept(&mut log, "redjaws_by_the_road", 9),
        Err(QuestRefusal::OnIt)
    );
    // A wrong creature does not count; four right ones finish the step.
    assert!(b.on_kill(&mut log, "grey_wolf", 0.0).is_empty());
    for _ in 0..3 {
        b.on_kill(&mut log, "redjaw_pup", 0.5);
    }
    let last = b.on_kill(&mut log, "redjaw_scout", 0.5);
    assert!(last.contains(&News::Advanced {
        quest: "redjaws_by_the_road".into(),
        step: 1
    }));
    assert_eq!(
        b.journal_line(&log, "redjaws_by_the_road").unwrap(),
        b.quest("redjaws_by_the_road").unwrap().back
    );
    // Hailing the giver hands it in and pays.
    let done = b.hail(r, &mut log, "maren_holt", &me(9)).unwrap();
    let Some(News::Completed { reward, .. }) = done.news.first() else {
        panic!("not handed in: {done:?}");
    };
    assert!(reward.xp > 0.0 && reward.coin > 0);
    assert!(reward
        .standing
        .iter()
        .any(|(f, a)| f == "valenport_yeomanry" && *a > 0.0));
    assert!(log.done.contains("redjaws_by_the_road") && log.active.is_empty());
    // The topic now says its `after` and the next quest opens.
    let after = b.say(r, &mut log, "maren_holt", "redjaws", &me(9)).unwrap();
    assert_eq!(after.offer, None);
    let next = b
        .say(r, &mut log, "maren_holt", "cacklers", &me(9))
        .unwrap();
    assert_eq!(next.offer.as_deref(), Some("the_cacklers_stones"));
}

#[test]
fn collect_steps_count_only_lucky_kills_and_explore_counts_places() {
    let b = book();
    let mut log = QuestLog::default();
    log.done.insert("redjaws_by_the_road".into());
    b.accept(&mut log, "the_cacklers_stones", 10).unwrap();
    let chance = b.quest("the_cacklers_stones").unwrap().steps[0].chance;
    if chance < 1.0 {
        assert!(b.on_kill(&mut log, "redjaw_bone_cackler", 0.999).is_empty());
    }
    b.on_kill(&mut log, "redjaw_bone_cackler", 0.0);
    assert_eq!(log.active["the_cacklers_stones"].have, 1);

    b.accept(&mut log, "eyes_on_the_downs", 3).unwrap();
    assert!(
        b.on_reach(&mut log, "beacon_hill").is_empty(),
        "the aqueduct comes first"
    );
    b.on_reach(&mut log, "broken_aqueduct");
    b.on_reach(&mut log, "beacon_hill");
    assert_eq!(log.active["eyes_on_the_downs"].step, 2);
}

#[test]
fn a_letter_is_handed_in_where_it_is_delivered() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    b.accept(&mut log, "a_letter_for_the_harbour", 2).unwrap();
    let r1 = b.hail(r, &mut log, "ysolde_varre", &me(2)).unwrap();
    assert!(
        r1.news.iter().any(|n| matches!(n, News::Completed { .. })),
        "{r1:?}"
    );
    assert!(r1.keywords.contains(&"lighthouse".to_string()));
}

#[test]
fn requirements_hold_quests_back() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    assert_eq!(
        b.can_take(&log, "redjaws_by_the_road", 3),
        Err(QuestRefusal::TooLow(6))
    );
    assert_eq!(
        b.can_take(&log, "the_cacklers_stones", 12),
        Err(QuestRefusal::NotYet)
    );
    let low = b.say(r, &mut log, "maren_holt", "redjaws", &me(3)).unwrap();
    assert_eq!(low.offer, None);
    assert!(low.text.contains("(Level 6)"));
}

#[test]
fn broken_content_is_refused_with_a_reason() {
    let text = std::fs::read_to_string(data().join("world/veridia/quests.json")).unwrap();
    let base: QuestFile = serde_json::from_str(&text).unwrap();
    let refused = |f: QuestFile, needle: &str| {
        let e = QuestBook::new(f, rules()).expect_err("must be refused").0;
        assert!(e.contains(needle), "{e}");
    };
    let mut f = base.clone();
    f.people[0].hail.push_str(" Ask me about [nothing here].");
    refused(f, "no topic `nothing here`");
    let mut f = base.clone();
    f.quests[0].steps[0].targets = vec!["unicorn".into()];
    refused(f, "not a bestiary creature");
    let mut f = base.clone();
    for p in &mut f.people {
        for t in p.topics.values_mut() {
            if t.offer.as_deref() == Some("redjaws_by_the_road") {
                t.offer = None;
            }
        }
    }
    refused(f, "no topic that offers it");
    let mut f = base;
    f.people[0].post = "castle".into();
    refused(f, "post `castle`");
}

#[test]
fn a_log_survives_a_save() {
    let b = book();
    let mut log = QuestLog::default();
    b.accept(&mut log, "eyes_on_the_downs", 3).unwrap();
    b.on_reach(&mut log, "broken_aqueduct");
    let back: QuestLog = serde_json::from_str(&serde_json::to_string(&log).unwrap()).unwrap();
    assert_eq!(back, log);
}
