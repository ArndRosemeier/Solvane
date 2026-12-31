//! The alarm of a den: the one way in for whatever tells its people that somebody is
//! there (a whistle, one who ran home, a tripwire, a noise).

use super::{Event, Host, Pos, UnitId};

impl Host {
    /// Something at `at` gives a visitor away, and `by` did it. A mob calls its own camp to
    /// whom it fights, and wakes the next nest that answers to that camp (`called_by`). A visitor (who trod on a tripwire, dropped a barrel) is heard by the
    /// nearest camp with somebody within `social.earshot`
    /// (a floor above or below is far off). Everybody of that camp who is up
    /// goes for the visitor. False: nobody heard, or nobody is there to be found.
    pub fn raise_alarm(&mut self, at: Pos, by: UnitId) -> bool {
        let caller = self.mobs.get(&by).map(|m| m.camp);
        let hatched = caller.is_none() && self.nests_hear(at, by);
        let Some(foe) = caller.map_or(Some(by), |_| self.fight.unit(by).target()) else {
            return false;
        };
        let hatched = hatched || caller.is_some_and(|c| self.nest_answers(c, foe)) || caller.is_some_and(|c| self.street_answers(c, foe));
        let Some(camp) = caller.or_else(|| self.camp_in_earshot(at, foe)) else {
            return hatched;
        };
        let called: Vec<UnitId> = self.called(foe).filter(|m| m.camp == camp).map(|m| m.unit).collect();
        if self.camps.get(camp).is_some_and(|c| c.crew.is_some()) {
            // The whole den knows, and decides who goes after the visitor (host_crew.rs).
            self.crew_alarmed(camp, self.fight.unit(foe).pos());
        } else {
            self.alarms.insert(camp, self.time_s() + self.rules.ai.social.alarm_s);
            self.tell_camp(camp, true);
            // A post that has a crew behind it: that one sends its pairs.
            let den = self.camps.get(camp).and_then(|c| c.warns.as_ref()).and_then(|id| self.camp_ids.get(id));
            if let Some(den) = den.copied() {
                self.crew_alarmed(den, self.fight.unit(foe).pos());
            }
        }
        for unit in &called {
            self.fight.aggro(*unit, foe);
        }
        self.emit(Event::AlarmRaised { by, at });
        hatched || !called.is_empty()
    }

    /// Something at `at` tells the camp `camp`, and nobody else, that `foe` is there: the `most` of
    /// it who are nearest within `far` go and look. Whether anybody does.
    pub(super) fn some_come(&mut self, camp: &str, at: Pos, foe: UnitId, most: usize, far: f32) -> bool {
        let Some(&camp) = self.camp_ids.get(camp) else { return false };
        let away = |m: &super::Mob| super::sleep::camp_dist(at, m.feet, true);
        let mut called: Vec<(f32, UnitId)> = (self.called(foe))
            .filter(|m| m.camp == camp && away(m) <= far)
            .map(|m| (away(m), m.unit))
            .collect();
        called.sort_by(|a, b| a.0.total_cmp(&b.0));
        called.truncate(most);
        for (_, unit) in &called {
            self.fight.aggro(*unit, foe);
        }
        !called.is_empty()
    }

    /// Whether the alarm of camp `camp` is up.
    pub fn alarm_up(&self, camp: usize) -> bool {
        self.alarms.contains_key(&camp) || self.crew_alarm_up(camp)
    }

    /// An alarm dies down after a while, but not over a fight.
    pub(super) fn alarm_tick(&mut self, now: f32) {
        if self.alarms.is_empty() {
            return;
        }
        let over: Vec<usize> = (self.alarms.iter())
            .filter(|(camp, until)| now >= **until && !self.camp_fights(**camp))
            .map(|(camp, _)| *camp)
            .collect();
        for camp in over {
            self.alarms.remove(&camp);
            self.tell_camp(camp, false);
        }
    }

