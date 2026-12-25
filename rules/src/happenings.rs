//! Gentle world events (`data/events.json`): what there is, and the calendar
//! that says which day has which. The calendar is a pure function of the
//! world clock, so a save, a host and its guests agree without a word; where
//! an event happens is the host's choice (`game/src/host_events.rs`) and
//! travels as a [`Happening`].
mod herd;
mod moons;
mod ship;
mod stag;
mod whales;

pub use herd::{Beast, Drove, Herd, HerdDef, Hunters, Stride, Way};
pub(crate) use moons::SkyFile;
pub use moons::{MoonNightDef, MoonPath};
pub use ship::{Berth, Landing, ShipDef};
pub use stag::{Leg, StagDef};
pub use whales::{Move, Pod, PodDef, Pose, Whale};

use crate::load::{err, LoadError};
use crate::rng::Rng;
use crate::world::WorldFile;
use serde::{Deserialize, Serialize};
use solvane_base::crater::Crater;
use solvane_base::ease::smoothstep;
use solvane_base::tide::Ebb;
use std::collections::BTreeMap;

/// What can happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A star falls somewhere wild and leaves a crater, its metal and what
    /// came down with it.
    FallenStar,
    /// The sea draws back from a wild shore, bares what lies on its bed for
    /// a while, and comes back.
    LowTide,
    /// A great herd crosses open country, with hunters at its edge.
    Migration,
    /// The two moons stand together: rare flowers open and the wonders shine
    /// brighter until dawn. The sky brings it, not the deck.
    MoonNight,
    /// A white stag waits for whoever follows it, and leads them to a hoard.
    WhiteStag,
    /// A pod of great whales passes along a coast.
    WhalePassage,
    /// A merchant ship from far off anchors near a harbour, and its captain
    /// sells on the strand what no one else has.
    MerchantShip,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::FallenStar,
        Kind::LowTide,
        Kind::Migration,
        Kind::MoonNight,
        Kind::WhiteStag,
        Kind::WhalePassage,
        Kind::MerchantShip,
    ];

    /// The word for it in ids and data.
    pub fn id(self) -> &'static str {
        match self {
            Kind::FallenStar => "fallen_star",
            Kind::LowTide => "low_tide",
            Kind::Migration => "migration",
            Kind::MoonNight => "moon_night",
            Kind::WhiteStag => "white_stag",
            Kind::WhalePassage => "whale_passage",
            Kind::MerchantShip => "merchant_ship",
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
    /// What it has to have near a player, for the cheat menu.
    pub needs: String,
    /// The sky's hours it may begin in.
    pub hours: [f64; 2],
    /// How long it stays, in seconds of the world clock (real seconds).
    pub lasts_s: f64,
}

/// Goods an event leaves for whoever takes them: star metal, pearls.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Riches {
    pub id: String,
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
    pub metal: Riches,
}

/// A shore the sea can draw back from: what lies on its bed, always there
/// and under water at any other time.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shore {
    /// Where on the coast it is, for whoever reads the data.
    pub id: String,
    /// The low cave with the chest: x, z and the way its mouth looks, degrees.
    pub cave: [f32; 3],
    /// The wreck: x, z and the way its bow points.
    pub wreck: [f32; 3],
    /// What has made its home there, one for each entry.
    pub keepers: Vec<String>,
}

/// How low the lowest tide is, and where it can be.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TideDef {
    /// How far the sea falls, metres.
    pub drops_m: f32,
    /// How long it takes to go, and to come back.
    pub turns_s: f64,
    /// It comes to a shore only when a player is this near.
    pub within_m: f32,
    /// The sea is low this near the shore's middle and as ever beyond the
    /// second distance, metres.
    pub reach_m: [f32; 2],
    /// What lies in the chest beside its one piece of gear.
    pub pearls: Riches,
    pub shores: Vec<Shore>,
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
    pub tide: TideDef,
    pub herd: HerdDef,
    pub moons: MoonNightDef,
    pub stag: StagDef,
    pub pod: PodDef,
    pub ship: ShipDef,
    /// The paths of the two moons, from `looks/light.json`.
    #[serde(skip)]
    pub(crate) moon_paths: Vec<MoonPath>,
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
    /// The way it goes, if it goes anywhere: a herd's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub way: Vec<[f32; 2]>,
    /// How far along it a stag has been followed.
    #[serde(default, skip_serializing_if = "unmoved")]
    pub leg: Leg,
    /// On the world clock, seconds.
    pub starts_s: f64,
    pub ends_s: f64,
    /// The level of what is found there.
    pub level: u32,
}

