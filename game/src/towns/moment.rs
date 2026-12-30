//! The world's time as the towns' machinery reads it. What moves by it needs
//! no message of its own: a clock's hands, a geyser and a merry-go-round
//! stand alike on every screen of a party, and after a reload.
use solvane_rules::world::WorldFile;

/// How long a clock takes to strike, in hours of the world.
const STRIKE_H: f64 = 0.055;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    /// The hour of the day, 0 to 24.
    pub hours: f64,
    /// Seconds the world has run, as a player lives them.
    pub seconds: f64,
    /// Seconds since the war gong of Grom-Vash was struck, while it rings.
    pub gong: Option<f32>,
    /// Seconds since the needles stirred the last picture under the Grand
    /// Athenaeum, while it blows.
    pub seep: Option<f32>,
    /// Seconds since somebody knocked at the palace's cupboard, while what
    /// comes of it lasts, and which of their dances it is.
    pub cupboard: Option<(f32, u32)>,
}

impl Moment {
    pub fn of(world: &WorldFile, seconds: f64) -> Self {
        Self { hours: world.hour_of(seconds), seconds, gong: None, seep: None, cupboard: None }
    }

    /// How far a hand has gone round that turns once in `every` hours (a whole
    /// share of a day), 0 to 1.
    pub(super) fn round(self, every: f64) -> f32 {
        (self.hours / every).rem_euclid(1.) as f32
    }

    /// How far a machine has gone that runs once through in `period` seconds, 0 to 1.
    pub(super) fn cycle(self, period: f64) -> f32 {
        (self.seconds / period).rem_euclid(1.) as f32
    }

    /// The first moments of an hour.
    pub(super) fn striking(self) -> bool {
        self.hours.rem_euclid(1.) < STRIKE_H
    }
}

#[test]
fn a_moment_tells_the_hour_and_strikes_at_its_start() {
    let at = |hours| Moment { hours, ..Moment::default() };
    assert_eq!(at(15.).round(12.), 0.25, "three in the afternoon");
    assert_eq!(at(15.5).round(1.), 0.5);
    assert!(at(15.01).striking() && !at(15.5).striking() && !at(15.99).striking());
    assert_eq!(Moment { seconds: 95., ..Moment::default() }.cycle(60.), 35. / 60.);
}
