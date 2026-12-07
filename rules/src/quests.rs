//! Quests and the people who give them: who stands where, what they say when
//! hailed, the keywords that lead on, the quests they offer, each quest's
//! steps (kill, collect, explore, talk) and its rewards.
//!
//! Classic EverQuest talk (`quests.json` → `dialogue`): a hail gets an answer
//! whose `[keywords]` lead on; saying a keyword gets that topic. A topic may
//! offer a quest; taking it is one choice. There are no floating markers: the
//! journal holds the giver's words and directions in the text.
//!
//! The content is data per continent (`data/world/<continent>/quests.json`):
//! people and quests, checked when loaded (every keyword a text shows is a
//! topic, every quest is offered by its giver, targets are bestiary
//! creatures, factions and sizes exist). A character's progress is a
//! [`QuestLog`] (saved with the character). Everything that moves a quest
//! goes through [`QuestBook`]: [`QuestBook::hail`], [`QuestBook::say`],
//! [`QuestBook::accept`], [`QuestBook::on_kill`], [`QuestBook::on_reach`].
//! Rewards (XP, coin, standing) come from `quests.json` → `rewards` through
//! [`Rules::quest_xp`], [`Rules::wage`] and [`Rules::standing_changes`].
//! Engine-free: the game, saves, co-op and tests share it.

use crate::load::{LoadError, Rules};
use crate::society::FactionEvent;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Where a named person stands in their town. The game resolves it in the
/// town's plan: a building of that kind (they stand at its door), a fixture
/// of that kind, the market, or a gate in the town wall.
pub const POSTS: &[&str] = &[
    "inn", "hall", "temple", "smithy", "bakery", "workshop", "stable", "mill", "house", "well",
    "stall", "market", "gate",
];

/// A named person: a quest giver, a trainer, someone with something to say.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Person {
    pub id: String,
    pub name: String,
    /// What the town calls them ("Sergeant of the Yeomanry").
    #[serde(default)]
    pub title: String,
    /// Their people (`races.json` id) and body ("f" or "m").
    pub people: String,
    pub body: String,
    /// The town they live in (a place id of the continent's map).
    pub town: String,
    /// Where in the town (one of [`POSTS`]).
    pub post: String,
    /// The faction they belong to (`factions.json`), if any.
    #[serde(default)]
    pub faction: Option<String>,
    /// What they say when hailed; `[keywords]` lead on.
    pub hail: String,
    /// What they say to each keyword (lower case).
    #[serde(default)]
    pub topics: BTreeMap<String, Topic>,
}

/// An answer to a keyword.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Topic {
    pub say: String,
    /// The quest this topic offers.
    #[serde(default)]
    pub offer: Option<String>,
    /// Said instead once that quest is done.
    #[serde(default)]
    pub after: Option<String>,
}

/// What a quest asks before it is offered.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Requires {
    /// Lowest character level.
    #[serde(default)]
    pub level: u32,
    /// Quests done first.
    #[serde(default)]
    pub done: Vec<String>,
}

/// What one step asks.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    /// Kill `count` of the `targets`.
    Kill,
    /// Take `count` of `item` from slain `targets` (each kill drops one with `chance`).
    Collect,
    /// Find the place `place`.
    Explore,
    /// Talk to the person `to` (and say `keyword`, when given).
    Talk,
}

/// One step of a quest.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub kind: StepKind,
    /// The journal's line: what to do and where (directions in words, no markers).
    pub text: String,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default = "one")]
    pub count: u32,
    /// What a collect step takes ("Redjaw fetish").
    #[serde(default)]
    pub item: Option<String>,
    /// Chance a kill of a target gives one `item`.
    #[serde(default = "full")]
    pub chance: f32,
    /// An explore step's place (a place id of the continent's map).
    #[serde(default)]
    pub place: Option<String>,
    /// A talk step's person.
    #[serde(default)]
    pub to: Option<String>,
    /// A talk step's keyword, if the person must hear it.
    #[serde(default)]
    pub keyword: Option<String>,
    /// What the person of a talk step says when the step is done.
    #[serde(default)]
    pub reply: Option<String>,
}

fn one() -> u32 {
    1
}

fn full() -> f32 {
    1.0
}

