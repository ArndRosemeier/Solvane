//! Something big, now and then (`great` in a region file): a list of things
//! that may cross the region's wild, of which the world's seed and the clock
//! draw one for a day, or none. This is the draw alone; which way it goes, and
//! that it goes, is the host's (`game/src/host_great.rs`).

use crate::noise::{hash3, Rng};
use crate::times::{out_at, time_faults, Sky};
use serde::Deserialize;
use std::collections::BTreeMap;

/// The most days on which a region may see something: most days have none.
const OFTEN: f32 = 0.45;
/// The biggest band there is.
const BAND: usize = 16;

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Great {
    #[serde(default)]
    pub note: String,
    /// The share of days on which something comes, up to 0.45.
    pub often: f32,
    /// What may come, at least two: never the same twice in a row.
    pub may: Vec<Sight>,
}

/// One thing that may happen.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Sight {
    /// Its name in this list.
    pub id: String,
    pub what: What,
    /// Creatures or named enemies of the bestiary: one alone, or a band in its order.
    pub who: Vec<String>,
    /// Whom they meet and fight (`fights`): the same kind of list.
    #[serde(default)]
    pub foes: Vec<String>,
    /// How often it is drawn, against the others.
    pub weight: f32,
    /// When it may set out: hours and skies (`times.rs`).
    pub times: Vec<String>,
    /// How far apart those of a band walk (m).
    #[serde(default = "apart")]
    pub apart_m: f32,
    /// It comes only to people near this place.
    #[serde(default)]
    pub round: Option<Round>,
}

/// Near a place of the map.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Round {
    pub place: String,
    pub m: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum What {
    /// It walks across the land from one side to another, together, and is gone.
    Crosses,
    /// It flies over, high up, one alone. Whoever stays in the open under it, it comes down on.
    FliesOver,
    /// Two come from two sides of the land, `who` and their `foes`, meet and fight. Whoever is left
    /// walks on.
    Fights,
    /// The ground shakes, and it breaks up through it not far from somebody. From there it walks
    /// off across the land.
    ComesUp,
}

fn apart() -> f32 {
    3.0
}

/// Whether it may set out at `hour` under some sky. The host asks for the one there is.
fn suits(times: &[String], hour: f32) -> bool {
    let clear = Sky::default();
    let skies = [clear, Sky { fog: true, ..clear }, Sky { rain: true, ..clear }, Sky { rain: true, storm: true, ..clear }, Sky { snow: true, ..clear }];
    skies.into_iter().any(|sky| out_at(times, hour, sky))
}

/// What a day has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn<'a> {
    pub day: u64,
    pub sight: &'a Sight,
    /// The hour it sets out at the earliest.
    pub hour: f32,
}

impl PartialEq for Sight {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Great {
    /// What comes on `day`, if anything does: the same for everybody.
    pub fn of_day(&self, seed: u64, region: &str, day: u64) -> Option<Drawn<'_>> {
        let own = solvane_base::rng::name_hash(seed, region);
        let mut last = None;
        for d in 0..=day {
            let mut rng = Rng::new(hash3(own, d as i64, 0x64EA7));
            if rng.f32() >= self.often {
                continue;
            }
            let open = || self.may.iter().enumerate().filter(|(i, _)| last != Some(*i));
            let mut pick = rng.f32() * open().map(|(_, s)| s.weight).sum::<f32>();
            let drawn = open().find(|(_, s)| {
                pick -= s.weight;
                pick <= 0.0
            });
            let (i, sight) = drawn.or_else(|| open().last())?;
            last = Some(i);
            if d == day {
                // The first hour that suits it, looking on from one picked by chance.
                let from = rng.f32() * 24.0;
                let hour = (0..48).map(|k| (from + k as f32 * 0.5) % 24.0).find(|h| suits(&sight.times, *h))?;
                return Some(Drawn { day, sight, hour });
            }
        }
        None
    }

