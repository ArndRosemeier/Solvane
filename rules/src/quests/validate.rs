use super::*;
use crate::world_rules::ItemReward;

impl QuestBook {
    pub(super) fn check_paths(&self, rules: &Rules) -> Result<(), LoadError> {
        let rewards = &rules.quests.rewards;
        for (size, xp) in &rewards.kill_equivalents {
            if !(*xp > 0. && xp.is_finite())
                || !rewards
                    .coin_hours
                    .get(size)
                    .is_some_and(|h| h.is_finite() && *h >= 0.)
                || !rewards.faction.contains_key(size)
            {
                return Err(LoadError(format!(
                    "Invalid or incomplete reward tier {size}"
                )));
            }
        }
        for (size, item) in &rewards.item {
            let valid = match item {
                ItemReward::Roll { choice, .. } => (1..=3).contains(choice),
                ItemReward::Text(t) => size == "relic_stage" && !t.trim().is_empty(),
            };
            if !valid || !rewards.kill_equivalents.contains_key(size) {
                return Err(LoadError(format!("Invalid item reward for {size}")));
            }
        }
        for p in &self.file.people {
            let mut seen = BTreeSet::new();
            let mut words = std::collections::VecDeque::from(keywords(&p.hail));
            while let Some(k) = words.pop_front() {
                if seen.insert(k.clone()) {
                    let t = &p.topics[&k]; // check_dialogue resolved every link
                    words.extend(keywords(&t.say));
                    if let Some(line) = &t.say_after {
                        words.extend(keywords(&line.say));
                    }
                    if t.offer.is_some() {
                        if let Some(after) = &t.after {
                            words.extend(keywords(after));
                        }
                    }
                }
            }
            if let Some(k) = p.topics.keys().find(|k| !seen.contains(*k)) {
                return Err(LoadError(format!("{}: [{k}] unreachable from hail", p.id)));
            }
        }
        let mut goods = BTreeMap::new();
        for q in &self.file.quests {
            let err = |why: &str| LoadError(format!("{}: {why}", q.id));
            if q.equipment && !matches!(rewards.item.get(&q.size), Some(ItemReward::Roll { .. })) {
                return Err(err("equipment requires a rolled reward tier"));
            }
            if !self.possible(
                vec![(&q.id, false)],
                BTreeSet::new(),
                BTreeSet::new(),
                BTreeMap::new(),
            ) {
                return Err(err("cyclic prerequisites or incompatible choices"));
            }
            for s in &q.steps {
                if matches!(s.kind, StepKind::Talk | StepKind::Explore | StepKind::Seal)
                    && s.count != 1
                {
                    return Err(err("a talk, explore or seal objective must count once"));
                }
                if s.kind == StepKind::Discover
                    && !fixtures::ALL.contains(&s.fixture.as_deref().unwrap_or(""))
                    && s.fixture.as_deref().and_then(dives::find).is_none()
                {
                    return Err(err("unknown discovery fixture"));
                }
                if let Some(g) = s.quest_thing() {
                    if let Some(other) = goods.insert(g.id.clone(), &q.id) {
                        return Err(err(&format!("{} already used by {other}", g.id)));
                    }
                }
            }
        }
        Ok(())
    }

    /// Every piece of the Loom-Key a quest waits for exists.
    pub(super) fn check_key(&self, rules: &Rules) -> Result<(), LoadError> {
        let access = &rules.endgame.access;
        for (q, s) in self
            .file
            .quests
            .iter()
            .flat_map(|q| q.steps.iter().map(move |s| (&q.id, s)))
        {
            let known = access.seals.iter().any(|k| Some(&k.id) == s.seal.as_ref());
            if known != (s.kind == StepKind::Seal) {
                return Err(LoadError(format!(
                    "quest `{q}`: a seal step, and no other, names a seal; unknown seal {:?}",
                    s.seal
                )));
            }
        }
        Ok(())
    }

    /// The key page of the journal follows quests of this world's book.
    pub(super) fn check_story(&self, rules: &Rules) -> Result<(), LoadError> {
        let access = &rules.endgame.access;
        let leads = access.seals.iter().filter_map(|s| s.lead.as_ref());
        for id in leads.map(|l| &l.quest).chain([&access.story]) {
            if self.quest(id).is_none() {
                return Err(LoadError(format!(
                    "endgame.json names unknown quest `{id}`"
                )));
            }
        }
        let keys: Vec<&str> = (self.file.quests.iter())
            .filter(|q| q.keepsake == Some(Keepsake::LoomKey))
            .map(|q| q.id.as_str())
            .collect();
        if keys != [access.forged_by.as_str()] {
            return Err(LoadError(format!(
                "endgame.json: `{}` alone must leave the Loom-Key, not {keys:?}",
                access.forged_by
            )));
        }
        Ok(())
    }

    // Follow AND edges iteratively. At an OR edge keep the remaining work
    // in the branch so a later sibling can rule out an earlier choice.
    fn possible<'a>(
        &'a self,
        mut todo: Vec<(&'a str, bool)>,
        mut visiting: BTreeSet<&'a str>,
        mut done: BTreeSet<&'a str>,
        mut choices: BTreeMap<&'a str, &'a str>,
    ) -> bool {
        while let Some((id, finish)) = todo.pop() {
            if finish {
                visiting.remove(id);
                done.insert(id);
                continue;
            }
            if done.contains(id) {
                continue;
            }
            if !visiting.insert(id) {
                return false;
            }
            let r = &self.file.quests[self.quests[id]].requires;
            if let Some(group) = &r.choice {
                if choices.insert(group, id).is_some_and(|other| other != id) {
                    return false;
                }
            }
            todo.push((id, true));
            todo.extend(r.done.iter().map(|d| (d.as_str(), false)));
            if let Some(group) = &r.after_choice {
                if let Some(selected) = choices.get(group.as_str()) {
                    todo.push((selected, false));
                } else {
                    return self
                        .file
                        .quests
                        .iter()
                        .filter(|q| q.requires.choice.as_ref() == Some(group))
                        .any(|q| {
                            let mut branch = todo.clone();
                            branch.push((&q.id, false));
                            self.possible(branch, visiting.clone(), done.clone(), choices.clone())
                        });
                }
            }
        }
        true
    }
}
