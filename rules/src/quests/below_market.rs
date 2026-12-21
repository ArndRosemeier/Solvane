//! A water allotment is a character's choice. Its prices and right to bind
//! survive a world change and never close the other stall.
use super::QuestLog;

pub const INN: &str = "nettle_wick";
pub const ENGINEER: &str = "pip_tallow";
pub const CARTOGRAPHER: &str = "tess_reed";
pub const KEEPER: &str = "keeper_orr";
pub const GROWERS: &str = "water_for_the_beds";
pub const WORKS: &str = "water_for_the_wheel";

impl QuestLog {
    pub fn below_market_bind(&self) -> bool {
        self.done.contains(GROWERS) || self.done.contains(WORKS)
    }

    /// The engineer supplies the freight crews. Tess sells the growers'
    /// curios. Use the existing friendly tariff on the chosen counter.
    pub fn market_friend(&self, vendor: &str) -> bool {
        match vendor {
            ENGINEER => self.done.contains(WORKS),
            CARTOGRAPHER => self.done.contains(GROWERS),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quests::{catalogue, fixtures, News, QuestRefusal, Speaker, StepKind};

    fn reload(log: QuestLog) -> QuestLog {
        serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap()
    }

    #[test]
    fn only_a_filed_water_order_earns_a_bind_and_one_friend() {
        let (r, b) = catalogue();
        let who = Speaker {
            level: 10,
            ..Default::default()
        };
        for (claim, other, giver, witness, word, friend, other_stall) in [
            (
                GROWERS,
                WORKS,
                INN,
                ENGINEER,
                "beds",
                CARTOGRAPHER,
                ENGINEER,
            ),
            (
                WORKS,
                GROWERS,
                ENGINEER,
                INN,
                "flumes",
                ENGINEER,
                CARTOGRAPHER,
            ),
        ] {
            let mut log = QuestLog::default();
            let offer = b.say(r, &mut log, giver, word, &who).unwrap();
            assert_eq!(offer.offer.as_deref(), Some(claim));
            b.accept(&mut log, other, 10).unwrap();
            assert!(matches!(
                b.can_take(&log, claim, 10),
                Err(QuestRefusal::Chosen(_))
            ));
            b.abandon(&mut log, other).unwrap();
            b.accept(&mut log, claim, 10).unwrap();
            b.say(r, &mut log, witness, word, &who).unwrap();
            assert!(!log.below_market_bind() && !log.market_friend(friend));
            b.hail(r, &mut log, CARTOGRAPHER, &who).unwrap();
            let paid = reload(log);
            assert!(paid.below_market_bind() && paid.market_friend(friend));
            assert!(!paid.market_friend(other_stall));
            assert!(matches!(
                b.can_take(&paid, other, 10),
                Err(QuestRefusal::Chosen(_))
            ));
        }
    }

    #[test]
    fn a_late_guest_can_witness_the_warning_and_the_diversion_without_a_second_fight() {
        let (r, b) = catalogue();
        let who = Speaker {
            level: 26,
            ..Default::default()
        };
        let mut log = QuestLog::default();
        let warning = "the_second_stroke";
        let heart = "where_the_pressure_goes";
        assert!(b.on_discovery(&mut log, fixtures::SHUTTER).is_empty());
        assert_eq!(b.can_take(&log, heart, 26), Err(QuestRefusal::NotYet));
        b.accept(&mut log, warning, 26).unwrap();
        assert!(b.on_discovery(&mut log, fixtures::SIGNAL).is_empty());
        b.on_discovery(&mut log, fixtures::SHUTTER);
        let mut log = reload(log);
        b.on_discovery(&mut log, fixtures::SIGNAL);
        b.hail(r, &mut log, "pax_bell", &who).unwrap();
        b.accept(&mut log, heart, 26).unwrap();
        b.on_discovery(&mut log, fixtures::HEART);
        let paid = b.hail(r, &mut log, KEEPER, &who).unwrap();
        assert!(matches!(&paid.news[..], [News::Completed { quest, .. }] if quest == heart));
        assert!(b.on_discovery(&mut log, fixtures::HEART).is_empty());
        assert!(b.hail(r, &mut log, KEEPER, &who).unwrap().news.is_empty());
    }

    #[test]
    fn both_water_orders_leave_a_complete_route_to_the_heart() {
        let (r, b) = catalogue();
        for order in [GROWERS, WORKS] {
            let mut log = QuestLog::default();
            for id in [
                "a_lamp_that_grows",
                "the_empty_hook",
                "under_the_gills",
                "one_white_cap",
                order,
                "a_tooth_too_many",
                "listen_for_the_landing",
                "arrears_in_bone",
                "a_wake_in_still_water",
                "from_the_wrong_side",
                "the_door_without_a_handle",
                "the_weight_above",
                "the_second_stroke",
                "the_last_toll",
                "where_the_pressure_goes",
            ] {
                let q = b.quest(id).unwrap();
                let who = Speaker {
                    level: q.level,
                    ..Default::default()
                };
                let (word, _) = b
                    .person(&q.giver)
                    .unwrap()
                    .topics
                    .iter()
                    .find(|(_, topic)| topic.offer.as_deref() == Some(id))
                    .unwrap_or_else(|| panic!("no lead for {id}"));
                let offer = b.say(r, &mut log, &q.giver, word, &who).unwrap();
                assert_eq!(offer.offer.as_deref(), Some(id));
                b.accept(&mut log, id, q.level).unwrap();
                for s in &q.steps {
                    match s.kind {
                        StepKind::Kill => {
                            b.on_kill(&mut log, &s.targets[0]);
                        }
                        StepKind::Talk => {
                            b.say(
                                r,
                                &mut log,
                                s.to.as_ref().unwrap(),
                                s.keyword.as_ref().unwrap(),
                                &who,
                            )
                            .unwrap();
                        }
                        StepKind::Discover => {
                            b.on_discovery(&mut log, s.fixture.as_ref().unwrap());
                        }
                        _ => panic!("missing step handler for {id}"),
                    }
                }
                let person = q.turn_in.as_ref().unwrap_or(&q.giver);
                b.hail(r, &mut log, person, &who).unwrap();
                assert!(log.done.contains(id), "{id} for {order}");
            }
            assert!(log.below_market_bind());
            assert_ne!(log.market_friend(ENGINEER), log.market_friend(CARTOGRAPHER));
        }
    }
}
