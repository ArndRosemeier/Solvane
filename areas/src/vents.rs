//! What blows out of the ground on its own beat, the same in a dungeon and
//! under the open sky: a dungeon names its vents among its `fittings`, a
//! region in the `vents` of its file. Both come through [`Blow::zone`], so
//! one host clock, one harm and one look hold for all of them.

use crate::continent::Continent;
use crate::dungeon::{Flies, HazardKind, HazardZone, SWOOP_LASTS_S, SWOOP_WARNS_S};
use crate::life::RegionLife;
use crate::world::{WorldMap, P2};
use serde::Deserialize;
use solvane_base::flat;

/// Of a swoop: the beast's body is away about ten seconds, and sits for a while after that.
const SWOOP_PERIOD_S: f32 = 14.;
/// A vent of the open land comes no more often: there is always time to walk past it.
const OPEN_PERIOD_S: f32 = 8.;
/// How far beside a vent of the open land one is out of it, m.
const BESIDE_M: f32 = 1.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum VentOf {
    /// Fire out of cracks with melt in them.
    #[default]
    Melt,
    /// White steam: out of an iron valve in a dungeon, out of a cone of sinter in the open.
    Steam,
    /// Foul gas out of a crack in the ground, in the open: it creeps out low and lies there.
    Gas,
    /// A puffball that swells, bursts and blinds whoever stands in its dust (`ai.json` `vents.dust`).
    Dust,
    /// Wind over open ground: it carries people along and hurts nobody.
    Gust,
    /// What runs through the water of a pool from a cable that hangs in it.
    Current,
    /// A cloud of blight out of a standing censer: it rolls down and lies on the floor.
    Censer,
    /// A winged beast that sweeps low over open ground and breathes frost on it. Its shadow comes first.
    Swoop,
}

/// How a vent blows.
#[derive(Clone, Debug)]
pub struct Blow {
    pub of: VentOf,
    pub radius_m: f32,
    /// How far up it reaches, m; `None`: as far as its kind does.
    pub height_m: Option<f32>,
    pub period_s: f32,
    /// Every half second, to a player, a companion or a pet; and to an enemy in a fight.
    pub damage: f32,
    pub foes: Option<f32>,
    /// Where a gust carries people (x, z in m/s), or the line of a swoop (m).
    pub to: Option<P2>,
    /// The camp whose first one sweeps.
    pub by: Option<String>,
}

impl Blow {
    fn sound(&self) -> bool {
        let sweeps = self.of == VentOf::Swoop;
        let kind = match (self.of, self.to) {
            (VentOf::Swoop, Some([x, z])) => {
                self.damage > 0. && self.period_s >= SWOOP_PERIOD_S && self.foes.is_none() && (12.0..=40.0).contains(&x.hypot(z))
            }
            // Slower than a run, so that whoever leans into it holds out.
            (VentOf::Gust, Some([x, z])) => self.damage == 0. && self.foes.is_none() && (1.0..=5.0).contains(&x.hypot(z)),
            (VentOf::Gust | VentOf::Swoop, None) | (_, Some(_)) => false,
            // How far up the water stands is its pool's to say.
            (VentOf::Current, None) => self.height_m.is_some() && self.harms(),
            _ => self.harms(),
        };
        kind && self.radius_m > 0. && self.period_s >= 3. && self.by.is_some() == sweeps
    }

    fn harms(&self) -> bool {
        self.damage > 0. && self.foes.is_none_or(|f| f > 0.)
    }

