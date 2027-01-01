//! Quests and named people: the content loads and is consistent, and a
//! quest runs from hail to hand-in with its rewards.

use solvane_rules::quests::{
    keywords, News, QuestBook, QuestFile, QuestLog, QuestRefusal, Speaker, Wanted,
};

use solvane_rules::test_rules as rules;

fn book() -> QuestBook {
    QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules())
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
    // the hail always offers at least one way on (a vendor's way on is their wares,
    // a service person's their services).
    for p in (b.file.people.iter()).filter(|p| p.trade.is_none() && p.serves.is_none()) {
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
fn the_next_stop_is_where_the_journal_sends_the_player() {
    use solvane_rules::quests::{Destination, Destination::*};
    let b = book();
    fn prey(d: Option<Destination<'_>>) -> &[String] {
        match d {
            Some(Hunt(p)) => p.targets,
            other => panic!("not a hunt: {other:?}"),
        }
    }
    let mut log = QuestLog::default();
    let crabs = "teeth_of_the_comb";
    let badge = "one_badge_two_owners";
    for id in [crabs, badge, "brass_in_the_bilge", "soundings_at_salvage_beach",
               "great_cheese_robbery", "a_runners_boots", "the_empty_skin"] {
        log.active.insert(id.into(), Default::default());
    }
    assert_eq!(prey(b.destination(&log, crabs)), ["shore_crab"]);
    b.on_kill(&mut log, "shore_crab");
    assert_eq!(prey(b.destination(&log, crabs)), ["shore_crab"]);
    b.on_kill(&mut log, "shore_crab");
    assert_eq!(b.destination(&log, crabs), Some(Person("boro_rivet")));
    assert_eq!(b.destination(&log, badge), Some(Person("boro_rivet")));
    log.active.get_mut(badge).unwrap().step = 1;
    assert_eq!(b.destination(&log, badge), Some(Person("rissa_brass")));
    assert!(prey(b.destination(&log, "brass_in_the_bilge")).contains(&"wharf_rat".to_owned()));
    assert_eq!(b.destination(&log, "soundings_at_salvage_beach"), Some(Place("salvage_beach")));
    assert_eq!(b.destination(&log, "great_cheese_robbery"), Some(Fixture("underways/wheel")));
    log.active.get_mut("a_runners_boots").unwrap().step = 1;
    assert!(matches!(b.destination(&log, "a_runners_boots"), Some(Place(_))));
    // The story's step comes first, then what is wanted beside it.
    assert_eq!(prey(b.destination(&log, "the_empty_skin")), ["azzaroth"]);
    log.active.get_mut("the_empty_skin").unwrap().step = 1;
    let beside = prey(b.destination(&log, "the_empty_skin"));
    let line = b.journal_line(&log, "the_empty_skin").unwrap();
    let shown = b.quest("the_empty_skin").unwrap().objectives.values().find(|o| o.text == line).unwrap();
    assert!(matches!(&shown.goal, solvane_rules::quests::Goal::Kill { target, .. } if [target.clone()] == *beside));
}

#[test]
fn either_salt_loom_guardian_completes_the_shuttle() {
    let b = book();
    let id = "salt_on_the_shuttle";
    for guardian in ["bellspindle", "deep_web"] {
        let mut log = QuestLog::default();
        b.accept(&mut log, id, 2).unwrap();
        assert!(b.on_kill(&mut log, "forest_spider").is_empty());
        b.on_kill(&mut log, guardian);
        assert_eq!(b.current_contact(&log, id), Some("rath_pilot"));
    }
}

#[test]
fn palace_errands_have_posts_and_personal_clues_in_the_same_survey() {
    let house = world_data("world/veridia/thirteenth_hour.json");
    let mut keys = std::collections::BTreeSet::new();
    for row in house["clues"].as_array().unwrap() {
        assert!(keys.insert(row[0].as_str().unwrap()));
    }
    let quests = world_data("world/veridia/quests.json");
    for row in house["residents"].as_array().unwrap() {
        let id = row[0].as_str().unwrap();
        let person = quests["people"].as_array().unwrap().iter().find(|p| p["id"] == id).unwrap();
        assert_eq!(person["post"], format!("venue:{id}"));
        assert_eq!(person["town"], "cinderwick");
    }
    for q in quests["quests"].as_array().unwrap() {
        if !q["id"].as_str().unwrap().starts_with("th_") { continue; }
        let optional = q["objectives"].as_object().into_iter()
            .flat_map(|m| m.values().map(|o| &o["goal"]));
        for step in q["steps"].as_array().unwrap().iter().chain(optional) {
            if let Some(key) = step["fixture"].as_str() {
                assert!(keys.remove(key), "missing or repeated clue {key}");
            }
        }
    }
    assert!(keys.is_empty(), "unread clues {keys:?}");
}

/// Past its first floor the palace pays for danger, not for errands: every
/// quest there asks a level near its own and has a fight on the way (Arnd,
/// 2026-12-29). Ada's rose follows the last fight of all.
#[test]
fn the_palace_asks_the_levels_its_quests_need_and_sends_nobody_on_a_plain_errand() {
    let quests = world_data("world/veridia/quests.json");
    let mut seen = 0;
    for q in quests["quests"].as_array().unwrap() {
        let id = q["id"].as_str().unwrap();
        if !id.starts_with("th_") { continue; }
        seen += 1;
        if q["requires"]["done"][0] == "th_supper" { continue; }
        let level = q["level"].as_u64().unwrap();
        let asks = q["requires"]["level"].as_u64().unwrap_or(0);
        assert!(asks < level && asks + 3 >= level, "{id}: level {level} asks {asks}");
        let fights = q["steps"].as_array().unwrap().iter().any(|s| s["kind"] == "kill");
        assert!(fights || level <= 6, "{id} pays level {level} for an errand");
    }
    assert_eq!(seen, 9);
}

/// Cinderwick's market sends a newcomer up to the glass palace, and whoever
/// brings the spoon back finds the next job there at once.
#[test]
fn a_spoon_from_the_sky_leads_up_to_pellas_kitchen() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let (seller, cook) = ("tally_needle", "pella_butterwick");
    let early = b.say(r, &mut log, seller, "spoon", &me(3)).unwrap();
    assert_eq!(early.offer, None);
    let offer = b.say(r, &mut log, seller, "spoon", &me(4)).unwrap();
    assert_eq!(offer.offer.as_deref(), Some("a_warm_spoon"));
    b.accept(&mut log, "a_warm_spoon", 4).unwrap();
    assert_eq!(b.current_contact(&log, "a_warm_spoon"), Some(cook));
    b.hail(r, &mut log, cook, &me(4)).unwrap();
    assert!(log.done.contains("a_warm_spoon"));
    let next = b.say(r, &mut log, cook, "breakfast", &me(4)).unwrap();
    assert_eq!(next.offer.as_deref(), Some("th_breakfast"));
}

#[test]
fn pellas_breakfast_and_both_endings_survive_a_return_to_the_house() {
    let (r, b) = (rules(), book());
    let cook = "pella_butterwick";
    let wizard = "theodric_vellorian";
    let reload = |log: &QuestLog| -> QuestLog {
        serde_json::from_slice(&serde_json::to_vec(log).unwrap()).unwrap()
    };
    let mut log = QuestLog::default();
    let offer = b.say(r, &mut log, cook, "breakfast", &me(6)).unwrap();
    assert_eq!(offer.offer.as_deref(), Some("th_breakfast"));
    b.accept(&mut log, "th_breakfast", 6).unwrap();
    b.on_kill(&mut log, "th_doughling");
    let mut log = reload(&log);
    b.hail(r, &mut log, cook, &me(6)).unwrap();
    assert!(!log.done.contains("th_breakfast"));
    b.on_kill(&mut log, "th_doughling");
    b.hail(r, &mut log, cook, &me(6)).unwrap();
    assert!(log.done.contains("th_breakfast"));
    b.accept(&mut log, "th_supper", 60).unwrap();
    assert!(b.on_discovery(&mut log, "thirteenth_hour/bill").is_empty());
    assert!(b.on_kill(&mut log, "th_hour_unbound").is_empty());
    b.on_discovery(&mut log, "thirteenth_hour/invitation");
    b.on_kill(&mut log, "th_hour_unbound");
    assert_eq!(b.current_contact(&log, "th_supper"), Some(wizard));
    for _ in 0..2 {
        b.hail(r, &mut log, wizard, &me(60)).unwrap();
    }
    assert!(log.done.contains("th_supper"));
    for (word, other, recipient) in [
        ("chair", "th_garden", wizard),
        ("garden", "th_chair", "th_gardener"),
    ] {
        let mut branch = reload(&log);
        let id = b.say(r, &mut branch, wizard, word, &me(60)).unwrap().offer.unwrap();
        b.accept(&mut branch, &id, 60).unwrap();
        b.hail(r, &mut branch, recipient, &me(60)).unwrap();
        if let Some(contact) = b.current_contact(&branch, &id) {
            assert_eq!(contact, recipient);
            b.hail(r, &mut branch, contact, &me(60)).unwrap();
        }
        let mut saved = reload(&branch);
        assert!(saved.done.contains(&id));
        assert!(matches!(b.accept(&mut saved, other, 60), Err(QuestRefusal::Chosen(_))));
        assert!(b.hail(r, &mut saved, recipient, &me(60)).unwrap().news.is_empty());
    }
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
    assert!(b.on_kill(&mut log, "grey_wolf").is_empty());
    for _ in 0..3 {
        b.on_kill(&mut log, "redjaw_pup");
    }
    let last = b.on_kill(&mut log, "redjaw_scout");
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
#[ignore = "slow: loads the full rules and Veridia quest book"]
fn six_empty_saddles_rewards_the_guardian_after_the_approach_once() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let giver = "hester_fenn";
    let quest = "six_empty_saddles";
    assert_eq!(b.person(giver).unwrap().town, "wayfarers_rest");
    assert_eq!(b.can_take(&log, quest, 14), Err(QuestRefusal::TooLow(15)));
    let offer = b.say(r, &mut log, giver, "horses", &me(15)).unwrap();
    assert_eq!(offer.offer.as_deref(), Some(quest));
    b.accept(&mut log, quest, 15).unwrap();

    assert!(b.on_kill(&mut log, "stone_gargoyle").is_empty());
    b.on_reach(&mut log, "duskhollow_keep");
    assert!(b.on_kill(&mut log, "vane_man_at_arms").is_empty());
    b.on_kill(&mut log, "stone_gargoyle");
    let done = b.hail(r, &mut log, giver, &me(15)).unwrap();
    let Some(News::Completed { reward, .. }) = done.news.first() else {
        panic!("no reward from Hester: {done:?}");
    };
    assert!(reward.xp > 0.0 && reward.coin > 0);
    assert!(reward
        .standing
        .iter()
        .any(|(f, a)| f == "order_of_the_dawnwarden" && *a > 0.0));
    assert!(log.done.contains(quest));
    assert!(b.can_take(&log, quest, 15).is_err());
}

