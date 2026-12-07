//! The player's face: blinks at a natural, uneven pace and winces when hit.
//!
//! Uses the morph targets of the Actors-made player (`blink`, `pain`, ...; Engine loads a
//! glTF's named targets live since 0.139). A model without them is left alone.

use engine::prelude::*;

/// Seconds the lids take to close, stay shut and open again.
const CLOSE_S: f32 = 0.06;
const SHUT_S: f32 = 0.04;
const OPEN_S: f32 = 0.10;
/// Pain fades over this many seconds after a hit.
const WINCE_S: f32 = 0.7;

/// The face of one animated entity.
#[derive(Debug)]
pub struct Face {
    /// None until checked; false when the model has no `blink` target.
    alive: Option<bool>,
    next_blink: f32,
    blink_t: Option<f32>,
    seed: u64,
    pain: f32,
}

impl Default for Face {
    fn default() -> Self {
        Self {
            alive: None,
            next_blink: 2.0,
            blink_t: None,
            seed: 0x5EED_F00D,
            pain: 0.0,
        }
    }
}

/// The lid closure `t` seconds into a blink, or None when it is over.
pub fn lid(t: f32) -> Option<f32> {
    if t < CLOSE_S {
        Some(t / CLOSE_S)
    } else if t < CLOSE_S + SHUT_S {
        Some(1.0)
    } else if t < CLOSE_S + SHUT_S + OPEN_S {
        Some(1.0 - (t - CLOSE_S - SHUT_S) / OPEN_S)
    } else {
        None
    }
}

impl Face {
    /// A wince of `amount` (0..1, say the share of health a hit took, scaled up).
    pub fn hurt(&mut self, amount: f32) {
        self.pain = self.pain.max(amount.clamp(0.0, 1.0));
    }

    /// Seconds to the next blink: 2 to 6 s, now and then a quick second one.
    fn gap(&mut self) -> f32 {
        // SplitMix64: same run, same blinks.
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let u = ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32;
        if u < 0.12 {
            0.35
        } else {
            2.0 + 4.0 * u
        }
    }

    /// Advances the face by `dt` and sets its weights on `id`.
    pub fn update(&mut self, world: &mut World, id: EntityId, dt: f32) -> EngineResult<()> {
        if self.alive == Some(false) {
            return Ok(());
        }
        let mut blink = 0.0;
        if let Some(t) = self.blink_t.as_mut() {
            *t += dt;
            match lid(*t) {
                Some(w) => blink = w,
                None => {
                    self.blink_t = None;
                    self.next_blink = self.gap();
                }
            }
        } else {
            self.next_blink -= dt;
            if self.next_blink <= 0.0 {
                self.blink_t = Some(0.0);
            }
        }
        self.pain = (self.pain - dt / WINCE_S).max(0.0);
        // Eyes squeeze shut in pain, so the wince and the blink share the lids.
        let lids = blink.max(self.pain * 0.6);
        if world.set_morph_weight(id, "blink", lids).is_err() {
            self.alive = Some(false);
            return Ok(());
        }
        self.alive = Some(true);
        let _ = world.set_morph_weight(id, "pain", self.pain);
        Ok(())
    }

    /// True when the model has the faces (known after the first update).
    pub fn has_faces(&self) -> bool {
        self.alive == Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blink_closes_and_opens_within_a_fifth_of_a_second() {
        assert_eq!(lid(0.0), Some(0.0));
        assert_eq!(lid(0.07), Some(1.0));
        assert!(lid(0.15).is_some_and(|w| w > 0.0 && w < 1.0));
        assert_eq!(lid(0.21), None);
        let mut f = Face::default();
        let gaps: Vec<f32> = (0..50).map(|_| f.gap()).collect();
        assert!(gaps.iter().all(|g| (0.3..=6.0).contains(g)));
        assert!(gaps.iter().any(|g| *g < 1.0) && gaps.iter().any(|g| *g > 4.0));
    }
}
