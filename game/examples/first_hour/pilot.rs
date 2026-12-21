//! Shared-town first-hour measurement. Facts about opportunities come from the
//! player's actual desk or augment tray. Only host events confirm results.
use super::{Event, FightEvent, Host, Intent, News, Route, Serialize, ME};
use solvane_game::{
    augment_ui,
    field_guide::calling::Calling,
    host::{Lore, ServiceOp},
};
use solvane_rules::{save::GuideProgress, services::Offer, Rules};
use std::collections::BTreeMap;

pub(super) const SCOPE: &str = "Cinderwick opening. Flat travel, generated starter ring, solo characters. Guide cues sampled on the first action bar every quarter second. These are simulated opportunities, not evidence a player noticed them. Scripted first upgrade or first item and 5 s per dialogue. Release at bind after death. Buy the first affordable lesson and apply the first available augment to a learned skill. Recruitment, dungeons and Wonders are outside this simulation.";

/// Where possible keep the original three pilot characters. The remaining
/// starts cover a range of bodies. NewCharacter checks the actual class and
/// patron combination again when joining each route.
type Start = (&'static str, &'static str, &'static [&'static str]);

pub(super) fn callings(rules: &Rules, only: Option<&str>) -> Result<Vec<Start>, String> {
    let mut routes = vec![];
    for (class, people) in [
        ("warrior", "goblin"),
        ("wizard", "goblin"),
        ("enchanter", "goblin"),
        ("shaman", "orc"),
        ("magician", "elf"),
        ("rogue", "dwarf"),
        ("cleric", "human"),
        ("necromancer", "umbral"),
        ("monk", "giantkin"),
        ("bard", "sylvan"),
        ("ranger", "halfling"),
        ("shadowknight", "drakeborn"),
        ("paladin", "dwarf"),
        ("druid", "sylvan"),
    ] {
        if !rules.character.races[people]
            .classes
            .iter()
            .any(|id| id == class)
        {
            return Err(format!("invalid first-hour start: {people} {class}"));
        }
        routes.extend([(people, class, super::CARTEL), (people, class, super::CREW)]);
    }
    if rules
        .classes
        .keys()
        .any(|id| !routes.iter().any(|(_, c, _)| *c == id))
    {
        return Err("first-hour matrix is missing a calling".into());
    }
    if let Some(class) = only {
        routes.retain(|(_, c, _)| *c == class);
        if routes.is_empty() {
            return Err(format!("unknown calling: {class}"));
        }
    }
    Ok(routes)
}

#[derive(Default, Serialize)]
struct WorldLesson {
    cue_s: Option<u32>,
    attempted_s: Option<u32>,
    demonstrated_s: Option<u32>,
    later_target_s: Option<u32>,
    #[serde(skip)]
    first_foe: Option<usize>,
}

#[derive(Default, Serialize)]
pub(super) struct Pilot {
    claim: Option<String>,
    world_lessons: BTreeMap<String, WorldLesson>,
    #[serde(skip)]
    progress: GuideProgress,
    #[serde(skip)]
    guide: Calling,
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
    pub(super) fn new(rules: &Rules, class: &str) -> Self {
        let mut pilot = Self::default();
        for l in &rules.classes[class].first_lessons {
            pilot
                .world_lessons
                .insert(l.ability.clone(), WorldLesson::default());
        }
        pilot
    }

    pub(super) fn sample(&mut self, host: &Host) {
        if !host.tick_count().is_multiple_of(5) {
            return;
        }
        let Some(p) = host.player(ME) else { return };
        if p.kit.level > 5 || self.world_lessons.keys().all(|id| self.progress.quiet(id)) {
            return;
        }
        let Some(v) = solvane_game::view::combat(host, ME) else {
            return;
        };
        let bar: Vec<_> = p.kit.bars.slots[0]
            .iter()
            .map(|id| {
                id.as_ref()
                    .and_then(|id| v.slots.iter().position(|s| &s.ability == id))
            })
            .collect();
        if let Some(cue) = self
            .guide
            .pulse(&mut self.progress, host, ME, &v, &bar, host.time_s())
        {
            let id = &v.slots[bar[cue.socket].unwrap()].ability;
            self.world_lessons
                .get_mut(id)
                .unwrap()
                .cue_s
                .get_or_insert(host.time_s() as u32);
        }
    }