    /// The zone the host works with, or `None` where the numbers do not fit the kind.
    pub fn zone(&self, id: &str, site: &str, at: [f32; 3], refuge: [f32; 3]) -> Option<HazardZone> {
        if !self.sound() {
            return None;
        }
        let sweeps = self.of == VentOf::Swoop;
        let (kind, high) = match self.of {
            VentOf::Melt => (HazardKind::ThermalFissure, 2.6),
            VentOf::Steam => (HazardKind::Steam, 2.6),
            VentOf::Gas => (HazardKind::Gas, 2.),
            VentOf::Dust => (HazardKind::Dust, 2.6),
            VentOf::Censer => (HazardKind::Censer, 2.6),
            VentOf::Gust => (HazardKind::Gust, 4.),
            VentOf::Swoop => (HazardKind::Swoop, 4.),
            VentOf::Current => (HazardKind::Current, 0.),
        };
        Some(HazardZone {
            id: id.into(),
            site: site.into(),
            kind,
            room: 0,
            center: at,
            radius_m: self.radius_m,
            height_m: self.height_m.unwrap_or(high),
            period_s: self.period_s,
            warn_frac: if sweeps { SWOOP_WARNS_S / self.period_s } else { 0.25 },
            active_frac: if sweeps { SWOOP_LASTS_S / self.period_s } else { 0.23 },
            damage_per_tick: self.damage,
            foes_per_tick: self.foes,
            push: self.to.filter(|_| !sweeps),
            flies: self.by.clone().zip(self.to).map(|(by, lane)| Flies { by, lane }),
            escape_at: refuge,
            swims: vec![],
            keeper: None,
        })
    }
}

/// A vent under the open sky: one entry of `vents` in a region's file.
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct OpenVent {
    #[serde(default)]
    pub note: String,
    /// Its own name in the region.
    pub id: String,
    /// The place of the map it belongs to, and how far east and south of the pin it lies, m.
    pub place: String,
    #[serde(default)]
    pub offset_m: P2,
    /// `steam`, `melt`, `gas`, `dust` or `gust`.
    pub of: VentOf,
    pub radius: f32,
    /// From one blow to the next, s. It hisses for a quarter of it first.
    pub period: f32,
    /// To a player, a companion or a pet, every half second. None for a gust.
    #[serde(default)]
    pub damage: f32,
    /// To an enemy who is in a fight, every half second. Left out: it spares them.
    #[serde(default)]
    pub foes: Option<f32>,
    /// Where a gust carries people (x, z in m/s).
    #[serde(default)]
    pub to: Option<P2>,
}

impl OpenVent {
    fn blow(&self) -> Blow {
        Blow {
            of: self.of,
            radius_m: self.radius,
            height_m: None,
            period_s: self.period,
            damage: self.damage,
            foes: self.foes,
            to: self.to,
            by: None,
        }
    }

    /// Where it lies on `map` (x, z).
    pub fn at(&self, map: &WorldMap) -> Option<P2> {
        let [x, z] = map.places.iter().find(|p| p.id == self.place)?.at;
        Some([x + self.offset_m[0], z + self.offset_m[1]])
    }

    /// What is wrong with it as it is written.
    fn fault(&self, map: &WorldMap) -> Option<&'static str> {
        let open = matches!(self.of, VentOf::Steam | VentOf::Melt | VentOf::Gas | VentOf::Dust | VentOf::Gust);
        if self.id.trim().is_empty() {
            Some("a vent needs an id")
        } else if self.at(map).is_none() {
            Some("the map has no such place")
        } else if !open {
            Some("under the open sky blow steam, melt, gas, dust and gust")
        } else if self.period < OPEN_PERIOD_S {
            Some("period 8 s or more")
        } else if self.blow().zone("", "", [0.; 3], [0.; 3]).is_none() {
            Some("radius, damage, foes or to do not fit its kind")
        } else {
            None
        }
    }

    /// The zone on the land. One gets out of it to the side where the ground is most level.
    pub fn zone(&self, region: &str, c: &Continent) -> Option<HazardZone> {
        let [x, z] = self.at(&c.map)?;
        let at = [x, c.height(x, z), z];
        let beside = (0..8).map(|i| {
            let (sin, cos) = (std::f32::consts::TAU * i as f32 / 8.).sin_cos();
            let (x, z) = (x + sin * (self.radius + BESIDE_M), z + cos * (self.radius + BESIDE_M));
            [x, c.height(x, z), z]
        });
        let refuge = beside.min_by(|a, b| (a[1] - at[1]).abs().total_cmp(&(b[1] - at[1]).abs()))?;
        let id = format!("{region}:{}", self.id);
        self.blow().zone(&id, &format!("open_vent:{id}"), at, refuge)
    }
}

