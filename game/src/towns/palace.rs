//! The Palace of the Thirteenth Hour. The same deck/flight survey supplies
//! sight boxes, walking, restoration, enemy posts, passenger fields and art.
use super::MapTowns;
use crate::{
    encounters::Camp,
    host::Mechanism,
    nav::streets::Streets,
    sylvaris::{Well, R},
};
use engine::prelude::*;
use solvane_areas::{continent::Continent, world::PalaceSurvey};
use solvane_rules::passage::Passages;
use std::collections::BTreeMap;
use thirteenth_hour::room::{side_named, ROOM};
mod glass;
pub(super) mod life;
pub(super) use glass::Build;
pub(super) use life::Life;
pub use life::Onlooker;

const HALF: f32 = 2.65;
const STEP: f32 = 0.175;
const Y: Vec3 = Vec3::Y;
const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;

/// Mutate only via Palace::survey. Coordinates in decks and walks are local.
pub(super) struct Palace {
    source: &'static PalaceSurvey,
    pub origin: Vec3,
    decks: BTreeMap<&'static str, Deck>,
    walks: Vec<Flight>,
    streets: Streets,
    pub wells: Vec<Well>,
    pub fields: Passages,
}

// Mutate only via Palace::survey. Floor queries and physical surfaces share slabs.
struct Deck {
    center: Vec3,
    half: Vec3,
    exits: Vec<Vec3>,
    slabs: Vec<(Vec3, Vec3)>,
}

impl Deck {
    fn cut_lip(&mut self) {
        let p = self.center;
        let half = self.half;
        let r = R - 0.18;
        self.slabs.clear();
        for side in [-1., 1.] {
            self.slabs.push((
                p + Z * side * (half.z + r) * 0.5,
                Vec3::new(half.x * 2., 0., half.z - r),
            ));
            self.slabs.push((
                p + X * side * (half.x + r) * 0.5,
                Vec3::new(half.x - r, 0., r * 2.),
            ));
            for z in [-1., 1.] {
                for i in 0..12 {
                    let w = (2. * r - R * std::f32::consts::SQRT_2) / 12.;
                    let h = w * (12 - i) as f32;
                    self.slabs.push((
                        p + X * side * (r - h * 0.5) + Z * z * (r - w * (i as f32 + 0.5)),
                        Vec3::new(h, 0., w),
                    ));
                }
            }
        }
    }

    fn supports(&self, p: Vec3) -> bool {
        let d = (p - self.center).abs();
        d.x <= self.half.x
            && d.z <= self.half.z
            && self.slabs.iter().any(|(top, span)| {
                let d = (p - *top).abs();
                d.x <= span.x * 0.5 + 0.001 && d.z <= span.z * 0.5 + 0.001
            })
    }
}

struct Flight {
    start: Vec3,
    end: Vec3,
    dir: Vec3,
    run: f32,
    count: usize,
}

impl Flight {
    fn new(start: Vec3, end: Vec3) -> Self {
        let d = (end - start).with_y(0.);
        Self {
            start,
            end,
            dir: d.normalize(),
            run: d.length(),
            count: (((end.y - start.y).abs() / STEP).ceil() as usize).max(1),
        }
    }
    fn top(&self, i: usize) -> f32 {
        let i = if self.end.y > self.start.y { i + 1 } else { i };
        self.start.y + (self.end.y - self.start.y) * i as f32 / self.count as f32
    }
    fn floor(&self, p: Vec3) -> Option<f32> {
        let delta = p - self.start;
        let s = delta.dot(self.dir);
        if s < 0. || s > self.run || delta.dot(self.dir.cross(Y)).abs() > HALF {
            return None;
        }
        Some(self.start.lerp(self.end, s / self.run).y)
    }
}

