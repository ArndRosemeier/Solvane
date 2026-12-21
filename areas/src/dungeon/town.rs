//! A rectangular cut from a town deck or adjacent open ground into a room.
//! Keep the surveyed height, including at a worn outdoor lip. Paving and
//! floor collision share this survey with density and discovery pins.
use super::{Mouth, PieceKind, Warren, WarrenError, WarrenFile};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownEntry {
    /// Stable discovery key independent of the order of the hatches.
    pub pin: String,
    pub name: String,
    /// Centre of the opening at the top, in world metres.
    pub at: [f32; 3],
    pub width_m: f32,
    pub depth_m: f32,
    /// Local +Z in the world (0 south, 90 east).
    pub yaw_deg: f32,
    pub drop_m: f32,
    /// An indoor opening also names the building and centre on its floor.
    #[serde(default)]
    pub building: Option<usize>,
    #[serde(default)]
    pub local: Option<[f32; 2]>,
    /// On open ground, wear away the grass and clear scatter around the
    /// lip. Paved streets and buildings keep their own surface treatment.
    #[serde(default)]
    pub clearing_m: Option<f32>,
    /// Initially secured from below. Live lid state belongs to the host.
    #[serde(default)]
    pub barred: bool,
}

// Cross the ground surface so the land and the cut overlap in open air.
const ABOVE_DECK_M: f32 = 1.;

impl TownEntry {
    pub fn landing(&self) -> [f32; 3] {
        [self.at[0], self.at[1] - self.drop_m, self.at[2]]
    }

    pub fn local_xz(&self, x: f32, z: f32) -> [f32; 2] {
        let (s, c) = self.yaw_deg.to_radians().sin_cos();
        let (u, v) = (x - self.at[0], z - self.at[2]);
        [u * c - v * s, u * s + v * c]
    }

    pub fn world_xz(&self, x: f32, z: f32) -> [f32; 2] {
        let (s, c) = self.yaw_deg.to_radians().sin_cos();
        [self.at[0] + x * c + z * s, self.at[2] - x * s + z * c]
    }

    fn inside(&self, x: f32, z: f32) -> f32 {
        let [u, v] = self.local_xz(x, z);
        (0.5 * self.width_m - u.abs()).min(0.5 * self.depth_m - v.abs())
    }

    pub fn contains(&self, x: f32, z: f32) -> bool {
        self.inside(x, z) > 0.
    }

    pub(super) fn air(&self, [x, y, z]: [f32; 3]) -> f32 {
        // Meet the landing just above its walking surface, so it remains
        // the room's own floor rather than an artificial step.
        let vertical = (self.at[1] + ABOVE_DECK_M - y).min(y - self.landing()[1] - 0.5);
        // Avoid a rotation at every voxel of a deep chamber. Leave a
        // collar of rock for the density samples on either side of the lip.
        let pad = (self.width_m + self.depth_m) * 0.5 + 2.;
        if vertical < -2. || (x - self.at[0]).abs() > pad || (z - self.at[2]).abs() > pad {
            return -100.;
        }
        vertical.min(self.inside(x, z))
    }

    fn reach(&self) -> f32 {
        0.5 * self.width_m.hypot(self.depth_m)
    }
}

impl Warren {
    pub fn town_entries(&self) -> &[TownEntry] {
        &self.file.town_entries
    }

    /// A worn lip needs neither the height grading nor the broad wildlife
    /// exclusions of an outdoor tunnel. Keep its effects local to the rim.
    pub(super) fn shaft_floor(&self, x: f32, z: f32) -> f32 {
        if self.town_entries().is_empty() || !self.covers(x, z) {
            return 0.;
        }
        self.town_entries()
            .iter()
            .filter_map(|e| {
                let r = e.clearing_m?;
                let d = (x - e.at[0]).hypot(z - e.at[2]);
                Some(1. - super::smoothstep(r, r + 2., d))
            })
            .fold(0., f32::max)
    }

    /// The map and travel use both kinds. Outdoor arches and ridges
    /// continue to use only [Self::mouths].
    pub fn discovery_pins(&self) -> impl Iterator<Item = Mouth<'_>> {
        self.mouths().chain(self.town_entries().iter().map(|e| {
            let (s, c) = e.yaw_deg.to_radians().sin_cos();
            Mouth {
                id: &e.pin,
                name: &e.name,
                at: e.at,
                axis: [s, c],
            }
        }))
    }
}

pub(super) fn survey(
    file: &WarrenFile,
    min: &mut [f32; 3],
    max: &mut [f32; 3],
) -> Result<(), WarrenError> {
    if file.town_entries.is_empty() {
        return Ok(());
    }
    if !file.gates.is_empty()
        || !file.entrances.is_empty()
        || file.terraces.is_some()
        || file.pieces.iter().any(|p| {
            matches!(
                p.kind,
                PieceKind::Shaft { .. }
                    | PieceKind::Cut { .. }
                    | PieceKind::Tunnel { daylight: true, .. }
            )
        })
    {
        return Err(WarrenError(format!(
            "{}: town entries require sealed pieces without outdoor entrances",
            file.id
        )));
    }
    for (i, e) in file.town_entries.iter().enumerate() {
        let duplicate = file.town_entries[..i].iter().any(|other| {
            other.pin == e.pin
                || (other.at[0] - e.at[0]).hypot(other.at[2] - e.at[2]) < other.reach() + e.reach()
        });
        if duplicate
            || e.pin.trim().is_empty()
            || e.name.trim().is_empty()
            || !e.at.iter().all(|a| a.is_finite())
            || !e.yaw_deg.is_finite()
            || ![e.width_m, e.depth_m, e.drop_m]
                .iter()
                .all(|a| a.is_finite() && *a >= 1.6)
            || e.clearing_m
                .is_some_and(|r| !r.is_finite() || r < e.reach() || e.building.is_some())
            || e.building.is_some() != e.local.is_some()
            || e.local.is_some_and(|p| p.iter().any(|v| !v.is_finite()))
        {
            return Err(WarrenError(format!(
                "{}: invalid town entry {}",
                file.id, e.pin
            )));
        }
        let pad = e.clearing_m.map_or_else(|| e.reach() + 1., |r| r + 2.);
        for k in [0, 2] {
            min[k] = min[k].min(e.at[k] - pad);
            max[k] = max[k].max(e.at[k] + pad);
        }
        max[1] = max[1].max(e.at[1] + ABOVE_DECK_M);
    }
    Ok(())
}

