use super::*;
use solvane_rules::quests::{Active, Speaker};
use solvane_rules::test_rules;

fn book() -> QuestBook {
    QuestBook::load(
        solvane_base::repo::data().join("world/veridia/quests.json"),
        test_rules(),
    )
    .unwrap()
}

fn speaker(class: &str) -> Speaker {
    Speaker {
        name: "Ash".into(),
        people: "Human".into(),
        class: class.into(),
        level: 60,
    }
}

#[test]
fn rissa_shows_two_open_jobs_on_arrival_and_follow_ups_only_once_earned() {
    let b = book();
    let p = b.person("rissa_brass").unwrap();
    let mut log = QuestLog::default();
    let list = rows(&b, &log, 1.into(), p);
    assert_eq!(list[0].quest.title, "One Badge, Two Owners");
    assert_eq!(list[1].quest.id, "waterproof_contract");
    assert!(list[..2]
        .iter()
        .all(|r| r.quest.level == 1 && r.caption() == "Available"));
    assert!(list[2..].iter().all(|r| r.action(&p.id).is_none()));
    // Follow-ups stay out of the list, whatever the player's level.
    let brass = |log: &QuestLog, level: u32| {
        let list = rows(&b, log, level.into(), p);
        let row = list.iter().find(|r| r.quest.id == "brass_in_the_bilge");
        row.map(|r| (r.quest.level, r.caption().to_owned()))
    };
    for level in [1, 60] {
        let list = rows(&b, &log, level.into(), p);
        assert!(list.iter().all(|r| b.unlocked(&log, r.quest)));
        assert!(list.iter().all(|r| r.quest.id != "the_crews_mark"));
        assert_eq!(brass(&log, level), None);
    }
    let text = dialogue(&p.hail, p, &list);
    assert!(text.contains("badge") && !text.contains("[badge]") && text.contains("[passage]"));
    log.done.insert(list[0].quest.id.clone());
    let next = rows(&b, &log, 1.into(), p);
    assert_eq!(
        next.iter()
            .filter(|r| r.caption().contains("choose one"))
            .count(),
        2
    );
    b.accept(&mut log, "the_crews_mark", 1).unwrap();
    let taken = rows(&b, &log, 1.into(), p);
    assert!(taken.iter().all(|r| r.quest.id != "the_cartels_mark"));
    assert!(taken
        .iter()
        .any(|r| r.quest.id == "the_crews_mark" && r.state == State::Active));
    assert_eq!(brass(&log, 4), None);
    log.active.clear();
    log.done.insert("the_crews_mark".into());
    assert_eq!(brass(&log, 1), Some((4, "Needs level 3".into())));
    assert_eq!(brass(&log, 3), Some((4, "Available".into())));
}

#[test]
fn every_job_has_a_direct_preview_without_accepting() {
    let b = book();
    let who = speaker("Monk");
    for q in &b.file.quests {
        let mut log = QuestLog::default();
        log.done.extend(q.requires.done.iter().cloned());
        if let Some(group) = &q.requires.after_choice {
            let prior = b
                .file
                .quests
                .iter()
                .find(|p| p.requires.choice.as_ref() == Some(group))
                .unwrap();
            log.done.insert(prior.id.clone());
        }
        // Somebody the giver would have.
        let stands = q.requires.standing.iter().map(|gate| {
            let min = |tier: &String| test_rules().tier_min(tier);
            let score = gate.tier.as_ref().map(min).or(gate.under.as_ref().map(|t| min(t) - 1.0));
            (gate.faction.clone(), score.unwrap_or(0.0))
        });
        let standing = stands.collect();
        let class = q.requires.class.as_deref().unwrap_or("monk");
        let access = Access { class, standing: Some(&standing), ..who.level.into() };
        let p = b.person(&q.giver).unwrap();
        let list = rows(&b, &log, access, p);
        let row = list.iter().find(|r| r.quest.id == q.id).unwrap();
        let Some(Intent::Converse {
            keyword: Some(key), ..
        }) = row.action(&p.id)
        else {
            panic!("{}", q.id)
        };
        let reply = b.say_for(test_rules(), &mut log, &p.id, &key, &who, access).unwrap();
        assert_eq!(reply.offer.as_ref(), Some(&q.id));
        assert!(log.active.is_empty());
    }
}

