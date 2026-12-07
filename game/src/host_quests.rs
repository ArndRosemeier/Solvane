//! Quests on the host: talking to the named people of `quests.json`, taking
//! and giving up quests, kills and places counting towards them, and the
//! rewards (XP through [`Host::grant_xp`], coin into the purse, faction
//! standing). The rules are `solvane_rules::quests`; this decides who may talk
//! to whom (near enough, alive) and tells the world ([`Event::Said`],
//! [`Event::Quest`]).

use super::{flat, Event, Host, Refused};
use crate::host::XpFrom;
use crate::intent::PlayerId;
use solvane_rules::inventory::ItemOp;
use solvane_rules::quests::{News, QuestBook, Reply, Speaker};
use solvane_rules::UnitId;
use std::sync::Arc;

/// How near (m, over the ground) a player must stand to talk to someone.
pub const TALK_M: f32 = 5.0;

/// A place a quest can send players to: its map id, where and how near counts.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestPlace {
    pub id: String,
    pub at: [f32; 2],
    pub radius: f32,
}

impl Host {
    /// The world's quests (`data/world/<world>/quests.json`).
    pub fn set_quests(&mut self, book: Arc<QuestBook>) {
        self.quest_book = Some(book);
    }

    pub fn quests(&self) -> Option<&QuestBook> {
        self.quest_book.as_deref()
    }

    /// Where the named people stand now (the game puts them in the towns).
    pub fn set_quest_person(&mut self, id: &str, feet: [f32; 3]) {
        self.quest_people.insert(id.to_string(), feet);
    }

    /// The places quests send players to; a player within `radius` of one
    /// has reached it.
    pub fn set_quest_places(&mut self, places: Vec<QuestPlace>) {
        self.quest_places = places;
    }

    /// Where a named person stands, if they are in the world.
    pub fn quest_person(&self, id: &str) -> Option<[f32; 3]> {
        self.quest_people.get(id).copied()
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
        let (Some(p), Some(at)) = (self.players.get(&who), self.quest_people.get(person)) else {
            self.emit(Event::Refused {
                who,
                why: Refused::NoOne,
            });
            return false;
        };
        let why = if p.dead_since.is_some() {
            Some(Refused::Dead)
        } else if flat(p.feet, *at) > TALK_M {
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
        let rules = self.rules;
        let p = self.players.get_mut(&who).expect("checked in may_talk");
        let r = match keyword {
            None => book.hail(rules, &mut p.kit.quests, person, &speaker),
            Some(k) => book.say(rules, &mut p.kit.quests, person, k, &speaker),
        };
        let reply: Reply = match r {
            Ok(r) => r,
            Err(_) => {
                self.emit(Event::Refused {
                    who,
                    why: Refused::NoOne,
                });
                return;
            }
        };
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
            Ok(news) => self.quest_news(who, news),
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

    /// A mob died: it counts for everyone who shares its XP (the party in range).
    pub(super) fn quest_kill(&mut self, unit: UnitId, killer: UnitId) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let (creature, at) = (m.creature.clone(), m.feet);
        let killer = self.fight.unit(killer).owner().unwrap_or(killer);
        let players_hand = self.player_of(killer).is_some()
            || (self.players.values()).any(|p| self.fight.unit(unit).threat_on(p.unit) > 0.0);
        if !players_hand {
            return;
        }
        let range = self.rules.session.xp.range;
        let who: Vec<PlayerId> = (self.players.iter())
            .filter(|(_, p)| flat(p.feet, at) <= range)
            .map(|(w, _)| *w)
            .collect();
        for w in who {
            // One roll per kill and player, from the loot seed and the unit.
            let roll = {
                let mut z = self.loot_seed
                    ^ (unit as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ (w.0 as u64) << 56
                    ^ self.tick;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
            };
            let p = self.players.get_mut(&w).expect("listed above");
            for n in book.on_kill(&mut p.kit.quests, &creature, roll) {
                self.quest_news(w, n);
            }
        }
    }

    /// Players standing at a place a quest sends them to (each tick).
    pub(super) fn quest_places_reached(&mut self) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        if self.quest_places.is_empty() {
            return;
        }
        let mut found = vec![];
        for (w, p) in &self.players {
            if p.kit.quests.active.is_empty() || p.dead_since.is_some() {
                continue;
            }
            for place in &self.quest_places {
                let d = (p.feet[0] - place.at[0]).hypot(p.feet[2] - place.at[1]);
                if d <= place.radius {
                    found.push((*w, place.id.clone()));
                }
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
        if let News::Completed { quest, reward } = &news {
            let (quest, reward) = (quest.clone(), reward.clone());
            if let Some(p) = self.players.get_mut(&who) {
                if reward.coin > 0 {
                    let _ = p.inventory.apply(self.rules, ItemOp::Coin(reward.coin));
                }
                for (f, v) in &reward.standing {
                    *p.kit.standing.entry(f.clone()).or_insert(0.0) += v;
                }
            }
            self.emit(Event::Quest { who, news });
            self.grant_xp(who, reward.xp, XpFrom::Quest { id: quest });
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
        assert!(!p.kit.standing.is_empty(), "standing changed");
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
