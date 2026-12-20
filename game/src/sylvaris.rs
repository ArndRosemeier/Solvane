//! Survey once per world, independent of streamed meshes. Every position
//! below is in world metres. JSON positions are relative to the canopy.
use crate::encounters::Camp;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::Continent;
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
    pub resonant: bool,
    pub gallery: bool,
    pub name: &'static str,
}
impl Well {
    pub fn side(&self) -> Vec3 {
        Vec3::Y.cross(self.outward)
    }
    fn field(&self, net: &mut Passages) {
        let half = Vec3::new(R, 0., R);
        let field = Bounds {
            low: (self.foot - half - Vec3::Y * 2.).to_array(),
            high: (self.lip + half + Vec3::Y * 1.35).to_array(),
        };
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
            .treasure_gear(spec.level, seed, tradition)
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
                    yaw_deg: Some(towards.x.atan2(towards.z).to_degrees().rem_euclid(360.)),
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
