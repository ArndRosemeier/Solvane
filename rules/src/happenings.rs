//! Gentle world events (`data/events.json`): what there is, and the calendar
//! that says which day has which. The calendar is a pure function of the
//! world clock, so a save, a host and its guests agree without a word; where
//! an event happens is the host's choice (`game/src/host_events.rs`) and
//! travels as a [`Happening`].
use crate::load::{err, LoadError};
use crate::rng::Rng;
use crate::world::WorldFile;
use serde::{Deserialize, Serialize};
use solvane_base::crater::Crater;
use std::collections::BTreeMap;

/// What can happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A star falls somewhere wild and leaves a crater, its metal and what
    /// came down with it.
    FallenStar,
}

impl Kind {
    pub const ALL: [Kind; 1] = [Kind::FallenStar];

    /// The word for it in ids and data.
    pub fn id(self) -> &'static str {
        match self {
            Kind::FallenStar => "fallen_star",
        }
    }
}

/// A day of the deck: an event, or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Card {
    Quiet,
    #[serde(untagged)]
    Event(Kind),
}

/// How a kind of event is told and when it may come.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindDef {
    pub name: String,
    pub about: String,
    /// The sky's hours it may begin in.
    pub hours: [f64; 2],
    /// How long it stays, in seconds of the world clock (real seconds).
    pub lasts_s: f64,
}

/// What a star is made of, for whoever takes it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metal {
    pub name: String,
    pub pieces: [u32; 2],
    /// What a piece is worth, in the coin a creature of the place's level carries.
    pub of_level_coin: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarDef {
    /// How far from the player it comes down, metres.
    pub from_m: [f32; 2],
    /// How long it is seen falling before it lands.
    pub falls_s: f64,
    pub radius_m: [f32; 2],
    pub depth_m: [f32; 2],
    /// How many craters a world keeps in its save.
    pub keep_craters: usize,
    /// The creature that came down with it.
    pub guardian: String,
    pub metal: Metal,
}

/// `data/events.json`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventsFile {
    #[serde(rename = "note")]
    _note: String,
    seed: u64,
    deck: Vec<Card>,
    /// Places no event may touch: x, z and how far round them, metres.
    pub clear: Vec<[f32; 3]>,
    pub kinds: BTreeMap<Kind, KindDef>,
    pub star: StarDef,
}

/// An event of the calendar: which day, what, and when it begins and ends
/// on the world clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Due {
    pub day: u64,
    pub kind: Kind,
    pub starts_s: f64,
    pub ends_s: f64,
}

/// An event under way: the host's word on where it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Happening {
    pub kind: Kind,
    /// Where it is, metres on the map, on the ground as it was before.
    pub at: [f32; 3],
    /// On the world clock, seconds.
    pub starts_s: f64,
    pub ends_s: f64,
    /// The level of what is found there.
    pub level: u32,
}

impl Happening {
    /// `fallen_star/51840`: the id of what belongs to it (its camp, its
    /// cache). There is one event at a time, so its beginning names it.
    pub fn id(&self) -> String {
        format!("{}/{}", self.kind.id(), self.starts_s as u64)
    }

    /// A number of its own.
    pub fn seed(&self) -> u64 {
        solvane_base::rng::name_hash(0x57A2, &self.id())
    }

    /// The crater a fallen star leaves.
    pub fn crater(&self, star: &StarDef) -> Option<Crater> {
        (self.kind == Kind::FallenStar).then(|| {
            let mut rng = Rng::new(self.seed());
            Crater {
                at: [self.at[0], self.at[2]],
                radius_m: rng.range(star.radius_m),
                depth_m: rng.range(star.depth_m),
                seed: rng.next_u64() as u32,
            }
        })
    }
}

/// What a world remembers of its events (in its save, and sent to guests).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventsState {
    /// What is under way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<Happening>,
    /// The last day that has had its event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub had: Option<u64>,
    /// Where stars have come down, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub craters: Vec<Crater>,
}

