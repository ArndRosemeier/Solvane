//! One who is nearly beaten breaks off and runs home, slower than anybody who follows it
//! (`ai.json` `flee`). A stun, a root or a snare stops it as it does anybody. It gets there only
//! if nobody hinders it, and then the alarm is up.
use super::{Band, CrewWord, Crews};
use crate::host::{Host, Pos, UnitId, TICK_HZ};
use solvane_base::flat;
use solvane_rules::fight::Posture;
use solvane_rules::Side;

/// This near the middle of the home (m) a shout does.
const AT_HOME_M: f32 = 8.0;
/// It opens the door of the home from this near (m).
const DOOR_M: f32 = 2.5;

pub(super) struct Runner {
    pub unit: UnitId,
    life: u32,
    way: Vec<Pos>,
}

impl Crews {
    /// Whether this mob runs home to warn its crew.
    pub(in crate::host) fn runs_home(&self, unit: UnitId) -> bool {
        self.by_id.values().any(|b| b.runner.as_ref().is_some_and(|r| r.unit == unit))
    }
}

impl Host {
    /// Who starts to run, who gives it up, and who got home: that one has warned them.
    pub(super) fn crew_runs(&mut self, band: &mut Band) -> Option<(Pos, UnitId)> {
        if band.alarm.is_some() || band.leaving.is_some() || band.crew.each_for_itself() {
            return None;
        }
        if let Some(r) = &band.runner {
            let runs = self.fight.life(r.unit) == r.life && self.fight.unit(r.unit).alive() && self.fight.unit(r.unit).engaged();
            if runs && r.way.is_empty() {
                return Some((self.mobs[&r.unit].feet, r.unit));
            }
            if !runs {
                self.fight.hold_posture(r.unit, None);
                band.runner = None;
            }
            return None;
        }
        let all: Vec<UnitId> = band.parts().flat_map(|p| self.crew_units(band, p)).collect();
        let unit = *all.iter().find(|u| self.wants_to_run(**u))?;
        let feet = self.mobs[&unit].feet;
        let near = |u: &UnitId, m: f32| flat::dist(self.mobs[u].feet, band.crew.home.at) <= m;
        // Nobody to warn: it fights on.
        if !all.iter().any(|u| *u != unit && !self.fight.unit(*u).engaged()) {
            return None;
        }
        if near(&unit, AT_HOME_M) {
            return Some((feet, unit));
        }
        self.fight.hold_posture(unit, Some(Posture::Running));
        self.routes.clear(unit);
        band.runner = Some(Runner { unit, life: self.fight.life(unit), way: band.net.way(feet, 0) });
        self.crew_says(unit, CrewWord::RunsHome);
        None
    }

    fn wants_to_run(&self, unit: UnitId) -> bool {
        let (u, m) = (self.fight.unit(unit), &self.mobs[&unit]);
        let foe = u.target().is_some_and(|t| self.fight.unit(t).side() == Side::Players);
        let family = self.rules.creature(&m.creature).ok().map(|c| c.family.as_str());
        let flees = family.and_then(|f| self.rules.ai.flee.families.get(f));
        !m.boss && foe && u.engaged() && !u.charmed() && self.fight.can_follow(unit) && flees.is_some_and(|share| u.hp() < self.fight.max_hp(unit) * share)
    }

    /// Every step of the rules: runners on along their way.
    pub(super) fn runners_tick(&mut self) {
        let share = self.rules.ai.flee.speed_mult;
        for band in self.crews.by_id.values_mut() {
            let Some(r) = &mut band.runner else { continue };
            // One who is held fast turns and fights.
            let free = self.fight.can_follow(r.unit);
            self.fight.hold_posture(r.unit, free.then_some(Posture::Running));
            let mut left = if free { self.fight.speed(r.unit) * share / TICK_HZ } else { 0.0 };
            let mut at = self.fight.unit(r.unit).pos();
            while let Some(&to) = r.way.first().filter(|_| left > 0.0) {
                let d = flat::dist(at, to);
                if d > left {
                    at = [0, 1, 2].map(|i| at[i] + (to[i] - at[i]) * left / d);
                    break;
                }
                (at, left) = (to, left - d);
                r.way.remove(0);
            }
            if free {
                let (feet, _) = self.fight.footing(at);
                self.fight.set_pos(r.unit, feet);
            }
        }
        let doors: Vec<(String, UnitId)> = (self.crews.by_id.values())
            .filter_map(|b| b.runner.as_ref().map(|r| (b, r.unit)))
            .flat_map(|(b, unit)| self.crew_doors(&b.crew.id).into_iter().map(move |(door, at)| (door, at, unit)))
            .filter(|(_, at, unit)| flat::dist(*at, self.fight.unit(*unit).pos()) < DOOR_M)
            .map(|(door, _, unit)| (door, unit))
            .collect();
        for (door, unit) in doors {
            self.swing_door(&door, solvane_rules::save::DoorStand::Open, Some(unit));
        }
    }
}
