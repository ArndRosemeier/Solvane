//! Accelerated first-hour route. The host owns combat, equipment, quest
//! progress, spawns and rewards. Travel is a flat, unobstructed lower bound.
//! Pass REPORT.json for six historical regional routes or REPORT.json
//! --cinderwick for the three-class pilot. --callings extends this to one
//! legal start per class, on both sides of the claim. --callings CLASS
//! repeats one pair in isolation. See docs/TESTING.md.
#[path = "first_hour/pilot.rs"]
mod pilot;
use serde::Serialize;
use solvane_areas::destinations::Starts;
use solvane_base::flat;
use solvane_game::{
    camps,
    encounters::{CreatureLooks, EncountersFile},
    gate::Land,
    host::{upgrades, Books, Event, Host, Motion, OpenGround, XpFrom, TICK_HZ},
    humanoids::HumanoidSpec,
    intent::{Intent, PlayerId},
    life_camps,
    towns::MapTowns,
    townsfolk::town_posts,
};
use solvane_rules::{
    fight::FightEvent,
    quests::{News, QuestBook, StepKind},
    save::{Body, Look, NewCharacter},
    ItemOp, UnitId,
};
use std::{collections::BTreeMap, sync::Arc};
const DT: f32 = 1. / TICK_HZ;
const ME: PlayerId = PlayerId(0);
const HOUR: u64 = 3600 * TICK_HZ as u64;
type Point = [f32; 3];
fn dist(a: Point, b: Point) -> f32 {
    flat::dist(a, b)
}

#[derive(Default, Serialize)]
struct Record {
    town: String,
    people: String,
    class: String,
    elapsed_s: u32,
    level: u32,
    levels_at_s: BTreeMap<u32, u32>,
    quest_xp: f32,
    kill_xp: f32,
    discovery_xp: f32,
    nonkill_percent: f32,
    travel_m: f32,
    travel_s: f64,
    combat_s: f64,
    recovery_s: f64,
    other_s: f64,
    waiting_for_prey_s: f64,
    kills: u32,
    deaths: u32,
    death_log: Vec<(u32, String, u32)>,
    hand_ins_s: Vec<u32>,
    upgrades: Vec<String>,
    first_gear_offer_s: Option<u32>,
    first_gear_options: Vec<String>,
    first_upgrade_s: Option<u32>,
    interrupts: u32,
    /// Time, creature and number of kills at each lost target.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    leashes: Vec<(u32, String, u32)>,
    /// Start, creature and duration for kills taking over two minutes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    long_fights: Vec<(u32, String, u32)>,
    quests: Vec<String>,
    abilities: BTreeMap<String, u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pilot: Option<pilot::Pilot>,
    problems: Vec<String>,
}
impl Record {
    fn leash(&mut self, now: u32, creature: &str) -> Result<(), String> {
        self.leashes.push((now, creature.into(), self.kills));
        if self
            .leashes
            .iter()
            .rev()
            .nth(2)
            .is_some_and(|l| l.2 == self.kills)
        {
            return Err(format!(
                "three consecutive leashes without a kill, last {creature}"
            ));
        }
        Ok(())
    }
}

// A long fight can still be productive. Healing back through the same
// interval must not keep an unwinnable encounter alive indefinitely.
struct FightProgress {
    lowest_hp: f32,
    last_gain_s: f32,
}

impl FightProgress {
    fn stalled(&mut self, now: f32, hp: f32) -> bool {
        if hp < self.lowest_hp {
            self.lowest_hp = hp;
            self.last_gain_s = now;
        }
        now - self.last_gain_s > 120.
    }
}

#[test]
fn the_timeout_counts_time_without_a_new_low_in_enemy_health() {
    let mut progress = FightProgress {
        lowest_hp: 400.,
        last_gain_s: 0.,
    };
    assert!(!progress.stalled(118., 27.));
    assert!(!progress.stalled(121., 17.));
    assert!(!progress.stalled(225., 40.));
    assert!(progress.stalled(242., 17.));
}

