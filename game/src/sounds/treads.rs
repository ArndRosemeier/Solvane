//! The steps of the very large: a giant is heard long before he is seen, and one can tell by ear
//! how many there are and whether they come nearer. Under the largest the ground trembles too.
use super::*;
use std::collections::HashMap;

/// `families.<family>.tread` in data/sounds.json, or `treads.<id>` for one creature or named enemy.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tread {
    /// The sound of one foot coming down. Its set says how far it carries.
    pub set: String,
    /// The way from one foot to the next at a walk, m. At a run the steps are half as long again.
    pub stride_m: f32,
    /// The ground trembles under it as far off as this, m.
    #[serde(default)]
    pub shakes_m: f32,
}

/// A foot of somebody very large came down here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footfall {
    pub at: Vec3,
    /// How much of it one feels: 1 beside it, 0 as far off as it carries.
    pub felt: f32,
}

/// Faster than this it runs, m/s.
const RUNS_MPS: f32 = 4.0;
/// A step longer than this in one frame was no step: it was put there.
const PUT_M: f32 = 3.0;

/// How far each of them has come since its last step.
#[derive(Default)]
pub struct Treads {
    walked: HashMap<UnitId, Walked>,
    /// Who comes down out of the air now.
    stooping: Vec<UnitId>,
    /// Knocks from under the ground since the last time.
    knocks: Vec<Vec3>,
}

struct Walked {
    feet: [f32; 3],
    m: f32,
    /// Seen in this round.
    fresh: bool,
}

impl Treads {
    /// `unit` stands at `feet` now, `dt` after the last time. Whether a foot came down.
    fn steps(&mut self, unit: UnitId, feet: [f32; 3], stride_m: f32, dt: f32) -> bool {
        let w = self.walked.entry(unit).or_insert(Walked { feet, m: 0.0, fresh: true });
        let went = flat::dist(w.feet, feet);
        (w.feet, w.fresh) = (feet, true);
        if went > PUT_M || dt <= 0.0 {
            w.m = 0.0;
            return false;
        }
        w.m += went;
        let stride = if went / dt > RUNS_MPS { stride_m * 1.5 } else { stride_m };
        if w.m < stride {
            return false;
        }
        w.m %= stride;
        true
    }

    /// Forgets whoever was not there this time.
    fn sweep(&mut self) {
        self.walked.retain(|_, w| std::mem::take(&mut w.fresh));
    }
}

/// What knocks from below sounds like, how much deeper than a step, and how far off it is felt (m).
const KNOCK: &str = "step/giant";
const KNOCK_PITCH: f32 = 0.7;
const KNOCK_SHAKES_M: f32 = 160.0;
/// What a beast of the air cries as it comes down on somebody.
const STOOP_CRY: &str = "ambience/swoop_cry";

impl Sounds {
    /// The cry of whatever comes down out of the air on somebody (`host::overflight`), once each time.
    pub fn stoops(&mut self, world: &mut World, host: &Host, ear: Vec3) -> EngineResult<()> {
        let down = |m: &&crate::host::Mob| m.wing.is_some_and(|w| w.stoops) && !m.gone();
        let now: Vec<(UnitId, Vec3)> = host.mobs().filter(down).map(|m| (m.unit, Vec3::from_array(m.feet))).collect();
        let carries = self.book.sets[STOOP_CRY].range_m.unwrap_or(self.book.hearing.range_m);
        for (unit, at) in &now {
            if !self.treads.stooping.contains(unit) && at.distance(ear) < carries {
                self.play(world, STOOP_CRY, Some(*at), 1.0, 1.0)?;
            }
        }
        self.treads.stooping = now.into_iter().map(|(unit, _)| unit).collect();
        Ok(())
    }

    /// Something knocks from under the ground `at`: heard and felt with the next steps.
    pub fn knocks(&mut self, at: [f32; 3]) {
        self.treads.knocks.push(Vec3::from_array(at));
    }

    /// The heavy steps of all who walk within hearing of `ear`, and which of them the ground there feels.
    pub fn treads(&mut self, world: &mut World, host: &Host, ear: Vec3, dt: f32) -> EngineResult<Vec<Footfall>> {
        let mut down: Vec<(String, Footfall, f32)> = (std::mem::take(&mut self.treads.knocks).into_iter())
            .map(|at| (KNOCK.into(), Footfall { at, felt: felt(at.distance(ear), KNOCK_SHAKES_M) }, KNOCK_PITCH))
            .collect();
        for m in host.mobs() {
            if m.gone() || m.aloft || !host.fight().unit(m.unit).alive() {
                continue;
            }
            let own = self.book.treads.get(&m.creature);
            let Some(tread) = own.or_else(|| self.book.families.get(m.family(host.rules())?)?.tread.as_ref()) else { continue };
            let carries = self.book.sets[&tread.set].range_m.unwrap_or(self.book.hearing.range_m);
            let at = Vec3::from_array(m.feet);
            if at.distance(ear) < carries.max(tread.shakes_m) && self.treads.steps(m.unit, m.feet, tread.stride_m, dt) {
                let pitch = self.book.families[m.family(host.rules()).unwrap_or_default()].pitch;
                down.push((tread.set.clone(), Footfall { at, felt: felt(at.distance(ear), tread.shakes_m) }, pitch));
            }
        }
        self.treads.sweep();
        let mut shakes = vec![];
        for (set, foot, pitch) in down {
            self.play(world, &set, Some(foot.at), 1.0, pitch)?;
            shakes.extend((foot.felt > 0.0).then_some(foot));
        }
        Ok(shakes)
    }
}

fn felt(off_m: f32, shakes_m: f32) -> f32 {
    if off_m < shakes_m { 1.0 - off_m / shakes_m } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_trembles_near_the_largest_only() {
        assert_eq!((felt(0.0, 120.0), felt(60.0, 120.0), felt(130.0, 120.0), felt(5.0, 0.0)), (1.0, 0.5, 0.0, 0.0));
    }

    #[test]
    fn a_foot_comes_down_once_a_stride_and_never_for_one_who_is_put_somewhere() {
        let (mut t, unit) = (Treads::default(), 1);
        let mut walk = |mps: f32, s: f32, from: f32| {
            let n = (s * 60.0) as i32;
            (0..=n).filter(|i| t.steps(unit, [from + mps * *i as f32 / 60.0, 0.0, 0.0], 2.0, 1.0 / 60.0)).count()
        };
        assert_eq!(walk(2.0, 10.2, 0.0), 10, "20 m at a walk");
        assert_eq!(walk(0.0, 5.0, 500.0), 0, "it was put there, and stands");
        assert_eq!(walk(6.0, 10.2, 500.0), 20, "60 m at a run");
        t.sweep();
        t.sweep();
        assert!(t.walked.is_empty());
    }
}
