//! Places that change hands: a ruin that robbers hold by day and the dead by
//! night, and now and then nobody (`holders` in a region's file).
//!
//! Every group that may hold a place is an ordinary camp of the plan, all at
//! the same spot, and [`HeldPlace`] says which camps are whose. Who is at home
//! follows from the place, the day and whether it is day or night
//! ([`HeldPlace::holder`]), so every host and every tool finds the same one.
//! The game changes them only out of sight (`game/src/host_holders.rs`).

use super::signs::Sign;
use super::*;
use crate::places::ResolvedHabitatPocket;
use crate::times::{out_at, time_faults, Sky};
use std::collections::BTreeSet;

/// Two places of one region that change hands lie at least this far apart (m),
/// so that no two of them are seen from one spot.
const HELD_GAP_M: f32 = 300.0;
/// So many spots of a pocket are tried.
const HELD_TRIES: usize = 8;

/// One entry of a region's `holders`: a place, or some of a kind of pocket.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Holding {
    #[serde(default)]
    pub note: String,
    /// A place of the map or a story pocket (`pockets.json`), by its id.
    #[serde(default)]
    pub place: Option<String>,
    /// East and south of that place (m).
    #[serde(default)]
    pub offset_m: P2,
    /// Or a kind of habitat pocket (`pocket_kinds.json`) of this region.
    #[serde(default)]
    pub kind: Option<String>,
    /// How many pockets of the `kind` change hands, at most.
    #[serde(default)]
    pub most: usize,
    /// Two to four groups.
    pub who: Vec<Holder>,
    /// How often nobody is at home, against the holders' weights.
    #[serde(default)]
    pub empty: f32,
}

/// One of those who hold a place in turn.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Holder {
    /// A camp recipe (`data/areas/camps/<id>.json`).
    #[serde(default)]
    pub recipe: Option<String>,
    /// Or the people the place has anyway (`at_places`, `story_life.json`):
    /// they are home whenever a player's quest hunts them.
    #[serde(default)]
    pub own: bool,
    /// How often it is them, against the others who can be there.
    #[serde(default = "one")]
    pub weight: f32,
    /// When they can be there (as for a camp, `times.rs`); else as their habitat says.
    #[serde(default)]
    pub active: Option<Vec<String>>,
    /// What shows from outside that they are here (`data/areas/signs/<id>.json`).
    #[serde(default)]
    pub sign: Option<String>,
}

impl Holding {
    /// Its spot, from the middle of its place.
    fn at(&self, middle: P2) -> P2 {
        [middle[0] + self.offset_m[0], middle[1] + self.offset_m[1]]
    }

    /// What does not fit together in region `id`'s entry.
    pub(super) fn faults(&self, id: &str, life: &LifeData) -> Vec<String> {
        let at = match (&self.place, &self.kind) {
            (Some(p), None) => p,
            (None, Some(k)) => k,
            _ => return vec![format!("region {id}: holders need a `place` or a `kind`, one of the two")],
        };
        let mut why = Vec::new();
        let mut wrong = |what: String| why.push(format!("region {id}: holders of {at}: {what}"));
        if let Some(kind) = &self.kind {
            if !life.regions[id].pockets.contains_key(kind) {
                wrong("the region has no such pockets".into());
            }
            if self.most == 0 || self.offset_m != [0.0; 2] {
                wrong("a `kind` says how many at `most`, and no offset_m".into());
            }
        } else if self.most != 0 {
            wrong("`most` goes with a `kind`".into());
        }
        if !(2..=4).contains(&self.who.len()) {
            wrong("two to four of them".into());
        }
        if !(self.empty >= 0.0) || self.who.iter().any(|h| !(h.weight > 0.0)) {
            wrong("weights above 0, empty 0 or more".into());
        }
        if self.who.iter().filter(|h| h.own).count() > usize::from(self.place.is_some()) {
            wrong("only a `place` has its `own` people, once".into());
        }
        for h in &self.who {
            match &h.recipe {
                Some(r) if !life.recipes.contains_key(r) => wrong(format!("no camp recipe {r}")),
                // A tent does not come and go, and a road has no place.
                Some(r) if !life.recipes[r].is_overland() => wrong(format!("{r} has a site or walks a road")),
                _ if h.recipe.is_some() == h.own => wrong("each has a `recipe` or is its `own`".into()),
                _ if h.own && h.active.is_some() => wrong("its `own` people have their hours already".into()),
                _ => {}
            }
            if let Some(sign) = h.sign.as_ref().filter(|s| !life.signs.contains_key(*s)) {
                wrong(format!("no sign {sign} in data/areas/signs"));
            }
            time_faults(h.active.as_deref().unwrap_or_default()).into_iter().for_each(&mut wrong);
        }
        why
    }
}

