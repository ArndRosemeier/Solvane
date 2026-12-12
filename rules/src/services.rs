//! Town services (`data/services.json`): innkeepers, grave-keepers, bankers
//! and guild masters. A named person with `serves` (quests.json people)
//! offers what their kind offers; the host carries it out
//! (game/src/host_services.rs).

use crate::data::StatusDef;
use crate::death::Recover;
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
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ServiceKind {
    pub name: String,
    pub offers: Vec<Offer>,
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

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ServicesFile {
    pub note: String,
    pub kinds: BTreeMap<String, ServiceKind>,
    pub room: Room,
    pub meal: Meal,
    pub halls: BTreeMap<String, Hall>,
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

    /// The list price of an offer at `level` (copper; before the person's
    /// faction moves it). Free offers cost 0.
    pub fn offer_price(&self, offer: Offer, level: u32) -> Result<u64, LoadError> {
        match offer {
            Offer::Room => self.recovery_price(Recover::InnRest, level),
            Offer::Recall => self.recovery_price(Recover::GraveKeeper, level),
            Offer::Meal => self.price(&self.services.meal.price, level),
            Offer::Bind | Offer::Bank | Offer::Train => Ok(0),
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
        for (k, s) in &self.services.kinds {
            if s.offers.is_empty() {
                return e(format!("`{k}` offers nothing"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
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
}
