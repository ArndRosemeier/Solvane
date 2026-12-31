//! Doors that can be shut again, and the bar that can lie across them. Whether a door was ever
//! opened stays in the list that only grows; how a door with a `close` stands now is its
//! [`DoorStand`], which is saved and sent to every guest. [`Host::swing_door`] is the one way to
//! move such a door, for players and for whoever lives there.
use super::*;
use solvane_areas::dungeon::{bar_mark, blow_mark};
use solvane_rules::save::DoorStand;
use solvane_rules::UnitId;

/// Nobody may stand so near the leaf (m) when it falls shut.
const DOORWAY_M: f32 = 0.75;
/// Between two blows on a bar.
const BLOW_EVERY_S: f32 = 1.2;

impl Mechanism {
    /// What this door asks, if it can be shut again.
    pub(super) fn shutting(&self) -> Option<&DoorSpec> {
        match &self.action {
            Action::ProgressDoor { spec, .. } if spec.shuts() => Some(spec),
            _ => None,
        }
    }

    pub(super) fn can_shut(&self) -> bool {
        self.shutting().is_some()
    }

    /// Whether `feet` are on the side where the bar is laid. `false` for a door without one.
    pub(super) fn beside_bar(&self, feet: Pos) -> bool {
        let bar = self.shutting().and_then(|s| s.bar.as_ref());
        bar.zip(self.leaf()).is_some_and(|(bar, leaf)| bar.side.holds(leaf.side(feet)))
    }
}

impl Host {
    /// How the door `id` stands. `None` for what is no door that can be shut again.
    pub fn door_stand(&self, id: &str) -> Option<DoorStand> {
        let spec = self.mechanisms.by_id.get(id)?.shutting()?;
        let begins = || match &spec.bar {
            _ if self.was_opened(id) => DoorStand::Open,
            Some(bar) if bar.down => DoorStand::Barred,
            _ => DoorStand::Shut,
        };
        Some(self.mechanisms.stands.get(id).copied().unwrap_or_else(begins))
    }

    /// Whether the mark `id` was ever made in this world.
    pub(super) fn was_opened(&self, id: &str) -> bool {
        self.mechanisms.opened.iter().any(|s| s == id)
    }

    /// Whether the door `id` still has a bar to lay across it.
    pub fn has_bar(&self, id: &str) -> bool {
        let spec = self.mechanisms.by_id.get(id).and_then(|m| m.shutting());
        spec.is_some_and(|s| s.bar.is_some()) && !self.was_opened(&bar_mark(id))
    }

    /// Whether the bar of `id` can be laid while the door is shut.
    fn can_lay(&self, id: &str) -> bool {
        let bar = self.mechanisms.by_id.get(id).and_then(|m| m.shutting()).and_then(|s| s.bar.as_ref());
        bar.is_some_and(|b| !b.lay.is_empty()) && self.has_bar(id)
    }

    /// Whether the bar lies across the door `id` now.
    pub fn bar_lies(&self, id: &str) -> bool {
        self.door_stand(id) == Some(DoorStand::Barred)
    }

    /// Opens, shuts or bars the door `id` by the hand of the unit `by`, without asking whether
    /// they have a key or stand on the right side. Without a bar left, barring it only shuts it.
    /// Its words wait for the first player who opens it.
    /// `false` where it is no such door, or somebody stands in the doorway.
    pub(in crate::host) fn swing_door(&mut self, id: &str, to: DoorStand, by: Option<UnitId>) -> bool {
        let Some(from) = self.door_stand(id) else { return false };
        let to = if to == DoorStand::Barred && !self.has_bar(id) { DoorStand::Shut } else { to };
        if from == to {
            return true;
        }
        if from == DoorStand::Open && !self.doorway_clear(id) {
            return false;
        }
        self.mechanisms.stands.insert(id.to_owned(), to);
        self.mechanisms.turns += 1;
        if from == DoorStand::Open || to == DoorStand::Open {
            self.refresh_mechanisms();
        }
        let look = self.mechanisms.by_id[id].shutting().expect("asked above").look;
        self.emit(Event::DoorSwung {
            by,
            id: id.to_owned(),
            look,
            open: to == DoorStand::Open,
            barred: to == DoorStand::Barred,
        });
        true
    }

    /// The door `id` is about to open for the first time: whoever shut or barred it before that
    /// has no more say.
    pub(super) fn bar_lifted(&mut self, id: &str) {
        if self.mechanisms.stands.remove(id).is_some() {
            self.mechanisms.turns += 1;
        }
    }

    /// Whether nobody stands where the leaf of `id` falls shut.
    fn doorway_clear(&self, id: &str) -> bool {
        let Some(leaf) = self.mechanisms.by_id.get(id).and_then(|m| m.leaf()) else {
            return true;
        };
        let own = Frame::new(leaf.at, leaf.yaw);
        let stands_in = |p: Pos| {
            let [across, through] = own.to_own(p);
            across.abs() < leaf.width * 0.5 + 0.3
                && through.abs() < DOORWAY_M
                && (-1.0..leaf.height).contains(&(p[1] - leaf.at[1]))
        };
        let mobs = self.mobs.awake().iter().map(|u| &self.mobs[u]);
        !self.players.values().any(|p| stands_in(p.feet))
            && !mobs.filter(|m| !m.gone() && m.dead_since.is_none()).any(|m| stands_in(m.feet))
            && !self.pet_feet().into_iter().any(|(_, feet)| stands_in(feet))
    }

