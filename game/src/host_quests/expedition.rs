//! Exercise the real dialogue, personal discoveries, kill credit and reward
//! review against an open-water host. Terrain and the return siphon have
//! their own survey. Here the marker heights are deliberately synthetic.
use super::tests::{host, kill};
use crate::host::{Event, Host, Kit, OpenGround, Publisher};
use crate::intent::{Intent, PlayerId};
use solvane_rules::quests::{dives, fixtures::SHUTTER, StepKind};

const DESK: [f32; 3] = [0., 3., 0.];

fn survey(h: &mut Host) {
    for id in ["tilda_tin", "old_fenn", "tivik", "cora_cork", "boro_rivet"] {
        h.set_quest_person(id, DESK);
    }
    for f in dives::finds() {
        let [x, z] = f.at;
        if !matches!(f.id.as_str(), "coast/hatch" | "coast/return") {
            h.install_find(f, [x, if f.wet { -4. } else { 1. }, z], None)
                .unwrap();
        }
    }
}

fn accept(h: &mut Host, who: PlayerId, id: &str) {
    let book = h.quests().unwrap();
    let giver = book.quest(id).unwrap().giver.clone();
    let word = book
        .person(&giver)
        .unwrap()
        .topics
        .iter()
        .find(|(_, t)| t.offer.as_deref() == Some(id))
        .unwrap()
        .0
        .clone();
    h.put_player(who, DESK, 0.);
    h.water_report(who, false, false);
    h.apply_intent(who, Intent::converse(&giver, Some(word)));
    assert!(
        h.take_events().iter().any(|e| matches!(&e.event,
        Event::Said{who:w,reply} if *w==who && reply.offer.as_deref()==Some(id))),
        "{id} not offered"
    );
    h.apply_intent(who, Intent::AcceptQuest(id.into()));
    assert!(h.player(who).unwrap().kit.quests.active.contains_key(id));
}

fn inspect(h: &mut Host, who: PlayerId, id: &str) {
    let at = h.quest_fixture(id).unwrap();
    let wet = dives::find(id).unwrap().wet;
    h.put_player(who, at, 0.);
    h.water_report(who, wet, wet);
    h.apply_intent(who, Intent::Interact(id.into()));
    assert!(
        h.player(who).unwrap().kit.discovered.contains(id),
        "missing {id}"
    );
    h.quest_places_reached();
}

fn finish(h: &mut Host, who: PlayerId, id: &str) {
    let book = h.quests().unwrap();
    let at = book.turn_in_of(book.quest(id).unwrap()).to_owned();
    assert_eq!(
        book.current_contact(&h.player(who).unwrap().kit.quests, id),
        Some(at.as_str()),
        "{id}"
    );
    h.put_player(who, DESK, 0.);
    h.water_report(who, false, false);
    h.apply_intent(who, Intent::converse(&at, None));
    assert!(
        h.take_events().iter().any(|e| matches!(&e.event,
        Event::Said{who:w,reply} if *w==who && reply.review==[id])),
        "no review for {id}"
    );
    h.apply_intent(
        who,
        Intent::Converse {
            person: at,
            keyword: None,
            choices: vec![(id.into(), 0)],
        },
    );
    assert!(
        h.player(who).unwrap().kit.quests.done.contains(id),
        "{id} unpaid"
    );
}

#[test]
#[ignore = "slow: all fourteen classes through discovery and equipment review twice"]
fn every_calling_can_reach_pella_with_or_without_a_contract() {
    let mut h = host();
    survey(&mut h);
    let classes = &solvane_rules::test_rules().classes;
    assert_eq!(classes.len(), 14);
    for class in classes.keys() {
        for found_first in [false, true] {
            let who = h
                .join_as(
                    format!("{class}-{found_first}"),
                    Kit::new(class, "human", 2),
                    DESK,
                    0.,
                )
                .unwrap();
            let id = "third_member";
            if !found_first {
                accept(&mut h, who, id);
            }
            for marker in ["coast/wreck", "coast/lease"] {
                h.put_player(who, h.quest_fixture(marker).unwrap(), 0.);
                h.water_report(who, true, false);
                h.apply_intent(who, Intent::Interact(marker.into()));
                assert!(!h.player(who).unwrap().kit.discovered.contains(marker));
                inspect(&mut h, who, marker);
                h.breath_tick(1.);
            }
            if found_first {
                accept(&mut h, who, id);
                // One ordered discovery per tick, including after leaving the site.
                h.quest_places_reached();
                h.quest_places_reached();
            }
            finish(&mut h, who, id);
        }
    }
}

