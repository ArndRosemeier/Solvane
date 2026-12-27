//! A capital's ceremonial approach starts on the edge of its trade settlement.
//! Everything, including the terrain cut, is surveyed in the same frame.
use super::{smoothstep, Continent};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Forge,
    Moot,
    Underroots,
}

#[derive(Clone, Copy, Debug, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    East,
    North,
    South,
    West,
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub name: String,
    pub style: Style,
    pub facing: Facing,
    pub approach_m: f32,
    pub rise_m: f32,
}

#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
pub struct Hold {
    pub town: usize,
    pub style: Style,
    pub entry: [f32; 3],
    pub forward: [f32; 2],
    pub rise: f32,
}

/// Half widths of the stone deck, shared by the mesh and ground painting.
/// The graded shoulders beyond these edges remain available to vegetation.
pub const RAMP_HALF: f32 = 6.;
pub const HALL_HALF: f32 = 64.;
pub const RUN: f32 = 108.;
pub const HEART: f32 = 176.;
pub const END: f32 = 244.;
/// Ground-level adit of the Indoor Seam, in the same frame as the galleries.
/// The grade, wall opening and buttresses share this survey.
pub const SEAM_Z: f32 = 176.5;
pub const SEAM_FACE: f32 = -73.;
pub const SEAM_HALF: f32 = 1.7;
/// How high over a hall's floor the rock counts as rock: all of the vault
/// (its beds end 42 m up) lies in the dark, its outer side in the day.
const VAULT_TOP: f32 = 50.;
/// How far the day reaches in from the mouth of a buried hall.
const DAY_REACH: f32 = 6.;

impl Site {
    fn direction(&self) -> [f32; 2] {
        match self.facing {
            Facing::North => [0., -1.],
            Facing::East => [1., 0.],
            Facing::South => [0., 1.],
            Facing::West => [-1., 0.],
        }
    }

    /// Lay out the site from its market, with or without a rendered terrain.
    pub fn place(&self, town: usize, [x, z]: [f32; 2], datum: f32) -> Hold {
        let [u, v] = self.direction();
        Hold {
            town,
            style: self.style,
            forward: [u, v],
            rise: self.rise_m,
            entry: [x + u * self.approach_m, datum, z + v * self.approach_m],
        }
    }

    pub fn address(&self, market: [f32; 2], [x, y, z]: [f32; 3]) -> [f32; 3] {
        let [east, floor, south] = self.place(0, market, 0.).point(x, z);
        [east, floor + y, south]
    }

    pub fn yaw(&self) -> f32 {
        let [u, v] = self.direction();
        u.atan2(v).to_degrees()
    }
}

impl Hold {
    pub(super) fn survey(c: &Continent) -> Vec<Self> {
        c.map
            .places
            .iter()
            .enumerate()
            .filter_map(|(town, p)| {
                let site = p.hold.as_ref()?;
                let [x, z] = p.at;
                Some(site.place(town, p.at, c.height(x, z)))
            })
            .collect()
    }

    pub fn local(&self, x: f32, z: f32) -> [f32; 2] {
        let [u, v] = self.forward;
        let a = x - self.entry[0];
        let b = z - self.entry[2];
        [a * v - b * u, a * u + b * v]
    }

    pub fn point(&self, x: f32, z: f32) -> [f32; 3] {
        let [u, v] = self.forward;
        [
            self.entry[0] + v * x + u * z,
            self.entry[1] + self.level(z),
            self.entry[2] - u * x + v * z,
        ]
    }

    pub fn level(&self, z: f32) -> f32 {
        self.rise * (z / RUN).clamp(0., 1.)
    }

    pub fn paved(&self, x: f32, z: f32) -> bool {
        let [across, along] = self.local(x, z);
        (0. ..=END).contains(&along)
            && across.abs() <= if along < RUN { RAMP_HALF } else { HALL_HALF }
    }

    pub fn contains(&self, x: f32, z: f32) -> bool {
        let [u, v] = self.local(x, z);
        (0. ..=END).contains(&v) && u.abs() <= self.width(v)
    }

    /// Metres over the ground to the nearest wall of the hall or edge of its
    /// ramp, 0 inside. The hall lies far outside its town's `footprint_m`.
    pub fn off_walls(&self, x: f32, z: f32) -> f32 {
        let [u, v] = self.local(x, z);
        let off = |half: f32, from: f32, to: f32| {
            (u.abs() - half).max(0.).hypot((from - v).max(v - to).max(0.))
        };
        off(HALL_HALF, RUN, END).min(off(RAMP_HALF, 0., RUN))
    }

