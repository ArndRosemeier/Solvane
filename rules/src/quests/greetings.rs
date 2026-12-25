//! An ordinary hail can open with a line for the visitor. The speaker's
//! existing topics and the quest log supply all the context it needs.

use super::*;

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Greeting {
    /// A races.json id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// A quest this character can hand in now, before collecting payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready: Option<String>,
    /// How this character stands with a faction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<StandingGate>,
    /// This line is all they say: the usual hail does not follow.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alone: bool,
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
        if self.say.trim().is_empty()
            || (self.race.is_none()
                && self.after.is_none()
                && self.ready.is_none()
                && self.standing.is_none())
        {
            return Err(err(
                "needs a line and a race, standing, ready quest or completed quest".into(),
            ));
        }
        if let Some(gate) = &self.standing {
            rules.check_gate(gate).map_err(|e| err(e.0))?;
        }
        if let Some(id) = &self.race {
            if !rules.races.contains_key(id) {
                return Err(err(format!("names unknown race `{id}`")));
            }
        }
        for id in self.after.iter().chain(&self.ready) {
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
        book: &QuestBook,
        log: &QuestLog,
        who: &Speaker,
        access: Access<'_>,
    ) -> Option<&Greeting> {
        let race = access.race;
        self.greetings.iter().find(|line| {
            let named = line.race.as_deref().is_none_or(|id| {
                // A host supplies the exact id. Plain hail() has only the displayed people.
                if race.is_empty() {
                    rules.races.get(id).is_some_and(|r| r.name == who.people)
                } else {
                    id == race
                }
            });
            let paid = line.after.as_ref().is_none_or(|id| log.done.contains(id));
            let ready = line.ready.as_ref().is_none_or(|id| {
                log.active
                    .get(id)
                    .zip(book.quest(id))
                    .is_some_and(|(a, q)| a.ready(q))
            });
            let stands = line.standing.as_ref().is_none_or(|gate| {
                let score = access.standing.and_then(|s| s.get(&gate.faction));
                score.is_some_and(|s| gate.lets(*s, |t| rules.tier_min(t)))
            });
            named && paid && ready && stands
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
    fn boro_sends_you_back_in_person_until_rissa_pays() {
        let (r, b) = catalogue();
        let who = Speaker {
            level: 1,
            ..Default::default()
        };
        let mut log = QuestLog::default();
        let ordinary = b.hail(r, &mut log, BORO, &who).unwrap();
        let directions = |text: &str| {
            for clue in ["east", "Salvage Road", "Rissa Brass", "market scales"] {
                assert!(text.contains(clue), "missing {clue} in {text}");
            }
        };
        b.accept(&mut log, BADGE, 1).unwrap();
        let first = b.hail(r, &mut log, BORO, &who).unwrap();
        directions(&first.text);
        assert_eq!(b.current_contact(&log, BADGE), Some(RISSA));
        directions(&b.journal_line(&log, BADGE).unwrap());
        let mut restored = serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap();
        let reminder = b.hail(r, &mut restored, BORO, &who).unwrap();
        directions(&reminder.text);
        assert!(reminder.news.is_empty());
        assert_eq!(reminder.keywords, ordinary.keywords);
        assert_eq!(restored, log);
        b.hail(r, &mut restored, RISSA, &who).unwrap();
        assert_eq!(b.hail(r, &mut restored, BORO, &who).unwrap(), ordinary);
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
    fn rissa_only_sends_you_for_a_missing_sounding_in_either_quest_order() {
        let (r, b) = catalogue();
        let who = Speaker {
            level: 4,
            ..Default::default()
        };
        let plates = "brass_in_the_bilge";
        let sounding = "soundings_at_salvage_beach";
        for order in [[sounding, plates], [plates, sounding]] {
            let mut log = QuestLog::default();
            log.done.insert("the_crews_mark".into());
            for job in order {
                let (npc, word) = if job == plates {
                    (RISSA, "plates")
                } else {
                    (BORO, "beach")
                };
                let offer = b.say(r, &mut log, npc, word, &who).unwrap();
                assert_eq!(offer.offer.as_deref(), Some(job));
                b.accept(&mut log, job, who.level).unwrap();
                if job == plates {
                    b.on_items(&mut log, &|step| step.count);
                } else {
                    b.on_reach(&mut log, "salvage_beach");
                }
                let paid = b.hail(r, &mut log, npc, &who).unwrap();
                assert_eq!(paid.text, b.quest(job).unwrap().completion(&log));
                if job == plates {
                    assert_eq!(paid.keywords.iter().any(|k| k == "beach"), job == order[0]);
                }
                let lead = b.say(r, &mut log, RISSA, "beach", &who).unwrap();
                assert_eq!(lead.text.contains("Boro"), !log.done.contains(sounding));
                if job == order[1] {
                    assert_eq!(paid.keywords, ["auction"]);
                }
            }
            let restored: QuestLog =
                serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap();
            assert!(!b
                .quest(plates)
                .unwrap()
                .completion(&restored)
                .contains("[beach]"));
            let auction = b.say(r, &mut log, RISSA, "auction", &who).unwrap();
            assert_eq!(auction.offer.as_deref(), Some("the_price_of_a_kitchen"));
        }
    }

    #[test]
    fn alternate_leads_require_valid_quests_and_keywords() {
        let (r, b) = catalogue();
        let mut copy = b.clone();
        let at = copy.quests["brass_in_the_bilge"];
        copy.file.quests[at].done_after.as_mut().unwrap().quest = "missing_sounding".into();
        assert!(copy
            .check_dialogue(r)
            .unwrap_err()
            .0
            .contains("missing_sounding"));

        let mut copy = b.clone();
        let at = copy.people[RISSA];
        let topic = copy.file.people[at].topics.get_mut("beach").unwrap();
        topic.say_after.as_mut().unwrap().say = "Ask about [badtopic].".into();
        assert!(copy.check_dialogue(r).unwrap_err().0.contains("badtopic"));
    }

    fn save_kitchen(claim: &str, who: &Speaker) -> QuestLog {
        let (r, b) = catalogue();
        let mut log = QuestLog::default();
        let take = |log: &mut QuestLog, npc, word| {
            let offer = b.say(r, log, npc, word, who).unwrap().offer.unwrap();
            b.accept(log, &offer, who.level).unwrap();
        };
        take(&mut log, RISSA, "badge");
        b.hail(r, &mut log, BORO, who).unwrap();
        b.hail(r, &mut log, RISSA, who).unwrap();
        take(&mut log, RISSA, claim);
        b.say(r, &mut log, BORO, claim, who).unwrap();
        take(&mut log, RISSA, "plates");
        b.on_items(&mut log, &|step| step.count);
        b.hail(r, &mut log, RISSA, who).unwrap();
        take(&mut log, BORO, "beach");
        b.on_reach(&mut log, "salvage_beach");
        b.hail(r, &mut log, BORO, who).unwrap();
        take(&mut log, RISSA, "auction");
        let papers = b.say(r, &mut log, BORO, "auction", who).unwrap();
        assert!(papers.text.contains("stranded boiler"));
        assert!(!b
            .hail(r, &mut log, BORO, who)
            .unwrap()
            .text
            .contains("cook's log"));
        let paid = b.hail(r, &mut log, RISSA, who).unwrap();
        assert_eq!(paid.keywords, ["assay", "invoice", "passage"]);
        assert!(log.done.contains("the_price_of_a_kitchen"));
        log
    }

    #[test]
    fn both_claims_reopen_the_good_aunt_and_each_spoon_choice_survives_reload() {
        let (r, b) = catalogue();
        let who = Speaker {
            name: "Rill".into(),
            level: 15,
            ..Default::default()
        };
        for claim in ["charter", "crew"] {
            let mut log = save_kitchen(claim, &who);
            for (npc, lead) in [(RISSA, "invoice"), (BORO, "sink")] {
                let hello = b.hail(r, &mut log, npc, &who).unwrap();
                assert!(
                    hello.text.contains("stranded boiler") && hello.text.contains("Salvage Beach")
                );
                assert_eq!(hello.keywords[0], lead);
                assert!(b.say(r, &mut log, npc, lead, &who).unwrap().offer.is_some());
            }
            for (npc, word, place) in [
                (RISSA, "invoice", "contraband_cove"),
                (BORO, "works", "last_shift"),
            ] {
                let job = b.say(r, &mut log, npc, word, &who).unwrap().offer.unwrap();
                b.accept(&mut log, &job, who.level).unwrap();
                b.on_reach(&mut log, place);
                b.hail(r, &mut log, BORO, &who).unwrap();
            }
            let lead = b.hail(r, &mut log, RISSA, &who).unwrap();
            assert_eq!(lead.keywords[0], "overtime");
            let offer = b.say(r, &mut log, RISSA, "overtime", &who).unwrap();
            b.accept(&mut log, offer.offer.as_deref().unwrap(), who.level)
                .unwrap();
            b.on_kill(&mut log, "old_overtime");
            let paid = b.hail(r, &mut log, RISSA, &who).unwrap();
            assert_eq!(paid.keywords, ["hall", "galley"]);
            for (word, signs) in [
                ("hall", ["back pay", "brass receipt"]),
                ("galley", ["night crew", "riveted"]),
            ] {
                let mut personal = log.clone();
                let job = b
                    .say(r, &mut personal, RISSA, word, &who)
                    .unwrap()
                    .offer
                    .unwrap();
                b.accept(&mut personal, &job, who.level).unwrap();
                let prompt = b.hail(r, &mut personal, BORO, &who).unwrap();
                assert!(prompt.keywords.iter().any(|k| k == word));
                assert!(!prompt.text.contains(signs[1]));
                b.say(r, &mut personal, BORO, word, &who).unwrap();
                assert!(personal.done.contains(&job));
                let mut restored: QuestLog =
                    serde_json::from_slice(&serde_json::to_vec(&personal).unwrap()).unwrap();
                for (npc, sign) in [RISSA, BORO].into_iter().zip(signs) {
                    let hello = b.hail(r, &mut restored, npc, &who).unwrap();
                    assert!(
                        hello.news.is_empty() && hello.text.contains(sign),
                        "{hello:?}"
                    );
                    assert!(
                        hello.text.contains("Salvage Beach")
                            && hello.text.contains("stranded boiler")
                    );
                    assert_eq!(hello, b.hail(r, &mut personal, npc, &who).unwrap());
                }
                assert_eq!(restored, personal);
            }
        }
    }

    #[test]
    fn a_bad_greeting_cannot_hide_a_broken_reference() {
        let (r, b) = catalogue();
        let mut copy = b.clone();
        let boro = copy.people[BORO];
        copy.file.people[boro].greetings[0].ready = Some("missing_badge".into());
        assert!(copy
            .check_dialogue(r)
            .unwrap_err()
            .0
            .contains("missing_badge"));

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