/// A place of the plan that changes hands.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct HeldPlace {
    /// The map place, the story pocket or the habitat pocket.
    pub id: String,
    pub region: String,
    pub at: P2,
    pub who: Vec<HeldBy>,
    pub empty: f32,
    /// It is one group with several homes: it stays this many days in one and
    /// goes on to the next (ring_moves.rs). None: day and night draw who is here.
    pub stays_days: Option<u64>,
}

/// One of a held place's holders, with the camps it comes in.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct HeldBy {
    /// Ids of planned camps. Each is there only while this holder is.
    pub camps: Vec<String>,
    /// The people the place had before.
    pub own: bool,
    /// Who they are (bestiary ids).
    pub creatures: Vec<String>,
    pub weight: f32,
    pub active: Vec<String>,
    /// Where each of them stands (x, z): their things lie clear of it.
    pub stands: Vec<P2>,
    /// What shows from outside that they are here, or were.
    pub sign: Option<Sign>,
}

impl HeldBy {
    /// The holder that `camps` are, out whenever one of them is.
    fn of(camps: &[&PlannedCamp], holder: &Holder, signs: &BTreeMap<String, Sign>) -> HeldBy {
        let all = |of: fn(&PlannedCamp) -> Vec<String>| -> Vec<String> {
            camps.iter().flat_map(|c| of(c)).collect::<BTreeSet<_>>().into_iter().collect()
        };
        HeldBy {
            camps: camps.iter().map(|c| c.id.clone()).collect(),
            own: holder.own,
            creatures: all(|c| c.mobs.iter().map(|m| m.creature.clone()).collect()),
            weight: holder.weight,
            active: all(|c| c.active.clone()),
            stands: camps.iter().flat_map(|c| c.mobs.iter().map(|m| [c.at[0] + m.at[0], c.at[1] + m.at[1]])).collect(),
            sign: holder.sign.as_ref().and_then(|id| signs.get(id)).cloned(),
        }
    }
}

impl HeldPlace {
    /// Who is at home at `hour` of world day `day` (which begins at dawn, so
    /// a night belongs to one day from dusk to dawn): an index into `who`, or
    /// nobody. The same for a whole day or night, unless whoever it is only
    /// comes at dawn, at dusk or with some weather (`sky`: over the place now).
    pub fn holder(&self, seed: u64, day: u64, hour: f32, sky: Sky) -> Option<usize> {
        let place = self.id.bytes().fold(seed, |h, b| hash3(h, b as i64, 0x401D));
        if let Some(stays) = self.stays_days {
            return Some(((day + place % stays) / stays) as usize % self.who.len());
        }
        let turn = day as i64 * 2 + i64::from(out_at(&["night".into()], hour, Sky::default()));
        // Each draws for itself, so one who cannot be there now changes
        // nothing between the others.
        let draw = |n: i64, weight: f32| Rng::new(hash3(place, turn, n)).f32().max(1e-9).ln() / weight;
        let nobody = (self.empty > 0.0).then(|| (None, draw(-1, self.empty)));
        (self.who.iter().enumerate())
            .filter(|(_, h)| out_at(&h.active, hour, sky))
            .map(|(i, h)| (Some(i), draw(i as i64, h.weight)))
            .chain(nobody)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .and_then(|(who, _)| who)
    }

