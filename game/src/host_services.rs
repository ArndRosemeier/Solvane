//! The host's side of town services: innkeepers and grave-keepers
//! (`data/services.json`, quests.json people with `serves`).
//!
//! A player names what they want ([`ServiceOp`]); the price comes from the
//! rules (`Rules::offer_price`, moved by the person's faction like a
//! vendor's, `Rules::trade_mod`) and is paid with one `ItemOp::Pay`. What a
//! service does to the gravestone goes through the death seam
//! (`Host::recover_stone`, host_death.rs).

use super::{Event, Host, Refused, TRADE_M};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_base::flat;
use solvane_rules::quests::below_market;
use solvane_rules::inventory::{Goods, ItemOp, Loc, Thing};
use solvane_rules::services::{Offer, SCROLL_KIND};

/// What a player asks of a service person (a quests.json person id).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ServiceOp {
    pub person: String,
    pub offer: Offer,
    /// For `Offer::Train`: the ability to learn.
    #[serde(default)]
    pub ability: Option<String>,
}

/// Where the player stands with one of their class's abilities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lore {
    /// On the sheet already.
    Known,
    /// The level is reached: learn it here now.
    Learn,
    /// Not reached yet: its scroll is for sale, to scribe at that level.
    Scroll,
    /// Its scroll is in the player's bags (scribe it from there).
    InBags,
    /// Earned on a quest. Neither this desk nor another hall sells it.
    Quest,
}

/// One of the class's abilities as its hall master lists it: every one, the
/// learned and the far-off too (Arnd, 2026-12-12).
#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub ability: String,
    pub name: String,
    pub level: u32,
    /// Kept on the Pastimes page of the Action Bars, never on a bar by itself.
    pub pastime: bool,
    /// Copper, for the lesson or the scroll; 0 when there is nothing to buy.
    pub price: u64,
    pub lore: Lore,
    pub not_now: Option<String>,
}

/// A live quote from the nearest willing hall master with a known post.
/// Only the desk checks whether the player is close enough to buy.
#[derive(Clone, Debug, PartialEq)]
pub struct TrainingLead {
    pub master: String,
    pub feet: [f32; 3],
    pub lesson: Lesson,
}

/// One offer as the player sees it now.
#[derive(Clone, Debug, PartialEq)]
pub struct DeskOffer {
    pub offer: Offer,
    /// Copper, after the person's faction moved it.
    pub price: u64,
    /// The part of the price the purse is short of and the recovered
    /// gravestone's coin pays.
    pub from_stone: u64,
    /// Why it cannot be had now, if it cannot.
    pub not_now: Option<String>,
}

/// A service person as a player meets them now.
#[derive(Clone, Debug, PartialEq)]
pub struct Desk {
    pub talk: bool,
    pub person: String,
    pub name: String,
    pub title: String,
    /// The people they are of (their portrait if they have none of their own).
    pub people: String,
    pub hail: String,
    /// The kind's name ("Innkeeper").
    pub kind: String,
    pub offers: Vec<DeskOffer>,
    pub passages: Vec<super::Passage>,
    /// The player's bind point is by this person.
    pub bound_here: bool,
    /// The coin waiting in the player's gravestone, if they have one.
    pub stone_coin: Option<u64>,
    pub purse: u64,
    /// A hall master's: every ability of the player's class, in level order.
    pub lessons: Vec<Lesson>,
    /// The player's class and level (the lessons' icons, far-off ones greyed).
    pub class: String,
    pub level: u32,
    /// What this hall's scrolls are called ("Scroll", "Manual").
    pub scroll_word: String,
    /// A hall master's hall, and why they teach this player nothing if so.
    pub hall: Option<String>,
    pub not_yours: Option<String>,
}

/// A bind point this close to a person counts as theirs (m).
const BOUND_HERE_M: f32 = 12.0;

// Even a master willing to trade may require more standing for lessons.
fn standing_allows_training(rules: &solvane_rules::Rules, standing: Option<f32>) -> bool {
    let want = &rules.quests.trainers.faction;
    let min = (rules.factions.tiers.iter())
        .find(|t| &t.id == want)
        .map_or(f32::MIN, |t| t.min);
    !standing.is_some_and(|s| s < min)
}

impl Host {
    /// A character from before a field lesson was added might be well past its
    /// level. The quest log, including a guest's, says whether they earned it.
    pub(super) fn restore_field_lessons(&self, kit: &mut super::Kit) {
        let Some(book) = self.quests() else { return };
        for (id, q) in book.field_lessons(&kit.class) {
            if kit.level >= q.requires.level && !kit.quests.done.contains(&q.id) {
                kit.untrained.insert(id.to_owned());
            }
        }
    }

    /// The same directions at level-up, in every hall and on an old scroll.
    pub(crate) fn field_lesson_hint(&self, class: &str, ability: &str) -> Option<String> {
        let teacher = self.quests()?.field_teacher(class, ability)?;
        let mut line = format!("Talk to {}", teacher.name);
        if let Some(home) = self.quest_home(&teacher.id) {
            line.push_str(&format!(" in {}", home.place));
        }
        Some(line)
    }

    /// What `person` offers `who` now and at what price; the line for the
    /// player if they cannot be served at all.
    pub fn desk(&self, who: PlayerId, person: &str) -> Result<Desk, String> {
        let book = self.quests().ok_or(Refused::NoOne.message())?;
        let np = book.person(person).ok_or(Refused::NoOne.message())?;
        let kind_id = np
            .serves
            .as_deref()
            .ok_or(format!("{} offers no services", np.name))?;
        let kind = self.rules.service(kind_id).map_err(|e| e.0)?;
        let p = self.player(who).ok_or(Refused::UnknownPlayer.message())?;
        if p.dead_since.is_some() {
            return Err(Refused::Dead.message().into());
        }
        let at = self.quest_person(person).ok_or(Refused::NoOne.message())?;
        if super::interaction_distance(p.feet, at) > TRADE_M {
            return Err(format!("You are too far from {}", np.name));
        }
        let standing = np.faction.as_deref().map(|f| self.standing_of(who, f));
        let m = (self.rules.trade_mod(standing, &p.kit.race))
            .ok_or(format!("{} will not serve you", np.name))?;
        let stone = p.kit.gravestone.as_ref();
        let mut offers = Vec::new();
        for &offer in &kind.offers {
            // The bank and training have their own windows (bank_ui.rs, service_ui.rs).
            if matches!(offer, Offer::Bank | Offer::Train) {
                continue;
            }
            let list = self
                .rules
                .offer_price(offer, p.kit.level)
                .map_err(|e| e.0)?;
            let price = if list == 0 {
                0
            } else {
                self.rules.buy_price(list, 1, m)
            };
            let purse = p.inventory.coin();
            let returned = match offer.recovery() {
                Some(how) => self.rules.coin_back(stone, how).map_err(|e| e.0)?,
                None => 0,
            };
            let not_now = match offer {
                Offer::Recall if stone.is_none() => Some("You have no gravestone".to_string()),
                Offer::Bind if person == below_market::INN && !p.kit.quests.below_market_bind() => {
                    Some("Talk to Nettle or Pip and settle a water claim first.".into())
                }
                Offer::Bind if super::interaction_distance(p.home, at) <= BOUND_HERE_M => {
                    Some("You are bound here already".to_string())
                }
                _ if price > purse.saturating_add(returned) => {
                    Some("You cannot pay for it".to_string())
                }
                _ => None,
            };
            offers.push(DeskOffer {
                offer,
                price,
                from_stone: price.saturating_sub(purse).min(returned),
                not_now,
            });
        }
        let (lessons, hall, not_yours) = match np.hall.as_deref() {
            Some(h) => self.lessons(who, h, m, standing)?,
            None => (vec![], None, None),
        };
        Ok(Desk {
            talk: book.has_talk(person),
            person: person.to_string(),
            name: np.name.clone(),
            title: np.title.clone(),
            people: np.people.clone(),
            hail: np.hail.replace("{name}", &p.name),
            kind: kind.name.clone(),
            offers,
            passages: self.passage_quotes(who, np, kind, at, m)?,
            bound_here: super::interaction_distance(p.home, at) <= BOUND_HERE_M,
            stone_coin: stone.map(|s| s.coin),
            purse: p.inventory.coin(),
            lessons,
            hall,
            not_yours,
            class: p.kit.class.clone(),
            level: p.kit.level,
            scroll_word: (self.rules.scroll_name(&p.kit.class).split_whitespace().next())
                .unwrap_or("Scroll")
                .to_string(),
        })
    }

