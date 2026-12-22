//! Shared-town first-hour measurement. Facts about opportunities come from the
//! player's actual desk or augment tray. Only host events confirm results.
use super::{Event, FightEvent, Host, Intent, News, Route, Serialize, ME};
use solvane_game::{
    augment_ui,
    field_guide::calling::Calling,
    host::{Lore, ServiceOp, TradeOp},
};
use solvane_rules::{
    inventory::{Loc, Thing},
    save::GuideProgress,
    services::Offer,
    Rules,
};
use std::collections::BTreeMap;

pub(super) const SCOPE: &str = "Cinderwick opening. Flat travel, generated starter ring, solo characters. Guide cues sampled on the first action bar every quarter second. These are simulated opportunities, not evidence a player noticed them. Scripted first upgrade or first item and 5 s per dialogue. Release at bind after death. Return to the master between errands and hunts for every affordable skill. Sell hunting trophies and spare Common gear at a neutral stall when short of coin. Use the home stone when it shortens the trip and simulate walking through its live doorway on flat ground. Apply the first available augment and try a ready summon before hunting. If short of mana for a missing pet, meditate for up to 120 s overlapping the usual 45 s healing window. Recruitment, dungeons and Wonders are outside this simulation.";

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
    #[serde(skip)]
    retry_at_copper: Option<u64>,
    learned: BTreeMap<String, Learned>,
    pub(super) outstanding: Vec<String>,
    home_trips: Vec<HomeTrip>,
    sale_income_copper: u64,
    pets: BTreeMap<String, Pet>,
}

#[derive(Default, Serialize)]
struct Pet {
    first_seen_s: u32,
    first_hit_s: Option<u32>,
    hits: u32,
    hits_taken: u32,
}

#[derive(Serialize)]
struct HomeTrip {
    at_s: u32,
    returned_s: Option<u32>,
}

#[derive(Serialize)]
struct Learned {
    at_s: u32,
    paid_copper: Option<u64>,
    first_use_s: Option<u32>,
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

    fn learned(&mut self, now: u32, ability: &str, paid_copper: Option<u64>) {
        // Keep the original first-purchase/first-use pair comparable across runs.
        self.training.confirmed.get_or_insert_with(|| Confirmed {
            at_s: now,
            ability: ability.into(),
            paid_copper,
        });
        self.learned.insert(
            ability.into(),
            Learned {
                at_s: now,
                paid_copper,
                first_use_s: None,
            },
        );
    }

    fn observe_pet(&mut self, host: &Host, event: Option<&Event>) {
        let f = host.fight();
        let Some(id) = f.pet_of(host.player(ME).unwrap().unit) else {
            return;
        };
        let Some(kind) = f.unit(id).pet_kind() else {
            return;
        };
        let now = host.time_s() as u32;
        let pet = self.pets.entry(kind.to_owned()).or_insert_with(|| Pet {
            first_seen_s: now,
            ..Default::default()
        });
        if let Some(Event::Fight(FightEvent::Hit {
            user,
            target,
            amount,
            ..
        })) = event
        {
            if *amount > 0. && *user == id {
                pet.hits += 1;
                pet.first_hit_s.get_or_insert(now);
            }
            if *amount > 0. && *target == id {
                pet.hits_taken += 1;
            }
        }
    }

