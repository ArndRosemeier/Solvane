//! Camp life on the host: what the people of a camp do while nobody
//! fights them (`ai.json` → `camp_life`).
//!
//! A camp that is a place has spots made for its people (by a fire, on a
//! bed, on watch at its edge, before its totem). Each mob holds one spot at
//! a time: it picks a free one by its role's weights for day or night,
//! walks there, stays a while doing what the spot is for (sitting, eating,
//! talking, sleeping, looking about), then moves on. Its spot is its home:
//! where it walks back to after a fight and where it comes back to life.
//! What it does changes how soon it notices a player.
//!
//! The fight knows nothing of this: a mob in a fight, walking home or dead
//! is `Idle` here, and picks its life up again where it left it.

use super::{flat, Host, Mob};
use solvane_rules::world_rules::{LifeAct, SpotKind};
use solvane_rules::UnitId;

/// A place in a camp made for one of its people.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub kind: SpotKind,
    pub at: [f32; 3],
    /// The way one faces there.
    pub yaw_deg: f32,
    /// Who holds it (also while walking to it, fighting or dead).
    pub by: Option<UnitId>,
}

impl Spot {
    pub fn new(kind: SpotKind, at: [f32; 3], yaw_deg: f32) -> Self {
        Spot {
            kind,
            at,
            yaw_deg,
            by: None,
        }
    }
}

/// What a creature's model can do in a camp, and how fast its walk clip moves.
#[derive(Clone, Debug, PartialEq)]
pub struct LifeLook {
    /// Acts it has a clip for (standing and walking go without saying).
    pub can: Vec<LifeAct>,
    pub walk_mps: f32,
}

/// One mob's life in its camp.
#[derive(Clone, Debug, PartialEq)]
pub struct Life {
    /// `ai.json` camp_life role.
    pub role: String,
    pub can: Vec<LifeAct>,
    pub walk_mps: f32,
    /// The spot it holds (index into its camp's spots).
    pub spot: usize,
    /// Still on its way there.
    pub walking: bool,
    /// What it does there now.
    pub act: LifeAct,
    /// When it does the next thing, and when it moves on (host seconds).
    pub act_until: f32,
    pub leave_at: f32,
    /// Whether it chose this spot by night.
    pub night: bool,
    /// How many times it has rolled (its own dice).
    rolls: u32,
    /// Net progress, independent of how many side steps physics took.
    /// Mutate only via Host::life_tick.
    progress: Option<([f32; 3], f32)>,
    retry_at: f32,
}

impl Life {
    /// Clears transient walking state when the mob dozes with its camp.
    pub(super) fn reset_for_sleep(&mut self, now: f32) {
        self.walking = false;
        self.progress = None;
        self.retry_at = 0.0;
        self.act_until = now;
    }

    /// Prompts a fresh act on the first life tick after waking.
    pub(super) fn reset_for_wake(&mut self, now: f32) {
        self.act_until = now;
    }
}

/// Arrived: this close to the spot (m).
const ARRIVED_M: f32 = 0.2;

fn can_do(can: &[LifeAct], act: LifeAct) -> bool {
    act == LifeAct::Idle || can.contains(&act)
}

impl Host {
    /// The hour of the day (0..24), from the game's clock: camps live by it.
    pub fn set_hour(&mut self, hour: f32) {
        self.hour = hour.rem_euclid(24.0);
    }

    pub fn hour(&self) -> f32 {
        self.hour
    }

    /// The spots of camp `camp` (empty: a camp that is no place).
    pub fn camp_spots(&self, camp: usize) -> &[Spot] {
        self.camp_spots.get(camp).map_or(&[], |s| s.as_slice())
    }