struct Route {
    h: Host,
    book: Arc<QuestBook>,
    sites: BTreeMap<String, Point>,
    log: Record,
    dial: Option<Point>,
    start: Point,
}
impl Route {
    fn feet(&self) -> Point {
        self.h.player(ME).unwrap().feet
    }
    fn level(&self) -> u32 {
        self.h.player(ME).unwrap().kit.level
    }
    fn act(&mut self, i: Intent) {
        self.h.apply_intent(ME, i);
    }
    fn walk(&mut self, to: Point, stop: f32) {
        let at = self.feet();
        let go = dist(at, to) > stop;
        if go {
            self.act(Intent::Face {
                yaw_deg: flat::yaw_to(at, to),
            });
        }
        self.act(Intent::Move {
            forward: if go { 1. } else { 0. },
            right: 0.,
        });
    }
    // Walk around visible packs instead of running through every patrol
    // on a direct line to the destination. Never steer away from the goal.
    fn approach(&mut self, to: Point, stop: f32) {
        let at = self.feet();
        let dx = to[0] - at[0];
        let dz = to[2] - at[2];
        let len = dx.hypot(dz);
        if len <= stop {
            self.walk(to, stop);
            return;
        }
        let (x, z) = (dx / len, dz / len);
        let mut turn = 0.;
        let mut near = 46.;
        for m in self
            .h
            .mobs()
            .filter(|m| !m.gone() && m.dead_since.is_none())
        {
            let (rx, rz) = (m.feet[0] - at[0], m.feet[2] - at[2]);
            let ahead = rx * x + rz * z;
            let side = rx * z - rz * x;
            if ahead > 0.
                && ahead < near
                && ahead < len - stop
                && side.abs() < 23.
                && dist(m.feet, to) > stop.max(13.)
            {
                near = ahead;
                turn = -side.signum() * (28. - side.abs()) / near.max(6.);
            }
        }
        let yaw_deg = flat::yaw_of([x, z]) + turn.atan().to_degrees();
        self.act(Intent::Face { yaw_deg });
        self.act(Intent::Move {
            forward: 1.,
            right: 0.,
        });
    }
    fn tick(&mut self, activity: &str) -> Result<(), String> {
        if self.h.tick_count() >= HOUR {
            return Err("time limit".into());
        }
        let at = self.feet();
        let o = self.h.move_order(ME).unwrap();
        let mut feet = o.teleport.unwrap_or(at);
        for i in [0, 2] {
            feet[i] += o.velocity[i] * DT;
        }
        self.h.report_motion(
            ME,
            Motion {
                feet,
                velocity: o.velocity,
                grounded: true,
                ..Default::default()
            },
        );
        if o.teleport.is_none() {
            self.log.travel_m += dist(at, feet);
        }
        let live: Vec<_> = self
            .h
            .mobs()
            .filter(|m| !self.h.dozing(m.unit))
            .map(|m| m.unit)
            .collect();
        for u in live {
            if let Some(o) = self.h.mob_order(u, DT) {
                let mut pos = o.teleport.unwrap_or(self.h.mob(u).unwrap().feet);
                for i in [0, 2] {
                    pos[i] += o.velocity[i] * DT;
                }
                self.h.report_mob(u, pos, false);
            }
        }
        self.h.tick();
        if let Some(pilot) = &mut self.log.pilot {
            pilot.sample(&self.h);
        }
        match activity {
            "combat" => self.log.combat_s += f64::from(DT),
            "recovery" => self.log.recovery_s += f64::from(DT),
            "waiting" => self.log.waiting_for_prey_s += f64::from(DT),
            "travel" => self.log.travel_s += f64::from(DT),
            _ => self.log.other_s += f64::from(DT),
        }
        let me = self.h.player(ME).unwrap().unit;
        for e in self.h.take_events() {
            if let Some(pilot) = &mut self.log.pilot {
                pilot.observe(&self.h, &e.event, self.log.kills > 0)?;
            }
            match e.event {
                Event::Said { who: ME, reply } if !reply.review.is_empty() => {
                    self.claim(reply)?;
                }
                Event::Fight(FightEvent::Interrupted { by, .. }) if by == me => {
                    self.log.interrupts += 1;
                }
                Event::Xp {
                    who: ME,
                    earned,
                    from,
                    ..
                } => match from {
                    XpFrom::Quest { .. } => self.log.quest_xp += earned,
                    XpFrom::Discovery { .. } => self.log.discovery_xp += earned,
                    XpFrom::Kill { .. } => {
                        self.log.kills += 1;
                        self.log.kill_xp += earned;
                    }
                },
                Event::LevelUp { who: ME, level, .. } => {
                    self.log.levels_at_s.insert(level, self.h.time_s() as u32);
                }
                Event::Quest {
                    who: ME,
                    news: News::Completed { quest, .. },
                } => {
                    self.log.hand_ins_s.push(self.h.time_s() as u32);
                    self.log.quests.push(quest);
                }
                Event::Fight(FightEvent::Used { unit, ability, .. }) if unit == me => {
                    *self.log.abilities.entry(ability).or_default() += 1
                }
                Event::Fight(FightEvent::Died { unit, killer }) if unit == me => {
                    self.log.deaths += 1;
                    self.log.death_log.push((
                        self.h.time_s() as u32,
                        self.h.unit_name(killer).into(),
                        self.level(),
                    ));
                }
                _ => {}
            }
        }
        if self.h.player(ME).unwrap().dead_since.is_some() {
            return Err(format!("died at {:.0} s", self.h.time_s()));
        }
        Ok(())
    }
    fn threat(&self) -> Option<UnitId> {
        let p = self.h.player(ME).unwrap();
        self.h
            .mobs()
            .filter(|m| {
                let u = self.h.fight().unit(m.unit);
                u.alive() && u.engaged() && u.target() == Some(p.unit) && !m.returning
            })
            .min_by(|a, b| dist(a.feet, p.feet).total_cmp(&dist(b.feet, p.feet)))
            .map(|m| m.unit)
    }
    fn go(&mut self, to: Point) -> Result<(), String> {
        while dist(self.feet(), to) > 1.5 {
            if let Some(u) = self.threat() {
                self.fight(u)?;
                continue;
            }
            self.approach(to, 1.5);
            self.tick("travel")?;
        }
        self.walk(to, 1.5);
        Ok(())
    }
    fn equip(&mut self) {
        let rules = self.h.rules();
        for loc in upgrades(rules, self.h.inventory(ME).unwrap()) {
            let inv = self.h.inventory(ME).unwrap();
            let Some(item) = inv
                .cells()
                .into_iter()
                .find(|(at, _)| *at == loc)
                .and_then(|(_, s)| s)
                .and_then(|s| s.thing.gear())
            else {
                continue;
            };
            if !inv.is_upgrade(rules, item) {
                continue;
            }
            let name = item.name.clone();
            let before = inv.clone();
            self.act(Intent::Item(ItemOp::Equip { from: loc }));
            if self.h.inventory(ME).unwrap() != &before {
                self.log
                    .first_upgrade_s
                    .get_or_insert(self.h.time_s() as u32);
                self.log.upgrades.push(name);
            }
        }
    }
    /// The class rotation holds a caster's spells back while it could run from a slowed foe. A
    /// newcomer with a crab at their feet presses what is lit.
    fn any_strike(&self, me: UnitId, foe_m: f32) -> Option<String> {
        (foe_m < 5.).then(|| {
            self.h
                .fight()
                .ability_states(me)
                .find(|(a, s)| {
                    s.usable
                        && a.target == solvane_rules::data::TargetKind::Enemy
                        && a.effects.damage.is_some()
                })
                .map(|(a, _)| a.id.clone())
        })?
    }
    fn fight(&mut self, u: UnitId) -> Result<(), String> {
        let me = self.h.player(ME).unwrap().unit;
        self.act(Intent::Target(Some(u as u32)));
        self.act(Intent::AutoAttack(true));
        let began = self.h.time_s();
        let mut progress = FightProgress {
            lowest_hp: self.h.fight().unit(u).hp(),
            last_gain_s: began,
        };
        while self.h.fight().unit(u).alive() {
            let mob = self.h.mob(u).unwrap();
            if progress.stalled(self.h.time_s(), self.h.fight().unit(u).hp()) {
                return Err(format!(
                    "120 s without progress with {} at level {} ({} m away, {:.0} hp remaining)",
                    mob.creature,
                    self.level(),
                    dist(mob.feet, self.feet()).round(),
                    self.h.fight().unit(u).hp(),
                ));
            }
            if mob.returning {
                // A leashed mob is no longer an opponent. Drop the target,
                // leave the return trip to the host and look for local prey
                // again. Keep the report honest if that search keeps failing.
                let now = self.h.time_s() as u32;
                self.log.leash(now, &mob.creature)?;
                self.act(Intent::AutoAttack(false));
                self.act(Intent::Target(None));
                self.walk(self.feet(), 0.);
                return self.tick("waiting");
            }
            let pos = mob.feet;
            let unit = self.h.fight().unit(me);
            if !unit.casting() {
                let skill = (self.h.fight().suggested_ability(me).map(str::to_owned))
                    .or_else(|| self.any_strike(me, dist(self.feet(), pos)));
                if unit.sheet().ranged_weapon {
                    let here = self.feet();
                    let home = mob.home;
                    self.act(Intent::Face {
                        yaw_deg: flat::yaw_to(here, pos),
                    });
                    let d = dist(here, pos);
                    let forward = if skill.is_some() {
                        0.
                    } else if d < 10. && dist(home, here) < 32. {
                        -1.
                    } else if d > 23. {
                        1.
                    } else {
                        0.
                    };
                    self.act(Intent::Move { forward, right: 0. });
                } else {
                    self.walk(pos, if skill.is_some() { f32::INFINITY } else { 1.8 });
                }
                if let Some(id) = skill {
                    self.act(Intent::UseAbility(id));
                }
            }
            self.tick("combat")?;
        }
        self.act(Intent::AutoAttack(false));
        self.walk(self.feet(), 0.);
        let mob = self.h.mob(u).unwrap();
        let elapsed = self.h.time_s() - began;
        if elapsed > 120. {
            self.log
                .long_fights
                .push((began as u32, mob.creature.clone(), elapsed as u32));
        }
        let at = mob.feet;
        if self.threat().is_none() {
            self.go(at)?;
            self.act(Intent::Loot {
                corpse: u as u32,
                index: None,
            });
            self.equip();
        }
        Ok(())
    }
    fn hunt(&mut self, targets: &[String]) -> Result<(), String> {
        let me = self.h.player(ME).unwrap().unit;
        self.walk(self.feet(), 0.);
        let began = self.h.time_s();
        let mut sat = false;
        while self.threat().is_none() {
            let elapsed = self.h.time_s() - began;
            let heal =
                elapsed < 45. && self.h.fight().unit(me).hp() < self.h.fight().max_hp(me) * 0.95;
            let summon = elapsed < 120. && self.recover_for_pet();
            if !heal && !summon {
                break;
            }
            if summon && !sat {
                self.act(Intent::Meditate);
                sat = true;
            }
            self.tick("recovery")?;
        }
        self.prepare_pet()?;
        let here = self.feet();
        // A sleeping camp may have no units at all. Rank the permanent slots,
        // then resolve the live unit again on each step (unit IDs are recycled).
        let mut candidate = None;
        let mut local = false;
        for (c, camp) in self.h.camps().iter().enumerate() {
            for (v, m) in camp.mobs.iter().enumerate() {
                if (!targets.is_empty() && !targets.contains(&m.creature))
                    || m.level > self.level() + 1
                    || m.level + 3 < self.level()
                {
                    continue;
                }
                let home = solvane_game::far_life::spot_slot(&self.h, c, v).0;
                if dist(self.start, home) >= 1800. {
                    continue;
                }
                local = true;
                let Some((at, _)) = self.prey(c, v) else {
                    continue;
                };
                let cost = dist(at, here)
                    + m.level.abs_diff(self.level()) as f32 * 65.
                    + (camp.mobs.len() - 1) as f32 * 320.
                    + if m.level > self.level() { 220. } else { 0. };
                let pick = (cost as u32, c, v);
                if candidate.is_none_or(|old| pick < old) {
                    candidate = Some(pick);
                }
            }
        }
        let Some((_, c, v)) = candidate else {
            if local {
                for _ in 0..TICK_HZ as usize {
                    self.tick("waiting")?;
                }
                return Ok(());
            }
            return Err(format!(
                "no suitable local prey at level {} for {}",
                self.level(),
                if targets.is_empty() {
                    "starter hunt".into()
                } else {
                    targets.join(", ")
                }
            ));
        };
        while let Some((at, unit)) = self.prey(c, v) {
            if let Some(add) = self.threat() {
                return self.fight(add);
            }
            if dist(self.feet(), at) <= 18. {
                return match unit {
                    Some(u) => self.fight(u),
                    None => Err(format!("camp {c} slot {v} did not wake in reach")),
                };
            }
            self.approach(at, 18.);
            self.tick("travel")?;
        }
        Ok(())
    }
    fn prey(&self, c: usize, v: usize) -> Option<(Point, Option<UnitId>)> {
        // A roamer can go off duty while we approach. The host keeps an
        // already awake patrol around until the last player leaves.
        if self.h.camp_slot_asleep_visible(c, v) {
            if !self.h.camps()[c].out(self.h.hour(), self.h.time_s()) {
                return None;
            }
            return Some((solvane_game::far_life::spot_slot(&self.h, c, v).0, None));
        }
        self.h
            .mobs()
            .find(|m| {
                m.camp == c
                    && m.variant == v
                    && !m.gone()
                    && !m.returning
                    && m.dead_since.is_none()
                    && !self.h.dozing(m.unit)
            })
            .map(|m| (m.feet, Some(m.unit)))
    }
    // Use the player's preview and confirmation path. Script the first upgrade.
    fn claim(&mut self, reply: solvane_rules::quests::Reply) -> Result<(), String> {
        let rules = self.h.rules();
        let inv = self.h.inventory(ME).unwrap();
        let mut choices = Vec::new();
        for id in reply.review {
            let quest = self
                .book
                .quest(&id)
                .ok_or_else(|| format!("unknown hand-in {id}"))?;
            let mut index = 0;
            if quest.equipment {
                let source = solvane_rules::LootSource::Quest {
                    class: &inv.owner.class,
                    quest,
                };
                let items = rules.loot(&source, 0).map_err(|e| e.to_string())?.items;
                if items.is_empty() {
                    return Err(format!("empty equipment offer for {id}"));
                }
                index = items
                    .iter()
                    .position(|g| inv.is_upgrade(rules, g))
                    .unwrap_or(0);
                if self.log.first_gear_offer_s.is_none() {
                    self.log.first_gear_offer_s = Some(self.h.time_s() as u32);
                    self.log.first_gear_options = items.into_iter().map(|g| g.name).collect();
                }
            }
            choices.push((id, index as u32));
        }
        self.act(Intent::Converse {
            person: reply.person,
            keyword: reply.keyword,
            choices,
        });
        Ok(())
    }
    fn talk(&mut self, person: &str, key: Option<&str>) -> Result<(), String> {
        self.go(self
            .h
            .quest_person(person)
            .ok_or_else(|| format!("missing post {person}"))?)?;
        self.act(Intent::converse(person, key.map(str::to_owned)));
        // Allow five seconds to read each reply.
        for _ in 0..(5. * TICK_HZ) as usize {
            self.tick("talk")?;
        }
        Ok(())
    }
    fn quest(&mut self, id: &str) -> Result<(), String> {
        let q = self
            .book
            .quest(id)
            .ok_or_else(|| format!("missing quest {id}"))?
            .clone();
        while self.level() < q.requires.level {
            self.hunt(&[])?;
        }
        let key = self
            .book
            .person(&q.giver)
            .unwrap()
            .topics
            .iter()
            .find(|(_, t)| t.offer.as_deref() == Some(id))
            .ok_or_else(|| format!("no offer for {id}"))?
            .0
            .clone();
        if !self
            .h
            .player(ME)
            .unwrap()
            .kit
            .quests
            .active
            .contains_key(id)
        {
            self.talk(&q.giver, Some(&key))?;
            self.act(Intent::AcceptQuest(id.into()));
        }
        let mut talks = 0;
        loop {
            let log = &self.h.player(ME).unwrap().kit.quests;
            if log.done.contains(id) {
                break;
            }
            let step = log
                .active
                .get(id)
                .ok_or_else(|| format!("could not take {id}"))?
                .step;
            if talks > q.steps.len() + 1 {
                return Err(format!("stalled at {id} step {step}"));
            }
            let Some(s) = q.steps.get(step) else {
                self.talk(q.turn_in.as_ref().unwrap_or(&q.giver), None)?;
                talks += 1;
                continue;
            };
            match s.kind {
                StepKind::Talk => {
                    self.talk(s.to.as_ref().unwrap(), s.keyword.as_deref())?;
                    talks += 1;
                    // Boro offers the crabs below his smithy there and then.
                    if id == "one_badge_two_owners" {
                        self.quest("teeth_of_the_comb")?;
                    }
                }
                StepKind::Discover => {
                    let fixture = s
                        .fixture
                        .as_deref()
                        .ok_or_else(|| format!("missing fixture for {id}"))?;
                    let at = self
                        .dial
                        .filter(|_| fixture == solvane_game::towns::TIDE_DIAL)
                        .ok_or_else(|| format!("unmapped fixture {fixture} for {id}"))?;
                    self.go(at)?;
                    self.act(Intent::Interact(fixture.into()));
                    self.tick("travel")?;
                    talks += 1;
                }
                StepKind::Explore => {
                    let place = s
                        .place
                        .as_deref()
                        .ok_or_else(|| format!("missing place for {id}"))?;
                    self.go(*self
                        .sites
                        .get(place)
                        .ok_or_else(|| format!("unmapped place {place} for {id}"))?)?;
                    self.tick("travel")?;
                    talks += 1;
                }
                StepKind::Seal => return Err(format!("{id} asks for a seal in the first hour")),
                StepKind::Collect | StepKind::Kill => self.hunt(&s.targets)?,
            }
        }
        self.equip();
        Ok(())
    }
    fn play(&mut self, line: &[&str]) -> Result<(), String> {
        while self.h.tick_count() < HOUR {
            let result = self
                .pilot_break(self.log.quests.len() >= line.len())
                .and_then(|_| {
                    if let Some(id) = line
                        .iter()
                        .find(|id| !self.log.quests.iter().any(|q| q == *id))
                    {
                        self.quest(id)
                    } else {
                        self.hunt(&[])
                    }
                });
            if self.h.player(ME).unwrap().dead_since.is_some() {
                self.act(Intent::Release);
                self.walk(self.feet(), 0.);
                self.tick("recovery")?;
            } else {
                result?;
            }
        }
        Ok(())
    }
    fn finish(mut self, line: &[&str]) -> Record {
        if let Err(reason) = self.play(line) {
            if reason != "time limit" {
                self.log.problems.push(reason);
            }
        }
        self.log.elapsed_s = self.h.time_s() as u32;
        self.log.level = self.level();
        let r = &mut self.log;
        let nonkill = r.quest_xp + r.discovery_xp;
        r.nonkill_percent = 100. * nonkill / (nonkill + r.kill_xp).max(1.);
        if r.quests.len() < line.len() {
            r.problems
                .push(format!("next quest {}", line[r.quests.len()]));
        }
        if let Some(pilot) = &mut r.pilot {
            pilot.outstanding = self
                .h
                .player(ME)
                .unwrap()
                .kit
                .untrained
                .iter()
                .cloned()
                .collect();
            pilot.finish(&mut r.problems);
        }
        if r.first_gear_offer_s.is_none() {
            r.problems.push("no equipment preview".into());
        }
        if r.level > 1 && !r.levels_at_s.contains_key(&2) {
            r.problems.push("missing first level event".into());
        }
        if r.upgrades.is_empty() {
            r.problems.push("no equipped upgrade".into());
        }
        self.log
    }
}
const fn cinderwick(claim: &'static str) -> [&'static str; 6] {
    [
        "one_badge_two_owners",
        claim,
        "teeth_of_the_comb",
        "soundings_at_salvage_beach",
        "brass_in_the_bilge",
        "the_price_of_a_kitchen",
    ]
}

