//! Survey once per world, independent of streamed meshes. Every position
//! below is in world metres. JSON positions are relative to the canopy.
use crate::encounters::Camp;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use solvane_rules::passage::{Bounds, Passages};
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Eclipse {
    period_s: f32,
    duration_s: f32,
    warning_s: f32,
    camps: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    eclipse: Eclipse,
    night: Vec<String>,
    wells: Vec<WellSpec>,
    camps: Vec<Camp>,
    occupied: Vec<Occupation>,
    caches: Vec<Cache>,
    locks: Vec<Lock>,
}

// Keep each building's name, address and floor in the map. Occupation
// changes who is there and what a visitor sees on the map today.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Occupation {
    venue: String,
    id: String,
    mobs: Vec<crate::encounters::CampMob>,
    #[serde(default)]
    named: Vec<[usize; 2]>,
}

pub(crate) fn occupied(town: &str, venue: &str) -> bool {
    town == "sylvaris" && plan().occupied.iter().any(|o| o.venue == venue)
}

impl Occupation {
    fn post(&self, town: &solvane_areas::world::Place) -> Camp {
        let v = town.venue(&self.venue).expect("occupied venue in Sylvaris");
        let [x, y, z] = v.at;
        Camp {
            id: self.id.clone(),
            name: v.name.clone(),
            at: [x, z],
            y: Some(y),
            mobs: self.mobs.clone(),
            named: self.named.clone(),
            ..Camp::empty()
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lock {
    pub id: String,
    pub name: String,
    pub source: [f32; 3],
    pub gate: [f32; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cache {
    id: String,
    at: [f32; 3],
    level: u32,
    yaw: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WellSpec {
    name: String,
    rim: [f32; 3],
    outward: [f32; 2],
    color: [u8; 3],
    petals: usize,
    #[serde(default)]
    mounting: Mounting,
    #[serde(default)]
    resonant: bool,
    guard: Option<(String, u32, u32)>,
}
// A promenade attaches to an existing deck. The others have independent
// collars. Guard changes must never move a shaft or change its controls.
#[derive(Deserialize, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Mounting {
    #[default]
    Promenade,
    Loft {
        height: f32,
    },
    Suspended {
        height: f32,
    },
    Gallery,
}

impl WellSpec {
    fn endpoints(&self, land: &Continent, origin: Vec3, dir: Vec3) -> (Vec3, Vec3) {
        let anchor = origin + Vec3::from_array(self.rim);
        let terrain = |p: Vec3| p.with_y(land.height(p.x, p.z));
        match self.mounting {
            Mounting::Promenade => {
                let top = anchor + dir * REACH + Vec3::Y * RISE;
                (terrain(top), top)
            }
            Mounting::Gallery => (terrain(anchor), anchor),
            Mounting::Loft { height } => {
                let foot = terrain(anchor);
                (foot, foot + Vec3::Y * height)
            }
            Mounting::Suspended { height } => (anchor, anchor + Vec3::Y * height),
        }
    }
}

fn plan() -> &'static Plan {
    static DATA: OnceLock<Plan> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/world/veridia/sylvaris.json"))
            .expect("Sylvaris survey")
    })
}

pub(crate) const R: f32 = 3.25;
pub(crate) const REACH: f32 = 20.;
pub(crate) const RISE: f32 = 1.84;
pub(crate) struct Well {
    pub foot: Vec3,
    pub lip: Vec3,
    pub outward: Vec3,
    pub color: Color,
    pub petals: usize,
    pub free_standing: bool,
    /// Low over the land, on legs of its own.
    pub loft: bool,
    pub resonant: bool,
    pub gallery: bool,
    pub name: &'static str,
}
impl Well {
    pub fn side(&self) -> Vec3 {
        Vec3::Y.cross(self.outward)
    }
    /// The box round the octagonal shaft, from just below the foot to
    /// just above the lip. The lift is the octagon inscribed in it.
    fn bounds(&self) -> Bounds {
        let half = Vec3::new(R, 0., R);
        Bounds {
            low: (self.foot - half - Vec3::Y * 2.).to_array(),
            high: (self.lip + half + Vec3::Y * 1.35).to_array(),
        }
    }
    /// Inside the octagonal column of light.
    pub fn holds(&self, p: Vec3) -> bool {
        self.bounds().holds_octagon(p.to_array())
    }
    fn field(&self, net: &mut Passages) {
        let half = Vec3::new(R, 0., R);
        let field = self.bounds();
        if self.resonant {
            let e = &plan().eclipse;
            net.periodic_lift(field, self.foot.y + 1.0, e.period_s, e.duration_s);
        } else {
            net.lift(field);
        }
        let apron = half + Vec3::new(3., 0., 3.);
        for p in [self.foot, self.lip] {
            let end = p - self.outward * 7.;
            net.protect(Bounds {
                low: (p.min(end) - apron - Vec3::Y * 2.).to_array(),
                high: (p.max(end) + apron + Vec3::Y * 4.).to_array(),
            });
        }
    }
}

#[derive(Default)]
pub(crate) struct City {
    pub wells: Vec<Well>,
    pub origin: Vec3,
    pub fields: Passages,
}
impl City {
    pub fn survey(land: &Continent) -> Self {
        let mut city = Self::default();
        let Some(g) = land
            .groves
            .iter()
            .find(|g| land.map.places[g.town].id == "sylvaris")
        else {
            return city;
        };
        let origin = Vec3::from_array(g.origin);
        city.origin = origin;
        for spec in &plan().wells {
            let dir = Vec3::new(spec.outward[0], 0., spec.outward[1]);
            let free_standing = spec.mounting != Mounting::Promenade;
            let (foot, lip) = spec.endpoints(land, origin, dir);
            let [r, g, b] = spec.color;
            let well = Well {
                foot,
                lip,
                outward: dir,
                color: rgb(r, g, b),
                petals: spec.petals,
                free_standing,
                loft: matches!(spec.mounting, Mounting::Loft { .. }),
                resonant: spec.resonant,
                gallery: spec.mounting == Mounting::Gallery,
                name: &spec.name,
            };
            well.field(&mut city.fields);
            city.wells.push(well);
        }
        // The entire fragment between the two displaced fields is protected.
        let flights: Vec<_> = city
            .wells
            .iter()
            .zip(&plan().wells)
            .filter(|(_, spec)| matches!(spec.mounting, Mounting::Suspended { .. }))
            .map(|(well, _)| well)
            .collect();
        for pair in flights.windows(2) {
            let (a, b) = (pair[0].lip, pair[1].foot);
            city.fields.protect(Bounds {
                low: (a.min(b) - Vec3::new(6., 2., 6.)).to_array(),
                high: (a.max(b) + Vec3::new(6., 4., 6.)).to_array(),
            });
        }
        city
    }
}

/// How far round a guarded well's foot the wild keeps out, so that only the
/// guards (and the city's own people) tell a visitor what waits above.
pub(crate) const WILD_CLEAR_M: f32 = 90.;

/// Whether `[x, z]` is within [`WILD_CLEAR_M`] of the foot of a guarded
/// well. Cheap: plan positions only, no height or survey.
pub(crate) fn near_a_well_foot(land: &Continent, x: f32, z: f32) -> bool {
    let Some(g) = land
        .groves
        .iter()
        .find(|g| land.map.places[g.town].id == "sylvaris")
    else {
        return false;
    };
    plan().wells.iter().filter(|w| w.guard.is_some()).any(|w| {
        let reach = if w.mounting == Mounting::Promenade { REACH } else { 0. };
        let fx = g.origin[0] + w.rim[0] + w.outward[0] * reach;
        let fz = g.origin[2] + w.rim[2] + w.outward[1] * reach;
        (x - fx).hypot(z - fz) < WILD_CLEAR_M
    })
}

pub(crate) fn locks() -> &'static [Lock] {
    &plan().locks
}

pub(crate) fn populate(land: &Continent, camps: &mut Vec<Camp>) {
    let city = City::survey(land);
    if city.wells.is_empty() {
        return;
    }
    let origin = city.origin;
    for (well, spec) in city.wells.iter().zip(&plan().wells) {
        let Some((id, low, high)) = &spec.guard else {
            continue;
        };
        for (i, (level, lateral)) in [(*low, -6.), (*high, 6.)].into_iter().enumerate() {
            let p = well.foot + well.outward * (14. + i as f32 * 4.) + well.side() * lateral;
            let camp = Camp::post(
                format!("syl_{id}_{i}"),
                format!("Well of {}", spec.name),
                [p.x, p.z],
                id.clone(),
                level,
            );
            camps.push(camp);
        }
    }
    let town = land.map.places.iter().find(|p| p.id == "sylvaris").unwrap();
    let occupied = plan().occupied.iter().map(|o| o.post(town));
    for mut camp in plan().camps.iter().cloned().chain(occupied) {
        camp.at[0] += origin.x;
        camp.at[1] += origin.z;
        if let Some(y) = &mut camp.y {
            *y += origin.y;
        }
        // A patrol on the decks gives a floor per point in canopy metres too.
        if let Some(floors) = camp.patrol.as_mut().and_then(|p| p.floors.as_mut()) {
            floors.iter_mut().for_each(|f| *f += origin.y);
        }
        let e = &plan().eclipse;
        if plan().night.contains(&camp.id) {
            camp.active.push("night".into());
        }
        if e.camps.contains(&camp.id) {
            camp.window = Some([e.period_s, e.duration_s, 0.]);
        }
        camp.sleeps = true;
        camps.push(camp);
    }
}

pub(crate) fn treasure(
    land: &Continent,
    rules: &solvane_rules::Rules,
) -> Result<Vec<crate::dungeon::delves::treasure::Cache>, String> {
    use solvane_rules::inventory::Thing;
    let Some(g) = land
        .groves
        .iter()
        .find(|g| land.map.places[g.town].id == "sylvaris")
    else {
        return Ok(Vec::new());
    };
    let mut caches = Vec::new();
    for spec in &plan().caches {
        let at = Vec3::from_array(g.origin) + Vec3::from_array(spec.at);
        let region = &land.map.regions[land.region_index(at.x, at.z)];
        let tradition = land.map.region_continent(region);
        let seed = solvane_areas::noise::hash3(land.map.seed ^ 0x53594c, at.x as i64, at.z as i64);
        let item = rules
            .loot(
                &solvane_rules::LootSource::Treasure {
                    level: spec.level,
                    region: tradition,
                },
                seed,
            )
            .and_then(|d| d.one())
            .map_err(|e| format!("{}: {e}", spec.id))?;
        caches.push(crate::dungeon::delves::treasure::Cache {
            id: format!("sylvaris_{}", spec.id),
            at: at.to_array(),
            yaw_deg: spec.yaw,
            reward: Thing::Gear(Box::new(item)),
        });
    }
    Ok(caches)
}

/// Shader phase for the entire party. Only side channels use the change in flow.
pub(crate) fn resonance(now: f32) -> u8 {
    let e = &plan().eclipse;
    let t = now.rem_euclid(e.period_s);
    if t < e.duration_s {
        2
    } else if t >= e.period_s - e.warning_s {
        1
    } else {
        0
    }
}

#[test]
fn the_amber_warning_precedes_reopening() {
    let e = &plan().eclipse;
    assert_eq!(resonance(e.duration_s), 0);
    assert_eq!(resonance(e.period_s - e.warning_s), 1);
    assert_eq!(resonance(e.period_s), 2);
    assert!(e
        .camps
        .iter()
        .all(|id| plan().camps.iter().any(|c| &c.id == id)));
}

/// Arrive just inside the light, already facing the safe exit above.
/// Derive inspection stops from the same survey as the field and the guards.
pub(crate) fn well_stops(land: &Continent) -> Vec<solvane_areas::destinations::Destination> {
    use solvane_areas::destinations::{Destination, Spot};
    City::survey(land)
        .wells
        .into_iter()
        .zip(&plan().wells)
        .map(|(well, spec)| {
            let towards = -well.outward;
            Destination {
                id: format!(
                    "sylvaris_well_{}",
                    well.name.to_ascii_lowercase().replace(' ', "_")
                ),
                name: format!("Sylvaris · {}", well.name),
                group: "dungeons".into(),
                spot: Spot {
                    at: Some([well.foot.x, well.foot.z]),
                    y: matches!(spec.mounting, Mounting::Suspended { .. }).then_some(well.foot.y),
                    yaw_deg: Some(flat::yaw_of(towards).rem_euclid(360.)),
                    ..Default::default()
                },
            }
        })
        .collect()
}

#[test]
fn the_guard_ladder_stays_legible_and_the_hunts_stay_optional() {
    let city = plan();
    let mut previous = 0;
    for w in &city.wells {
        let [x, z] = w.outward;
        assert!(x.abs() + z.abs() == 1. && x * z == 0.);
        if let Some((_, first, last)) = w.guard {
            assert!(previous < first && first <= last);
            previous = last;
        }
    }
    assert_eq!(previous, 39);
    for id in &city.night {
        assert!(
            city.camps.iter().any(|c| &c.id == id) || city.occupied.iter().any(|c| &c.id == id)
        );
    }
    let mut rares = std::collections::BTreeSet::new();
    let camps = city.camps.iter().map(|c| (&c.mobs, &c.named));
    let sites = city.occupied.iter().map(|c| (&c.mobs, &c.named));
    for (mobs, pairs) in camps.chain(sites) {
        for &[rare, regular] in pairs {
            let (a, b) = (&mobs[rare], &mobs[regular]);
            assert_eq!(a.at, b.at);
            assert!(a.level >= b.level && rares.insert(&a.creature));
        }
    }
    assert_eq!(rares.len(), 14);
}

/// Arnd (2026-12-20): the guards at a well's foot tell what waits above. No
/// one near the foot or within reach of the top lies outside their band.
#[test]
fn a_wells_guards_speak_for_its_foot_and_its_top() {
    use engine::glam::Vec3Swizzles;
    let map: serde_json::Value =
        serde_json::from_str(include_str!("../../data/world/veridia/map.json")).unwrap();
    let town = (map["places"].as_array().unwrap().iter())
        .find(|p| p["id"] == "sylvaris")
        .unwrap();
    let venue = |id: &str| -> Vec3 {
        let v = (town["venues"].as_array().unwrap().iter())
            .find(|v| v["id"] == id)
            .unwrap();
        Vec3::from_array(serde_json::from_value(v["at"].clone()).unwrap())
    };
    // Every resident in canopy metres; a camp without a height is on the ground.
    let mut residents: Vec<(String, Option<Vec3>, Vec2, u32)> = Vec::new();
    for c in &plan().camps {
        for (k, m) in c.mobs.iter().enumerate() {
            let ([x, z], near) = c.home(k);
            let at = Vec2::new(x, z);
            let y = near.map(|y| Vec3::new(at.x, y, at.y));
            residents.push((c.id.clone(), y, at, m.level));
            // A patrol speaks for every bend of its way.
            let Some(patrol) = &c.patrol else { continue };
            for (i, bend) in patrol.route.iter().enumerate() {
                let at = Vec2::new(c.at[0] + bend[0], c.at[1] + bend[1]);
                let floor = patrol.floors.as_ref().map(|f| f[i]);
                let y = floor.map(|y| Vec3::new(at.x, y, at.y));
                residents.push((c.id.clone(), y, at, m.level));
            }
        }
    }
    for o in &plan().occupied {
        let v = venue(&o.venue);
        for m in &o.mobs {
            residents.push((o.id.clone(), Some(v), v.xz(), m.level));
        }
    }
    for w in plan().wells.iter().filter(|w| w.guard.is_some()) {
        let (_, low, high) = w.guard.clone().unwrap();
        assert!(w.mounting == Mounting::Promenade, "{}", w.name);
        let dir = Vec3::new(w.outward[0], 0., w.outward[1]);
        let lip = Vec3::from_array(w.rim) + dir * REACH + Vec3::Y * RISE;
        for (id, high_up, at, level) in &residents {
            let near = match high_up {
                Some(p) => (p.y - lip.y).abs() < 8. && at.distance(lip.xz()) < 75.,
                None => at.distance(lip.xz()) < 60.,
            };
            assert!(
                !near || (low..=high).contains(level),
                "{id} at level {level} by the {} well, whose guards are {low} to {high}",
                w.name
            );
        }
    }
}