    fn width(&self, z: f32) -> f32 {
        11. + 57. * smoothstep(42., 116., z)
    }

    /// The top of the rock over a buried hall, for the lighting
    /// (`Continent::roof_top`): the vault is scenery, not land, so the sun's
    /// haze stood under the roof of a city deep in the rock. The day fades
    /// from the mouth inward. The moot lies under the open sky.
    pub fn roof_top(&self, x: f32, z: f32) -> Option<f32> {
        let [u, v] = self.local(x, z);
        if self.style == Style::Moot || u.abs() > HALL_HALF + 8. || !(RUN..=END + 8.).contains(&v) {
            return None;
        }
        Some(self.entry[1] + self.rise + 4. + (VAULT_TOP - 4.) * smoothstep(RUN, RUN + DAY_REACH, v))
    }

    /// The deepest floor within a rectangle of the land, if a buried hall
    /// lies there.
    pub fn floor_within(&self, min: [f32; 2], max: [f32; 2]) -> Option<f32> {
        let corners = [(-1., RUN), (1., RUN), (-1., END), (1., END)].map(|(s, v)| self.point(s * HALL_HALF, v));
        let span = |axis: usize| {
            let along = corners.map(|c| c[axis]);
            (along.into_iter().fold(f32::MAX, f32::min), along.into_iter().fold(f32::MIN, f32::max))
        };
        let ((x0, x1), (z0, z1)) = (span(0), span(2));
        let meets = self.style != Style::Moot && min[0] <= x1 && max[0] >= x0 && min[1] <= z1 && max[1] >= z0;
        meets.then_some(self.entry[1] + self.rise)
    }

    pub(super) fn grade(&self, x: f32, z: f32, h: f32) -> f32 {
        let [u, v] = self.local(x, z);
        if u.abs() > 128. || !(-25. ..=END + 60.).contains(&v) {
            return h;
        }
        let edge = (u.abs() - self.width(v)).max(v - END);
        let blend = smoothstep(-25., -6., v) * (1. - smoothstep(0., 60., edge));
        let shoulder = self.shoulder(u, v, edge);
        let floor = self.entry[1] + self.level(v);
        let ground = h + (floor + shoulder - h) * blend;
        // The hall is graded after the warren. Carry the tracks level to the
        // timber collar, then bed the gallery in rock before the descent.
        if self.style == Style::Forge && u < -HALL_HALF && (v - SEAM_Z).abs() < 9. {
            let depth = SEAM_FACE - u;
            let weight = (1. - smoothstep(4., 9., (v - SEAM_Z).abs()))
                * (1. - smoothstep(10., 17., depth));
            let bank = smoothstep(2.5, 5.5, depth);
            return ground + (floor + (ground - floor).max(10.) * bank - ground) * weight;
        }
        ground
    }

    /// Cut a broken scarp beyond the graded floor. The toe stays outside
    /// the walking surface and the seam fades back into the parent hill.
    fn shoulder(&self, u: f32, v: f32, edge: f32) -> f32 {
        if edge <= 0. || edge >= 60. || v <= 45. {
            return 0.;
        }
        let height = match self.style {
            Style::Forge => 58.,
            Style::Underroots => 46.,
            Style::Moot => return 0.,
        };
        let dip = super::bedrock::plane(0x5ca7, (u + v * 0.4) / 23., v / 32.);
        let step = (edge - 6. - 9. * dip).max(0.);
        let bed = (step / 13.).min(1.) * 0.61 + ((step - 14.) / 8.).clamp(0., 1.) * 0.39;
        height * bed * (1. + 0.55 * dip) * ((v - 45.) / 70.).min(1.)
    }

