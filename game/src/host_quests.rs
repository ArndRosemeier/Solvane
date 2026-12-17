//! Quests on the host: talking to the named people of `quests.json`, taking
//! and giving up quests, kills and places counting towards them, and the
//! rewards (XP through [`Host::grant_xp`], coin into the purse, faction
//! standing). Collecting is real: quest things drop onto bodies
//! ([`Host::quest_drops`]), collect steps count the bags after every change
//! to them ([`Host::quest_items`]), and handing in takes the things. The rules are `solvane_rules::quests`; this decides who may talk
//! to whom (near enough, alive) and tells the world ([`Event::Said`],
//! [`Event::Quest`]).

use super::{flat, Event, Host, Refused};
use crate::host::XpFrom;
use crate::intent::PlayerId;
use solvane_rules::inventory::{Goods, Inventory, ItemOp, Loc, Thing};
use solvane_rules::quests::{News, QuestBook, Reply, Speaker, Step};
use solvane_rules::UnitId;
use std::sync::Arc;

/// Mutate only via Host::set_quest_person.
#[derive(Default)]
pub(super) struct Posts(std::collections::BTreeMap<String, [f32; 3]>);

/// Speech, service and trade need the same floor. A customer standing
/// under a raised shop can be within five metres of its keeper.
pub fn interaction_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    if solvane_rules::fight::same_floor(a, b) {
        flat(a, b).hypot(a[1] - b[1])
    } else {
        f32::INFINITY
    }
}

/// How near (m) a player must stand to talk to someone.
pub const TALK_M: f32 = 5.0;

/// A place a quest can send players to: its map id, where and how near counts.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestPlace {
    pub id: String,
    pub at: [f32; 2],
    pub radius: f32,
}

/// The map places quests send players to, each with the ground it takes
/// (an unknown place is an error: no quest step that can never be done).
pub fn quest_places(
    map: &solvane_areas::world::WorldMap,
    book: &QuestBook,
) -> Result<Vec<QuestPlace>, String> {
    book.places()
        .into_iter()
        .map(|id| {
            let p = (map.places.iter().find(|p| p.id == id))
                .ok_or_else(|| format!("quests.json: no map place {id}"))?;
            Ok(QuestPlace {
                radius: p.footprint_m.unwrap_or(40.0).max(25.0),
                at: p.at,
                id,
            })
        })
        .collect()
}

/// How many of the things the collect step `s` takes are in `inv`'s bags.
pub fn held(inv: &Inventory, s: &Step) -> u32 {
    (inv.cells().into_iter())
        .filter_map(|(_, st)| st)
        .filter(|st| matches!(&st.thing, Thing::Goods(g) if s.takes(g)))
        .map(|st| st.count)
        .sum()
}

impl Host {
    /// The dial is a permanent clue. Opening it helps the party, but each
    /// witness needs to stand beside it to read the lower sight.
    pub fn install_tide_dial(&mut self, at: [f32; 3]) -> Result<(), String> {
        self.install_mechanism(super::Mechanism::key_source(
            crate::towns::TIDE_DIAL,
            at,
            "Sight the drowned temple",
            "A third glimmer moves below the fork",
        ))
    }

    /// The world's quests (`data/world/<world>/quests.json`).
    pub fn set_quests(&mut self, book: Arc<QuestBook>) {
        self.quest_book = Some(book);
    }

    pub fn quests(&self) -> Option<&QuestBook> {
        self.quest_book.as_deref()
    }

    /// Where the named people stand now (the game puts them in the towns).
    pub fn set_quest_person(&mut self, id: &str, feet: [f32; 3]) {
        self.quest_people.0.insert(id.to_string(), feet);
    }

    /// The places quests send players to; a player within `radius` of one
    /// has reached it.
    pub fn set_quest_places(&mut self, places: Vec<QuestPlace>) {
        self.quest_places = places;
    }

    /// Where a named person stands, if they are in the world.
    pub fn quest_person(&self, id: &str) -> Option<[f32; 3]> {
        self.quest_people.0.get(id).copied()
    }

    fn speaker(&self, who: PlayerId) -> Option<Speaker> {
        let p = self.players.get(&who)?;
        let people =
            (self.rules.races.get(&p.kit.race)).map_or(p.kit.race.clone(), |r| r.name.clone());
        let class =
            (self.rules.classes.get(&p.kit.class)).map_or(p.kit.class.clone(), |c| c.name.clone());
        Some(Speaker {
            name: p.name.clone(),
            class,
            people,
            level: p.kit.level,
        })
    }

    /// Whether `who` may talk to `person` now; refuses (an event) if not.
    fn may_talk(&mut self, who: PlayerId, person: &str) -> bool {
        let (Some(p), Some(at)) = (self.players.get(&who), self.quest_people.0.get(person)) else {
            self.emit(Event::Refused {
                who,
                why: Refused::NoOne,
            });
            return false;
        };
        let why = if p.dead_since.is_some() {
            Some(Refused::Dead)
        } else if interaction_distance(p.feet, *at) > TALK_M {
            Some(Refused::TooFar)
        } else {
            None
        };
        if let Some(why) = why {
            self.emit(Event::Refused { who, why });
            return false;
        }
        self.quest_book.is_some()
    }