#[test]
fn continue_is_bound_to_the_selected_errand_and_step_at_a_shared_speaker() {
    let b = book();
    let p = b.person("pax_bell").unwrap();
    let mut log = QuestLog::default();
    for (id, step) in [
        ("the_missing_verse", 0),
        ("the_flying_weight", 1),
        ("payment_in_kind", 1),
    ] {
        log.active.insert(
            id.into(),
            Active {
                step,
                ..Default::default()
            },
        );
    }
    let list = rows(&b, &log, 10.into(), p);
    assert_eq!(list.iter().filter(|r| r.caption() == "Continue").count(), 3);
    let selected = list
        .iter()
        .find(|r| r.quest.id == "the_missing_verse")
        .unwrap();
    let Some(Intent::Converse {
        keyword: Some(key), ..
    }) = selected.action(&p.id)
    else {
        panic!()
    };
    for _ in 0..2 {
        b.say(test_rules(), &mut log, &p.id, &key, &speaker("Monk"))
            .unwrap();
        assert!(log.active.values().all(|a| a.step == 1));
    }
}

#[test]
fn class_witness_and_daily_reset_follow_the_current_player() {
    let b = book();
    let mut log = QuestLog::default();
    log.active.insert("the_cold_seal".into(), Active::default());
    let p = b.person("rissa_brass").unwrap();
    let access = Access {
        level: 10,
        class: "enchanter",
        ..Default::default()
    };
    let list = rows(&b, &log, access, p);
    let Some(Intent::Converse {
        keyword: Some(key), ..
    }) = list[0].action(&p.id)
    else {
        panic!()
    };
    assert_eq!(list[0].caption(), "Continue");
    b.say(test_rules(), &mut log, &p.id, &key, &speaker("Monk"))
        .unwrap();
    assert_eq!(log.active["the_cold_seal"].step, 0);
    b.say(test_rules(), &mut log, &p.id, &key, &speaker("Enchanter"))
        .unwrap();
    assert!(log.done.contains("the_cold_seal"));
    let id = "a_runners_boots";
    log.done.insert(id.into());
    log.paid_day.insert(id.into(), 8);
    let vek = b.person("vek_sixcups").unwrap();
    for day in [8, 9] {
        let list = rows(&b, &log, Access { day, ..access }, vek);
        assert_eq!(
            list.iter()
                .any(|r| r.quest.id == id && r.action(&vek.id).is_some()),
            day == 9
        );
    }
}