    pub(super) fn sample(&mut self, host: &Host) {
        if !host.tick_count().is_multiple_of(5) {
            return;
        }
        let Some(p) = host.player(ME) else { return };
        self.observe_pet(host, None);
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
        self.observe_pet(host, Some(event));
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
            Event::TradeRefused { who: ME, why } => return Err(format!("training sale: {why}")),
            Event::Traded { who: ME, coin, .. } if *coin > 0 => {
                self.sale_income_copper += *coin as u64
            }
            Event::AugmentRefused { who: ME, why } => self.augment.refusals.push(why.clone()),
            Event::Trained {
                who: ME,
                ability,
                paid,
            } => self.learned(now, ability, Some(*paid)),
            Event::Scribed { who: ME, ability } => self.learned(now, ability, None),
            Event::HomeStoneRefused { who: ME, why } => return Err(format!("home stone: {why}")),
            Event::AugmentsSet { who: ME, ability } => {
                self.augment.confirmed = Some(Confirmed {
                    at_s: now,
                    ability: ability.clone(),
                    paid_copper: None,
                });
            }
            Event::Fight(FightEvent::Used { unit, ability, .. }) if *unit == p.unit => {
                if let Some(lesson) = self.learned.get_mut(ability) {
                    lesson.first_use_s.get_or_insert(now);
                }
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
        for (id, learned) in &self.learned {
            if learned.first_use_s.is_none() {
                self.missed.push(format!("training: no later use of {id}"));
            }
        }
        for (what, step) in [("training", &self.training), ("augment", &self.augment)] {
            if step.unlocked_s.is_none() {
                problems.push(format!("{what}: no unlock observed"));
            }
            if let Some(result) = &step.confirmed {
                // A rotation may have no reason to use the skill in these fights.
                if what == "augment" && step.first_use_s.is_none() {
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
    pub(super) fn pilot_break(&mut self, hunting: bool) -> Result<(), String> {
        let Some(pilot) = &self.log.pilot else {
            return Ok(());
        };
        let player = self.h.player(ME).unwrap();
        let level = player.kit.level;
        let me = self.h.fight().unit(player.unit);
        if me.engaged() || me.casting() {
            return Ok(());
        }
        let new_level = level > pilot.last_visit_level;
        let retry = pilot
            .retry_at_copper
            .is_some_and(|cost| player.inventory.coin() + self.sale_value() >= cost);
        let augment = new_level
            && pilot.augment.confirmed.is_none()
            && self
                .h
                .rules()
                .augment_points(&player.kit.class, level)
                .map_err(|e| e.to_string())?
                > 0;
        if !player.kit.untrained.is_empty() && (new_level || retry) {
            self.visit_master(hunting)?;
        }
        if augment {
            self.augment()?;
        }
        self.log.pilot.as_mut().unwrap().last_visit_level = level;
        Ok(())
    }

    fn visit_master(&mut self, hunting: bool) -> Result<(), String> {
        let lead = self
            .h
            .training_lead(ME)
            .ok_or("no accessible master for outstanding lesson")?;
        let door = self.home_shortcut(lead.feet)?;
        self.go(lead.feet)?;
        self.tick("hall")?;
        let pilot = self.log.pilot.as_mut().unwrap();
        pilot.master = lead.master.clone();
        self.train(&lead.master)?;
        if self.log.pilot.as_ref().unwrap().retry_at_copper.is_some() && self.sale_value() > 0 {
            self.sell_spares()?;
            self.go(lead.feet)?;
            self.tick("hall")?;
            self.train(&lead.master)?;
        }
        if let Some(id) = door.filter(|_| hunting) {
            if self.cross_home_door(id, true)? {
                self.log
                    .pilot
                    .as_mut()
                    .unwrap()
                    .home_trips
                    .last_mut()
                    .unwrap()
                    .returned_s = Some(self.h.time_s() as u32);
            }
        }
        Ok(())
    }

    fn home_shortcut(&mut self, master: super::Point) -> Result<Option<u32>, String> {
        use solvane_game::host::DOOR_AHEAD_M;
        let p = self.h.player(ME).unwrap();
        if self.h.home_stone_rest(ME) > 0.
            || !p.grounded
            || super::dist(p.feet, p.home) <= self.h.rules().world.bind.home_stone.here_m
            || super::dist(p.feet, master) <= super::dist(p.home, master) + DOOR_AHEAD_M
        {
            return Ok(None);
        }
        self.walk(self.feet(), 0.);
        self.act(Intent::HomeStone);
        self.tick("travel")?;
        let id = self
            .h
            .doorways()
            .iter()
            .find(|d| d.by == Some(ME) && d.to.is_none())
            .ok_or("home stone opened no door")?
            .id;
        if !self.cross_home_door(id, false)? {
            return Ok(None);
        }
        self.log.pilot.as_mut().unwrap().home_trips.push(HomeTrip {
            at_s: self.h.time_s() as u32,
            returned_s: None,
        });
        Ok(Some(id))
    }

    // The flat driver supplies motion just as it does on foot. Only use the
    // host's two endpoints, checking again in case the door shut en route.
    fn cross_home_door(&mut self, id: u32, back: bool) -> Result<bool, String> {
        let Some(d) = self.h.doorways().iter().find(|d| d.id == id) else {
            return Ok(false);
        };
        let (from, to) = if back {
            (d.far, d.near)
        } else {
            (d.near, d.far)
        };
        self.go(from.at)?;
        let Some(d) = self.h.doorways().iter().find(|d| d.id == id) else {
            return Ok(false);
        };
        if d.spell_step(self.feet(), to.at) != Some(back) {
            return Err("invalid home doorway crossing".into());
        }
        self.h.report_motion(
            ME,
            super::Motion {
                feet: to.at,
                grounded: true,
                ..Default::default()
            },
        );
        self.act(Intent::PortalArrived);
        self.tick("travel")?;
        Ok(true)
    }

    // Only sell hunting trophies and redundant ordinary gear from the bags.
    // Preserve worn gear, later upgrades, rare finds, lights and quest items.
    fn spares(&self) -> Vec<(Loc, u32, u64)> {
        let inv = self.h.inventory(ME).unwrap();
        inv.cells()
            .into_iter()
            .filter_map(|(loc, stack)| {
                if !matches!(loc, Loc::Pack(_) | Loc::Bag { .. }) {
                    return None;
                }
                let stack = stack?;
                match &stack.thing {
                    Thing::Goods(g) if g.trophy_family().is_some() => {}
                    Thing::Gear(item)
                        if item.rarity == solvane_rules::data::Rarity::Common
                            && !item.magic
                            && !item.conjured
                            && item.seeded.is_none()
                            && item.light_radius == 0.
                            && item.required_level <= self.level()
                            && !inv.is_upgrade(self.h.rules(), item) => {}
                    _ => return None,
                }
                Some((loc, stack.count, stack.thing.value()))
            })
            .collect()
    }

    fn sale_value(&self) -> u64 {
        let rules = self.h.rules();
        let race = &self.h.player(ME).unwrap().kit.race;
        let Some(m) = rules.trade_mod(None, race) else {
            return 0;
        };
        self.spares()
            .into_iter()
            .map(|(_, n, v)| rules.sell_price(v, n, m))
            .sum()
    }

    fn sell_spares(&mut self) -> Result<(), String> {
        let (vendor, at) = self
            .book
            .people_of(&self.log.town)
            .filter(|person| person.independent_merchant() && person.underways().is_none())
            .filter_map(|p| Some((p.id.clone(), self.h.quest_person(&p.id)?)))
            .min_by(|a, b| super::dist(a.1, self.feet()).total_cmp(&super::dist(b.1, self.feet())))
            .ok_or("no neutral buyer for spare loot")?;
        self.go(at)?;
        self.tick("trade")?;
        self.h.counter(ME, &vendor)?;
        for (from, count, _) in self.spares() {
            self.act(Intent::Trade(TradeOp::Sell {
                vendor: vendor.clone(),
                from,
                count,
            }));
            self.tick("trade")?;
        }
        Ok(())
    }

    fn train(&mut self, person: &str) -> Result<(), String> {
        self.log.pilot.as_mut().unwrap().retry_at_copper = None;
        // Requote after each payment. Future scrolls are never bought here.
        loop {
            let desk = self.h.desk(ME, person)?;
            if let Some(reason) = desk.not_yours {
                return Err(reason);
            }
            let mut selected = None;
            let pilot = self.log.pilot.as_mut().unwrap();
            for lesson in desk.lessons.into_iter().filter(|l| l.lore == Lore::Learn) {
                let decision = if let Some(reason) = lesson.not_now {
                    if lesson.price > desk.purse {
                        pilot.retry_at_copper = Some(
                            pilot
                                .retry_at_copper
                                .map_or(lesson.price, |old| old.min(lesson.price)),
                        );
                    }
                    Decision::Unavailable(reason)
                } else {
                    selected = Some(lesson.ability.clone());
                    Decision::Requested
                };
                pilot.training.offers.push(OfferRecord {
                    at_s: self.h.time_s() as u32,
                    ability: lesson.ability,
                    cost_copper: Some(lesson.price),
                    pick: None,
                    decision,
                });
                if selected.is_some() {
                    break;
                }
            }
            let Some(id) = selected else { return Ok(()) };
            self.act(Intent::Service(ServiceOp {
                person: person.to_owned(),
                offer: Offer::Train,
                ability: Some(id.clone()),
            }));
            self.tick("hall")?;
            if !self.log.pilot.as_ref().unwrap().learned.contains_key(&id) {
                return Err(format!("master did not confirm {id}"));
            }
        }
    }

    // A released caster can have full health and too little mana to
    // replace a lost pet. Recover while healing, stopping as soon as the
    // rotation offers a summon or mana is full.
    pub(super) fn recover_for_pet(&self) -> bool {
        if self.log.pilot.is_none() {
            return false;
        }
        let me = self.h.player(ME).unwrap().unit;
        let fight = self.h.fight();
        let unit = fight.unit(me);
        fight.pet_of(me).is_none()
            && !unit.engaged()
            && unit.mana_fraction_for_flow().is_some_and(|m| m < 1.)
            && unit.sheet().rotation.iter().any(|step| {
                unit.ability(&step.ability)
                    .is_some_and(|a| a.effects.summon.is_some())
            })
            && fight
                .suggested_ability_if(me, |a| a.effects.summon.is_some())
                .is_none()
    }

    pub(super) fn prepare_pet(&mut self) -> Result<(), String> {
        if self.log.pilot.is_none() {
            return Ok(());
        }
        let me = self.h.player(ME).unwrap().unit;
        let fight = self.h.fight();
        if fight.pet_of(me).is_some() || fight.unit(me).engaged() {
            return Ok(());
        }
        let Some(id) = fight
            .suggested_ability_if(me, |a| a.effects.summon.is_some())
            .map(str::to_owned)
        else {
            return Ok(());
        };
        self.act(Intent::UseAbility(id));
        self.tick("recovery")?;
        while self.h.fight().unit(me).casting() {
            self.tick("recovery")?;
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

#[test]
fn the_enchanter_returns_for_paid_lessons_then_calls_a_real_thrall() {
    use super::{OpenGround, PathBuf, QuestBook, Record, XpFrom};
    use solvane_game::host::{Books, Kit};
    use std::sync::Arc;

    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let rules = Box::leak(Box::new(Rules::load(data.clone()).unwrap()));
    let book = Arc::new(QuestBook::load(data.join("world/veridia/quests.json"), rules).unwrap());
    let mut h = Host::new(rules, OpenGround, "Cinderwick", vec![]);
    let start = [0.; 3];
    h.set_books(&Books::people_only(book.clone()));
    h.set_quest_person("tiz_flux", start);
    h.set_quest_person("old_tav", [8., 0., 0.]);
    let me = h
        .join_as("Rill", Kit::new("enchanter", "goblin", 1), start, 0.)
        .unwrap();
    assert_eq!(me, ME);
    let log = Record {
        pilot: Some(Pilot::new(rules, "enchanter")),
        town: "cinderwick".into(),
        ..Default::default()
    };
    let mut route = Route {
        h,
        log,
        start,
        book,
        sites: Default::default(),
        dial: None,
    };
    let award = |route: &mut Route, from, to| {
        let xp = (from..to).map(|level| rules.xp_to_next(level)).sum();
        route
            .h
            .grant_xp(me, xp, XpFrom::Quest { id: "test".into() });
        route.tick("waiting").unwrap();
        assert_eq!(route.level(), to);
    };
    award(&mut route, 1, 2);
    route.pilot_break(false).unwrap();
    let cost = route.log.pilot.as_ref().unwrap().retry_at_copper.unwrap();
    assert!(route.log.pilot.as_ref().unwrap().learned.is_empty());
    let offers = route.log.pilot.as_ref().unwrap().training.offers.len();
    route.pilot_break(false).unwrap();
    assert_eq!(
        offers,
        route.log.pilot.as_ref().unwrap().training.offers.len()
    );
    route.h.grant_coin(me, cost);
    route.pilot_break(false).unwrap();
    assert_eq!(route.h.inventory(me).unwrap().coin(), 0);
    assert_eq!(
        route.log.pilot.as_ref().unwrap().learned["psychic_lash"].paid_copper,
        Some(cost)
    );

    // Two new spells since the last visit. Keep the first lesson's record.
    let away = [90., 0., 0.];
    route.h.put_player(me, away, 0.);
    route.h.demo_quest(
        me,
        "teeth_of_the_comb",
        vec![(Thing::Goods(rules.trophy("beast", 1_000)), 1)],
    );
    let proceeds = route.sale_value();
    assert!(proceeds > 0);
    award(&mut route, 2, 5);
    route.pilot_break(true).unwrap();
    assert!(route.h.home_stone_rest(me) > 0.);
    assert!(super::dist(away, route.feet()) < 5.);
    assert!(route.h.player(me).unwrap().kit.untrained.is_empty());
    route.prepare_pet().unwrap();
    let pilot = route.log.pilot.as_ref().unwrap();
    assert_eq!(pilot.sale_income_copper, proceeds);
    let spent: u64 = pilot.learned.values().filter_map(|s| s.paid_copper).sum();
    assert_eq!(
        route.h.inventory(me).unwrap().coin() + spent,
        cost + proceeds
    );
    assert_eq!(pilot.home_trips.len(), 1);
    assert!(pilot.home_trips[0].returned_s.is_some());
    assert_eq!(
        pilot.training.confirmed.as_ref().unwrap().ability,
        "psychic_lash"
    );
    assert!(pilot.training.first_use_s.is_none());
    assert!(pilot.learned["summon_mirror_thrall"].first_use_s.is_some());
    let pet = route
        .h
        .fight()
        .pet_of(route.h.player(me).unwrap().unit)
        .unwrap();
    assert_eq!(route.h.fight().unit(pet).pet_kind(), Some("mirror_thrall"));
    assert!(pilot.pets.contains_key("mirror_thrall"));

    // Even at full health a replacement needs mana. This empty training
    // ground has no prey, so the hunt ends just after the recovery phase.
    let caster = route.h.player(me).unwrap().unit;
    route
        .h
        .bench_pool(caster, solvane_rules::data::Resource::Mana, 0.);
    assert!(!route.recover_for_pet());
    route.h.bench_release_pet(me);
    assert!(route.recover_for_pet());
    let began = route.h.time_s();
    assert!(route
        .hunt(&[])
        .unwrap_err()
        .starts_with("no suitable local prey"));
    assert!(route.h.time_s() > began);
    assert!(route.h.fight().pet_of(caster).is_some());
}
