//! Veterans on the host (`data/veterans.json`, generator in
//! `solvane_rules::veterans`): now and then an ordinary mob of the world's
//! planned camps comes into the world as its veteran.
//!
//! - Each time it comes (the world's start, each respawn) it is a veteran at
//!   `chance`; a veteran that dies comes back as whatever the next roll says.
//! - A veteran has the Veteran rank (hit points, damage, XP, loot), a
//!   generated name, a keepsake on its body (`host_items.rs`), and a bigger
//!   body (`size`).
//! - It roams: it leaves its camp's spots and walks the camp's ring
//!   (`Camp::roam`, found on the land when the camps were planned), standing
//!   a while at each point. On its round it fights alone: its camp is not
//!   pulled with it from across the ring, nor it with its camp (only by the
//!   link radius). A veteran of a patrol walks on in its file.
//! - Only the host rolls and roams; a guest's copy takes the veteran's seed
//!   from the host (`MobNet::veteran`) and makes the same name and sheet.

use super::{Host, Mob};
use solvane_base::flat;
use solvane_rules::data::Rank;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::UnitId;

/// Arrived at a point of the ring (m).
const ARRIVED_M: f32 = 1.0;
/// Moved at least this far since the last look: not stuck (m).
const PROGRESS_M: f32 = 0.5;

/// A veteran on its round.
#[derive(Clone, Debug)]
pub struct Roam {
    /// The ring point it walks to (index into its camp's `roam`), and which
    /// way round it goes.
    pub to: usize,
    pub forward: bool,
    /// Standing at the point until then (host seconds).
    pub pause_until: Option<f32>,
    pub walk_mps: f32,
    /// Where it was and when, to see it is stuck.
    progress: Option<([f32; 3], f32)>,
    /// What it had as an ordinary mob: its camp life and its home.
    life: Option<super::Life>,
    home: [f32; 3],
    home_yaw: f32,
    rolls: u32,
}

impl Roam {
    pub(super) fn reset_for_sleep(&mut self) {
        self.progress = None;
        self.pause_until = None;
    }
}

impl Host {
    /// Stable hash key for veteran rolls: for lazy sleepy camps, derived from
    /// `(camp.id, variant)` so recycling `UnitId` slots never changes whether
    /// a slot rolls as a veteran; for eager camps, keeps `unit as u64`.
    fn veteran_key(&self, unit: UnitId) -> u64 {
        if let Some(m) = self.mobs.get(&unit) {
            if self.camp_specs.contains_key(&m.camp) {
                if let Some(camp) = self.camps.get(m.camp) {
                    return super::spawner::camp_slot_seed(&camp.id, m.variant);
                }
            }
        }
        unit as u64
    }

    /// A number in 0..1 for unit `unit`'s `n`th roll of `salt`.
    fn veteran_roll(&self, unit: UnitId, n: u64, salt: u64) -> f32 {
        let key = self.veteran_key(unit);
        engine::rng::unit_of_u64(engine::rng::mix64(
            self.seed
                ^ key.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ n.wrapping_mul(0xBF58_476D_1CE4_E5B9)
                ^ salt,
        ))
    }

    /// Whether mob `unit` may come as a veteran: an ordinary mob (no boss,
    /// no named rare or its placeholder, no wild animal) of an outdoor camp
    /// with a ring to roam, of a family and rank that has veterans.
    pub fn can_be_veteran(&self, unit: UnitId) -> bool {
        let Some(m) = self.mobs.get(&unit) else {
            return false;
        };
        let Some(camp) = self.camps.get(m.camp) else {
            return false;
        };
        let paired = self.named.contains_key(&unit)
            || self.named.values().any(|p| *p == unit)
            || self.is_lazy_named_slot(m.camp, m.variant);
        // A ring round its camp to roam, or a patrol it walks with.
        let ring = camp.roam.len() >= self.rules.veterans.roam.min_points
            || self.patrols.contains_key(&m.camp);
        let perched = camp
            .mobs
            .get(m.variant)
            .is_some_and(|cm| cm.perch_y.is_some());
        if m.boss || m.wild.is_some() || m.underground || paired || !ring || perched {
            return false;
        }
        self.rules
            .creature(&m.creature)
            .is_ok_and(|c| self.rules.has_veterans(&c.family, c.rank))
    }

