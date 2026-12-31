//! Trails in the open land (`trails` in a region's file; docs/overland/PRINCIPLES.md,
//! principle 8): somebody has gone by here, and whoever has the eyes for it can
//! follow the prints to a named beast, a lair, something buried or a hidden place.
//!
//! A region's file says who made a trail and where it may end. The rest is
//! worked out here, from the world's seed and its clock: when the trail lies on
//! the land ([`Trail::round`]), which of its ends it leads to, and the way there
//! ([`Trail::way`]). Every machine works out the same, so nothing is sent or saved.

use super::{along, dist, land_level, make, walk_ok, LevelField, LevelsOf, LifeData, PlannedCamp, StarterRings};
use crate::continent::Continent;
use crate::noise::{fbm2, hash3, Rng};
use crate::world::{Region, WorldMap, P2};
use serde::Deserialize;
use solvane_base::flat;

/// One trail of a region.
#[derive(Clone, Debug, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Trail {
    /// Its name among the region's trails, never changed once it is out.
    pub id: String,
    #[serde(default)]
    pub note: String,
    /// Who made it: a creature that lives in the region (`data/bestiary.json`),
    /// a named beast, or `people`.
    pub maker: String,
    /// What the reader calls them ("smugglers"). Needed for `people`; a
    /// creature goes by its own name.
    #[serde(default)]
    pub who: Option<String>,
    /// How many went by, from..to.
    #[serde(default = "alone")]
    pub count: [u32; 2],
    /// What they leave on the ground. A light leaves nothing.
    #[serde(default)]
    pub prints: Vec<Print>,
    /// What they leave beside it here and there.
    #[serde(default)]
    pub signs: Vec<Sign>,
    /// The cunning it takes to see the trail at all.
    pub cunning: TrailCunning,
    /// Where it may end (x, z): each time it is made anew the next one's turn.
    pub to: Vec<P2>,
    /// How long it is, m (`TrailRules::length_m`).
    #[serde(default)]
    pub length_m: Option<f32>,
    /// Something is buried again at the ends that were dug up, every so many hours of the game's
    /// clock. Without it what was dug up stays dug up.
    #[serde(default)]
    pub fills_h: Option<f64>,
    /// Not prints but a light over the land, out by night and for everybody to see: it goes ahead
    /// of whoever comes near it, along the way to the end.
    #[serde(default)]
    pub light: Option<Light>,
    /// What waits at the end.
    pub leads: Lead,
}

/// How a light behaves that leads somebody. That is how one tells where it leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "lowercase")]
pub enum Light {
    /// It waits for whoever stands still: something lies at its end.
    Patient,
    /// It comes back for them: something at its end is hungry.
    Eager,
}

fn alone() -> [u32; 2] {
    [1, 1]
}

/// A sort of print.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "lowercase")]
pub enum Print {
    /// A pad and toes: cats, wolves, bears.
    Paw,
    /// Three long toes: birds, drakes, lizards.
    Claw,
    /// Two halves: boars, deer, goats.
    Hoof,
    /// The sole of a boot.
    Boot,
    /// Something heavy was dragged.
    Drag,
    /// Something without legs went by.
    Slither,
}

/// A thing left beside a trail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "lowercase")]
pub enum Sign {
    Hair,
    Dung,
    Twig,
    Blood,
}

/// How much cunning a trail asks for. Whoever has less sees nothing of it.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(untagged)]
pub enum TrailCunning {
    /// A step for the level of the land it lies on (`data/perception.json` `tracks`).
    Step(TrailStep),
    /// The number itself.
    Number(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "lowercase")]
pub enum TrailStep {
    /// Most who are as strong as the land see it.
    Easy,
    /// The sharp-eyed classes do.
    Sharp,
    /// A thief does, others only once they have outgrown the land.
    Rare,
}

/// What waits at the end of a trail.
#[derive(Clone, Debug, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields, rename_all = "lowercase")]
pub enum Lead {
    /// A rare named beast (`data/bestiary.json` `bosses`), there only while
    /// the trail is.
    Named(String),
    /// A camp by its recipe (`data/areas/camps`), there only while the trail is.
    Lair(String),
    /// Something under the ground, by what the finder calls it ("Smugglers'
    /// crate"). Its disturbed earth is there for everybody to see, always.
    Buried(String),
    /// A place that is there anyway: a ledge, a grotto. The text says which.
    Place(String),
}

/// `data/world/trails.json`: what all trails have in common.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct TrailRules {
    pub note: String,
    /// Hours of the game's clock from one time a trail is made to the next.
    pub every_h: f32,
    /// For how many of them it can be read.
    pub lies_h: f32,
    pub time_note: String,
    pub length_m: f32,
    pub length_note: String,
    /// Shorter than this it is no trail.
    pub least_m: f32,
    /// How far the way swings to either side, and over how many metres.
    pub bend_deg: f32,
    pub bend_m: f32,
    pub bend_note: String,
    /// The hour of the day at which the lights come out that lead somebody, and for how many.
    pub light_from_h: f32,
    pub light_lies_h: f32,
    pub light_note: String,
}

