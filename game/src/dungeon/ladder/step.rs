//! The step off the top of a ladder onto the deck, and the same step
//! backwards when one climbs down from above.
//!
//! The move is a filmed one (`climb.off` in `data/looks/clips.json`). The
//! walker makes its way, the clip gives up the same way when it is baked
//! (`clipbake/top_out.rs`), both along [`shares`]: together they are the
//! filmed path, and hands and feet stay where they take hold.
use super::{hang, TownEntry, RAIL_INSET, STEP_OUT};
use crate::host::LadderStep;
use engine::ease::ease;
use engine::glam::Vec2;

/// Seconds the step takes.
pub(crate) const STEP_S: f32 = 2.4;
/// The share of it in which a climber hanging from the top rung draws the
/// chest up to the hands. The filmed climber starts there.
pub(crate) const LEAD: f32 = 0.2;
/// Of what is left: the rise is done by this share, and the way over the
/// edge begins at this one, when the feet are nearly as high as the deck.
const RISEN: f32 = 0.72;
const OVER_FROM: f32 = 0.56;
/// How far the filmed climber rises, per metre of the body (0.76 for a
/// dwarf, 0.89 for a giantkin; the hand on the post makes up for it).
pub(crate) const RISE_PER_M: f32 = 0.85;
/// How far a climber's middle keeps off the rungs, per metre of the body.
const ARM_PER_M: f32 = 0.3;

/// How far (0 to 1) a step is after `t` (0 to 1) of its time: drawn up to
/// the hands, risen to the deck, over its edge.
pub(crate) fn shares(t: f32) -> [f32; 3] {
    let t = t.clamp(0., 1.);
    let u = (t - LEAD).max(0.) / (1. - LEAD);
    [ease(t / LEAD), ease(u / RISEN), ease((u - OVER_FROM) / (1. - OVER_FROM))]
}

/// How far from the lip a body of `height` holds on to the rungs.
pub(crate) fn grip(height: f32) -> f32 {
    RAIL_INSET + ARM_PER_M * height
}

/// Where the right-hand post stands from a stepping body of `height`, after
/// `t` of the step off: to the side of it, ahead of it, and how far the
/// body still is under the deck.
pub(crate) fn post(height: f32, t: f32) -> [f32; 3] {
    let [_, rise, over] = shares(t);
    let held = grip(height);
    [super::art::RAIL_X, held - RAIL_INSET - (held + STEP_OUT) * over, RISE_PER_M * height * (1. - rise)]
}

/// A step under way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stepping {
    pub how: LadderStep,
    /// How far it is, 0 to 1.
    pub t: f32,
    /// Where it began, off its own path (along the lip, up, and away from
    /// the middle of the hatch): made good in the first moments.
    off: [f32; 3],
}

impl Stepping {
    /// Begins at `from`: along the lip, over the deck and away from the
    /// middle of the hatch.
    pub fn new(e: &TownEntry, height: f32, how: LadderStep, from: [f32; 3]) -> Self {
        let mut s = Stepping { how, t: 0., off: [0.; 3] };
        let [x, y, z] = s.at(e, height, 0.);
        s.off = [from[0] - x, from[1] - y, from[2] - z];
        s
    }

    /// The feet after `t` of the step, in the ladder's own frame.
    pub fn at(&self, e: &TownEntry, height: f32, t: f32) -> [f32; 3] {
        let along = match self.how {
            LadderStep::Off => t,
            LadderStep::On => 1. - t,
        };
        let [lead, rise, over] = shares(along);
        let lip = e.depth_m * 0.5;
        let (hung, chest) = (hang(e, height) - e.at[1], -RISE_PER_M * height);
        let held = lip - grip(height);
        let left = 1. - ease(t / LEAD);
        let up = hung + (chest - hung) * lead - chest * rise;
        [self.off[0] * left, up + self.off[1] * left, held + (lip + STEP_OUT - held) * over + self.off[2] * left]
    }

    /// `dt` seconds further. Returns where the feet belong now and how fast
    /// they go there (m/s: along the lip, up, away from the hatch).
    pub fn go(&mut self, e: &TownEntry, height: f32, dt: f32) -> ([f32; 3], [f32; 3]) {
        self.t = (self.t + dt / STEP_S).min(1.);
        let (a, b) = (self.at(e, height, self.t), self.at(e, height, (self.t + 0.01).min(1.)));
        let mps = std::array::from_fn(|i| (b[i] - a[i]) / (0.01 * STEP_S));
        (a, mps)
    }
}

/// Whether somebody on the deck at `at` (along the lip, over the deck, away
/// from the hatch) walking `mps` (along the lip, away from the hatch) means
/// to climb down: straight at the ladder from the side one gets off it.
pub(crate) fn wants_down(e: &TownEntry, at: [f32; 3], mps: Vec2) -> bool {
    let off = at[2] - e.depth_m * 0.5;
    at[0].abs() < 0.6 && at[1].abs() < 0.3 && (0.05..STEP_OUT + 0.12).contains(&off) && -mps.y > 0.5 && -mps.y > mps.x.abs() * 1.5
}
