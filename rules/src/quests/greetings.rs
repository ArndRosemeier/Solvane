//! An ordinary hail can open with a line for the visitor. The speaker's
//! existing topics and the quest log supply all the context it needs.

use super::*;

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Greeting {
    /// A races.json id, or a quest paid to this character.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    pub say: String,
}

impl Greeting {
    pub(super) fn check(
        &self,
        person: &str,
        rules: &Rules,
        quests: &BTreeMap<String, usize>,
    ) -> Result<(), LoadError> {
        let err = |why: String| LoadError(format!("{person}: greeting {why}"));
        if self.say.trim().is_empty() || (self.race.is_none() && self.after.is_none()) {
            return Err(err("needs a line and a race or completed quest".into()));
        }
        if let Some(id) = &self.race {
            if !rules.races.contains_key(id) {
                return Err(err(format!("names unknown race `{id}`")));
            }
        }
        if let Some(id) = &self.after {
            if !quests.contains_key(id) {
                return Err(err(format!("names unknown quest `{id}`")));
            }
        }
        Ok(())
    }
}

impl Person {
    pub(super) fn greeting(
        &self,
        rules: &Rules,
        log: &QuestLog,
        who: &Speaker,
        race: &str,
    ) -> Option<&str> {
        self.greetings.iter().find_map(|line| {
            let named = line.race.as_deref().is_none_or(|id| {
                // A host supplies the exact id. Plain hail() has only the displayed people.
                if race.is_empty() {
                    rules.races.get(id).is_some_and(|r| r.name == who.people)
                } else {
                    id == race
                }
            });
            let paid = line.after.as_ref().is_none_or(|id| log.done.contains(id));
            (named && paid).then_some(line.say.as_str())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RISSA: &str = "rissa_brass";
    const BORO: &str = "boro_rivet";
    const BADGE: &str = "one_badge_two_owners";

    #[test]
    fn ten_welcomes_at_the_scales_leave_the_badge_optional() {
        let (r, b) = catalogue();
        let mut lines = BTreeSet::new();
        let mut log = QuestLog::default();
        for (race, people) in &r.races {
            let who = Speaker {
                name: "Rill".into(),
                level: 1,
                people: people.name.clone(),
                ..Default::default()
            };
            let access = Access {
                level: 1,
                race,
                ..Default::default()
            };
            let greeting = b.hail_for(r, &mut log, RISSA, &who, access).unwrap();
            assert!(greeting.text.contains("Rill"));
            assert!(greeting.news.is_empty() && greeting.offer.is_none());
            assert_eq!(greeting.keywords[0], "badge");
            assert!(greeting.keywords.iter().any(|k| k == "passage"));
            assert_eq!(b.hail(r, &mut log, RISSA, &who).unwrap(), greeting);
            assert!(lines.insert(greeting.text), "duplicate welcome for {race}");
            let job = b
                .say_for(r, &mut log, RISSA, "badge", &who, access)
                .unwrap();
            assert_eq!(job.offer.as_deref(), Some(BADGE));
            assert_eq!(log, QuestLog::default());
        }
        assert_eq!(lines.len(), 10);
    }

    #[test]
    fn rissa_remembers_each_paid_claim_on_the_next_visit_and_after_reload() {
        let (r, b) = catalogue();
        let who = Speaker {
            people: "Goblin".into(),
            level: 1,
            ..Default::default()
        };
        let mut log = QuestLog::default();
        b.accept(&mut log, BADGE, 1).unwrap();
        b.hail(r, &mut log, BORO, &who).unwrap();
        let receipt = b.hail(r, &mut log, RISSA, &who).unwrap();
        assert_eq!(receipt.keywords, ["charter", "crew"]);
        let choice = b.hail(r, &mut log, RISSA, &who).unwrap();
        assert!(choice.text.contains("Fixed wages"));
        for (word, id, memory) in [
            ("charter", "the_cartels_mark", "Cartel"),
            ("crew", "the_crews_mark", "night crew"),
        ] {
            let mut personal = log.clone();
            b.accept(&mut personal, id, 1).unwrap();
            assert_eq!(b.hail(r, &mut personal, RISSA, &who).unwrap(), choice);
            b.say(r, &mut personal, BORO, word, &who).unwrap();
            let next = b.hail(r, &mut personal, RISSA, &who).unwrap();
            assert!(next.text.contains(memory) && next.news.is_empty());
            assert_eq!(next.keywords[0], "beach");
            let mut restored =
                serde_json::from_slice(&serde_json::to_vec(&personal).unwrap()).unwrap();
            assert_eq!(b.hail(r, &mut restored, RISSA, &who).unwrap(), next);
            assert_eq!(b.hail(r, &mut log, RISSA, &who).unwrap(), choice);
        }
    }

    #[test]
    fn a_bad_greeting_cannot_hide_a_broken_reference() {
        let (r, b) = catalogue();
        let mut copy = b.clone();
        let at = copy.people[RISSA];
        let first = &mut copy.file.people[at].greetings[0];
        first.after = Some("missing_claim".into());
        assert!(copy
            .check_dialogue(r)
            .unwrap_err()
            .0
            .contains("missing_claim"));
        let first = &mut copy.file.people[at].greetings[0];
        first.after = None;
        first.race = Some("missing_race".into());
        assert!(copy
            .check_dialogue(r)
            .unwrap_err()
            .0
            .contains("missing_race"));
        let first = &mut copy.file.people[at].greetings[0];
        first.race = Some("human".into());
        first.say = "Ask about [tallysheet].".into();
        assert!(copy.check_dialogue(r).unwrap_err().0.contains("tallysheet"));
    }
}
