//! Extra objectives run alongside the ordered story. Their stable keys are
//! saved independently of the current step, including across collect rewinds.
use super::*;

pub use solvane_base::standing::StandingGate;

/// Character facts supplied by the host. A level alone suffices only for
/// ordinary unrestricted quests. No client-supplied identity or clock.
#[derive(Clone, Copy, Default)]
pub struct Access<'a> {
    pub level: u32,
    pub day: u64,
    pub class: &'a str,
    pub race: &'a str,
    pub standing: Option<&'a BTreeMap<String, f32>>,
}

impl From<u32> for Access<'_> {
    fn from(level: u32) -> Self {
        Self {
            level,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub text: String,
    pub goal: Goal,
    /// Optional. Completing it adds this tier's XP only, at hand-in.
    #[serde(default)]
    pub bonus_xp: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Goal {
    Kill { target: String, count: u32 },
    Explore { place: String },
    Discover { fixture: String },
}

impl Goal {
    pub fn count(&self) -> u32 {
        match self {
            Goal::Kill { count, .. } => *count,
            _ => 1,
        }
    }
}

impl Active {
    pub fn ready(&self, q: &QuestDef) -> bool {
        self.step >= q.steps.len()
            && q.objectives
                .iter()
                .all(|(id, o)| o.bonus_xp.is_some() || self.met(id, o))
    }

    pub(super) fn met(&self, id: &str, o: &Objective) -> bool {
        self.progress.get(id).copied().unwrap_or(0) >= o.goal.count()
    }

    pub fn objective_lines(&self, q: &QuestDef) -> Vec<String> {
        q.objectives
            .iter()
            .map(|(id, o)| {
                let tag = if o.bonus_xp.is_some() {
                    "Bonus"
                } else {
                    "Required"
                };
                let have = self.progress.get(id).copied().unwrap_or(0);
                format!("{tag} {have}/{}   {}", o.goal.count(), o.text)
            })
            .collect()
    }
}

/// The next stop of a quest: where the line of the journal sends the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination<'a> {
    Person(&'a str),
    Place(&'a str),
    Fixture(&'a str),
    /// The ground where the hunted live. It names no single creature: which
    /// of them the player fights is the player's choice.
    Hunt(Prey<'a>),
}

/// Whose deaths count, by the creatures' ids or by the family whose trophy is wanted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prey<'a> {
    pub targets: &'a [String],
    pub trophy: Option<&'a str>,
    /// The map place about which the journal sends the hunter.
    pub near: Option<&'a str>,
}

impl QuestBook {
    /// Follows [`QuestBook::journal_line`]: the story's step first, then what
    /// is still wanted beside it, in the order the journal names it.
    pub fn destination(&self, log: &QuestLog, id: &str) -> Option<Destination<'_>> {
        let q = self.quest(id)?;
        let a = log.active.get(id)?;
        if let Some(person) = self.current_contact(log, id) {
            return Some(Destination::Person(person));
        }
        let Some(step) = q.steps.get(a.step) else {
            let (_, open) = (q.objectives.iter())
                .find(|(key, obj)| obj.bonus_xp.is_none() && !a.met(key, obj))?;
            return Some(match &open.goal {
                Goal::Explore { place } => Destination::Place(place),
                Goal::Discover { fixture } => Destination::Fixture(fixture),
                Goal::Kill { target, .. } => {
                    Destination::Hunt(Prey { targets: std::slice::from_ref(target), trophy: None, near: None })
                }
            });
        };
        let place = step.place.as_deref().map(Destination::Place);
        match step.kind {
            StepKind::Explore | StepKind::Seal => place,
            StepKind::Kill | StepKind::Collect => {
                place.or(Some(Destination::Hunt(Prey {
                    targets: &step.targets,
                    trophy: step.trophy.as_deref(),
                    near: step.near.as_deref(),
                })))
            }
            StepKind::Discover => step.fixture.as_deref().map(Destination::Fixture),
            _ => None,
        }
    }

    /// Everything the quests under way want hunted now.
    pub fn hunts<'a>(&'a self, log: &'a QuestLog) -> impl Iterator<Item = Prey<'a>> + 'a {
        log.active.iter().filter_map(|(id, a)| Some((self.quest(id)?, a))).flat_map(|(q, a)| {
            let step = (q.steps.get(a.step))
                .filter(|s| matches!(s.kind, StepKind::Kill | StepKind::Collect) && s.place.is_none())
                .map(|s| Prey { targets: &s.targets, trophy: s.trophy.as_deref(), near: s.near.as_deref() });
            let beside = q.objectives.iter().filter(|(key, o)| !a.met(key, o)).filter_map(|(_, o)| match &o.goal {
                Goal::Kill { target, .. } => Some(Prey { targets: std::slice::from_ref(target), trophy: None, near: None }),
                _ => None,
            });
            step.into_iter().chain(beside)
        })
    }

    pub(super) fn check_objectives(&mut self, rules: &Rules) -> Result<(), LoadError> {
        for q in &self.file.quests {
            let err = |why: &str| LoadError(format!("{}: {why}", q.id));
            let hunt = |s: &Step| s.place.is_none() && matches!(s.kind, StepKind::Kill | StepKind::Collect);
            if q.steps.iter().any(|s| s.near.is_some() && !hunt(s)) {
                return Err(err("only a hunt without a place of its own is `near` one"));
            }
            let r = &q.requires;
            if r.class
                .as_ref()
                .is_some_and(|id| !rules.classes.contains_key(id))
                || r.race
                    .as_ref()
                    .is_some_and(|id| !rules.races.contains_key(id))
            {
                return Err(err("unknown class or race"));
            }
            if let Some(gate) = &r.standing {
                rules.check_gate(gate).map_err(|e| err(&e.0))?;
                for tier in gate.tiers() {
                    self.thresholds.insert(tier.clone(), rules.tier_min(tier));
                }
            }
            if q.daily && (r.choice.is_some() || rules.quests.bounty.repeat != "solvanic_day") {
                return Err(err(
                    "daily bounties require a Solvanic day and cannot be exclusive choices",
                ));
            }
            for (id, o) in &q.objectives {
                let valid = match &o.goal {
                    Goal::Kill { target, count } => {
                        *count > 0 && (rules.creature(target).is_ok() || rules.boss(target).is_ok())
                    }
                    Goal::Explore { place } => !place.trim().is_empty(),
                    Goal::Discover { fixture } => fixtures::ALL.contains(&fixture.as_str()),
                };
                if !valid || id.trim().is_empty() || o.text.trim().is_empty() {
                    return Err(err("invalid parallel objective"));
                }
                if let Some(tier) = &o.bonus_xp {
                    rules.quest_xp(q.level, tier)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn eligible(
        &self,
        log: &QuestLog,
        q: &QuestDef,
        access: Access<'_>,
    ) -> Result<(), QuestRefusal> {
        let r = &q.requires;
        if log.active.contains_key(&q.id) {
            return Err(QuestRefusal::OnIt);
        }
        if log.done.contains(&q.id)
            && (!q.daily || log.paid_day.get(&q.id).is_none_or(|day| *day >= access.day))
        {
            return Err(QuestRefusal::Done);
        }
        if access.level < r.level {
            return Err(QuestRefusal::TooLow(r.level));
        }
        if !q.for_calling(access.class)
            || r.race.as_ref().is_some_and(|v| v != access.race)
        {
            return Err(QuestRefusal::NotYet);
        }
        if let Some(gate) = &r.standing {
            let score = access
                .standing
                .and_then(|s| s.get(&gate.faction))
                .copied()
                .unwrap_or(0.);
            if access.standing.is_none() || !gate.lets(score, |t| self.thresholds[t]) {
                return Err(QuestRefusal::NotYet);
            }
        }
        Ok(())
    }

    pub(super) fn credit_parallel(
        &self,
        log: &mut QuestLog,
        matches: impl Fn(&Goal) -> bool,
    ) -> Vec<News> {
        let mut news = vec![];
        for (id, a) in &mut log.active {
            let Some(q) = self.quest(id) else {
                continue;
            };
            for (key, o) in &q.objectives {
                if !matches(&o.goal) || a.met(key, o) {
                    continue;
                }
                let have = a.progress.entry(key.clone()).or_default();
                *have += 1;
                news.push(News::Progress {
                    quest: id.clone(),
                    step: a.step,
                    have: *have,
                    need: o.goal.count(),
                });
                if a.step >= q.steps.len() && o.bonus_xp.is_none() && a.ready(q) {
                    news.push(News::Advanced {
                        quest: id.clone(),
                        step: a.step,
                    });
                }
            }
        }
        news
    }

    pub fn payout(
        &self,
        rules: &Rules,
        q: &QuestDef,
        active: Option<&Active>,
    ) -> Result<Reward, LoadError> {
        let mut reward = self.reward(rules, q)?;
        if let Some(a) = active {
            for (id, o) in &q.objectives {
                if let Some(tier) = &o.bonus_xp {
                    if a.met(id, o) {
                        reward.xp += rules.quest_xp(q.level, tier)?;
                    }
                }
            }
        }
        Ok(reward)
    }
}
