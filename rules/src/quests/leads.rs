//! Where finished quests lead. A closing word such as "do go and see her" would be all the
//! player has once the quest has left the journal: the next one stands with somebody else,
//! perhaps in another town and a few levels on. A [`Lead`] keeps it, worked out from the quests
//! done. Only dismissals are saved, so an old save has its leads too.
use super::*;

/// A quest a finished one leads to, not taken yet.
#[derive(Clone, Copy, Debug)]
pub struct Lead<'a> {
    pub quest: &'a QuestDef,
    /// The finished quest that led here.
    pub after: &'a QuestDef,
    /// The level its giver waits for, while the character is below it.
    pub from_level: Option<u32>,
}

impl Lead<'_> {
    /// It can be taken now.
    pub fn open(&self) -> bool {
        self.from_level.is_none()
    }
}

impl QuestBook {
    /// The quests the finished ones lead to, those open now first, then by level. Never one
    /// whose other conditions are unmet: no quest before the one that leads up to it is done
    /// ([`QuestBook::unlocked`]), and none this character's class, people or standing shuts out.
    pub fn leads<'a>(&'a self, log: &QuestLog, access: Access<'_>) -> Vec<Lead<'a>> {
        let grown = Access { level: u32::MAX, ..access };
        let mut leads: Vec<_> = (self.before.iter())
            .filter(|(id, _)| !log.done.contains(*id) && !log.dismissed_leads.contains(*id))
            .filter_map(|(id, before)| {
                let after = before.iter().rev().find(|b| log.done.contains(*b))?;
                self.can_take(log, id, grown).ok()?;
                let quest = self.quest(id)?;
                let level = quest.requires.level;
                let from_level = (level > access.level).then_some(level);
                Some(Lead { quest, after: self.quest(after)?, from_level })
            })
            .collect();
        leads.sort_by_key(|l| (l.from_level, l.quest.level));
        leads
    }

    /// A delayed click cannot give up a quest the player has since taken.
    /// The giver still offers the job through can_take.
    pub fn dismiss_lead(&self, log: &mut QuestLog, quest: &str, access: Access<'_>) -> Option<News> {
        if !self.leads(log, access).iter().any(|lead| lead.quest.id == quest) {
            return None;
        }
        self.put_lead_away(log, quest);
        Some(News::LeadDismissed { quest: quest.to_owned() })
    }

    pub(super) fn put_lead_away(&self, log: &mut QuestLog, quest: &str) {
        if self.before.get(quest).is_some_and(|prior| prior.iter().any(|q| log.done.contains(q))) {
            log.dismissed_leads.insert(quest.to_owned());
        }
    }

    /// The leads that `done` opened, or brought a step nearer.
    pub fn leads_after<'a>(&'a self, log: &QuestLog, access: Access<'_>, done: &str) -> Vec<Lead<'a>> {
        let mut leads = self.leads(log, access);
        leads.retain(|l| self.before[&l.quest.id].iter().any(|id| id == done));
        leads
    }

    /// Finds what leads to each quest: the quests it requires, a closing word of its giver that
    /// opens it, and the `leads` a quest names.
    pub(super) fn index_leads(&mut self) -> Result<(), LoadError> {
        let mut before: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for q in &self.file.quests {
            let mut next: BTreeSet<&str> = self.offers_in_closing(q).collect();
            for id in &q.leads {
                if id == &q.id || self.quest(id).is_none() {
                    return Err(LoadError(format!("quest `{}`: leads to unknown quest `{id}`", q.id)));
                }
                next.insert(id);
            }
            next.extend((self.file.quests.iter()).filter(|n| n.follows(q)).map(|n| n.id.as_str()));
            for id in next.into_iter().filter(|id| *id != q.id) {
                before.entry(id.to_owned()).or_default().push(q.id.clone());
            }
        }
        self.before = before;
        Ok(())
    }

