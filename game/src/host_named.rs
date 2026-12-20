//! Named rares (world population plan, wave 6): a named mob (a bestiary
//! `bosses` entry: its own name, level, rank and loot) shares a spot with
//! one of its camp's ordinary mobs, its *placeholder*. Only one of the two
//! is up at a time; the other is *held* (gone, with no time to come back,
//! and never saved as dead).
//!
//! - Each time the placeholder's respawn comes round, the named comes in
//!   its place at `ai.json`'s outdoor or dungeon `respawn.named` chance.
//! - A camp that wakes with its placeholder dozing rolls the same chance,
//!   once per [`WAKE_ROLL_S`] of world time (walking away and back again
//!   does not roll it anew).
//! - The named stays until it is killed; when its corpse fades the
//!   placeholder's own respawn time starts.

use super::{Event, Host};
use solvane_rules::fight::UnitId;

/// A sleeping camp that wakes rolls for its named at most once per this
/// many seconds of world time.
pub const WAKE_ROLL_S: f32 = 1800.0;

/// A number in 0..1 from `a` and `b`, the same every time.
pub(super) fn roll(a: u64, b: u64) -> f32 {
    let mut x = a
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(b.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    x ^= x >> 31;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 29;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// A stable number for camp `id` (its name in the world's plan).
pub(super) fn camp_seed(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

impl Host {
    pub(super) fn named_chance_for(&self, underground: bool) -> f32 {
        Self::named_chance_in(self.rules, underground)
    }

    pub(super) fn named_chance_in(rules: &solvane_rules::Rules, underground: bool) -> f32 {
        let named = &rules.ai.respawn.named;
        if underground {
            named.dungeon_chance
        } else {
            named.placeholder_chance
        }
    }

    fn named_chance(&self, placeholder: UnitId) -> f32 {
        self.named_chance_for(self.mobs[&placeholder].underground)
    }

    /// Makes mob `named` of camp `camp` (its index in the camp's mobs) the
    /// named rare that stands in for mob `placeholder`. At the start of the
    /// world the camp rolls which of the two is up.
    pub(super) fn pair_named(
        &mut self,
        camp: usize,
        named: usize,
        placeholder: usize,
    ) -> Result<(), String> {
        let unit_of = |slot: usize| {
            self.mobs
                .values()
                .find(|m| m.camp == camp && m.variant == slot)
                .map(|m| m.unit)
        };
        let id = self.camps[camp].id.clone();
        let (Some(n), Some(p)) = (unit_of(named), unit_of(placeholder)) else {
            return Err(format!(
                "camp {id}: named [{named}, {placeholder}] are not both its mobs"
            ));
        };
        if n == p || self.named.contains_key(&p) || self.named.values().any(|q| *q == p) {
            return Err(format!(
                "camp {id}: mob {placeholder} cannot be a placeholder twice"
            ));
        }
        self.named.insert(n, p);
        let chance = self.named_chance(p);
        let now = self.time_s();
        if roll(camp_seed(&id), 0) < chance {
            self.hold(p, now);
        } else {
            self.hold(n, now);
        }
        Ok(())
    }

    /// Whether mob `unit` is the half of a named pair that is not up.
    pub fn held(&self, unit: UnitId) -> bool {
        self.held.contains(&unit)
    }

    /// Named mobs that are up now (alive, lying dead, or waiting to wake
    /// as the active half of a sleeping camp), by name.
    pub fn named_up(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self
            .named
            .keys()
            .filter(|n| !self.held.contains(n))
            .filter_map(|n| self.mobs.get(n))
            .map(|m| m.name.as_str())
            .collect();
        let now = self.time_s();
        for (&c, spec) in &self.camp_specs {
            let Some(camp) = self.camps.get(c) else {
                continue;
            };
            for pair in &spec.named_pairs {
                if !pair.active_is_named {
                    continue;
                }
                if self
                    .dead_timers
                    .get(&(camp.id.clone(), pair.placeholder_slot))
                    .is_some_and(|&t| t > now)
                {
                    continue;
                }
                let Some(cm) = camp.mobs.get(pair.named_slot) else {
                    continue;
                };
                if let Ok(b) = self.rules.boss(&cm.creature) {
                    out.push(b.name.as_str());
                } else if let Ok(cr) = self.rules.creature(&cm.creature) {
                    out.push(cr.name.as_str());
                }
            }
        }
        out
    }

    /// Puts mob `unit` away as the half of its pair that is not up.
    fn hold(&mut self, unit: UnitId, now: f32) {
        let Some(m) = self.mobs.get_mut(&unit) else {
            return;
        };
        let was_up = !m.gone;
        m.gone = true;
        m.dead_since = Some(now);
        m.respawn_at = f32::INFINITY;
        m.returning = false;
        self.routes.clear(unit);
        self.corpses.remove(&unit);
        self.dozing.remove(&unit);
        self.fight.lay_dead(unit);
        self.held.insert(unit);
        self.sync_mob_awake(unit);
        if was_up {
            self.emit(Event::MobGone { unit });
        }
    }

    /// Saving a rare's still visible corpse and letting it fade both start
    /// the placeholder's clock. Saves from before this rule can name either.
    pub(super) fn respawn_slot(&self, unit: UnitId) -> UnitId {
        self.named.get(&unit).copied().unwrap_or(unit)
    }

    /// Put a pair on one clock when a body fades or is restored. The
    /// initial spawn may have rolled the opposite member of a saved pair.
    pub(super) fn settle_pair(&mut self, unit: UnitId) -> UnitId {
        let p = self.respawn_slot(unit);
        if let Some(n) = self.named_for(p) {
            self.hold(n, self.time_s());
            self.held.remove(&p);
        }
        p
    }

    /// Named `unit`'s corpse faded (it died at `died`).
    pub(super) fn named_gone(&mut self, unit: UnitId, died: f32) {
        let p = self.settle_pair(unit);
        let m = self.mobs.get_mut(&p).expect("named pair has a placeholder");
        m.respawn_at = died + m.respawn_wait(&self.rules.ai.respawn, self.camps.get(m.camp));
    }

    /// Mob `unit`'s time to come back has come: a placeholder may bring
    /// its named instead. Returns the one that comes back.
    pub(super) fn named_turn(&mut self, unit: UnitId) -> UnitId {
        let Some(n) = self.named_for(unit) else {
            return unit;
        };
        if !self.held.contains(&n) {
            return unit;
        }
        if roll(unit as u64, self.tick) >= self.named_chance(unit) {
            return unit;
        }
        let now = self.time_s();
        self.hold(unit, now);
        self.held.remove(&n);
        if let Some(m) = self.mobs.get_mut(&n) {
            m.respawn_at = now;
        }
        n
    }

    /// Camp `c` wakes: a placeholder dozing there may be its named today.
    pub(super) fn named_wake(&mut self, c: usize) {
        let pairs: Vec<(UnitId, UnitId)> = self
            .named
            .iter()
            .map(|(n, p)| (*n, *p))
            .filter(|(n, _)| self.mobs.get(n).is_some_and(|m| m.camp == c))
            .collect();
        let span = (self.time_s() / WAKE_ROLL_S).floor() as u64;
        let now = self.time_s();
        for (n, p) in pairs {
            if !(self.held.contains(&n) && self.dozing.contains(&p)) {
                continue;
            }
            // The first wake underground uses the initial roll. Don't give a
            // newly created sleeping camp two chances at its guardian.
            if (self.mobs[&p].underground && span == 0)
                || roll(p as u64 ^ 0x5eed, span + 1) >= self.named_chance(p)
            {
                continue;
            }
            self.hold(p, now);
            self.held.remove(&n);
            self.dozing.insert(n);
        }
    }

    /// The named that placeholder `unit` stands in for.
    fn named_for(&self, unit: UnitId) -> Option<UnitId> {
        self.named
            .iter()
            .find(|(_, p)| **p == unit)
            .map(|(n, _)| *n)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Host, OpenGround};
    use crate::encounters::Camp;
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    /// The game's rules with the named chance set to `chance`.
    fn rules(chance: f32) -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        let base = R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        });
        let mut r = base.clone();
        r.ai.respawn.named.placeholder_chance = chance;
        Box::leak(Box::new(r))
    }

    /// A wolf pack whose first wolf is Old Greymane's placeholder.
    fn pack(chance: f32) -> Host {
        let c: Camp = serde_json::from_str(
            r#"{ "id": "pack", "name": "Pack", "at": [0.0, 0.0],
                 "mobs": [ { "creature": "grey_timber_wolf", "level": 8 },
                           { "creature": "grey_timber_wolf", "level": 8, "at": [2.0, 1.0] },
                           { "creature": "old_greymane", "level": 10 } ],
                 "named": [[2, 0]] }"#,
        )
        .unwrap();
        let mut h = Host::new(rules(chance), OpenGround, "Downs", vec![]);
        h.spawn_camps(vec![c], |_, _, _| Ok(0.0)).unwrap();
        h
    }

    fn unit(h: &Host, slot: usize) -> usize {
        h.mobs().find(|m| m.variant == slot).unwrap().unit
    }

    /// Kills `u` and lets its corpse fade, with its comeback due now.
    fn kill_and_fade(h: &mut Host, u: usize) {
        let now = h.time_s();
        h.fight.lay_dead(u);
        h.mobs.get_mut(&u).unwrap().dead_since = Some(now - 1e4);
        h.tick();
    }

    fn up(h: &Host, u: usize) -> bool {
        let m = h.mob(u).unwrap();
        !m.gone && m.dead_since.is_none()
    }

    #[test]
    fn a_named_stands_in_for_its_placeholder_one_at_a_time() {
        // Never: the wolf is up and comes back as itself.
        let mut h = pack(0.0);
        let (wolf, named) = (unit(&h, 0), unit(&h, 2));
        assert!(up(&h, wolf) && h.held(named) && h.named_up().is_empty());
        kill_and_fade(&mut h, wolf);
        let due = h.mob(wolf).unwrap().respawn_at;
        assert!(due.is_finite() && h.held(named));
        h.mobs.get_mut(&wolf).unwrap().respawn_at = h.time_s();
        h.tick();
        assert!(up(&h, wolf) && h.held(named), "the wolf itself came back");

        // Always: the named is up from the start, and comes in the wolf's place.
        let mut h = pack(1.0);
        let (wolf, named) = (unit(&h, 0), unit(&h, 2));
        assert!(up(&h, named) && h.held(wolf));
        assert_eq!(h.named_up(), vec!["Old Greymane"]);
        // Killed, the named is held and the wolf's own wait starts.
        kill_and_fade(&mut h, named);
        assert!(h.held(named) && !h.held(wolf));
        assert!(h.mob(wolf).unwrap().respawn_at.is_finite());
        h.mobs.get_mut(&wolf).unwrap().respawn_at = h.time_s();
        h.tick();
        assert!(up(&h, named) && h.held(wolf), "the named came instead");
        assert_eq!(h.mob(named).unwrap().home, h.mob(wolf).unwrap().home);
    }

    #[test]
    fn dungeon_placeholder_keeps_one_clock_on_both_sides_of_corpse_fade() {
        let mut h = pack(1.);
        let (p, n) = (unit(&h, 0), unit(&h, 2));
        h.mobs.get_mut(&p).unwrap().underground = true;
        h.mobs.get_mut(&n).unwrap().underground = true;
        assert_eq!(h.named_chance(p), h.rules.ai.respawn.named.dungeon_chance);
        let wait = h.rules.ai.respawn.dungeon[&h.mobs[&p].rank];
        h.fight.lay_dead(n);
        h.mobs.get_mut(&n).unwrap().dead_since = Some(0.);
        let save = |host: &Host| {
            host.world_save(
                solvane_rules::save::WorldSave::new("test", "test", 0),
                0.,
                0,
                "test",
            )
        };
        let before = save(&h);
        assert_eq!(before.dead.len(), 1);
        assert_eq!(before.dead[0].slot, 0);
        assert_eq!(before.dead[0].respawn_in_s, wait);
        h.named_gone(n, 0.);
        let after = save(&h);
        assert_eq!(before.dead, after.dead);
        // Joining while the world initially rolled the named must lay down
        // both members, with only the placeholder's timer running.
        let mut restored = pack(1.);
        assert_eq!(restored.restore_world(&before), 1);
        assert!(restored.held(n) && !restored.held(p));
        assert!(!up(&restored, n) && !up(&restored, p));
        assert_eq!(save(&restored).dead, after.dead);
    }

    #[test]
    fn the_one_held_is_never_saved_as_dead() {
        let h = pack(1.0);
        let save = h.world_save(
            solvane_rules::save::WorldSave::new("test", "test", 0),
            0.0,
            0,
            "test",
        );
        assert!(save.dead.is_empty(), "{:?}", save.dead);
    }
}
