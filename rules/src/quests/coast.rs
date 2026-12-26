//! Play each surface outing through the same keyword, progress and payment
//! calls the host makes. New arrivals can start with either salvage claim.
use super::*;

const RESIDENTS: [&str; 6] = [
    "lix_shade",
    "bim_bright",
    "old_fenn",
    "slip_plumb",
    "oona_fizz",
    "vela_velvet",
];

fn outings(b: &QuestBook) -> impl Iterator<Item = &QuestDef> {
    b.file
        .quests
        .iter()
        .filter(|q| RESIDENTS.contains(&q.giver.as_str()))
        // Fenn also sends divers to the Blue Hole and salt beds.
        .filter(|q| {
            !matches!(
                q.id.as_str(),
                "sound_the_rim" | "green_account" | "second_ocean"
            )
        })
}

fn do_step(b: &QuestBook, log: &mut QuestLog, who: &Speaker, s: &Step) {
    match s.kind {
        StepKind::Talk => {
            let at = s.to.as_deref().unwrap();
            let word = s.keyword.as_deref().unwrap();
            let reply = b.say(crate::test_rules(), log, at, word, who).unwrap();
            assert!(reply.text.contains(s.reply.as_deref().unwrap()));
        }
        StepKind::Kill => {
            for _ in 0..s.count {
                b.on_kill(log, &s.targets[0]);
            }
        }
        StepKind::Explore => {
            b.on_reach(log, s.place.as_deref().unwrap());
        }
        StepKind::Discover => {
            b.on_discovery(log, s.fixture.as_deref().unwrap());
        }
        StepKind::Seal => {
            b.on_seal(log, s.seal.as_deref().unwrap());
        }
        StepKind::Collect => {
            for target in &s.targets {
                let drops = b.drops(log, target, &|_| 0);
                assert_eq!(drops.len(), 1);
                assert_eq!(drops[0].thing, s.quest_thing().unwrap());
            }
            b.on_items(log, &|_| s.count);
        }
    }
}

#[test]
fn the_surface_outings_pay_once_from_both_sides_of_the_auction() {
    let (r, b) = catalogue();
    for claim in ["the_cartels_mark", "the_crews_mark"] {
        let mut log = QuestLog::default();
        for id in ["one_badge_two_owners", claim] {
            log.done.insert(id.into());
        }
        let mut paid = BTreeSet::new();
        // Come back after each lead. The order in the file need not be story order.
        while let Some(q) = outings(b).find(|q| b.can_take(&log, &q.id, q.level).is_ok()) {
            let who = Speaker {
                level: q.level,
                ..Default::default()
            };
            let giver = b.person(&q.giver).unwrap();
            let (word, _) = giver
                .topics
                .iter()
                .find(|(_, t)| t.offer.as_ref() == Some(&q.id))
                .unwrap();
            let reply = b.say(r, &mut log, &q.giver, word, &who).unwrap();
            assert_eq!(reply.offer.as_ref(), Some(&q.id));
            b.accept(&mut log, &q.id, q.level).unwrap();
            for (index, step) in q.steps.iter().enumerate() {
                assert_eq!(log.active[&q.id].step, index, "{}", q.id);
                do_step(b, &mut log, &who, step);
            }
            let at = b.turn_in_of(q);
            assert_eq!(b.current_contact(&log, &q.id), Some(at));
            let hand_in = b.hail(r, &mut log, at, &who).unwrap();
            assert!(
                matches!(&hand_in.news[..], [News::Completed { quest,reward }]
                if quest == &q.id && reward.coin > 0 && reward.xp > 0.),
                "{}",
                q.id
            );
            if q.id == "the_sixth_receipt" {
                assert_eq!(
                    hand_in.text.contains("night crew"),
                    claim == "the_crews_mark"
                );
            }
            assert!(paid.insert(&q.id));
            assert!(b.hail(r, &mut log, at, &who).unwrap().news.is_empty());
        }
        assert_eq!(paid.len(), outings(b).count());
        assert!(paid.len() >= 24);
        assert!(log.done.contains("a_deeper_lease"));
    }
}

#[test]
fn every_calling_can_offer_its_own_evidence_in_place_of_a_hunt() {
    let (r, b) = catalogue();
    let mut heard = BTreeSet::new();
    for q in outings(b) {
        for (index, step) in q.steps.iter().enumerate() {
            for w in &step.witnesses {
                let mut log = QuestLog::default();
                log.done.extend(q.requires.done.iter().cloned());
                b.accept(&mut log, &q.id, q.level).unwrap();
                let mut who = Speaker {
                    level: q.level,
                    ..Default::default()
                };
                for prior in &q.steps[..index] {
                    do_step(b, &mut log, &who, prior);
                }
                let mut ordinary = log.clone();
                b.say(r, &mut log, &w.to, &w.keyword, &who).unwrap();
                assert_eq!(log, ordinary);
                who.class = r.classes[&w.class].name.clone();
                let reply = b.say(r, &mut log, &w.to, &w.keyword, &who).unwrap();
                assert!(reply.text.contains(&w.reply));
                do_step(b, &mut ordinary, &who, step);
                // A witness who also takes the job back can pay at once.
                if log.done.contains(&q.id) {
                    b.hail(r, &mut ordinary, &w.to, &who).unwrap();
                }
                assert_eq!(log, ordinary, "{}", w.class);
                heard.insert(&w.class);
            }
        }
    }
    assert_eq!(heard, r.classes.keys().collect());
}

/// Four of the first hour's jobs once sent a newcomer after the same crabs and
/// five after the same rats and oozes (Arnd, 2026-12-26). Now a creature is
/// asked for by two early jobs of Cinderwick at most, and the crabs by one.
#[test]
fn no_early_job_of_cinderwick_repeats_a_quarry_a_third_time() {
    let (_, b) = catalogue();
    let mut asks: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let early = (b.file.quests.iter())
        .filter(|q| q.level <= 5 && b.person(&q.giver).unwrap().town == "cinderwick");
    for q in early {
        for t in q.steps.iter().flat_map(|s| &s.targets).collect::<BTreeSet<_>>() {
            asks.entry(t).or_default().push(&q.id);
        }
    }
    assert_eq!(asks["shore_crab"], ["teeth_of_the_comb"]);
    for (quarry, jobs) in asks {
        assert!(jobs.len() <= 2, "{quarry}: {jobs:?}");
    }
}