    /// Settles one mob `unit` onto a free spot in `camp` by its `role` and `look`.
    pub(super) fn settle_mob_in_camp(
        &mut self,
        camp: usize,
        unit: UnitId,
        role: String,
        l: LifeLook,
    ) -> Result<(), String> {
        let id = self.camps[camp].id.clone();
        if !self.rules.ai.camp_life.roles.contains_key(&role) {
            return Err(format!(
                "camp {id}: ai.json camp_life has no role {role} ({})",
                self.mobs[&unit].creature
            ));
        }
        let now = self.time_s();
        let night = self.rules.ai.camp_life.is_night(self.hour);
        let mut life = Life {
            role,
            can: l.can,
            walk_mps: l.walk_mps,
            spot: usize::MAX,
            walking: false,
            act: LifeAct::Idle,
            act_until: now,
            leave_at: now,
            night,
            rolls: 0,
            progress: None,
            retry_at: 0.,
        };
        let Some(s) = self.pick_spot(camp, unit, &mut life, night) else {
            return Err(format!(
                "camp {id}: no free spot for {} ({}) by {}",
                self.mobs[&unit].creature,
                life.role,
                if night { "night" } else { "day" }
            ));
        };
        // It has been there a while already: everyone moves on at a
        // different time.
        let stay = self.rules.ai.camp_life.stay_s[&self.camp_spots[camp][s].kind];
        life.leave_at = now + stay[0] + (stay[1] - stay[0]) * self.life_roll(unit, &mut life);
        life.leave_at -= stay[0] * self.life_roll(unit, &mut life);
        self.camp_spots[camp][s].by = Some(unit);
        life.spot = s;
        let (at, yaw) = (
            self.camp_spots[camp][s].at,
            self.camp_spots[camp][s].yaw_deg,
        );
        self.fight.set_pos(unit, at);
        let m = self.mobs.get_mut(&unit).expect("mob exists");
        m.home = at;
        m.home_yaw = yaw;
        m.feet = at;
        m.yaw_deg = yaw;
        m.life = Some(life);
        Ok(())
    }

    /// Releases any camp spot held by `unit` in `camp` (called on dematerialize).
    pub(super) fn release_camp_spot(&mut self, camp: usize, unit: UnitId) {
        if let Some(spots) = self.camp_spots.get_mut(camp) {
            for s in spots {
                if s.by == Some(unit) {
                    s.by = None;
                }
            }
        }
    }

    /// Makes camp `camp` a place to live in: `spots` are made for its
    /// people, `look` says what each one's model can do. Every mob of the
    /// camp takes a spot (by its role, `encounters.json`) and stands there;
    /// an error names a mob the camp has no spot for.
    pub fn settle_camp(
        &mut self,
        camp: usize,
        spots: Vec<Spot>,
        look: impl Fn(&Mob) -> Result<LifeLook, String>,
    ) -> Result<(), String> {
        let Some(def) = self.camps.get(camp) else {
            return Err(format!("there is no camp {camp} to settle"));
        };
        let (id, roles): (String, Vec<String>) = (
            def.id.clone(),
            def.mobs.iter().map(|m| m.role.clone()).collect(),
        );
        if self.camp_spots.len() <= camp {
            self.camp_spots.resize(camp + 1, vec![]);
        }
        self.camp_spots[camp] = spots;
        let units: Vec<UnitId> = self
            .mobs
            .values()
            .filter(|m| m.camp == camp && m.wild.is_none())
            .map(|m| m.unit)
            .collect();
        for unit in units {
            let m = &self.mobs[&unit];
            let role = roles
                .get(m.variant)
                .ok_or_else(|| format!("camp {id}: {} is not one of its mobs", m.creature))?
                .clone();
            let l = look(m)?;
            self.settle_mob_in_camp(camp, unit, role, l)?;
        }
        Ok(())
    }

    /// Registers canonical elevated [`SpotKind::Perch`] spots for a `way == "perch"`
    /// camp (harpies, griffins, drakes) and anchors each mob to its perch.
    pub fn register_perch_spots(
        &mut self,
        camp: usize,
        perches: &[solvane_areas::pockets::PerchPoint],
    ) {
        if perches.is_empty() || camp >= self.camps.len() {
            return;
        }
        if self.camp_spots.len() <= camp {
            self.camp_spots.resize(camp + 1, vec![]);
        }
        let mut spots: Vec<Spot> = perches
            .iter()
            .map(|p| Spot::new(SpotKind::Perch, p.at, p.yaw_deg))
            .collect();
        let units: Vec<UnitId> = self
            .mobs
            .values()
            .filter(|m| m.camp == camp && m.wild.is_none())
            .map(|m| m.unit)
            .collect();
        for (i, unit) in units.into_iter().enumerate() {
            let si = i % spots.len();
            if spots[si].by.is_none() {
                spots[si].by = Some(unit);
            }
            let (at, yaw) = (spots[si].at, spots[si].yaw_deg);
            self.fight.set_pos(unit, at);
            if let Some(m) = self.mobs.get_mut(&unit) {
                m.home = at;
                m.home_yaw = yaw;
                m.feet = at;
                m.yaw_deg = yaw;
            }
        }
        self.camp_spots[camp] = spots;
    }

    /// What mob `unit` is doing (for its animation): `Idle` in a fight,
    /// walking home, dead, or with no camp life.
    pub fn mob_act(&self, unit: UnitId) -> LifeAct {
        self.mobs.get(&unit).map_or(LifeAct::Idle, |m| m.act)
    }