    /// The newest outstanding lesson, quoted exactly as at the desk.
    pub fn training_lead(&self, who: PlayerId) -> Option<TrainingLead> {
        let p = self.player(who)?;
        if p.kit.untrained.is_empty() || p.dead_since.is_some() {
            return None;
        }
        let (hall, _) = self.rules.hall_of(&p.kit.class)?;
        let (_, master, feet, modifier, standing) = self.quests()?.file.people.iter()
            .filter(|n| n.serves.as_deref() == Some("trainer") && n.hall.as_deref() == Some(hall))
            .filter_map(|n| {
                let feet = self.quest_person(&n.id)?;
                let standing = n.faction.as_deref().map(|f| self.standing_of(who, f));
                let modifier = self.rules.trade_mod(standing, &p.kit.race)?;
                let distance = flat::dist(p.feet, feet).hypot(p.feet[1] - feet[1]);
                standing_allows_training(self.rules, standing)
                    .then_some((distance, &n.id, feet, modifier, standing))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let (lessons, _, _) = self.lessons(who, hall, modifier, standing).ok()?;
        let lesson = lessons.into_iter().rev().find(|l|
            l.lore != Lore::Quest && l.level <= p.kit.level && p.kit.untrained.contains(&l.ability)
        )?;
        Some(TrainingLead { master: master.clone(), feet, lesson })
    }

    /// What the master of `hall` can teach `who` at price modifier `m`.
    #[allow(clippy::type_complexity)]
    fn lessons(
        &self,
        who: PlayerId,
        hall: &str,
        m: f32,
        standing: Option<f32>,
    ) -> Result<(Vec<Lesson>, Option<String>, Option<String>), String> {
        let rules = self.rules;
        let h = rules
            .services
            .halls
            .get(hall)
            .ok_or(format!("no hall `{hall}`"))?;
        let p = self.player(who).ok_or(Refused::UnknownPlayer.message())?;
        let class = &p.kit.class;
        if !h.classes.contains(class) {
            let theirs = rules
                .hall_of(class)
                .map_or(String::new(), |(_, h)| h.name.clone());
            let line = format!(
                "The {} does not teach your class: seek the {theirs}",
                h.name
            );
            return Ok((vec![], Some(h.name.clone()), Some(line)));
        }
        let cold = !standing_allows_training(rules, standing);
        let Some(def) = rules.classes.get(class) else {
            return Ok((vec![], Some(h.name.clone()), None));
        };
        let carried: std::collections::BTreeSet<String> = (p.inventory.cells().into_iter())
            .filter_map(|(_, s)| match s.map(|s| &s.thing) {
                Some(Thing::Goods(g)) if g.kind == SCROLL_KIND => Some(g.id.clone()),
                _ => None,
            })
            .collect();
        let mut out = vec![];
        for a in rules.class_spells(&def.id) {
            let lore = if p.kit.untrained.contains(&a.id) {
                Lore::Learn
            } else if a.level <= p.kit.level {
                Lore::Known
            } else {
                Lore::Scroll
            };
            if lore != Lore::Known {
                if let Some(hint) = self.field_lesson_hint(class, &a.id) {
                    out.push(Lesson {
                        ability: a.id.clone(),
                        name: a.name.clone(),
                        level: a.level,
                        pastime: a.pastime(),
                        price: 0,
                        lore: Lore::Quest,
                        not_now: Some(hint),
                    });
                    continue;
                }
            }
            let scroll = rules.scroll(class, &a.id).map_err(|e| e.0)?;
            let lore = match lore {
                Lore::Learn | Lore::Scroll if carried.contains(&scroll.id) => Lore::InBags,
                l => l,
            };
            let price = match lore {
                Lore::Learn | Lore::Scroll => rules.buy_price(scroll.value, 1, m),
                _ => 0,
            };
            let not_now = if price == 0 {
                None
            } else if cold {
                Some("Win more standing first".to_string())
            } else if price > p.inventory.coin() {
                Some("You cannot pay for it".to_string())
            } else {
                None
            };
            out.push(Lesson {
                ability: a.id.clone(),
                name: a.name.clone(),
                level: a.level,
                pastime: a.pastime(),
                price,
                lore,
                not_now,
            });
        }
        out.sort_by_key(|l| l.level);
        Ok((out, Some(h.name.clone()), None))
    }

    fn service_refused(&mut self, who: PlayerId, why: String) {
        self.emit(Event::ServiceRefused { who, why });
    }

    pub(super) fn serve(&mut self, who: PlayerId, op: ServiceOp) {
        let desk = match self.desk(who, &op.person) {
            Ok(d) => d,
            Err(why) => return self.service_refused(who, why),
        };
        if op.offer == Offer::Train {
            return self.train(who, &desk, op.ability.as_deref().unwrap_or(""));
        }
        let Some(o) = desk.offers.iter().find(|o| o.offer == op.offer).cloned() else {
            let why = format!("{} does not offer that", desk.name);
            return self.service_refused(who, why);
        };
        if let Some(why) = o.not_now {
            return self.service_refused(who, why);
        }
        let solo = !self.in_party();
        let rules = self.rules;
        // The stone first: its coin may have to pay for its own recovery.
        if let Some(how) = op.offer.recovery() {
            self.recover_stone(who, how, 0.0);
        }
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if o.price > 0 && p.inventory.apply(rules, ItemOp::Pay(o.price)).is_err() {
            return self.service_refused(who, "You cannot pay for it".into());
        }
        let unit = p.unit;
        let mut morning = false;
        match op.offer {
            Offer::Bind => {
                let feet = p.feet;
                let home = if op.person == below_market::INN {
                    crate::townsfolk::below_market::BED
                } else {
                    self.town_landing(feet).unwrap_or(feet)
                };
                self.set_home(who, home);
            }
            Offer::Room => {
                self.fight.refill(unit);
                morning = solo;
            }
            Offer::Meal => {
                let def = rules.services.meal.status.clone();
                self.fight.give_status(unit, &def);
            }
            Offer::Recall | Offer::Bank | Offer::Train => {}
        }
        self.emit(Event::Served {
            who,
            person: op.person,
            offer: op.offer,
            paid: o.price,
            morning,
        });
    }
}

impl Host {
    fn train(&mut self, who: PlayerId, desk: &Desk, ability: &str) {
        if let Some(why) = &desk.not_yours {
            return self.service_refused(who, why.clone());
        }
        let Some(l) = desk.lessons.iter().find(|l| l.ability == ability).cloned() else {
            let why = format!("{} has nothing like that to teach you", desk.name);
            return self.service_refused(who, why);
        };
        if let Some(why) = l.not_now {
            return self.service_refused(who, why);
        }
        let rules = self.rules;
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        match l.lore {
            Lore::Learn => {}
            Lore::Quest => return self.service_refused(who, "This lesson is earned on a quest".into()),
            Lore::Known => {
                return self.service_refused(who, format!("You know {} already", l.name));
            }
            Lore::InBags => {
                let why = format!("Its scroll is in your bags: scribe it at level {}", l.level);
                return self.service_refused(who, why);
            }
            Lore::Scroll => {
                let thing = match rules.scroll(&p.kit.class, ability) {
                    Ok(g) => Thing::Goods(g),
                    Err(e) => return self.service_refused(who, e.0),
                };
                let buy = ItemOp::Buy {
                    thing,
                    count: 1,
                    price: l.price,
                };
                if let Err(r) = p.inventory.apply(rules, buy) {
                    return self.service_refused(who, r.message());
                }
                return self.emit(Event::ScrollBought {
                    who,
                    ability: ability.to_string(),
                    paid: l.price,
                });
            }
        }
        if p.inventory.apply(rules, ItemOp::Pay(l.price)).is_err() {
            return self.service_refused(who, "You cannot pay for it".into());
        }
        self.learn_ability(who, ability.to_string(), Some(l.price));
    }

    /// A preview, an abandoned job and another player's hand-in teach nothing.
    pub(super) fn complete_field_lesson(&mut self, who: PlayerId, quest: &str) {
        let Some(q) = self.quests().and_then(|b| b.quest(quest)) else { return };
        let Some(id) = &q.teaches else { return };
        let Some(p) = self.player(who) else { return };
        if q.for_calling(&p.kit.class) && p.kit.quests.done.contains(quest) {
            self.learn_ability(who, id.clone(), Some(0));
        }
    }

    /// Commit only after the desk, scroll or quest has settled its cost. A
    /// paid lesson and a free hand-in both count as learning from a teacher.
    fn learn_ability(&mut self, who: PlayerId, ability: String, tuition: Option<u64>) {
        let Some(p) = self.players.get_mut(&who) else { return };
        if !p.kit.untrained.remove(&ability) {
            return;
        }
        self.refit(who);
        self.emit(match tuition {
            Some(paid) => Event::Trained { who, ability, paid },
            None => Event::Scribed { who, ability },
        });
    }

    /// Whether `who` may scribe the scroll `g` now; the words why not.
    pub fn can_scribe(&self, who: PlayerId, g: &Goods) -> Result<(), String> {
        let p = self.player(who).ok_or(Refused::UnknownPlayer.message())?;
        let (class, a) = self.rules.scroll_ability(g).ok_or("That is no scroll")?;
        if class != p.kit.class {
            return Err(format!("Only a {class} can learn {}", a.name));
        }
        if a.level > p.kit.level {
            return Err(format!("Scribe it at level {}", a.level));
        }
        if !p.kit.untrained.contains(&a.id) {
            return Err(format!("You know {} already", a.name));
        }
        if let Some(hint) = self.field_lesson_hint(class, &a.id) {
            return Err(hint);
        }
        Ok(())
    }

    /// `who` scribes the scroll at `from` (it is used up): its ability goes
    /// on the sheet with no more coin, as if learned from the hall master.
    pub(super) fn scribe(&mut self, who: PlayerId, from: Loc) {
        let checked = (|| {
            let p = self.player(who).ok_or(Refused::UnknownPlayer.message())?;
            let g = match p.inventory.get(from).map(|s| &s.thing) {
                Some(Thing::Goods(g)) => g,
                _ => return Err("That is no scroll".to_string()),
            };
            self.can_scribe(who, g)?;
            let (_, a) = self.rules.scroll_ability(g).expect("checked");
            Ok(a.id.clone())
        })();
        let ability = match checked {
            Ok(a) => a,
            Err(why) => return self.service_refused(who, why),
        };
        let rules = self.rules;
        let p = self.players.get_mut(&who).expect("checked");
        if let Err(r) = p.inventory.apply(rules, ItemOp::Give { from, count: 1 }) {
            return self.service_refused(who, r.message());
        }
        self.learn_ability(who, ability, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use solvane_rules::death::{Gravestone, Recover};
    use solvane_rules::quests::QuestBook;
    
    
    use std::sync::{Arc, OnceLock};

    use solvane_rules::test_rules as rules;

    fn book() -> Arc<QuestBook> {
        static B: OnceLock<Arc<QuestBook>> = OnceLock::new();
        B.get_or_init(|| {
            let at =
                solvane_base::repo::data().join("world/veridia/quests.json");
            Arc::new(QuestBook::load(at, rules()).unwrap())
        })
        .clone()
    }

    fn host_at_inn() -> (Host, PlayerId) {
        let mut h = Host::new(rules(), crate::host::OpenGround, "Downs", vec![]);
        h.set_world("Veridia@Ysra");
        h.set_quests(book());
        let me = h.join("Ysra", [0.0, 0.0, 0.0], 0.0);
        h.set_quest_person("bess_marlowe", [2.0, 0.0, 0.0]);
        h.set_quest_person("brother_anselm", [-2.0, 0.0, 0.0]);
        h.grant_coin(me, 100_000);
        (h, me)
    }

    fn events(h: &mut Host) -> Vec<Event> {
        h.take_events().into_iter().map(|e| e.event).collect()
    }

    #[test]
    fn far_shore_desks_keep_quest_dialogue_and_recovery_together() {
        let (mut h, me) = host_at_inn();
        for (inn, keeper, inn_talk, keeper_talk) in [
            ("miri_wick", "sael_ink", true, true),
            ("torra_nest", "nemi_bark", false, true),
            ("varda_nine", "torren_stone", true, true),
            ("sevi_ash", "iri_coal", true, false),
        ] {
            h.set_quest_person(inn, [2., 0., 0.]);
            h.set_quest_person(keeper, [-2., 0., 0.]);
            let desk = h.desk(me, inn).unwrap();
            assert_eq!(desk.talk, inn_talk, "{inn}");
            assert!(desk.offers.iter().any(|o| o.offer == Offer::Bind && o.price == 0));
            let grave = h.desk(me, keeper).unwrap();
            assert_eq!(grave.talk, keeper_talk, "{keeper}");
            assert!(grave.offers.iter().any(|o| o.offer == Offer::Recall));
        }
    }

    #[test]
    fn below_market_services_use_the_buried_floor_and_the_customers_own_claim() {
        use below_market::{CARTOGRAPHER, ENGINEER, GROWERS, INN, WORKS};
        use crate::townsfolk::below_market::{BED, POSTS};
        let (mut h, me) = host_at_inn();
        let data = solvane_base::repo::data().join("dungeons");
        let w = solvane_areas::dungeon::Warren::load(&data, "underways").unwrap();
        h.install_below_market(&w).unwrap();
        for (person, [x, y, z], _) in POSTS {
            let at = h.quest_person(person).unwrap();
            assert!((at[1] - y).abs() < 0.05, "{person}");
            assert!(w.open([x, y + 1.6, z]) > 0.45);
        }
        let [x, y, z] = BED;
        let floor = w.dry_floor_below([x, y + 1., z], 2.).unwrap();
        assert!((0.0..0.1).contains(&(y - floor)));
        let surface = [x, 7., z];
        h.set_home(me, surface);
        h.put_player(me, BED, 0.);
        let bind = ServiceOp { person: INN.into(), offer: Offer::Bind, ability: None };
        let desk = h.desk(me, INN).unwrap();
        assert!(!desk.bound_here && desk.talk);
        assert!(desk.offers.iter().any(|o| o.offer == Offer::Meal && o.not_now.is_none()));
        h.apply_intent(me, Intent::Service(bind.clone()));
        assert_eq!(h.player(me).unwrap().home, surface);
        for (claim, friend) in [(GROWERS, CARTOGRAPHER), (WORKS, ENGINEER)] {
            h.set_home(me, surface);
            h.put_player(me, BED, 0.);
            h.player_mut_for_test(me).kit.quests.done.insert(claim.into());
            h.apply_intent(me, Intent::Service(bind.clone()));
            assert_eq!(h.player(me).unwrap().home, BED);
            assert!(h.desk(me, INN).unwrap().bound_here);
            for vendor in [CARTOGRAPHER, ENGINEER] {
                h.put_player(me, h.quest_person(vendor).unwrap(), 0.);
                assert!(!h.stall(vendor).unwrap().wares.is_empty());
                let quote = h.counter(me, vendor).unwrap().m;
                h.player_mut_for_test(me).kit.quests.done.remove(claim);
                let regular = h.counter(me, vendor).unwrap().m;
                assert_eq!(quote < regular, vendor == friend);
                h.player_mut_for_test(me).kit.quests.done.insert(claim.into());
            }
            h.player_mut_for_test(me).kit.quests.done.remove(claim);
        }
    }

    #[test]
    fn an_innkeeper_binds_rents_a_room_and_feeds() {
        let (mut h, me) = host_at_inn();
        h.player_mut_for_test(me).home = [500.0, 0.0, 500.0];
        let desk = h.desk(me, "bess_marlowe").unwrap();
        let offers: Vec<Offer> = desk.offers.iter().map(|o| o.offer).collect();
        assert_eq!(offers, vec![Offer::Bind, Offer::Room, Offer::Meal]);
        assert!(!desk.bound_here);
        let room = desk.offers[1].price;
        assert!(room > 0 && desk.offers[0].price == 0);

        h.apply_intent(
            me,
            Intent::Service(ServiceOp {
                person: "bess_marlowe".into(),
                offer: Offer::Bind,
                ability: None,
            }),
        );
        assert_eq!(h.player(me).unwrap().home, [0.0, 0.0, 0.0]);
        assert!(h.desk(me, "bess_marlowe").unwrap().bound_here);

        // A room with a gravestone waiting: the stone comes home with its coin.
        h.player_mut_for_test(me).kit.gravestone = Some(Gravestone {
            world: h.world_name().to_string(),
            feet: [900.0, 0.0, 0.0],
            coin: 250,
        });
        let before = h.player(me).unwrap().inventory.coin();
        h.apply_intent(
            me,
            Intent::Service(ServiceOp {
                person: "bess_marlowe".into(),
                offer: Offer::Room,
                ability: None,
            }),
        );
        let p = h.player(me).unwrap();
        assert!(p.kit.gravestone.is_none());
        assert_eq!(p.inventory.coin(), before - room + 250);
        let ev = events(&mut h);
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Served {
                offer: Offer::Room,
                morning: true,
                ..
            }
        )));
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Recovered {
                how: Recover::InnRest,
                ..
            }
        )));

        h.apply_intent(
            me,
            Intent::Service(ServiceOp {
                person: "bess_marlowe".into(),
                offer: Offer::Meal,
                ability: None,
            }),
        );
        let unit = h.player(me).unwrap().unit;
        assert!(
            h.fight().has_tag(unit, "well_fed"),
            "the meal leaves them Well-Fed"
        );
    }

    #[test]
    fn a_grave_keeper_recalls_only_a_stone_and_far_people_serve_nobody() {
        let (mut h, me) = host_at_inn();
        let recall = ServiceOp {
            person: "brother_anselm".into(),
            offer: Offer::Recall,
            ability: None,
        };
        h.apply_intent(me, Intent::Service(recall.clone()));
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::ServiceRefused { .. })));
        h.player_mut_for_test(me).kit.gravestone = Some(Gravestone {
            world: h.world_name().to_string(),
            feet: [900.0, 0.0, 0.0],
            coin: 0,
        });
        h.apply_intent(me, Intent::Service(recall));
        assert!(h.player(me).unwrap().kit.gravestone.is_none());
        // An innkeeper is no grave-keeper, and a person far off serves nobody.
        assert!(h
            .desk(me, "brother_anselm")
            .unwrap()
            .offers
            .iter()
            .all(|o| o.offer == Offer::Recall));
        h.set_quest_person("bess_marlowe", [50.0, 0.0, 0.0]);
        assert!(h.desk(me, "bess_marlowe").is_err());
    }

    #[test]
    fn an_empty_purse_pays_a_recovery_out_of_the_stone() {
        for (person, offer) in [
            ("brother_anselm", Offer::Recall),
            ("bess_marlowe", Offer::Room),
        ] {
            let (mut h, me) = host_at_inn();
            let ask = Intent::Service(ServiceOp { person: person.into(), offer, ability: None });
            let quote = |h: &Host| {
                let desk = h.desk(me, person).unwrap();
                desk.offers.into_iter().find(|o| o.offer == offer).unwrap()
            };
            let fall = |h: &mut Host, purse: u64, coin: u64| {
                let p = h.player_mut_for_test(me);
                let had = p.inventory.coin();
                p.inventory.apply(rules(), ItemOp::Pay(had)).unwrap();
                p.inventory.apply(rules(), ItemOp::Coin(purse)).unwrap();
                p.kit.gravestone = Some(Gravestone {
                    world: "Veridia@Ysra".into(),
                    feet: [900.0, 0.0, 0.0],
                    coin,
                });
                h.take_events();
            };
            let price = quote(&h).price;
            assert!(price > 1);

            // One copper short, purse and stone together: nothing moves.
            fall(&mut h, 1, price - 2);
            assert!(quote(&h).not_now.is_some());
            h.apply_intent(me, ask.clone());
            let p = h.player(me).unwrap();
            assert_eq!(p.inventory.coin(), 1);
            assert_eq!(p.kit.gravestone.as_ref().unwrap().coin, price - 2);

            // All the coin lies in the stone: it pays, and the rest comes back.
            fall(&mut h, 0, price + 70);
            let o = quote(&h);
            assert_eq!((o.from_stone, o.not_now), (price, None));
            h.apply_intent(me, ask.clone());
            let p = h.player(me).unwrap();
            assert!(p.kit.gravestone.is_none());
            assert_eq!(p.inventory.coin(), 70);
            assert!(events(&mut h).iter().any(
                |e| matches!(e, Event::Served { paid, .. } if *paid == price)
            ));

            // The purse goes first; a full one leaves the stone's coin alone.
            fall(&mut h, 1, price);
            assert_eq!(quote(&h).from_stone, price - 1);
            fall(&mut h, price, 5);
            assert_eq!(quote(&h).from_stone, 0);
        }
    }

    #[test]
    fn training_lead_uses_the_placed_master_and_the_real_desk_quote() {
        use crate::host::{Kit, XpFrom};
        let (mut h, _) = host_at_inn();
        let me = h.join_as("Brann", Kit::new("paladin", "human", 10), [0.; 3], 0.).unwrap();
        let master = "sergeant_hale_brack";
        h.set_quest_person(master, [0., 4., 0.]);
        h.set_quest_person("magister_ilsa_crane", [0.; 3]);
        assert!(h.training_lead(me).is_none());
        let need = rules().xp_to_next(10) + rules().xp_to_next(11);
        h.grant_xp(me, need, XpFrom::Quest { id: "test".into() });
        let lead = h.training_lead(me).unwrap();
        assert_eq!(lead.master, master);
        assert_eq!(lead.feet[1], 4.);
        assert!(h.desk(me, master).is_err());
        assert!(lead.lesson.not_now.is_some());
        h.set_quest_person(master, [0.; 3]);
        h.grant_coin(me, 10_000_000);
        let lesson = h.training_lead(me).unwrap().lesson;
        assert!(lesson.price > 0 && lesson.not_now.is_none());
        assert!(h.desk(me, master).unwrap().lessons.contains(&lesson));
        h.apply_intent(me, Intent::Service(ServiceOp {
            person: master.into(), offer: Offer::Train, ability: Some(lesson.ability.clone()),
        }));
        assert!(h.training_lead(me).is_none_or(|next| next.lesson.ability != lesson.ability));
    }

    #[test]
    fn the_augment_book_waits_for_the_necromancer_to_buy_bone_spike() {
        use crate::host::{Kit, XpFrom};
        let (mut h, _) = host_at_inn();
        let me = h.join_as("Vey", Kit::new("necromancer", "human", 1), [0.; 3], 0.).unwrap();
        h.set_quest_person("sen_soot", [1., 0., 0.]);
        h.grant_coin(me, 10_000);
        h.grant_xp(me, rules().xp_to_next(1), XpFrom::Quest { id: "test".into() });
        let book = |h: &Host| {
            let p = h.player(me).unwrap();
            crate::augment_ui::abilities(rules(), &p.kit.class, h.fight().unit(p.unit).sheet())
        };
        let before = book(&h);
        assert!(h.player(me).unwrap().kit.untrained.contains("bone_spike"));
        assert!(before.iter().any(|a| a.id == "vampiric_lifetap"));
        assert!(!before.iter().any(|a| a.id == "bone_spike"));
        h.apply_intent(me, Intent::Service(ServiceOp {
            person: "sen_soot".into(), offer: Offer::Train, ability: Some("bone_spike".into()),
        }));
        let after = book(&h);
        assert_eq!(after.iter().filter(|a| a.id == "bone_spike").count(), 1);
        assert_eq!(after.len(), before.len() + 1);
    }

    #[test]
    fn a_hall_master_teaches_what_the_level_brought_for_coin() {
        use crate::host::{Kit, XpFrom};
        let (mut h, _) = host_at_inn();
        let me = h
            .join_as(
                "Brann",
                Kit::new("paladin", "human", 10),
                [0.0, 0.0, 0.0],
                0.0,
            )
            .unwrap();
        h.grant_coin(me, 10_000_000);
        h.set_quest_person("sergeant_hale_brack", [1.0, 0.0, 1.0]);
        h.set_quest_person("magister_ilsa_crane", [-1.0, 0.0, 1.0]);
        let need = rules().xp_to_next(10) + rules().xp_to_next(11);
        h.grant_xp(me, need, XpFrom::Quest { id: "test".into() });
        let unit = h.player(me).unwrap().unit;
        let desk = h.desk(me, "sergeant_hale_brack").unwrap();
        assert!(!desk.lessons.is_empty() && desk.not_yours.is_none());
        // Every ability and utility of the class is listed, the learned and far-off too.
        let all = rules().class_spells("paladin").count();
        assert_eq!(desk.lessons.len(), all);
        assert!(desk.lessons.iter().any(|l| l.lore == Lore::Known));
        assert!(desk.lessons.iter().any(|l| l.lore == Lore::Scroll));
        let l = (desk.lessons.iter())
            .find(|l| l.lore == Lore::Learn)
            .cloned()
            .unwrap();
        assert!(l.price > 0 && l.not_now.is_none());
        let has = |h: &Host| {
            h.fight()
                .unit(unit)
                .sheet()
                .abilities
                .iter()
                .any(|a| a.id == l.ability)
        };
        assert!(!has(&h), "not on the sheet before it is learned");
        let train = |a: &str| {
            Intent::Service(ServiceOp {
                person: "sergeant_hale_brack".into(),
                offer: Offer::Train,
                ability: Some(a.into()),
            })
        };
        h.apply_intent(me, train(&l.ability));
        assert!(has(&h), "learned");
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::Trained { .. })));
        // Learned once; and the arcane hall teaches no paladin.
        h.apply_intent(me, train(&l.ability));
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::ServiceRefused { .. })));
        assert!(h
            .desk(me, "magister_ilsa_crane")
            .unwrap()
            .not_yours
            .is_some());
    }

    #[test]
    fn every_starter_can_train_and_trade_locally_with_each_allowed_patron() {
        let r = rules();
        let book = book();
        let data = solvane_base::repo::data();
        let starts = solvane_areas::destinations::Starts::load(&data, "veridia").unwrap();
        for starts in [starts.clone().regional(), starts] {
            for race in r.races.keys() {
                let town = starts.of(race).unwrap().place.as_deref().unwrap();
                for class in r.classes_of(race).unwrap() {
                    let (hall, _) = r.hall_of(class).unwrap();
                    for deity in r.deities_of(race, class).unwrap() {
                        let standing = |f: &str| {
                            r.starting_standing(race, class, deity.as_deref(), f).unwrap()
                        };
                        assert!(
                            book.people_of(town).any(|p| p.trade.is_some()
                                && r.trade_mod(p.faction.as_deref().map(standing), race).is_some()),
                            "{town} lacks a buyer for {race} {class} {deity:?}"
                        );
                        let available = book.people_of(town).any(|p| {
                            if p.hall.as_deref() != Some(hall) {
                                return false;
                            }
                            let score = p.faction.as_deref().map(standing);
                            r.trade_mod(score, race).is_some() && standing_allows_training(r, score)
                        });
                        assert!(
                            available,
                            "{town} lacks a willing {hall} master for {race} {class} {deity:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_new_wizard_can_learn_ember_dart_from_the_first_hunt() {
        first_lesson("human", "wizard", "magister_ilsa_crane", "ember_dart");
    }

    #[test]
    fn a_sylvan_enchanter_can_learn_psychic_lash_in_oakhaven() {
        first_lesson("sylvan", "enchanter", "magister_eira_lark", "psychic_lash");
    }

    fn first_lesson(race: &str, class: &str, master: &str, ability: &str) {
        use crate::host::{Kit, XpFrom};
        let (mut h, _) = host_at_inn();
        let me = h
            .join_as("Pupil", Kit::new(class, race, 1), [0.; 3], 0.)
            .unwrap();
        h.grant_xp(
            me,
            rules().xp_to_next(1),
            XpFrom::Quest { id: "test".into() },
        );
        h.grant_coin(me, 33);
        h.set_quest_person(master, [1., 0., 1.]);
        let lesson = |h: &Host| {
            h.desk(me, master)
                .unwrap()
                .lessons
                .into_iter()
                .find(|l| l.ability == ability)
                .unwrap()
        };
        let offer = lesson(&h);
        assert!(offer.lore == Lore::Learn && offer.not_now.is_none());
        assert_eq!(offer.price, 11);
        h.apply_intent(
            me,
            Intent::Service(ServiceOp {
                person: master.into(),
                offer: Offer::Train,
                ability: Some(offer.ability),
            }),
        );
        assert!(lesson(&h).lore == Lore::Known);
        assert_eq!(h.inventory(me).unwrap().coin(), 22);
    }

    #[test]
    fn a_scroll_bought_ahead_is_scribed_at_its_level() {
        use crate::host::{Kit, XpFrom};
        let (mut h, _) = host_at_inn();
        let me = h
            .join_as("Ysolde", Kit::new("wizard", "human", 1), [0.0, 0.0, 0.0], 0.0)
            .unwrap();
        h.grant_coin(me, 10_000_000);
        h.set_quest_person("magister_ilsa_crane", [1.0, 0.0, 1.0]);
        let desk = h.desk(me, "magister_ilsa_crane").unwrap();
        // The nearest ability not reached yet.
        let far = (desk.lessons.iter())
            .find(|l| l.lore == Lore::Scroll && l.level > 1)
            .cloned()
            .unwrap();
        let purse = h.inventory(me).unwrap().coin();
        h.apply_intent(
            me,
            Intent::Service(ServiceOp {
                person: "magister_ilsa_crane".into(),
                offer: Offer::Train,
                ability: Some(far.ability.clone()),
            }),
        );
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::ScrollBought { .. })));
        assert_eq!(h.inventory(me).unwrap().coin(), purse - far.price);
        let scroll_at = |h: &Host| {
            h.inventory(me).unwrap().cells().into_iter().find_map(|(loc, s)| {
                matches!(s.map(|s| &s.thing), Some(Thing::Goods(g)) if g.kind == SCROLL_KIND)
                    .then_some(loc)
            })
        };
        let at = scroll_at(&h).expect("the scroll is in the bags");
        let lore = |h: &Host| {
            (h.desk(me, "magister_ilsa_crane").unwrap().lessons.into_iter())
                .find(|l| l.ability == far.ability)
                .unwrap()
                .lore
        };
        assert_eq!(lore(&h), Lore::InBags, "not sold twice");
        // Too early to scribe: it stays in the bags.
        h.apply_intent(me, Intent::Scribe { from: at });
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::ServiceRefused { .. })));
        assert!(scroll_at(&h).is_some());
        // At its level it is scribed, used up, and on the sheet.
        let need: f32 = (1..far.level).map(|l| rules().xp_to_next(l)).sum();
        h.grant_xp(me, need, XpFrom::Quest { id: "test".into() });
        let at = scroll_at(&h).unwrap();
        h.apply_intent(me, Intent::Scribe { from: at });
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::Scribed { .. })));
        assert!(scroll_at(&h).is_none(), "scribing uses it up");
        assert_eq!(lore(&h), Lore::Known);
        let unit = h.player(me).unwrap().unit;
        assert!((h.fight().unit(unit).sheet().abilities.iter()).any(|a| a.id == far.ability));
    }

    fn station(kind: &str) -> solvane_rules::quests::QuestFile {
        serde_json::from_value(serde_json::json!({
            "lines":{"too_low":"","not_yet":"","on_it":"","unknown":""},
            "people":[{"id":"keeper","name":"Ell","people":"human","body":"f",
                "town":"port","post":"station:home","hail":"Where to?","serves":kind,
                "passages":{"yaw_deg":90,"fares":[{"to":"far","copper":12}]}}],
            "quests":[]
        }))
        .unwrap()
    }

    fn destination() -> super::super::TravelNode {
        super::super::TravelNode {
            id: "far".into(),
            name: "Far Shore".into(),
            network: solvane_rules::data::TravelNetwork::WaySpires,
            at: [900., 0.],
            door: [900., 0., 4.],
            door_yaw: 180.,
            broken: false,
        }
    }

    fn route(end: super::super::TravelNode) -> Vec<super::super::TravelNode> {
        let home = super::super::TravelNode {
            id: "home".into(),
            name: "Near Shore".into(),
            at: [-8., -6.],
            door: [-8., 0., 34.],
            network: end.network,
            ..destination()
        };
        vec![home, end]
    }

    fn at_gate(kind: &str) -> (Host, PlayerId) {
        let mut h = Host::new(rules(), crate::host::OpenGround, "Port", vec![]);
        h.set_quests(Arc::new(QuestBook::new(station(kind), rules()).unwrap()));
        h.set_quest_person("keeper", [1., 0., 0.]);
        let me = h.join("Traveler", [0.; 3], 0.);
        (h, me)
    }

    fn request(to: &str, price: u64) -> Intent {
        Intent::OpenPassage {
            person: "keeper".into(),
            to: to.into(),
            price,
        }
    }

    #[test]
    fn one_fare_buys_one_public_opening_and_replicates() {
        use crate::host::{DoorLook, OpenGround, Publisher};
        for (kind, look) in [
            ("way_keeper", DoorLook::Ley),
            ("circle_keeper", DoorLook::Grove),
        ] {
            let (mut h, me) = at_gate(kind);
            let mut end = destination();
            if look == DoorLook::Grove {
                end.network = solvane_rules::data::TravelNetwork::StarCircles;
            }
            h.set_travel_nodes(route(end.clone())).unwrap();
            h.validate_passages().unwrap();
            h.grant_coin(me, 1000);
            let before = h.player(me).unwrap().inventory.coin();
            let pass = h.desk(me, "keeper").unwrap().passages.remove(0);
            assert!(pass.not_now.is_none() && pass.price > 0);
            assert!(h.check_portal(me, end.network, "far").is_err());
            let mut publisher = Publisher::new();
            let snap = publisher.snapshot(&h, 0.);
            let mut mirror =
                Host::from_snapshot(rules(), OpenGround, "Port", vec![], None, &snap, me).unwrap();
            h.take_events();
            let buy = request("far", pass.price);
            h.apply_intent(me, buy.clone());
            h.apply_intent(me, buy);
            assert_eq!(h.doorways().len(), 1);
            let door = h.doorways()[0].clone();
            assert_eq!(door.look, look);
            assert_eq!(door.far.at, end.door);
            assert_eq!(door.until, Some(h.time_s() + pass.open_s));
            assert_eq!(door.near.at[0], 1. + crate::host::DOOR_AHEAD_M);
            assert!(h.player(me).unwrap().kit.attuned.is_empty());
            assert_eq!(h.player(me).unwrap().inventory.coin(), before - pass.price);
            let updates = h.take_events();
            assert_eq!(
                updates
                    .iter()
                    .filter(|e| matches!(e.event, Event::DoorOpened(_)))
                    .count(),
                1
            );
            let tick = publisher.tick(&h, &updates, 0.);
            mirror.apply_tick(&tick, me).unwrap();
            assert_eq!(mirror.doorways(), h.doorways());
            assert_eq!(
                mirror.player(me).unwrap().inventory.coin(),
                before - pass.price
            );
            let snap = publisher.snapshot(&h, 0.);
            let late =
                Host::from_snapshot(rules(), OpenGround, "Port", vec![], None, &snap, me).unwrap();
            assert_eq!(late.doorways(), h.doorways());
            h.portal_tick(door.until.unwrap());
            assert!(h.doorways().is_empty());
            assert!(h.desk(me, "keeper").unwrap().passages[0].not_now.is_none());
        }
    }

    #[test]
    #[ignore = "slow: builds the continent and towns to inspect passage posts"]
    fn public_passages_clear_the_real_stations() {
        let data = solvane_base::repo::data();
        let area = crate::land::game_area().unwrap();
        let land = Arc::new(crate::land::game_continent(&data, area.clone(), 8.).unwrap());
        let towns = Arc::new(crate::towns::MapTowns::new(land.clone()));
        let looks = crate::portals::PortalLooks::load(&data.join("looks/portals.json")).unwrap();
        let nodes = crate::portals::travel_nodes(&land.map, rules(), &looks, |x, z| land.height(x, z));
        let spec = crate::townsfolk::FolkSpec::load(solvane_base::repo::game()).unwrap();
        let book = book();
        let mut routes = 0;
        for keeper in &book.file.people {
            let Some(list) = &keeper.passages else { continue };
            let plan = towns.plan_of(&keeper.town).unwrap();
            let posts = crate::townsfolk::town_posts(&plan.plan, &book, &keeper.town, &land.map).unwrap();
            let (_, post) = posts.iter().find(|(p, _)| p.id == keeper.id).unwrap();
            let home = nodes.iter().find(|n| Some(n.id.as_str()) == keeper.station()).unwrap();
            let [x, z, _] = post.spot;
            let (x, z) = (x as f32, z as f32);
            let [dx, dz] = flat::toward(list.yaw_deg);
            let (u, v) = (x + dx * 1.4, z + dz * 1.4);
            if let Some(watch) = spec.watch.get(&keeper.town) {
                let taken: Vec<_> = posts.iter().map(|(_, p)| [p.spot[0], p.spot[1]]).collect();
                let (guards, _, _) = crate::townsfolk::watch_places(
                    &plan.plan, &keeper.town, watch, &taken,
                ).unwrap();
                let ai = &rules().ai;
                let rank = rules().creature(&watch.creature).unwrap().rank;
                let reach = ai.aggro.radius[&rank] * ai.aggro.max_mult
                    * ai.camp_life.aggro_mult[&solvane_rules::world_rules::LifeAct::Watch];
                // Include the arrival sill, walk to the keeper and departure
                // apron. Even an enemy of the local watch can go home.
                for ([gx, gz], _) in guards {
                    for j in 0..=48 {
                        let t = j as f32 / 48.;
                        let px = home.door[0] + (x - home.door[0]) * t;
                        let pz = home.door[2] + (z - home.door[2]) * t;
                        let gap = (gx as f32 - px).hypot(gz as f32 - pz);
                        assert!(gap > reach + crate::host::DOOR_AHEAD_M, "{}: guard {gap} m away", keeper.id);
                    }
                }
            }
            for fare in &list.fares {
                let space = crate::space::LandSpace {
                    area: area.clone(), continent: Some(land.clone()),
                }.with_towns(towns.clone());
                let mut h = Host::new(rules(), space, "Port", vec![])
                    .with_world_map(Arc::new(land.map.clone()));
                h.set_travel_nodes(nodes.clone()).unwrap();
                h.set_quests(book.clone());
                h.validate_passages().unwrap();
                h.set_quest_person(&keeper.id, [x, land.height(x, z), z]);
                let me = h.join_as("Brin", super::super::Kit::new("warrior", "goblin", 1),
                    [u, land.height(u, v), v], list.yaw_deg).unwrap();
                if let Some(watch) = spec.watch.get(&keeper.town) {
                    let faction = rules().creature(&watch.creature).unwrap().faction.clone().unwrap();
                    h.change_standing(me, &[(faction.clone(), -100_000.)]);
                    assert_eq!(
                        rules().tier_of(h.standing_of(me, &faction)).guards,
                        solvane_rules::society::Guards::Attack,
                    );
                }
                if fare.sponsored {
                    let purse = h.player(me).unwrap().inventory.coin();
                    if purse > 0 {
                        h.player_mut_for_test(me).inventory.apply(rules(), ItemOp::Pay(purse)).unwrap();
                    }
                } else {
                    h.grant_coin(me, 10);
                }
                let desk = h.desk(me, &keeper.id).unwrap_or_else(|e| panic!("{} at {x},{z}: {e}", keeper.id));
                let pass = desk.passages.iter().find(|p| p.to == fare.to).unwrap();
                assert_eq!(pass.price == 0, fare.sponsored);
                assert_eq!(pass.not_now, None, "{}", keeper.id);
                let before = h.player(me).unwrap().inventory.coin();
                h.apply_intent(me, Intent::OpenPassage {
                    person: keeper.id.clone(), to: fare.to.clone(), price: pass.price,
                });
                assert_eq!(h.player(me).unwrap().inventory.coin(), before - pass.price);
                let door = h.doorways().iter().find(|d| d.to.as_ref() == Some(&fare.to)).unwrap();
                println!("{} {:?} to {:?}", keeper.id, door.near.at, door.far.at);
                routes += 1;
            }
        }
        assert!(routes >= 4);
    }

    #[test]
    fn inhabited_islands_need_a_public_round_trip() {
        let data = solvane_base::repo::data();
        let map = Arc::new(solvane_areas::world::WorldMap::load(&data, "veridia").unwrap());
        let looks = crate::portals::PortalLooks::load(&data.join("looks/portals.json")).unwrap();
        let nodes = crate::portals::travel_nodes(&map, rules(), &looks, |_, _| 0.);
        for broken in ["", "solkara_way_spire", "cinderwick_way_spire", "valenport_way_spire"] {
            let mut h = Host::new(rules(), crate::host::OpenGround, "Port", vec![])
                .with_world_map(map.clone());
            let mut route = nodes.clone();
            for node in &mut route {
                node.broken |= node.id == broken;
            }
            h.set_travel_nodes(route).unwrap();
            h.set_quests(book());
            let result = h.validate_passages();
            assert_eq!(result.is_ok(), broken.is_empty(), "{broken} {result:?}");
        }
    }

    #[test]
    fn a_bad_passage_never_takes_money_or_opens_a_door() {
        let (mut h, me) = at_gate("way_keeper");
        let mut end = destination();
        assert!(h.validate_passages().is_err());
        assert!(h.set_travel_nodes(vec![end.clone(), end.clone()]).is_err());
        end.network = solvane_rules::data::TravelNetwork::StarCircles;
        h.set_travel_nodes(vec![end]).unwrap();
        assert!(h.validate_passages().is_err());
        h.apply_intent(me, request("far", 12));
        h.set_travel_nodes(route(destination())).unwrap();
        let purse = h.player(me).unwrap().inventory.coin();
        if purse > 0 {
            h.player_mut_for_test(me)
                .inventory
                .apply(rules(), ItemOp::Pay(purse))
                .unwrap();
        }
        let fare = h.desk(me, "keeper").unwrap().passages[0].price;
        h.apply_intent(me, request("far", fare));
        assert!(h.doorways().is_empty());
        h.grant_coin(me, 1000);
        let before = h.player(me).unwrap().inventory.coin();
        for (to, price) in [
            ("gate:far", fare),
            ("elsewhere", fare),
            ("far", 0),
            ("far", fare + 1),
        ] {
            h.apply_intent(me, request(to, price));
        }
        for at in [[25., 0., 0.], [1., 4., 0.]] {
            h.set_quest_person("keeper", at);
            h.apply_intent(me, request("far", fare));
        }
        h.set_quest_person("keeper", [1., 0., 0.]);
        h.player_mut_for_test(me).dead_since = Some(0.);
        h.apply_intent(me, request("far", fare));
        h.player_mut_for_test(me).dead_since = None;
        for node in [
            crate::host::TravelNode {
                broken: true,
                ..destination()
            },
            crate::host::TravelNode {
                at: [30., 0.],
                ..destination()
            },
        ] {
            h.set_travel_nodes(route(node)).unwrap();
            h.apply_intent(me, request("far", fare));
        }
        assert!(h.doorways().is_empty());
        assert_eq!(h.player(me).unwrap().inventory.coin(), before);
    }

    #[test]
    fn a_keeper_cannot_sell_an_opening_through_a_wall_or_over_a_drop() {
        struct Apron {
            wall: bool,
            height: f32,
        }
        impl solvane_rules::fight::Space for Apron {
            fn distance(&self, a: [f32; 3], b: [f32; 3]) -> f32 {
                super::flat::dist(a, b)
            }
            fn ground_y(&self, p: [f32; 3]) -> f32 {
                if p[0] > 2. {
                    self.height
                } else {
                    0.
                }
            }
            fn sees(&self, _: [f32; 3], b: [f32; 3]) -> bool {
                !self.wall || b[0] < 2.
            }
        }
        for (wall, height) in [(true, 0.), (false, -4.), (false, 0.1)] {
            let mut h = Host::new(rules(), Apron { wall, height }, "Port", vec![]);
            h.set_quests(Arc::new(
                QuestBook::new(station("way_keeper"), rules()).unwrap(),
            ));
            h.set_quest_person("keeper", [1., 0., 0.]);
            h.set_travel_nodes(route(destination())).unwrap();
            let me = h.join("Traveler", [0.; 3], 0.);
            h.grant_coin(me, 1000);
            let before = h.player(me).unwrap().inventory.coin();
            let fare = h
                .desk(me, "keeper")
                .map(|d| d.passages[0].price)
                .unwrap_or(12);
            h.apply_intent(me, request("far", fare));
            if wall || height < 0. {
                assert!(h.desk(me, "keeper").is_err());
                assert!(h.doorways().is_empty());
                assert_eq!(h.player(me).unwrap().inventory.coin(), before);
            } else {
                assert_eq!(h.doorways()[0].near.at[1], height);
            }
        }
    }

    #[test]
    fn public_keepers_need_a_neutral_post_at_a_working_home_node() {
        for post in ["market", "station:", "station:gate:port", "station:far"] {
            let mut file = station("way_keeper");
            file.people[0].post = post.into();
            assert!(QuestBook::new(file, rules()).is_err());
        }
        let mut file = station("way_keeper");
        file.people[0].faction = Some(rules().factions.factions[0].id.clone());
        assert!(QuestBook::new(file, rules()).is_err());
        let (mut h, me) = at_gate("way_keeper");
        h.grant_coin(me, 1000);
        let mut broken = route(destination());
        broken[0].broken = true;
        for nodes in [vec![destination()], broken] {
            h.set_travel_nodes(nodes).unwrap();
            assert!(h.validate_passages().is_err());
            assert!(h.desk(me, "keeper").is_err());
            h.apply_intent(me, request("far", 12));
            assert!(h.doorways().is_empty());
        }
        for src in [
            include_str!("host_portal.rs"),
            include_str!("townsfolk.rs"),
            include_str!("world_map.rs"),
        ] {
            assert!(!src.contains("strip_prefix(\"station:"));
        }
    }

    #[test]
    fn keepers_are_explicit_and_only_the_host_can_issue_passages() {
        for kind in ["way_keeper", "circle_keeper"] {
            let mut file = station(kind);
            let list = file.people[0].passages.as_mut().unwrap();
            list.fares.push(list.fares[0].clone());
            assert!(QuestBook::new(file, rules()).is_err());
            let mut file = station(kind);
            file.people[0].passages.as_mut().unwrap().fares[0].copper = 0;
            assert!(QuestBook::new(file, rules()).is_err());
        }
        assert!(QuestBook::new(station("innkeeper"), rules()).is_err());
        for other in [
            include_str!("host.rs"),
            include_str!("host_net.rs"),
            include_str!("host_abilities.rs"),
            include_str!("service_ui.rs"),
            concat!(include_str!("main.rs"), include_str!("play_loop.rs")),
        ] {
            assert!(
                !other.contains(".portals.live")
                    && !other.contains(".register_door(")
                    && !other.contains(".open_timed(")
            );
        }
    }
}
