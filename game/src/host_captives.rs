//! Prisoners (`captives` in an encounters file, docs/dungeons/captives.md): a camp that works
//! where its guards want it, fights nobody and cannot be hurt (`Fight::foes`). When everybody
//! of the camps that guard it is dead, it runs along its way out and is gone at the end. The
//! nearest pair of the crew that hears it comes to look.
//!
//! Nothing of this is saved: whoever's guards are dead is away, and back when they are.

use super::crew::CrewWord;
use super::patrol::PatrolWalk;
use super::{Host, UnitId, TICK_HZ};
use crate::encounters::captives::CaptivePart;
use solvane_base::flat;
use solvane_rules::world_rules::LifeAct;

/// How often they look round for their guards (ticks): twice a second.
const LOOKS: u64 = TICK_HZ as u64 / 2;
/// How many times their walking pace they run.
const RUNS: f32 = 2.3;
/// This near its place (m) one is at work.
const AT_WORK_M: f32 = 0.6;

impl Host {
    /// Somebody else's prisoner.
    pub fn is_captive(&self, unit: UnitId) -> bool {
        self.fight.captive(unit)
    }

    fn captive_part(&self, camp: usize) -> Option<&CaptivePart> {
        self.camps.get(camp)?.captive.as_ref()
    }

    /// Whether these prisoners are free already: they are not there when somebody comes back.
    pub(super) fn captives_away(&self, camp: usize) -> bool {
        self.captive_part(camp).is_some_and(|p| self.guards_dead(p))
    }

    /// Everybody who guards them was killed, and is not back yet.
    fn guards_dead(&self, part: &CaptivePart) -> bool {
        part.guards.iter().filter_map(|id| self.camp_ids.get(id)).all(|c| {
            let up = |slot: usize| {
                let units = self.camp_mobs.get(c).into_iter().flatten();
                match units.map(|u| &self.mobs[u]).find(|m| m.variant == slot) {
                    Some(m) => self.dozing.contains(&m.unit) || self.fight.unit(m.unit).alive(),
                    None => self.crew_slot_out(*c, slot) && !self.dead_timers.contains_key(&(self.camps[*c].id.clone(), slot)),
                }
            };
            !(0..self.camps[*c].mobs.len()).any(up)
        })
    }

    /// They are at their work again, before the camp comes into the world.
    pub(super) fn captives_wake(&mut self, camp: usize) {
        let Some(part) = self.captive_part(camp).cloned() else { return };
        self.freed.remove(&camp);
        let Some(walk) = self.patrols.get_mut(&camp) else { return };
        walk.stand(part.way[0]);
        walk.yaw_deg = part.yaw_deg;
    }

    /// The camp is on the floor now, and so is its way out.
    pub(super) fn captives_installed(&mut self, camp: usize) {
        let route = self.patrols.get(&camp).map(|p| p.route.clone());
        if let (Some(part), Some(way)) = (self.camps[camp].captive.as_mut(), route) {
            part.way = way;
        }
    }

    pub(super) fn captive_tick(&mut self) {
        let gangs: Vec<usize> = self.awake_camps.iter().copied().filter(|c| self.camps[*c].captive.is_some()).collect();
        for camp in gangs {
            if !self.freed.contains(&camp) {
                self.captives_work(camp);
            }
            if self.tick.is_multiple_of(LOOKS) {
                self.captives_look(camp);
            }
        }
    }

    fn captives_work(&mut self, camp: usize) {
        for u in self.camp_mobs.get(&camp).into_iter().flatten() {
            if let Some(m) = self.mobs.get_mut(u).filter(|m| flat::dist(m.feet, m.home) < AT_WORK_M) {
                m.act = LifeAct::Work;
            }
        }
    }

    fn captives_look(&mut self, camp: usize) {
        let units = self.camp_mobs.get(&camp).cloned().unwrap_or_default();
        let (Some(first), Some(part)) = (units.first().copied(), self.captive_part(camp).cloned()) else { return };
        if self.freed.contains(&camp) {
            if self.patrols.get(&camp).is_some_and(PatrolWalk::arrived) {
                units.iter().for_each(|u| self.dematerialize_unit(camp, *u, false));
            }
            return;
        }
        if !self.guards_dead(&part) {
            return;
        }
        let at = part.way[0];
        let Some(walk) = self.patrols.get_mut(&camp) else { return };
        walk.set_out(part.way, RUNS, [0.0; 2]);
        self.freed.insert(camp);
        self.crew_says(first, CrewWord::BreaksLoose);
        if let Some(crew) = part.heard_by {
            self.pair_hears(&crew, at);
        }
    }

    /// The pair of `crew` that is nearest to `at` and has nothing better to do comes to look.
    fn pair_hears(&mut self, crew: &str, at: [f32; 3]) {
        let pair = |c: &usize| self.camps[*c].crew.as_ref().is_some_and(|p| p.crew == crew && p.pair.is_some());
        let mut pairs: Vec<(f32, usize)> =
            self.awake_camps.iter().filter(|c| pair(c)).filter_map(|c| Some((super::sleep::camp_dist(self.patrols.get(c)?.at, at, true), *c))).collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, camp)) = pairs.into_iter().find(|(_, c)| self.send_crew_pair(*c, at)) {
            if let Some(unit) = self.camp_mobs.get(&camp).and_then(|u| u.first()).copied() {
                self.crew_says(unit, CrewWord::HearsThem);
            }
        }
    }
}
