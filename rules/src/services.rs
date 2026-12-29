//! Town services (`data/services.json`): innkeepers, grave-keepers, bankers
//! and guild masters. A named person with `serves` (quests.json people)
//! offers what their kind offers; the host carries it out
//! (game/src/host_services.rs).

use crate::data::{Ability, StatusDef};
use crate::death::Recover;
use crate::inventory::Goods;
use crate::{LoadError, Rules};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One thing a service person does.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Offer {
    /// Makes the spot by the person the player's bind point.
    Bind,
    /// A night's rest: recalls the gravestone, full health, the night passes.
    Room,
    /// A hot meal: Well-Fed.
    Meal,
    /// Recalls the gravestone at once (a temple's grave-keeper).
    Recall,
    /// Opens the vault.
    Bank,
    /// Teaches class abilities.
    Train,
    /// Opens a gate to the player's gravestone, on credit if need be (a wizard at a Way-Spire).
    GraveGate,
    /// Pays that wizard what a gate on credit still costs.
    SettleGate,
    /// Opens the one free way the wizard keeps open for everyone.
    Passage,
}

impl Offer {
    /// The recovery of the gravestone this offer brings with it, if any.
    pub fn recovery(self) -> Option<Recover> {
        match self {
            Offer::Room => Some(Recover::InnRest),
            Offer::Recall => Some(Recover::GraveKeeper),
            Offer::Bind
            | Offer::Meal
            | Offer::Bank
            | Offer::Train
            | Offer::GraveGate
            | Offer::SettleGate
            | Offer::Passage => None,
        }
    }