    pub(super) fn hail(&mut self, who: PlayerId, person: &str) {
        self.talk(who, person, None);
    }

    pub(super) fn ask(&mut self, who: PlayerId, person: &str, keyword: &str) {
        self.talk(who, person, Some(keyword));
    }

    fn talk(&mut self, who: PlayerId, person: &str, keyword: Option<&str>) {
        if !self.may_talk(who, person) {
            return;
        }
        let (Some(book), Some(speaker)) = (self.quest_book.clone(), self.speaker(who)) else {
            return;
        };
        // What is handed in must be in the bags now.
        self.quest_items(who);
        let rules = self.rules;
        let p = self.players.get_mut(&who).expect("checked in may_talk");
        // A hand-in commits the journal and its equipment together, even
        // when a single reply completes several quests.
        let mut next = p.kit.quests.clone();
        let r = match keyword {
            None => book.hail(rules, &mut next, person, &speaker),
            Some(k) => book.say(rules, &mut next, person, k, &speaker),
        };
        let mut reply: Reply = match r {
            Ok(r) => r,
            Err(_) => {
                self.emit(Event::Refused {
                    who,
                    why: Refused::NoOne,
                });
                return;
            }
        };
        let mut bag = None;
        let mut failure = None;
        for n in &reply.news {
            let News::Completed { quest, .. } = n else {
                continue;
            };
            if !book.quest(quest).is_some_and(|q| q.equipment) {
                continue;
            }
            let inv = bag.get_or_insert_with(|| p.inventory.clone());
            let seed = quest
                .bytes()
                .fold(self.loot_seed ^ u64::from(who.0), |s, b| {
                    engine::rng::mix64(s ^ u64::from(b))
                });
            match rules.first_upgrade(inv, seed) {
                Ok(Some(item)) => {
                    let name = item.name.clone();
                    let thing = Thing::Gear(Box::new(item));
                    if let Err(why) = inv.apply(rules, ItemOp::Take { thing, count: 1 }) {
                        failure = Some(format!(
                            "{} Make room and speak to me again.",
                            why.message()
                        ));
                        break;
                    }
                    reply.text.push_str(&format!("\n\nReceived {name}."));
                }
                Ok(None) => reply
                    .text
                    .push_str("\n\nYou already have better equipment."),
                Err(e) => {
                    failure = Some(format!("Equipment unavailable ({e}). Please try again."));
                    break;
                }
            }
        }
        if let Some(reason) = failure {
            reply.news.clear();
            reply.offer = None;
            reply.keywords.clear();
            reply.text = reason;
            self.emit(Event::Said { who, reply });
            return;
        }
        if let Some(inv) = bag {
            p.inventory = inv;
        }
        p.kit.quests = next;
        let news = reply.news.clone();
        self.emit(Event::Said { who, reply });
        for n in news {
            self.quest_news(who, n);
        }
    }