#[test]
fn malrik_six_places_laid_is_the_second_ride_and_pays_once() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let giver = "hester_fenn";
    let quest = "six_places_laid";
    assert!(b.can_take(&log, quest, 20).is_err());
    log.done.insert("six_empty_saddles".into());
    assert_eq!(b.can_take(&log, quest, 17), Err(QuestRefusal::TooLow(18)));
    let offer = b.say(r, &mut log, giver, "dinner bell", &me(20)).unwrap();
    assert_eq!(offer.offer.as_deref(), Some(quest));
    b.accept(&mut log, quest, 20).unwrap();
    assert!(b.on_kill(&mut log, "vane_man_at_arms").is_empty());
    b.on_kill(&mut log, "steward_malrik");
    let done = b.hail(r, &mut log, giver, &me(20)).unwrap();
    let Some(News::Completed { reward, .. }) = done.news.first() else {
        panic!("no supper with Hester: {done:?}");
    };
    assert!(reward.xp > 0.0 && reward.coin > 0);
    assert!(b.can_take(&log, quest, 20).is_err());
    assert!(b.hail(r, &mut log, giver, &me(20)).unwrap().news.is_empty());
}

#[test]
fn isolde_follows_malrik_and_pays_once() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let (giver, quest) = ("hester_fenn", "six_familiar_voices");
    assert!(b.can_take(&log, quest, 23).is_err());
    log.done.insert("six_places_laid".into());
    assert_eq!(b.can_take(&log, quest, 20), Err(QuestRefusal::TooLow(21)));
    let offer = b.say(r, &mut log, giver, "tower bell", &me(23)).unwrap();
    assert_eq!(offer.offer.as_deref(), Some(quest));
    b.accept(&mut log, quest, 23).unwrap();
    assert!(b.on_kill(&mut log, "haunted_tome").is_empty());
    b.on_kill(&mut log, "lady_isolde");
    let done = b.hail(r, &mut log, giver, &me(23)).unwrap();
    assert!(
        matches!(done.news.first(), Some(News::Completed { reward, .. })
        if reward.xp > 0.0 && reward.coin > 0)
    );
    assert!(b.can_take(&log, quest, 23).is_err());
    assert!(b.hail(r, &mut log, giver, &me(23)).unwrap().news.is_empty());
}

#[test]
fn the_vault_closes_hesters_fourth_ride_once() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let (giver, quest) = ("hester_fenn", "six_names_in_ink");
    assert!(b.can_take(&log, quest, 26).is_err());
    log.done.insert("six_familiar_voices".into());
    assert_eq!(b.can_take(&log, quest, 23), Err(QuestRefusal::TooLow(24)));
    let offer = b.say(r, &mut log, giver, "violet door", &me(24)).unwrap();
    assert_eq!(offer.offer.as_deref(), Some(quest));
    b.accept(&mut log, quest, 24).unwrap();
    assert!(b.on_kill(&mut log, "vane_plate_knight").is_empty());
    b.on_kill(&mut log, "baron_aldric_vane");
    let done = b.hail(r, &mut log, giver, &me(26)).unwrap();
    assert!(
        matches!(done.news.first(), Some(News::Completed { reward, .. })
        if reward.xp > 0.0 && reward.coin > 0 &&
            reward.standing.iter().any(|(f, n)| f == "order_of_the_dawnwarden" && *n > 0.))
    );
    assert!(b.can_take(&log, quest, 26).is_err());
    assert!(b.on_kill(&mut log, "baron_aldric_vane").is_empty());
    assert!(b.hail(r, &mut log, giver, &me(26)).unwrap().news.is_empty());
}

#[test]
fn a_quest_thing_drops_only_for_its_step_and_counts_in_the_bags() {
    let b = book();
    let mut log = QuestLog::default();
    let step = b.quest("the_cacklers_stones").unwrap().steps[0].clone();
    let fetish = step.quest_thing().expect("a quest thing");
    use solvane_rules::inventory::Thing;
    assert_eq!((fetish.kind.as_str(), fetish.value), ("quest", 0));
    assert!(Thing::Goods(fetish.clone()).quest_only());
    assert!(!Thing::Goods(rules().trophy("gnoll", 7)).quest_only());
    assert!(step.takes(&fetish) && !step.takes(&rules().trophy("gnoll", 7)));
    // Not on the quest: nothing drops.
    assert!(b.drops(&log, "redjaw_bone_cackler", &|_| 0).is_empty());
    log.done.insert("redjaws_by_the_road".into());
    b.accept(&mut log, "the_cacklers_stones", 10).unwrap();
    assert!(
        b.on_kill(&mut log, "redjaw_bone_cackler").is_empty(),
        "a kill alone counts nothing: the fetish must be looted"
    );
    let drops = b.drops(&log, "redjaw_bone_cackler", &|_| 0);
    assert_eq!(drops.len(), 1);
    assert_eq!(drops[0].thing, fetish);
    assert!(b.drops(&log, "redjaw_scout", &|_| 0).is_empty());
    // One in the bags: counted. Both: the step is done and no more drop.
    let news = b.on_items(&mut log, &|_| 1);
    assert_eq!(
        news,
        vec![News::Progress {
            quest: "the_cacklers_stones".into(),
            step: 0,
            have: 1,
            need: 2
        }]
    );
    assert!(b.on_items(&mut log, &|_| 1).is_empty(), "nothing changed");
    let news = b.on_items(&mut log, &|_| 2);
    assert!(news.contains(&News::Advanced {
        quest: "the_cacklers_stones".into(),
        step: 1
    }));
    assert!(b.drops(&log, "redjaw_bone_cackler", &|_| 2).is_empty());
    // One destroyed again: the step is open again, and they drop again.
    b.on_items(&mut log, &|_| 1);
    let a = &log.active["the_cacklers_stones"];
    assert_eq!((a.step, a.have), (0, 1));
    assert_eq!(b.drops(&log, "redjaw_bone_cackler", &|_| 1).len(), 1);
}

#[test]
fn trophies_a_quest_takes_are_wanted_before_and_while_it_runs() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let fang = r.trophy("gnoll", 12);
    let pelt = r.trophy("beast", 12);
    // Before the quest is taken: someone wants fangs; nobody wants pelts.
    assert_eq!(b.wanted(&log, &fang), Some(Wanted::Someone));
    assert_eq!(b.wanted(&log, &pelt), None);
    // Fangs never drop for the quest: they are ordinary loot.
    b.accept(&mut log, "fangs_for_the_yeomanry", 9).unwrap();
    assert!(b.drops(&log, "redjaw_scout", &|_| 0).is_empty());
    let step = &b.takes("fangs_for_the_yeomanry")[0];
    assert!(step.takes(&fang) && step.takes(&r.trophy("gnoll", 3)) && !step.takes(&pelt));
    // Two fangs already in the bags count at once.
    b.on_items(&mut log, &|s| if s.takes(&fang) { 2 } else { 0 });
    assert_eq!(
        b.wanted(&log, &fang),
        Some(Wanted::Now {
            title: "Fangs for the Yeomanry".into(),
            have: 2,
            need: 3
        })
    );
    assert!(b
        .journal_line(&log, "fangs_for_the_yeomanry")
        .unwrap()
        .ends_with("(2/3)"));
    // Not handed in before all three are there; then it is, and nobody wants fangs any more.
    let early = b.hail(r, &mut log, "maren_holt", &me(9)).unwrap();
    assert!(early.news.is_empty(), "{early:?}");
    b.on_items(&mut log, &|s| if s.takes(&fang) { 5 } else { 0 });
    let done = b.hail(r, &mut log, "maren_holt", &me(9)).unwrap();
    assert!(matches!(done.news.first(), Some(News::Completed { .. })));
    assert_eq!(b.wanted(&log, &fang), None);
}

