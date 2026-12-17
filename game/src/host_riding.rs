//! Ownership survives logout. Riding and exertion belong to this session.
use super::{Avatar, Event, Host, Refused, TICK_HZ};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_rules::fight::{Fight, FightEvent};
use solvane_rules::world::{MountDef, MountStamina};
use solvane_rules::Rules;

pub const COB: &str = "greenhill_cob";

#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ride {
    pub mounted: bool,
    pub recovering: bool,
    pub spent: f32,
}

impl Ride {
    fn advance(&mut self, stamina: &MountStamina, running: bool, dt: f32) {
        if self.mounted && running && !self.recovering {
            self.spent = (self.spent + stamina.gallop_cost_per_s * dt).min(stamina.pool);
            self.recovering = self.spent >= stamina.pool;
        } else {
            self.spent = (self.spent - stamina.trot_regain_per_s * dt).max(0.0);
            self.recovering &= self.spent > 0.0;
        }
    }
}

fn horse(rules: &Rules) -> Option<&MountDef> {
    rules
        .world
        .mounts
        .list
        .iter()
        .find(|m| m.id == COB && m.get == "vendor")
}

fn eligible(p: &Avatar, rules: &Rules) -> bool {
    p.kit.gm
        || (p.kit.mount.as_deref() == Some(COB) && p.kit.level >= rules.world.mounts.from_level)
}

pub(super) fn multiplier(rules: &Rules, fight: &Fight, p: &Avatar) -> f32 {
    if p.ride.mounted {
        if let Some(h) = horse(rules) {
            let gain = if p.ride.recovering {
                rules.world.mounts.stamina.trot_mult
            } else {
                1.0
            };
            return fight.riding_multiplier(p.unit, h.speed * gain);
        }
    }
    fight.speed(p.unit) / fight.unit(p.unit).sheet().move_speed.max(0.1)
}

impl Host {
    /// A preview and a purchase resolve the same standing-adjusted price.
    pub fn horse_offer(
        &self,
        who: PlayerId,
        counter: &super::trade::Counter,
    ) -> Option<(&MountDef, u64)> {
        let p = self.player(who)?;
        if counter.trade != "provisioner" || p.kit.mount.is_some() {
            return None;
        }
        let price = self.rules.price("horse", p.kit.level).ok()?;
        Some((
            horse(self.rules)?,
            self.rules.buy_price(price, 1, counter.m),
        ))
    }

    pub(super) fn toggle_ride(&mut self, who: PlayerId) {
        let p = self.players.get_mut(&who).unwrap();
        if p.ride.mounted {
            p.ride.mounted = false;
            return;
        }
        let u = self.fight.unit(p.unit);
        let why = if !u.alive() {
            Refused::Dead
        } else if !eligible(p, self.rules) || horse(self.rules).is_none() {
            Refused::NoHorse
        } else if !p.grounded
            || p.swim.swimming
            || p.climb.holding()
            || (p.sheltered && !self.rules.world.mounts.indoors)
        {
            Refused::RideOutside
        } else if u.engaged()
            || u.casting()
            || u.meditating()
            || u.auto_attacking()
            || !self.fight.can_follow(p.unit)
        {
            Refused::RidingBusy
        } else {
            p.ride.mounted = true;
            return;
        };
        self.emit(Event::Refused { who, why });
    }

    pub(super) fn riding_tick(&mut self) {
        for p in self.players.values_mut() {
            if !p.ride.mounted && p.ride.spent == 0.0 {
                continue;
            }
            let u = self.fight.unit(p.unit);
            p.ride.mounted &=
                eligible(p, self.rules) && u.alive() && !u.meditating() && !u.auto_attacking();
            p.ride.advance(
                &self.rules.world.mounts.stamina,
                !p.walk && p.speed_mps > self.speeds.walk_mps,
                1.0 / TICK_HZ,
            );
        }
    }

    pub(super) fn riding_event(&mut self, event: &FightEvent) {
        let FightEvent::Hit { target, amount, .. } = *event else {
            return;
        };
        if amount <= 0.0 {
            return;
        }
        let Some(p) = self
            .players
            .values_mut()
            .find(|p| p.unit == target && p.ride.mounted)
        else {
            return;
        };
        if let Some(h) = horse(self.rules) {
            if self.fight.thrown_from_mount(target, h.daze_resist) {
                p.ride.mounted = false;
            }
        }
    }
}