    fn camp_fights(&self, camp: usize) -> bool {
        self.camp_mobs.get(&camp).is_some_and(|units| units.iter().any(|u| self.fight.unit(*u).engaged()))
    }

    /// The fight lets a rotation ask whether the alarm is up. One who comes into the world
    /// under an alarm is told by `materialize_slot`.
    fn tell_camp(&mut self, camp: usize, up: bool) {
        for unit in self.camp_mobs.get(&camp).into_iter().flatten() {
            self.fight.set_alarmed(*unit, up);
        }
    }

    /// Everybody who would come for `foe` when called.
    fn called(&self, foe: UnitId) -> impl Iterator<Item = &super::Mob> {
        self.mobs.awake().iter().map(|unit| &self.mobs[unit]).filter(move |m| {
            let u = self.fight.unit(m.unit);
            u.alive() && !u.charmed() && !m.returning && m.wild.is_none() && !m.lifeless() && self.fight.foes(m.unit, foe)
        })
    }

    fn camp_in_earshot(&self, at: Pos, foe: UnitId) -> Option<usize> {
        let far = |m: &super::Mob| super::sleep::camp_dist(at, m.feet, true);
        self.called(foe)
            .map(|m| (far(m), m.camp))
            .filter(|(d, _)| *d <= self.rules.ai.social.earshot)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, camp)| camp)
    }
}

#[cfg(test)]
mod tests {
    use crate::host::{Event, Host, OpenGround, UnitId};

    /// Two camps under the ground: one of three, 12 m apart from each other, and one alone.
    fn den() -> (Host, UnitId, Vec<UnitId>) {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
        let who = h.join("Ava", [0., 0., -30.], 0.);
        let foe = h.player(who).unwrap().unit;
        let places = [([0., 0., 0.], 0), ([12., 0., 0.], 0), ([24., 0., 0.], 0), ([0., 0., 30.], 1)];
        let units = places.map(|(at, camp)| {
            let unit = h.spawn_mob("redjaw_scout", 5, at, 180., camp, 0).unwrap();
            h.mobs.get_mut(&unit).unwrap().underground = true;
            unit
        });
        h.take_events();
        (h, foe, units.to_vec())
    }

    fn up(h: &Host, units: &[UnitId]) -> Vec<bool> {
        units.iter().map(|u| h.fight().unit(*u).engaged()).collect()
    }

    #[test]
    fn one_who_calls_brings_its_whole_camp_and_no_other() {
        let (mut h, foe, units) = den();
        assert!(!h.raise_alarm([0.; 3], units[0]), "it has met nobody to call about");
        h.fight.aggro(units[0], foe);
        h.notice();
        assert_eq!(up(&h, &units), [true, false, false, false], "too far apart to pull each other");
        assert!(h.raise_alarm([0.; 3], units[0]));
        assert_eq!(up(&h, &units), [true, true, true, false]);
        assert!(h.take_events().iter().any(|e| matches!(e.event, Event::AlarmRaised { by, .. } if by == units[0])));
    }

    #[test]
    fn a_noise_wakes_the_nearest_camp_in_earshot() {
        let (mut h, foe, units) = den();
        assert!(!h.raise_alarm([0., 0., 100.], foe), "nobody hears it");
        assert!(h.raise_alarm([0., 0., 26.], foe));
        assert_eq!(up(&h, &units), [false, false, false, true]);
        let told = |h: &Host| units.iter().map(|u| h.fight().alarmed(*u)).collect::<Vec<_>>();
        assert_eq!(told(&h), [false, false, false, true]);
        let late = h.time_s() + h.rules.ai.social.alarm_s + 1.;
        h.alarm_tick(late);
        assert!(h.alarm_up(1), "not while they fight");
        h.fight.reset(units[3]);
        h.alarm_tick(late);
        assert!(!h.alarm_up(1) && !h.fight().alarmed(units[3]));
    }
}