#[test]
fn a_trophy_step_must_name_what_its_family_drops() {
    let mut file = book().file;
    let q = file
        .quests
        .iter_mut()
        .find(|q| q.id == "fangs_for_the_yeomanry")
        .unwrap();
    q.steps[0].item = Some("Gnoll Tooth".into());
    let e = QuestBook::new(file.clone(), rules()).unwrap_err();
    assert!(e.0.contains("Gnoll Fang"), "{}", e.0);
    let q = file
        .quests
        .iter_mut()
        .find(|q| q.id == "fangs_for_the_yeomanry")
        .unwrap();
    q.steps[0].trophy = Some("dragonkin_of_nowhere".into());
    assert!(QuestBook::new(file, rules()).is_err());
}

#[test]
fn explore_steps_count_places_in_order() {
    let b = book();
    let mut log = QuestLog::default();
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
fn the_abbot_contract_is_independent_of_the_evidence_choice() {
    let (b, r, who) = (book(), rules(), me(34));
    let mut log = QuestLog::default();
    let giver = "oren_vale";
    let quest = "the_last_benediction";
    let offer = b.say(r, &mut log, giver, "abbot", &who).unwrap();
    assert_eq!(offer.offer.as_deref(), Some(quest));
    b.accept(&mut log, quest, who.level).unwrap();
    b.accept(&mut log, "after_the_seal", who.level).unwrap();
    let clue = b.clues(&log).next().unwrap().to_owned();
    assert!(b.on_reach(&mut log, &clue).is_empty());
    assert!(b.on_discovery(&mut log, "unrelated").is_empty());
    assert!(b.on_kill(&mut log, "apothecary_general_corvus").is_empty());
    b.on_kill(&mut log, "abbot_veyn");
    let paid = b.hail(r, &mut log, giver, &who).unwrap();
    assert!(
        matches!(paid.news.as_slice(), [News::Completed { reward, .. }]
        if reward.coin > 0 && reward.xp == r.quest_xp(34, "boss").unwrap())
    );
    assert!(log.done.contains(quest));
    assert_eq!(log.active["after_the_seal"].step, 0);
}

#[test]
fn broken_content_is_refused_with_a_reason() {
    let text = std::fs::read_to_string(solvane_base::repo::data().join("world/veridia/quests.json")).unwrap();
    let mut base: QuestFile = serde_json::from_str(&text).unwrap();
    base.histories = book().file.histories;
    let refused = |f: QuestFile, needle: &str| {
        let e = QuestBook::new(f, rules()).expect_err("must be refused").0;
        assert!(e.contains(needle), "{e}");
    };
    let mut f = base.clone();
    f.people[0].hail.push_str(" Ask me about [nothing here].");
    refused(f, "no topic `nothing here`");
    let mut f = base.clone();
    let hunt = f.quests.iter_mut().flat_map(|q| &mut q.steps)
        .find(|s| s.kind == solvane_rules::quests::StepKind::Kill)
        .expect("a hunt");
    hunt.targets = vec!["unicorn".into()];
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
    let mut f = base.clone();
    f.quests[0].steps[0].fixture = Some("unrelated".into());
    refused(f, "only a discovery step");
    let mut f = base.clone();
    let step = f
        .quests
        .iter_mut()
        .flat_map(|q| &mut q.steps)
        .find(|s| s.fixture.is_some())
        .unwrap();
    step.count = 2;
    refused(f, "one fixture");
    let mut f = base;
    f.people[0].post = "castle".into();
    refused(f, "post `castle`");
}

/// Read the world records the host will actually use, including the starting towns.
fn world_data(file: &str) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(solvane_base::repo::data().join(file)).unwrap()).unwrap()
}

/// Every creature of a hand-built place that is there at each monster
/// density: its camps, its crews at home and on their rounds, its nests.
fn always_there(area: &serde_json::Value) -> Vec<&str> {
    let each = |v: &'static str| area[v].as_array().into_iter().flatten();
    let kept = |v: &&serde_json::Value| v["from"].as_str().is_none_or(|from| from == "low");
    let crews = each("crews").flat_map(|crew| {
        let pairs = crew["pairs"].as_array().into_iter().flatten().filter(kept);
        std::iter::once(&crew["home"]).chain(pairs)
    });
    let broods = each("nests").filter(kept).flat_map(|n| n["broods"].as_array().into_iter().flatten());
    each("camps")
        .chain(crews)
        .map(|group| &group["mobs"])
        .chain(broods)
        .flat_map(|mobs| mobs.as_array().unwrap())
        .map(|mob| mob["creature"].as_str().unwrap())
        .collect()
}

