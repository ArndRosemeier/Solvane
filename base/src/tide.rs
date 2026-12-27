//! A low tide on one stretch of coast: how far the sea stands under its
//! level, most round a middle and nothing farther along the shore, so a
//! harbour down the coast keeps its water. The land holds one ([`Tide`]) and
//! is told how it goes while it is used by every thread.
use crate::{ease::smoothstep, flat};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// How low the sea is, and where.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ebb {
    /// The middle of the bared shore, x and z.
    pub at: [f32; 2],
    /// How far the sea has fallen there, metres.
    pub by_m: f32,
    /// It is that low this near, and stands as ever beyond the second, metres.
    pub reach_m: [f32; 2],
}

impl Ebb {
    /// How far the sea has fallen at (x, z).
    pub fn by(&self, p: [f32; 2]) -> f32 {
        if self.by_m <= 0.0 {
            return 0.0;
        }
        self.by_m * (1.0 - smoothstep(self.reach_m[0], self.reach_m[1], flat::dist(p, self.at)))
    }
}

/// The ebb a land has now. Read all the time, set once a frame.
#[derive(Debug, Default)]
pub struct Tide([AtomicU32; 5]);

/// The sea of a land from the disk stands as ever: the game says how low it is.
impl engine_shelf::Keep for Tide {
    fn put(&self, _: &mut engine_shelf::Out) {}
    fn take(_: &mut engine_shelf::In<'_>) -> Result<Self, engine_shelf::Damaged> {
        Ok(Self::default())
    }
}

impl Tide {
    pub fn set(&self, ebb: Ebb) {
        let Ebb { at, by_m, reach_m } = ebb;
        for (slot, v) in self.0.iter().zip([at[0], at[1], by_m, reach_m[0], reach_m[1]]) {
            slot.store(v.to_bits(), Relaxed);
        }
    }

    pub fn now(&self) -> Ebb {
        let v = |i: usize| f32::from_bits(self.0[i].load(Relaxed));
        Ebb { at: [v(0), v(1)], by_m: v(2), reach_m: [v(3), v(4)] }
    }
}

#[test]
fn a_tide_is_low_round_its_middle_and_a_harbour_keeps_its_water() {
    let tide = Tide::default();
    assert_eq!(tide.now().by([5.0, 5.0]), 0.0);
    let ebb = Ebb { at: [100.0, 50.0], by_m: 2.4, reach_m: [300.0, 800.0] };
    tide.set(ebb);
    assert_eq!(tide.now(), ebb);
    assert_eq!(ebb.by([380.0, 50.0]), 2.4);
    assert_eq!(ebb.by([950.0, 50.0]), 0.0);
    let between = ebb.by([650.0, 50.0]);
    assert!(0.5 < between && between < 2.0, "{between}");
}
