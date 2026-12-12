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
use solvane_rules::death::Recover;
use solvane_rules::inventory::ItemOp;
use solvane_rules::services::Offer;

/// What a player asks of a service person (a quests.json person id).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ServiceOp {
    pub person: String,
    pub offer: Offer,
}

/// One offer as the player sees it now.
#[derive(Clone, Debug, PartialEq)]
pub struct DeskOffer {
    pub offer: Offer,
    /// Copper, after the person's faction moved it.
    pub price: u64,
    /// Why it cannot be had now, if it cannot.
    pub not_now: Option<String>,
}

/// A service person as a player meets them now.
#[derive(Clone, Debug, PartialEq)]
pub struct Desk {
    pub person: String,
    pub name: String,
    pub title: String,
    /// The people they are of (their portrait if they have none of their own).
    pub people: String,
    pub hail: String,
    /// The kind's name ("Innkeeper").
    pub kind: String,
    pub offers: Vec<DeskOffer>,
    /// The player's bind point is by this person.
    pub bound_here: bool,
    /// The coin waiting in the player's gravestone, if they have one.
    pub stone_coin: Option<u64>,
    pub purse: u64,
}

/// A bind point this close to a person counts as theirs (m).
const BOUND_HERE_M: f32 = 12.0;

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

impl Host {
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
        if flat(p.feet, at) > TRADE_M {
            return Err(format!("You are too far from {}", np.name));
        }
        let standing = np.faction.as_deref().map(|f| self.standing_of(who, f));
        let m = (self.rules.trade_mod(standing, &p.kit.race))
            .ok_or(format!("{} will not serve you", np.name))?;
        let stone = p.kit.gravestone.as_ref();
        let mut offers = Vec::new();
        for &offer in &kind.offers {
            // The bank and training have their own windows (not yet built).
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
            let not_now = match offer {
                Offer::Recall if stone.is_none() => Some("You have no gravestone".to_string()),
                Offer::Bind if flat(p.home, p.feet) <= BOUND_HERE_M => {
                    Some("You are bound here already".to_string())
                }
                _ if price > p.inventory.coin() => Some("You cannot pay for it".to_string()),
                _ => None,
            };
            offers.push(DeskOffer {
                offer,
                price,
                not_now,
            });
        }
        Ok(Desk {
            person: person.to_string(),
            name: np.name.clone(),
            title: np.title.clone(),
            people: np.people.clone(),
            hail: np.hail.replace("{name}", &p.name),
            kind: kind.name.clone(),
            offers,
            bound_here: flat(p.home, at) <= BOUND_HERE_M,
            stone_coin: stone.map(|s| s.coin),
            purse: p.inventory.coin(),
        })
    }

    fn service_refused(&mut self, who: PlayerId, why: String) {
        self.emit(Event::ServiceRefused { who, why });
    }

    pub(super) fn serve(&mut self, who: PlayerId, op: ServiceOp) {
        let desk = match self.desk(who, &op.person) {
            Ok(d) => d,
            Err(why) => return self.service_refused(who, why),
        };
        let Some(o) = desk.offers.iter().find(|o| o.offer == op.offer).cloned() else {
            let why = format!("{} does not offer that", desk.name);
            return self.service_refused(who, why);
        };
        if let Some(why) = o.not_now {
            return self.service_refused(who, why);
        }
        let solo = self.players.len() == 1;
        let rules = self.rules;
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
                p.home = p.feet;
            }
            Offer::Room => {
                self.recover_stone(who, Recover::InnRest, 0.0);
                self.fight.refill(unit);
                morning = solo;
            }
            Offer::Meal => {
                let def = rules.services.meal.status.clone();
                self.fight.give_status(unit, &def);
            }
            Offer::Recall => {
                self.recover_stone(who, Recover::GraveKeeper, 0.0);
            }
            Offer::Bank | Offer::Train => {}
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use solvane_rules::death::Gravestone;
    use solvane_rules::quests::QuestBook;
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::{Arc, OnceLock};

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    fn book() -> Arc<QuestBook> {
        static B: OnceLock<Arc<QuestBook>> = OnceLock::new();
        B.get_or_init(|| {
            let at =
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/world/veridia/quests.json");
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
}
