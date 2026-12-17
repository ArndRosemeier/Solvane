//! Ownership survives logout. Riding belongs to this session.
use super::{Avatar, Event, Host, Refused};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_rules::fight::{Fight, FightEvent};
use solvane_rules::world::MountDef;
use solvane_rules::Rules;

pub const MOUNT_TICKS: u8 = 32;
pub const DISMOUNT_TICKS: u8 = 25;

pub const COB: &str = "greenhill_cob";

#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ride {
    pub mounted: bool,
    /// Host ticks left in a voluntary change. Mounted is the destination.
    #[serde(default)]
    pub(crate) remaining: u8,
}

impl Ride {
    pub fn changing(self) -> bool {
        self.remaining != 0
    }

    pub fn in_saddle(self) -> bool {
        self.mounted || self.changing()
    }

    pub(super) fn interrupt(&mut self) {
        self.mounted = false;
        self.remaining = 0;
    }

    pub(crate) fn progress(self) -> f32 {
        if self.mounted {
            1. - self.remaining as f32 / MOUNT_TICKS as f32
        } else {
            self.remaining as f32 / DISMOUNT_TICKS as f32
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
            return fight.riding_multiplier(p.unit, h.speed);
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
        if p.ride.changing() {
            return;
        }
        if p.ride.mounted {
            p.ride.interrupt();
            if p.grounded {
                p.ride.remaining = DISMOUNT_TICKS;
            }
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
            p.ride.remaining = MOUNT_TICKS;
            return;
        };
        self.emit(Event::Refused { who, why });
    }

    pub(super) fn riding_tick(&mut self) {
        for p in self.players.values_mut() {
            if !p.ride.in_saddle() {
                continue;
            }
            let u = self.fight.unit(p.unit);
            if !eligible(p, self.rules) || !u.alive() || u.meditating() || u.auto_attacking() {
                p.ride.interrupt();
            }
            p.ride.remaining = p.ride.remaining.saturating_sub(1);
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
            .find(|p| p.unit == target && p.ride.in_saddle())
        else {
            return;
        };
        if let Some(h) = horse(self.rules) {
            if self.fight.thrown_from_mount(target, h.daze_resist) {
                p.ride.interrupt();
            }
        }
    }
}
