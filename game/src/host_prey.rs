//! Beasts that live off each other in the open land (`prey` in `data/areas/habitats`, numbers in
//! `ai.json` `prey`). Now and then, where a player can see it, one goes for its prey: another
//! camp's enemy or a wild animal. It feeds on what it brought down, and a carcass draws the
//! next beast that is about, alone. What players kill draws one too, sometimes. And now and then
//! a pack is found at its kill, with birds over it (`found`, host_birds.rs).
//!
//! One hunt and one eater at a time, and none of it under the ground, where crews that `scents`
//! do the same (host_crew/scent.rs). Whoever dies of it pays nobody, because no player had a hand
//! in it. The host alone decides; guests see the fight and `Mob::act`.

use super::crew::CrewWord;
use super::{named, Host, LifeAct, Mob, UnitId};
use solvane_base::flat;
use solvane_rules::prey::Remains;
use solvane_rules::Side;
use std::collections::BTreeMap;

type Pos = [f32; 3];

/// A meal a storey above or below is out of reach (m).
const STOREY_M: f32 = 8.0;
/// It feeds this far from the middle of the carcass (m), beside what its own body needs.
const BESIDE_M: f32 = 0.7;
/// Near enough to feed, or to be home again (m).
const THERE_M: f32 = 1.0;

#[derive(Default)]
pub(super) struct Prey {
    /// When the next hunt may begin.
    next_at: f32,
    hunt: Option<Hunt>,
    meal: Option<Meal>,
    carcasses: BTreeMap<UnitId, Carcass>,
    /// By the camp whose kill it is.
    found: BTreeMap<usize, Find>,
}

/// What a pack brought down before anybody came.
pub(super) struct Find {
    /// The camp's name, so that another one in its slot does not inherit it.
    id: String,
    pub at: Pos,
    pub yaw_deg: f32,
    pub remains: Remains,
    draws_at: f32,
}

/// What an eater is at.
#[derive(Clone, Copy, PartialEq)]
enum Food {
    Body(UnitId),
    Found(usize),
}

/// A kill is there from this far off a player on, and goes again only while nobody is this near (m).
const FIND_M: f32 = 560.0;
const FIND_STAYS_M: f32 = 160.0;
/// So far from the first home of its pack it lies (m).
const FIND_ASIDE_M: f32 = 2.6;

struct Hunt {
    hunter: UnitId,
    prey: UnitId,
    until: f32,
}

/// One on its way to a carcass, feeding, or on its way home from it.
struct Meal {
    eater: UnitId,
    of: Food,
    /// Where the carcass lies.
    at: Pos,
    stage: Stage,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Comes { until: f32 },
    Feeds { until: f32 },
    Leaves,
}

struct Carcass {
    until: f32,
    /// When it draws the next.
    draws_at: f32,
}

impl Prey {
    /// Whether `unit` is one of the two of a hunt. The leash leaves them alone: a hunt ends by itself.
    pub(super) fn hunts(&self, unit: UnitId) -> bool {
        self.hunt.as_ref().is_some_and(|h| h.hunter == unit || h.prey == unit)
    }
}

impl Host {
    pub(super) fn prey_tick(&mut self, now: f32) {
        self.meal_goes_on(now);
        self.hunt_goes_on(now);
        // The rest looks at everybody who is awake: once a second is enough.
        if !self.tick.is_multiple_of(super::TICK_HZ as u64) {
            return;
        }
        let lies = |mobs: &super::mobs::Mobs, u: &UnitId| mobs.get(u).is_some_and(|m| m.dead_since.is_some() && !m.gone());
        self.prey.carcasses.retain(|u, c| now < c.until && lies(&self.mobs, u));
        self.packs_at_their_kills(now);
        if self.prey.hunt.is_some() || self.prey.meal.is_some() {
            return;
        }
        self.carcass_draws(now);
        if self.prey.meal.is_none() && now >= self.prey.next_at {
            self.hunt_begins(now);
        }
    }