    /// Puts camp `camp`'s ring on the ground (`floor` as for its mobs). A
    /// point with no ground under it is left out; a ring with too few left
    /// is none (its mobs have no veterans).
    pub(super) fn ground_roam(
        rules: &solvane_rules::Rules,
        camp: &mut crate::encounters::Camp,
        floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
    ) {
        if camp.y.is_some() || camp.patrol.is_some() {
            camp.roam.clear();
            return;
        }
        camp.roam.retain_mut(|p| match floor(p[0], p[2], None) {
            Ok(y) => {
                p[1] = y;
                true
            }
            Err(_) => false,
        });
        if camp.roam.len() < rules.veterans.roam.min_points {
            camp.roam.clear();
        }
    }

    /// Rolls every mob of camp `camp` for a veteran as the world starts.
    /// `pace` is a mob's walk (its model's), for its round.
    pub fn start_veterans(
        &mut self,
        camp: usize,
        pace: impl Fn(&Mob) -> Result<f32, String>,
    ) -> Result<(), String> {
        if self.camps[camp].roam.is_empty() && !self.patrols.contains_key(&camp) {
            return Ok(());
        }
        let mut units: Vec<UnitId> = (self.mobs.values())
            .filter(|m| m.camp == camp)
            .map(|m| m.unit)
            .collect();
        units.sort();
        for unit in units {
            let walk = pace(&self.mobs[&unit])?;
            self.walk_paces.insert(unit, walk);
            self.roll_veteran(unit, 0)?;
        }
        Ok(())
    }

    /// Mob `unit` comes into the world: a veteran by the `n`th roll's luck.
    pub(super) fn roll_veteran(&mut self, unit: UnitId, n: u64) -> Result<(), String> {
        if !self.can_be_veteran(unit) {
            return Ok(());
        }
        if self.veteran_roll(unit, n, 0x7E7E) >= self.rules.veterans.chance {
            return Ok(());
        }
        let key = self.veteran_key(unit);
        let seed = engine::rng::mix64(self.seed ^ key.rotate_left(20) ^ n.wrapping_add(1));
        self.make_veteran(unit, seed)
    }

    /// Mob `unit`'s time to come back has come: what it was ends, and it is
    /// a veteran again by a new roll.
    pub(super) fn veteran_turn(&mut self, unit: UnitId) {
        self.end_veteran(unit);
        let n = self.tick.wrapping_add(1);
        if let Err(e) = self.roll_veteran(unit, n) {
            crate::glog!("solvane: veteran {unit}: {e}");
        }
    }

    /// Makes mob `unit` the veteran of its kind with `seed`: its sheet and
    /// name, and (on the host) its round of the camp's ring.
    pub fn make_veteran(&mut self, unit: UnitId, seed: u64) -> Result<(), String> {
        let Some(m) = self.mobs.get(&unit) else {
            return Err(format!("no mob {unit}"));
        };
        let (creature, level, faction) = (m.creature.clone(), m.level, m.faction.clone());
        let difficulty = self.fight.difficulty().key();
        let (mut sheet, name) = self
            .rules
            .veteran_sheet(&creature, level, difficulty, seed)
            .map_err(|e| e.to_string())?;
        if let Some(f) = &faction {
            sheet.tags.push(format!("faction_{f}"));
        }
        self.fight.set_sheet(unit, sheet);
        let m = self.mobs.get_mut(&unit).expect("looked up above");
        m.name = name.name;
        m.rank = Rank::Veteran;
        m.veteran = Some(seed);
        let ring = self.camps.get(m.camp).map_or(&[][..], |c| &c.roam[..]);
        if self.mirror || self.roams.contains_key(&unit) || ring.is_empty() {
            return Ok(());
        }
        // Out of its camp's life and onto the ring, from the point nearest
        // where it stands.
        let to = (0..ring.len())
            .min_by(|&a, &b| flat::dist(ring[a], m.home).total_cmp(&flat::dist(ring[b], m.home)))
            .unwrap_or(0);
        let life = m.life.take();
        let walk_mps = life
            .as_ref()
            .map(|l| l.walk_mps)
            .or_else(|| self.walk_paces.get(&unit).copied())
            .unwrap_or(self.rules.veterans.roam.walk_mps)
            // Its bigger body strides further.
            * self.rules.veterans.size;
        let roam = Roam {
            to,
            forward: seed & 1 == 0,
            pause_until: None,
            walk_mps,
            progress: None,
            life,
            home: m.home,
            home_yaw: m.home_yaw,
            rolls: 0,
        };
        m.home = ring[to];
        m.act = LifeAct::Idle;
        self.roams.insert(unit, roam);
        Ok(())
    }