fn adventure(h: &mut Host, who: PlayerId, id: &str) {
    let steps = h.quests().unwrap().quest(id).unwrap().steps.clone();
    accept(h, who, id);
    for s in steps {
        match s.kind {
            StepKind::Discover => inspect(h, who, s.fixture.as_deref().unwrap()),
            StepKind::Talk => {
                h.put_player(who, DESK, 0.);
                h.water_report(who, false, false);
                h.apply_intent(who, Intent::converse(s.to.as_deref().unwrap(), s.keyword));
            }
            StepKind::Kill => {
                h.put_player(who, [0., -5., 0.], 0.);
                h.water_report(who, true, true);
                kill(h, who, &s.targets[0]);
                h.apply_intent(who, Intent::AutoAttack(false));
            }
            _ => panic!("unhandled dive objective in {id}"),
        }
    }
    finish(h, who, id);
}

// The quest grants knowledge only. What it teaches must be cast through the
// same intent and produce the ordinary ability and status events.
fn perform_lesson(h: &mut Host, me: PlayerId, id: &str) {
    use solvane_rules::data::TargetKind;
    use solvane_rules::fight::FightEvent;
    let unit = h.player(me).unwrap().unit;
    let action = h.fight().unit(unit).ability(id).unwrap();
    let on_self = (action.effects.statuses.iter()).find(|s| s.pastime.is_some()).map(|s| s.id.clone());
    let ticks = (action.cast / h.rules().combat.tick).ceil() as usize + 2;
    // A power for a fight is for a fight: that it works is the rules' own test.
    if action.target == TargetKind::Enemy {
        return;
    }
    h.apply_intent(me, Intent::UseAbility(id.into()));
    for _ in 0..ticks {
        h.tick();
    }
    let events = h.take_events();
    assert!(events.iter().any(|e| matches!(&e.event,
        Event::Fight(FightEvent::Used { unit: u, ability, .. })
            if *u == unit && ability == id)), "no cast for {id}");
    if let Some(status) = on_self {
        assert!(events.iter().any(|e| matches!(&e.event,
            Event::Fight(FightEvent::StatusOn { unit: u, status: s, from })
                if *u == unit && *from == unit && *s == status)), "no effect for {id}");
    }
}