    /// Who was there last, when nobody is now: what they left still lies there.
    pub fn last(&self, seed: u64, day: u64, hour: f32) -> Option<usize> {
        let night = out_at(&["night".into()], hour, Sky::default());
        let now = day * 2 + u64::from(night);
        (now.saturating_sub(20)..now).rev().find_map(|half| {
            self.holder(seed, half / 2, if half % 2 == 0 { 12.0 } else { 0.0 }, Sky::default())
        })
    }
}

/// The ids of all camps that share a held place with others.
pub fn held_camps(held: &[HeldPlace]) -> BTreeSet<&str> {
    held.iter().flat_map(|p| &p.who).flat_map(|h| &h.camps).map(String::as_str).collect()
}

/// Those of them who are not the place's own people.
pub fn newcomers(held: &[HeldPlace]) -> BTreeSet<&str> {
    held.iter().flat_map(|p| &p.who).filter(|h| !h.own).flat_map(|h| &h.camps).map(String::as_str).collect()
}

/// What kind of place a holder is to live at.
#[derive(Clone, Copy, PartialEq)]
enum Home<'a> {
    Map(&'a str),
    Story,
    Pocket,
}

impl<'a> Home<'a> {
    /// The map place whose ground its people may use.
    fn on_map(self) -> Option<&'a str> {
        if let Home::Map(id) = self { Some(id) } else { None }
    }
}

/// Where the places of the map and the story pockets that change hands have
/// their middle. Their holders are planned last; what stands for good before
/// them keeps clear by this.
pub(super) fn spots(continent: &Continent, life: &LifeData, keep: &[KeepOut]) -> Vec<P2> {
    let lots = life.regions.values().flat_map(|r| &r.holders);
    lots.filter_map(|lot| Some(lot.at(middle(continent, keep, lot.place.as_deref()?)?))).collect()
}

/// Where a place of the map or a story pocket lies.
fn middle(continent: &Continent, keep: &[KeepOut], id: &str) -> Option<P2> {
    let on_map = continent.map.places.iter().find(|p| p.id == id).map(|p| p.at);
    on_map.or_else(|| keep.iter().find(|k| k.id == id).map(|k| k.at))
}

/// What planning the held places reads.
pub(super) struct Lots<'a> {
    pub continent: &'a Continent,
    pub life: &'a LifeData,
    pub field: &'a LevelField,
    pub levels: LevelsOf<'a>,
    pub enemies: &'a dyn Fn(&str, &str) -> bool,
    pub keep: &'a [KeepOut],
    pub pockets: &'a [ResolvedHabitatPocket],
    /// Ids of the packs that a survey plans at once and the game only near a
    /// player, round the held places (`overland_cells`). They hold no place
    /// against a holder, so both find the same places however full the land.
    pub packs: BTreeSet<String>,
    pub seed: u64,
}