impl Palace {
    fn datum(land: &Continent) -> Option<(&'static PalaceSurvey, Vec3)> {
        let plan = land.map.palace()?;
        let town = land.map.places.iter().find(|p| p.id == "cinderwick")?;
        let [x, z] = town.at;
        Some((
            plan,
            Vec3::from_array(plan.origin(town.at, land.height(x, z))),
        ))
    }

    pub(super) fn survey(land: &Continent) -> Option<Self> {
        let (source, origin) = Self::datum(land)?;
        let mut decks: BTreeMap<_, _> = source
            .decks
            .iter()
            .map(|(key, &[x, y, z, u, v])| {
                (
                    key.as_str(),
                    Deck {
                        center: Vec3::new(x, y, z),
                        half: Vec3::new(u, 0., v),
                        exits: vec![],
                        slabs: vec![(Vec3::new(x, y, z), Vec3::new(2. * u, 0., 2. * v))],
                    },
                )
            })
            .collect();
        let mut walks = vec![];
        decks.get_mut("bowl").unwrap().exits.push(-X);
        let mut lanes = vec![];
        for pair in source.ways.iter().flat_map(|way| way.windows(2)) {
            let (a, b) = (pair[0].as_str(), pair[1].as_str());
            let (p, q) = (decks[a].center, decks[b].center);
            // Exits are cardinal keys. Normalizing a 55 m vector can leave
            // its long component one ULP short and put a rail across a door.
            let dir = if q.x == p.x {
                Z * (q.z - p.z).signum()
            } else {
                X * (q.x - p.x).signum()
            };
            let start = p + dir * decks[a].half;
            let end = q - dir * decks[b].half;
            decks.get_mut(a).unwrap().exits.push(dir);
            decks.get_mut(b).unwrap().exits.push(-dir);
            walks.push(Flight::new(start, end));
            lanes.push(vec![p, start, end, q]);
        }
        let mut fields = Passages::default();
        let chambers: std::collections::BTreeSet<_> = source
            .encounters
            .iter()
            .map(|(key, ..)| key.as_str())
            .collect();
        for key in chambers {
            let d = &decks[key];
            let p = origin + d.center;
            fields.room(solvane_rules::passage::Bounds {
                low: (p - d.half - Y * 2.).to_array(),
                high: (p + d.half + Y * 12.).to_array(),
            });
        }
        let wells = source
            .wells
            .iter()
            .map(|(name, base, top)| {
                let roof = decks.get_mut(top.as_str()).unwrap();
                roof.cut_lip();
                let lip = origin + roof.center;
                let outward = -roof.exits[0];
                let foot = match base {
                    Some(k) => origin + decks[k.as_str()].center,
                    None => lip.with_y(land.drawn_height(lip.x, lip.z)),
                };
                let w = Well {
                    foot,
                    lip,
                    outward,
                    name,
                    color: if base.is_none() {
                        rgb(63, 238, 230)
                    } else {
                        rgb(255, 195, 94)
                    },
                    petals: 13,
                    free_standing: true,
                    loft: false,
                    resonant: false,
                    gallery: false,
                };
                w.field(&mut fields);
                w
            })
            .collect();
        Some(Self {
            source,
            origin,
            decks,
            walks,
            streets: Streets::new(origin, lanes),
            wells,
            fields,
        })
    }

    fn inside(&self, p: Vec3) -> bool {
        p.y >= -20. && p.y <= 125. && p.x.abs() < 155. && p.z.abs() < 160.
    }
    pub fn floor(&self, feet: [f32; 3]) -> Option<f32> {
        let p = Vec3::from_array(feet) - self.origin;
        if !self.inside(p) {
            return None;
        }
        // On a wall or overhead the floor is where the feet are.
        if let Some(Underfoot { up, high }) = self.arch().underfoot(feet.into()) {
            return Some(if up.y > 0.999 { feet[1] - high } else { feet[1] });
        }
        self.decks
            .values()
            .filter_map(|deck| deck.supports(p).then_some(deck.center.y))
            .chain(self.walks.iter().filter_map(|walk| walk.floor(p)))
            .filter(|&y| (p.y - y).abs() <= 4.)
            .min_by(|a, b| (p.y - *a).abs().total_cmp(&(p.y - *b).abs()))
            .map(|y| self.origin.y + y)
    }

