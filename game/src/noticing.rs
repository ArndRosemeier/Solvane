//! What the player has noticed: the foes on the minimap and the names over
//! them. The rules are the host's ([`Host::notices`], `data/perception.json`);
//! here is only the memory of it, a few looks a frame. It lives on each
//! player's own screen, solo, as a host and as a guest: nothing is sent or saved.
//!
//! A foe that is seen has its place on the map. One behind a wall is a vague
//! mark near its place. What slips away leaves its mark where it was last,
//! and the mark fades.

use crate::host::perception::Notice;
use crate::host::{Host, Mob};
use crate::intent::PlayerId;
use solvane_base::flat;
use solvane_rules::UnitId;
use std::collections::{BTreeMap, VecDeque};

/// Lines of sight asked for in one frame, at the most.
const LOOKS: usize = 4;
/// Foes gone through in one frame, at the most (those too far cost next to nothing).
const PASSES: usize = 60;
/// Foes farther than this never come onto the minimap, m.
const FARTHEST_M: f32 = 520.0;
/// A vague mark is only this exact, m.
const VAGUE_M: f32 = 6.0;
/// Height of a body nobody has measured yet, m.
const PERSON_TALL_M: f32 = 1.8;
/// How strong a vague mark is against a clear one.
const VAGUE: f32 = 0.7;

struct Known {
    notice: Notice,
    /// Where it was at the last look (a vague one: roughly).
    at: [f32; 3],
    /// Since when nobody notices it any more.
    lost_s: Option<f32>,
}

/// A foe on the minimap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoeMark {
    pub at: [f32; 2],
    /// 1 for a foe in plain sight, less for a vague or fading mark.
    pub strength: f32,
    /// Only heard or felt: a question mark, not a foe's sign.
    pub vague: bool,
}

#[derive(Default)]
pub struct Noticing {
    known: BTreeMap<UnitId, Known>,
    /// Who is looked at next.
    round: VecDeque<UnitId>,
    tall_m: BTreeMap<UnitId, f32>,
}

fn roughly(at: [f32; 3]) -> [f32; 3] {
    [(at[0] / VAGUE_M).round() * VAGUE_M, at[1], (at[2] / VAGUE_M).round() * VAGUE_M]
}

impl Noticing {
    /// How tall the body of `unit` is, m (whoever draws it knows).
    pub fn measured(&mut self, unit: UnitId, tall_m: f32) {
        self.tall_m.insert(unit, tall_m);
    }

    /// A part of a round over the foes near `who`, every frame.
    pub fn look(&mut self, host: &Host, who: PlayerId, now: f32) {
        let (Some(p), Some(eyes)) = (host.player(who), host.group_eyes(who)) else { return };
        if self.round.is_empty() {
            let near = |u: &UnitId| host.mob(*u).is_some_and(|m| flat::dist(m.feet, p.feet) < FARTHEST_M && host.is_foe_of(m, who));
            self.round.extend(host.awake_mobs().iter().copied().filter(near));
            self.forget(host, now);
        }
        let mut looks = 0;
        for _ in 0..PASSES {
            let Some(unit) = self.round.pop_front() else { break };
            let tall = self.tall_m.get(&unit).copied().unwrap_or(PERSON_TALL_M);
            let (notice, looked) = host.notices(who, &eyes, unit, tall);
            self.take(host, unit, notice, now);
            looks += usize::from(looked);
            if looks >= LOOKS {
                break;
            }
        }
    }

    fn take(&mut self, host: &Host, unit: UnitId, notice: Option<Notice>, now: f32) {
        let Some(m) = host.mob(unit) else { return };
        match notice {
            Some(notice) => {
                let at = if notice == Notice::Vague { roughly(m.feet) } else { m.feet };
                self.known.insert(unit, Known { notice, at, lost_s: None });
            }
            None => {
                if let Some(k) = self.known.get_mut(&unit) {
                    k.lost_s.get_or_insert(now);
                }
            }
        }
    }