    /// Mob `unit` is its ordinary self again (if it was a veteran): its
    /// sheet, name and rank, and on the host its camp life and home.
    pub fn end_veteran(&mut self, unit: UnitId) {
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        if m.veteran.is_none() {
            return;
        }
        let (creature, level, faction) = (m.creature.clone(), m.level, m.faction.clone());
        let made = self.rules.creature(&creature).and_then(|def| {
            let key = self.fight.difficulty().key();
            Ok((def, (self.rules).mob_sheet(&def.family, def.rank, level, key)?))
        });
        let (def, mut sheet) = match made {
            Ok(made) => made,
            Err(e) => {
                crate::glog!("solvane: a veteran {creature} cannot become a common one again: {e}");
                return;
            }
        };
        sheet.name = def.name.clone();
        if let Some(f) = &faction {
            sheet.tags.push(format!("faction_{f}"));
        }
        let (name, rank) = (def.name.clone(), def.rank);
        self.fight.set_sheet(unit, sheet);
        let roam = self.roams.remove(&unit);
        let m = self.mobs.get_mut(&unit).expect("looked up above");
        m.name = name;
        m.rank = rank;
        m.veteran = None;
        if let Some(r) = roam {
            m.life = r.life;
            m.home = r.home;
            m.home_yaw = r.home_yaw;
            m.act = LifeAct::Idle;
        }
    }

    /// A guest's copy: mob `unit` is the veteran the host says (or none).
    pub(super) fn mirror_veteran(
        &mut self,
        unit: UnitId,
        veteran: Option<u64>,
    ) -> Result<(), String> {
        if self.mobs.get(&unit).is_none_or(|m| m.veteran == veteran) {
            return Ok(());
        }
        self.end_veteran(unit);
        match veteran {
            Some(seed) => self.make_veteran(unit, seed),
            None => Ok(()),
        }
    }

    /// One rules step of every awake veteran's round: on to its point, a while
    /// there, then on to the next.
    pub(super) fn roam_tick(&mut self, now: f32) {
        let rules = self.rules;
        let r = &rules.veterans.roam;
        let units: Vec<UnitId> = self
            .roams
            .keys()
            .copied()
            .filter(|u| self.awake_mobs.contains(u))
            .collect();
        for unit in units {
            let mut w = self.roams.remove(&unit).expect("listed above");
            let m = &self.mobs[&unit];
            let u = self.fight.unit(unit);
            let busy = !u.alive() || u.engaged() || u.charmed() || m.returning || m.gone;
            let ring = &self.camps[m.camp].roam;
            let (feet, n) = (m.feet, ring.len());
            let mut act = LifeAct::Idle;
            if busy {
                w.progress = None;
                w.pause_until = None;
            } else if flat::dist(feet, ring[w.to]) < ARRIVED_M {
                w.progress = None;
                match w.pause_until {
                    None => {
                        let roll = self.veteran_roll(unit, w.rolls as u64, 0xA11);
                        w.rolls += 1;
                        w.pause_until =
                            Some(now + r.pause_s[0] + (r.pause_s[1] - r.pause_s[0]) * roll);
                    }
                    Some(t) if now >= t => {
                        w.pause_until = None;
                        w.to = next(w.to, n, w.forward);
                        act = LifeAct::Walk;
                    }
                    Some(_) => {}
                }
            } else {
                act = LifeAct::Walk;
                let (from, since) = *w.progress.get_or_insert((feet, now));
                if flat::dist(from, feet) >= PROGRESS_M {
                    w.progress = Some((feet, now));
                } else if now - since >= r.stall_s {
                    // Something it cannot get round: the next point.
                    self.routes.clear(unit);
                    w.progress = None;
                    w.to = next(w.to, n, w.forward);
                }
            }
            let goal = self.camps[self.mobs[&unit].camp].roam[w.to];
            let m = self.mobs.get_mut(&unit).expect("a veteran");
            if !busy {
                m.act = act;
                if !m.returning {
                    if act == LifeAct::Walk && flat::dist(feet, goal) > ARRIVED_M {
                        m.home_yaw = flat::yaw_to(feet, goal);
                    }
                    m.home = goal;
                }
            } else {
                m.act = LifeAct::Idle;
            }
            self.roams.insert(unit, w);
        }
    }