/// A quest.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QuestDef {
    pub id: String,
    pub title: String,
    /// The quest's level: its XP and coin are paid at this level.
    pub level: u32,
    /// A reward size of `quests.json` (small, normal, big).
    pub size: String,
    /// Who gives it.
    pub giver: String,
    /// Who takes it back (default: the giver).
    #[serde(default)]
    pub turn_in: Option<String>,
    /// Whose standing rises when it is done.
    #[serde(default)]
    pub faction: Option<String>,
    #[serde(default)]
    pub requires: Requires,
    /// One line for the journal's list.
    pub summary: String,
    /// The giver's words when offering it (kept in the journal).
    pub offer: String,
    /// What the player carries for it, if anything ("a sealed letter").
    #[serde(default)]
    pub carries: Option<String>,
    pub steps: Vec<Step>,
    /// The journal's line once every step is done.
    pub back: String,
    /// What the turn-in person says when it is handed in.
    pub done: String,
    /// The journal's little ink picture (`gnoll`, `wolf`, `letter`, `eye`, ...).
    #[serde(default)]
    pub emblem: String,
}

/// Lines every person may need.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lines {
    /// The quest needs a higher level ("{level}" is that level).
    pub too_low: String,
    /// The quest needs another done first.
    pub not_yet: String,
    /// The player is on it already.
    pub on_it: String,
    /// A keyword the person has nothing for.
    pub unknown: String,
}

/// `data/world/<continent>/quests.json`.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QuestFile {
    #[serde(default)]
    pub note: String,
    pub lines: Lines,
    pub people: Vec<Person>,
    pub quests: Vec<QuestDef>,
}

/// A quest under way.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct Active {
    /// The step it is on (`steps.len()`: every step done, back to the turn-in person).
    pub step: usize,
    /// Kills, items or places counted on this step.
    pub have: u32,
}

/// A character's quests: under way and done. Saved with the character.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct QuestLog {
    #[serde(default)]
    pub active: BTreeMap<String, Active>,
    #[serde(default)]
    pub done: BTreeSet<String>,
}

/// What a quest pays.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Reward {
    pub xp: f32,
    /// Copper.
    pub coin: u64,
    /// Standing changes (faction, amount): its own, allies and enemies.
    pub standing: Vec<(String, f32)>,
}

/// Something that happened to a quest; the game shows it and pays rewards.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum News {
    Accepted {
        quest: String,
    },
    /// A count went up on the current step.
    Progress {
        quest: String,
        step: usize,
        have: u32,
        need: u32,
    },
    /// A step is done; `step` is the next one (`steps.len()`: back to the turn-in person).
    Advanced {
        quest: String,
        step: usize,
    },
    Completed {
        quest: String,
        reward: Reward,
    },
    Abandoned {
        quest: String,
    },
}

/// Who is talking to a person (filled into `{name}`, `{class}`, `{people}`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Speaker {
    pub name: String,
    pub class: String,
    pub people: String,
    pub level: u32,
}

/// A person's answer.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Reply {
    pub person: String,
    /// Their words, `[keywords]` kept in brackets.
    pub text: String,
    /// The keywords in the text, in order.
    pub keywords: Vec<String>,
    /// A quest they offer now (the screen shows a choice to take it).
    pub offer: Option<String>,
    /// What talking did to quests (a talk step done, a quest handed in).
    pub news: Vec<News>,
}

/// Why a quest could not be taken.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum QuestRefusal {
    Unknown,
    TooLow(u32),
    NotYet,
    OnIt,
    Done,
}

impl QuestRefusal {
    pub fn message(&self) -> String {
        match self {
            QuestRefusal::Unknown => "There is no such quest".into(),
            QuestRefusal::TooLow(l) => format!("Needs level {l}"),
            QuestRefusal::NotYet => "Something must be done first".into(),
            QuestRefusal::OnIt => "You are on it already".into(),
            QuestRefusal::Done => "You have done it already".into(),
        }
    }
}

/// The `[keywords]` of a text, lower case, in order, each once.
pub fn keywords(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut rest = text;
    while let Some(a) = rest.find('[') {
        let Some(b) = rest[a..].find(']') else { break };
        let k = rest[a + 1..a + b].trim().to_lowercase();
        if !k.is_empty() && !out.contains(&k) {
            out.push(k);
        }
        rest = &rest[a + b + 1..];
    }
    out
}

fn fill(text: &str, who: &Speaker) -> String {
    text.replace("{name}", &who.name)
        .replace("{class}", &who.class)
        .replace("{people}", &who.people)
}