    /// The bodies that lie longer than usual.
    pub(super) fn carcasses(&self) -> impl Iterator<Item = UnitId> + '_ {
        self.prey.carcasses.keys().copied()
    }

    /// The kills that packs were found at.
    pub(super) fn finds(&self) -> impl Iterator<Item = &Find> {
        self.prey.found.values()
    }

    #[cfg(test)]
    pub(super) fn finds_by_camp(&self) -> impl Iterator<Item = (usize, Pos)> + '_ {
        self.prey.found.iter().map(|(c, f)| (*c, f.at))
    }

    /// Which packs have a kill now: the world's clock and their own names decide, so everybody
    /// finds the same and nothing is saved.
    fn packs_at_their_kills(&mut self, now: f32) {
        let found = &self.rules.ai.prey.found;
        let round = ((self.trade_day() as f32 * 24.0 + self.hour) / found.hours) as u64;
        let nearest = |at: [f32; 2]| self.players.values().map(|p| flat::dist(p.feet, at)).fold(f32::INFINITY, f32::min);
        let mut next = BTreeMap::new();
        for (c, camp) in self.camps.iter().enumerate().filter(|(_, camp)| !camp.prey.is_empty()) {
            let away = nearest(camp.at);
            let old = self.prey.found.remove(&c).filter(|f| f.id == camp.id);
            if away > FIND_M || camp.starter || camp.y.is_some() || self.patrols.contains_key(&c) {
                continue;
            }
            let has = named::roll(named::camp_seed(&camp.id) ^ 0xF00D, round) < found.chance && self.camp_out(c);
            // It neither appears nor goes before anybody's eyes.
            if old.is_some() && (has || away < FIND_STAYS_M) {
                next.extend(old.map(|f| (c, f)));
            } else if let Some(home) = self.home_of(c).filter(|_| has && away >= FIND_STAYS_M) {
                let yaw_deg = 360.0 * named::roll(named::camp_seed(&camp.id), round);
                let at = flat::ahead(home, yaw_deg, FIND_ASIDE_M);
                next.insert(c, Find { id: camp.id.clone(), at, yaw_deg, remains: found.kill_of(&camp.prey), draws_at: now });
            }
        }
        self.prey.found = next;
    }

    /// Where the first of camp `c` lives, awake or not.
    fn home_of(&self, c: usize) -> Option<Pos> {
        let planned = self.camp_specs.get(&c).and_then(|s| s.homes.first().copied());
        planned.or_else(|| self.camp_mobs.get(&c)?.first().map(|u| self.mobs[u].home))
    }

    /// Whether `unit` is on its way to a carcass, feeds, or goes home from one.
    pub(super) fn at_a_meal(&self, unit: UnitId) -> bool {
        self.prey.meal.as_ref().is_some_and(|m| m.eater == unit)
    }

    /// Where it goes for its meal and how fast.
    pub(super) fn meal_walk(&self, m: &Mob) -> Option<(Pos, f32)> {
        let meal = self.prey.meal.as_ref().filter(|meal| meal.eater == m.unit)?;
        let to = if meal.stage == Stage::Leaves { m.home } else { beside(meal.at, m) };
        Some((to, self.fight.speed(m.unit) * self.rules.ai.prey.trot))
    }

    /// It looks at what it eats.
    pub(super) fn meal_yaw(&self, m: &Mob) -> Option<f32> {
        let meal = self.prey.meal.as_ref().filter(|meal| meal.eater == m.unit && meal.stage != Stage::Leaves)?;
        Some(flat::yaw_to(m.feet, meal.at))
    }

    /// How far it notices a visitor with its head down.
    pub(super) fn meal_notice(&self, m: &Mob) -> f32 {
        let feeds = |meal: &Meal| meal.eater == m.unit && matches!(meal.stage, Stage::Feeds { .. });
        if self.prey.meal.as_ref().is_some_and(feeds) { self.rules.ai.prey.feeds_notice } else { 1.0 }
    }

    /// Somebody fell. The hunter begins its meal, and what a player killed may draw a beast.
    pub(super) fn blood_spilt(&mut self, unit: UnitId, killer: UnitId) {
        let (now, ai) = (self.time_s(), &self.rules.ai.prey);
        let lies = Carcass { until: now + ai.lies_s, draws_at: now + ai.scent_s };
        if let Some(h) = self.prey.hunt.take_if(|h| h.hunter == unit || h.prey == unit) {
            if h.prey != unit || h.hunter != killer {
                return;
            }
            // Out of the fight without the walk home of one that gave up.
            self.fight.reset(h.hunter);
            self.prey.carcasses.insert(unit, lies);
            self.sit_down_to(h.hunter, Food::Body(unit), self.mobs[&unit].feet, now);
            return;
        }
        let ours = self.fight.unit(killer).side() == Side::Players;
        let bleeds = self.mobs.get(&unit).is_some_and(|m| outdoors(m) && !m.boss)
            && self.fight.unit(unit).sheet().tags.iter().any(|t| ai.flesh.contains(t));
        if ours && bleeds && named::roll(self.seed ^ unit as u64, self.tick) < ai.kill_draws {
            self.prey.carcasses.insert(unit, lies);
        }
    }

    fn sit_down_to(&mut self, eater: UnitId, of: Food, at: Pos, now: f32) {
        let until = now + self.rules.ai.prey.lasts_s;
        self.prey.meal = Some(Meal { eater, of, at, stage: Stage::Comes { until } });
    }

    /// The next step of the meal that is on. A fight ends it.
    fn meal_goes_on(&mut self, now: f32) {
        let Some(mut meal) = self.prey.meal.take() else { return };
        let ai = &self.rules.ai.prey;
        let Some(m) = self.mobs.get(&meal.eater).filter(|m| self.at_leisure(m)) else {
            self.set_act(meal.eater, LifeAct::Idle);
            return;
        };
        let (there, home) = (flat::dist(m.feet, beside(meal.at, m)) < THERE_M, flat::dist(m.feet, m.home) < THERE_M);
        let lies = match meal.of {
            Food::Body(u) => self.prey.carcasses.contains_key(&u),
            Food::Found(c) => self.prey.found.contains_key(&c),
        };
        match meal.stage {
            Stage::Comes { .. } if there && lies => {
                meal.stage = Stage::Feeds { until: now + ai.feeds_s };
                let next = match meal.of {
                    Food::Body(u) => self.prey.carcasses.get_mut(&u).map(|c| &mut c.draws_at),
                    Food::Found(c) => self.prey.found.get_mut(&c).map(|f| &mut f.draws_at),
                };
                if let Some(next) = next {
                    *next = now + ai.feeds_s + ai.scent_s;
                }
                self.crew_says(meal.eater, CrewWord::Feeds);
            }
            Stage::Comes { until } | Stage::Feeds { until } if now >= until || !lies => meal.stage = Stage::Leaves,
            // A patrol fetches its own (host_patrol.rs).
            Stage::Leaves if home || self.patrols.contains_key(&m.camp) => return,
            _ => {}
        }
        let act = if matches!(meal.stage, Stage::Feeds { .. }) { LifeAct::Eat } else { LifeAct::Idle };
        self.set_act(meal.eater, act);
        self.prey.meal = Some(meal);
    }

    fn set_act(&mut self, unit: UnitId, act: LifeAct) {
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.act = act;
        }
    }

    /// The prey may get away, and a player may take it from the hunter.
    fn hunt_goes_on(&mut self, now: f32) {
        let Some(h) = &self.prey.hunt else { return };
        let (hunter, prey) = (h.hunter, h.prey);
        let there = |u: UnitId| self.mobs.get(&u).is_some_and(|m| !m.gone()) && self.fight.unit(u).alive();
        let robbed = self.fought(prey).into_iter().next().map(|who| self.players[&who].unit);
        let over = now >= h.until || !there(hunter) || !there(prey) || !self.fight.unit(hunter).engaged();
        if !over && robbed.is_none() && self.fought(hunter).is_empty() {
            return;
        }
        self.prey.hunt = None;
        self.fight.call_off(hunter);
        if let Some(thief) = robbed {
            self.fight.aggro(hunter, thief);
        }
    }

    /// The nearest beast that is free comes for the first carcass that has lain long enough.
    fn carcass_draws(&mut self, now: f32) {
        let ai = &self.rules.ai.prey;
        let ready = |(u, c): (&UnitId, &Carcass)| (now >= c.draws_at).then_some(*u);
        let Some(body) = self.prey.carcasses.iter().find_map(ready) else { return self.pack_feeds(now) };
        let dead = &self.mobs[&body];
        let comes = |m: &&Mob| {
            self.eats(m) && m.creature != dead.creature && !self.camps[m.camp].starter && near(m.feet, dead.feet, ai.scent_m)
        };
        let next = self.beasts().filter(comes).min_by(|a, b| flat::dist(a.feet, dead.feet).total_cmp(&flat::dist(b.feet, dead.feet)));
        let Some(eater) = next.map(|m| m.unit) else {
            // Nobody is about now. Somebody may be later.
            self.prey.carcasses.get_mut(&body).expect("found above").draws_at = now + ai.scent_s;
            return;
        };
        self.sit_down_to(eater, Food::Body(body), self.mobs[&body].feet, now);
        self.crew_says(eater, CrewWord::Scents);
    }

    /// One of the pack that was found at its kill goes on with it, where a player sees it.
    fn pack_feeds(&mut self, now: f32) {
        let away = |at: Pos| self.players.values().map(|p| flat::dist(p.feet, at)).fold(f32::INFINITY, f32::min);
        // One eats at a time in the whole world: the one who is seen.
        let ready = self.prey.found.iter().map(|(c, f)| (away(f.at), c, f)).filter(|(m, _, f)| now >= f.draws_at && *m < self.rules.ai.prey.seen_m[1]);
        let fed = ready.filter_map(|(m, c, f)| {
            let pack = self.camp_mobs.get(c)?.iter().filter_map(|u| self.mobs.get(u));
            Some((m, pack.filter(|m| self.eats(m)).map(|m| m.unit).next()?, *c, f.at))
        });
        if let Some((_, eater, c, at)) = fed.min_by(|a, b| a.0.total_cmp(&b.0)) {
            self.sit_down_to(eater, Food::Found(c), at, now);
        }
    }

    /// The first hunter with prey in reach goes for it, where somebody can see both.
    fn hunt_begins(&mut self, now: f32) {
        let ai = &self.rules.ai.prey;
        let eyes: Vec<(Pos, bool)> = self
            .players
            .values()
            .filter(|p| p.dead_since.is_none())
            .map(|p| (p.feet, self.fight.unit(p.unit).engaged()))
            .collect();
        let seen = |at: Pos| {
            let mut far = eyes.iter().map(|(p, fights)| (flat::dist(*p, at), *fights)).filter(|(d, _)| *d <= ai.seen_m[1]).peekable();
            far.peek().is_some() && far.all(|(d, fights)| !fights && d >= ai.seen_m[0])
        };
        let game: Vec<&Mob> = self.beasts().filter(|m| self.at_leisure(m) && !m.boss && m.veteran.is_none() && seen(m.feet)).collect();
        let pair = self.beasts().filter(|m| self.eats(m) && seen(m.feet)).find_map(|h| {
            let food = &self.camps[h.camp].prey;
            let fair = game.iter().filter(|p| food.contains(&p.creature) && near(p.feet, h.feet, ai.reach_m) && self.fight.sees(h.unit, p.unit));
            let prey = fair.min_by(|a, b| flat::dist(a.feet, h.feet).total_cmp(&flat::dist(b.feet, h.feet)))?;
            Some((h.unit, prey.unit))
        });
        let Some((hunter, prey)) = pair else { return };
        self.prey.next_at = now + ai.lasts_s + ai.every_s[0] + (ai.every_s[1] - ai.every_s[0]) * named::roll(self.seed, self.tick);
        self.prey.hunt = Some(Hunt { hunter, prey, until: now + ai.lasts_s });
        self.fight.set_quarry(hunter, prey, ai.might);
        self.fight.aggro(hunter, prey);
    }

    /// Everybody of the open land who is up.
    fn beasts(&self) -> impl Iterator<Item = &Mob> {
        self.mobs.awake().iter().map(|u| &self.mobs[u]).filter(|m| outdoors(m))
    }

    /// It lives, and has nothing else on its mind.
    fn at_leisure(&self, m: &Mob) -> bool {
        let u = self.fight.unit(m.unit);
        u.alive() && !u.engaged() && !u.charmed() && !m.returning && !m.gone() && !m.lifeless()
    }

    /// It hunts, and is free to.
    fn eats(&self, m: &Mob) -> bool {
        m.wild.is_none()
            && m.life.is_none()
            && self.camps.get(m.camp).is_some_and(|c| !c.prey.is_empty())
            && self.at_leisure(m)
            && !self.at_a_meal(m.unit)
            && !self.roaming(m.unit)
    }
}

fn outdoors(m: &Mob) -> bool {
    !m.underground && !m.seabed && !m.aloft
}

fn near(a: Pos, b: Pos, m: f32) -> bool {
    flat::dist(a, b) <= m && (a[1] - b[1]).abs() <= STOREY_M
}

/// Where `m` stands to feed: on its own side of the carcass.
fn beside(at: Pos, m: &Mob) -> Pos {
    let off = BESIDE_M + m.girth_m;
    if flat::dist(at, m.feet) < 0.05 { at } else { flat::ahead(at, flat::yaw_to(at, m.feet), off) }
}

#[cfg(test)]
#[path = "host_prey_tests.rs"]
mod tests;