impl EventsState {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl EventsFile {
    /// The day's event, if it has one. The deck is dealt anew every round,
    /// and no event comes on two days running: a round ends on a quiet day,
    /// and one with two alike in a row is shuffled again (`validate` sees to
    /// it that some order is fine).
    pub fn of_day(&self, world: &WorldFile, day: u64) -> Option<Due> {
        let n = self.deck.len() as u64;
        let mut rng = Rng::new(self.seed ^ (day / n).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut round = self.deck.clone();
        loop {
            for i in (1..round.len()).rev() {
                round.swap(i, (rng.next_u64() % (i as u64 + 1)) as usize);
            }
            let alike = |p: &[Card]| p[0] == p[1] && p[0] != Card::Quiet;
            if round.last() == Some(&Card::Quiet) && !round.windows(2).any(alike) {
                break;
            }
        }
        let Card::Event(kind) = round[(day % n) as usize] else {
            return None;
        };
        let def = &self.kinds[&kind];
        let mut rng = Rng::new(self.seed ^ 0xDA1 ^ day.wrapping_mul(0xD1B5_4A32_D192_ED03));
        let [from, to] = def.hours.map(|h| world.world_s_at(day, h));
        let starts_s = from + (to - from) * f64::from(rng.f32());
        Some(Due {
            day,
            kind,
            starts_s,
            ends_s: starts_s + def.lasts_s,
        })
    }

    /// The event whose time it is at `clock_s`. One that began before
    /// midnight belongs to the day before.
    pub fn due(&self, world: &WorldFile, clock_s: f64) -> Option<Due> {
        let day = world.time_of(clock_s).0;
        (day.saturating_sub(1)..=day)
            .rev()
            .filter_map(|d| self.of_day(world, d))
            .find(|d| (d.starts_s..d.ends_s).contains(&clock_s))
    }

    /// Whether (x, z) keeps clear of the places no event may touch.
    pub fn allowed(&self, x: f32, z: f32) -> bool {
        self.clear
            .iter()
            .all(|&[cx, cz, r]| solvane_base::flat::dist([x, z], [cx, cz]) >= r)
    }

    pub(crate) fn validate(&self, world: &WorldFile, creature: impl Fn(&str) -> bool) -> Result<(), LoadError> {
        let of = |card: Card| self.deck.iter().filter(|&&c| c == card).count();
        if of(Card::Quiet) == 0 || (self.deck.iter()).any(|&c| c != Card::Quiet && of(c) * 2 > self.deck.len()) {
            return err("events.json: the deck needs a quiet day, and no event on more than half of its days");
        }
        for kind in Kind::ALL {
            let Some(d) = self.kinds.get(&kind) else {
                return err(format!("events.json: no `{}` among the kinds", kind.id()));
            };
            let [from, to] = d.hours.map(|h| world.world_s_at(0, h));
            if d.name.trim().is_empty() || d.about.trim().is_empty() {
                return err(format!("events.json `{}`: needs a name and words", kind.id()));
            }
            // Over before the next day's can begin: one at a time.
            if !(from < to && d.lasts_s > 60.0 && d.lasts_s < world.clock.day_s * 0.8) {
                return err(format!(
                    "events.json `{}`: hours must go forward from dawn, and it may last a minute to 0.8 of a day",
                    kind.id()
                ));
            }
        }
        let s = &self.star;
        let rising = |r: [f32; 2]| 0.0 < r[0] && r[0] <= r[1];
        if !(rising(s.from_m) && rising(s.radius_m) && rising(s.depth_m) && s.falls_s > 0.0) {
            return err("events.json star: distances, sizes and the fall must be more than 0");
        }
        if !(1..=32).contains(&s.keep_craters) || !(1..=s.metal.pieces[1]).contains(&s.metal.pieces[0]) {
            return err("events.json star: keeps 1 to 32 craters and holds some metal");
        }
        if !creature(&s.guardian) {
            return err(format!("events.json star: no creature `{}`", s.guardian));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::test_rules;

    #[test]
    fn a_calendar_has_one_event_at_a_time_and_never_the_same_twice_running() {
        let r = test_rules();
        let days: Vec<_> = (0..400).map(|d| r.events.of_day(&r.world, d)).collect();
        for pair in days.windows(2) {
            if let [Some(a), Some(b)] = pair {
                assert_ne!(a.kind, b.kind, "day {} and the next", a.day);
                assert!(a.ends_s <= b.starts_s, "day {} runs into the next", a.day);
            }
        }
        let busy = days.iter().flatten().count();
        assert!((80..=360).contains(&busy), "{busy} events in 400 days");
        for d in days.iter().flatten() {
            assert_eq!(r.events.due(&r.world, d.starts_s + 1.0), Some(*d));
            assert_eq!(r.events.due(&r.world, d.ends_s + 1.0), None);
            let hour = r.world.hour_of(d.starts_s);
            let [from, to] = r.events.kinds[&d.kind].hours;
            assert!((from..=to).contains(&hour), "{:?} at {hour}", d.kind);
        }
    }
}
