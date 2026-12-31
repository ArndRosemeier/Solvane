//! The crew of a den as data (`encounters/<map>.json`, `crews`): a home, pairs with their
//! rounds, and who of them is there at which monster density. Loading turns a crew into
//! ordinary camps, one for the home and one for each pair, so everything that knows
//! camps knows crews too. How they act together is `host_crew.rs`.

use super::{Camp, CampMob, EncounterError, Patrol};
use serde::Deserialize;
use solvane_areas::overland_cells::Population;
use solvane_base::flat;
use std::collections::BTreeSet;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Crew {
    /// The home is a camp of this id, a pair the camp `<id>_<pair id>`.
    pub id: String,
    pub name: String,
    pub home: Home,
    pub pairs: Vec<Pair>,
    /// Hours of the world's day at which everybody is at home, each `[from, to]`
    /// (an hour is three real minutes).
    #[serde(default)]
    pub home_hours: Vec<[f32; 2]>,
    /// Its pairs call out as they turn for home, so that whoever is inside hears them coming.
    #[serde(default)]
    pub calls: bool,
    /// Beasts that live here each by itself. Nobody runs for help and nobody is missed, but blood
    /// draws them, one after the other in the order of `pairs`, and each is heard as it sets out.
    #[serde(default)]
    pub scents: bool,
    /// Households along a street, each behind a door of its own. Nobody runs for help and nobody is
    /// missed, but a fight outside brings them out, one after the other (host_crew/street.rs).
    /// A household rests at the first point of its round, inside its house, and the rounds meet
    /// outside.
    #[serde(default)]
    pub neighbours: Option<Neighbours>,
    /// They keep watches: whoever is at home strikes a bell every so many seconds, and only then
    /// does the next pair set out, on its round or after a visitor (host_crew/watch.rs).
    #[serde(default)]
    pub bell_s: Option<f32>,
    /// What they do when an alarm does not end, or few of them are left.
    pub at_loss: AtLoss,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Neighbours {
    /// The camp whose call (its `alarm`: a bell, a roll) fetches the nearest of them at once.
    #[serde(default)]
    pub called_by: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Home {
    /// The middle of the room, `[x, y, z]`: every round begins in sight of it.
    pub at: [f32; 3],
    pub mobs: Vec<Member>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub id: String,
    /// The lowest monster density at which this pair exists.
    #[serde(default = "low")]
    pub from: Population,
    pub mobs: Vec<Member>,
    /// Where they walk, `[x, y, z]`, each point in a straight walk from the one before.
    /// At the first they rest between rounds, so it is in the home.
    pub round: Vec<[f32; 3]>,
    /// From the last point straight to the first; otherwise back the way they came.
    #[serde(default)]
    pub closed: bool,
    /// How long they look round at a corner (seconds, from..to).
    pub pause_s: [f32; 2],
    /// How long they rest at home between two rounds (seconds).
    pub rest_s: f32,
    /// The first of them carries something along a part of the round.
    #[serde(default)]
    pub hauls: Option<Hauls>,
    /// Out of a fight they walk under a veil: nothing shows of them but a shimmer in the air, until
    /// they are about to strike (host_crew/veil.rs).
    #[serde(default)]
    pub veiled: bool,
}

/// A load on somebody's back (`hauls.rs` draws it).
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Hauls {
    /// What it is: a .glb under the game's folder, its foot at y = 0, the carrier's back at +z.
    pub load: String,
    /// The points of the round (counted from 0) where it is taken up and put down.
    pub from: usize,
    pub to: usize,
}

/// [`Hauls`] with its places, `[x, y, z]`.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Haul {
    pub load: String,
    /// Where the round begins: whoever has been there takes a new load.
    pub home: [f32; 3],
    pub from: [f32; 3],
    pub to: [f32; 3],
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub creature: String,
    pub level: u32,
    /// At home: metres from its middle. In a pair: to the right of and behind the first.
    #[serde(default)]
    pub at: [f32; 2],
    #[serde(default)]
    pub yaw_deg: f32,
    /// The lowest monster density at which they are there.
    #[serde(default = "low")]
    pub from: Population,
}

/// `{ "do": "hold" }`, `{ "do": "flee", "way": [..] }` or `{ "do": "carry", "way": [..], "goods": [..] }`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, tag = "do", rename_all = "snake_case")]
pub enum AtLoss {
    /// They stay at home behind their door.
    Hold,
    /// Everybody leaves the place along `way`, which begins in sight of the home.
    Flee { way: Vec<[f32; 3]> },
    /// As they flee, they take along what is left in these chests.
    Carry { way: Vec<[f32; 3]>, goods: Vec<String> },
}

impl AtLoss {
    pub fn way(&self) -> &[[f32; 3]] {
        match self {
            Self::Hold => &[],
            Self::Flee { way } | Self::Carry { way, .. } => way,
        }
    }
}

fn low() -> Population {
    Population::Low
}

/// What a camp has to do with its crew.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct CrewPart {
    pub crew: String,
    /// Which of its pairs; none: those at home.
    pub pair: Option<usize>,
    /// Per mob, the lowest density at which it is there.
    pub from: Vec<Population>,
    /// The points of the crew's [`Net`]: all its camps come, wake and sleep by these.
    /// Once the camp is in the world, on the floor.
    pub posts: Vec<[f32; 3]>,
    /// What the first of the pair carries.
    pub haul: Option<Haul>,
}