    /// Where a roaming veteran walks to, and how fast.
    pub(super) fn roam_walk(&self, m: &Mob) -> Option<([f32; 3], f32)> {
        let w = self.roams.get(&m.unit)?;
        (m.act == LifeAct::Walk).then_some((m.home, w.walk_mps))
    }

    /// Whether mob `unit` is on a round (its body leads its fight place).
    pub(super) fn roaming(&self, unit: UnitId) -> bool {
        self.roams.contains_key(&unit)
    }

    /// The cheat menu: the target of player unit `unit` becomes a veteran.
    pub(super) fn cheat_veteran(&mut self, unit: UnitId) -> String {
        match self.fight.unit(unit).target() {
            Some(t) if self.mobs.get(&t).is_some_and(|m| m.veteran.is_some()) => {
                "The target is a veteran already".to_string()
            }
            Some(t) if self.can_be_veteran(t) => {
                let seed = engine::rng::mix64(self.tick ^ ((t as u64) << 32));
                match self.make_veteran(t, seed) {
                    Ok(()) => format!("{} is a veteran now", self.mobs[&t].name),
                    Err(e) => format!("Cannot make a veteran: {e}"),
                }
            }
            _ => "Only an ordinary mob of an outdoor camp with room to roam can be a veteran"
                .to_string(),
        }
    }

    /// The veteran's round, if mob `unit` is on one (tests, the cheat menu).
    pub fn roam_of(&self, unit: UnitId) -> Option<&Roam> {
        self.roams.get(&unit)
    }
}

/// The ring point after `i` of `n`, going round one way or the other.
fn next(i: usize, n: usize, forward: bool) -> usize {
    if forward {
        (i + 1) % n
    } else {
        (i + n - 1) % n
    }
}

#[cfg(test)]
mod tests {
    use crate::encounters::{Camp, CreatureLooks};
    use crate::host::{Host, OpenGround};
    use crate::intent::{Cheat, Intent};
    use solvane_rules::data::Rank;
    use solvane_rules::inventory::Thing;
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn data() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| Rules::load(data()).unwrap())
    }

    #[test]
    fn a_slain_veteran_leaves_its_keepsake_and_comes_back_as_the_next_roll_says() {
        let mut c: Camp = serde_json::from_str(
            r#"{ "id": "test", "name": "Test camp", "at": [0.0, 0.0],
                 "site": { "kind": "bivouac", "seed": 5, "shelters": 2, "totem": true },
                 "mobs": [ { "creature": "redjaw_scout", "level": 9, "role": "folk" } ] }"#,
        )
        .unwrap();
        c.roam = (0..6)
            .map(|k| {
                let a = k as f32;
                [30.0 * a.sin(), 0.0, 30.0 * a.cos()]
            })
            .collect();
        let looks = CreatureLooks::load(&data().join("looks/creatures.json")).unwrap();
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        crate::camps::spawn(&mut h, vec![c], &looks, |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
        let me = h.join("Ava", [3.0, 0.0, 3.0], 0.0);
        let u = h.mobs().map(|m| m.unit).min().unwrap();
        h.end_veteran(u);
        h.make_veteran(u, 5).unwrap();
        let seed = h.mobs[&u].veteran;
        let owner = rules().veteran_name("gnoll", 5).unwrap().owner;
        let hp = h.fight.unit(u).hp();
        h.fight
            .harm(u, hp + 1.0, solvane_rules::Cause::Status("test".into()));
        h.tick();
        assert!(!h.fight.unit(u).alive());
        h.reward_kill(u, h.player(me).unwrap().unit);
        let names: Vec<String> = (h.corpses())
            .filter(|(c, _)| *c == u)
            .flat_map(|(_, c)| c.things.iter())
            .filter_map(|(t, _)| match t {
                Thing::Gear(i) => Some(i.name.clone()),
                _ => None,
            })
            .collect();
        assert!(
            names.iter().any(|n| n.starts_with(&format!("{owner}'"))),
            "no keepsake of {owner} in {names:?}"
        );
        h.apply_intent(me, Intent::Cheat(Cheat::Respawn));
        h.tick();
        h.tick();
        let m = &h.mobs[&u];
        assert!(!m.gone && h.fight.unit(u).alive());
        match m.veteran {
            None => {
                assert_eq!((m.rank, m.name.as_str()), (Rank::Standard, "Redjaw scout"));
                assert!(m.life.is_some() && !h.roams.contains_key(&u));
            }
            Some(s) => assert_ne!(Some(s), seed, "a new veteran, not the old one again"),
        }
    }
}