const CARTEL_CLAIM: &str = "the_cartels_mark";
const CREW_CLAIM: &str = "the_crews_mark";
const CARTEL: &[&str] = &cinderwick(CARTEL_CLAIM);
const CREW: &[&str] = &cinderwick(CREW_CLAIM);
const ROUTES: &[(&str, &str, &[&str])] = &[
    ("goblin", "warrior", CARTEL),
    ("drakeborn", "wizard", &["the_third_cup", "a_third_glimmer"]),
    (
        "human",
        "paladin",
        &[
            "the_linnet_by_land",
            "linnet_customs",
            "the_lighthouse_watch",
            "broken_seal",
            "cargo_wax",
            "bell_at_dusk",
        ],
    ),
    (
        "elf",
        "magician",
        &[
            "one_bowl_short",
            "watchers_lanterns",
            "kits_way_home",
            "pine_echo",
            "whistle_cord",
            "the_answering_call",
        ],
    ),
    (
        "halfling",
        "ranger",
        &[
            "a_pie_for_twenty",
            "common_hedge",
            "a_song_for_the_stones",
            "trampled_rows",
            "harvest_twine",
            "the_last_sheaf",
        ],
    ),
    (
        "orc",
        "warrior",
        &[
            "the_full_jar",
            "jar_watch",
            "the_water_road",
            "thirst_tracks",
            "kiln_clay",
            "the_seventh_cup",
        ],
    ),
];