    /// Drops the dead at once, what faded, and what went to sleep far away or
    /// made its peace begins to fade.
    fn forget(&mut self, host: &Host, now: f32) {
        let fades = host.rules().perception.bodies.fades_s;
        let round = &self.round;
        let coming: std::collections::BTreeSet<UnitId> = round.iter().copied().collect();
        self.known.retain(|u, k| {
            if !coming.contains(u) {
                k.lost_s.get_or_insert(now);
            }
            let alive = host.mob(*u).is_some_and(|m| !m.gone()) && host.fight().unit(*u).alive();
            alive && k.lost_s.is_none_or(|t| now - t < fades)
        });
        self.tall_m.retain(|u, _| host.awake_mobs().contains(u));
    }

    /// Whether the name over `unit` shows: it is seen, or was a moment ago.
    pub fn named(&self, unit: UnitId) -> bool {
        self.known.get(&unit).is_some_and(|k| k.notice == Notice::Clear && k.lost_s.is_none())
    }

    /// Whether the name over `m` shows on `who`'s screen: a foe's once it is
    /// noticed or targeted, anybody else's always.
    pub fn shows_name(&self, host: &Host, who: PlayerId, m: &Mob) -> bool {
        let target = host.player(who).and_then(|p| host.fight().unit(p.unit).target());
        self.named(m.unit) || !host.is_foe_of(m, who) || target == Some(m.unit)
    }

    /// The foes for the minimap, those `shows` lets through (the floor one is on).
    pub fn marks(&self, host: &Host, now: f32, shows: impl Fn(&Mob) -> bool) -> Vec<FoeMark> {
        let fades = host.rules().perception.bodies.fades_s;
        (self.known.iter())
            .filter_map(|(u, k)| {
                let m = host.mob(*u).filter(|m| !m.gone() && host.fight().unit(*u).alive())?;
                let vague = k.notice == Notice::Vague;
                // In sight it moves with the foe; else it stays where it was.
                let at = if vague || k.lost_s.is_some() { k.at } else { m.feet };
                let left = k.lost_s.map_or(1.0, |t| 1.0 - (now - t) / fades);
                let strength = left.clamp(0.0, 1.0) * if vague { VAGUE } else { 1.0 };
                (strength > 0.0 && shows(m)).then_some(FoeMark { at: [at[0], at[2]], strength, vague })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Kit, OpenGround};

    #[test]
    fn a_foe_comes_onto_the_map_when_noticed_and_fades_where_it_was_last() {
        let camp = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "C", "at": [0, 20], "y": -5, "mobs": [{"creature": "goblin_scavenger", "level": 10, "at": [0, 0], "yaw_deg": 0}]
        }))
        .unwrap();
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
        h.spawn_camps(vec![camp], |_, _, y| Ok(y.unwrap_or(0.0))).unwrap();
        let who = h.join_as("Vex", Kit::new("rogue", "human", 10), [0.0, -5.0, 0.0], 0.0).unwrap();
        let unit = *h.awake_mobs().iter().next().unwrap();
        let mut n = Noticing::default();
        let marks = |n: &Noticing, h: &Host, now| n.marks(h, now, |_| true);
        n.look(&h, who, 0.0);
        assert!(n.named(unit));
        let seen = marks(&n, &h, 0.0);
        assert_eq!((seen.len(), seen[0].strength, seen[0].vague), (1, 1.0, false));
        // The player goes far off: the mark stays behind, pales and is gone.
        h.put_player(who, [0.0, -5.0, -200.0], 0.0);
        n.look(&h, who, 1.0);
        n.look(&h, who, 1.0);
        assert!(!n.named(unit));
        let left = marks(&n, &h, 5.0);
        assert!(left.len() == 1 && left[0].strength < 0.7 && left[0].at == seen[0].at, "{left:?}");
        n.look(&h, who, 20.0);
        n.look(&h, who, 20.0);
        assert!(marks(&n, &h, 20.0).is_empty());
    }
}