#[test]
fn the_hall_lesson_cannot_be_bought_or_scribed_and_the_hand_in_teaches_it() {
    use crate::host::{Lore, ServiceOp, XpFrom};
    use solvane_rules::services::Offer;

    let mut h = host();
    survey(&mut h);
    let r = h.rules();
    for class in r.classes.keys() {
        let (id, q) = h.quests().unwrap().field_lessons(class).next().unwrap();
        let (id, q) = (id.to_owned(), q.clone());
        h.set_quest_person(&q.giver, DESK);
        h.set_quest_person(q.steps[1].to.as_deref().unwrap(), DESK);
        let me = h.join_as(class, Kit::new(class, "human", 11), DESK, 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        let lore = |h: &Host| {
            let desk = h.desk(me, &q.giver).unwrap();
            assert!(desk.talk);
            desk.lessons.iter().find(|l| l.ability == id).unwrap().lore
        };
        assert_eq!(lore(&h), Lore::Quest);
        h.grant_xp(me, r.xp_to_next(11), XpFrom::Quest { id: "test".into() });
        let cost = h.inventory(me).unwrap().coin();
        let scroll = r.scroll(class, &id).unwrap();
        assert!(h.can_scribe(me, &scroll).is_err());
        assert_eq!(lore(&h), Lore::Quest);
        h.apply_intent(me, Intent::Service(ServiceOp {
            person: q.giver.clone(), offer: Offer::Train, ability: Some(id.clone()),
        }));
        assert_eq!(cost, h.inventory(me).unwrap().coin());
        h.complete_field_lesson(me, &q.id);
        assert!(h.fight().unit(unit).ability(&id).is_none());
        adventure(&mut h, me, &q.id);
        assert!(h.fight().unit(unit).ability(&id).is_some());
        assert_eq!(lore(&h), Lore::Known);
        assert!(h.take_events().iter().any(|e| matches!(&e.event,
            Event::Trained { who, ability, paid: 0 } if *who == me && *ability == id)));
        perform_lesson(&mut h, me, &id);
    }
}

#[test]
#[ignore = "slow: fourteen contracts with equipment, personal clues and three fights"]
fn the_diving_society_leads_from_bucket_to_regulator() {
    let mut h = host();
    survey(&mut h);
    let me = h
        .join_as("Fia", Kit::new("warrior", "human", 8), DESK, 0.)
        .unwrap();
    for id in [
        "bucket_brigade",
        "third_member",
        "salt_delivery",
        "two_left_boots",
        "crab_union",
        "ocean_window",
        "up_for_air",
        "lower_copper",
        "bell_beneath",
        "negotiations",
        "green_account",
        "last_collector",
        "sound_the_rim",
        "second_ocean",
    ] {
        adventure(&mut h, me, id);
        // A marked reading at 2.4 m comes into reach only after earning
        // the goggles. Nothing can be read from the surface.
        if matches!(id, "crab_union" | "ocean_window") {
            let mut feet = h.quest_fixture("coast/pipe").unwrap();
            feet[0] += 2.4;
            h.put_player(me, feet, 0.);
            h.water_report(me, true, false);
            assert_eq!(h.near_mechanism(me), None);
            h.water_report(me, true, true);
            assert_eq!(
                h.near_mechanism(me),
                (id == "ocean_window").then_some("coast/pipe")
            );
        }
    }
    h.water_report(me, true, true);
    h.breath_tick(120.);
    assert_eq!(h.player(me).unwrap().swim.breath_used_s, 0.);
}

#[test]
fn the_answer_is_personal_even_for_a_late_guest_in_a_repaired_world() {
    let mut h = host();
    survey(&mut h);
    let who = h
        .join_as("Odo", Kit::new("ranger", "human", 21), DESK, 0.)
        .unwrap();
    adventure(&mut h, who, "lower_copper");
    adventure(&mut h, who, "bell_beneath");
    let echo = "coast/echo";
    let at = h.quest_fixture(echo).unwrap();
    h.put_player(who, at, 0.);
    h.water_report(who, true, true);
    h.apply_intent(who, Intent::Interact(echo.into()));
    assert!(!h.player(who).unwrap().kit.discovered.contains(echo));
    h.restore_fixtures(&[SHUTTER.to_owned()]);
    let kit = &mut h.players.get_mut(&who).unwrap().kit;
    kit.quests.done.insert("the_second_stroke".into());
    let visitor = kit.clone();
    adventure(&mut h, who, "third_stroke");
    let late = h.join_as("Ita", visitor, DESK, 0.).unwrap();
    let snap = Publisher::new().snapshot(&h, 0.);
    let mut guest =
        Host::from_snapshot(h.rules, OpenGround, "Cinderwick", vec![], None, &snap, late).unwrap();
    survey(&mut guest);
    assert!(guest.mechanism_open(SHUTTER));
    assert!(!guest.player(late).unwrap().kit.discovered.contains(echo));
    guest.put_player(late, at, 0.);
    guest.water_report(late, true, true);
    assert_eq!(guest.near_mechanism(late), Some(echo));
    adventure(&mut h, late, "third_stroke");
}

#[test]
fn the_bucket_gets_the_key_after_tilda_finishes_speaking() {
    let mut h = host();
    survey(&mut h);
    let at = h.quest_fixture("coast/bucket").unwrap();
    let who = h
        .join_as("Fia", Kit::new("warrior", "human", 1), at, 0.)
        .unwrap();
    let tilda = [-1801.4, at[1], 3766.4];
    h.set_quest_person("tilda_tin", tilda);
    let distance = super::interaction_distance(at, tilda);
    assert!(distance < super::TALK_M);
    let people = [(distance, "tilda_tin")];
    let mut talk = crate::talk_click::TalkClick::default();
    let nearby = || h.inspection_distance(who, None);
    assert_eq!(talk.near_before_inspection(people, nearby), None);
    talk.clicked("tilda_tin");
    assert_eq!(
        talk.near_before_inspection(people, nearby).as_deref(),
        Some("tilda_tin")
    );
    assert!(talk.take_press());
    assert_eq!(talk.near(people).as_deref(), Some("tilda_tin"));
    assert_eq!(talk.near_before_inspection(people, nearby), None);
    inspect(&mut h, who, "coast/bucket");
    assert_eq!(
        talk.near_before_inspection(people, || h.inspection_distance(who, None))
            .as_deref(),
        Some("tilda_tin")
    );
    let note = Some([at[0], at[2]]);
    assert_eq!(
        talk.near_before_inspection(people, || h.inspection_distance(who, note)),
        None
    );
}
