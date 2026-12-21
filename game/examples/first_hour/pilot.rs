//! Optional shared-town pilot. Facts about opportunities come from the
//! player's actual desk or augment tray. Only host events confirm results.
use super::{Event, FightEvent, Host, Intent, News, Route, Serialize, ME};
use solvane_game::{
    augment_ui,
    host::{Lore, ServiceOp},
};
use solvane_rules::services::Offer;

pub(super) const SCOPE: &str = "Cinderwick pilot. Flat travel, generated starter ring, solo goblins. Scripted first upgrade or first item and 5 s per dialogue. Release at bind after death. Buy the first affordable lesson and apply the first available augment to a learned skill. Recruitment, dungeons and Wonders are outside this simulation.";

#[derive(Default, Serialize)]
pub(super) struct Pilot {
    claim: Option<String>,
    first_town_return_after_kill_s: Option<u32>,
    master: String,
    training: Opportunity,
    augment: Opportunity,
    missed: Vec<String>,
    #[serde(skip)]
    last_visit_level: u32,
}

#[derive(Default, Serialize)]
struct Opportunity {
    unlocked_s: Option<u32>,
    offers: Vec<OfferRecord>,
    confirmed: Option<Confirmed>,
    first_use_s: Option<u32>,
    refusals: Vec<String>,
}

