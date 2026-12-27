//! Survey once after town cuts. Map marks, both portal planes, paving and
//! the land beneath them all follow the same radial layout.
use crate::{continent::Continent, world::WorldMap};

pub const HUB: &str = "cinderwick";
const CENTRE: [f32; 2] = [-1650., 3351.];
pub const TOWN_BEARING: f32 = 31.5;
const RADIUS: f32 = 40.;
const APRON: f32 = 52.;
/// The archive looks down the gap between the fifth and sixth pavilions.
pub const ARCHIVE_BEARING: f32 = TOWN_BEARING + 20.;
pub const ARCHIVE_DISTANCE: f32 = 74.;
const ARCHIVE_PAD: f32 = 24.;

/// The projected centre for placing residents before terrain height is known.
pub fn archive_site(map: &WorldMap) -> Option<[f32; 3]> {
    markers(map).next().map(|_| archive([CENTRE[0], 0., CENTRE[1]]))
}

pub fn archive([x, y, z]: [f32; 3]) -> [f32; 3] {
    let (s, c) = ARCHIVE_BEARING.to_radians().sin_cos();
    [x - s * ARCHIVE_DISTANCE, y, z - c * ARCHIVE_DISTANCE]
}

const HOUSE: f32 = 13.;
const SILL: f32 = 0.12;

// In procession order, leaving the gap between last and first open towards town.
// At the far ends the bearings look OUT, towards the approach (+Z is 0).
const CONSULATES: [(&str, &str, [f32; 2], f32); 9] = [
    ("valenport", "Valenport", [-2429.0, -203.0], 100.4),
    ("brambleford", "Brambleford", [923.0, -1219.0], 333.4),
    ("solkara", "Solkara", [-1454.0, 4550.0], 289.7),
    ("grom_vash", "Grom-Vash", [4058.0, -2430.0], 257.0),
    ("kraghold", "Kraghold", [1609.0, -4956.0], 0.0),
    ("khaz_durn", "Khaz-Dûrn", [9057.0, -1191.0], 45.0),
    ("vael_root", "Vael-Root", [7441.0, -1167.0], 47.8),
    ("sylvaris", "Sylvaris", [6889.0, 983.0], 86.4),
    ("oakhaven", "Oakhaven", [-417.0, -2097.0], 47.3),
];
pub const CITIES: [&str; CONSULATES.len()] = {
    let mut ids = [""; CONSULATES.len()];
    let mut i = 0;
    while i < ids.len() {
        ids[i] = CONSULATES[i].0;
        i += 1;
    }
    ids
};

#[derive(Debug, Clone, Copy)]
pub struct Station {
    pub city: &'static str,
    pub name: &'static str,
    pub hub: bool,
    pub feet: [f32; 3],
    pub yaw: f32,
}

impl Station {
    /// The map and the brass name over the arch must point to the same shore.
    pub fn destination_name(self) -> &'static str {
        if self.hub {
            self.name
        } else {
            "Cinderwick"
        }
    }

    pub fn owner(self) -> &'static str {
        if self.hub {
            HUB
        } else {
            self.city
        }
    }
    pub fn at(self) -> [f32; 2] {
        [self.feet[0], self.feet[2]]
    }
}

/// Chart coordinates are available even before loading terrain.
pub fn markers(map: &WorldMap) -> impl Iterator<Item = Station> + '_ {
    let built = |id: &str| {
        map.places
            .iter()
            .any(|p| p.id == id && p.kind == "settlement")
    };
    let open = map.id == "veridia" && built(HUB) && CITIES.iter().all(|id| built(id));
    CONSULATES
        .into_iter()
        .enumerate()
        .filter(move |_| open)
        .flat_map(|(i, (city, name, [x, z], yaw))| {
            let bearing = TOWN_BEARING + (i as f32 + 0.5) * 360. / CITIES.len() as f32;
            let (s, c) = bearing.to_radians().sin_cos();
            [
                Station {
                    city,
                    name,
                    hub: true,
                    feet: [CENTRE[0] + s * RADIUS, 0., CENTRE[1] + c * RADIUS],
                    yaw: (bearing + 180.).rem_euclid(360.),
                },
                Station {
                    city,
                    name,
                    hub: false,
                    feet: [x, 0., z],
                    yaw,
                },
            ]
        })
}