/// A nest, an egg sac or a grave: a thing one can destroy, and what comes out of it, a few
/// at a time (host_nests.rs). The monster density decides how many of them there are.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Nest {
    /// Its camp has this id.
    pub id: String,
    pub name: String,
    /// What it is: one of `mobs.json` `sources`.
    pub source: String,
    pub level: u32,
    /// `[x, y, z]`, on the floor.
    pub at: [f32; 3],
    #[serde(default)]
    pub yaw_deg: f32,
    /// The lowest monster density at which it is there.
    #[serde(default = "low")]
    pub from: Population,
    /// It wakes when a visitor comes this near (m) and nothing is in between.
    pub wakes_m: f32,
    /// Who comes out, those of one list together. None where rot `creeps` out of it alone.
    #[serde(default)]
    pub broods: Vec<Vec<Member>>,
    /// Rot creeps out of it over the floor while somebody is near: so far (m) at first, and so
    /// far in the end.
    #[serde(default)]
    pub creeps: Option<[f32; 2]>,
    /// Whoever of them falls gets up once more, as long as this stands.
    #[serde(default)]
    pub rises: bool,
    /// The thing is somebody lying there: the one who comes out gets up in its place, and
    /// nothing is left of it.
    #[serde(default)]
    pub gets_up: bool,
    /// The camp of the captain who lies here with his crew. They do not wake by themselves then:
    /// while its first mob fights and is within `wakes_m` of this, it calls them, one grave
    /// after the other. Whoever of them fell gets up once more (`rises`) for as long as it
    /// stands, and when it falls, all of them fall.
    #[serde(default)]
    pub captain: Option<String>,
    /// The camp whose call wakes it (its `alarm`: a bell, a whistle), wherever the visitor
    /// stands: one more of them each time, the nearest to the visitor first.
    #[serde(default)]
    pub called_by: Option<String>,
    /// An alarm bell: nobody comes out of it. It hears a fight within `wakes_m`, winds itself up
    /// and rings, and then those of the first of these camps who are free come for the visitor;
    /// the next time those of the next one.
    #[serde(default)]
    pub rings: Vec<String>,
    /// Priests sing a rite over it (host_nests/rite.rs).
    #[serde(default)]
    pub rite: Option<Rite>,
    /// Somebody who lies on a quay and gets up with high water alone, for a visitor within
    /// `wakes_m` on whatever floor, and lies down again when it has gone (host_nests/water.rs).
    #[serde(default)]
    pub by_water: bool,
}

/// Who sings over a bowl, and how high its light stands when the rite is over.
#[derive(Deserialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Rite {
    /// The camp of the priests, in the same file: its first mob and all others of that kind.
    /// They sing while a visitor is within `wakes_m`
    /// of the bowl and nobody fights them. Left alone they finish, and the next brood comes through.
    pub by: String,
    /// Up to the roof (m), or as high as it has to be seen from.
    pub light_m: f32,
}