/// One time a trail lies on the land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    /// Which time it is, counted from the world's first day.
    pub n: u64,
    /// Which of the trail's ends it leads to.
    pub end: usize,
    /// How old it is: 0 just made, 1 about to go.
    pub age: f32,
    /// How many went by.
    pub count: u32,
}

/// Metres between two points of a way.
const STEP_M: f32 = 5.0;
/// Sides a trail may come from before the land counts as too narrow for it.
const SIDES: u64 = 24;
/// How often it goes round all of them where the land is steep.
const TRIES: u64 = 12;

impl Trail {
    fn seed(&self, seed: u64, round: u64) -> u64 {
        hash3(solvane_base::rng::name_hash(seed, &self.id), round as i64, 0x7_2A11)
    }

    /// The time it lies on the land now, if it does: `clock_s` is the world's
    /// clock and `day_s` how long one of its days takes.
    pub fn round(&self, rules: &TrailRules, seed: u64, clock_s: f64, day_s: f64) -> Option<Round> {
        let hour = clock_s / day_s * 24.0;
        let own = || Rng::new(self.seed(seed, 0)).f32() as f64;
        let (every, lies, shift) = match self.light {
            // Every night another end. (The day before the first has a night, too.)
            Some(_) => (24.0, rules.light_lies_h, 1.0 - f64::from(rules.light_from_h) / 24.0),
            None => (rules.every_h as f64, rules.lies_h, own()),
        };
        let at = hour / every + shift;
        let n = at.floor();
        let age = ((at - n) * every / f64::from(lies)) as f32;
        let n = n as u64;
        (age < 1.0).then(|| Round {
            n,
            end: (n as usize) % self.to.len(),
            age,
            count: self.count[0] + (self.seed(seed, n + 1) % (self.count[1] - self.count[0] + 1) as u64) as u32,
        })
    }

    /// The way of its `n`th time to `end`, from its first print to its last, a
    /// point every few metres: over open ground a walker can take, off the
    /// roads, and only where `may` says so. `None` where the land leaves no
    /// room for a trail. It asks for the height of the ground a few thousand
    /// times: work for a thread beside the frame.
    pub fn way(&self, rules: &TrailRules, c: &Continent, seed: u64, n: u64, end: usize, may: &dyn Fn(P2) -> bool) -> Option<Vec<P2>> {
        let ok = |p: P2| may(p) && walk_ok(c, p, None);
        self.way_over(rules, seed, n, end, &ok)
    }

    fn way_over(&self, rules: &TrailRules, seed: u64, n: u64, end: usize, ok: &dyn Fn(P2) -> bool) -> Option<Vec<P2>> {
        let own = self.seed(seed, n + 1);
        let long = self.length_m.unwrap_or(rules.length_m);
        let first = Rng::new(own).f32() * 360.0;
        let mut best: Vec<P2> = vec![];
        let lasts = |way: &[P2]| {
            let far = way.last().map_or(0.0, |p| dist(*p, self.to[end]));
            way.len() as f32 * STEP_M >= rules.least_m && far >= rules.least_m * 0.6
        };
        for side in 0..SIDES * TRIES {
            // Once round is enough where it is open; in steep land it bends otherwise and tries again.
            if side >= SIDES && lasts(&best) {
                break;
            }
            // Every other side in turn, so a blocked one is left behind at once.
            let yaw = first + side as f32 * 360.0 * 7.0 / SIDES as f32 + (side / SIDES) as f32 * 4.0;
            let way = back_from(self.to[end], yaw, long, rules, own ^ side, ok);
            if way.len() > best.len() {
                best = way;
            }
            if best.len() as f32 * STEP_M >= long * 0.8 {
                break;
            }
        }
        let found = lasts(&best);
        best.reverse();
        found.then_some(best)
    }