fn main() -> Result<(), String> {
    let data = solvane_base::repo::data();
    let mut args = std::env::args_os().skip(1);
    let usage = "usage: first_hour REPORT.json [--cinderwick|--callings [CLASS]]";
    let path = args
        .next()
        .filter(|path| !path.to_string_lossy().starts_with("--"))
        .ok_or(usage)?;
    let (pilot, all, only) = match (args.next(), args.next(), args.next()) {
        (None, None, None) => (false, false, None),
        (Some(flag), None, None) if flag == "--cinderwick" => (true, false, None),
        (Some(flag), class, None) if flag == "--callings" => (true, true, class),
        _ => return Err(usage.into()),
    };
    let rules = solvane_rules::test_rules();
    let area = solvane_game::land::game_area().map_err(|e| e.to_string())?;
    let continent = Arc::new(
        solvane_game::land::game_continent(&data, area.clone(), 8.).map_err(|e| e.to_string())?,
    );
    let towns = Arc::new(MapTowns::new(continent.clone()));
    let encounters =
        EncountersFile::load(&data.join("encounters.json")).map_err(|e| e.to_string())?;
    let land = Land::new(continent.clone(), towns.clone(), &encounters);
    let starts = Starts::load(&data, "veridia").map_err(|e| e.to_string())?;
    let starts = if pilot { starts } else { starts.regional() };
    let book = Arc::new(
        QuestBook::load(data.join("world/veridia/quests.json"), rules)
            .map_err(|e| e.to_string())?,
    );

    let mut looks =
        CreatureLooks::load(&data.join("looks/creatures.json")).map_err(|e| e.to_string())?;
    HumanoidSpec::load(&data)?.register(&mut looks);
    let ground = solvane_game::ambient::CritterLand {
        area: area.clone(),
        continent: continent.clone(),
    };
    let (plan, _) = life_camps::fixed_camps(&data, &ground, rules, &looks)?;
    let map = Arc::new(continent.map.clone());
    let mut records = vec![];
    let routes = if all {
        pilot::callings(
            rules,
            only.as_deref()
                .map(|s| s.to_str().ok_or(usage))
                .transpose()?,
        )?
    } else if pilot {
        ["warrior", "wizard", "enchanter"]
            .into_iter()
            .flat_map(|class| [("goblin", class, CARTEL), ("goblin", class, CREW)])
            .collect()
    } else {
        ROUTES.to_vec()
    };
    let authored = encounters.sources(&area.map.id);
    // Build one shared world survey. Each route owns a separate host.
    let run = |(people, class, line): (&str, &str, &[&str])| -> Result<Record, String> {
        let spot = starts.of(people).unwrap();
        let town = spot.place.as_deref().unwrap();
        let mut start = land.start(spot)?.at;
        start[1] = 0.;
        let mut h = Host::new(rules, OpenGround, area.region_name(), area.sites())
            .with_world_map(map.clone());
        let town_plan = towns.plan_of(town).unwrap();
        for (p, at) in town_posts(&town_plan.plan, &book, town, &map)? {
            let xz = at.spot;
            h.set_quest_person(&p.id, [xz[0] as f32, 0., xz[1] as f32]);
        }
        let books = Books::of(&map, book.clone(), |_, _| 0.)?;
        h.set_books(&books);
        let sites = (books.places())
            .iter()
            .map(|p| (p.id.clone(), [p.at[0], 0., p.at[1]]))
            .collect();
        // Use the real starter patrols, levels, respawns and pack sizes.
        let camps: Vec<_> = plan
            .camps
            .iter()
            .chain(&authored)
            .filter(|c| c.starter && dist([c.at[0], 0., c.at[1]], start) < 1000.)
            .cloned()
            .collect();
        let dial = towns.concord_dial().map(|[x, _, z]| [x, 0., z]);
        if let Some(at) = dial {
            h.install_tide_dial(at)?;
        }
        camps::spawn(&mut h, camps, &looks, |_, _| 0., |_, _, _| Ok(0.))?;
        let hero = rules
            .new_character(
                &NewCharacter {
                    name: "Rill".into(),
                    people: people.into(),
                    class: class.into(),
                    deity: rules.deities_of(people, class).unwrap()[0].clone(),
                    look: Look {
                        body: Body::F,
                        height_m: rules.character.races[people].height_m.iter().sum::<f32>() * 0.5,
                        face_seed: 3,
                        persona: Default::default(),
                        face: Default::default(),
                        skin_tone: 0.,
                        hair: String::new(),
                        beard: String::new(),
                        hair_colour: Some(engine::srgb::Srgb([0x5a, 0x3c, 0x26])),
                        skin_colour: None,
                        brows: String::new(),
                        complexion: String::new(),
                        eye_colour: Some(engine::srgb::Srgb([0x4a, 0x6b, 0x8a])),
                    },
                    world: "Veridia".into(),
                    seed: 11,
                },
                "first-hour",
                0,
            )
            .map_err(|e| e.to_string())?;
        h.join_saved(&hero, start, 0.)?;
        let log = Record {
            pilot: pilot.then(|| pilot::Pilot::new(rules, class)),
            class: class.into(),
            town: town.into(),
            people: people.into(),
            ..Default::default()
        };
        let result = Route {
            h,
            book: book.clone(),
            sites,
            log,
            dial,
            start,
        }
        .finish(line);
        Ok(result)
    };
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    for batch in routes.chunks(workers) {
        std::thread::scope(|scope| -> Result<(), String> {
            let jobs: Vec<_> = batch
                .iter()
                .map(|&route| scope.spawn(move || run(route)))
                .collect();
            for job in jobs {
                let result = job.join().expect("first-hour worker panicked")?;
                println!("{}", serde_json::to_string(&result).unwrap());
                records.push(result);
            }
            Ok(())
        })?;
    }
    let passed = records.iter().all(|r| r.problems.is_empty());
    let report = serde_json::json!({
        "passed": passed,
        "routes": records,
        "scope": if pilot { pilot::SCOPE } else { "Flat travel, generated starter rings, solo host, 5 s per dialogue. Scripted first upgrade or first item. Release at bind after death. No training, augments, recruitment, dungeons or Wonders." }
    });
    std::fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).map_err(|e| e.to_string())?;
    if !passed {
        return Err("incomplete routes (see report)".into());
    }
    Ok(())
}