/// What a camp has to do with its nest. Its first mob is the thing itself.
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct NestPart {
    pub from: Population,
    /// Per mob after the first, which brood it is of.
    pub brood: Vec<usize>,
    pub wakes_m: f32,
    pub rises: bool,
    pub gets_up: bool,
    pub captain: Option<String>,
    pub called_by: Option<String>,
    pub creeps: Option<[f32; 2]>,
    pub rings: Vec<String>,
    pub rite: Option<Rite>,
    pub by_water: bool,
}

impl NestPart {
    /// What a source that breaks asks of its nest.
    pub fn check(&self, id: &str, source: &solvane_rules::data::SourceDef) -> Result<(), EncounterError> {
        let once = self.brood.len() <= 2 && self.brood.last() == Some(&0) && !self.rises;
        if self.brood.is_empty() && self.creeps.is_none() && source.smoke.is_none() && source.rings.is_none() {
            return Err(EncounterError(format!("nest {id}: nothing comes out of this {}", source.name)));
        }
        if source.breaks && !once {
            return Err(EncounterError(format!("nest {id}: a {} breaks open once, so it has one brood, of one or two, and nobody rises", source.name)));
        }
        if source.rings.is_some() == self.rings.is_empty() {
            return Err(EncounterError(format!("nest {id}: an alarm bell, and nothing else, names the camps it `rings` for")));
        }
        if source.rite.is_some() != self.rite.is_some() {
            return Err(EncounterError(format!("nest {id}: a bowl for rites, and nothing else, has a `rite`")));
        }
        Ok(())
    }
}

impl Nest {
    pub fn camp(&self) -> Result<Camp, EncounterError> {
        let mut why = vec![];
        // A rite is seen from afar, and begins when somebody can see it.
        let far = if self.rite.is_some() { 60.0 } else if self.by_water { 40.0 } else { 20.0 };
        if !(1.5..=far).contains(&self.wakes_m) {
            why.push("wakes from 1.5 to 20 m (with the water to 40, a rite to 60)");
        }
        if self.rite.as_ref().is_some_and(|r| !(3.0..=80.0).contains(&r.light_m)) {
            why.push("with a `rite` has a light 3 to 80 m high");
        }
        if self.creeps.is_some_and(|[from, to]| !(1.0..=to).contains(&from) || to > 9.0) {
            why.push("lets rot creep from 1 m at least to 9 m at most");
        }
        if !self.rings.is_empty() && !self.broods.is_empty() {
            why.push("that `rings` has no `broods`");
        }
        if self.broods.iter().any(|b| !(1..=3).contains(&b.len())) {
            why.push("has broods of one to three (one alone has to beat them)");
        }
        if self.broods.iter().flatten().any(|m| m.from != Population::Low) {
            why.push("sends out the same at every density; give more nests a `from` instead");
        }
        if self.gets_up && (self.rises && self.captain.is_none() || self.broods.iter().map(Vec::len).sum::<usize>() != 1) {
            why.push("where somebody `gets_up` holds that one alone, and nothing is left for them to rise from");
        }
        if self.by_water && (!self.gets_up || self.captain.is_some() || self.called_by.is_some()) {
            why.push("`by_water` is somebody who `gets_up`, for nobody but the water");
        }
        if !why.is_empty() {
            return Err(EncounterError(format!("nest {}: a nest {}", self.id, why.join("; "))));
        }
        let thing = Member { creature: self.source.clone(), level: self.level, at: [0.; 2], yaw_deg: self.yaw_deg, from: self.from };
        let brood = self.broods.iter().enumerate().flat_map(|(i, b)| b.iter().map(move |_| i)).collect();
        Ok(Camp {
            id: self.id.clone(),
            name: self.name.clone(),
            at: [self.at[0], self.at[2]],
            y: Some(self.at[1]),
            mobs: std::iter::once(&thing).chain(self.broods.iter().flatten()).map(Member::mob).collect(),
            nest: Some(NestPart { from: self.from, brood, wakes_m: self.wakes_m, rises: self.rises, gets_up: self.gets_up, captain: self.captain.clone(), called_by: self.called_by.clone(), creeps: self.creeps, rings: self.rings.clone(), rite: self.rite.clone(), by_water: self.by_water }),
            ..Camp::empty()
        })
    }
}