    fn faults(&self, region: &Region, map: &WorldMap, starters: &StarterRings) -> Vec<String> {
        let mut why = vec![];
        let mut fault = |bad: bool, what: String| {
            if bad {
                why.push(format!("region {}: trail {}: {what}", region.id, self.id));
            }
        };
        fault(self.id.is_empty(), "an id".into());
        fault(self.count[0] == 0 || self.count[0] > self.count[1] || self.count[1] > 12, "count 1 <= from <= to <= 12".into());
        fault(self.prints.is_empty() != self.light.is_some(), "at least one sort of prints, or a `light` that leaves none".into());
        fault(self.maker == "people" && self.who.is_none(), "`people` need a `who` (what the reader calls them)".into());
        fault(matches!(self.cunning, TrailCunning::Number(n) if !(n > 0.0 && n < 200.0)), "cunning easy, sharp, rare or a number up to 200".into());
        fault(self.length_m.is_some_and(|m| !(150.0..=800.0).contains(&m)), "length_m 150..800".into());
        fault(self.fills_h.is_some_and(|h| !(h >= 12.0) || !matches!(self.leads, Lead::Buried(_))), "fills_h of 12 or more, and only for something buried".into());
        fault(self.to.is_empty(), "at least one end (`to`)".into());
        for p in &self.to {
            fault(!map.on_land(*p), format!("its end {p:?} is not on land"));
            fault(starters.near_town(map, *p), format!("its end {p:?} is in the innermost band of a start town's ring, where nothing is hidden"));
        }
        let (Lead::Named(end) | Lead::Lair(end) | Lead::Buried(end) | Lead::Place(end)) = &self.leads;
        fault(end.is_empty(), "leads to something with a name".into());
        why
    }
}

/// A way out from `end` towards `yaw`, swinging as it goes, until it is `long`
/// or the land gives out.
fn back_from(end: P2, yaw: f32, long: f32, rules: &TrailRules, seed: u64, ok: &dyn Fn(P2) -> bool) -> Vec<P2> {
    let mut way = vec![end];
    let mut at = end;
    let steps = (long / STEP_M) as usize;
    for i in 0..steps {
        let swing = fbm2(seed, i as f32 * STEP_M / rules.bend_m, 0.5, 2) * rules.bend_deg;
        // Straight on if it can, else round whatever stands in the way.
        let next = [0.0, 25.0, -25.0, 50.0, -50.0, 75.0, -75.0].iter().find_map(|turn| {
            let [x, z] = flat::toward(yaw + swing + turn);
            let to = [at[0] + x * STEP_M, at[1] + z * STEP_M];
            let clear = along(at, to).skip(1).all(ok);
            clear.then_some(to)
        });
        let Some(next) = next else { break };
        way.push(next);
        at = next;
    }
    way
}

impl TrailRules {
    fn faults(&self) -> Option<String> {
        let ok = self.lies_h > 0.0
            && self.every_h > self.lies_h
            && self.least_m > 0.0
            && self.length_m >= self.least_m
            && (0.0..=80.0).contains(&self.bend_deg)
            && self.bend_m >= 10.0
            && (0.0..24.0).contains(&self.light_from_h)
            && self.light_lies_h > 0.0
            && self.light_lies_h < 24.0;
        (!ok).then(|| "trails.json: 0 < lies_h < every_h, 0 < least_m <= length_m, bend_deg 0..80, bend_m >= 10, light hours within a day".into())
    }
}

impl StarterRings {
    /// Whether `p` lies in a start town or the innermost band of its ring:
    /// newcomers meet nothing hidden there.
    pub fn near_town(&self, map: &WorldMap, p: P2) -> bool {
        let first = self.bands.first().map_or(0.0, |b| b.to_m);
        map.places.iter().filter(|t| self.towns.contains_key(&t.id)).any(|t| {
            dist(t.at, p) < t.footprint_m.unwrap_or(0.0) + self.inner_m + first
        })
    }
}

impl LifeData {
    /// What is wrong with the trails as the files tell them.
    pub(super) fn trail_faults(&self, map: &WorldMap) -> Vec<String> {
        let mut why: Vec<String> = self.trails.faults().into_iter().collect();
        for region in &map.regions {
            let Some(life) = self.regions.get(&region.id) else { continue };
            for (i, t) in life.trails.iter().enumerate() {
                why.extend(t.faults(region, map, &self.starters));
                if life.trails[..i].iter().any(|o| o.id == t.id) {
                    why.push(format!("region {}: two trails {}", region.id, t.id));
                }
                match &t.leads {
                    Lead::Lair(recipe) if !self.recipes.contains_key(recipe) => {
                        why.push(format!("region {}: trail {}: no camp recipe {recipe}", region.id, t.id))
                    }
                    _ => {}
                }
            }
        }
        why
    }

    /// All trails, with the region each belongs to.
    pub fn all_trails(&self) -> impl Iterator<Item = (&str, &Trail)> {
        self.regions.iter().flat_map(|(id, r)| r.trails.iter().map(move |t| (id.as_str(), t)))
    }

    /// Who lives at the end `at` of a trail that leads to a lair: a camp of
    /// `recipe` at the level of its land. `None` where that kind does not fit.
    pub fn lair(&self, c: &Continent, field: &LevelField, levels: LevelsOf, recipe: &str, at: P2, seed: u64) -> Option<PlannedCamp> {
        let ri = c.region_index(at[0], at[1]);
        let level = land_level(field, c, at);
        make(c, field, self.recipes.get(recipe)?, &c.map.regions[ri], ri, 0, at, level, seed, levels, None, None)
    }