    /// Whether only a public gate's keeper offers it ([`PublicGate`]).
    pub fn of_a_gate(self) -> bool {
        matches!(self, Offer::GraveGate | Offer::SettleGate | Offer::Passage)
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ServiceKind {
    pub name: String,
    pub offers: Vec<Offer>,
    /// Dedicated public operator. The network and opening time belong to the service.
    #[serde(default)]
    pub gate: Option<PublicGate>,
}

/// What a public keeper's doorways are like.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PublicGate {
    /// The network of the node they stand at.
    pub network: crate::data::TravelNetwork,
    /// Seconds a doorway stays open.
    pub open_s: f32,
    /// Copper for a gate to one's gravestone: the same for everybody at every level.
    pub grave_copper: u64,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Room {
    pub wake_hour: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Meal {
    pub price: String,
    pub status: StatusDef,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hall {
    pub name: String,
    pub classes: Vec<String>,
}

/// Scrolls a guild master sells ahead of the level (Arnd, 2026-12-12, like
/// EQ): bought any time, scribed from the bags once the level is reached.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Scrolls {
    #[serde(default)]
    pub note: String,
    /// The scroll's name, `{name}` being the ability's.
    pub item_name: String,
    /// Another name in some halls (`arms`: manuals), else `item_name`.
    #[serde(default)]
    pub hall_names: BTreeMap<String, String>,
    /// Stone, for one.
    pub weight: f32,
}

/// Goods kind of an ability scroll (`economy.json` → `inventory.stack`).
pub const SCROLL_KIND: &str = "scroll";

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ServicesFile {
    pub note: String,
    pub kinds: BTreeMap<String, ServiceKind>,
    pub room: Room,
    pub meal: Meal,
    pub halls: BTreeMap<String, Hall>,
    pub scrolls: Scrolls,
    #[serde(default)]
    pub halls_note: String,
}

impl Rules {
    /// A kind of service person (`services.json` kinds).
    pub fn service(&self, kind: &str) -> Result<&ServiceKind, LoadError> {
        self.services
            .kinds
            .get(kind)
            .ok_or_else(|| LoadError(format!("services.json: no service `{kind}`")))
    }

    /// The guild hall that teaches `class`.
    pub fn hall_of(&self, class: &str) -> Option<(&str, &Hall)> {
        self.services
            .halls
            .iter()
            .find(|(_, h)| h.classes.iter().any(|c| c == class))
            .map(|(k, h)| (k.as_str(), h))
    }

    /// The list price of learning `class`'s ability `id` from its hall master
    /// (copper, before standing moves it): also the value of its scroll.
    pub fn lesson_price(&self, class: &str, id: &str) -> Result<u64, LoadError> {
        let a = self.class_ability(class, id)?;
        self.price(&self.quests.trainers.price, a.level)
    }

    /// `class`'s ability `id`.
    pub fn class_ability(&self, class: &str, id: &str) -> Result<&Ability, LoadError> {
        (self.class_spells(class))
            .find(|a| a.id == id)
            .ok_or_else(|| LoadError(format!("class `{class}` has no ability `{id}`")))
    }

    /// What `class`'s hall calls its scrolls ("Scroll of {name}", "Manual of {name}").
    pub fn scroll_name(&self, class: &str) -> &str {
        let sc = &self.services.scrolls;
        (self.hall_of(class))
            .and_then(|(h, _)| sc.hall_names.get(h))
            .unwrap_or(&sc.item_name)
    }

    /// The scroll of `class`'s ability `id`, sold by its hall master.
    pub fn scroll(&self, class: &str, id: &str) -> Result<Goods, LoadError> {
        let a = self.class_ability(class, id)?;
        Ok(Goods {
            id: format!("scroll_{class}.{id}"),
            name: self.scroll_name(class).replace("{name}", &a.name),
            kind: SCROLL_KIND.into(),
            value: self.lesson_price(class, id)?,
            weight: self.services.scrolls.weight,
        })
    }

    /// The class and ability a scroll teaches (`None` for any other goods).
    pub fn scroll_ability(&self, g: &Goods) -> Option<(&str, &Ability)> {
        if g.kind != SCROLL_KIND {
            return None;
        }
        let (class, id) = g.id.strip_prefix("scroll_")?.split_once('.')?;
        let (class, _) = self.classes.get_key_value(class)?;
        Some((
            class.as_str(),
            self.class_spells(class).find(|a| a.id == id)?,
        ))
    }

    /// The list price of an offer at `level` (copper; before the person's
    /// faction moves it). Free offers cost 0. A gate's price is its keeper's ([`PublicGate`]).
    pub fn offer_price(&self, offer: Offer, level: u32) -> Result<u64, LoadError> {
        match (offer.recovery(), offer) {
            (Some(how), _) => self.recovery_price(how, level),
            (None, Offer::Meal) => self.price(&self.services.meal.price, level),
            (None, _) => Ok(0),
        }
    }

    pub(crate) fn validate_services(&self) -> Result<(), LoadError> {
        let e = |m: String| Err(LoadError(format!("services.json: {m}")));
        for class in self.classes.keys() {
            let n = self
                .services
                .halls
                .values()
                .filter(|h| h.classes.contains(class))
                .count();
            if n != 1 {
                return e(format!("class `{class}` is taught in {n} halls, not one"));
            }
        }
        for (k, h) in &self.services.halls {
            if let Some(c) = h.classes.iter().find(|c| !self.classes.contains_key(*c)) {
                return e(format!("hall `{k}` teaches unknown class `{c}`"));
            }
        }
        if !self.economy.prices.contains_key(&self.services.meal.price) {
            return e(format!(
                "meal.price `{}` is no economy.json price",
                self.services.meal.price
            ));
        }
        if let Some(g) = &self.services.meal.status.group {
            if !self.combat.stacking.contains_key(g.as_str()) {
                return e(format!(
                    "meal.status.group `{g}` is no combat.json stacking group"
                ));
            }
        }
        if !(0.0..24.0).contains(&self.services.room.wake_hour) {
            return e("room.wake_hour must be 0..24".into());
        }
        let sc = &self.services.scrolls;
        if !sc.item_name.contains("{name}") || sc.weight < 0.0 {
            return e("scrolls needs `{name}` in item_name and weight >= 0".into());
        }
        for (h, n) in &sc.hall_names {
            if !self.services.halls.contains_key(h) || !n.contains("{name}") {
                return e(format!(
                    "scrolls.hall_names `{h}`: no such hall, or no `{{name}}`"
                ));
            }
        }
        if !self.economy.inventory.stack.contains_key(SCROLL_KIND) {
            return e("economy.json inventory.stack has no `scroll`".into());
        }
        for (k, s) in &self.services.kinds {
            if let Some(gate) = &s.gate {
                if gate.network.place_kind().is_none()
                    || !gate.open_s.is_finite()
                    || gate.open_s <= 0.0
                    || gate.grave_copper == 0
                    || s.offers.is_empty()
                    || !s.offers.iter().all(|o| o.of_a_gate())
                {
                    return e(format!("invalid public gate service {k}"));
                }
            } else if s.offers.is_empty() || s.offers.iter().any(|o| o.of_a_gate()) {
                return e(format!("`{k}` offers nothing, or a gate without being its keeper"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    

    use crate::test_rules as rules;

    #[test]
    fn every_spell_past_level_one_is_taught_by_a_trainer() {
        // One list (`class_spells`) feeds level-ups, lessons and the sheet,
        // so no ability or utility can arrive with a level for free.
        let r = rules();
        for c in r.classes.keys() {
            for a in r.class_spells(c).filter(|a| a.level > 1) {
                assert!(r.unlocked_at(c, a.level).contains(&a.id), "{c} {}", a.id);
                assert!(r.class_ability(c, &a.id).is_ok(), "{c} {}", a.id);
            }
        }
        assert!(r
            .unlocked_at("magician", 3)
            .contains(&"phantom_lantern".to_string()));
    }

    #[test]
    fn every_class_has_one_hall_and_the_inn_is_cheap() {
        let r = rules();
        for c in r.classes.keys() {
            assert!(r.hall_of(c).is_some(), "{c}");
        }
        let meal = r.offer_price(Offer::Meal, 30).unwrap();
        let room = r.offer_price(Offer::Room, 30).unwrap();
        let recall = r.offer_price(Offer::Recall, 30).unwrap();
        assert!(
            meal > 0 && room > 0 && recall > room,
            "{meal} {room} {recall}"
        );
        // A meal costs well under a minute of hunting at that level.
        assert!((meal as f64) < r.wage(30) / 60.0);
        assert_eq!(r.offer_price(Offer::Bind, 30).unwrap(), 0);
    }

    #[test]
    fn a_level_discount_requires_a_positive_threshold_and_a_wage_price() {
        use crate::world_rules::Price;
        assert!(serde_json::from_str::<Price>(r#"{"hours":0.4,"full_price_level":0}"#).is_err());
        let share: Price =
            serde_json::from_str(r#"{"value_share":0.2,"full_price_level":24}"#).unwrap();
        assert!(share.check_basis("repair").is_err());
    }

    #[test]
    fn trainer_prices_follow_unlock_level_and_stop_scaling_at_full_price() {
        let r = rules();
        let price = |level| r.price(&r.quests.trainers.price, level).unwrap();
        let modifier = r.price_mod("indifferently", "human").unwrap().unwrap();
        let dart = r.lesson_price("wizard", "ember_dart").unwrap();
        assert_eq!(dart, 11);
        assert_eq!(r.buy_price(dart, 1, modifier), 11);
        assert_eq!(r.scroll("wizard", "ember_dart").unwrap().value, dart);
        for level in 2..=r.progression.level_cap {
            let full = (0.4 * r.wage(level)).round() as u64;
            assert!(price(level) > price(level - 1), "level {level}");
            if level < 24 {
                assert!(price(level) < full, "level {level}");
            } else {
                assert_eq!(price(level), full, "level {level}");
            }
        }
        // Unrelated prices still use their full hours, including fixed-level prices.
        assert_eq!(
            r.price("inn_room", 2).unwrap(),
            (0.02 * r.wage(2)).round() as u64
        );
        assert_eq!(
            r.price("horse", 2).unwrap(),
            (5.0 * r.wage(15)).round() as u64
        );
    }

    #[test]
    fn starter_lessons_fit_hunting_income_and_no_scroll_resells_at_a_profit() {
        use crate::data::Rank;
        let r = rules();
        let best = r.economy.price_mods.min;
        for (class, def) in &r.classes {
            for a in &def.abilities {
                let scroll = r.scroll(class, &a.id).unwrap();
                assert_eq!(
                    scroll.value,
                    r.price(&r.quests.trainers.price, a.level).unwrap()
                );
                assert!(
                    r.sell_price(scroll.value, 1, best) < r.buy_price(scroll.value, 1, best),
                    "{class} {} resale",
                    a.id
                );
            }
            // Check the whole bill at each level, assuming quests and exploration
            // supply their XP share but no money. Starting abilities are known.
            let (mut earned, mut spent) = (0.0, 0_u64);
            for level in 2..=16 {
                let prev = level - 1;
                let kills = r.progression.kills_per_level.at(prev as f32)
                    * (1.0 - r.progression.quest_share);
                earned +=
                    f64::from(kills) * r.expected_income_per_kill(prev, Rank::Standard, "humanoid");
                for a in def.abilities.iter().filter(|a| a.level == level) {
                    spent += r.lesson_price(class, &a.id).unwrap();
                }
                assert!(
                    spent as f64 <= earned,
                    "{class} L{level}: {spent} vs {earned}"
                );
            }
        }
    }

    #[test]
    fn a_scroll_names_its_ability_and_costs_the_lesson() {
        let r = rules();
        let s = r.scroll("wizard", "ice_comet").unwrap();
        let (class, a) = r.scroll_ability(&s).unwrap();
        assert_eq!((class, a.id.as_str()), ("wizard", "ice_comet"));
        assert_eq!(s.value, r.lesson_price("wizard", "ice_comet").unwrap());
        assert!(s.name.contains(&a.name) && s.name.starts_with("Scroll"));
        assert!(r
            .scroll("warrior", "bash")
            .unwrap()
            .name
            .starts_with("Manual"));
        assert!(r.scroll("wizard", "bash").is_err());
        let mut fake = s.clone();
        fake.kind = "trophy".into();
        assert!(r.scroll_ability(&fake).is_none());
    }
}
