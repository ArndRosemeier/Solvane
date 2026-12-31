//! A crew at a loss: the alarm does not end, or hardly anybody is left. What it does then is
//! its own choice (`at_loss`): hold out at home, leave, or leave with the goods. Whoever got
//! out is away like the dead and comes back with them.
use super::{Band, CrewWord, Task, Walk};
use crate::encounters::crew::AtLoss;
use crate::host::{Event, Host, UnitId};
use solvane_base::flat;
use solvane_rules::inventory::Thing;

pub(super) struct Leaving {
    /// What they took out of their chests, and who has it.
    goods: Vec<Thing>,
    carrier: Option<UnitId>,
}

impl Host {
    /// Whether this crew is at a loss now.
    pub(super) fn at_a_loss(&self, band: &Band, now: f32) -> bool {
        let ai = &self.rules.ai.crew;
        let few = || band.parts().map(|p| self.crew_units(band, p).len()).sum::<usize>() <= ai.last_few;
        band.alarm.is_some_and(|a| now - a.since > ai.at_loss_s || few())
    }

    pub(super) fn crew_at_a_loss(&mut self, band: &mut Band, now: f32) {
        if band.leaving.is_some() || band.crew.at_loss == AtLoss::Hold || !self.at_a_loss(band, now) {
            return;
        }
        let Some(first) = band.parts().flat_map(|p| self.crew_units(band, p)).next() else { return };
        let mut goods = vec![];
        if let AtLoss::Carry { goods: chests, .. } = &band.crew.at_loss {
            for id in chests {
                goods.extend(self.cache_pile(id).into_iter().flatten().map(|(_, thing)| thing.clone()));
                self.restore_fixtures(std::slice::from_ref(id));
            }
        }
        self.crew_says(first, if goods.is_empty() { CrewWord::Leaves } else { CrewWord::CarriesOff });
        band.leaving = Some(Leaving { carrier: (!goods.is_empty()).then_some(first), goods });
    }

    /// Everybody who does not fight walks out, and is gone at the end of the way.
    pub(super) fn crew_leaves(&mut self, band: &mut Band, now: f32) {
        let Some(mut leaving) = band.leaving.take() else { return };
        self.drop_goods(&mut leaving);
        let mut left = false;
        for part in band.parts().collect::<Vec<_>>() {
            let units = self.crew_units(band, part);
            let Some(camp) = self.crew_camp(band, part).filter(|_| !units.is_empty()) else { continue };
            left = true;
            if units.iter().any(|u| self.fight.unit(*u).engaged() || self.mobs[u].returning) {
                continue;
            }
            let off = part.map_or_else(|| self.patrols.contains_key(&camp), |i| band.walks[i].task == Task::Leave);
            if !off {
                self.walk_out(band, part, camp, &units);
            } else if self.patrols[&camp].arrived() {
                for u in units {
                    self.depart(u, now);
                    if leaving.carrier == Some(u) {
                        (leaving.goods, leaving.carrier) = (vec![], None);
                    }
                }
            }
        }
        if left {
            band.leaving = Some(leaving);
        } else {
            self.den_is_empty(band);
        }
    }

    fn walk_out(&mut self, band: &mut Band, part: Option<usize>, camp: usize, units: &[UnitId]) {
        if part.is_none() {
            self.gather(camp, band.crew.home.at, units);
        }
        let ends = *band.net.way_out.last().expect("a crew that leaves has a way out");
        let walk = self.patrols.get_mut(&camp).expect("a pair, or gathered above");
        let way = band.net.way(walk.at, ends);
        walk.set_out(way, self.rules.ai.crew.hurry, [0.0; 2]);
        if let Some(i) = part {
            band.walks[i] = Walk { task: Task::Leave, until: 0.0, due: f32::INFINITY };
        }
    }

    /// Whoever carried the goods fell: they lie with the body, for whoever is nearest.
    fn drop_goods(&mut self, leaving: &mut Leaving) {
        let Some(u) = leaving.carrier.filter(|u| self.mobs.get(u).is_none_or(|m| m.dead_since.is_some())) else { return };
        leaving.carrier = None;
        let goods = std::mem::take(&mut leaving.goods).into_iter().map(|t| (t, 1)).collect();
        let Some(feet) = self.mobs.get(&u).map(|m| m.feet) else { return };
        let near = self.population_players().min_by(|a, b| flat::dist(a.1.feet, feet).total_cmp(&flat::dist(b.1.feet, feet)));
        if let Some(who) = near.map(|(who, _)| who) {
            self.put_loot(u, who, goods);
        }
    }

    /// It is out of the world until its crew comes back.
    fn depart(&mut self, unit: UnitId, now: f32) {
        self.put_away(unit, now);
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.respawn_at = now + self.rules.ai.crew.absent_s;
        }
        self.emit(Event::MobGone { unit });
    }

    /// The last is gone. The next who come find things as on the first day.
    fn den_is_empty(&mut self, band: &mut Band) {
        (band.alarm, band.runner) = (None, None);
        band.uneasy_until = 0.0;
        if let Some(home) = self.crew_camp(band, None) {
            self.patrols.remove(&home);
            let homes = self.camp_specs.get(&home).map(|s| s.homes.clone()).unwrap_or_default();
            for u in self.camp_mobs.get(&home).into_iter().flatten() {
                if let Some(m) = self.mobs.get_mut(u) {
                    m.home = homes.get(m.variant).copied().unwrap_or(m.home);
                }
            }
        }
        for i in 0..band.walks.len() {
            let rest_at = band.net.points[band.net.rounds[i][0]];
            if let Some(walk) = self.crew_camp(band, Some(i)).and_then(|c| self.patrols.get_mut(&c)) {
                walk.stand(rest_at);
            }
            band.walks[i] = Walk { task: Task::Rest, until: 0.0, due: f32::INFINITY };
        }
    }
}
