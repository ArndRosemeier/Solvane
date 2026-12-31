//! Whoever lives behind a door: they go through it and shut it behind them, put its bar back,
//! and one of them may have its key on the belt. Which door is whose is data (`used_by`,
//! `carried_by` of a door in `data/dungeons/*.json`).
use super::*;
use crate::host::shut::steps_into;
use crate::host::Mob;
use solvane_areas::dungeon::{fallen_key, fallen_mark};
use solvane_rules::inventory::Goods;
use solvane_rules::save::DoorStand;
use solvane_rules::UnitId;

/// So long one of them is busy with the latch before it opens (s). In a fight too: that is what
/// shutting a door in their faces gains.
const LATCH_S: f32 = 0.7;
/// Whoever let go of the latch for longer begins again (s).
const LET_GO_S: f32 = 1.0;
/// They shut it once nobody of theirs is this near (m) and still walking, for [`BEHIND_S`].
const BEHIND_M: f32 = 3.5;
const BEHIND_S: f32 = 1.2;
/// Who comes so near to the middle of an open door goes through it (m).
const THROUGH_M: f32 = 1.3;
/// Somebody inside hears a knock from so far, and lifts the bar (m).
const HEARS_M: f32 = 12.;
/// How often the open doors are looked at.
const EVERY_TICKS: u64 = 5;
/// The kind of goods a door's key is. It never comes into a bag.
const DOOR_KEY: &str = "door_key";

/// Who is at the doors just now. Nothing of it is saved: a door left open is shut by the next of
/// them who comes through.
#[derive(Default)]
pub(super) struct Hands {
    /// Who works which latch, since when and until when they last did (ticks).
    latch: BTreeMap<UnitId, (String, u64, u64)>,
    /// The open doors one of them went through, and since when nobody is on the way there.
    behind: BTreeMap<String, u64>,
    /// The shut doors somebody lives behind, with their place among all that is shut.
    owned: Vec<(usize, String)>,
}

impl Mechanism {
    fn spec(&self) -> Option<&DoorSpec> {
        match &self.action {
            Action::ProgressDoor { spec, .. } => Some(spec),
            _ => None,
        }
    }

    pub(super) fn is_key_carried(&self) -> bool {
        self.spec().is_some_and(|s| !s.carried_by.is_empty())
    }
}

impl Host {
    /// Does `m` belong to those who use the door `spec`?
    fn uses(&self, m: &Mob, spec: &DoorSpec) -> bool {
        self.camps.get(m.camp).is_some_and(|c| spec.used_by.contains(&c.id) || c.crew.as_ref().is_some_and(|p| spec.used_by.contains(&p.crew)))
    }

    /// Those who use the door `spec`, are up and stand within `far` metres of `at`.
    fn users_near<'a>(&'a self, spec: &'a DoorSpec, at: Pos, far: f32) -> impl Iterator<Item = &'a Mob> {
        self.mobs.awake().iter().map(|u| &self.mobs[u]).filter(move |m| {
            interaction_distance(m.feet, at) <= far && self.uses(m, spec) && {
                let u = self.fight.unit(m.unit);
                u.alive() && !u.charmed()
            }
        })
    }

    /// Whether `unit` gets the shut door `door` open: it is one of those who use it, and if the bar
    /// lies across it stands on that side, or somebody there hears the knock.
    fn opens_for(&self, unit: UnitId, door: &Mechanism) -> bool {
        let (Some(spec), Some(m)) = (door.shutting(), self.mobs.get(&unit)) else { return false };
        if !self.uses(m, spec) || self.fight.unit(unit).charmed() {
            return false;
        }
        self.door_stand(&door.id) != Some(DoorStand::Barred)
            || door.beside_bar(m.feet)
            || self.users_near(spec, door.leaf().expect("a door").at, HEARS_M).any(|n| door.beside_bar(n.feet))
    }

    /// The shut doors, gates and grates that a step from `a` to `b` leads into.
    fn doors_in_way(&self, a: Pos, b: Pos) -> impl Iterator<Item = &Mechanism> {
        self.mechanisms.leaves().filter(move |m| {
            let shut = matches!(m.action, Action::Grate(_)) || !self.mechanism_open(&m.id);
            let leaf = m.leaf().filter(|_| shut);
            leaf.is_some_and(|l| steps_into(&TownCover::new(vec![l.shuts()]), a, b))
        })
    }

    /// Whether `unit` gets straight from `a` to `b` as far as doors go: nothing shut lies
    /// between, or only what it opens on its way. For whoever plans ways.
    pub fn may_pass(&self, unit: UnitId, a: Pos, b: Pos) -> bool {
        !self.into_gate(a, b) || self.doors_in_way(a, b).all(|m| self.opens_for(unit, m))
    }