impl Member {
    pub(super) fn mob(&self) -> CampMob {
        CampMob {
            creature: self.creature.clone(),
            level: self.level,
            at: self.at,
            yaw_deg: self.yaw_deg,
            role: super::folk(),
            perch_y: None,
            hangs: None,
            statue: None, lies: None,
            from: None,
        }
    }
}

impl CrewPart {
    pub fn out(&self, slot: usize, density: Population) -> bool {
        self.from.get(slot).is_some_and(|from| *from <= density)
    }
}

/// The ways a crew knows: its rounds, the way out and its home, joined where they meet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Net {
    /// The first is the middle of the home.
    pub points: Vec<[f32; 3]>,
    links: BTreeSet<(usize, usize)>,
    /// Per pair, the points of its round.
    pub rounds: Vec<Vec<usize>>,
    pub way_out: Vec<usize>,
    /// Points inside a house: nobody is sent there from outside.
    indoors: BTreeSet<usize>,
}

/// Points of two rounds this near each other (m) are one.
const SAME_M: f32 = 1.0;

fn far(a: [f32; 3], b: [f32; 3]) -> f32 {
    flat::dist(a, b).hypot(a[1] - b[1])
}

impl Net {
    pub fn of(crew: &Crew) -> Self {
        let mut net = Self { points: vec![crew.home.at], ..Self::default() };
        for p in &crew.pairs {
            // Neighbours are at home each in a house of its own.
            let line = net.lay(&p.round, crew.neighbours.is_none().then_some(0));
            if p.closed {
                net.link(line[line.len() - 1], line[0]);
            }
            net.rounds.push(line);
        }
        net.way_out = net.lay(crew.at_loss.way(), Some(0));
        if crew.neighbours.is_some() {
            net.indoors = net.rounds.iter().map(|r| r[0]).chain([0]).collect();
        }
        net
    }

    /// Adds a line of points, joined to the point `from`.
    fn lay(&mut self, line: &[[f32; 3]], from: Option<usize>) -> Vec<usize> {
        let mut last = from;
        line.iter()
            .map(|at| {
                let i = self.points.iter().position(|p| far(*p, *at) < SAME_M).unwrap_or_else(|| {
                    self.points.push(*at);
                    self.points.len() - 1
                });
                self.link(last.unwrap_or(i), i);
                last = Some(i);
                i
            })
            .collect()
    }

    fn link(&mut self, a: usize, b: usize) {
        if a != b {
            self.links.insert((a.min(b), a.max(b)));
        }
    }

    /// The point nearest `at`, out of doors.
    pub fn nearest(&self, at: [f32; 3]) -> usize {
        (0..self.points.len())
            .filter(|i| !self.indoors.contains(i))
            .min_by(|a, b| far(self.points[*a], at).total_cmp(&far(self.points[*b], at)))
            .expect("a round leads out of doors")
    }