#[test]
fn veridias_objectives_have_real_places_and_encounters() {
    let b = book();
    let map = world_data("world/veridia/map.json");
    let places = map["places"].as_array().unwrap();
    for id in b.places() {
        assert!(places.iter().any(|p| p["id"] == id), "missing {id}");
    }
    let encounters = world_data("encounters.json");
    let peopled = solvane_base::files::read_folder::<serde_json::Value>(&solvane_base::repo::data().join("encounters")).unwrap();
    let creatures: std::collections::BTreeSet<_> = peopled.values().flat_map(always_there).collect();
    // Outside hand-built encounters each starter region supplies actual
    // camp recipes. A creature in another region won't satisfy this check.
    // A guaranteed keeper can be at the giver's town or at a town the
    // quest explicitly takes us to on the way. Random substitutes never count.
    // These sites exist independently of a region's optional camp recipes.
    let mut keepers = std::collections::BTreeSet::new();
    let mut substitutes = std::collections::BTreeMap::new();
    for (kind, foe) in [("hollows", "guardian"), ("delves", "climax")] {
        let sites = world_data(&format!("world/veridia/{kind}.json"));
        for site in sites["sites"].as_array().unwrap() {
            let town = site["town"].as_str().unwrap();
            let theme = site["theme"].as_str().unwrap();
            let target = encounters[kind][theme][foe].as_str().unwrap();
            keepers.insert((town.to_owned(), target.to_owned()));
            if kind == "hollows" {
                let level = site["level"].as_u64().unwrap() as u32;
                for named in encounters[kind][theme]["named"].as_array().unwrap() {
                    let name = named.as_str().unwrap();
                    if rules().boss(name).unwrap().level.abs_diff(level) <= 1 {
                        substitutes.insert((town.to_owned(), name.to_owned()), target.to_owned());
                    }
                }
            }
        }
    }
    // The occupied canopy is a fixed site above the town. Exclude optional
    // appearances so the postal route stays playable between Eclipses.
    let city = world_data("world/veridia/sylvaris.json");
    let night = city["night"].as_array().unwrap();
    let timed = city["eclipse"]["camps"].as_array().unwrap();
    let occupied = city["occupied"].as_array().unwrap();
    let sylvaris = places.iter().find(|p| p["id"] == "sylvaris").unwrap();
    for post in occupied {
        assert!(sylvaris["venues"].as_array().unwrap().iter().any(|v| v["id"] == post["venue"]));
    }
    for camp in city["camps"].as_array().unwrap().iter().chain(occupied) {
        if timed.contains(&camp["id"]) || night.contains(&camp["id"]) {
            continue;
        }
        let pairs = camp["named"].as_array();
        for (slot, mob) in camp["mobs"].as_array().unwrap().iter().enumerate() {
            if pairs.is_some_and(|p| p.iter().any(|pair| pair[0] == slot || pair[1] == slot)) {
                continue;
            }
            keepers.insert((
                "sylvaris".to_owned(),
                mob["creature"].as_str().unwrap().to_owned(),
            ));
        }
    }
    // The palace has fixed single-occupant posts, including two independent
    // doughlings. A similar-looking ooze in the sewers earns no credit.
    let house = world_data("world/veridia/thirteenth_hour.json");
    let posts = house["encounters"].as_array().unwrap();
    assert_eq!(posts.iter().filter(|p| p[3] == "th_doughling").count(), 2);
    for post in posts {
        keepers.insert(("cinderwick".to_owned(), post[3].as_str().unwrap().to_owned()));
    }
    // Both camps of a war front send their soldiers against each other.
    for war in world_data("world/veridia/fronts.json")["wars"].as_array().unwrap() {
        let mut soldiers = vec![];
        for side in war["sides"].as_array().unwrap() {
            let ranks = ["first", "second", "guards"].map(|r| side[r].as_array().unwrap());
            soldiers.extend(ranks.into_iter().flatten().chain([&side["champion"]]).map(|s| s[0].as_str().unwrap()));
        }
        for stretch in war["stretches"].as_array().unwrap() {
            for camp in stretch["camps"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()) {
                for kind in &soldiers {
                    let kind = stretch["instead"].get(kind).and_then(|k| k.as_str()).unwrap_or(kind);
                    keepers.insert((camp.to_owned(), kind.to_owned()));
                }
            }
        }
    }
    let mut local = std::collections::BTreeMap::new();
    for q in &b.file.quests {
        let additional = q.objectives.values().filter_map(|o| match &o.goal {
            solvane_rules::quests::Goal::Kill { target, .. } => Some(target),
            _ => None,
        });
        for id in q.steps.iter().flat_map(|step| &step.targets).chain(additional) {
            if creatures.contains(id.as_str()) {
                continue;
            }
            let town = &b.person(&q.giver).unwrap().town;
            // A named replacement counts only as an alternative to the
            // guaranteed guardian of that very hollow, on the same step.
            if let Some(base) = substitutes.get(&(town.clone(), id.clone())) {
                if q.steps.iter().any(|s| s.targets.contains(id) && s.targets.contains(base)) {
                    continue;
                }
            }
            let prior = q.steps.iter().take_while(|s| !s.targets.contains(id))
                .filter_map(|s| s.place.as_ref().or_else(|| s.to.as_ref().map(|to| &b.person(to).unwrap().town)));
            let stops: Vec<_> = std::iter::once(town).chain(prior).collect();
            if stops.iter().any(|place| keepers.contains(&((*place).clone(), id.clone()))) {
                continue;
            }
            // Life round the giver's town, or round a place or a person the quest led to before.
            let mut near = |town: &String| local.entry(town.clone()).or_insert_with(|| {
                let at = places.iter().find(|p| p["id"] == *town).unwrap();
                let region = at["region"].as_str().unwrap();
                let file = world_data(&format!("world/veridia/regions/{region}.json"));
                let mut ids = std::collections::BTreeSet::new();
                let rings = world_data("world/veridia/starter_rings.json");
                let local_groups = rings["towns"][town]["groups"]
                    .as_array()
                    .into_iter()
                    .flatten();
                let fixed = file["at_places"].as_array().into_iter().flatten();
                for camp in file["life"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .chain(local_groups)
                    .chain(fixed)
                {
                    let name = camp["recipe"].as_str().unwrap();
                    let recipe = world_data(&format!("areas/camps/{name}.json"));
                    for m in recipe["mobs"].as_array().unwrap() {
                        ids.insert(m["creature"].as_str().unwrap().to_owned());
                    }
                }
                ids
            }).contains(id);
            assert!(stops.iter().any(|at| near(at)), "{} needs {id} near {stops:?}", q.id);
        }
    }
}

#[test]
fn every_start_has_a_first_keyword_and_a_safe_local_round_trip() {
    let (r, b) = (rules(), book());
    let starts = world_data("world/veridia/starts.json");
    let looks = world_data("townsfolk.json");
    let arrivals: std::collections::BTreeSet<_> = starts["peoples"]
        .as_object()
        .unwrap()
        .values()
        .map(|s| (s["place"].as_str().unwrap(), s["spot"].as_str().unwrap()))
        .collect();
    let towns: std::collections::BTreeSet<_> = arrivals.iter().map(|(town, _)| *town).collect();
    assert!(towns.contains("cinderwick") && towns.contains("solkara") && towns.len() == 6);
    for (town, post) in arrivals {
        let local = |id: &str| {
            let p = b.person(id).unwrap();
            assert_eq!(p.town, town);
            assert!(p.trade.is_none() && p.serves.is_none());
            assert!(looks["givers"][id]["wear"]
                .as_array()
                .is_some_and(|v| !v.is_empty()));
        };
        let p = b.people_of(town).find(|p| p.post == "market").unwrap();
        local(&p.id);
        let mut log = QuestLog::default();
        // An arrival at the gate gets directions to the market giver and
        // the very keyword that opens the local level-one job.
        let referral = if post == "gate" {
            let gate = b.people_of(town).find(|p| p.post == "gate").unwrap();
            local(&gate.id);
            let hello = b.hail(r, &mut log, &gate.id, &me(1)).unwrap();
            let word = &hello.keywords[0];
            let directions = b.say(r, &mut log, &gate.id, word, &me(1)).unwrap();
            assert!(directions.text.contains(&p.name));
            assert!(directions.text.contains("market"));
            assert!(directions.offer.is_none());
            Some(word.clone())
        } else {
            assert_eq!(post, "market");
            None
        };
        let greeting = b.hail(r, &mut log, &p.id, &me(1)).unwrap();
        if let Some(word) = referral {
            assert_eq!(greeting.keywords[0], word);
        }
        let lead = b
            .say(r, &mut log, &p.id, &greeting.keywords[0], &me(1))
            .unwrap();
        let id = lead
            .offer
            .unwrap_or_else(|| panic!("no first job in {town}"));
        let q = b.quest(&id).unwrap();
        assert_eq!(q.level, 1);
        assert!(q.equipment, "{town} has no first upgrade");
        b.accept(&mut log, &id, 1).unwrap();
        for step in &q.steps {
            // No outside travel, shopping or combat needed before the first payment.
            let to = step.to.as_deref().unwrap();
            local(to);
            assert_ne!(to, p.id);
            b.hail(r, &mut log, to, &me(1)).unwrap();
        }
        let paid = b.hail(r, &mut log, &p.id, &me(1)).unwrap();
        assert!(log.done.contains(&id));
        assert!(
            matches!(paid.news.as_slice(), [News::Completed { reward, .. }] if reward.coin > 0 && reward.xp > 0.)
        );
        assert!(!paid.keywords.is_empty(), "no onward lead in {town}");
        assert!(b.hail(r, &mut log, &p.id, &me(1)).unwrap().news.is_empty());
    }
}

#[test]
fn both_sides_of_every_market_choice_pay_once_and_rejoin_after_a_save() {
    let (r, b) = (rules(), book());
    for (first, words, hunt, visit, goods, ending) in [
        (
            "one_badge_two_owners",
            ["charter", "crew"],
            "crabs",
            "soundings_at_salvage_beach",
            "plates",
            "auction",
        ),
        (
            "the_linnet_by_land",
            ["customs", "crew"],
            "seal",
            "the_lighthouse_watch",
            "wax",
            "verdict",
        ),
        (
            "one_bowl_short",
            ["lanterns", "silence"],
            "echo",
            "kits_way_home",
            "cord",
            "password",
        ),
        (
            "a_pie_for_twenty",
            ["hedge", "furrow"],
            "trampled",
            "a_song_for_the_stones",
            "twine",
            "harvest",
        ),
        (
            "the_full_jar",
            ["watch", "caravan"],
            "tracks",
            "the_water_road",
            "clay",
            "trial",
        ),
    ] {
        let start = b.quest(first).unwrap();
        let giver = &start.giver;
        let contact = start.steps[0].to.as_ref().unwrap();
        let mut factions = std::collections::BTreeSet::new();
        for word in words {
            // A character saved before choices existed has just the first return.
            let mut log: QuestLog =
                serde_json::from_value(serde_json::json!({"done":[first]})).unwrap();
            let offer = |log: &mut QuestLog, who: &str, key, level| {
                b.say(r, log, who, key, &me(level)).unwrap().offer.unwrap()
            };
            let id = offer(&mut log, giver, word, 1);
            let other = offer(
                &mut log,
                giver,
                if word == words[0] { words[1] } else { words[0] },
                1,
            );
            b.accept(&mut log, &other, 1).unwrap();
            assert!(matches!(
                b.accept(&mut log, &id, 1),
                Err(QuestRefusal::Chosen(_))
            ));
            b.abandon(&mut log, &other).unwrap();
            b.accept(&mut log, &id, 1).unwrap();
            // Every hunt waits for the choice, but for the one in the city everyone starts in:
            // there the first fight is on offer from the first visit.
            let early = b.say(r, &mut log, contact, hunt, &me(2)).unwrap().offer;
            assert_eq!(early.is_some(), first == "one_badge_two_owners");
            assert!(b
                .hail(r, &mut log, contact, &me(1))
                .unwrap()
                .keywords
                .iter()
                .any(|k| k == word));
            let paid = b.say(r, &mut log, contact, word, &me(1)).unwrap();
            let faction = b.quest(&id).unwrap().faction.as_ref().unwrap();
            factions.insert(faction);
            let Some(News::Completed { reward, .. }) = paid.news.last() else {
                panic!("{paid:?}")
            };
            assert!(reward
                .standing
                .iter()
                .any(|(f, delta)| f == faction && *delta > 0.0));
            // The two in-town errands leave some of level one for the hunt.
            let fraction = (r.quest_xp(1, &start.size).unwrap() + reward.xp) / r.xp_to_next(1);
            assert!((0.5..1.0).contains(&fraction), "{id} pays {fraction}");
            let mut log = serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap();
            assert!(matches!(
                b.accept(&mut log, &other, 5),
                Err(QuestRefusal::Chosen(_))
            ));
            assert!(b
                .say(r, &mut log, contact, word, &me(2))
                .unwrap()
                .news
                .is_empty());
            let hunt = offer(&mut log, contact, hunt, 1);
            b.accept(&mut log, &hunt, 1).unwrap();
            let q = b.quest(&hunt).unwrap();
            for _ in 0..2 {
                b.on_kill(&mut log, &q.steps[0].targets[0]);
            }
            b.hail(r, &mut log, q.turn_in.as_ref().unwrap_or(&q.giver), &me(3))
                .unwrap();
            assert!(log.done.contains(&hunt));
            let collect = offer(&mut log, giver, goods, 3);
            b.accept(&mut log, &collect, 3).unwrap();
            let step = &b.quest(&collect).unwrap().steps[0];
            assert_eq!(b.drops(&log, &step.targets[0], &|_| 0).len(), 1);
            b.on_items(&mut log, &|_| step.count);
            b.hail(r, &mut log, giver, &me(3)).unwrap();
            assert!(log.done.contains(&collect));
            assert!(b
                .say(r, &mut log, giver, ending, &me(5))
                .unwrap()
                .offer
                .is_none());
            b.accept(&mut log, visit, 3).unwrap();
            let q = b.quest(visit).unwrap();
            b.on_reach(&mut log, q.steps[0].place.as_ref().unwrap());
            b.hail(r, &mut log, &q.giver, &me(4)).unwrap();
            let last = offer(&mut log, giver, ending, 4);
            b.accept(&mut log, &last, 4).unwrap();
            b.say(r, &mut log, contact, ending, &me(4)).unwrap();
            b.hail(r, &mut log, giver, &me(4)).unwrap();
            assert!(log.done.contains(&last) && log.active.is_empty());
        }
        assert_eq!(factions.len(), 2);
    }
}

#[test]
fn the_good_aunt_keeps_serving_after_the_auction_and_pays_one_last_shift() {
    let (b, r) = (book(), rules());
    let (market, smith) = ("rissa_brass", "boro_rivet");
    // A pre-expansion save can reopen the trail without replaying the sale.
    let mut log = QuestLog::default();
    log.done.insert("the_cartels_mark".into());
    log.done.insert("the_price_of_a_kitchen".into());
    let ask = |log: &mut QuestLog, npc, word, level| {
        let q = b.say(r, log, npc, word, &me(level)).unwrap().offer.unwrap();
        b.accept(log, &q, level).unwrap();
    };
    let auction = b.say(r, &mut log, market, "auction", &me(6)).unwrap();
    assert!(auction.keywords.contains(&"ledger".to_string()));
    ask(&mut log, market, "invoice", 6);
    ask(&mut log, smith, "springs", 6);
    b.on_reach(&mut log, "contraband_cove");
    b.on_kill(&mut log, "penny_steam");
    b.on_reach(&mut log, "penny_springs");
    for id in ["nineteen_and_a_half", "the_singing_pipes"] {
        b.hail(r, &mut log, smith, &me(8)).unwrap();
        assert!(log.done.contains(id));
    }
    ask(&mut log, smith, "works", 9);
    ask(&mut log, smith, "clinker", 9);
    assert_eq!(
        b.can_take(&log, "clocking_off", 15),
        Err(QuestRefusal::NotYet)
    );
    b.on_reach(&mut log, "last_shift");
    b.on_kill(&mut log, "shift_clinker");
    b.hail(r, &mut log, smith, &me(11)).unwrap();
    b.hail(r, &mut log, smith, &me(11)).unwrap();
    ask(&mut log, market, "ridge", 11);
    ask(&mut log, market, "overtime", 12);
    b.on_kill(&mut log, "old_overtime");
    let paid = b.hail(r, &mut log, market, &me(15)).unwrap();
    assert_eq!(paid.keywords, ["hall", "galley"]);
    assert_eq!(log.active["a_hot_delivery"].step, 0);
    b.on_kill(&mut log, "slag_wing");
    b.hail(r, &mut log, market, &me(15)).unwrap();
    let mut factions = std::collections::BTreeSet::new();
    for (word, other) in [("hall", "galley"), ("galley", "hall")] {
        let mut own = log.clone();
        ask(&mut own, market, word, 15);
        let hail = b.hail(r, &mut own, smith, &me(15)).unwrap();
        assert!(hail.keywords.iter().any(|k| k == word));
        let receipt = b.say(r, &mut own, smith, word, &me(15)).unwrap();
        let Some(News::Completed { quest, .. }) = receipt.news.last() else {
            panic!("missing pay for {word}");
        };
        factions.insert(b.quest(quest).unwrap().faction.clone().unwrap());
        assert!(own.active.is_empty());
        assert!(b
            .say(r, &mut own, market, other, &me(15))
            .unwrap()
            .offer
            .is_none());
    }
    assert_eq!(factions.len(), 2);
}

#[test]
fn only_an_enchanter_can_unmask_the_seneschals_seal_at_the_market() {
    let (b, r) = (book(), rules());
    let mut log = QuestLog::default();
    log.done.insert("the_crews_mark".into());
    let (giver, quest) = ("rissa_brass", "the_cold_seal");
    b.accept(&mut log, quest, 5).unwrap();
    let mut mage = log.clone();
    let mut who = me(6);
    b.say(r, &mut log, giver, "wax", &who).unwrap();
    assert_eq!(log.active[quest].step, 0);
    b.on_kill(&mut log, "assay_weigh_master");
    b.hail(r, &mut log, giver, &who).unwrap();
    who.class = r.classes["enchanter"].name.clone();
    b.say(r, &mut mage, giver, "wax", &who).unwrap();
    assert!(mage.done.contains(quest));
    assert_eq!(mage, log);
}

#[test]
fn evidence_from_the_dead_or_under_oath_replaces_the_hunt_only_for_that_class() {
    let (r, b) = (rules(), book());
    for (class, word, wrong) in [
        ("paladin", "vigil", "wake"),
        ("necromancer", "wake", "vigil"),
    ] {
        let mut who = me(2);
        who.class = r.classes[class].name.clone();
        let mut log = QuestLog::default();
        log.done.insert("linnet_crew".into());
        b.accept(&mut log, "broken_seal", 2).unwrap();
        b.on_kill(&mut log, "wharf_rat");
        assert!(b
            .say(r, &mut log, "nellis_stern", wrong, &who)
            .unwrap()
            .news
            .is_empty());
        let proof = b.say(r, &mut log, "nellis_stern", word, &who).unwrap();
        assert!(matches!(proof.news.as_slice(), [News::Advanced { .. }]));
        assert!(b.on_kill(&mut log, "wharf_rat").is_empty());
        let reward = b.hail(r, &mut log, "ysolde_varre", &who).unwrap();
        assert!(matches!(reward.news.as_slice(), [News::Completed { .. }]));
        assert!(b
            .hail(r, &mut log, "ysolde_varre", &who)
            .unwrap()
            .news
            .is_empty());
    }
}

#[test]
fn the_scout_report_leads_through_the_three_real_bosses_and_back_to_supper() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let captain = "aldric_thorne";
    let last = "the_third_call";
    assert_eq!(b.can_take(&log, last, 16), Err(QuestRefusal::NotYet));
    for (level, word, place, next) in [
        (4, "gnolls", "split_tooth_ravine", "gnollcrag"),
        (7, "gnollcrag", "gnollcrag_warrens", "three calls"),
    ] {
        let offer = b.say(r, &mut log, captain, word, &me(level)).unwrap();
        let id = offer.offer.unwrap();
        b.accept(&mut log, &id, level).unwrap();
        b.on_reach(&mut log, place);
        let report = b.hail(r, &mut log, captain, &me(level)).unwrap();
        assert!(log.done.contains(&id));
        assert!(report.keywords.iter().any(|k| k == next));
    }
    assert_eq!(b.can_take(&log, last, 11), Err(QuestRefusal::TooLow(12)));
    let offer = b.say(r, &mut log, captain, "three calls", &me(12)).unwrap();
    assert_eq!(offer.offer.as_deref(), Some(last));
    b.accept(&mut log, last, 12).unwrap();
    assert!(b.on_kill(&mut log, "war_chief_ironmaw").is_empty());
    let encounters = world_data("encounters/gnollcrag_warrens.json");
    // Each of the three has a crew, and sits in its home.
    let crews = encounters["crews"].as_array().unwrap();
    for (index, (camp, level)) in [
        ("gnollcrag_watch_shrine", 13),
        ("gnollcrag_vats", 14),
        ("gnollcrag_war_hall", 16),
    ]
    .into_iter()
    .enumerate()
    {
        let targets = &b.quest(last).unwrap().steps[index].targets;
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(r.boss(target).unwrap().level, level);
        let mobs = crews.iter().find(|c| c["id"] == camp).unwrap()["home"]["mobs"]
            .as_array()
            .unwrap();
        assert!(mobs
            .iter()
            .any(|m| m["creature"] == target.as_str() && m["level"] == level));
        b.on_kill(&mut log, target);
        assert_eq!(log.active[last].step, index + 1);
        assert!(b.on_kill(&mut log, target).is_empty());
        log = serde_json::from_str(&serde_json::to_string(&log).unwrap()).unwrap();
    }
    let cook = "bryn_pine";
    assert!(b.hail(r, &mut log, cook, &me(16)).unwrap().news.is_empty());
    b.hail(r, &mut log, captain, &me(16)).unwrap();
    let final_reply = b.hail(r, &mut log, cook, &me(16)).unwrap();
    assert!(
        matches!(final_reply.news.as_slice(), [News::Completed { reward, .. }] if reward.xp == r.quest_xp(16, "boss").unwrap())
    );
    assert_eq!(b.can_take(&log, last, 16), Err(QuestRefusal::Done));
    assert!(b.hail(r, &mut log, cook, &me(16)).unwrap().news.is_empty());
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

#[test]
fn far_shores_errands_take_a_traveller_inland_and_home() {
    let (r, b) = (rules(), book());
    let routes: [(&str, &str, &[&str], &str); 3] = [
        ("tor_skell", "bowl", &[], "pella_salt"),
        ("eilin_silver", "fish", &["watch_tree_circle"], "whittle_post"),
        ("kett_shard", "shard", &["soot_glass_spire", "third_fire_circle"], "auntie_mer"),
    ];
    for (giver, word, places, witness) in routes {
        let mut log = QuestLog::default();
        let offer = b.say(r, &mut log, giver, word, &me(1)).unwrap().offer.unwrap();
        b.accept(&mut log, &offer, 1).unwrap();
        for place in places {
            assert!(!b.on_reach(&mut log, place).is_empty());
        }
        b.hail(r, &mut log, witness, &me(1)).unwrap();
        let end = b.hail(r, &mut log, giver, &me(1)).unwrap();
        assert!(end.news.iter().any(|n| matches!(n, News::Completed { .. })), "{end:?}");
    }
}

#[test]
fn the_harbour_copyist_accepts_one_delivery_after_the_leaf_is_recovered() {
    let (r, b) = (rules(), book());
    let erel = "erel_quay";
    assert_eq!(b.person(erel).unwrap().post, "harbour");
    let mut log = QuestLog::default();
    let say = |log: &mut QuestLog, word| b.say(r, log, erel, word, &me(3)).unwrap().offer;
    assert!(say(&mut log, "clean").is_none());
    let recovery = say(&mut log, "letters").unwrap();
    b.accept(&mut log, &recovery, 3).unwrap();
    assert_eq!(b.drops(&log, "glade_poacher", &|_| 0).len(), 1);
    b.on_items(&mut log, &|_| 1);
    b.hail(r, &mut log, erel, &me(3)).unwrap();
    assert!(log.done.contains(&recovery));
    for (word, other, witness) in [
        ("clean", "both", "miri_wick"),
        ("both", "clean", "whittle_post"),
    ] {
        let mut branch = log.clone();
        let delivery = say(&mut branch, word).unwrap();
        b.accept(&mut branch, &delivery, 3).unwrap();
        assert!(say(&mut branch, other).is_none());
        assert!(b.has_talk(witness), "no Talk button for {witness}");
        b.hail(r, &mut branch, witness, &me(3)).unwrap();
        b.hail(r, &mut branch, erel, &me(3)).unwrap();
        assert!(branch.done.contains(&delivery));
        assert!(say(&mut branch, other).is_none());
    }
}

#[test]
fn the_fjord_and_jungle_stories_work_through_local_desks() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    for (giver, word, level, witness) in [
        ("varda_nine", "guest", 1, Some("torren_stone")),
        ("orsa_trim", "lamp", 3, None),
        ("nemi_scale", "skins", 12, Some("sevi_ash")),
    ] {
        assert!(b.has_talk(giver));
        let id = b.say(r, &mut log, giver, word, &me(level)).unwrap().offer.unwrap();
        b.accept(&mut log, &id, level).unwrap();
        if word == "lamp" {
            assert!(!b.on_kill(&mut log, "lamp_wolf").is_empty());
            b.on_reach(&mut log, "lost_lamp_bend");
        }
        if word == "skins" {
            assert_eq!(b.drops(&log, "moulting_basilisk", &|_| 0).len(), 1);
            b.on_items(&mut log, &|_| 1);
        }
        if let Some(person) = witness {
            assert!(b.has_talk(person), "no Talk button for {person}");
            b.hail(r, &mut log, person, &me(level)).unwrap();
        }
        b.hail(r, &mut log, giver, &me(level)).unwrap();
        assert!(log.done.contains(&id), "could not turn in {id}");
    }
}