#[test]
#[ignore = "slow: opens the game skin and routes pointer events through multiple book frames"]
fn click_a_quest_in_rissas_book_without_using_a_word() {
    use crate::host::{Kit, OpenGround};
    use engine::egui::{self, Pos2};
    use std::sync::Arc;
    let book = Arc::new(book());
    let mut host = Host::new(test_rules(), OpenGround, "Cinderwick", vec![]);
    host.set_quests(book.clone());
    let person = "rissa_brass";
    host.set_quest_person(person, [0.; 3]);
    let me = host
        .join_as("Newcomer", Kit::new("monk", "human", 1), [0.; 3], 0.)
        .unwrap();
    let mut panel = QuestUi::new(
        &solvane_base::repo::game().join("ui"),
        test_rules(),
        Default::default(),
    )
    .unwrap();
    let mut frame = Frame {
        dt: 0.05,
        time: 1.,
        fps: 20.,
        width: 1600,
        height: 900,
        aspect: 16. / 9.,
        first: false,
        input: Default::default(),
        ui: Default::default(),
        sim: Default::default(),
    };
    host.apply_intent(me, Intent::converse(person, None));
    let ctx = frame.ui.ctx().clone();
    ctx.begin_pass(Default::default());
    frame
        .ui
        .skin(&panel.skin, frame.time)
        .preload(&["img/vellum.webp"])
        .unwrap();
    let _ = ctx.end_pass();
    let mut click = |panel: &mut QuestUi, host: &mut Host, at: Option<Pos2>| {
        for i in 0..10 {
            for event in host.take_events() {
                panel.on_event(&event.event, me, &book, frame.time);
            }
            let mut events = vec![];
            if let Some(pos) = at.filter(|_| i == 8) {
                events.push(egui::Event::PointerMoved(pos));
                for pressed in [true, false] {
                    events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    });
                }
            }
            ctx.begin_pass(egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(1600., 900.))),
                events,
                time: Some(frame.time as f64),
                ..Default::default()
            });
            for intent in panel.draw(&frame, &book, host, me, Some(person)) {
                host.apply_intent(me, intent);
            }
            let _ = ctx.end_pass();
            frame.time += frame.dt;
        }
    };
    click(&mut panel, &mut host, Some(pos2(490., 378.))); // Below the two open jobs.
    assert_eq!(panel.offer(), None);
    // What a newcomer can take soon fits one page.
    click(&mut panel, &mut host, Some(pos2(700., 768.)));
    assert_eq!(panel.offer_page, 0);
    click(&mut panel, &mut host, Some(pos2(490., 300.))); // Second offer.
    click(&mut panel, &mut host, None);
    assert_eq!(panel.offer(), Some("waterproof_contract"));
    assert!(host.player(me).unwrap().kit.quests.active.is_empty());
    click(&mut panel, &mut host, Some(pos2(490., 220.))); // Compare without accepting.
    click(&mut panel, &mut host, None);
    assert_eq!(panel.offer(), Some("one_badge_two_owners"));
    let take_y = 65. + panel.talk_h - 116.;
    click(&mut panel, &mut host, Some(pos2(1100., take_y)));
    click(&mut panel, &mut host, None);
    let active = &host.player(me).unwrap().kit.quests.active;
    assert!(active.contains_key("one_badge_two_owners"));
    assert_eq!(active.len(), 1);
    // The page now says where to go, and one button sets off.
    let way_y = 65. + panel.talk_h - 116.;
    click(&mut panel, &mut host, Some(pos2(1100., way_y)));
    assert!(!panel.open());
    // Handing in: pick the first piece, take it, and wear it from the same page.
    host.player_mut_for_test(me).kit.quests.active.get_mut("one_badge_two_owners").unwrap().step = 1;
    host.apply_intent(me, Intent::converse(person, None));
    click(&mut panel, &mut host, None);
    let row_y = |panel: &QuestUi, from_end: f32| 80. + panel.talk_h - from_end;
    let claim_y = row_y(&panel, 121.);
    click(&mut panel, &mut host, Some(pos2(1230., claim_y - 180.)));
    assert_eq!(panel.pages.reward, Some(0));
    click(&mut panel, &mut host, Some(pos2(1230., claim_y)));
    click(&mut panel, &mut host, None);
    assert!(host.player(me).unwrap().kit.quests.done.contains("one_badge_two_owners"));
    let piece = panel.earned.1[0].clone();
    let wears = |host: &Host| host.inventory(me).unwrap().worn_iter().any(|w| w.item.name == piece);
    assert!(!wears(&host));
    // "Wear it now" stands under her closing words, however many lines they take:
    // up the empty page from below, the first thing a click meets.
    let mut y = 560.;
    while !wears(&host) && y > 380. {
        click(&mut panel, &mut host, Some(pos2(1100., y)));
        click(&mut panel, &mut host, None);
        y -= 30.;
    }
    assert!(wears(&host), "no click under her words puts {piece} on");
}

#[test]
fn the_work_nearest_to_the_readers_level_comes_first() {
    let b = book();
    let p = b.person("tilda_tin").unwrap();
    for (level, first) in [(3, 3), (6, 6), (12, 12), (40, 12)] {
        let list = rows(&b, &QuestLog::default(), level.into(), p);
        let offers: Vec<u32> = (list.iter().filter(|r| matches!(r.state, State::Offer(_))))
            .map(|r| r.quest.level)
            .collect();
        assert_eq!(offers[0], first);
        assert!(offers.is_sorted_by_key(|l| off_level(*l, level)));
    }
}
