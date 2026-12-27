//! What the passage says about the wait: one phase of the loading at a time,
//! with a line on what is being done (Arnd, 2026-12-26). The game tells the
//! phase it has reached ([`tell`]), on whichever thread does the work; the
//! loading screen's own thread reads it and holds each line long enough to be
//! read ([`Caption`]), so telling a phase never holds the loading up.

use std::sync::atomic::{AtomicU8, Ordering};

/// A part of the wait, in the order they come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The continent, its camps and the prepared models of the land.
    World,
    /// Summoned companions and the forms a spell gives.
    Companions,
    /// The start: the place, the save, the bags and the quests.
    Start,
    /// Ground pictures, trees and rocks.
    Ground,
    /// The walls, bridges and ruins set by hand.
    Stonework,
    /// The camps, and the plans of the dungeons' dressing.
    Camps,
    /// A guest waits for the host's world.
    Friend,
    /// The towns near the start.
    Towns,
    /// The wonders under the ground.
    Wonders,
    /// The dungeons' lamps, doors and furniture.
    Dungeons,
    /// The HUD's pictures and the short sounds.
    Sounds,
    /// The player's outfit.
    Clothes,
    /// The people and creatures round the start.
    People,
    /// The ground underfoot and the land in view.
    View,
    /// Back to the title room.
    Hall,
}

impl Phase {
    pub const ALL: [Phase; 15] = [
        Phase::World,
        Phase::Companions,
        Phase::Start,
        Phase::Ground,
        Phase::Stonework,
        Phase::Camps,
        Phase::Friend,
        Phase::Towns,
        Phase::Wonders,
        Phase::Dungeons,
        Phase::Sounds,
        Phase::Clothes,
        Phase::People,
        Phase::View,
        Phase::Hall,
    ];

    /// Its name, and what is being done.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Phase::World => (
                "Drawing the map",
                "Hills, rivers, roads and dungeons are shaped, and every camp gets its place.",
            ),
            Phase::Companions => (
                "Calling the companions",
                "The creatures that can be summoned, and the shapes a spell can give you, are read in.",
            ),
            Phase::Start => (
                "Finding your place",
                "Your character, bags and quests are read in, and the spot where you will stand is found.",
            ),
            Phase::Ground => (
                "Laying the ground",
                "Grass, sand and rock are read in, with the models of the trees and stones.",
            ),
            Phase::Stonework => (
                "Setting stone on stone",
                "Field walls, bridges and ruins are put up on the land.",
            ),
            Phase::Camps => (
                "Pitching the camps",
                "Tents and fires go up in the wilds, and the dungeons' furnishings are planned.",
            ),
            Phase::Friend => (
                "Waiting for your friend's world",
                "The host is sending you the world as it stands there now.",
            ),
            Phase::Towns => (
                "Raising the towns",
                "Houses, streets and market stalls near you are built. A big town takes a while.",
            ),
            Phase::Wonders => (
                "Lighting the wonders",
                "Glowing veins, crystals and drifting lights are made for the caves.",
            ),
            Phase::Dungeons => (
                "Furnishing the dungeons",
                "Lamps, doors and furniture are carried into every dungeon.",
            ),
            Phase::Sounds => (
                "Tuning the sounds",
                "Footsteps, blades and spells are read in, with the pictures for your screen.",
            ),
            Phase::Clothes => (
                "Dressing your character",
                "What you wear is fitted to your body.",
            ),
            Phase::People => (
                "Gathering the people",
                "The people and creatures near you are dressed and take their places.",
            ),
            Phase::View => (
                "Opening the view",
                "The ground under your feet is made firm, and the land round you is built as far as you can see.",
            ),
            Phase::Hall => (
                "Returning to the hall",
                "The world is put away, and the title room is made ready again.",
            ),
        }
    }
}

/// The phase reached: its place in [`Phase::ALL`] plus one, 0 before any.
static REACHED: AtomicU8 = AtomicU8::new(0);

/// The loading has come to `phase` (cheap: call it every frame of the phase).
pub fn tell(phase: Phase) {
    if REACHED.swap(phase as u8 + 1, Ordering::Relaxed) != phase as u8 + 1 {
        super::timeline::reached(phase);
    }
}

/// The phase the loading has come to.
pub(super) fn reached() -> Option<Phase> {
    let n = REACHED.load(Ordering::Relaxed) as usize;
    Phase::ALL.get(n.checked_sub(1)?).copied()
}

/// How long a phase's words stay at least (s): time to read them. A shorter
/// phase holds its line this long, and phases over by then are passed by.
const HOLD_S: f32 = 2.6;
/// How long the words take to come and to go (s).
const TURN_S: f32 = 0.3;

/// The words on the screen: whose they are and since when.
#[derive(Default)]
pub(super) struct Caption {
    shown: Option<(Phase, f32)>,
    /// When these words began to go.
    going: Option<f32>,
}

impl Caption {
    /// The words to draw at time `t` and how strongly (0 to 1), while the
    /// loading is at `now`.
    pub(super) fn step(&mut self, now: Option<Phase>, t: f32) -> Option<(Phase, f32)> {
        let Some((phase, since)) = self.shown else {
            self.shown = now.map(|p| (p, t));
            return now.map(|p| (p, 0.0));
        };
        if now != Some(phase) && self.going.is_none() && t - since >= HOLD_S - TURN_S {
            self.going = Some(t);
        }
        let coming = ((t - since) / TURN_S).clamp(0.0, 1.0);
        let Some(from) = self.going else {
            return Some((phase, coming));
        };
        let left = 1.0 - (t - from) / TURN_S;
        if left > 0.0 {
            return Some((phase, left.min(coming)));
        }
        *self = Caption::default();
        self.step(now, t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_phase_is_listed_in_its_place_and_explained() {
        for (i, p) in Phase::ALL.iter().enumerate() {
            assert_eq!(*p as usize, i, "{p:?}");
            let (name, what) = p.words();
            assert!(!name.is_empty() && what.ends_with('.'), "{p:?}");
            // One line at the skin's size, on a 4:3 screen too.
            assert!(what.chars().count() <= 100, "{p:?}: {what}");
        }
    }

    #[test]
    fn words_stay_long_enough_to_read_and_short_phases_are_passed_by() {
        let mut c = Caption::default();
        assert_eq!(c.step(None, 0.0), None);
        assert_eq!(c.step(Some(Phase::Ground), 1.0), Some((Phase::Ground, 0.0)));
        // Stonework and camps are over within the hold: the ground's words stay.
        for (now, t) in [(Phase::Stonework, 1.5), (Phase::Camps, 2.0), (Phase::Towns, 3.0)] {
            assert_eq!(c.step(Some(now), t), Some((Phase::Ground, 1.0)));
        }
        // They go, and the words of where the loading is now come.
        assert_eq!(c.step(Some(Phase::Towns), 3.4), Some((Phase::Ground, 1.0)));
        let (p, k) = c.step(Some(Phase::Towns), 3.55).unwrap();
        assert!(p == Phase::Ground && k > 0.0 && k < 1.0);
        assert_eq!(c.step(Some(Phase::Towns), 3.8), Some((Phase::Towns, 0.0)));
        // A long phase keeps its words for as long as it lasts.
        assert_eq!(c.step(Some(Phase::Towns), 60.0), Some((Phase::Towns, 1.0)));
    }
}