    fn observe_lessons(&mut self, host: &Host, event: &Event) {
        let Event::Fight(fight) = event else { return };
        let Some(p) = host.player(ME) else { return };
        Calling::observe(&mut self.progress, host, ME, event);
        let now = host.time_s() as u32;
        for l in &host.rules().classes[&p.kit.class].first_lessons {
            let Some(result) = self.world_lessons.get_mut(&l.ability) else {
                continue;
            };
            let state = self.progress.lesson(&l.ability);
            if state.tried {
                result.attempted_s.get_or_insert(now);
            }
            if state.demonstrated {
                result.demonstrated_s.get_or_insert(now);
            }
            // The same target taking another hit is not a second encounter.
            if l.landed(p.unit, fight) {
                let target = match fight {
                    FightEvent::Hit { target, .. } => *target,
                    FightEvent::StatusOn { unit, .. } => *unit,
                    _ => continue,
                };
                if host.mob(target).is_some()
                    && *result.first_foe.get_or_insert(target) != target
                    && result.demonstrated_s.is_some_and(|first| first < now)
                {
                    result.later_target_s.get_or_insert(now);
                }
            }
        }
    }

    pub(super) fn observe(
        &mut self,
        host: &Host,
        event: &Event,
        has_kill: bool,
    ) -> Result<(), String> {
        let now = host.time_s() as u32;
        let p = host.player(ME).unwrap();
        self.observe_lessons(host, event);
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
        for (id, l) in &self.world_lessons {
            let why = match (l.cue_s, l.attempted_s, l.demonstrated_s) {
                (_, _, Some(_)) => continue,
                (_, Some(_), _) => "attempt without a landed outcome",
                (Some(_), _, _) => "cue without an attempt",
                _ => "no cue or attempt observed",
            };
            self.missed.push(format!("{id}: {why}"));
        }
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

#[test]
fn the_matrix_covers_both_claims_and_world_lessons_need_a_landed_outcome() {
    use super::{OpenGround, PathBuf, PlayerId};
    use solvane_game::host::Kit;
    use solvane_rules::{data::DamageType, fight::Cause};

    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let rules = Box::leak(Box::new(Rules::load(data).unwrap()));
    let routes = callings(rules, None).unwrap();
    assert_eq!(callings(rules, Some("shaman")).unwrap().len(), 2);
    assert!(callings(rules, Some("missing")).is_err());
    assert_eq!(routes.len(), 28);
    for class in rules.classes.keys() {
        for claim in [super::CARTEL, super::CREW] {
            assert!(routes
                .iter()
                .any(|(_, id, line)| *id == class && *line == claim));
        }
    }

    let mut host = Host::new(rules, OpenGround, "Cinderwick", vec![]);
    let who = host
        .join_as("Rill", Kit::new("warrior", "goblin", 1), [0.; 3], 0.)
        .unwrap();
    assert_eq!(who, PlayerId(0));
    let unit = host.player(who).unwrap().unit;
    let mut pilot = Pilot::new(rules, "warrior");
    let id = "strike_of_iron";
    let used = Event::Fight(FightEvent::Used {
        unit,
        target: 1,
        ability: id.into(),
        distance: 1.,
    });
    pilot.observe(&host, &used, false).unwrap();
    assert_eq!(pilot.world_lessons[id].attempted_s, Some(0));
    assert_eq!(pilot.world_lessons[id].demonstrated_s, None);
    let landed = |user| {
        Event::Fight(FightEvent::Hit {
            user,
            target: 1,
            amount: 1.,
            crit: false,
            blocked: false,
            cause: Cause::Ability(id.into()),
            dtype: DamageType::Slash,
            resisted: 0.,
        })
    };
    pilot.observe(&host, &landed(unit + 1), false).unwrap();
    assert_eq!(pilot.world_lessons[id].demonstrated_s, None);
    pilot.observe(&host, &landed(unit), false).unwrap();
    assert_eq!(pilot.world_lessons[id].demonstrated_s, Some(0));
    assert_eq!(pilot.world_lessons[id].cue_s, None);
}

#[test]
fn returning_targets_are_recorded_and_retries_are_bounded_between_kills() {
    let mut r = super::Record::default();
    for t in 0..2 {
        r.leash(t, "ooze").unwrap();
    }
    r.kills += 1;
    r.leash(4, "rat").unwrap();
    r.leash(8, "ooze").unwrap();
    assert!(r.leash(10, "rat").is_err());
    assert_eq!(r.leashes.len(), 5);
}