    /// The quests behind the `[words]` of `q`'s closing lines.
    fn offers_in_closing<'a>(&'a self, q: &'a QuestDef) -> impl Iterator<Item = &'a str> {
        let topics = self.person(self.turn_in_of(q)).map(|p| &p.topics);
        std::iter::once(&q.done)
            .chain(q.done_after.as_ref().map(|line| &line.say))
            .flat_map(|text| keywords(text))
            .filter_map(move |word| topics?.get(&word)?.offer.as_deref())
    }
}

impl QuestDef {
    /// Whether `before` has to be done for this one, or may be as one of a choice.
    fn follows(&self, before: &QuestDef) -> bool {
        self.requires.done.contains(&before.id)
            || (self.requires.after_choice.is_some() && self.requires.after_choice == before.requires.choice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// People a closing line only speaks of, with nothing to go and see them for.
    const ONLY_NAMED: &[(&str, &str)] = &[
        ("dropped_four_times", "bryn_pine"),
        ("the_hive_that_walked", "nemi_scale"),
        ("a_third_glimmer", "rath_pilot"),
        ("a_letter_for_the_harbour", "tobin_marsh"),
        // His topic about the valves is talk, not work.
        ("waterproof_contract", "boro_rivet"),
        ("the_first_apprentice", "rath_pilot"),
        ("under_a_second_sky", "ysolde_varre"),
        ("water_for_the_beds", "nettle_wick"),
        ("water_for_the_wheel", "nettle_wick"),
        ("water_for_the_wheel", "pip_tallow"),
        ("the_door_without_a_handle", "nettle_wick"),
        ("the_door_without_a_handle", "pip_tallow"),
        ("a_growing_concern", "slip_plumb"),
        ("my_retirement_home", "vela_velvet"),
        ("what_the_steppe_heard", "darra_coil"),
        // Ilse Quill is meant, who has her quest.
        ("a_tree_round_a_nail", "mother_quill"),
        ("the_unfinished_sentence", "ysmere"),
        ("the_kings_end", "darra_coil"),
        ("the_dragons_end", "darra_coil"),
    ];

    fn done(ids: &[&str]) -> QuestLog {
        QuestLog { done: ids.iter().map(|id| id.to_string()).collect(), ..QuestLog::default() }
    }

    #[test]
    fn dismissing_a_lead_survives_reload_and_the_giver_can_still_offer_it() {
        let (_, book) = catalogue();
        let id = "the_upstairs_rats";
        let mut log: QuestLog = serde_json::from_str(r#"{"done":["number_twelve","the_drawer_that_hums"]}"#).unwrap();
        let shown = |log: &QuestLog, id: &str| book.leads(log, 3.into()).iter().any(|l| l.quest.id == id);
        assert!(shown(&log, id));
        assert!(book.dismiss_lead(&mut log, "payment_in_kind", 3.into()).is_none());
        assert!(book.dismiss_lead(&mut log, "made_up", 3.into()).is_none());
        assert!(matches!(book.dismiss_lead(&mut log, id, 3.into()), Some(News::LeadDismissed { .. })));
        let mut log: QuestLog = serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap();
        assert!(!shown(&log, id));
        assert!(shown(&log, "an_ear_on_the_line"));
        assert!(book.leads_after(&log, 3.into(), "number_twelve").iter().all(|l| l.quest.id != id));
        assert!(book.dismiss_lead(&mut log, id, 3.into()).is_none());
        assert!(log.active.is_empty() && !log.done.contains(id));
        assert!(book.can_take(&log, "payment_in_kind", 3).is_err());
        book.accept(&mut log, id, 3).unwrap();
        assert!(book.dismiss_lead(&mut log, id, 3.into()).is_none());
        assert!(log.active.contains_key(id));
    }

    #[test]
    fn giving_up_an_excellent_tenant_does_not_restore_the_reminder() {
        let (_, book) = catalogue();
        let mut log = done(&["number_twelve"]);
        let id = "the_upstairs_rats";
        assert!(book.abandon(&mut log, id).is_none());
        assert!(book.leads(&log, 3.into()).iter().any(|l| l.quest.id == id));
        book.accept(&mut log, id, 3).unwrap();
        assert!(matches!(book.abandon(&mut log, id), Some(News::Abandoned { .. })));
        assert!(book.leads(&log, 3.into()).iter().all(|l| l.quest.id != id));
        book.accept(&mut log, id, 3).unwrap();
    }

    #[test]
    fn a_hint_to_another_town_stays_until_its_quest_is_taken() {
        let (_, book) = catalogue();
        let next = "an_ear_on_the_line";
        let lead = |log: &QuestLog, level: u32| {
            book.leads(log, level.into()).into_iter().find(|l| l.quest.id == next)
        };
        assert!(lead(&QuestLog::default(), 60).is_none());
        // Five levels are enough for Tivik's drawer, Darra Coil waits for the eighth.
        let mut log = done(&["the_drawer_that_hums"]);
        let early = lead(&log, 5).unwrap();
        assert_eq!((early.quest.giver.as_str(), early.from_level), ("darra_coil", Some(8)));
        assert_eq!(early.after.id, "the_drawer_that_hums");
        assert!(lead(&log, 8).unwrap().open());
        book.accept(&mut log, next, 8).unwrap();
        assert!(lead(&log, 8).is_none());
        log.active.clear();
        log.done.insert(next.into());
        assert!(lead(&log, 8).is_none());
    }

    #[test]
    fn leads_wait_for_every_quest_before_them_and_come_open_ones_first() {
        let (_, book) = catalogue();
        let has = |log: &QuestLog, id: &str| book.leads(log, 60.into()).iter().any(|l| l.quest.id == id);
        // The auction needs a mark, the plates and the sounding.
        assert!(!has(&done(&["the_crews_mark", "brass_in_the_bilge"]), "the_price_of_a_kitchen"));
        let ready = done(&["the_crews_mark", "brass_in_the_bilge", "soundings_at_salvage_beach"]);
        assert!(has(&ready, "the_price_of_a_kitchen"));
        // One mark chosen shuts the other.
        assert!(has(&done(&["one_badge_two_owners"]), "the_crews_mark"));
        assert!(!has(&done(&["one_badge_two_owners", "the_cartels_mark"]), "the_crews_mark"));
        let all = done(&["the_drawer_that_hums", "kits_way_home", "lower_copper"]);
        let order: Vec<_> = book.leads(&all, 5.into()).iter().map(|l| l.open()).collect();
        assert!(order.is_sorted_by(|a, b| a >= b) && order.contains(&true) && order.contains(&false), "{order:?}");
    }

    /// Whoever a closing line sends the player to, one of their quests is a lead.
    #[test]
    fn whoever_a_closing_line_names_can_be_found_again() {
        let (_, book) = catalogue();
        let titles = ["The", "Old", "Mother", "Sister", "Brother", "Keeper", "Clerk", "Widow", "Prior", "Elder", "Seer", "Lancer", "Dawnlance"];
        let givers: BTreeMap<&str, &str> = (book.file.quests.iter())
            .filter_map(|q| {
                let name = &book.person(&q.giver)?.name;
                Some((name.split(' ').find(|w| !titles.contains(w))?, q.giver.as_str()))
            })
            .collect();
        for q in &book.file.quests {
            let said = [Some(&q.done), q.done_after.as_ref().map(|l| &l.say)];
            let words = said.into_iter().flatten().flat_map(|t| t.split(|c: char| !c.is_alphabetic()));
            for giver in words.filter_map(|w| givers.get(w)).filter(|g| **g != book.turn_in_of(q)) {
                let led = (book.before.iter()).any(|(id, b)| b.contains(&q.id) && book.quest(id).unwrap().giver == *giver);
                let named = ONLY_NAMED.contains(&(q.id.as_str(), giver));
                assert!(led != named, "`{}` ends with {giver}: add `leads` to it, or name them in ONLY_NAMED", q.id);
            }
        }
    }
}