#[test]
fn the_hollow_sun_can_be_visited_in_stages_or_joined_at_the_watch() {
    let (r, b) = (rules(), book());
    let mut log = QuestLog::default();
    let smith = "ludo_tongs";
    assert!(b.can_take(&log, "the_second_hour", 10).is_ok());
    assert!(b.can_take(&log, "a_proper_sunset", 22).is_ok());
    for (level, word, target) in [
        (5, "brass", "brass_picker"),
        (8, "nix", "nix_sunpicker"),
        (13, "watch", "meret_last_watch"),
        (25, "sun", "solenne_unsetting"),
    ] {
        let offer = b.say(r, &mut log, smith, word, &me(level)).unwrap();
        let id = offer.offer.unwrap();
        b.accept(&mut log, &id, level).unwrap();
        if word == "brass" {
            assert!(b.drops(&log, "goblin_scavenger", &|_| 0).is_empty());
            assert_eq!(b.drops(&log, target, &|_| 0).len(), 1);
            b.on_items(&mut log, &|_| 1);
        } else {
            b.on_kill(&mut log, target);
        }
        b.hail(r, &mut log, smith, &me(level)).unwrap();
        assert!(log.done.contains(&id));
    }
}

#[test]
fn quest_paths_must_be_playable_from_a_clean_log() {
    let source = book().file;
    let reject = |change: fn(&mut QuestFile)| {
        let mut f = source.clone();
        change(&mut f);
        assert!(QuestBook::new(f, rules()).is_err());
    };
    reject(|f| f.people.iter_mut().find(|p| p.id == "rath_pilot").unwrap().hail = "[frame]".into());
    reject(|f| f.quests.iter_mut().flat_map(|q| &mut q.steps).find(|s| s.fixture.is_some()).unwrap().fixture = Some("typo".into()));
    reject(|f| f.quests.iter_mut().flat_map(|q| &mut q.steps).find(|s| s.to.is_some()).unwrap().count = 2);
    reject(|f| f.quests.iter_mut().flat_map(|q| &mut q.steps).find(|s| s.place.is_some()).unwrap().count = 2);
    reject(|f| {
        let (a,b) = f.quests.split_at_mut(1);
        a[0].requires.done.push(b[0].id.clone());
        b[0].requires.done.push(a[0].id.clone());
    });
    reject(|f| f.quests[0].requires.done = vec!["the_long_speech".into(), "the_public_frame".into()]);
    reject(|f| {
        let mut goods = f.quests.iter_mut().flat_map(|q| &mut q.steps).filter(|s| s.quest_thing().is_some());
        let name = goods.next().unwrap().item.clone();
        goods.next().unwrap().item = name;
    });
}