    /// What is wrong with it, for the loader.
    fn faults(&self, region: &str, is_place: &dyn Fn(&str) -> bool) -> Vec<String> {
        let mut why = vec![];
        if !(self.often > 0.0 && self.often <= OFTEN) {
            why.push(format!("region {region}: great often {} (more than 0, up to {OFTEN})", self.often));
        }
        if self.may.len() < 2 {
            why.push(format!("region {region}: great needs two things, so that none comes twice in a row"));
        }
        for (i, s) in self.may.iter().enumerate() {
            let mut bad = |what: &str| why.push(format!("region {region}: great {}: {what}", s.id));
            if self.may[..i].contains(s) {
                bad("there are two of them");
            }
            if s.weight <= 0.0 {
                bad("weight must be more than 0");
            }
            if s.who.is_empty() || s.who.len() > BAND {
                bad("one to sixteen in who");
            }
            if s.foes.is_empty() == (s.what == What::Fights) || s.foes.len() > BAND {
                bad("what fights, and nothing else, has one to sixteen in foes");
            }
            if s.what == What::FliesOver && s.who.len() != 1 {
                bad("only one alone flies over");
            }
            if s.round.as_ref().is_some_and(|r| !is_place(&r.place) || r.m < 100.0) {
                bad("round needs a place of the map, and 100 m or more");
            }
            if s.times.is_empty() {
                bad("it has no times");
            }
            time_faults(&s.times).iter().for_each(|f| bad(f));
        }
        why
    }
}

/// Every region's list is sound.
pub(super) fn check(regions: &BTreeMap<String, super::RegionLife>, map: &crate::world::WorldMap) -> Result<(), crate::AreaError> {
    let is_place = |id: &str| map.places.iter().any(|p| p.id == id);
    let why: Vec<String> = regions.iter().filter_map(|(id, r)| Some(r.great.as_ref()?.faults(id, &is_place))).flatten().collect();
    if why.is_empty() { Ok(()) } else { Err(crate::AreaError(why.join("; "))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_days_have_something_and_never_the_same_twice_in_a_row() {
        let one = |id: &str, weight| Sight { id: id.into(), what: What::Crosses, who: vec!["x".into()], foes: vec![], weight, times: vec!["night".into()], apart_m: apart(), round: None };
        let great = Great { note: String::new(), often: 0.25, may: vec![one("a", 6.0), one("b", 1.0), one("c", 1.0)] };
        assert!(great.faults("here", &|_| true).is_empty());
        let drawn: Vec<_> = (0..400).filter_map(|d| great.of_day(7, "here", d)).collect();
        assert!((60..140).contains(&drawn.len()), "{} of 400 days", drawn.len());
        assert!(drawn.windows(2).all(|w| w[0].sight.id != w[1].sight.id));
        assert!(drawn.iter().all(|d| suits(&d.sight.times, d.hour)));
        for id in ["a", "b", "c"] {
            assert!(drawn.iter().any(|d| d.sight.id == id), "{id} never comes");
        }
        assert_ne!(drawn[..20], (0..400).filter_map(|d| great.of_day(7, "there", d)).collect::<Vec<_>>()[..20]);
        let alone = Great { may: vec![one("a", 1.0)], often: 0.9, ..great };
        assert_eq!(alone.faults("here", &|_| true).len(), 2);
        let lost = Sight { what: What::FliesOver, who: vec!["x".into(); 2], round: Some(Round { place: "nowhere".into(), m: 500.0 }), ..one("c", 1.0) };
        let lost = Great { may: vec![one("a", 1.0), lost], often: 0.2, note: String::new() };
        assert_eq!(lost.faults("here", &|_| false).len(), 2);
        let (alone, met) = (Sight { what: What::Fights, ..one("b", 1.0) }, Sight { foes: vec!["y".into()], ..one("c", 1.0) });
        let odd = Great { may: vec![alone, met], often: 0.2, note: String::new() };
        assert_eq!(odd.faults("here", &|_| true).len(), 2);
    }
}