    /// Notes which of the shut doors, in the order of `refresh_mechanisms`, have users.
    pub(super) fn list_owned_doors(&mut self) {
        let shut = self.mechanisms.leaves().filter(|m| matches!(m.action, Action::Grate(_)) || !self.mechanism_open(&m.id)).filter(|m| m.leaf().is_some());
        let owned = shut.enumerate().filter(|(_, m)| m.spec().is_some_and(|s| !s.used_by.is_empty()));
        self.mechanisms.hands.owned = owned.map(|(i, m)| (i, m.id.clone())).collect();
    }

    /// Tells the maps of the caves which shut doors `unit` opens on its way.
    pub(in crate::host) fn show_own_doors(&mut self, unit: UnitId) {
        let hands = &self.mechanisms.hands.owned;
        let opens = |id: &str| self.mechanisms.leaves().find(|m| m.id == id).is_some_and(|m| self.opens_for(unit, m));
        let own = hands.iter().filter(|(_, id)| opens(id)).map(|(i, _)| *i).collect();
        self.routes.caves.set_own(unit, own);
    }

    /// A shut door is in the way of `unit`, which walks at `velocity`. If it is one of its own, it
    /// opens it after a moment.
    pub(in crate::host) fn knock(&mut self, unit: UnitId, feet: Pos, velocity: Pos) {
        if self.mirror {
            return;
        }
        let pace = velocity[0].hypot(velocity[2]).max(1e-3);
        let ahead = [feet[0] + velocity[0] / pace, feet[1], feet[2] + velocity[2] / pace];
        let Some(id) = self.doors_in_way(feet, ahead).find(|m| self.opens_for(unit, m)).map(|m| m.id.clone()) else {
            return;
        };
        let ticks = |s: f32| (s * crate::host::TICK_HZ) as u64;
        let now = self.tick;
        let held = self.mechanisms.hands.latch.get(&unit);
        let since = held.filter(|(door, _, last)| *door == id && now - last <= ticks(LET_GO_S)).map_or(now, |(_, since, _)| *since);
        if now - since < ticks(LATCH_S) {
            self.mechanisms.hands.latch.insert(unit, (id, since, now));
            return;
        }
        self.mechanisms.hands.latch.remove(&unit);
        self.swing_door(&id, DoorStand::Open, Some(unit));
    }

    /// The doors that stand open where those who live there went through fall shut behind them.
    pub(in crate::host) fn door_users_tick(&mut self) {
        if !self.tick.is_multiple_of(EVERY_TICKS) {
            return;
        }
        let mut shut = vec![];
        let mut behind = std::mem::take(&mut self.mechanisms.hands.behind);
        for door in self.mechanisms.leaves() {
            let id = &door.id;
            let Some(spec) = door.shutting().filter(|s| !s.used_by.is_empty()) else { continue };
            if !self.mechanism_open(id) {
                behind.remove(id);
                continue;
            }
            let at = door.leaf().expect("a door").at;
            let near: Vec<&Mob> = self.users_near(spec, at, HEARS_M).collect();
            let within = |far: f32| near.iter().filter(move |m| flat::dist(m.feet, at) <= far);
            if within(THROUGH_M).next().is_some() {
                behind.insert(id.clone(), self.tick);
                continue;
            }
            let Some(since) = behind.get_mut(id) else { continue };
            // Nobody thinks of the door in a fight, nor shuts it in the face of the next one.
            if near.iter().any(|m| self.fight.unit(m.unit).engaged()) || within(BEHIND_M).any(|m| m.speed_mps > 0.1) {
                *since = self.tick;
            } else if (self.tick - *since) as f32 >= BEHIND_S * crate::host::TICK_HZ {
                // The bar goes back where it was at the beginning, if somebody is there to lay it.
                let custom = spec.bar.as_ref().is_some_and(|b| b.down);
                let inside = near.iter().find(|m| custom && door.beside_bar(m.feet)).map(|m| m.unit);
                let by = inside.or_else(|| near.first().map(|m| m.unit));
                shut.push((id.clone(), if inside.is_some() { DoorStand::Barred } else { DoorStand::Shut }, by));
            }
        }
        self.mechanisms.hands.behind = behind;
        for (id, to, by) in shut {
            if self.swing_door(&id, to, by) {
                self.mechanisms.hands.behind.remove(&id);
            }
        }
        let now = self.tick;
        self.mechanisms.hands.latch.retain(|_, (_, _, last)| (now - *last) as f32 <= LET_GO_S * crate::host::TICK_HZ);
    }

    /// The doors the crew `id` uses, and where they are.
    pub(in crate::host) fn crew_doors(&self, id: &str) -> Vec<(String, Pos)> {
        let uses = |d: &&Mechanism| d.shutting().is_some_and(|s| s.used_by.iter().any(|u| u == id));
        self.mechanisms.leaves().filter(uses).map(|d| (d.id.clone(), d.leaf().expect("a door").at)).collect()
    }