    /// The shortest way from `at`, somewhere on or beside the net, to point `to`.
    pub fn way(&self, at: [f32; 3], to: usize) -> Vec<[f32; 3]> {
        let mut left = vec![f32::INFINITY; self.points.len()];
        let mut next = vec![to; self.points.len()];
        left[to] = 0.0;
        // A den has a few dozen points: going over all links until nothing changes is quick.
        let mut better = true;
        while better {
            better = false;
            for &(a, b) in &self.links {
                let d = far(self.points[a], self.points[b]);
                for (a, b) in [(a, b), (b, a)] {
                    if left[b] + d < left[a] - 1e-3 {
                        (left[a], next[a], better) = (left[b] + d, b, true);
                    }
                }
            }
        }
        // Where `at` stands: on the nearest link, from which either end will do.
        let (_, a, b) = (self.links.iter())
            .map(|&(a, b)| {
                let (pa, pb) = (self.points[a], self.points[b]);
                let [dx, dy, dz] = [0, 1, 2].map(|i| pb[i] - pa[i]);
                let long = (dx * dx + dy * dy + dz * dz).max(1e-6);
                let t = ((at[0] - pa[0]) * dx + (at[1] - pa[1]) * dy + (at[2] - pa[2]) * dz) / long;
                let t = t.clamp(0.0, 1.0);
                (far(at, [pa[0] + dx * t, pa[1] + dy * t, pa[2] + dz * t]), a, b)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((0.0, 0, 0));
        let via = |i: usize| far(at, self.points[i]) + left[i];
        let mut i = if via(a) <= via(b) { a } else { b };
        let mut way = vec![self.points[i]];
        while i != to && left[i].is_finite() {
            i = next[i];
            way.push(self.points[i]);
        }
        way
    }

    /// The round of pair `pair` from its first point back to it.
    pub fn round(&self, pair: usize, closed: bool) -> Vec<[f32; 3]> {
        let line = &self.rounds[pair];
        let back: Vec<usize> = if closed { vec![line[0]] } else { line.iter().rev().skip(1).copied().collect() };
        line[1..].iter().chain(&back).map(|i| self.points[*i]).collect()
    }

    /// How many points of that round lie before the pair once it has turned for home.
    pub fn legs_home(&self, pair: usize, closed: bool) -> usize {
        if closed { 1 } else { self.rounds[pair].len() - 1 }
    }
}

impl Crew {
    pub fn home_id(&self) -> String {
        self.id.clone()
    }

    pub fn pair_id(&self, pair: usize) -> String {
        format!("{}_{}", self.id, self.pairs[pair].id)
    }

    /// The camps it is made of: the home first, then its pairs.
    pub fn camps(&self) -> Result<Vec<Camp>, EncounterError> {
        self.check()?;
        let posts = Net::of(self).points;
        let part = |pair: Option<usize>, least: Population, mobs: &[Member]| CrewPart {
            crew: self.id.clone(),
            pair,
            from: mobs.iter().map(|m| m.from.max(least)).collect(),
            posts: posts.clone(),
            haul: pair.and_then(|i| {
                let (p, h) = (&self.pairs[i], self.pairs[i].hauls.as_ref()?);
                Some(Haul { load: h.load.clone(), home: p.round[0], from: *p.round.get(h.from)?, to: *p.round.get(h.to)? })
            }),
        };
        let mobs = |mobs: &[Member]| mobs.iter().map(Member::mob).collect::<Vec<_>>();
        let mut out = vec![Camp {
            id: self.home_id(),
            name: self.name.clone(),
            at: [self.home.at[0], self.home.at[2]],
            y: Some(self.home.at[1]),
            mobs: mobs(&self.home.mobs),
            crew: Some(part(None, Population::Low, &self.home.mobs)),
            ..Camp::empty()
        }];
        for (i, p) in self.pairs.iter().enumerate() {
            let [x, y, z] = p.round[0];
            out.push(Camp {
                id: self.pair_id(i),
                name: self.name.clone(),
                at: [x, z],
                y: Some(y),
                patrol: Some(Patrol {
                    route: p.round.iter().map(|q| [q[0] - x, q[2] - z]).collect(),
                    pause_s: p.pause_s,
                    floors: Some(p.round.iter().map(|q| q[1]).collect()),
                }),
                mobs: mobs(&p.mobs),
                crew: Some(part(Some(i), p.from, &p.mobs)),
                ..Camp::empty()
            });
        }
        Ok(out)
    }

    /// Nobody here runs for help or is missed.
    pub fn each_for_itself(&self) -> bool {
        self.scents || self.neighbours.is_some()
    }

    /// Whether every household gets to every other's doorstep.
    fn street_is_one(&self) -> bool {
        let net = Net::of(self);
        let to = net.rounds[0][1];
        net.rounds.iter().all(|r| net.way(net.points[r[0]], to).last() == Some(&net.points[to]))
    }

    /// The rules of a crew that no camp has. (Its camps are checked like all others.)
    fn check(&self) -> Result<(), EncounterError> {
        let mut why = vec![];
        if !self.home.mobs.iter().any(|m| m.from == Population::Low) {
            why.push("keeps somebody at home at every density");
        }
        if !self.pairs.iter().any(|p| p.from == Population::Low) {
            why.push("has a pair outside at every density");
        }
        if self.pairs.iter().any(|p| !(1..=3).contains(&p.mobs.len())) {
            why.push("walks in groups of one to three (one alone has to beat them)");
        }
        if self.pairs.iter().any(|p| p.mobs[0].from > p.from) {
            why.push("has the first of a pair there whenever the pair is");
        }
        if self.pairs.iter().any(|p| p.round.len() < 2 || !(p.rest_s >= 0.0)) {
            why.push("walks rounds of two or more points and rests between them");
        }
        let odd = |p: &Pair| p.hauls.as_ref().is_some_and(|h| h.from == 0 || h.from >= h.to || h.to >= p.round.len());
        if self.pairs.iter().any(odd) {
            why.push("hauls from a later point of the round than the first to one after that");
        }
        if self.scents && (self.calls || self.at_loss != AtLoss::Hold || self.pairs.iter().any(|p| p.mobs.len() > 1)) {
            why.push("goes one by one where it `scents`, and then neither `calls` nor leaves");
        }
        if self.neighbours.is_some() {
            if self.scents || self.calls || self.at_loss != AtLoss::Hold || self.pairs.iter().any(|p| p.closed || p.mobs.len() > 2) {
                why.push("of `neighbours` lives one or two to a house, goes back the way it came, and neither `scents`, `calls` nor leaves");
            } else if self.pairs.iter().any(|p| p.round.len() < 2) || !self.street_is_one() {
                why.push("of `neighbours` has rounds that all meet out of doors");
            }
        }
        if self.bell_s.is_some_and(|s| !(60.0..=600.0).contains(&s) || self.calls || self.each_for_itself()) {
            why.push("with a bell strikes it every 60 to 600 seconds, and neither `calls`, `scents` nor lives as `neighbours`");
        }
        let ids: BTreeSet<_> = self.pairs.iter().map(|p| &p.id).collect();
        if ids.len() != self.pairs.len() {
            why.push("gives each pair an id of its own");
        }
        if self.at_loss != AtLoss::Hold && self.at_loss.way().is_empty() {
            why.push("knows a `way` out if it leaves at a loss");
        }
        if self.home_hours.iter().flatten().any(|h| !(0.0..=24.0).contains(h)) {
            why.push("has its hours at home between 0 and 24");
        }
        if why.is_empty() {
            Ok(())
        } else {
            Err(EncounterError(format!("crew {}: a crew {}", self.id, why.join("; "))))
        }
    }
}

#[cfg(test)]
pub(crate) fn made_up() -> Crew {
    serde_json::from_str(include_str!("made_up_crew.json")).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crew_is_ordinary_camps_and_knows_its_ways() {
        let crew = made_up();
        let camps = crew.camps().unwrap();
        let ids: Vec<_> = camps.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["den", "den_east", "den_west", "den_north", "den_south"]);
        let at = |d| camps.iter().map(|c| {
            let part = c.crew.as_ref().unwrap();
            (0..c.mobs.len()).filter(|i| part.out(*i, d)).count()
        }).collect::<Vec<_>>();
        assert_eq!(at(Population::Low), [2, 2, 0, 0, 0]);
        assert_eq!(at(Population::Normal), [2, 2, 2, 0, 0]);
        assert_eq!(at(Population::High), [2, 2, 2, 2, 2]);

        // From the far end of the east round to that of the west: over the home.
        let net = Net::of(&crew);
        let (east, west) = (crew.pairs[0].round.last().unwrap(), crew.pairs[1].round.last().unwrap());
        let way = net.way(*east, net.nearest(*west));
        assert!(way.contains(&crew.home.at) && way.last() == Some(west), "{way:?}");
        // From half way along a leg, on and not back.
        assert_eq!(net.way([35., 0., 0.], net.nearest(*east)), [[40., 0., 0.]]);
        assert_eq!(net.round(0, false).last(), Some(&crew.pairs[0].round[0]));
    }

    #[test]
    fn a_crew_too_strong_for_one_player_does_not_load() {
        let mut crew = made_up();
        let two = crew.pairs[0].mobs.clone();
        crew.pairs[0].mobs.extend(two);
        crew.home.mobs.iter_mut().for_each(|m| m.from = Population::High);
        let why = crew.camps().unwrap_err().to_string();
        assert!(why.contains("one to three") && why.contains("at every density"), "{why}");
    }
}