    pub(super) fn accept_quest(&mut self, who: PlayerId, quest: &str) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        // Only from its giver, face to face.
        let giver = book.quest(quest).map(|q| q.giver.clone());
        if let Some(g) = &giver {
            if !self.may_talk(who, g) {
                return;
            }
        }
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        match book.accept(&mut p.kit.quests, quest, p.kit.level) {
            Ok(news) => {
                self.quest_news(who, news);
                // Fangs looted before the quest was taken count from the start.
                self.quest_items(who);
            }
            Err(why) => self.emit(Event::QuestRefused {
                who,
                quest: quest.to_string(),
                why,
            }),
        }
    }

    pub(super) fn abandon_quest(&mut self, who: PlayerId, quest: &str) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if let Some(news) = book.abandon(&mut p.kit.quests, quest) {
            self.quest_news(who, news);
        }
    }

    /// Demos and verify runs: `who` is on `quest` at once (no giver near),
    /// with `things` in the bags.
    pub fn demo_quest(&mut self, who: PlayerId, quest: &str, things: Vec<(Thing, u32)>) {
        let rules = self.rules;
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        for (thing, count) in things {
            let _ = p.inventory.apply(rules, ItemOp::Take { thing, count });
        }
        (p.kit.quests.active).insert(quest.to_string(), Default::default());
        self.quest_items(who);
    }

    /// A mob died: it counts for everyone who shares its XP (the party in range).
    pub(super) fn quest_kill(&mut self, credit: &super::items::KillCredit) {
        let unit = credit.unit();
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let creature = m.creature.clone();
        // The body holds the quest things of the player whose loot it is
        // (`roll_loot`). The others who share the kill get theirs straight
        // into their bags: collect credit goes to everyone on the quest.
        let rules = self.rules;
        for &w in credit.sharers() {
            let p = self.players.get_mut(&w).expect("listed above");
            for n in book.on_kill(&mut p.kit.quests, &creature) {
                self.quest_news(w, n);
            }
            if w == credit.owner() {
                continue;
            }
            let mut taken = vec![];
            for g in self.quest_drops(w, unit, &creature) {
                let (name, thing) = (g.name.clone(), Thing::Goods(g));
                let p = self.players.get_mut(&w).expect("listed above");
                match p.inventory.apply(rules, ItemOp::Take { thing, count: 1 }) {
                    Ok(_) => taken.push(name),
                    Err(why) => self.emit(Event::ItemRefused { who: w, why }),
                }
            }
            if !taken.is_empty() {
                self.emit(Event::Looted {
                    who: w,
                    corpse: unit,
                    coin: 0,
                    things: taken,
                });
                self.quest_items(w);
            }
        }
    }

    /// The quest things the kill of `unit` (a `creature`) leaves on its body
    /// for `who`, whose loot it is: one for each collect step they are on
    /// that names the creature, by the step's chance. One roll per kill,
    /// player and step, from the loot seed (replays, co-op).
    pub(super) fn quest_drops(&self, who: PlayerId, unit: UnitId, creature: &str) -> Vec<Goods> {
        let (Some(book), Some(p)) = (self.quest_book.as_deref(), self.players.get(&who)) else {
            return vec![];
        };
        // What lies unlooted on their other kills counts as had: two bodies
        // never hold three fetishes for a quest that asks for two.
        let lying = |s: &Step| -> u32 {
            (self.corpses.values())
                .flatten()
                .filter(|c| c.owner == who)
                .flat_map(|c| &c.things)
                .filter(|(t, _)| matches!(t, Thing::Goods(g) if s.takes(g)))
                .map(|(_, n)| *n)
                .sum()
        };
        let roll = |salt: u64| {
            engine::rng::unit_of_u64(engine::rng::mix64(
                self.loot_seed
                    ^ (unit as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ (who.0 as u64) << 56
                    ^ salt << 40
                    ^ self.tick,
            ))
        };
        (book.drops(&p.kit.quests, creature, &|s| {
            held(&p.inventory, s) + lying(s)
        }))
        .into_iter()
        .enumerate()
        .filter(|(i, d)| roll(*i as u64) < d.chance)
        .map(|(_, d)| d.thing)
        .collect()
    }

    /// `who`'s bags changed, or they took a quest: collect steps count what
    /// the bags hold now. Called after every change to a player's things.
    pub(super) fn quest_items(&mut self, who: PlayerId) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if p.kit.quests.active.is_empty() {
            return;
        }
        let inv = &p.inventory;
        let news = book.on_items(&mut p.kit.quests, &|s| held(inv, s));
        for n in news {
            self.quest_news(who, n);
        }
    }

    /// The things of `quest`'s collect steps leave `who`'s bags: handed in
    /// (what each step asked for), or the quest given up. A quest thing has
    /// no other use, so none of it stays behind either way; trophies are
    /// ordinary loot and stay unless handed in.
    fn quest_things_leave(&mut self, who: PlayerId, quest: &str, handed_in: bool) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let rules = self.rules;
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        for s in book.takes(quest) {
            let mut left = match (s.trophy.is_some(), handed_in) {
                (true, true) => s.count,
                (true, false) => 0,
                (false, _) => u32::MAX,
            };
            let stacks: Vec<(Loc, u32)> = (p.inventory.cells().into_iter())
                .filter_map(|(l, st)| st.map(|st| (l, st)))
                .filter(|(_, st)| matches!(&st.thing, Thing::Goods(g) if s.takes(g)))
                .map(|(l, st)| (l, st.count))
                .collect();
            for (from, n) in stacks {
                let count = n.min(left);
                if count == 0 {
                    break;
                }
                if p.inventory
                    .apply(rules, ItemOp::Give { from, count })
                    .is_ok()
                {
                    left -= count;
                }
            }
        }
    }

    /// Check map visits and reachable discoveries for each active journal on the host tick.
    pub(super) fn quest_places_reached(&mut self) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let mut found = vec![];
        let mut studied = vec![];
        for (w, p) in &self.players {
            if p.kit.quests.active.is_empty() || p.dead_since.is_some() {
                continue;
            }
            // The first reader unlocks the clue for everyone. Later visitors can
            // study it at the same spot without resetting the shared mechanism.
            for id in book.clues(&p.kit.quests) {
                if self.can_study(*w, id) {
                    studied.push((*w, id.to_owned()));
                }
            }
            for place in &self.quest_places {
                let d = (p.feet[0] - place.at[0]).hypot(p.feet[2] - place.at[1]);
                if d <= place.radius {
                    found.push((*w, place.id.clone()));
                }
            }
        }
        for (w, fixture) in studied {
            let p = self.players.get_mut(&w).expect("listed above");
            for n in book.on_discovery(&mut p.kit.quests, &fixture) {
                self.quest_news(w, n);
            }
        }
        for (w, place) in found {
            let p = self.players.get_mut(&w).expect("listed above");
            for n in book.on_reach(&mut p.kit.quests, &place) {
                self.quest_news(w, n);
            }
        }
    }

    /// Tells the world and pays what a quest finished brings.
    fn quest_news(&mut self, who: PlayerId, news: News) {
        if let News::Abandoned { quest } = &news {
            self.quest_things_leave(who, &quest.clone(), false);
        }
        if let News::Completed { quest, reward } = &news {
            let (quest, reward) = (quest.clone(), reward.clone());
            self.quest_things_leave(who, &quest, true);
            if let Some(p) = self.players.get_mut(&who) {
                if reward.coin > 0 {
                    let _ = p.inventory.apply(self.rules, ItemOp::Coin(reward.coin));
                }
            }
            self.change_standing(who, &reward.standing);
            self.emit(Event::Quest { who, news });
            self.grant_xp(who, reward.xp, XpFrom::Quest { id: quest });
            // Another quest may have counted the same things.
            self.quest_items(who);
            return;
        }
        self.emit(Event::Quest { who, news });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use solvane_areas::{Site, SiteKind};
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    fn host() -> Host {
        let book = QuestBook::load(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/world/veridia/quests.json"),
            rules(),
        )
        .unwrap();
        let sites: Vec<Site> = vec![Site {
            name: "Barrow".into(),
            kind: SiteKind::Poi,
            at: [10.0, 0.0],
            radius_m: 5.0,
            points: vec![[10.0, 0.0]],
        }];
        let mut h = Host::new(rules(), crate::host::OpenGround, "Downs", sites);
        h.set_quests(Arc::new(book));
        h
    }

    fn events(h: &mut Host) -> Vec<Event> {
        h.take_events().into_iter().map(|e| e.event).collect()
    }

    #[test]
    fn the_tree_house_shop_cannot_be_used_from_below() {
        let mut h = host();
        let me = h
            .join_as(
                "Ava",
                crate::host::Kit::new("ranger", "elf", 1),
                [0.; 3],
                0.,
            )
            .unwrap();
        assert!(interaction_distance([0.; 3], [0., 2., 0.]).is_finite());
        assert!(interaction_distance([0.; 3], [0., 2.01, 0.]).is_infinite());
        for module in [
            include_str!("host_bank.rs"),
            include_str!("host_trade.rs"),
            include_str!("host_services.rs"),
        ] {
            assert!(module.contains("interaction_distance(") && !module.contains(".quest_people"));
        }
        let id = "rowan_spindle";
        let hail = Intent::Hail { person: id.into() };
        h.set_quest_person(id, [0., 3.6, 0.]);
        h.apply_intent(me, hail.clone());
        assert!(events(&mut h).iter().any(|e| matches!(
            e,
            Event::Refused {
                why: Refused::TooFar,
                ..
            }
        )));
        assert!(h.counter(me, id).is_err());
        h.put_player(me, [1., 3.6, 0.], 0.);
        h.apply_intent(me, hail);
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::Said { .. })));
        assert_eq!(h.counter(me, id).unwrap().trade, "outfitter");
    }

    #[test]
    fn market_stories_visit_each_district_and_pay_on_return() {
        let mut h = host();
        let me = h.join("Linn", [0.; 3], 0.);
        for (quest, giver, word, trader, keeper) in [
            ("the_fourth_stroke", "orrin_bell", "hammer", "brakka", "drinn"),
            ("the_broth_song", "niva_rime", "song", "helka", "arvi"),
            ("a_fish_of_ash", "whittle_post", "fish", "sireth", "iseth"),
            ("a_light_in_the_register", "lorn_pear", "light", "ilva_prism", "sael_ink"),
            ("the_hive_that_walked", "sennel", "bees", "marrel_hive", "nemi_bark"),
        ] {
            h.set_quest_person(giver, [1., 0., 0.]);
            h.set_quest_person(trader, [1., 60., 0.]);
            h.set_quest_person(keeper, [1., 80., 0.]);
            h.apply_intent(me, Intent::Ask { person: giver.into(), keyword: word.into() });
            assert!(events(&mut h).iter().any(|e| matches!(e, Event::Said { reply, .. }
                if reply.offer.as_deref() == Some(quest))));
            h.apply_intent(me, Intent::AcceptQuest(quest.into()));
            assert!(h.counter(me, trader).is_err());
            for (id, y) in [(trader, 60.), (keeper, 80.), (giver, 0.)] {
                h.put_player(me, [0., y, 0.], 0.);
                h.apply_intent(me, Intent::Hail { person: id.into() });
            }
            assert!(h.player(me).unwrap().kit.quests.done.contains(quest), "{quest}");
        }
    }

    #[test]
    fn first_return_needs_space_and_pays_only_once() {
        let mut h = host();
        let me = h
            .join_as(
                "Ava",
                crate::host::Kit::new("paladin", "human", 1),
                [0.; 3],
                0.,
            )
            .unwrap();
        let id = "the_linnet_by_land";
        let giver = "nellis_stern";
        h.set_quest_person(giver, [1., 0., 0.]);
        h.set_quest_person("ysolde_varre", [1., 0., 0.]);
        h.apply_intent(me, Intent::AcceptQuest(id.into()));
        h.apply_intent(
            me,
            Intent::Hail {
                person: "ysolde_varre".into(),
            },
        );
        let inv = &mut h.players.get_mut(&me).unwrap().inventory;
        let fill = Thing::Gear(Box::new(rules().first_upgrade(inv, 9).unwrap().unwrap()));
        while inv
            .apply(
                rules(),
                ItemOp::Take {
                    thing: fill.clone(),
                    count: 1,
                },
            )
            .is_ok()
        {}
        let from = inv
            .cells()
            .into_iter()
            .find(|(_, s)| s.is_some_and(|s| s.thing == fill))
            .unwrap()
            .0;
        let before = h.player(me).unwrap().kit.clone();
        let _ = events(&mut h);
        let turn_in = Intent::Hail {
            person: giver.into(),
        };
        h.apply_intent(me, turn_in.clone());
        assert_eq!(h.player(me).unwrap().kit, before);
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::Said { reply, .. }
            if reply.text.contains("Make room") && reply.news.is_empty())));
        h.players
            .get_mut(&me)
            .unwrap()
            .inventory
            .apply(rules(), ItemOp::Give { from, count: 1 })
            .unwrap();
        h.apply_intent(me, turn_in.clone());
        assert!(h.player(me).unwrap().kit.quests.done.contains(id));
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::Said { reply, .. }
            if reply.text.contains("Received "))));
        let paid = h.inventory(me).unwrap().clone();
        h.apply_intent(me, turn_in);
        assert_eq!(h.inventory(me).unwrap(), &paid);
        assert!(!events(&mut h).iter().any(|e| matches!(e, Event::Xp { .. })));
    }

    #[test]
    fn a_sergeant_gives_a_kill_quest_that_kills_finish_and_hand_in_pays() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        // Too far away first.
        h.set_quest_person("maren_holt", [20.0, 0.0, 0.0]);
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        assert!(events(&mut h).iter().any(|e| matches!(
            e,
            Event::Refused {
                why: Refused::TooFar,
                ..
            }
        )));
        h.set_quest_person("maren_holt", [2.0, 0.0, 0.0]);
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        let said = events(&mut h);
        let reply = said
            .iter()
            .find_map(|e| match e {
                Event::Said { reply, .. } => Some(reply.clone()),
                _ => None,
            })
            .expect("she answers");
        assert!(reply.keywords.iter().any(|k| k == "redjaws"), "{reply:?}");
        h.apply_intent(
            me,
            Intent::Ask {
                person: "maren_holt".into(),
                keyword: "redjaws".into(),
            },
        );
        let offer = events(&mut h)
            .iter()
            .find_map(|e| match e {
                Event::Said { reply, .. } => reply.offer.clone(),
                _ => None,
            })
            .expect("she offers a quest");
        assert_eq!(offer, "redjaws_by_the_road");
        h.apply_intent(me, Intent::AcceptQuest(offer.clone()));
        assert!(events(&mut h).iter().any(|e| matches!(
            e,
            Event::Quest {
                news: News::Accepted { .. },
                ..
            }
        )));
        // Four kills.
        for _ in 0..4 {
            let prey = h.spawn_test_prey(me, "redjaw_scout", 1.5).unwrap();
            h.apply_intent(me, Intent::Target(Some(prey as u32)));
            h.apply_intent(me, Intent::AutoAttack(true));
            let mut t = 0;
            while h.fight().unit(prey).alive() && t < 400 {
                h.tick();
                t += 1;
            }
            assert!(!h.fight().unit(prey).alive());
        }
        let ev = events(&mut h);
        assert!(
            ev.iter().any(|e| matches!(
                e,
                Event::Quest {
                    news: News::Advanced { .. },
                    ..
                }
            )),
            "the kills are done: {:?}",
            ev.iter()
                .filter(|e| matches!(e, Event::Quest { .. }))
                .collect::<Vec<_>>()
        );
        let coin0 = h.player(me).unwrap().inventory.coin();
        let xp0 = h.player(me).unwrap().kit.xp;
        // Just one point still fits. The event must match the actual gain.
        let yeomanry = "valenport_yeomanry";
        let cap = h.rules.factions.range.max;
        let to_edge = cap - 1.0 - h.standing_of(me, yeomanry);
        h.change_standing(me, &[(yeomanry.into(), to_edge)]);
        h.take_events();
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        let ev = events(&mut h);
        let reward = ev
            .iter()
            .find_map(|e| match e {
                Event::Quest {
                    news: News::Completed { reward, .. },
                    ..
                } => Some(reward.clone()),
                _ => None,
            })
            .expect("handed in");
        let p = h.player(me).unwrap();
        assert_eq!(p.inventory.coin(), coin0 + reward.coin);
        assert!(p.kit.xp > xp0 || p.kit.level > 10, "XP paid");
        assert!(p.kit.quests.done.contains("redjaws_by_the_road"));
        assert_eq!(h.standing_of(me, yeomanry), cap);
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Standing { who, faction, by }
                if *who == me && faction == yeomanry && *by == 1.0
        )));
    }

    /// Kills a one-hit `creature` in front of `me`; returns its unit.
    fn kill(h: &mut Host, me: PlayerId, creature: &str) -> UnitId {
        let prey = h.spawn_test_prey(me, creature, 1.5).unwrap();
        h.apply_intent(me, Intent::Target(Some(prey as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        for _ in 0..400 {
            if !h.fight().unit(prey).alive() {
                break;
            }
            h.tick();
        }
        assert!(!h.fight().unit(prey).alive());
        prey
    }

    fn count_of(h: &Host, me: PlayerId, name: &str) -> u32 {
        (h.inventory(me).unwrap().cells().into_iter())
            .filter_map(|(_, s)| s)
            .filter(|s| s.thing.name() == name)
            .map(|s| s.count)
            .sum()
    }

    fn quest_news(ev: &[Event]) -> Vec<News> {
        (ev.iter())
            .filter_map(|e| match e {
                Event::Quest { news, .. } => Some(news.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn bone_fetishes_lie_on_the_cacklers_and_the_sergeant_takes_them() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.set_quest_person("maren_holt", [2.0, 0.0, 0.0]);
        // Without the quest a cackler carries no fetish.
        let first = kill(&mut h, me, "redjaw_bone_cackler");
        let fetish_on = |h: &Host, u: UnitId| {
            h.corpses()
                .find(|(c, _)| *c == u)
                .is_some_and(|(_, c)| c.things.iter().any(|(t, _)| t.name() == "Bone Fetish"))
        };
        assert!(!fetish_on(&h, first));
        let p = h.players.get_mut(&me).unwrap();
        p.kit.quests.done.insert("redjaws_by_the_road".into());
        h.apply_intent(me, Intent::AcceptQuest("the_cacklers_stones".into()));
        events(&mut h);
        // With it, each body holds one until two are had: kills alone count nothing.
        let a = kill(&mut h, me, "redjaw_bone_cackler");
        let b = kill(&mut h, me, "redjaw_bone_cackler");
        let c = kill(&mut h, me, "redjaw_bone_cackler");
        assert!(fetish_on(&h, a) && fetish_on(&h, b));
        assert!(!fetish_on(&h, c), "two lie unlooted already: no third");
        assert!(quest_news(&events(&mut h)).is_empty());
        // The loot window marks it as a quest item.
        let view = crate::item_view::loot(&h, me, a).unwrap();
        let card = view
            .things
            .iter()
            .find(|c| c.name == "Bone Fetish")
            .unwrap();
        assert!(
            card.quest
                && card
                    .lines
                    .iter()
                    .any(|(l, _)| l.contains("The Cacklers' Stones"))
        );
        h.apply_intent(
            me,
            Intent::Loot {
                corpse: a as u32,
                index: None,
            },
        );
        assert!(quest_news(&events(&mut h)).contains(&News::Progress {
            quest: "the_cacklers_stones".into(),
            step: 0,
            have: 1,
            need: 2
        }));
        // Not handed in with one.
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        assert!(quest_news(&events(&mut h)).is_empty());
        h.apply_intent(
            me,
            Intent::Loot {
                corpse: b as u32,
                index: None,
            },
        );
        assert!(quest_news(&events(&mut h)).contains(&News::Advanced {
            quest: "the_cacklers_stones".into(),
            step: 1
        }));
        assert_eq!(count_of(&h, me, "Bone Fetish"), 2);
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        let news = quest_news(&events(&mut h));
        assert!(
            news.iter().any(|n| matches!(n, News::Completed { .. })),
            "{news:?}"
        );
        assert_eq!(count_of(&h, me, "Bone Fetish"), 0, "she took them");
    }

    #[test]
    fn a_friend_on_the_quest_gets_a_fetish_from_the_same_kill() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let friend = h.join("Bram", [3.0, 0.0, 0.0], 0.0);
        let far = h.join("Cade", [900.0, 0.0, 0.0], 0.0);
        for w in [me, friend, far] {
            let log = &mut h.players.get_mut(&w).unwrap().kit.quests;
            log.active
                .insert("the_cacklers_stones".into(), Default::default());
        }
        let body = kill(&mut h, me, "redjaw_bone_cackler");
        // Mine lies on the body; my friend's is in their bags and counts; far away, nothing.
        assert!(h.corpses().any(|(u, c)| u == body && c.owner == me));
        assert_eq!(count_of(&h, me, "Bone Fetish"), 0);
        assert_eq!(count_of(&h, friend, "Bone Fetish"), 1);
        assert_eq!(count_of(&h, far, "Bone Fetish"), 0);
        assert_eq!(
            h.player(friend).unwrap().kit.quests.active["the_cacklers_stones"].have,
            1
        );
    }

    #[test]
    fn fangs_in_the_bags_count_for_the_bounty_and_three_are_handed_over() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.set_quest_person("maren_holt", [2.0, 0.0, 0.0]);
        let give = |h: &mut Host, n: u32| {
            let fang = Thing::Goods(rules().trophy("gnoll", 9));
            let p = h.players.get_mut(&me).unwrap();
            (p.inventory.apply(
                rules(),
                ItemOp::Take {
                    thing: fang,
                    count: n,
                },
            ))
            .unwrap();
        };
        let fang_card = |h: &Host| {
            let v = crate::item_view::inventory(h, me, None).unwrap();
            (v.cells.into_iter())
                .filter_map(|(l, c)| c.map(|c| (l, c)))
                .find(|(_, c)| c.name == "Gnoll Fang")
                .unwrap()
        };
        // Two fangs looted before anyone asked: marked, so they are not sold blindly.
        give(&mut h, 2);
        let (at, card) = fang_card(&h);
        assert!(card.quest);
        assert!(
            card.lines
                .iter()
                .any(|(l, _)| l.contains("someone is asking")),
            "{:?}",
            card.lines
        );
        // Taking the bounty counts them at once.
        h.apply_intent(me, Intent::AcceptQuest("fangs_for_the_yeomanry".into()));
        assert!(quest_news(&events(&mut h)).contains(&News::Progress {
            quest: "fangs_for_the_yeomanry".into(),
            step: 0,
            have: 2,
            need: 3
        }));
        assert!(
            (fang_card(&h).1.lines.iter()).any(|(l, _)| l.contains("Fangs for the Yeomanry (2/3)"))
        );
        // Two more: done. Throwing the stack away opens the step again.
        give(&mut h, 2);
        h.quest_items(me);
        assert_eq!(
            h.player(me).unwrap().kit.quests.active["fangs_for_the_yeomanry"].step,
            1
        );
        h.apply_intent(me, Intent::Item(ItemOp::Destroy { from: at }));
        let a = h.player(me).unwrap().kit.quests.active["fangs_for_the_yeomanry"].clone();
        assert_eq!((a.step, a.have), (0, 0));
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        assert!(!quest_news(&events(&mut h))
            .iter()
            .any(|n| matches!(n, News::Completed { .. })));
        // Four in the bags: she takes three, one stays, and it is no quest item any more.
        give(&mut h, 4);
        h.quest_items(me);
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        assert!(quest_news(&events(&mut h))
            .iter()
            .any(|n| matches!(n, News::Completed { .. })));
        assert_eq!(count_of(&h, me, "Gnoll Fang"), 1);
        assert!(!fang_card(&h).1.quest);
    }

    #[test]
    fn every_quest_thing_has_an_icon() {
        let h = host();
        let icons = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui/icons/items");
        for q in &h.quests().unwrap().file.quests {
            for t in q.steps.iter().filter_map(|s| s.quest_thing()) {
                let icon = icons.join(format!("{}.webp", t.id));
                assert!(
                    icon.exists(),
                    "quest `{}`: no icon {}",
                    q.id,
                    icon.display()
                );
            }
        }
    }

    #[test]
    fn the_tide_dial_requires_a_personal_visit_below_the_span() {
        let mut h = host();
        let dial = [10., 3., 20.];
        let road = [10., 32., 20.];
        let quest = "a_third_glimmer";
        h.install_tide_dial(dial).unwrap();
        h.set_quest_person("irrai_gold", road);
        let mut join = |name| {
            let w = h.join_as(name, super::super::Kit::new("wizard", "drakeborn", 2), road, 0.).unwrap();
            h.apply_intent(w, Intent::AcceptQuest(quest.into()));
            w
        };
        let a = join("Ash");
        let b = join("Reed");
        let read = |h: &mut Host, w| {
            h.apply_intent(w, Intent::Interact(crate::towns::TIDE_DIAL.into()));
            h.quest_places_reached();
        };
        read(&mut h, a);
        assert!(!h.mechanism_open(crate::towns::TIDE_DIAL));
        h.put_player(a, dial, 0.);
        read(&mut h, a);
        assert_eq!(h.player(a).unwrap().kit.quests.active[quest].step, 1);
        assert_eq!(h.player(b).unwrap().kit.quests.active[quest].step, 0);
        h.put_player(b, dial, 0.);
        h.quest_places_reached();
        assert_eq!(h.player(b).unwrap().kit.quests.active[quest].step, 1);
    }

    #[test]
    fn veyn_clues_need_a_visit_but_the_cuff_choice_is_personal() {
        use crate::dungeon::veyn::{BOOK, NICHE, REGISTER, SEAL};
        use crate::host::{Kit, Mechanism};

        let mut h = host();
        let town = [0.; 3];
        let officer = "oren_vale";
        let doctor = "tessa_wynne";
        let first = "after_the_seal";
        let cuff = "the_seventh_niche";
        for id in [officer, doctor] {
            h.set_quest_person(id, town);
        }
        let sign_up = |h: &mut Host, name: &str| {
            let who = h
                .join_as(name, Kit::new("paladin", "human", 34), town, 0.)
                .unwrap();
            for id in [first, cuff] {
                h.apply_intent(who, Intent::AcceptQuest(id.into()));
            }
            who
        };
        let a = sign_up(&mut h, "Anja");
        let stops = [
            (BOOK, [11., 0., 0.]),
            (SEAL, [22., 0., 0.]),
            (REGISTER, [33., 0., 0.]),
            (NICHE, [33., -8., 0.]),
        ];
        for (id, pos) in stops {
            h.install_mechanism(Mechanism::key_source(id, pos, "Read", "Clue"))
                .unwrap();
            h.put_player(a, pos, 0.);
            h.quest_places_reached();
            assert!(h
                .quests()
                .unwrap()
                .clues(&h.player(a).unwrap().kit.quests)
                .any(|s| s == id));
            h.apply_intent(a, Intent::Interact(id.into()));
            h.quest_places_reached();
        }
        // A later visitor gets no credit at the market or through the floor.
        h.put_player(a, town, 0.);
        let b = sign_up(&mut h, "Linn");
        h.quest_places_reached();
        assert_eq!(h.player(b).unwrap().kit.quests.active[first].step, 0);
        for (_, pos) in stops {
            h.put_player(b, pos, 0.);
            h.quest_places_reached();
            h.quest_places_reached();
            if pos == stops[2].1 {
                assert_eq!(h.player(b).unwrap().kit.quests.active[cuff].step, 1);
            }
        }
        h.put_player(b, town, 0.);
        for who in [a, b] {
            for id in [officer, doctor] {
                h.apply_intent(who, Intent::Hail { person: id.into() });
            }
            let done = &h.player(who).unwrap().kit.quests.done;
            assert!(done.contains(first) && done.contains(cuff));
        }

        let publish = "a_name_in_the_ash";
        let sample = "the_colour_that_held";
        for (who, giver, choice, word, other, faction) in [
            (a, officer, publish, "publish", sample, "quarantine_wardens"),
            (
                b,
                doctor,
                sample,
                "sample",
                publish,
                "order_of_the_silver_beak",
            ),
        ] {
            let before = h.standing_of(who, faction);
            let ask = Intent::Ask {
                person: giver.into(),
                keyword: word.into(),
            };
            h.apply_intent(
                who,
                Intent::Hail {
                    person: giver.into(),
                },
            );
            assert!(events(&mut h)
                .iter()
                .any(|e| matches!(e, Event::Said { reply, .. }
                if reply.person == giver && reply.keywords.iter().any(|k| k == word))));
            h.apply_intent(who, ask.clone());
            assert!(events(&mut h)
                .iter()
                .any(|e| matches!(e, Event::Said { reply, .. }
                if reply.offer.as_deref() == Some(choice))));
            h.apply_intent(who, Intent::AcceptQuest(choice.into()));
            h.apply_intent(who, ask);
            h.apply_intent(who, Intent::AcceptQuest(other.into()));
            let log = &h.player(who).unwrap().kit.quests;
            assert!(log.done.contains(choice) && !log.active.contains_key(other));
            assert!(h.standing_of(who, faction) > before);
        }
        assert!(h.standing_of(a, "quarantine_wardens") > h.standing_of(b, "quarantine_wardens"));
        assert!(
            h.standing_of(b, "order_of_the_silver_beak")
                > h.standing_of(a, "order_of_the_silver_beak")
        );
    }

    #[test]
    fn going_to_a_place_counts_for_an_explore_quest() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.set_quest_person("tobin_marsh", [1.0, 0.0, 0.0]);
        h.set_quest_places(vec![
            QuestPlace {
                id: "broken_aqueduct".into(),
                at: [100.0, 0.0],
                radius: 30.0,
            },
            QuestPlace {
                id: "beacon_hill".into(),
                at: [300.0, 0.0],
                radius: 30.0,
            },
        ]);
        h.apply_intent(me, Intent::AcceptQuest("eyes_on_the_downs".into()));
        h.tick();
        assert!(h
            .player(me)
            .unwrap()
            .kit
            .quests
            .active
            .contains_key("eyes_on_the_downs"));
        h.players.get_mut(&me).unwrap().feet = [95.0, 0.0, 5.0];
        h.tick();
        h.players.get_mut(&me).unwrap().feet = [290.0, 0.0, 0.0];
        h.tick();
        let ev = events(&mut h);
        let steps = ev
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::Quest {
                        news: News::Advanced { .. },
                        ..
                    }
                )
            })
            .count();
        assert_eq!(steps, 2, "both places count");
    }
}