pub fn stations(land: &Continent) -> Vec<Station> {
    markers(&land.map)
        .map(|mut p| {
            let [x, z] = p.at();
            p.feet[1] = land.height(x, z) + SILL;
            p
        })
        .collect()
}

/// Mutate only via Foundations::survey. Horizontal rock pads never straddle roads.
#[derive(Default, engine_shelf::Keep)]
pub(crate) struct Foundations(Vec<([f32; 2], f32, f32)>, Option<crate::cellars::Cellars>);

impl Foundations {
    pub(crate) fn survey(land: &Continent) -> Self {
        let mut pads = Vec::new();
        let mut cellars = None;
        for station in markers(&land.map) {
            let (at, r) = if station.hub {
                if !pads.is_empty() {
                    continue;
                }
                (CENTRE, APRON)
            } else {
                (station.at(), HOUSE)
            };
            let h = land.height(at[0], at[1]);
            pads.push((at, r, h));
            if station.hub {
                let [x, _, z] = archive([at[0], h, at[1]]);
                pads.push(([x, z], ARCHIVE_PAD, h));
                cellars = Some(crate::cellars::Cellars { centre: [x, h, z] });
            }
        }
        Self(pads, cellars)
    }
    pub(crate) fn grade(&self, x: f32, z: f32, h: f32) -> f32 {
        let mut graded = h;
        let mut closest = 1.;
        for &([a, b], r, y) in &self.0 {
            let d2 = (x - a) * (x - a) + (z - b) * (z - b);
            let ease = if r == APRON { 3.5 } else { 6. };
            if d2 < (r + ease) * (r + ease) {
                let k = ((d2.sqrt() - r) / ease).max(0.);
                if k < closest {
                    closest = k;
                    graded = y + (h - y) * solvane_base::ease::s_curve(k);
                }
            }
        }
        graded
    }
    pub(crate) fn clear(&self, x: f32, z: f32, extra: f32) -> bool {
        self.0.iter().any(|&([a, b], r, _)| {
            (x - a) * (x - a) + (z - b) * (z - b) <= (r + extra) * (r + extra)
        })
    }
    pub(crate) fn cellars(&self) -> Option<&crate::cellars::Cellars> {
        self.1.as_ref()
    }
    pub(crate) fn centre(&self) -> Option<[f32; 3]> {
        self.0.first().map(|&([x, z], _, h)| [x, h, z])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_base::flat;
    
    fn map() -> WorldMap {
        WorldMap::load(
            solvane_base::repo::data(),
            "veridia",
        )
        .unwrap()
    }
    #[test]
    fn every_embassy_has_one_separate_signed_return() {
        let mut map = map();
        let all: Vec<_> = markers(&map).collect();
        assert_eq!(all.len(), 18);
        for (i, p) in all.iter().enumerate() {
            let [x, z] = p.at();
            assert!(map.on_land(p.at()), "{}", p.city);
            assert_eq!(
                all.iter()
                    .filter(|q| q.city == p.city && p.hub != q.hub)
                    .count(),
                1
            );
            for other in &all[..i] {
                let [a, b] = other.at();
                assert!((x - a).hypot(z - b) > 20.);
            }
            if p.hub {
                let [s, c] = flat::toward(p.yaw);
                assert!(flat::dist([x + s * RADIUS, z + c * RADIUS], CENTRE) < 0.01);
            } else {
                let town = map.places.iter().find(|q| q.id == p.city).unwrap();
                assert!(flat::dist([x, z], town.at) > town.footprint_m.unwrap() + 35.);
            }
        }
        map.places.retain(|p| p.id != "sylvaris");
        assert_eq!(markers(&map).count(), 0);
        let code = include_str!("embassies.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!code.contains("pub const CONSULATES") && !code.contains("pub const CENTRE"));
        assert!(include_str!("continent.rs").contains("self.circle.grade("));
        assert!(include_str!("farmland.rs").contains("embassy_clearance("));
        assert!(include_str!("overland_cells/homes.rs").contains("embassy_clearance("));
    }
}
