//! Towns from the world map: each settlement place of
//! `data/world/<continent>/map.json` becomes an Engine [`TownSite`], which
//! `engine::settlement::town::plan_town` lays out and `spawn_town` draws.
//!
//! How a place reads (agreed with the world plan, 2026-12-07):
//! `footprint_m` is the town's radius; `size` names an Engine size
//! (waystation 0, hamlet 1, village 2, town 3, capital 4); `culture` names
//! how its people build ([`culture`]); the gates face the map's roads, so a
//! road line that leaves the footprint is a road out of town ([`road_dirs`]).
//! A place's `wall` walls it (stone or a palisade), its `districts` are
//! quarters of other peoples, its `harbour` names the shore (a harbour is
//! planned only where `TownSite::water` says the sea is: the continent's
//! water function, when it lands). Cultures Engine does not build as towns yet (`orc_fortress`, `orc_camp`,
//! `camp`, `ruin`) give no site.

use engine::settlement::harbour::HarbourSite;
use engine::settlement::town::{Culture, District, GroundFn, TownSite, WallRules};
use engine::settlement::town_wall::Rampart;
use solvane_areas::world::{Place, WorldMap};

/// The Engine size of a size name.
pub fn size(name: &str) -> Option<f64> {
    Some(match name {
        "waystation" => 0.0,
        "hamlet" => 1.0,
        "village" => 2.0,
        "town" => 3.0,
        "capital" => 4.0,
        _ => return None,
    })
}

/// How a people builds, by the map's culture name.
pub fn culture(name: &str) -> Option<Culture> {
    Some(match name {
        "human" => Culture::human(),
        "halfling" => Culture::halfling(),
        "coastal" => Culture::coastal(),
        "frontier" => Culture::frontier(),
        "dwarf" => Culture::dwarf(),
        "elf" => Culture::elf(),
        _ => return None,
    })
}