#[test]
fn quest_gear_matches_the_class_and_quest_even_for_late_returns() {
    let r = rules();
    let b = book();
    for class in r.classes.keys() {
        for id in [
            "the_linnet_by_land", "clocking_off", "a_proper_sunset", "the_empty_skin",
            "the_errant_star", "the_fourth_place", "a_kettle_for_the_sky",
        ] {
            let q = b.quest(id).unwrap();
            let items = r.loot(&solvane_rules::LootSource::Quest { class, quest: q }, 0).map(|d| d.items).unwrap();
            assert_eq!(items.len(), 3);
            for item in items {
                assert_eq!(item.ilvl, q.level);
                let tier = format!("{:?} {:?}", item.rarity, item.craft);
                let asked = match q.size.as_str() {
                    "normal" => "Common Fine",
                    "big" => "Uncommon Ordinary",
                    _ => "Rare Ordinary",
                };
                assert_eq!(tier, asked, "{id}");
                assert!(r.can_use(class, r.base(&item.base).unwrap()).unwrap());
            }
        }
    }
}

#[test]
fn both_testimonies_lead_to_different_walks_and_only_the_chosen_one() {
    let b = book();
    for (word, vote, open, locked) in [
        (
            "court",
            "the_long_speech",
            "the_courts_sightline",
            "the_first_apprentice",
        ),
        (
            "pilots",
            "the_public_frame",
            "the_first_apprentice",
            "the_courts_sightline",
        ),
    ] {
        let mut log = QuestLog::default();
        log.done.insert("a_witness_in_brass".into());
        b.accept(&mut log, vote, 6).unwrap();
        let reply = b.hail(rules(), &mut log, "rath_pilot", &me(6)).unwrap();
        assert!(reply.keywords.iter().any(|k| k == word));
        b.say(rules(), &mut log, "rath_pilot", word, &me(6))
            .unwrap();
        assert!(log.done.contains(vote));
        assert!(b.can_take(&log, locked, 6).is_err());
        b.accept(&mut log, open, 6).unwrap();
        for step in &b.quest(open).unwrap().steps {
            assert!(!b
                .on_reach(&mut log, step.place.as_deref().unwrap())
                .is_empty());
        }
        assert!(b.quest_pin(&log, 6, "irrai_gold"));
        b.hail(rules(), &mut log, "irrai_gold", &me(6)).unwrap();
        assert!(log.done.contains(open));
        assert!(b.can_take(&log, locked, 6).is_err());
    }
}