#[derive(Serialize)]
struct OfferRecord {
    at_s: u32,
    ability: String,
    cost_copper: Option<u64>,
    pick: Option<String>,
    decision: Decision,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Decision {
    Requested,
    Declined,
    Unavailable(String),
}

#[derive(Serialize)]
struct Confirmed {
    at_s: u32,
    ability: String,
    paid_copper: Option<u64>,
}

impl Pilot {
    pub(super) fn observe(
        &mut self,
        host: &Host,
        event: &Event,
        has_kill: bool,
    ) -> Result<(), String> {
        let now = host.time_s() as u32;
        let p = host.player(ME).unwrap();
        match event {
            Event::Quest {
                who: ME,
                news: News::Completed { quest, .. },
            } if matches!(quest.as_str(), super::CARTEL_CLAIM | super::CREW_CLAIM) => {
                self.claim = Some(quest.clone());
            }
            Event::Arrived {
                who: ME,
                site,
                kind: solvane_areas::SiteKind::Town,
            } if has_kill && site.eq_ignore_ascii_case("cinderwick") => {
                self.first_town_return_after_kill_s.get_or_insert(now);
            }
            Event::LevelUp {
                who: ME,
                level,
                to_train,
                ..
            } => {
                if !to_train.is_empty() {
                    self.training.unlocked_s.get_or_insert(now);
                }
                if host
                    .rules()
                    .augment_points(&p.kit.class, *level)
                    .map_err(|e| e.to_string())?
                    > 0
                {
                    self.augment.unlocked_s.get_or_insert(now);
                }
            }
            Event::ServiceRefused { who: ME, why } => self.training.refusals.push(why.clone()),
            Event::AugmentRefused { who: ME, why } => self.augment.refusals.push(why.clone()),
            Event::Trained {
                who: ME,
                ability,
                paid,
            } => {
                self.training.confirmed = Some(Confirmed {
                    at_s: now,
                    ability: ability.clone(),
                    paid_copper: Some(*paid),
                });
            }
            Event::AugmentsSet { who: ME, ability } => {
                self.augment.confirmed = Some(Confirmed {
                    at_s: now,
                    ability: ability.clone(),
                    paid_copper: None,
                });
            }
            Event::Fight(FightEvent::Used { unit, ability, .. }) if *unit == p.unit => {
                for outcome in [&mut self.training, &mut self.augment] {
                    if outcome
                        .confirmed
                        .as_ref()
                        .is_some_and(|c| c.ability == *ability)
                    {
                        outcome.first_use_s.get_or_insert(now);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn finish(&mut self, problems: &mut Vec<String>) {
        for (what, step) in [("training", &self.training), ("augment", &self.augment)] {
            if step.unlocked_s.is_none() {
                problems.push(format!("{what}: no unlock observed"));
            }
            if let Some(result) = &step.confirmed {
                // A rotation may have no reason to use the skill in these fights.
                if step.first_use_s.is_none() {
                    self.missed
                        .push(format!("{what}: no later use of {}", result.ability));
                }
            } else if step.unlocked_s.is_some() {
                let why = if step.offers.is_empty() {
                    "no offer observed"
                } else if step
                    .offers
                    .iter()
                    .any(|o| matches!(o.decision, Decision::Requested))
                {
                    "requested but no success event"
                } else {
                    "no usable offer"
                };
                problems.push(format!("{what}: {why}"));
            }
        }
    }
}

impl Route {
    // At a break between errands or hunts, visit once each level until we
    // can pay. Using a real desk checks the claimed side's standing and price.
    pub(super) fn pilot_break(&mut self) -> Result<(), String> {
        let Some(pilot) = &self.log.pilot else {
            return Ok(());
        };
        let player = self.h.player(ME).unwrap();
        let level = player.kit.level;
        if level <= pilot.last_visit_level || self.h.fight().unit(player.unit).engaged() {
            return Ok(());
        }
        let train = pilot.training.confirmed.is_none() && !player.kit.untrained.is_empty();
        let augment = pilot.augment.confirmed.is_none()
            && self
                .h
                .rules()
                .augment_points(&player.kit.class, level)
                .map_err(|e| e.to_string())?
                > 0;
        if train {
            let lead = self
                .h
                .training_lead(ME)
                .ok_or("no accessible master for outstanding lesson")?;
            self.go(lead.feet)?;
            self.tick("hall")?;
            self.log.pilot.as_mut().unwrap().master = lead.master.clone();
            self.train(&lead.master)?;
        }
        if augment {
            self.augment()?;
        }
        self.log.pilot.as_mut().unwrap().last_visit_level = level;
        Ok(())
    }

    fn train(&mut self, person: &str) -> Result<(), String> {
        let desk = self.h.desk(ME, person)?;
        if let Some(reason) = desk.not_yours {
            return Err(reason);
        }
        let mut selected = None;
        for l in desk.lessons.into_iter().filter(|l| l.lore == Lore::Learn) {
            let decision = if let Some(reason) = l.not_now {
                Decision::Unavailable(reason)
            } else if selected.is_some() {
                Decision::Declined
            } else {
                selected = Some(l.ability.clone());
                Decision::Requested
            };
            self.log
                .pilot
                .as_mut()
                .unwrap()
                .training
                .offers
                .push(OfferRecord {
                    at_s: self.h.time_s() as u32,
                    ability: l.ability,
                    cost_copper: Some(l.price),
                    pick: None,
                    decision,
                });
        }
        if selected.is_some() {
            self.act(Intent::Service(ServiceOp {
                person: person.to_owned(),
                offer: Offer::Train,
                ability: selected,
            }));
            self.tick("hall")?;
        }
        Ok(())
    }

    fn augment(&mut self) -> Result<(), String> {
        let p = self.h.player(ME).unwrap();
        let rules = self.h.rules();
        let class = &p.kit.class;
        let runes = augment_ui::carried_runes(rules, &p.inventory);
        let mut selected = None;
        for ab in augment_ui::abilities(rules, class, p.kit.level) {
            if self.h.fight().unit(p.unit).ability(&ab.id).is_none() {
                continue;
            }
            let old = p
                .kit
                .augments
                .get(&ab.id)
                .map(Vec::as_slice)
                .unwrap_or_default();
            for (pick, _, _) in augment_ui::tray(rules, class, &ab, &runes, old, old) {
                let mut picks = old.to_vec();
                picks.push(pick.clone());
                let decision = if augment_ui::points_left(
                    rules,
                    class,
                    p.kit.level,
                    &p.kit.augments,
                    &ab.id,
                    &picks,
                ) < 0
                {
                    Decision::Unavailable("not enough points".into())
                } else if augment_ui::with_picks(rules, class, &ab, &picks).is_none() {
                    Decision::Unavailable("invalid combination".into())
                } else if selected.is_some() {
                    Decision::Declined
                } else {
                    selected = Some(Intent::Augment {
                        ability: ab.id.clone(),
                        picks,
                    });
                    Decision::Requested
                };
                self.log
                    .pilot
                    .as_mut()
                    .unwrap()
                    .augment
                    .offers
                    .push(OfferRecord {
                        at_s: self.h.time_s() as u32,
                        ability: ab.id.clone(),
                        cost_copper: None,
                        pick: Some(pick),
                        decision,
                    });
            }
        }
        if let Some(intent) = selected {
            self.act(intent);
            self.tick("hall")?;
            while self.h.player(ME).unwrap().respec.is_some() {
                self.tick("hall")?;
            }
        }
        Ok(())
    }
}

#[test]
fn an_offer_and_an_earlier_cast_cannot_confirm_a_later_augment() {
    use super::{OpenGround, PathBuf, PlayerId, Rules};
    use solvane_game::host::Kit;

    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let rules = Box::leak(Box::new(Rules::load(data).unwrap()));
    let mut host = Host::new(rules, OpenGround, "Cinderwick", vec![]);
    let who = host
        .join_as("Rill", Kit::new("warrior", "goblin", 2), [0.; 3], 0.)
        .unwrap();
    let unit = host.player(who).unwrap().unit;
    let mut pilot = Pilot::default();
    pilot.augment.unlocked_s = Some(0);
    pilot.augment.offers.push(OfferRecord {
        at_s: 0,
        ability: "strike_of_iron".into(),
        cost_copper: None,
        pick: Some("hobbling".into()),
        decision: Decision::Requested,
    });
    let applied = |who| Event::AugmentsSet {
        who,
        ability: "strike_of_iron".into(),
    };
    let used = |unit| {
        Event::Fight(FightEvent::Used {
            unit,
            target: 1,
            ability: "strike_of_iron".into(),
            distance: 1.,
        })
    };
    pilot.observe(&host, &applied(PlayerId(1)), false).unwrap();
    pilot.observe(&host, &used(unit), false).unwrap();
    let mut problems = vec![];
    pilot.finish(&mut problems);
    assert!(problems
        .iter()
        .any(|s| s == "augment: requested but no success event"));
    pilot.observe(&host, &applied(who), false).unwrap();
    pilot.observe(&host, &used(unit + 1), false).unwrap();
    assert!(pilot.augment.confirmed.is_some());
    assert!(pilot.augment.first_use_s.is_none());
    pilot.training.unlocked_s = Some(0);
    let lesson = Event::Trained {
        who,
        ability: "bash".into(),
        paid: 19,
    };
    pilot.observe(&host, &lesson, false).unwrap();
    pilot.observe(&host, &used(unit), false).unwrap();
    assert!(pilot.augment.first_use_s.is_some());
    problems.clear();
    pilot.finish(&mut problems);
    assert!(problems.is_empty());
    assert_eq!(pilot.missed, ["training: no later use of bash"]);
}