/// A continent's people and quests, checked against the rules.
#[derive(Clone, Debug)]
pub struct QuestBook {
    pub file: QuestFile,
    people: BTreeMap<String, usize>,
    quests: BTreeMap<String, usize>,
}

impl QuestBook {
    /// Reads and checks `path` (a continent's `quests.json`).
    pub fn load(path: impl AsRef<Path>, rules: &Rules) -> Result<QuestBook, LoadError> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|e| LoadError(format!("{}: cannot read: {e}", path.display())))?;
        let file: QuestFile = serde_json::from_str(&text)
            .map_err(|e| LoadError(format!("{}: {e}", path.display())))?;
        Self::new(file, rules).map_err(|e| LoadError(format!("{}: {}", path.display(), e.0)))
    }

    /// Checks a file's content against the rules.
    pub fn new(file: QuestFile, rules: &Rules) -> Result<QuestBook, LoadError> {
        let err = |m: String| Err(LoadError(m));
        let mut people = BTreeMap::new();
        for (i, p) in file.people.iter().enumerate() {
            if people.insert(p.id.clone(), i).is_some() {
                return err(format!("person `{}` twice", p.id));
            }
            if !rules.races.contains_key(&p.people) {
                return err(format!("person `{}`: unknown people `{}`", p.id, p.people));
            }
            if p.body != "f" && p.body != "m" {
                return err(format!("person `{}`: body must be \"f\" or \"m\"", p.id));
            }
            if !POSTS.contains(&p.post.as_str()) {
                return err(format!(
                    "person `{}`: post `{}` is not one of {POSTS:?}",
                    p.id, p.post
                ));
            }
            if let Some(f) = &p.faction {
                rules
                    .faction(f)
                    .map_err(|e| LoadError(format!("person `{}`: {}", p.id, e.0)))?;
            }
            for (k, t) in &p.topics {
                if k.to_lowercase() != *k {
                    return err(format!("person `{}`: topic `{k}` must be lower case", p.id));
                }
                let _ = t;
            }
        }
        let mut quests = BTreeMap::new();
        for (i, q) in file.quests.iter().enumerate() {
            if quests.insert(q.id.clone(), i).is_some() {
                return err(format!("quest `{}` twice", q.id));
            }
        }
        let creature = |id: &str| rules.bestiary.creatures.iter().any(|c| c.id == id);
        for q in &file.quests {
            let at = |m: String| LoadError(format!("quest `{}`: {m}", q.id));
            if !people.contains_key(&q.giver) {
                return Err(at(format!("unknown giver `{}`", q.giver)));
            }
            if let Some(t) = &q.turn_in {
                if !people.contains_key(t) {
                    return Err(at(format!("unknown turn-in person `{t}`")));
                }
            }
            for k in ["kill_equivalents", "coin_hours", "faction"] {
                let has = match k {
                    "kill_equivalents" => {
                        rules.quests.rewards.kill_equivalents.contains_key(&q.size)
                    }
                    "coin_hours" => rules.quests.rewards.coin_hours.contains_key(&q.size),
                    _ => rules.quests.rewards.faction.contains_key(&q.size),
                };
                if !has {
                    return Err(at(format!(
                        "size `{}` has no quests.json rewards.{k}",
                        q.size
                    )));
                }
            }
            if let Some(f) = &q.faction {
                rules.faction(f).map_err(|e| at(e.0))?;
            }
            if q.level == 0 || q.level > rules.progression.level_cap {
                return Err(at(format!("level {} out of range", q.level)));
            }
            for d in &q.requires.done {
                if !quests.contains_key(d) {
                    return Err(at(format!("requires unknown quest `{d}`")));
                }
            }
            if q.steps.is_empty() {
                return Err(at("has no steps".into()));
            }
            for (n, s) in q.steps.iter().enumerate() {
                let at = |m: &str| LoadError(format!("quest `{}` step {n}: {m}", q.id));
                if s.count == 0 {
                    return Err(at("count 0"));
                }
                match s.kind {
                    StepKind::Kill | StepKind::Collect => {
                        if s.targets.is_empty() {
                            return Err(at("no targets"));
                        }
                        if let Some(t) = s.targets.iter().find(|t| !creature(t)) {
                            return Err(at(&format!("`{t}` is not a bestiary creature")));
                        }
                        if s.kind == StepKind::Collect && s.item.is_none() {
                            return Err(at("a collect step needs an item"));
                        }
                        if !(s.chance > 0.0 && s.chance <= 1.0) {
                            return Err(at("chance must be in (0, 1]"));
                        }
                    }
                    StepKind::Explore => {
                        if s.place.is_none() {
                            return Err(at("an explore step needs a place"));
                        }
                    }
                    StepKind::Talk => match &s.to {
                        Some(to) if people.contains_key(to) => {
                            if let Some(k) = &s.keyword {
                                let p = &file.people[people[to]];
                                if !p.topics.contains_key(k) {
                                    return Err(at(&format!("`{to}` has no topic `{k}`")));
                                }
                            }
                        }
                        Some(to) => return Err(at(&format!("unknown person `{to}`"))),
                        None => return Err(at("a talk step needs a person")),
                    },
                }
            }
            // Every quest can be found: its giver has a topic that offers it.
            let g = &file.people[people[&q.giver]];
            if !g
                .topics
                .values()
                .any(|t| t.offer.as_deref() == Some(q.id.as_str()))
            {
                return Err(at(format!(
                    "its giver `{}` has no topic that offers it",
                    q.giver
                )));
            }
        }
        // Every keyword a person says is one of their topics; offers name quests of theirs.
        for p in &file.people {
            let mut texts = vec![p.hail.as_str()];
            texts.extend(p.topics.values().map(|t| t.say.as_str()));
            texts.extend(p.topics.values().filter_map(|t| t.after.as_deref()));
            for q in file.quests.iter() {
                if q.turn_in.as_ref().unwrap_or(&q.giver) == &p.id {
                    texts.push(&q.done);
                }
                for s in q
                    .steps
                    .iter()
                    .filter(|s| s.to.as_deref() == Some(p.id.as_str()))
                {
                    if let Some(r) = &s.reply {
                        texts.push(r);
                    }
                }
            }
            for t in texts {
                for k in keywords(t) {
                    if !p.topics.contains_key(&k) {
                        return err(format!(
                            "person `{}` says [{k}] but has no topic `{k}`",
                            p.id
                        ));
                    }
                }
            }
            for (k, t) in &p.topics {
                if let Some(o) = &t.offer {
                    match quests.get(o) {
                        Some(&i) if file.quests[i].giver == p.id => {}
                        Some(_) => {
                            return err(format!(
                                "person `{}` topic `{k}` offers `{o}`, which another gives",
                                p.id
                            ))
                        }
                        None => {
                            return err(format!(
                                "person `{}` topic `{k}` offers unknown quest `{o}`",
                                p.id
                            ))
                        }
                    }
                }
            }
        }
        Ok(QuestBook {
            file,
            people,
            quests,
        })
    }

    pub fn person(&self, id: &str) -> Option<&Person> {
        self.people.get(id).map(|&i| &self.file.people[i])
    }

    pub fn quest(&self, id: &str) -> Option<&QuestDef> {
        self.quests.get(id).map(|&i| &self.file.quests[i])
    }

    /// Every place an explore step names (the game checks them against its map).
    pub fn places(&self) -> BTreeSet<String> {
        (self.file.quests.iter())
            .flat_map(|q| q.steps.iter().filter_map(|s| s.place.clone()))
            .collect()
    }

    /// The people of a town.
    /// Every named person.
    pub fn all_people(&self) -> impl Iterator<Item = &Person> {
        self.file.people.iter()
    }

    pub fn people_of<'a>(&'a self, town: &'a str) -> impl Iterator<Item = &'a Person> + 'a {
        self.file.people.iter().filter(move |p| p.town == town)
    }

    fn turn_in_of<'a>(&self, q: &'a QuestDef) -> &'a str {
        q.turn_in.as_deref().unwrap_or(&q.giver)
    }

    fn reply(&self, person: &Person, text: &str, who: &Speaker) -> Reply {
        let text = fill(text, who);
        Reply {
            person: person.id.clone(),
            keywords: keywords(&text),
            text,
            offer: None,
            news: vec![],
        }
    }

    /// Whether `log` may take `quest` at `level`.
    pub fn can_take(&self, log: &QuestLog, quest: &str, level: u32) -> Result<(), QuestRefusal> {
        let q = self.quest(quest).ok_or(QuestRefusal::Unknown)?;
        if log.done.contains(quest) {
            return Err(QuestRefusal::Done);
        }
        if log.active.contains_key(quest) {
            return Err(QuestRefusal::OnIt);
        }
        if level < q.requires.level {
            return Err(QuestRefusal::TooLow(q.requires.level));
        }
        if q.requires.done.iter().any(|d| !log.done.contains(d)) {
            return Err(QuestRefusal::NotYet);
        }
        Ok(())
    }

    /// Hailing `person`: a talk step for them is done, a quest handed in, or
    /// they greet. Rewards come with [`News::Completed`].
    pub fn hail(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        person: &str,
        who: &Speaker,
    ) -> Result<Reply, LoadError> {
        let p = self
            .person(person)
            .ok_or_else(|| LoadError(format!("no person `{person}`")))?;
        // A quest handed back comes first, then a talk step, then the greeting.
        let ids: Vec<String> = log.active.keys().cloned().collect();
        for id in ids {
            if let Some((done, news)) = self.hand_in(rules, log, p, &id)? {
                let mut r = self.reply(p, &done, who);
                r.news.push(news);
                return Ok(r);
            }
        }
        if let Some(r) = self.talk_step(log, p, None, who) {
            return self.then_hand_in(rules, log, p, r, who);
        }
        Ok(self.reply(p, &p.hail, who))
    }

    /// Saying `keyword` to `person`.
    pub fn say(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        person: &str,
        keyword: &str,
        who: &Speaker,
    ) -> Result<Reply, LoadError> {
        let p = self
            .person(person)
            .ok_or_else(|| LoadError(format!("no person `{person}`")))?;
        let k = keyword.trim().to_lowercase();
        if let Some(r) = self.talk_step(log, p, Some(&k), who) {
            return self.then_hand_in(rules, log, p, r, who);
        }
        let Some(t) = p.topics.get(&k) else {
            return Ok(self.reply(p, &self.file.lines.unknown, who));
        };
        let Some(offer) = &t.offer else {
            return Ok(self.reply(p, &t.say, who));
        };
        match self.can_take(log, offer, who.level) {
            Ok(()) => {
                let mut r = self.reply(p, &t.say, who);
                r.offer = Some(offer.clone());
                Ok(r)
            }
            Err(QuestRefusal::Done) => Ok(self.reply(p, t.after.as_deref().unwrap_or(&t.say), who)),
            Err(QuestRefusal::OnIt) => Ok(self.reply(p, &self.file.lines.on_it, who)),
            Err(QuestRefusal::TooLow(l)) => Ok(self.reply(
                p,
                &self.file.lines.too_low.replace("{level}", &l.to_string()),
                who,
            )),
            Err(_) => Ok(self.reply(p, &self.file.lines.not_yet, who)),
        }
    }

    /// The first active quest whose current step is talking to `p` (with
    /// `keyword`, when the step wants one) moves on.
    fn talk_step(
        &self,
        log: &mut QuestLog,
        p: &Person,
        keyword: Option<&str>,
        who: &Speaker,
    ) -> Option<Reply> {
        let hit = log.active.iter().find_map(|(id, a)| {
            let q = self.quest(id)?;
            let s = q.steps.get(a.step)?;
            let fits = s.kind == StepKind::Talk
                && s.to.as_deref() == Some(p.id.as_str())
                && s.keyword.as_deref() == keyword;
            fits.then(|| (id.clone(), s.reply.clone()))
        })?;
        let (id, reply) = hit;
        let news = self.advance(log, &id);
        let mut r = self.reply(p, reply.as_deref().unwrap_or(&p.hail), who);
        r.news = news;
        Some(r)
    }

    /// Hands `id` in to `p` when every step is done and `p` takes it back.
    fn hand_in(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        p: &Person,
        id: &str,
    ) -> Result<Option<(String, News)>, LoadError> {
        let Some(q) = self.quest(id) else {
            return Ok(None);
        };
        let ready = log.active.get(id).is_some_and(|a| a.step >= q.steps.len());
        if !ready || self.turn_in_of(q) != p.id {
            return Ok(None);
        }
        let reward = self.reward(rules, q)?;
        log.active.remove(id);
        log.done.insert(id.to_string());
        Ok(Some((
            q.done.clone(),
            News::Completed {
                quest: id.to_string(),
                reward,
            },
        )))
    }

    /// A talk step done with `p` may finish its quest at once (when `p` takes it back).
    fn then_hand_in(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        p: &Person,
        mut r: Reply,
        who: &Speaker,
    ) -> Result<Reply, LoadError> {
        let ids: Vec<String> = (r.news.iter())
            .filter_map(|n| match n {
                News::Advanced { quest, .. } => Some(quest.clone()),
                _ => None,
            })
            .collect();
        for id in ids {
            if let Some((done, news)) = self.hand_in(rules, log, p, &id)? {
                r.text = format!("{} {}", r.text, fill(&done, who));
                r.keywords = keywords(&r.text);
                r.news.push(news);
            }
        }
        Ok(r)
    }

    fn advance(&self, log: &mut QuestLog, id: &str) -> Vec<News> {
        let a = log.active.get_mut(id).expect("advancing an active quest");
        a.step += 1;
        a.have = 0;
        vec![News::Advanced {
            quest: id.to_string(),
            step: a.step,
        }]
    }

    /// Takes `quest`.
    pub fn accept(
        &self,
        log: &mut QuestLog,
        quest: &str,
        level: u32,
    ) -> Result<News, QuestRefusal> {
        self.can_take(log, quest, level)?;
        log.active.insert(quest.to_string(), Active::default());
        Ok(News::Accepted {
            quest: quest.to_string(),
        })
    }

    /// Gives `quest` up (it may be taken again).
    pub fn abandon(&self, log: &mut QuestLog, quest: &str) -> Option<News> {
        log.active.remove(quest).map(|_| News::Abandoned {
            quest: quest.to_string(),
        })
    }

    /// The character killed (or helped kill) a `creature`. `roll` in [0, 1)
    /// decides collect drops (one roll per kill).
    pub fn on_kill(&self, log: &mut QuestLog, creature: &str, roll: f32) -> Vec<News> {
        let ids: Vec<String> = log.active.keys().cloned().collect();
        let mut news = vec![];
        for id in ids {
            let Some(q) = self.quest(&id) else { continue };
            let a = &log.active[&id];
            let Some(s) = q.steps.get(a.step) else {
                continue;
            };
            let counts = match s.kind {
                StepKind::Kill => true,
                StepKind::Collect => roll < s.chance,
                _ => false,
            };
            if counts && s.targets.iter().any(|t| t == creature) {
                news.extend(self.count(log, &id, s));
            }
        }
        news
    }

    /// The character came to `place`.
    pub fn on_reach(&self, log: &mut QuestLog, place: &str) -> Vec<News> {
        let ids: Vec<String> = log.active.keys().cloned().collect();
        let mut news = vec![];
        for id in ids {
            let Some(q) = self.quest(&id) else { continue };
            let a = &log.active[&id];
            let Some(s) = q.steps.get(a.step) else {
                continue;
            };
            if s.kind == StepKind::Explore && s.place.as_deref() == Some(place) {
                news.extend(self.count(log, &id, s));
            }
        }
        news
    }

    fn count(&self, log: &mut QuestLog, id: &str, s: &Step) -> Vec<News> {
        let a = log.active.get_mut(id).expect("counting an active quest");
        a.have += 1;
        let mut news = vec![News::Progress {
            quest: id.to_string(),
            step: a.step,
            have: a.have,
            need: s.count,
        }];
        if a.have >= s.count {
            news.extend(self.advance(log, id));
        }
        news
    }

    /// What `q` pays: XP and coin at its level, standing for its faction.
    pub fn reward(&self, rules: &Rules, q: &QuestDef) -> Result<Reward, LoadError> {
        let xp = rules.quest_xp(q.level, &q.size)?;
        let hours = rules.quests.rewards.coin_hours[&q.size] as f64;
        let coin = (rules.wage(q.level) * hours).round() as u64;
        let standing = match &q.faction {
            Some(f) => rules.standing_changes(f, FactionEvent::Quest(&q.size))?,
            None => vec![],
        };
        Ok(Reward { xp, coin, standing })
    }

    /// The journal line for where `log` stands on `quest`: the step's text
    /// with its count, or the way back.
    pub fn journal_line(&self, log: &QuestLog, quest: &str) -> Option<String> {
        let q = self.quest(quest)?;
        let a = log.active.get(quest)?;
        Some(match q.steps.get(a.step) {
            Some(s) if s.count > 1 => format!("{} ({}/{})", s.text, a.have, s.count),
            Some(s) => s.text.clone(),
            None => q.back.clone(),
        })
    }
}