    /// The forge has an axial nave, the moot an eight-sided ring and
    /// the lower city twin processional ways around its central needle.
    pub fn streets(&self) -> Vec<Vec<[f32; 3]>> {
        let mut lines = vec![vec![(0., 0.), (0., RUN), (0., 128.)]];
        if self.style == Style::Forge {
            lines.push(vec![(0., 128.), (0., HEART), (0., 224.)]);
            for z in [128., HEART, 224.] {
                lines.push(vec![(-40., z), (0., z), (40., z)]);
            }
        }
        for s in [-1., 1.] {
            lines.push(match self.style {
                Style::Forge => vec![(40. * s, 128.), (40. * s, HEART), (40. * s, 224.)],
                Style::Moot => vec![
                    (0., 128.),
                    (34. * s, 142.),
                    (48. * s, HEART),
                    (34. * s, 210.),
                    (0., 224.),
                ],
                Style::Underroots => vec![
                    (0., 128.),
                    (23. * s, 148.),
                    (23. * s, HEART),
                    (23. * s, 204.),
                    (0., 224.),
                ],
            });
        }
        if self.style == Style::Underroots {
            lines.push(vec![(-45., HEART), (-23., HEART)]);
            lines.push(vec![(23., HEART), (45., HEART)]);
        }
        lines
            .into_iter()
            .map(|line| line.into_iter().map(|(x, z)| self.point(x, z)).collect())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hall_keeps_wild_animals_as_far_off_as_its_town_does() {
        let site = Site { name: String::from("Test"), style: Style::Forge, facing: Facing::East, approach_m: 96., rise_m: -24. };
        let h = site.place(0, [100., 200.], 51.);
        let off = |u: f32, v: f32| {
            let [x, _, z] = h.point(u, v);
            h.off_walls(x, z)
        };
        for (u, v) in [(0., 10.), (0., HEART), (-HALL_HALF + 1., END - 1.)] {
            assert_eq!(off(u, v), 0.);
        }
        assert!((off(HALL_HALF + 50., HEART) - 50.).abs() < 0.01);
        assert!((off(0., END + 80.) - 80.).abs() < 0.01);
        assert!((off(RAMP_HALF + 30., 20.) - 30.).abs() < 0.01);
    }

    #[test]
    fn a_buried_hall_shuts_the_day_out_and_the_moot_does_not() {
        for style in [Style::Forge, Style::Moot, Style::Underroots] {
            let site = Site { name: String::from("Test"), style, facing: Facing::East, approach_m: 96., rise_m: -24. };
            let h = site.place(0, [100., 200.], 51.);
            let floor = 51. - 24.;
            let at = |u: f32, v: f32| {
                let [x, _, z] = h.point(u, v);
                h.roof_top(x, z)
            };
            // Outside, on the way down, nothing lies overhead.
            assert_eq!(at(0., RUN - 2.), None);
            if style == Style::Moot {
                assert_eq!(at(0., HEART), None);
                continue;
            }
            // Deep inside the whole vault is in the dark, 8 m under the top.
            assert!(at(0., HEART).unwrap() >= floor + 42. + 8.);
            assert!(at(HALL_HALF, END).unwrap() >= floor + 42. + 8.);
            // At the mouth the floor still lies in the day.
            assert!(at(0., RUN).unwrap() <= floor + 4.);
            let [x, _, z] = h.point(10., HEART);
            assert_eq!(h.floor_within([x - 1., z - 1.], [x + 1., z + 1.]), Some(floor));
            assert_eq!(h.floor_within([x + 900., z], [x + 901., z + 1.]), None);
        }
    }

    #[test]
    fn addresses_follow_the_grade_in_every_direction() {
        for facing in [Facing::North, Facing::South, Facing::East, Facing::West] {
            for style in [Style::Forge, Style::Moot, Style::Underroots] {
                let site = Site {
                    name: String::from("Test"),
                    style,
                    facing,
                    approach_m: 96.,
                    rise_m: -24.,
                };
                let market = [-900., 1040.];
                let h = site.place(2, market, 51.);
                for (u, v, paved) in [
                    (0., -1., false),
                    (RAMP_HALF, RUN - 1., true),
                    (RAMP_HALF + 1., RUN - 1., false),
                    (HALL_HALF, RUN, true),
                    (HALL_HALF + 1., HEART, false),
                    (-HALL_HALF, END, true),
                    (0., END + 1., false),
                ] {
                    let [x, _, z] = h.point(u, v);
                    assert_eq!(h.paved(x, z), paved);
                }
                for [x, y, z] in h.streets().into_iter().flatten() {
                    let [u, v] = h.local(x, z);
                    assert!(h.contains(x, z));
                    assert_eq!(site.address(market, [u, 0., v]), [x, y - 51., z]);
                    assert_eq!(h.grade(x, z, 17.), y);
                }
                let [x, _, z] = h.point(0., -1.5);
                assert!(
                    !h.contains(x, z),
                    "a returning companion must be free to leave"
                );
                assert_eq!(h.grade(market[0], market[1], 51.), 51.);
            }
        }
    }
}