fn unmoved(leg: &Leg) -> bool {
    *leg == Leg::default()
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
        let kind = if self.moons.meet(&self.moon_paths, day) {
            Kind::MoonNight
        } else {
            self.dealt(day)?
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

    /// The card the deck deals to a day.
    fn dealt(&self, day: u64) -> Option<Kind> {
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
        match round[(day % n) as usize] {
            Card::Event(kind) => Some(kind),
            Card::Quiet => None,
        }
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

    /// The herd of a migration.
    pub fn herd(&self, now: &Happening) -> Option<Herd> {
        (now.kind == Kind::Migration && now.way.len() > 1).then(|| Herd::new(now, &self.herd))
    }

    /// The pod of a whale passage.
    pub fn pod(&self, now: &Happening) -> Option<Pod> {
        (now.kind == Kind::WhalePassage && now.way.len() > 1).then(|| Pod::new(now, &self.pod))
    }

    /// The shore a low tide has bared.
    pub fn shore(&self, now: &Happening) -> Option<&Shore> {
        (self.tide.shores.iter())
            .filter(|_| now.kind == Kind::LowTide)
            .find(|s| s.cave[0] == now.at[0] && s.cave[1] == now.at[2])
    }

    /// How low the sea is at `clock_s`, and where: nothing but at a low tide.
    pub fn ebb(&self, now: Option<&Happening>, clock_s: f64) -> Ebb {
        let Some(now) = now.filter(|n| n.kind == Kind::LowTide) else {
            return Ebb::default();
        };
        let t = &self.tide;
        let out = ((clock_s - now.starts_s).min(now.ends_s - clock_s) / t.turns_s) as f32;
        Ebb {
            at: [now.at[0], now.at[2]],
            by_m: t.drops_m * smoothstep(0.0, 1.0, out),
            reach_m: t.reach_m,
        }
    }

    pub(crate) fn validate(
        &self,
        world: &WorldFile,
        creature: impl Fn(&str) -> bool,
    ) -> Result<(), LoadError> {
        let of = |card: Card| self.deck.iter().filter(|&&c| c == card).count();
        if of(Card::Quiet) == 0
            || (self.deck.iter()).any(|&c| c != Card::Quiet && of(c) * 2 > self.deck.len())
        {
            return err("events.json: the deck needs a quiet day, and no event on more than half of its days");
        }
        for kind in Kind::ALL {
            let Some(d) = self.kinds.get(&kind) else {
                return err(format!("events.json: no `{}` among the kinds", kind.id()));
            };
            let [from, to] = d.hours.map(|h| world.world_s_at(0, h));
            if [&d.name, &d.about, &d.needs]
                .iter()
                .any(|text| text.trim().is_empty())
            {
                return err(format!(
                    "events.json `{}`: needs a name and words",
                    kind.id()
                ));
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
        if !(1..=32).contains(&s.keep_craters) {
            return err("events.json star: keeps 1 to 32 craters");
        }
        for r in [
            &s.metal,
            &self.tide.pearls,
            &self.moons.petals,
            &self.stag.hoard,
        ] {
            if !(1..=r.pieces[1]).contains(&r.pieces[0])
                || r.of_level_coin <= 0.0
                || r.id.is_empty()
                || r.name.is_empty()
            {
                return err(format!(
                    "events.json: `{}` needs an id, a name, pieces and a worth",
                    r.name
                ));
            }
        }
        if !creature(&s.guardian) {
            return err(format!("events.json star: no creature `{}`", s.guardian));
        }
        self.moons.validate(&self.moon_paths)?;
        self.stag.validate()?;
        self.pod.validate(self.kinds[&Kind::WhalePassage].lasts_s)?;
        self.ship
            .validate(self.kinds[&Kind::MerchantShip].lasts_s)?;
        self.herd
            .validate(self.kinds[&Kind::Migration].lasts_s, &creature)?;
        self.validate_tide(creature)
    }

    fn validate_tide(&self, creature: impl Fn(&str) -> bool) -> Result<(), LoadError> {
        let t = &self.tide;
        let lasts = self.kinds[&Kind::LowTide].lasts_s;
        if !((0.5..=4.0).contains(&t.drops_m) && t.turns_s >= 30.0 && lasts > t.turns_s * 3.0) {
            return err("events.json tide: falls 0.5 to 4 m, in half a minute or more, and stays low a while");
        }
        if !(0.0 < t.reach_m[0] && t.reach_m[0] < t.reach_m[1] && t.within_m > 0.0) {
            return err("events.json tide: distances must be more than 0 and rise");
        }
        if t.shores.is_empty() {
            return err("events.json tide: needs a shore");
        }
        for s in &t.shores {
            if solvane_base::flat::dist([s.cave[0], s.cave[1]], [s.wreck[0], s.wreck[1]]) > 120.0 {
                return err(format!(
                    "events.json tide `{}`: the wreck lies far from the cave",
                    s.id
                ));
            }
            if let Some(odd) = s.keepers.iter().find(|k| !creature(k)) {
                return err(format!("events.json tide `{}`: no creature `{odd}`", s.id));
            }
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
                assert!(
                    a.ends_s <= b.starts_s,
                    "{:?} runs into {:?} of the next day",
                    a,
                    b
                );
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

    #[test]
    fn the_moons_meet_now_and_then_and_never_two_nights_running() {
        let r = test_rules();
        let nights: Vec<u64> = (0..400)
            .filter(|&d| r.events.moons.meet(&r.events.moon_paths, d))
            .collect();
        assert!((12..=40).contains(&nights.len()), "{nights:?}");
        assert!(nights.windows(2).all(|p| p[1] - p[0] >= 8), "{nights:?}");
        // The night is over before the next day's event may begin.
        let due = r.events.of_day(&r.world, nights[0]).unwrap();
        assert_eq!(due.kind, super::Kind::MoonNight);
        assert!(
            (4.0..6.0).contains(&r.world.hour_of(due.ends_s)),
            "until {}",
            r.world.hour_of(due.ends_s)
        );
        let open = |s: f64| r.events.moons.open(due.starts_s, due.ends_s, s);
        assert_eq!(
            [
                open(due.starts_s),
                open(due.starts_s + 300.0),
                open(due.ends_s)
            ],
            [0.0, 1.0, 0.0]
        );
    }

    #[test]
    fn a_low_tide_goes_out_stays_and_is_back_when_it_ends() {
        use super::{Happening, Kind};
        let e = &test_rules().events;
        let [x, z, _] = e.tide.shores[0].cave;
        let now = Happening {
            kind: Kind::LowTide,
            at: [x, -1.5, z],
            way: vec![],
            leg: super::Leg::default(),
            starts_s: 1000.0,
            ends_s: 1000.0 + e.kinds[&Kind::LowTide].lasts_s,
            level: 5,
        };
        let ebb = |clock_s: f64| e.ebb(Some(&now), clock_s).by_m;
        assert_eq!(e.shore(&now).map(|s| &s.id), Some(&e.tide.shores[0].id));
        assert_eq!([ebb(1000.0), ebb(now.ends_s), ebb(0.0)], [0.0; 3]);
        assert_eq!(ebb(1000.0 + e.tide.turns_s), e.tide.drops_m);
        assert_eq!(ebb(now.ends_s - e.tide.turns_s), e.tide.drops_m);
        assert_eq!(e.ebb(None, 1500.0).by_m, 0.0);
    }
}