impl Lots<'_> {
    /// Plans every region's `holders`: their camps go to `out`, after all
    /// others, into the places the land's constant life left free. The
    /// second list names each kind without room, and why. Another region
    /// can take that room, so it is no fault of the file: the game goes on
    /// without that kind, and its check (`--starts`) fails.
    pub(super) fn plan(&self, out: &mut Vec<PlannedCamp>) -> Result<(Vec<HeldPlace>, Vec<String>), AreaError> {
        let mut held = Vec::new();
        let mut short = Vec::new();
        let mut why = Vec::new();
        for (ri, region) in self.continent.map.regions.iter().enumerate() {
            for lot in self.life.regions.get(&region.id).iter().flat_map(|r| &r.holders) {
                let found = match (&lot.place, &lot.kind) {
                    (Some(place), _) => self.at_place(ri, lot, place, out).map(|p| vec![p]),
                    (_, Some(kind)) => Ok(self.in_pockets(ri, lot, kind, out, &held).unwrap_or_else(|e| {
                        short.push(format!("region {}: {e}", region.id));
                        vec![]
                    })),
                    _ => unreachable!("checked at load"),
                };
                match found {
                    Err(e) => why.push(format!("region {}: {e}", region.id)),
                    Ok(found) => {
                        for (place, camps) in found {
                            out.extend(camps);
                            held.push(place);
                        }
                    }
                }
            }
        }
        if !why.is_empty() {
            return Err(AreaError(why.join("; ")));
        }
        let newcomers = newcomers(&held);
        let theirs: Vec<_> = out.iter().filter(|c| newcomers.contains(c.id.as_str())).cloned().collect();
        out.retain(|c| !self.packs.contains(&c.id) || theirs.iter().all(|h| self.in_peace(c, h)));
        Ok((held, short))
    }

    /// Whether two groups are far enough apart for both to live there.
    fn in_peace(&self, a: &PlannedCamp, b: &PlannedCamp) -> bool {
        let apart = dist(a.at, b.at);
        let war = |f: &str, g: &str| (self.enemies)(f, g) || (self.enemies)(g, f);
        apart >= rules::GROUP_GAP_M
            && (apart >= rules::FACTION_GAP_M
                || !a.faction.as_deref().zip(b.faction.as_deref()).is_some_and(|(f, g)| war(f, g)))
    }

    /// Those who are there before any holder.
    fn settled<'o>(&'o self, out: &'o [PlannedCamp]) -> impl Iterator<Item = &'o PlannedCamp> {
        out.iter().filter(|c| !self.packs.contains(&c.id))
    }

    /// One holder's camp at `at`, or `None` when it does not fit there.
    fn camp(&self, ri: usize, h: &Holder, n: usize, id: &str, at: P2, home: Home<'_>) -> Option<PlannedCamp> {
        let region = &self.continent.map.regions[ri];
        let recipe = &self.life.recipes[h.recipe.as_ref()?];
        // A place of the map keeps its strength, a pocket has its land's.
        let level = if home != Home::Pocket { self.field.regions_at(self.continent, at) } else { self.field.at(self.continent, at) };
        let lvl = band_level(level, region);
        let seed = hash3(self.seed, (at[0] * 8.0) as i64, (at[1] * 8.0) as i64 * 8 + n as i64);
        let made = |r: &CampRecipe| make(self.continent, self.field, r, region, ri, n, at, lvl, seed, self.levels, home.on_map(), None);
        // On steep land there is often no room for a round: then they stay at a named place.
        let stays = || made(&CampRecipe { patrol: None, ..recipe.clone() });
        let mut c = made(recipe).or_else(|| (home != Home::Pocket).then(stays).flatten())?;
        c.id = format!("{}_held_{id}_{n}", region.id);
        c.active = match &h.active {
            Some(times) => times.clone(),
            None if self.life.habitats.contains_key(&recipe.id) => self.life.times(&region.id, &recipe.id).to_vec(),
            None => vec!["always".into()],
        };
        Some(c)
    }

    fn at_place(
        &self,
        ri: usize,
        lot: &Holding,
        id: &str,
        out: &[PlannedCamp],
    ) -> Result<(HeldPlace, Vec<PlannedCamp>), String> {
        let map = &self.continent.map;
        let region = &map.regions[ri].id;
        let on_map = map.places.iter().find(|p| p.id == id).map(|p| p.at);
        let story = self.keep.iter().find(|k| k.id == id).map(|k| k.at);
        let Some(middle) = middle(self.continent, self.keep, id) else {
            return Err(format!("holders: neither the map nor pockets.json has a place {id}"));
        };
        let at = lot.at(middle);
        if self.continent.region_index(at[0], at[1]) != ri {
            return Err(format!("holders: {id} lies in another region"));
        }
        let mut who = Vec::new();
        let mut camps = Vec::new();
        for (n, h) in lot.who.iter().enumerate() {
            let of = if h.own {
                let begins = format!("{region}_at_{id}_");
                let own: Vec<_> = (out.iter())
                    .filter(|c| c.pocket.as_deref() == Some(id) || c.id.starts_with(&begins))
                    .collect();
                if own.is_empty() {
                    return Err(format!("holders: {id} has no people of its own (at_places, story_life.json)"));
                }
                HeldBy::of(&own, h, &self.life.signs)
            } else {
                let mut camp = self
                    .camp(ri, h, n, id, at, if on_map.is_some() { Home::Map(id) } else { Home::Story })
                    .ok_or_else(|| format!("holders: {} does not fit at {id}", h.recipe.as_deref().unwrap_or_default()))?;
                camp.pocket = story.map(|_| id.to_owned());
                let by = HeldBy::of(&[&camp], h, &self.life.signs);
                camps.push(camp);
                by
            };
            who.push(of);
        }
        Ok((HeldPlace { id: id.into(), region: region.clone(), at, who, empty: lot.empty, stays_days: None }, camps))
    }

    /// Up to `most` pockets of `kind` where at least two of the holders fit.
    fn in_pockets(
        &self,
        ri: usize,
        lot: &Holding,
        kind: &str,
        out: &[PlannedCamp],
        held: &[HeldPlace],
    ) -> Result<Vec<(HeldPlace, Vec<PlannedCamp>)>, String> {
        let region = &self.continent.map.regions[ri].id;
        let mut lots: Vec<_> = self.pockets.iter().filter(|p| &p.region == region && p.kind == kind).collect();
        lots.sort_by_key(|p| hash3(self.seed, p.seed as i64, 0x401D));
        let mut found: Vec<(HeldPlace, Vec<PlannedCamp>)> = Vec::new();
        let mut why_not: Vec<String> = Vec::new();
        for pocket in lots {
            if found.len() == lot.most {
                break;
            }
            // A few spots of it, since broken ground has room at one side and none at the other.
            let mut rng = Rng::new(hash3(self.seed, pocket.seed as i64, 0x401E));
            let spots: Vec<P2> = (0..HELD_TRIES).map(|_| pocket.home_at(&mut rng)).collect();
            let at = spots.iter().copied().find(|p| self.free(ri, *p, out)).unwrap_or(spots[0]);
            let near = |other: &P2| dist(*other, at) < HELD_GAP_M;
            if held.iter().any(|p| near(&p.at)) || found.iter().any(|(p, _)| near(&p.at)) {
                why_not.push(format!("{at:.0?} is within {HELD_GAP_M} m of another"));
                continue;
            }
            if !self.free(ri, at, out) {
                why_not.push(format!("{at:.0?} has no free spot (steep, by a road, a river or a town, in a start town's ring, or people are there)"));
                continue;
            }
            let mut who = Vec::new();
            let mut camps = Vec::new();
            for (n, h) in lot.who.iter().enumerate() {
                let Some(mut camp) = self.camp(ri, h, n, &pocket.id, at, Home::Pocket) else {
                    continue;
                };
                if !self.at_ease(&camp, out) {
                    continue;
                }
                camp.pocket = Some(pocket.id.clone());
                who.push(HeldBy::of(&[&camp], h, &self.life.signs));
                camps.push(camp);
            }
            if who.len() >= 2 {
                let place = HeldPlace { id: pocket.id.clone(), region: region.clone(), at, who, empty: lot.empty, stays_days: None };
                found.push((place, camps));
            } else {
                why_not.push(format!("{at:.0?} suits {} of them", who.len()));
            }
        }
        if found.is_empty() {
            return Err(format!("holders: no {kind} has room for two of them ({})", why_not.join(", ")));
        }
        Ok(found)
    }

    /// Whether a group may live at a pocket at all: good ground, outside
    /// every start town's ring, and nobody else is there.
    fn free(&self, ri: usize, at: P2, out: &[PlannedCamp]) -> bool {
        self.continent.region_index(at[0], at[1]) == ri
            && !self.field.crosses_starter(at, at, 50.0, self.life.starters.width_m())
            // The ground of a pocket's packs (overland_cells/homes.rs): none of them has a site
            // that needs level land, and each one's own habits say more (`at_ease`).
            && pack_ground_ok(self.continent, at, rules::WALK_SLOPE)
            && self.settled(out).all(|c| dist(c.at, at) >= rules::GROUP_GAP_M)
    }

    /// Whether it lives there by its own habits and far from its enemies.
    fn at_ease(&self, camp: &PlannedCamp, out: &[PlannedCamp]) -> bool {
        let habits = self.life.habitats.get(&camp.recipe);
        habits.is_none_or(|h| h.suits(self.continent, camp.at))
            && self.settled(out).all(|c| self.in_peace(camp, c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLEAR: Sky = Sky { fog: false, rain: false, storm: false, snow: false };

    fn by(times: &[&str], weight: f32) -> HeldBy {
        HeldBy { camps: vec![], own: false, creatures: vec![], weight, stands: vec![], sign: None, active: times.iter().map(|t| t.to_string()).collect() }
    }

    fn place(who: Vec<HeldBy>, empty: f32) -> HeldPlace {
        HeldPlace { id: "ruin".into(), region: "r".into(), at: [0.0; 2], who, empty, stays_days: None }
    }

    #[test]
    fn who_is_home_holds_for_a_day_or_a_night_and_follows_the_weights() {
        let p = place(vec![by(&["always"], 3.0), by(&["night"], 1.0), by(&["day"], 1.0)], 1.0);
        let mut times = [0; 4];
        for day in 0..2000 {
            let (noon, night) = (p.holder(7, day, 12.0, CLEAR), p.holder(7, day, 23.0, CLEAR));
            assert_eq!(noon, p.holder(7, day, 6.0, CLEAR));
            assert_eq!(noon, p.holder(7, day, 19.9, CLEAR));
            assert_eq!(night, p.holder(7, day, 5.9, CLEAR), "after midnight it is the same night");
            assert_ne!(noon, Some(1));
            assert_ne!(night, Some(2));
            times[noon.map_or(3, |i| i)] += 1;
        }
        // Of three, one and one that can be there by day.
        for (i, share) in [(0, 0.6), (2, 0.2), (3, 0.2)] {
            assert!((times[i] as f32 / 2000.0 - share).abs() < 0.05, "{times:?}");
        }
    }

    #[test]
    fn a_guest_of_the_dawn_leaves_the_others_as_they_were() {
        let p = place(vec![by(&["day"], 1.0), by(&["day"], 1.0), by(&["dawn"], 1.0)], 0.0);
        for day in 0..200 {
            let (dawn, noon) = (p.holder(7, day, 7.0, CLEAR), p.holder(7, day, 12.0, CLEAR));
            assert!(dawn == noon || dawn == Some(2));
            assert_eq!(p.holder(7, day, 23.0, CLEAR), None, "nobody comes by night");
        }
    }

    #[test]
    fn a_holding_that_cannot_work_is_named() {
        let mut life = LifeData::default();
        life.regions.insert("r".into(), RegionLife::default());
        let of = |json: &str| serde_json::from_str::<Holding>(json).unwrap().faults("r", &life).join("; ");
        assert!(of(r#"{"who": []}"#).contains("one of the two"));
        let why = of(r#"{"kind": "tor", "who": [{"own": true}, {"recipe": "x", "active": ["noon"]}, {}]}"#);
        for part in ["no such pockets", "`most`", "`own` people, once", "no camp recipe x", "active \"noon\"", "each has a `recipe`"] {
            assert!(why.contains(part), "{part}: {why}");
        }
    }
}
