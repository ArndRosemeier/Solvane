//! Whom one that fights pulls along: the rest of its camp, and its kin close by
//! (`ai.json` social). Who notices a player first is [`Host::notice`]'s; a call that
//! reaches a whole den is [`Host::raise_alarm`]'s.

use super::{Host, UnitId};
use solvane_base::flat;

impl Host {
    /// Each of `pulls` (mob, foe) turns on its foe, and so does everybody near who
    /// belongs to it. Those who fight already pull too.
    pub(super) fn pull_along(&mut self, mut pulls: Vec<(UnitId, UnitId)>) {
        // Mutate social aggro only here. A single underground
        // camp may span a sealed vault and the guards outside its door.
        for &unit in self.mobs.awake() {
            let m = &self.mobs[&unit];
            let u = self.fight.unit(m.unit);
            if u.alive() && u.engaged() && !m.returning && !u.charmed() && !m.lifeless() {
                if let Some(t) = u.target() {
                    pulls.push((m.unit, t));
                }
            }
        }
        let link = self.rules.ai.social.link_radius;
        let calm = link * self.rules.ai.social.pacified_link;
        let pacified = |u: UnitId| self.fight.has_tag(u, "pacified");
        let (mut out, mut called) = (vec![], vec![]);
        for (mob, who) in pulls {
            if !self.fight.unit(mob).engaged() {
                out.push((mob, who));
            }
            let me = &self.mobs[&mob];
            if me.wild.is_some() {
                // A wild animal fights alone: its kind runs (the game sees to it).
                continue;
            }
            for &other in self.mobs.awake() {
                let o = &self.mobs[&other];
                let ou = self.fight.unit(o.unit);
                if o.unit == mob
                    || !ou.alive()
                    || ou.engaged()
                    || o.returning
                    || o.gone()
                    || o.wild.is_some()
                    || ou.charmed()
                    || o.lifeless()
                    // Two bands at blows in one camp don't call each other.
                    || self.fight.foes(mob, other)
                    || self.not_its_fight(o, who)
                    // Who hangs from the roof drops for its own camp alone.
                    || (o.hangs_up() && o.camp != me.camp)
                {
                    continue;
                }
                // A veteran fights alone: no camp-wide pull either way.
                let loner = self.roaming(mob) || self.roaming(o.unit);
                let camp = o.camp == me.camp && !loner;
                if !camp && o.creature != me.creature && !(loner && o.camp == me.camp) {
                    continue;
                }
                let linked = if pacified(mob) || pacified(o.unit) {
                    // Calmed (Pacify, Harmony): only a close neighbour joins in.
                    self.fight.distance(mob, o.unit) <= calm && self.fight.sees(mob, o.unit)
                } else if me.underground || o.underground || me.seabed || o.seabed || self.at_front(me) {
                    self.fight.distance(mob, o.unit) <= link && self.fight.sees(mob, o.unit)
                } else {
                    camp || flat::dist(o.feet, me.feet) <= link
                };
                if linked && !self.gate_between(me.feet, o.feet) {
                    called.push((o.unit, who, o.camp));
                }
            }
        }
        for (mob, who) in out {
            self.fight.aggro(mob, who);
        }
        for (mob, who, camp) in called {
            if !self.crew_has_enough(camp) {
                self.fight.aggro(mob, who);
            }
        }
    }
}