#[test]
fn the_offer_nearest_to_the_characters_level_is_the_one_that_counts() {
    use solvane_rules::quests::{off_level, QuestMark};
    let b = book();
    let log = QuestLog::default();
    let tilda = b.person("tilda_tin").unwrap();
    for level in 2..=20 {
        let open: Vec<u32> = (tilda.topics.values().filter_map(|t| t.offer.as_deref()))
            .filter(|id| b.can_take(&log, id, level).is_ok())
            .map(|id| b.quest(id).unwrap().level)
            .collect();
        let nearest = open.into_iter().min_by_key(|l| off_level(*l, level)).unwrap();
        assert_eq!(b.quest_mark(&log, level.into(), "tilda_tin", false), Some(QuestMark::Offer(nearest)));
    }
    // Old work never hides what fits, and of two equally far the harder one counts.
    assert_eq!(b.quest_mark(&log, 12.into(), "tilda_tin", false), Some(QuestMark::Offer(12)));
    assert!(off_level(11, 10) < off_level(9, 10));
}

#[test]
fn thornwall_and_the_caravan_road_can_be_completed_in_order() {
    use solvane_rules::quests::StepKind;
    let b = book();
    let mut log = QuestLog::default();
    for id in [
        "the_empty_coach",
        "room_on_the_box",
        "the_portrait_sitter",
        "where_the_dust_turns",
        "water_between_stones",
        "the_buried_river",
        "the_winter_line",
        "a_whistle_of_bone",
        "a_rider_under_water",
        "the_green_breath",
        "the_first_crack",
        "steam_in_the_snow",
        "the_high_water_mark",
        "under_a_second_sky",
    ] {
        let q = b.quest(id).unwrap();
        let speaker = me(q.level);
        let keyword = b
            .person(&q.giver)
            .unwrap()
            .topics
            .iter()
            .find(|(_, topic)| topic.offer.as_deref() == Some(id))
            .unwrap()
            .0;
        let offer = b
            .say(rules(), &mut log, &q.giver, keyword, &speaker)
            .unwrap();
        assert_eq!(offer.offer.as_deref(), Some(id));
        b.accept(&mut log, id, q.level).unwrap();
        for step in &q.steps {
            match step.kind {
                StepKind::Explore => {
                    assert!(!b
                        .on_reach(&mut log, step.place.as_deref().unwrap())
                        .is_empty());
                }
                StepKind::Kill => {
                    for _ in 0..step.count {
                        assert!(!b.on_kill(&mut log, &step.targets[0]).is_empty());
                    }
                }
                StepKind::Talk => {
                    b.hail(rules(), &mut log, step.to.as_deref().unwrap(), &speaker)
                        .unwrap();
                }
                _ => panic!("unhandled route for {id}"),
            }
        }
        b.hail(rules(), &mut log, &q.giver, &speaker).unwrap();
        assert!(log.done.contains(id), "{id}");
    }
}

#[test]
fn the_patrol_is_parallel_optional_and_paid_once_per_world_day() {
    use solvane_rules::quests::Access;
    let r = rules();
    let b = book();
    let id = "a_runners_boots";
    let p = "vek_sixcups";
    let q = b.quest(id).unwrap();
    let at = |day| Access { day, level: 6, ..Default::default() };
    let mut log = QuestLog::default();
    for day in [4, 5] {
        let offer = b.say_for(r, &mut log, p, "bounty", &me(6), at(day)).unwrap();
        assert_eq!(offer.offer.as_deref(), Some(id));
        b.accept(&mut log, id, at(day)).unwrap();
        if day == 4 {
            b.on_reach(&mut log, "red_scrub_flats");
            b.on_reach(&mut log, "hyena_gulch");
            assert!(b.on_reach(&mut log, "hyena_gulch").is_empty());
        }
        log = serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap();
        for _ in 0..3 {
            b.on_kill(&mut log, "war_hyena");
        }
        if day == 5 {
            assert!(b.hail_for(r, &mut log, p, &me(6), at(day)).unwrap().news.is_empty());
            assert!(!log.active[id].ready(q));
            b.on_reach(&mut log, "red_scrub_flats");
        }
        assert!(log.active[id].ready(q));
        let reply = b.hail_for(r, &mut log, p, &me(6), at(day)).unwrap();
        let [News::Completed { reward, .. }] = reply.news.as_slice() else { panic!("{reply:?}") };
        let base = b.reward(r, q).unwrap();
        assert_eq!(reward.xp, base.xp * if day == 4 { 2. } else { 1. });
        assert_eq!(reward.coin, base.coin);
        assert!(log.done.contains(id));
        log = serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap();
        assert_eq!(b.can_take(&log, id, at(day)), Err(QuestRefusal::Done));
        assert_eq!(b.can_take(&log, id, at(day - 1)), Err(QuestRefusal::Done));
    }
}

#[test]
fn every_offer_gate_applies_to_acceptance_too() {
    use solvane_rules::quests::{Access, StandingGate};
    let mut file = book().file;
    let id = "a_runners_boots";
    let req = &mut file.quests.iter_mut().find(|q| q.id == id).unwrap().requires;
    req.race = Some("orc".into());
    req.class = Some("warrior".into());
    req.standing = Some(StandingGate { faction: "iron_tusk_clans".into(), tier: Some("indifferently".into()), under: None });
    let b = QuestBook::new(file, rules()).unwrap();
    let high = [("iron_tusk_clans".to_string(), 1000.)].into_iter().collect();
    let low = [("iron_tusk_clans".to_string(), -3000.)].into_iter().collect();
    let eligible = Access { level: 6, day: 0, class: "warrior", race: "orc", standing: Some(&high) };
    let mut log = QuestLog::default();
    for blocked in [
        Access { race: "elf", ..eligible },
        Access { class: "wizard", ..eligible },
        Access { standing: Some(&low), ..eligible },
    ] {
        let reply = b.say_for(rules(), &mut log, "vek_sixcups", "bounty", &me(6), blocked).unwrap();
        assert!(reply.offer.is_none());
        assert_eq!(b.accept(&mut log, id, blocked), Err(QuestRefusal::NotYet));
    }
    assert!(b.accept(&mut log, id, eligible).is_ok());
}

#[test]
fn the_four_expeditions_pay_in_either_order_and_the_hunts_are_optional() {
    let (b, r) = (book(), rules());
    for (id, word) in [
        ("the_empty_skin", "scales"),
        ("the_errant_star", "astrolabe"),
        ("the_fourth_place", "supper"),
        ("a_kettle_for_the_sky", "whistle"),
    ] {
        let q = b.quest(id).unwrap();
        let base = b.reward(r, q).unwrap();
        let main = &q.steps[0].targets[0];
        let mut kills = vec![main.as_str()];
        let mut hunt = None;
        for obj in q.objectives.values() {
            let solvane_rules::quests::Goal::Kill { target, count: 1 } = &obj.goal else {
                panic!("{id} needs named opponents")
            };
            if obj.bonus_xp.is_some() {
                hunt = Some(target);
            } else {
                kills.push(target);
            }
        }
        assert_eq!(kills.len(), 3);
        for reverse in [false, true] {
            let mut log = QuestLog::default();
            let reply = b.say_for(r, &mut log, &q.giver, word, &me(60), 60.into()).unwrap();
            assert_eq!(reply.offer.as_deref(), Some(id));
            b.accept(&mut log, id, 60).unwrap();
            if reverse {
                kills.reverse();
            }
            for boss in &kills {
                assert!(!log.active[id].ready(q));
                b.on_kill(&mut log, boss);
            }
            assert!(log.active[id].ready(q));
            if let (true, Some(extra)) = (reverse, hunt) {
                b.on_kill(&mut log, extra);
            }
            let reply = b.hail_for(r, &mut log, &q.giver, &me(60), 60.into()).unwrap();
            let [News::Completed { reward, .. }] = reply.news.as_slice() else { panic!("{reply:?}") };
            assert_eq!(reward.xp > base.xp, reverse && hunt.is_some());
            assert_eq!(reward.coin, base.coin);
            assert!(log.done.contains(id));
        }
    }
}

#[test]
fn tivik_links_a_long_history_for_every_place_he_names() {
    let b = book();
    let tivik = b.person("tivik").expect("the historian");
    let linked: Vec<_> = tivik.topics.iter().filter(|(_, t)| t.history.is_some()).collect();
    assert!(linked.len() >= 60, "{} histories linked", linked.len());
    let mut log = QuestLog::default();
    for (k, t) in linked {
        let r = b.say(rules(), &mut log, "tivik", k, &me(10)).unwrap();
        assert_eq!(r.history, t.history, "{k}");
        let h = b.history(t.history.as_deref().unwrap()).unwrap();
        assert!(!h.era.is_empty() && h.paragraphs.len() >= 3, "{k}: the long history is thin");
    }
    // A topic may only link a history the continent has.
    let mut file = b.file.clone();
    let p = file.people.iter_mut().find(|p| p.id == "tivik").unwrap();
    p.topics.get_mut("valenport").unwrap().history = Some("atlantis".into());
    assert!(QuestBook::new(file, rules()).is_err());
    let mut bare = b.file.clone();
    bare.histories = Default::default();
    assert!(QuestBook::new(bare, rules()).is_err(), "links need the histories");
}