impl Warren {
    /// Check the room beneath the hole before relying on the shaft itself.
    /// The authored floor has the same small roughness as any chamber.
    pub(super) fn check_landings(&self) -> Result<(), WarrenError> {
        for e in self.town_entries() {
            let y = e.landing()[1];
            for (u, v) in [(0., 0.), (-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)] {
                let [x, z] = e.world_xz(u * e.width_m, v * e.depth_m);
                if self.piece_air([x, y + 0.5, z]) <= 0.
                    || self
                        .dry_floor_below([x, y + 0.5, z], 1.)
                        .is_none_or(|f| (f - y).abs() > 0.35)
                {
                    return Err(WarrenError(format!(
                        "{}: {} needs a dry landing in a room at {y} m",
                        self.id(),
                        e.pin
                    )));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn underways() -> WarrenFile {
        serde_json::from_str(include_str!("../../../data/dungeons/underways.json")).unwrap()
    }

    #[test]
    fn town_openings_lead_to_the_room_floors_without_reshaping_the_street() {
        let w = Warren::new(underways()).unwrap();
        assert!(w.is_walk_in());
        assert_eq!(w.mouths().count(), 0);
        let pins = w.discovery_pins().map(|m| m.id).collect::<Vec<_>>();
        assert_eq!(
            pins,
            [
                "underways_market",
                "underways_inn",
                "underways_aqueduct",
                "underways_factory",
                "underways_well",
                "underways_sea_cave",
            ]
        );
        let site = w.arrival_site();
        assert_eq!(site.points.len(), pins.len());
        assert!(site.radius_m <= 1.);
        for e in w.town_entries() {
            let [x, top, z] = e.at;
            let y = e.landing()[1];
            assert_eq!(w.shape_height(x, z, top + 3.), top + 3.);
            let outdoors = e.clearing_m.is_some();
            assert_eq!(w.site_floor(x, z), if outdoors { 1. } else { 0. });
            assert_eq!(w.entrance_lane(x, z), outdoors);
            if let Some(radius) = e.clearing_m {
                let [a, b] = e.world_xz(0., e.depth_m * 0.5 + 1.);
                assert!(w.entrance_lane(a, b));
                assert_eq!(w.site_floor(x + radius + 2., z), 0.);
            }
            assert!(!w.hollow_exclusion(x, z));
            assert!(w.carved_below([x, z], [x, z]).unwrap() < y);
            assert!((w.dry_floor_below(e.at, e.drop_m + 1.).unwrap() - y).abs() < 0.35);
            assert!(w.clear_line(e.at, [x, y + 1., z]));
            // Sample a body 0.8 m wide through the full climb. At the top the
            // surrounding air takes over from the bounded cut.
            for i in 0..=100 {
                let feet = y + 0.4 + (e.drop_m - 0.4) * i as f32 / 100.;
                for (u, v) in [(0.4, 0.), (-0.4, 0.), (0., 0.4), (0., -0.4)] {
                    let [a, b] = e.world_xz(u, v);
                    for h in [feet, feet + 1.2, feet + 2.4] {
                        assert!(w.carve([a, h, b], top - h) < 0., "{} {h}", e.pin);
                    }
                }
            }
            // Both the axis-aligned grate and rotated inn hatch preserve
            // the four sides of the opening all the way up to street level.
            for side in [-1., 1.] {
                for (u, v) in [(e.width_m * 0.5 * side, 0.), (0., e.depth_m * 0.5 * side)] {
                    for scale in [0.98, 1.02] {
                        let [a, b] = e.world_xz(u * scale, v * scale);
                        assert_eq!(e.contains(a, b), scale < 1.);
                        for h in [top - 1., top - 3., top - 6.] {
                            assert_eq!(w.carve([a, h, b], top - h) < 0., scale < 1.);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn town_survey_rejects_bad_pins_detached_landings_and_mixed_approaches() {
        let bad = |edit: fn(&mut WarrenFile)| {
            let mut file = underways();
            edit(&mut file);
            assert!(Warren::new(file).is_err());
        };
        bad(|f| f.town_entries[1].pin = f.town_entries[0].pin.clone());
        bad(|f| f.town_entries[1].local = None);
        bad(|f| f.town_entries[0].width_m = 0.);
        bad(|f| f.town_entries[1].clearing_m = Some(5.));
        bad(|f| f.town_entries[2].clearing_m = Some(0.5));
        bad(|f| f.town_entries[0].drop_m -= 2.);
        bad(|f| f.town_entries[0].drop_m += 4.);
        bad(|f| {
            f.entrances.push(super::super::Entrance {
                tunnel: "runoff".into(),
                name: "Gate".into(),
                pin: None,
            })
        });
    }
}