    /// Where a trail may lie: not in the innermost band of a start town's ring.
    pub fn trail_ground<'a>(&'a self, map: &'a WorldMap) -> impl Fn(P2) -> bool + 'a {
        move |p| !self.starters.near_town(map, p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> TrailRules {
        serde_json::from_str(&std::fs::read_to_string(solvane_base::repo::data().join("world/trails.json")).unwrap()).unwrap()
    }

    fn trail() -> Trail {
        serde_json::from_str(
            r#"{"id":"cat","maker":"cat","count":[1,3],"prints":["paw"],"cunning":"sharp",
                "to":[[0,0],[500,0]],"leads":{"named":"tom"}}"#,
        )
        .unwrap()
    }

    #[test]
    fn a_trail_goes_and_comes_back_to_the_next_of_its_ends() {
        let (r, t, day) = (rules(), trail(), 4320.0);
        assert_eq!(t.cunning, TrailCunning::Step(TrailStep::Sharp));
        let every = r.every_h as f64 / 24.0 * day;
        let step = every / 40.0;
        let seen: Vec<_> = (0..400).map(|i| t.round(&r, 9, i as f64 * step, day)).collect();
        let there = seen.iter().flatten().count() as f32 / seen.len() as f32;
        assert!((there - r.lies_h / r.every_h).abs() < 0.05, "{there}");
        for w in seen.windows(2) {
            if let [Some(a), Some(b)] = w {
                assert!(if a.n == b.n { b.age > a.age && a.end == b.end } else { b.end != a.end }, "{a:?} {b:?}");
            }
        }
        assert!(seen.iter().flatten().all(|x| (1..=3).contains(&x.count) && x.age < 1.0));
        assert_eq!(seen[7], t.round(&r, 9, 7.0 * step, day));
    }

    #[test]
    fn a_light_is_out_by_night_and_leads_elsewhere_the_next() {
        let (r, day) = (rules(), 4320.0);
        let t = Trail { light: Some(Light::Eager), prints: vec![], ..trail() };
        let at = |hours: f64| t.round(&r, 9, hours / 24.0 * day, day);
        assert!(at(12.0).is_none() && at(36.0).is_none());
        let (early, late, next) = (at(47.0).unwrap(), at(49.0).unwrap(), at(71.0).unwrap());
        assert!(early.n == late.n && early.age < late.age, "one night, over midnight");
        assert!(early.end != next.end);
        assert!(at(1.0).is_some(), "the first night of the world, too");
    }

    #[test]
    fn a_way_bends_round_what_blocks_it_and_ends_where_it_should() {
        let (r, t) = (rules(), trail());
        // A lake beside the end, and nothing beyond 400 m.
        let ok = |p: P2| dist(p, [40.0, 30.0]) > 35.0 && dist(p, [0.0, 0.0]) < 400.0;
        let ways: Vec<_> = (0..6).map(|n| t.way_over(&r, 9, n, 0, &ok).expect("a way")).collect();
        for way in &ways {
            assert_eq!(*way.last().unwrap(), [0.0, 0.0]);
            assert!(way.iter().all(|p| ok(*p)) && way.len() as f32 * STEP_M >= r.length_m * 0.8);
            assert!(way.windows(2).all(|w| (dist(w[0], w[1]) - STEP_M).abs() < 0.01));
        }
        assert!(dist(ways[0][0], ways[1][0]) > 50.0, "it comes from another side each time");
        assert!(t.way_over(&r, 9, 0, 0, &|p| dist(p, [0.0, 0.0]) < 50.0).is_none(), "no room");
    }

    #[test]
    fn what_a_trail_gets_wrong_is_said() {
        let bad: Result<Trail, _> = serde_json::from_str(r#"{"id":"x","maker":"cat","prints":["wing"],"cunning":"easy","to":[],"leads":{"named":"tom"}}"#);
        assert!(bad.is_err());
        let map = WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        let mut t = trail();
        t.maker = "people".into();
        t.cunning = TrailCunning::Number(0.0);
        let cinderwick = map.places.iter().find(|p| p.id == "cinderwick").unwrap().at;
        t.to = vec![[cinderwick[0], cinderwick[1] - 200.0]];
        let starters = crate::read(&solvane_base::repo::data().join("world/veridia/starter_rings.json")).unwrap();
        let why = t.faults(&map.regions[0], &map, &starters).join("\n");
        for part in ["`who`", "cunning easy", "innermost band"] {
            assert!(why.contains(part), "{part}: {why}");
        }
    }
}
