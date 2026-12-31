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

/// How far the sea is out at `hour` (0..24) on a coast with a tide of its own: 0 at high water, 1 at low
/// water, which comes twice a day, about 11 and 23 o'clock. It turns in two hours of the sky.
pub fn out(hour: f32) -> f32 {
    smoothstep(-0.5, 0.5, (std::f32::consts::TAU * (hour - 11.0) / 12.0).cos())
}

/// Low water: the sea is as far out as it goes, or nearly. High water is the other end; between them it turns.
pub fn low_water(hour: f32) -> bool {
    out(hour) > 0.9
}

/// See [`low_water`].
pub fn high_water(hour: f32) -> bool {
    out(hour) < 0.1
}

/// What the sea of a land does now: an event's ebb, and the tide some coast has every day. Read all the
/// time, set once a frame.
#[derive(Debug, Default)]
pub struct Tide {
    event: Held,
    daily: Held,
}

#[derive(Debug, Default)]
struct Held([AtomicU32; 5]);

/// The sea of a land from the disk stands as ever: the game says how low it is.
impl engine_shelf::Keep for Tide {
    fn put(&self, _: &mut engine_shelf::Out) {}
    fn take(_: &mut engine_shelf::In<'_>) -> Result<Self, engine_shelf::Damaged> {
        Ok(Self::default())
    }
}

impl Tide {
    pub fn set(&self, ebb: Ebb) {
        self.event.set(ebb);
    }

    pub fn set_daily(&self, ebb: Ebb) {
        self.daily.set(ebb);
    }

    /// How far the sea has fallen at (x, z). Two ebbs in one place do not add up: the lower one counts.
    pub fn by(&self, p: [f32; 2]) -> f32 {
        self.event.now().by(p).max(self.daily.now().by(p))
    }
}

impl Held {
    fn set(&self, ebb: Ebb) {
        let Ebb { at, by_m, reach_m } = ebb;
        for (slot, v) in self.0.iter().zip([at[0], at[1], by_m, reach_m[0], reach_m[1]]) {
            slot.store(v.to_bits(), Relaxed);
        }
    }

    fn now(&self) -> Ebb {
        let v = |i: usize| f32::from_bits(self.0[i].load(Relaxed));
        Ebb { at: [v(0), v(1)], by_m: v(2), reach_m: [v(3), v(4)] }
    }
}

#[test]
fn a_tide_is_low_round_its_middle_and_a_harbour_keeps_its_water() {
    let tide = Tide::default();
    assert_eq!(tide.by([5.0, 5.0]), 0.0);
    let ebb = Ebb { at: [100.0, 50.0], by_m: 2.4, reach_m: [300.0, 800.0] };
    tide.set(ebb);
    assert_eq!(tide.by([380.0, 50.0]), 2.4);
    // A coast with a tide of its own keeps it while an event is elsewhere, and the two never add up.
    tide.set_daily(Ebb { at: [5000.0, 0.0], by_m: 2.0, reach_m: [300.0, 800.0] });
    assert_eq!([tide.by([5000.0, 0.0]), tide.by([100.0, 50.0])], [2.0, 2.4]);
    tide.set_daily(Ebb { by_m: 1.0, ..ebb });
    assert_eq!(tide.by([100.0, 50.0]), 2.4);
    assert_eq!(ebb.by([380.0, 50.0]), 2.4);
    assert_eq!(ebb.by([950.0, 50.0]), 0.0);
    let between = ebb.by([650.0, 50.0]);
    assert!(0.5 < between && between < 2.0, "{between}");
}

#[test]
fn the_sea_goes_out_twice_a_day() {
    let hours = |is: fn(f32) -> bool| (0..24).filter(|&h| is(h as f32)).collect::<Vec<_>>();
    assert_eq!(hours(low_water), [0, 1, 9, 10, 11, 12, 13, 21, 22, 23]);
    assert_eq!(hours(high_water), [3, 4, 5, 6, 7, 15, 16, 17, 18, 19]);
}
