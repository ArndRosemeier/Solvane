//! Give existing residents a conversation without copying their posts,
//! services or appearance into a second catalogue.
use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Underways {
    dialogue: Vec<Dialogue>,
    quest: QuestDef,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dialogue {
    person: String,
    hail: String,
    keyword: String,
    topic: Topic,
}

impl QuestFile {
    pub(super) fn add_underways(&mut self, path: &Path) -> Result<(), LoadError> {
        let extra: Underways = read_file(path)?;
        for d in extra.dialogue {
            let p = self
                .people
                .iter_mut()
                .find(|p| p.id == d.person && p.town == "cinderwick")
                .ok_or_else(|| {
                    LoadError(format!("{}: no {} in Cinderwick", path.display(), d.person))
                })?;
            if p.topics.contains_key(&d.keyword) {
                return Err(LoadError(format!(
                    "{}: {} already answers [{}]",
                    path.display(),
                    p.id,
                    d.keyword
                )));
            }
            p.hail.push(' ');
            p.hail.push_str(&d.hail);
            p.topics.insert(d.keyword, d.topic);
        }
        self.quests.push(extra.quest);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LootSource;
    use std::{path::PathBuf, sync::OnceLock};

    const QUEST: &str = "great_cheese_robbery";
    const CORA: &str = "cora_cork";
    const PAX: &str = "pax_bell";

    fn data() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    fn pilot() -> (&'static Rules, &'static QuestBook) {
        static DATA: OnceLock<(Rules, QuestBook)> = OnceLock::new();
        let (r, b) = DATA.get_or_init(|| {
            let r = Rules::load(data()).unwrap();
            let b = QuestBook::load_with_underways(data().join("world/veridia/quests.json"), &r)
                .unwrap();
            (r, b)
        });
        (r, b)
    }

    #[test]
    fn only_the_pilot_offers_cheese_and_it_keeps_both_services() {
        let (r, pilot) = pilot();
        let path = data().join("world/veridia/quests.json");
        let base = QuestBook::load(&path, r).unwrap();
        assert!(base.quest(QUEST).is_none());
        assert_eq!(base.file.people.len(), pilot.file.people.len());
        for (person, word) in [(CORA, "cheese"), (PAX, "wheel")] {
            let p = pilot.person(person).unwrap();
            let old = base.person(person).unwrap();
            assert!(pilot.has_talk(person) && !old.topics.contains_key(word));
            assert!(p.topics.contains_key(word) && p.hail.starts_with(&old.hail));
            assert_eq!(p.post, old.post);
        }
        assert!(pilot.person(CORA).unwrap().independent_merchant());
        assert_eq!(
            pilot.person(PAX).unwrap().serves.as_deref(),
            Some("innkeeper")
        );
        let extra = path.with_file_name("underways_quests.json");
        let mut duplicate = pilot.file.clone();
        let err = duplicate.add_underways(&extra).unwrap_err();
        assert!(err.0.contains("already answers"));
        let mut missing = base.file;
        missing.people.retain(|p| p.id != PAX);
        assert!(missing.add_underways(&extra).unwrap_err().0.contains(PAX));
    }

    #[test]
    fn wheel_evidence_then_pax_then_cora_pays_each_character_once() {
        let (r, b) = pilot();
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
    fn every_calling_can_take_the_job_and_wear_its_gear_at_three() {
        let (r, b) = pilot();
        let log = QuestLog::default();
        for race in r.races.keys() {
            for class in r.classes_of(race).unwrap() {
                b.can_take(
                    &log,
                    QUEST,
                    Access {
                        level: 3,
                        class,
                        race,
                        ..Default::default()
                    },
                )
                .unwrap();
            }
        }
        let quest = b.quest(QUEST).unwrap();
        for class in r.classes.keys() {
            let gear = r
                .loot(&LootSource::Quest { class, quest }, 0)
                .unwrap()
                .items;
            assert_eq!(gear.len(), 3);
            for g in gear {
                assert!(
                    g.required_level <= 3 && r.can_use(class, r.base(&g.base).unwrap()).unwrap(),
                    "{class}: {}",
                    g.name
                );
            }
        }
    }
}