/// Nothing blows this near to a way or to where a camp stands, m beyond its reach.
const OFF_ROADS_M: f32 = 3.;
const OFF_CAMPS_M: f32 = 6.;
/// Steeper ground lets the steam out of its side.
const SLOPE: f32 = 0.35;

/// What is wrong with where a region's vents lie on the land: on a road, on
/// a camp, in the water, on a slope or in the next region.
pub fn ground_faults(region: &str, life: &RegionLife, c: &Continent) -> Vec<String> {
    let mut why = vec![];
    for v in &life.vents {
        let Some([x, z]) = v.at(&c.map) else { continue };
        let mut say = |what: String| why.push(format!("region {region}: vent {} {what}", v.id));
        let there = &c.map.regions[c.region_index(x, z)].id;
        if there != region {
            say(format!("lies in {there}"));
        }
        if c.water_level(x, z).is_some_and(|w| w >= c.height(x, z)) {
            say("lies under water".into());
        }
        if c.slope(x, z) > SLOPE {
            say(format!("lies on a slope of {:.2}", c.slope(x, z)));
        }
        if let Some(r) = c.road_at(x, z).filter(|r| r.distance < r.width_m * 0.5 + v.radius + OFF_ROADS_M) {
            say(format!("lies {:.0} m from the middle of a road", r.distance));
        }
        for camp in &life.at_places {
            let Some(at) = c.map.places.iter().find(|p| p.id == camp.place).map(|p| p.at) else { continue };
            let at = [at[0] + camp.offset_m[0], at[1] + camp.offset_m[1]];
            let d = flat::dist(at, [x, z]);
            if d < v.radius + OFF_CAMPS_M {
                say(format!("lies {d:.0} m from the camp {}", camp.recipe));
            }
        }
    }
    why
}

/// What is wrong with the vents of one region: numbers, and two over each other.
pub fn faults(vents: &[OpenVent], map: &WorldMap) -> Vec<String> {
    let mut why: Vec<String> =
        vents.iter().filter_map(|v| v.fault(map).map(|f| format!("vent {}: {f}", v.id))).collect();
    for (i, a) in vents.iter().enumerate() {
        for b in &vents[..i] {
            let (Some(p), Some(q)) = (a.at(map), b.at(map)) else { continue };
            if a.id == b.id {
                why.push(format!("two vents {}", a.id));
            } else if flat::dist(p, q) < a.radius + b.radius + BESIDE_M {
                why.push(format!("vents {} and {} leave no room between them", a.id, b.id));
            }
        }
    }
    why
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> WorldMap {
        crate::read(&solvane_base::repo::data().join("world/veridia/map.json")).unwrap()
    }

    fn vent(change: impl FnOnce(&mut OpenVent)) -> OpenVent {
        let mut v: OpenVent = serde_json::from_str(
            r#"{"id": "one", "place": "penny_springs", "of": "steam", "radius": 2.2, "period": 14, "damage": 5, "foes": 9}"#,
        )
        .unwrap();
        change(&mut v);
        v
    }

    #[test]
    fn a_vent_has_time_between_its_blows_and_numbers_that_fit_its_kind() {
        let map = map();
        let wrong = |v: OpenVent| faults(&[v], &map).len();
        assert_eq!(wrong(vent(|_| {})), 0);
        assert_eq!(wrong(vent(|v| v.period = 5.)), 1);
        assert_eq!(wrong(vent(|v| v.damage = 0.)), 1);
        assert_eq!(wrong(vent(|v| v.place = "nowhere".into())), 1);
        assert_eq!(wrong(vent(|v| v.of = VentOf::Current)), 1);
        let gust = |v: &mut OpenVent| (v.of, v.damage, v.foes, v.to) = (VentOf::Gust, 0., None, Some([3., 0.]));
        assert_eq!(wrong(vent(gust)), 0);
        let near = vent(|v| (v.id, v.offset_m) = ("two".into(), [4., 0.]));
        assert_eq!(faults(&[vent(|_| {}), near], &map).len(), 1, "nobody could stand between them");
    }
}
