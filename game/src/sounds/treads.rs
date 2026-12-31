//! The steps of the very large: a giant is heard long before he is seen, and one can tell by ear
//! how many there are and whether they come nearer.
use super::*;
use std::collections::HashMap;

/// `families.<family>.tread` in data/sounds.json.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tread {
    /// The sound of one foot coming down. Its set says how far it carries.
    pub set: String,
    /// The way from one foot to the next at a walk, m. At a run the steps are half as long again.
    pub stride_m: f32,
}

/// Faster than this it runs, m/s.
const RUNS_MPS: f32 = 4.0;
/// A step longer than this in one frame was no step: it was put there.
const PUT_M: f32 = 3.0;

/// How far each of them has come since its last step.
#[derive(Default)]
pub struct Treads {
    walked: HashMap<UnitId, Walked>,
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

impl Sounds {
    /// The heavy steps of all who walk within hearing of `ear`.
    pub fn treads(&mut self, world: &mut World, host: &Host, ear: Vec3, dt: f32) -> EngineResult<()> {
        let mut down = vec![];
        for m in host.mobs() {
            if m.gone() || !host.fight().unit(m.unit).alive() {
                continue;
            }
            let Some(tread) = m.family(host.rules()).and_then(|f| self.book.families.get(f)?.tread.as_ref()) else { continue };
            let carries = self.book.sets[&tread.set].range_m.unwrap_or(self.book.hearing.range_m);
            let at = Vec3::from_array(m.feet);
            if at.distance(ear) < carries && self.treads.steps(m.unit, m.feet, tread.stride_m, dt) {
                down.push((tread.set.clone(), at, self.book.families[m.family(host.rules()).unwrap_or_default()].pitch));
            }
        }
        self.treads.sweep();
        for (set, at, pitch) in down {
            self.play(world, &set, Some(at), 1.0, pitch)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