/// The ways (radians, atan2(z, x)) the map's roads leave a town of radius
/// `r` at `place`: where each road line crosses the circle round it.
/// Crossings closer than 25° to one before share its gate.
pub fn road_dirs(map: &WorldMap, place: &Place, r: f64) -> Vec<f64> {
    let (cx, cz) = (place.at[0] as f64, place.at[1] as f64);
    let inside = |p: [f32; 2]| (p[0] as f64 - cx).hypot(p[1] as f64 - cz) < r;
    let mut dirs: Vec<f64> = Vec::new();
    for road in &map.roads {
        for w in road.line.windows(2) {
            let (a, b) = (w[0], w[1]);
            if inside(a) == inside(b) {
                continue;
            }
            // Where the segment meets the circle.
            let (ax, az) = (a[0] as f64 - cx, a[1] as f64 - cz);
            let (dx, dz) = (b[0] as f64 - a[0] as f64, b[1] as f64 - a[1] as f64);
            let (qa, qb, qc) = (
                dx * dx + dz * dz,
                2.0 * (ax * dx + az * dz),
                ax * ax + az * az - r * r,
            );
            let disc = (qb * qb - 4.0 * qa * qc).max(0.0).sqrt();
            let t = [(-qb - disc) / (2.0 * qa), (-qb + disc) / (2.0 * qa)]
                .into_iter()
                .find(|t| (0.0..=1.0).contains(t))
                .unwrap_or(0.5);
            let dir = (az + dz * t).atan2(ax + dx * t);
            let near = dirs.iter().any(|&d| {
                let diff = (d - dir + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                diff.abs() < 25f64.to_radians()
            });
            if !near {
                dirs.push(dir);
            }
        }
    }
    dirs
}

/// A seed for a place from the map's seed and the place's id.
fn place_seed(map: &WorldMap, place: &Place) -> u32 {
    // FNV-1a over the id, mixed with the map seed.
    let mut h: u32 = 0x811c_9dc5 ^ (map.seed as u32);
    for b in place.id.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// The town site of a settlement place on `height`, or `None` when the
/// place is not a town Engine builds.
pub fn town_site<'a>(map: &WorldMap, place: &Place, height: GroundFn<'a>) -> Option<TownSite<'a>> {
    if place.kind != "settlement" {
        return None;
    }
    let size = size(place.size.as_deref()?)?;
    let people = culture(place.culture.as_deref()?)?;
    let mut site = TownSite::new(
        place_seed(map, place),
        place.at[0] as f64,
        place.at[1] as f64,
        size,
        height,
    );
    let r = place.footprint_m.map(|f| f as f64);
    site.radius = r;
    let dirs = road_dirs(map, place, r.unwrap_or(120.0) * 1.15);
    if !dirs.is_empty() {
        site.roads = Some(dirs);
    }
    site.culture = people;
    if let Some(w) = &place.wall {
        let palisade = w.kind == "palisade";
        site.culture.rampart = if palisade {
            Rampart::Palisade
        } else {
            Rampart::Stone
        };
        site.wall = Some(WallRules {
            out: if palisade { 8.0 } else { 10.0 },
            height: w
                .height_m
                .map_or(if palisade { 4.6 } else { 8.0 }, |h| h as f64),
            every: w
                .towers_every_m
                .map_or(if palisade { 38.0 } else { 55.0 }, |e| e as f64),
        });
    }
    site.districts = place
        .districts
        .iter()
        .filter_map(|q| {
            // A compass bearing (0 north = -z, 90 east = +x) as atan2(z, x).
            let b = (q.bearing_deg as f64).to_radians();
            Some(District {
                culture: culture(&q.culture)?,
                dir: (-b.cos()).atan2(b.sin()),
                spread: (q.spread_deg as f64).to_radians(),
                from: q.from as f64,
            })
        })
        .collect();
    site.harbour = place.harbour.as_ref().map(|h| HarbourSite {
        x: h.at[0] as f64,
        z: h.at[1] as f64,
        dx: h.out[0] as f64,
        dz: h.out[1] as f64,
    });
    Some(site)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn map() -> WorldMap {
        WorldMap::load(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../data"),
            "veridia",
        )
        .expect("the Veridia map loads")
    }

    #[test]
    fn every_town_of_a_known_people_becomes_a_site_with_its_roads() {
        let map = map();
        let flat = |_: f64, _: f64| 0.0;
        let mut built = 0;
        for p in map.places.iter().filter(|p| p.kind == "settlement") {
            let known = p.culture.as_deref().and_then(culture).is_some();
            let site = town_site(&map, p, &flat);
            assert_eq!(site.is_some(), known, "{}", p.id);
            if let Some(s) = site {
                built += 1;
                let roads = s.roads.as_ref().map_or(0, |r| r.len());
                assert!(roads >= 1, "{} has no road out", p.id);
                assert_eq!(s.radius, p.footprint_m.map(|f| f as f64));
            }
        }
        assert!(built >= 6, "only {built} towns");
        let oak = map.places.iter().find(|p| p.id == "oakhaven").unwrap();
        let site = town_site(&map, oak, &flat).unwrap();
        assert_eq!(site.culture.name, "frontier");
        assert_eq!(site.size, 3.0);
        assert_eq!(site.culture.rampart, Rampart::Palisade);
        assert!(site.wall.is_some());
        let val = map.places.iter().find(|p| p.id == "valenport").unwrap();
        let site = town_site(&map, val, &flat).unwrap();
        assert_eq!(site.culture.rampart, Rampart::Stone);
        assert!(site.harbour.is_some());
        assert_eq!(site.districts.len(), val.districts.len());
        // A quarter at bearing 90 (east) lies along +x.
        let q = District {
            culture: Culture::dwarf(),
            dir: {
                let b = 90f64.to_radians();
                (-b.cos()).atan2(b.sin())
            },
            spread: 0.5,
            from: 0.3,
        };
        assert!(q.dir.abs() < 1e-9);
    }

    #[test]
    #[ignore = "slow"]
    fn every_town_on_the_map_plans_with_its_gates_on_its_roads() {
        let map = map();
        let flat = |_: f64, _: f64| 0.0;
        for p in map.places.iter().filter(|p| p.kind == "settlement") {
            let Some(site) = town_site(&map, p, &flat) else {
                continue;
            };
            let plan = engine::settlement::town::plan_town(&site);
            assert!(plan.buildings.len() > 5, "{} is nearly empty", p.id);
            if let Some(w) = &plan.wall {
                assert!(!w.gates.is_empty(), "{}'s wall has no gate", p.id);
            }
            assert_eq!(
                plan.wall.is_some(),
                p.wall.is_some() || p.size.as_deref() == Some("capital"),
                "{}",
                p.id
            );
        }
    }
}