    /// `who` works the door `id`, which can be shut again and lets them do so. Whether that is all.
    pub(super) fn work_shutting(&mut self, who: PlayerId, id: &str) -> bool {
        let Some((stand, p)) = self.door_stand(id).zip(self.players.get(&who)) else {
            return false;
        };
        let (unit, beside_bar) = (p.unit, self.mechanisms.by_id[id].beside_bar(p.feet));
        match stand {
            DoorStand::Open => {
                let to = if beside_bar { DoorStand::Barred } else { DoorStand::Shut };
                if !self.swing_door(id, to, Some(unit)) {
                    self.emit(Event::Refused { who, why: Refused::DoorwayBlocked });
                }
            }
            DoorStand::Barred if !beside_bar => self.strike_bar(who, id),
            DoorStand::Shut if beside_bar && self.can_lay(id) => {
                self.swing_door(id, DoorStand::Barred, Some(unit));
            }
            // The first time it says its words.
            _ if !self.was_opened(id) => return false,
            _ => {
                self.swing_door(id, DoorStand::Open, Some(unit));
            }
        }
        true
    }

    /// One more blow on the bar of `id`. The last one breaks it and opens the door.
    fn strike_bar(&mut self, who: PlayerId, id: &str) {
        let look = {
            let Some(spec) = self.mechanisms.by_id.get(id).and_then(|m| m.shutting()) else { return };
            spec.look
        };
        if self.mechanisms.bar_struck.get(id).is_some_and(|&next| self.tick < next) {
            return;
        }
        let ready = self.tick + (BLOW_EVERY_S * crate::host::TICK_HZ) as u64;
        self.mechanisms.bar_struck.insert(id.to_owned(), ready);
        let bar = bar_mark(id);
        let struck = self.bar_blows(id) + 1;
        self.emit(Event::DoorStruck { who, id: id.into(), look });
        // Everybody in earshot knows what that is.
        let unit = self.players.get(&who).map(|p| p.unit);
        if let (Some(at), Some(unit)) = (self.mechanisms.by_id[id].leaf().map(|l| l.at), unit) {
            self.raise_alarm(at, unit);
        }
        let stands = self.mechanisms.by_id[id].shutting().and_then(|s| s.bar.as_ref()).map_or(1, |b| b.blows);
        if struck < stands {
            return self.restore_fixtures(&[blow_mark(&bar, struck)]);
        }
        self.restore_fixtures(&[bar]);
        if self.was_opened(id) {
            self.swing_door(id, DoorStand::Open, unit);
        } else {
            self.door_opens(id, Some(who));
        }
    }

    /// How often the bar of `id` was struck so far.
    pub fn bar_blows(&self, id: &str) -> u8 {
        let bar = bar_mark(id);
        (1..u8::MAX).take_while(|&n| self.was_opened(&blow_mark(&bar, n))).count() as u8
    }

    /// The prompt at a door that can be shut again. `None`: it asks what every door asks.
    pub(super) fn shutting_prompt<'a>(&self, who: PlayerId, m: &'a Mechanism) -> Option<&'a str> {
        let spec = m.shutting()?;
        let beside_bar = m.beside_bar(self.players.get(&who)?.feet);
        match self.door_stand(&m.id)? {
            DoorStand::Open => Some(&spec.close),
            DoorStand::Barred if !beside_bar => spec.bar.as_ref().map(|b| b.outside.as_str()),
            DoorStand::Shut if beside_bar && self.can_lay(&m.id) => spec.bar.as_ref().map(|b| b.lay.as_str()),
            _ => None,
        }
    }

    pub(crate) fn door_stands(&self) -> &BTreeMap<String, DoorStand> {
        &self.mechanisms.stands
    }

    /// Changes whenever a door that can be shut again moves.
    pub(crate) fn door_turns(&self) -> usize {
        self.mechanisms.turns
    }

    /// How the trap `id` of the open land stands. No walker's map knows of it, so none is made anew.
    pub(in crate::host) fn set_stand(&mut self, id: &str, to: DoorStand) {
        self.mechanisms.stands.insert(id.to_owned(), to);
        self.mechanisms.turns += 1;
    }

    /// The doors as a save or the host has them. The world can be restored before its doors
    /// are hung.
    pub(in crate::host) fn sync_door_stands(&mut self, stands: &BTreeMap<String, DoorStand>) {
        if self.mechanisms.stands != *stands {
            self.mechanisms.stands.clone_from(stands);
            self.mechanisms.turns += 1;
            self.refresh_mechanisms();
        }
    }
}

#[cfg(test)]
#[path = "host_door_stands/tests.rs"]
mod tests;