    /// Under an alarm a crew lays the bar across each of its doors, if somebody is on that side
    /// and nobody of theirs is about to go through. When it is over it comes off again, unless
    /// the door is always barred.
    pub(in crate::host) fn crew_bars_doors(&mut self, id: &str, alarm: bool) {
        let mut moves = vec![];
        for (door, at) in self.crew_doors(id) {
            let m = &self.mechanisms.by_id[&door];
            let spec = m.shutting().expect("asked above");
            let Some(bar) = &spec.bar else { continue };
            let to = match self.door_stand(&door) {
                Some(DoorStand::Barred) if !alarm && !bar.down => DoorStand::Shut,
                Some(DoorStand::Open | DoorStand::Shut) if alarm => DoorStand::Barred,
                _ => continue,
            };
            let comes = |n: &Mob| flat::dist(n.feet, at) <= BEHIND_M && n.speed_mps > 0.1;
            let near: Vec<&Mob> = self.users_near(spec, at, HEARS_M).collect();
            let by = near.iter().find(|n| m.beside_bar(n.feet) && !self.fight.unit(n.unit).engaged());
            if let Some(by) = by.filter(|_| !near.iter().any(|n| comes(n))) {
                moves.push((door, to, by.unit));
            }
        }
        for (door, to, by) in moves {
            self.swing_door(&door, to, Some(by));
        }
    }

    /// What a shut door that is worked beside it says to whoever stands before it.
    pub(super) fn worked_beside(&self, who: PlayerId) -> Option<&str> {
        let feet = self.players.get(&who)?.feet;
        let door = self.mechanisms.leaves().find(|m| {
            m.spec().is_some_and(|s| s.handle.is_some())
                && !self.mechanism_open(&m.id)
                && m.leaf().is_some_and(|l| l.distance(feet) < crate::host::LOOT_RANGE_M)
        })?;
        door.spec().map(|s| s.shut.as_str())
    }

    /// The key that `unit` has on its belt, unless somebody has it already.
    pub(in crate::host) fn belt_key(&self, unit: UnitId) -> Option<Thing> {
        let m = self.mobs.get(&unit)?;
        let camp = &self.camps.get(m.camp)?.id;
        self.mechanisms.leaves().find_map(|door| {
            let spec = door.spec().filter(|s| s.carried_by.iter().any(|c| c.camp == *camp && c.mob == m.variant))?;
            let DoorOpens::Key { source, name } = &spec.opens else { return None };
            (!self.was_opened(source)).then(|| {
                Thing::Goods(Goods { id: source.clone(), name: name.clone(), kind: DOOR_KEY.into(), value: 0, weight: 0. })
            })
        })
    }

    /// The one who fell had a door's key: it lies there for everybody who had a hand in it.
    pub(in crate::host) fn lay_belt_key(&mut self, credit: &crate::host::items::KillCredit) {
        let Some(Thing::Goods(key)) = self.belt_key(credit.unit()) else { return };
        let owner = credit.owner();
        let others = credit.sharers().iter().copied().filter(|&w| w != owner);
        for who in std::iter::once(owner).chain(others).collect::<Vec<_>>() {
            self.put_loot(credit.unit(), who, vec![(Thing::Goods(key.clone()), 1)]);
        }
        let mark = fallen_mark(&key.id);
        self.restore_fixtures(&[mark]);
    }

    /// The bodies of a world that was closed are gone. The keys that lay on them were pocketed.
    pub(in crate::host) fn pocket_fallen_keys(&mut self) {
        let keys: Vec<String> = self.mechanisms.opened.iter().filter_map(|m| fallen_key(m)).map(str::to_owned).collect();
        self.restore_fixtures(&keys);
    }

    /// `who` takes a door's key off a body: from now on the whole party has it, and it lies nowhere
    /// else any more.
    pub(in crate::host) fn key_taken(&mut self, who: PlayerId, key: Goods) {
        let mut bare = vec![];
        for (corpse, piles) in &mut self.corpses {
            for pile in piles.iter_mut() {
                pile.things.retain(|(t, _)| !matches!(t, Thing::Goods(g) if g.kind == DOOR_KEY && g.id == key.id));
            }
            piles.retain(|c| !c.things.is_empty());
            if piles.is_empty() {
                bare.push(*corpse);
            }
        }
        for corpse in bare {
            self.corpses.remove(&corpse);
            self.emit(Event::LootEmpty { corpse });
        }
        if self.was_opened(&key.id) {
            return;
        }
        let finder = self.players.get(&who).map(|p| p.name.clone()).unwrap_or_default();
        self.mechanisms.opened.push(key.id.clone());
        self.emit(Event::ProgressKeyFound { who, finder, fixture_id: key.id, key_name: key.name, pulled: false });
        self.quest_items(who);
    }
}

/// The key of a door, if `thing` is one: it goes to the party and into no bag.
pub(in crate::host) fn door_key(thing: &Thing) -> Option<&Goods> {
    match thing {
        Thing::Goods(g) if g.kind == DOOR_KEY => Some(g),
        _ => None,
    }
}

#[cfg(test)]
#[path = "host_door_users/tests.rs"]
mod tests;