    pub fn network(&self, feet: [f32; 3]) -> Option<&Streets> {
        self.inside(Vec3::from_array(feet) - self.origin)
            .then_some(&self.streets)
    }

    fn arch(&self) -> thirteenth_hour::ArchSite {
        let d = &self.decks["bowl"];
        thirteenth_hour::ArchSite::west_of(self.origin + d.center - X * d.half.x)
    }

    fn fixtures(
        &self,
    ) -> impl Iterator<Item = (Vec3, &'static str, &'static str, &'static str)> + '_ {
        self.source
            .clues
            .iter()
            .map(|(key, room, x, z, title, read)| {
                (
                    Vec3::from_array(self.source.local(room, *x, *z)),
                    key.as_str(),
                    title.as_str(),
                    read.as_str(),
                )
            })
    }

    /// Her notes lie on six floors: each has its own way up.
    fn ada_notes(&self) -> impl Iterator<Item = Mechanism> + '_ {
        let room = self.arch().room();
        self.source.ada.iter().map(move |(key, side, right, ahead, high, title, read)| {
            let side = side_named(side).unwrap_or_else(|| panic!("{key}: Ada's room has no side {side:?}"));
            let (p, up) = ROOM.at(side, *right, *ahead);
            Mechanism::reading(key, (room + p + up * *high).to_array(), title, read)
        })
    }

    pub fn build(&self) -> EngineResult<Build> {
        Build::prepare(self)
    }
}

pub(crate) fn well_stops(land: &Continent) -> Vec<solvane_areas::destinations::Destination> {
    let Some(house) = Palace::survey(land) else {
        return vec![];
    };
    house
        .wells
        .iter()
        .zip(&house.source.wells)
        .map(|(well, (_, base, _))| {
            well.stop(
                "thirteenth_hour",
                "Palace of the Thirteenth Hour",
                base.is_some(),
            )
        })
        .collect()
}

pub(crate) fn populate(land: &Continent, camps: &mut Vec<Camp>) {
    let Some((source, origin)) = Palace::datum(land) else {
        return;
    };
    for (i, (key, x, z, id, level)) in source.encounters.iter().enumerate() {
        let p = origin + Vec3::from_array(source.local(key, *x, *z));
        let mut camp = Camp::post(
            format!("th_{key}_{i}"),
            source.rooms[key].clone(),
            [p.x, p.z],
            id.clone(),
            *level,
        );
        camp.y = Some(p.y);
        camps.push(camp);
    }
}

impl MapTowns {
    pub fn inverted_arch(&self) -> Option<thirteenth_hour::ArchSite> {
        self.palace.as_ref().map(Palace::arch)
    }
    pub fn palace_clues(&self) -> Vec<Mechanism> {
        self.palace
            .iter()
            .flat_map(|house| {
                let decks = house.fixtures().map(|(p, key, title, read)| {
                    Mechanism::reading(key, (house.origin + p + Y).to_array(), title, read)
                });
                decks.chain(house.ada_notes()).chain([Mechanism::cupboard(life::cupboard(house).to_array())])
            })
            .collect()
    }
    pub fn palace_landings(&self) -> impl Iterator<Item = (&'static str, [f32; 3])> + '_ {
        self.palace
            .iter()
            .flat_map(|h| h.wells.iter().map(|w| (w.name, w.foot.to_array())))
    }
    pub(super) fn well_sites(&self) -> impl Iterator<Item = (&[Well], &Passages)> {
        self.canopies
            .iter()
            .map(|d| (d.city.wells.as_slice(), &d.city.fields))
            .chain(self.palace.iter().map(|p| (p.wells.as_slice(), &p.fields)))
    }
}
