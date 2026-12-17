//! Where each hoof lands in the horse's moving gaits: the clips carry a
//! `hoofbeat` event there, and the game plays a hoof on the ground beneath.
use super::*;

/// The event a moving gait sends as a hoof touches down.
pub const HOOFBEAT: &str = "hoofbeat";

/// The tips of the four hooves: hind left, hind right, fore left, fore right.
const TIPS: [&str; 4] = ["toes_02_l", "toes_02_r", "fingers_02_l", "fingers_02_r"];
/// Samples taken over one cycle of a clip.
const SAMPLES: usize = 96;
/// Two hooves landing closer together than this sound as one beat, s.
const ONE_BEAT_S: f32 = 0.03;

/// The times in `clip` at which a hoof lands, s, in order.
pub(super) fn of_clip(m: &AnimatedModel, clip: usize) -> EngineResult<Vec<f32>> {
    let mut tips = [0; 4];
    for (tip, name) in tips.iter_mut().zip(TIPS) {
        *tip = joint(m, name)?;
    }
    let duration = m.clips[clip].duration;
    let heights: Vec<[f32; 4]> = (0..SAMPLES)
        .map(|i| {
            let p = bake::Pose::sample(m, clip, duration * i as f32 / SAMPLES as f32);
            tips.map(|j| p.point(j).y)
        })
        .collect();
    Ok(landings(&heights, duration))
}

/// The landings in one looped cycle of hoof heights, evenly sampled over
/// `duration`: a hoof lands where it comes down to its planted height
/// (within a centimetre) after it was lifted well clear. A hoof that never
/// lifts takes no steps.
pub(super) fn landings(heights: &[[f32; 4]], duration: f32) -> Vec<f32> {
    let n = heights.len();
    let mut out = vec![];
    for k in 0..4 {
        let y: Vec<f32> = heights.iter().map(|h| h[k]).collect();
        let lo = y.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = y.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if hi - lo < 0.03 {
            continue;
        }
        // Start at the top of the swing so the scan sees every landing once.
        let top = (0..n).max_by(|&a, &b| y[a].total_cmp(&y[b])).unwrap_or(0);
        let mut lifted = true;
        for s in 0..n {
            let i = (top + s) % n;
            if y[i] > lo + 0.5 * (hi - lo) {
                lifted = true;
            } else if lifted && y[i] <= lo + 0.01 {
                lifted = false;
                out.push(duration * i as f32 / n as f32);
            }
        }
    }
    out.sort_by(f32::total_cmp);
    let mut beats: Vec<f32> = vec![];
    for t in out {
        if beats.last().is_none_or(|&b| t - b >= ONE_BEAT_S) {
            beats.push(t);
        }
    }
    // The cycle wraps: a beat just before the end is the first one again.
    if beats.len() > 1 && beats[0] + duration - beats[beats.len() - 1] < ONE_BEAT_S {
        beats.pop();
    }
    beats
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hoof that lifts in a half-sine swing and lands at `land` (0..1).
    fn hoof(phase: f32, land: f32, stance: f32) -> f32 {
        let u = (phase - land).rem_euclid(1.);
        if u < stance {
            0.1
        } else {
            0.1 + 0.2 * (std::f32::consts::PI * (u - stance) / (1. - stance)).sin()
        }
    }

    fn cycle(lands: [f32; 4], stance: f32) -> Vec<[f32; 4]> {
        (0..SAMPLES)
            .map(|i| lands.map(|l| hoof(i as f32 / SAMPLES as f32, l, stance)))
            .collect()
    }

    #[test]
    fn a_gallop_beats_four_times_and_a_trot_twice() {
        let gallop = landings(&cycle([0., 0.14, 0.36, 0.5], 0.16), 0.48);
        assert_eq!(gallop.len(), 4, "{gallop:?}");
        // The first landing may fall just before the loop's end.
        let mut gallop = gallop;
        gallop.rotate_right(1);
        for (t, want) in gallop.iter().zip([0., 0.14, 0.36, 0.5]) {
            let off = (t / 0.48 - want + 0.5).rem_euclid(1.) - 0.5;
            assert!(off.abs() < 0.02, "{gallop:?}");
        }
        // Diagonal pairs land together: one beat each.
        let trot = landings(&cycle([0., 0.5, 0.5, 0.], 0.4), 0.7);
        assert_eq!(trot.len(), 2, "{trot:?}");
        let still = landings(&vec![[0.1; 4]; SAMPLES], 1.);
        assert!(still.is_empty());
    }
}
