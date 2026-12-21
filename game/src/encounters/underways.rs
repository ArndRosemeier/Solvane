//! Keep the experimental camps out of travel, maps and population unless
//! the continent actually contains the cut. Streaming still uses ordinary camps.
use super::{read, EncounterError, EncountersFile, MapEncounters};
use crate::dungeon::underways::ID;
use solvane_areas::{continent::Continent, dungeon::Warren};
use std::path::Path;

/// The single keeper on the shelf carries the outlet key.
pub const UNDERWAYS_GUARD: &str = "underways_guard";

impl EncountersFile {
    pub fn load_for_continent(path: &Path, land: &Continent) -> Result<Self, EncounterError> {
        Self::load_for_dungeons(path, land.dungeons.iter().map(AsRef::as_ref))
    }

    pub(crate) fn load_for_dungeons<'a>(
        path: &Path,
        mut sites: impl Iterator<Item = &'a Warren>,
    ) -> Result<Self, EncounterError> {
        let mut book = Self::load(path)?;
        if let Some(site) = sites.find(|w| w.id() == ID) {
            let path = path
                .with_file_name("world")
                .join("veridia/underways_encounters.json");
            let map: MapEncounters = read(&path)?;
            book.maps.insert(site.id().to_owned(), map);
        }
        Ok(book)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::host_rules;
    use crate::dungeon::underways::cheese::{BUNG_AT, KING_AT, RING_AT, WHEEL_AT};
    use crate::encounters::{Camp, CreatureLooks};
    use crate::host::{Host, Kit, OpenGround};
    use crate::space::eye;
    use solvane_areas::dungeon::PieceKind;
    use solvane_rules::{
        fight::{Pos, Space},
        world_rules::AggroInput,
    };
    use std::sync::Arc;

    fn setup() -> (Arc<Warren>, Vec<Camp>) {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let w = Arc::new(Warren::load(&data.join("world/veridia"), ID).unwrap());
        let file = data.join("encounters.json");
        let normal = EncountersFile::load_for_dungeons(&file, std::iter::empty()).unwrap();
        assert!(!normal.maps.contains_key(w.id()));
        let pilot = EncountersFile::load_for_dungeons(&file, std::iter::once(w.as_ref())).unwrap();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let camps = pilot.camps(w.id(), host_rules(), &looks).unwrap();
        (w, camps)
    }

    struct Cave(Arc<Warren>);

    impl Space for Cave {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            OpenGround.distance(a, b)
        }

        fn sees(&self, a: Pos, b: Pos) -> bool {
            self.0.clear_line(eye(a).to_array(), eye(b).to_array())
        }
    }

    #[test]
    fn underways_pulls_one_then_two_then_the_keeper() {
        let (w, camps) = setup();
        for (start, id, count) in [
            ([-1544., -17.6, 3497.], "underways_scavenger", 1),
            // From the pool, only the nearer rat is inside its 9 m notice
            // radius. Its neighbour must join through underground social aggro.
            ([-1547.95, -22., 3525.9], "underways_spoons", 2),
            ([-1536., -20.8, 3535.3], UNDERWAYS_GUARD, 1),
        ] {
            let mut host = Host::new(host_rules(), Cave(w.clone()), "Cinderwick", vec![]);
            host.spawn_camps(camps.clone(), |x, z, y| {
                w.dry_floor_below([x, y.unwrap() + 2., z], 8.)
                    .ok_or_else(|| "wet or unsupported".into())
            })
            .unwrap();
            let [x, y, z] = start;
            let floor = w.dry_floor_below([x, y + 1.5, z], 3.).unwrap();
            host.join_as("Ava", Kit::new("warrior", "human", 3), [x, floor, z], 0.)
                .unwrap();
            host.tick();
            let pulled: Vec<_> = host
                .mobs()
                .filter(|m| host.fight().unit(m.unit).engaged())
                .map(|m| host.camps()[m.camp].id.as_str())
                .collect();
            assert_eq!(pulled, vec![id; count], "from {start:?}");
        }
    }

    #[test]
    fn underways_keeps_the_high_route_clear_even_with_a_lantern() {
        let (w, camps) = setup();
        let rules = host_rules();
        let mut homes = Vec::new();
        for camp in &camps {
            for (i, mob) in camp.mobs.iter().enumerate() {
                let ([x, z], y) = camp.home(i);
                let y = y.expect("a dungeon camp needs a floor height");
                let floor = w.dry_floor_below([x, y + 2., z], 8.).unwrap();
                assert!((floor - y).abs() < 0.4, "{}", camp.id);
                assert!(w.open([x, floor + 1., z]) > 0.6, "{}", camp.id);
                let radius = rules.aggro_radius(&AggroInput {
                    rank: Some(rules.creature(&mob.creature).unwrap().rank),
                    mob_level: mob.level,
                    player_level: 1,
                    player_lit: true,
                    dark: true,
                    ..Default::default()
                });
                homes.push((camp.id.as_str(), [x, floor, z], radius));
            }
        }
        assert_eq!(
            homes.len(),
            4,
            "one scavenger, two sharing a spoon and a guard"
        );
        let social = &rules.ai.social;
        for &(id, at, radius) in &homes {
            for &(other, p, _) in &homes {
                if id != other {
                    assert!(
                        OpenGround.distance(at, p)
                            > social.link_radius.max(social.help_call.radius),
                        "{id} close to {other}"
                    );
                }
            }
            for point in [RING_AT, BUNG_AT, KING_AT, WHEEL_AT] {
                assert!(
                    OpenGround.distance(at, point) > radius + 1.,
                    "{id} covers the approach to {point:?}"
                );
            }
            // Reserve a metre either side of the safe path, even without
            // accounting for vertical separation or line of sight.
            for route in [
                "runoff",
                "maintenance",
                "overflow",
                "cask_run",
                "barrel_ramp",
                "inspection",
            ] {
                let piece = w.file().pieces.iter().find(|p| p.id == route).unwrap();
                let PieceKind::Tunnel { points, .. } = &piece.kind else {
                    panic!("{route}")
                };
                for segment in points.windows(2) {
                    let [a, b] = [segment[0], segment[1]];
                    let d = engine::settlement::geom2::dist_sq_point_seg(
                        at[0] as f64,
                        at[2] as f64,
                        a[0] as f64,
                        a[2] as f64,
                        b[0] as f64,
                        b[2] as f64,
                    )
                    .sqrt();
                    assert!(
                        d > radius as f64 + 1.,
                        "{id} within reach of {route} at {d} m"
                    );
                }
            }
        }
    }
}