/// Tivik is the one to ask about history (Arnd, 2026-12-21), so he must know the world as the game
/// has it: every settlement and dungeon has a history he can open, and a dungeon's history names
/// whoever holds its deepest room. A new place or a new master means a new line in
/// world_bible/07_histories_of_places.md.
#[test]
fn tivik_knows_every_settlement_and_dungeon_as_it_is_now() {
    let b = book();
    let histories = b.histories();
    let tivik = b.person("tivik").expect("the historian");
    for h in histories.iter() {
        let opened = tivik.topics.values().any(|t| t.history.as_deref() == Some(h.id.as_str()));
        assert!(opened, "no topic of Tivik's opens the history `{}`", h.id);
    }
    let map: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(solvane_base::repo::data().join("world/veridia/map.json")).expect("map.json"),
    )
    .expect("map.json parses");
    let mut places: Vec<String> = map["places"]
        .as_array()
        .expect("places")
        .iter()
        .filter(|p| matches!(p["kind"].as_str(), Some("settlement" | "dungeon")))
        .map(|p| p["id"].as_str().expect("id").to_string())
        .collect();
    let bestiary = &rules().bestiary;
    places.extend(bestiary.dungeons.iter().map(|d| d.id.clone()));
    for place in &places {
        assert!(
            histories.iter().any(|h| h.covers(place)),
            "Tivik has no history of `{place}`: write one in world_bible/07_histories_of_places.md"
        );
    }
    let short = |name: &str| {
        let name = name.split(',').next().unwrap_or(name).trim().to_lowercase();
        name.strip_prefix("the ").map(str::to_string).unwrap_or(name)
    };
    for d in &bestiary.dungeons {
        let bosses: Vec<_> =
            bestiary.bosses.iter().filter(|x| x.dungeon.as_deref() == Some(d.id.as_str())).collect();
        let Some(top) = bosses.iter().map(|x| x.level).max() else { continue };
        let told: String = histories
            .iter()
            .filter(|h| h.covers(&d.id))
            .map(|h| h.text().to_lowercase())
            .collect::<Vec<_>>()
            .join("\n");
        let deepest: Vec<_> = bosses.iter().filter(|x| x.level == top).map(|x| x.name.as_str()).collect();
        assert!(
            deepest.iter().any(|name| told.contains(&short(name))),
            "Tivik's history of `{}` does not name {deepest:?}, who holds it now",
            d.id
        );
    }
}

/// A dungeon installs its marks under the bare id its file gives them. A step
/// that names one in any other way can never be done.
#[test]
fn what_a_quest_looks_for_in_a_dungeon_stands_there() {
    let b = book();
    let mut marks = std::collections::BTreeSet::new();
    let mut dungeons = vec![];
    for entry in std::fs::read_dir(solvane_base::repo::data().join("dungeons")).unwrap() {
        let path = entry.unwrap().path();
        let file: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let fittings = file["fittings"].as_array().into_iter().flatten();
        marks.extend(fittings.filter(|f| f["kind"] == "mark" || f["kind"] == "door").map(|f| f["id"].as_str().unwrap().to_owned()));
        dungeons.push(path.file_stem().unwrap().to_str().unwrap().to_owned());
    }
    let mut in_dungeons = 0;
    for (q, id) in b.file.quests.iter().flat_map(|q| q.steps.iter().filter_map(move |s| Some((&q.id, s.fixture.as_ref()?)))) {
        if marks.contains(id) {
            in_dungeons += 1;
            continue;
        }
        // The rest are put up by the game's own code, under a site's name.
        let (site, _) = id.split_once('/').unwrap_or_else(|| panic!("{q}: no dungeon has a mark `{id}`"));
        assert!(site == "underways" || !dungeons.iter().any(|d| d == site), "{q}: `{id}` is no mark of {site}");
    }
    assert!(in_dungeons >= 20, "{in_dungeons}");
}

/// The Loom-Key's first two chapters: what the character has done so far.
fn before(quest: &str) -> QuestLog {
    let b = book();
    let mut log = QuestLog::default();
    let mut open = b.quest(quest).unwrap().requires.done.clone();
    while let Some(id) = open.pop() {
        open.extend(b.quest(&id).unwrap().requires.done.iter().cloned());
        log.done.insert(id);
    }
    log
}

#[test]
fn the_loom_key_story_runs_from_the_drawer_to_the_forged_key() {
    let b = book();
    let chain = [
        "the_drawer_that_hums", "an_ear_on_the_line", "orders_without_a_name", "what_the_steppe_heard",
        "a_question_for_the_dwarves", "twelve_nursery_lamps", "the_oath_on_the_anvil", "names_in_the_choir",
        "leave_this_one_out", "what_orelian_was_promised", "sold_by_the_pound", "a_tree_round_a_nail",
        "eleven_returned_it", "the_unfinished_sentence", "the_best_watched_table",
    ];
    assert_eq!(rules().endgame.access.story, chain[0]);
    let mut log = QuestLog::default();
    for (i, id) in chain.iter().enumerate() {
        let level = b.quest(id).unwrap().level;
        for later in &chain[i + 1..] {
            assert_eq!(b.can_take(&log, later, 60), Err(QuestRefusal::NotYet), "{later} before {id}");
        }
        if *id == "what_orelian_was_promised" {
            assert_eq!(b.can_take(&log, id, level), Err(QuestRefusal::NotYet), "his desk comes down after him");
            log.done.insert("the_last_address".into());
        }
        assert_eq!(b.can_take(&log, id, level), Ok(()), "{id}");
        log.done.insert((*id).into());
    }
    // The last piece lies at both ends of the table: one door, not both.
    let (king, dragon) = ("the_kings_end", "the_dragons_end");
    for (mine, other) in [(king, dragon), (dragon, king)] {
        assert_eq!(b.can_take(&log, mine, 58), Ok(()), "{mine}");
        let mut log = log.clone();
        b.accept(&mut log, mine, 58).unwrap();
        assert!(b.can_take(&log, other, 58).is_err(), "{other} beside {mine}");
        assert!(!b.on_seal(&mut log, "seal_of_the_crown").is_empty(), "{mine}");
        assert!(log.active[mine].ready(b.quest(mine).unwrap()), "{mine}");
        // Four pieces in hand, whoever had the last one: now they can be one.
        let forged = &rules().endgame.access.forged_by;
        assert!(b.can_take(&log, forged, 60).is_err(), "{mine} is not paid yet");
        log.active.remove(mine);
        log.done.insert(mine.into());
        assert_eq!(b.can_take(&log, forged, 60), Ok(()), "after {mine}");
    }
}

#[test]
fn every_piece_of_the_loom_key_has_a_quest_and_a_lead_before_it() {
    let b = book();
    for s in &rules().endgame.access.seals {
        let lead = &s.lead.as_ref().unwrap_or_else(|| panic!("{}: no lead", s.id)).quest;
        let takes: Vec<_> =
            b.file.quests.iter().filter(|q| q.steps.iter().any(|t| t.seal.as_ref() == Some(&s.id))).collect();
        assert!(!takes.is_empty(), "{}: nobody asks for it", s.id);
        for q in takes {
            // Walk the story back from the quest: the lead is known by then.
            let mut before = vec![q];
            let mut found = false;
            while let Some(q) = before.pop() {
                found |= &q.id == lead;
                before.extend(q.requires.done.iter().map(|d| b.quest(d).unwrap()));
            }
            assert!(found, "{} before {}", lead, q.id);
        }
    }
}

#[test]
fn a_seal_counts_whenever_it_was_earned() {
    let b = book();
    let (quest, seal) = ("the_oath_on_the_anvil", "seal_of_the_forge");
    // On the quest: Thorek's fall is what it waits for, and nothing else is.
    let mut log = before(quest);
    b.accept(&mut log, quest, 30).unwrap();
    assert_eq!(log.active[quest].step, 0);
    assert_eq!(b.destination(&log, quest), Some(solvane_rules::quests::Destination::Place("sunken_forge_of_bel_khaz")));
    assert!(b.on_seal(&mut log, "no_such_seal").is_empty());
    assert!(!b.on_seal(&mut log, seal).is_empty());
    assert_eq!(log.active[quest].step, 1);
    assert!(b.on_seal(&mut log, seal).is_empty(), "a piece is earned once");
    // Before it: nobody has to beat him twice.
    let mut early = before(quest);
    assert!(b.on_seal(&mut early, seal).is_empty());
    b.accept(&mut early, quest, 30).unwrap();
    assert_eq!(early.active[quest].step, 1);
}

#[test]
fn a_story_step_names_a_seal_that_exists() {
    let text = std::fs::read_to_string(solvane_base::repo::data().join("world/veridia/quests.json")).unwrap();
    let mut f: QuestFile = serde_json::from_str(&text).unwrap();
    f.histories = book().file.histories;
    let step = f.quests.iter_mut().flat_map(|q| &mut q.steps).find(|s| s.seal.is_some()).unwrap();
    step.seal = Some("seal_of_cheese".into());
    let e = QuestBook::new(f, rules()).expect_err("must be refused").0;
    assert!(e.contains("unknown seal"), "{e}");
}