    /// How much sooner or later a mob notices players for what it is doing.
    pub(super) fn life_aggro_mult(&self, m: &Mob) -> f32 {
        match &m.life {
            Some(_) => self.rules.ai.camp_life.aggro_mult[&m.act],
            None => 1.0,
        }
    }

    /// A number in 0..1 from the mob's own dice (the same world plays the
    /// same way every time).
    fn life_roll(&self, unit: UnitId, life: &mut Life) -> f32 {
        life.rolls = life.rolls.wrapping_add(1);
        engine::rng::unit_of_u64(engine::rng::mix64(
            self.seed
                ^ (unit as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ (life.rolls as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F),
        ))
    }

    /// A free spot of the camp for this mob by its role's weights, other
    /// than the one it holds; `None` when the camp has no other for it.
    fn pick_spot(&self, camp: usize, unit: UnitId, life: &mut Life, night: bool) -> Option<usize> {
        let rules = self.rules;
        let cl = &rules.ai.camp_life;
        let role = &cl.roles[&life.role];
        let weights = if night { &role.night } else { &role.day };
        let spots = &self.camp_spots[camp];
        // A kind is open to it when its model can do something there and a
        // spot of that kind is free.
        let free = |kind: SpotKind| -> Vec<usize> {
            spots
                .iter()
                .enumerate()
                .filter(|(i, s)| s.kind == kind && s.by.is_none() && *i != life.spot)
                .map(|(i, _)| i)
                .collect()
        };
        let mut open: Vec<(Vec<usize>, f32)> = vec![];
        for (kind, w) in weights {
            let able = cl.acts[kind]
                .iter()
                .any(|(a, aw)| *aw > 0.0 && can_do(&life.can, *a));
            if *w <= 0.0 || !able {
                continue;
            }
            let f = free(*kind);
            if !f.is_empty() {
                open.push((f, *w));
            }
        }
        let total: f32 = open.iter().map(|o| o.1).sum();
        if total <= 0.0 {
            return None;
        }
        let mut r = self.life_roll(unit, life) * total;
        let mut chosen = &open[open.len() - 1].0;
        for (f, w) in &open {
            if r < *w {
                chosen = f;
                break;
            }
            r -= w;
        }
        // Of those, one away from the others: a camp spreads round its fire
        // (people crowding one side read as a heap, their names on top of
        // each other).
        let taken: Vec<[f32; 3]> = spots
            .iter()
            .enumerate()
            .filter(|(i, s)| s.by.is_some_and(|u| u != unit) && *i != life.spot)
            .map(|(_, s)| s.at)
            .collect();
        let room = |i: usize| {
            taken
                .iter()
                .map(|t| flat(*t, spots[i].at))
                .fold(f32::INFINITY, f32::min)
        };
        let most = chosen.iter().map(|&i| room(i)).fold(0.0, f32::max);
        let roomy: Vec<usize> = chosen
            .iter()
            .copied()
            .filter(|&i| room(i) >= most * 0.75)
            .collect();
        let i = (self.life_roll(unit, life) * roomy.len() as f32) as usize;
        Some(roomy[i.min(roomy.len() - 1)])
    }

    /// Whether someone else of the camp sits close enough to talk to.
    fn has_company(&self, camp: usize, unit: UnitId, at: [f32; 3]) -> bool {
        let cl = &self.rules.ai.camp_life;
        let Some(units) = self.camp_mobs.get(&camp) else {
            return false;
        };
        units
            .iter()
            .filter_map(|u| self.mobs.get(u))
            .any(|o| {
                o.unit != unit
                    && !o.gone
                    && o.dead_since.is_none()
                    && !o.returning
                    && !self.fight.unit(o.unit).engaged()
                    && o.life.as_ref().is_some_and(|l| {
                        !l.walking
                            && matches!(
                                self.camp_spots[camp][l.spot].kind,
                                SpotKind::Sit | SpotKind::Cook
                            )
                    })
                    && flat(o.feet, at) <= cl.company_m
            })
    }

    /// What to do next at a spot of `kind`.
    fn pick_act(&self, camp: usize, unit: UnitId, life: &mut Life, kind: SpotKind) -> LifeAct {
        let rules = self.rules;
        let cl = &rules.ai.camp_life;
        let company = self.has_company(camp, unit, self.camp_spots[camp][life.spot].at);
        let open: Vec<(LifeAct, f32)> = cl.acts[&kind]
            .iter()
            .filter(|(a, w)| {
                **w > 0.0 && can_do(&life.can, **a) && (company || !cl.company.contains(a))
            })
            .map(|(a, w)| (*a, *w))
            .collect();
        let total: f32 = open.iter().map(|o| o.1).sum();
        if total <= 0.0 {
            // Nothing its model can do here alone: it waits.
            return LifeAct::Idle;
        }
        let mut r = self.life_roll(unit, life) * total;
        for (a, w) in &open {
            if r < *w {
                return *a;
            }
            r -= w;
        }
        open[open.len() - 1].0
    }

    /// One tick of every awake camp's life. Sleeping/gone mobs do zero work.
    pub(super) fn life_tick(&mut self, now: f32) {
        let night = self.rules.ai.camp_life.is_night(self.hour);
        let units: Vec<UnitId> = self
            .awake_mobs
            .iter()
            .copied()
            .filter(|u| self.mobs.get(u).is_some_and(|m| m.life.is_some()))
            .collect();
        for unit in units {
            let m = &self.mobs[&unit];
            let camp = m.camp;
            let u = self.fight.unit(unit);
            let busy = !u.alive() || u.engaged() || u.charmed() || m.returning || m.gone;
            let mut life = m.life.clone().expect("filtered above");
            if busy {
                // Back from a fight or from the dead it stands on its
                // spot and starts afresh.
                if !u.alive() || m.gone {
                    life.walking = false;
                }
                life.progress = None;
                life.retry_at = 0.;
                life.act_until = now;
                self.put_life(unit, life, LifeAct::Idle, None);
                continue;
            }
            let rules = self.rules;
            let cl = &rules.ai.camp_life;
            let mut home = None;
            let off = flat(m.feet, m.home);
            if life.walking && off < ARRIVED_M {
                life.walking = false;
                life.act_until = now;
            } else if !life.walking && off > 2.0 * ARRIVED_M {
                // Back from a fight it stands a step off: onto its spot.
                life.walking = true;
            }
            // Static navigation cannot see every streamed tree or rock.
            // A walker circling in place must release the unreachable spot.
            let stalled = if !life.walking || now < life.retry_at {
                life.progress = None;
                false
            } else {
                let (from, since) = *life.progress.get_or_insert((m.feet, now));
                if flat(from, m.feet) >= ARRIVED_M {
                    life.progress = Some((m.feet, now));
                    false
                } else {
                    now - since >= 2.0
                }
            };
            if stalled {
                self.routes.clear(unit);
                life.progress = None;
            }
            if life.night != night {
                // Dusk or dawn: everyone moves on soon, not all at once.
                life.night = night;
                let soon = now + cl.turn_within_s * self.life_roll(unit, &mut life);
                life.leave_at = life.leave_at.min(soon);
            }
            if stalled || (!life.walking && now >= life.leave_at) {
                match self.pick_spot(camp, unit, &mut life, night) {
                    Some(s) => {
                        self.camp_spots[camp][life.spot].by = None;
                        self.camp_spots[camp][s].by = Some(unit);
                        life.spot = s;
                        life.walking = true;
                        let spot = &self.camp_spots[camp][s];
                        home = Some((spot.at, spot.yaw_deg));
                    }
                    None if stalled => {
                        // Keep the reservation but wait before trying again.
                        // Don't sit or sleep at the obstruction.
                        life.retry_at = now + 3.;
                    }
                    None => {}
                }
                let kind = self.camp_spots[camp][life.spot].kind;
                let stay = cl.stay_s[&kind];
                life.leave_at =
                    now + stay[0] + (stay[1] - stay[0]) * self.life_roll(unit, &mut life);
            }
            let act = if life.walking && now < life.retry_at {
                LifeAct::Idle
            } else if life.walking {
                LifeAct::Walk
            } else {
                if now >= life.act_until {
                    let kind = self.camp_spots[camp][life.spot].kind;
                    life.act = self.pick_act(camp, unit, &mut life, kind);
                    let s = cl.act_s[&life.act];
                    life.act_until = now + s[0] + (s[1] - s[0]) * self.life_roll(unit, &mut life);
                }
                life.act
            };
            self.put_life(unit, life, act, home);
        }
    }

    fn put_life(&mut self, unit: UnitId, life: Life, act: LifeAct, home: Option<([f32; 3], f32)>) {
        let m = self.mobs.get_mut(&unit).expect("a mob with a life");
        m.life = Some(life);
        m.act = act;
        if let Some((at, yaw)) = home {
            m.home = at;
            m.home_yaw = yaw;
        }
    }

    /// Where a mob walks to on its own account and how fast: to the spot
    /// it has chosen, at its walk.
    pub(super) fn life_walk(&self, m: &Mob) -> Option<([f32; 3], f32)> {
        let l = m.life.as_ref()?;
        (l.walking && m.act == LifeAct::Walk).then_some((m.home, l.walk_mps))
    }
}
