//! How a place is built: the plan and roof of its rooms, the section of its
//! passages and the rock they are cut in (Arnd, 2026-12-23: most dungeons look
//! alike). Without it every room is a rounded cave and every passage a rounded
//! arch, whoever dug them.
//!
//! A warren's file says it once for the whole place (`build`), and a piece may
//! differ (`form`, `way`, `rock`). Lengths are metres. A room's roof runs along
//! its depth (its own z), so turn a hall with `yaw_deg`. Voxels stand 1 m
//! apart: nothing here is finer than that, so trim belongs to the dressing.

use super::{hash3, noise3, unit};
use serde::Deserialize;
use std::f32::consts::{FRAC_1_SQRT_2, TAU};

/// How a whole place is built.
#[derive(Deserialize, serde::Serialize, Clone, Debug, Default, PartialEq, engine_shelf::Keep)]
#[serde(default, deny_unknown_fields)]
pub struct Build {
    pub room: RoomForm,
    pub way: WayForm,
    pub rock: RockForm,
}

impl Build {
    /// Cut to a line by someone, so its rooms stand square to each other and its
    /// passages run straight.
    pub fn is_cut(&self) -> bool {
        self.rock.kind == RockKind::Dressed
    }
}

/// A room's outline on the ground, inside its half sizes.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// Followed the rock: a bulging round cave with a domed roof.
    #[default]
    Cave,
    /// A true circle or oval.
    Oval,
    /// Four straight walls.
    Box,
    Octagon,
    /// Two halls crossing in the middle.
    Cross,
    /// Four walls, the far one (+z) rounded into an apse.
    Apse,
    /// A crack in the rock: long, and pointed at both ends (z).
    Lens,
}

/// What closes a room above. The walls stand straight up to `spring` of its
/// height, and the roof takes the rest.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Roof {
    #[default]
    Dome,
    Flat,
    /// A round vault along the room.
    Barrel,
    /// A pointed vault along the room.
    Lancet,
    /// Two slopes to a ridge along the room.
    Gable,
    /// Courses stepping in from every wall (`steps` of them).
    Steps,
    /// Walls leaning together into a dark crack.
    Cleft,
    /// A bell: widest at the floor, closing to a neck.
    Bell,
    /// Open to the sky.
    Sky,
}

/// Low side aisles along both long walls (x), behind square piers.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Aisles {
    pub width_m: f32,
    pub height_m: f32,
    /// From pier to pier.
    pub every_m: f32,
    /// How thick the piers are (at least 1.5 m, or the voxels lose them).
    pub pier_m: f32,
}

/// A walkable ring round the wall, `y_m` over the floor: the room steps back
/// by `width_m` there, so the rock below it carries it.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Ledge {
    pub y_m: f32,
    pub width_m: f32,
}

#[derive(Deserialize, serde::Serialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
#[serde(default, deny_unknown_fields)]
pub struct RoomForm {
    pub plan: Plan,
    pub roof: Roof,
    pub spring: f32,
    pub steps: u32,
    /// Ribs standing out of a dome, so many round it.
    pub ribs: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aisles: Option<Aisles>,
    /// Lowest first.
    pub ledges: Vec<Ledge>,
    /// A floor somebody levelled for boards or tiles, without the dips and swells of rock.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub even: bool,
}

impl Default for RoomForm {
    fn default() -> Self {
        RoomForm {
            plan: Plan::Cave,
            roof: Roof::Dome,
            spring: 0.5,
            steps: 3,
            ribs: 0,
            aisles: None,
            ledges: vec![],
            even: false,
        }
    }
}

/// A passage's section across.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    /// Straight lower walls and a rounded roof, wandering as it was dug.
    #[default]
    Vault,
    Square,
    /// A true half-round vault on straight walls.
    Barrel,
    Lancet,
    /// Walls leaning in to a narrow flat lintel.
    Trapeze,
    /// Courses stepping in to the top.
    Steps,
    /// A round bore with a level floor.
    Round,
    /// Walls closing into a crack overhead.
    Cleft,
}

#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, engine_shelf::Keep)]
#[serde(default, deny_unknown_fields)]
pub struct WayForm {
    pub section: Section,
}

/// What the walls are cut in, and so how they break.
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum RockKind {
    /// Beds and upright joints: ledges, clefts and blocks.
    #[default]
    Bedded,
    /// Basalt standing in columns.
    Columns,
    /// Ice: long flutes and scallops, no ledges.
    Ice,
    /// Earth and roots: soft lumps.
    Earth,
    /// Cut to a face, or built. `wear` of its blocks have fallen out.
    Dressed,
}

#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
#[serde(default, deny_unknown_fields)]
pub struct RockForm {
    pub kind: RockKind,
    /// How thick a bed (or a course of blocks) is.
    pub bed_m: f32,
    /// How far apart joints (or columns, or a course's blocks) stand.
    pub joint_m: f32,
    /// How strongly the rock breaks, 1 as limestone does.
    pub jut: f32,
    /// The share of blocks fallen from dressed walls.
    pub wear: f32,
}

impl Default for RockForm {
    fn default() -> Self {
        RockForm {
            kind: RockKind::Bedded,
            bed_m: 1.8,
            joint_m: 4.2,
            jut: 1.0,
            wear: 0.04,
        }
    }
}

/// Far above any roof: nothing closes the space there.
const OPEN_M: f32 = 1000.0;

/// How far inside its own `size` the point is, in plan (metres).
impl Plan {
    pub fn inside(self, [x, z]: [f32; 2], a: f32, b: f32) -> f32 {
        let (x, z_abs) = (x.abs(), z.abs());
        let square = |a: f32, b: f32| (a - x).min(b - z_abs);
        match self {
            Plan::Cave | Plan::Oval => {
                // seam-ok: how far out on an ellipse, not a distance
                (1.0 - (x / a).hypot(z / b)) * a.min(b)
            }
            Plan::Box => square(a, b),
            Plan::Octagon => {
                let cut = a.min(b) * (2.0 - std::f32::consts::SQRT_2);
                square(a, b).min((a + b - cut - x - z_abs) * FRAC_1_SQRT_2)
            }
            Plan::Cross => square(a, b * CROSS_ARM).max(square(a * CROSS_ARM, b)),
            Plan::Apse => {
                let bay = b - a.min(b);
                if z > bay {
                    // seam-ok: how far out on the apse's ellipse
                    (1.0 - (x / a).hypot((z - bay) / (b - bay))) * a.min(b)
                } else {
                    (a - x).min(b + z)
                }
            }
            Plan::Lens => (a * (1.0 - (z / b).powi(2)) - x) * 0.85,
        }
    }

    /// How far its walls reach from the middle at most.
    pub fn reach(self, a: f32, b: f32) -> f32 {
        match self {
            Plan::Cave | Plan::Oval | Plan::Lens => a.max(b),
            // seam-ok: a rectangle's corner
            Plan::Box | Plan::Apse => a.hypot(b),
            Plan::Octagon => {
                let cut = a.min(b) * (2.0 - std::f32::consts::SQRT_2);
                // seam-ok: the far corner of an octagon
                a.hypot(b - cut).max(b.hypot(a - cut))
            }
            // seam-ok: the far corner of a cross
            Plan::Cross => a.hypot(b * CROSS_ARM).max(b.hypot(a * CROSS_ARM)),
        }
    }
}

/// How wide the arms of a cross are, as a share of its half size.
const CROSS_ARM: f32 = 0.45;

/// A pointed arch's height at `u` (0 in the middle, 1 at the wall).
fn pointed(u: f32) -> f32 {
    ((4.0 - (1.0 + u.min(1.0)).powi(2)).max(0.0) / 3.0).sqrt()
}

/// How far under a round arch the point is: `r` across (1 at the wall) and `up`
/// over the springing, for an arch `half` wide and `rise` high.
fn under_arch(r: f32, up: f32, half: f32, rise: f32) -> f32 {
    if up <= 0.0 {
        return OPEN_M;
    }
    // seam-ok: how far out on an ellipse, not a distance
    (1.0 - r.hypot(up / rise)) * half.min(rise)
}

/// How far under a pointed arch, as [`under_arch`].
fn under_point(u: f32, up: f32, half: f32, rise: f32) -> f32 {
    if up <= 0.0 {
        return OPEN_M;
    }
    let slope = (pointed((u - 0.05).max(0.0)) - pointed((u + 0.05).min(1.0))) / 0.1 * rise / half;
    // seam-ok: the length of a slope
    (pointed(u) * rise - up) / slope.hypot(1.0)
}

impl RoomForm {
    /// Whether the room is cut to a shape (not the old rounded cave).
    pub fn built(&self) -> bool {
        self.plan != Plan::Cave || self.roof != Roof::Dome || !self.ledges.is_empty()
    }

    pub(super) fn problem(&self, size: [f32; 3]) -> Option<String> {
        if !(0.0..=0.9).contains(&self.spring) || (self.roof == Roof::Steps && self.steps == 0) {
            return Some("a roof springs from 0 to 0.9 of the height, in at least one step".into());
        }
        if let Some(a) = &self.aisles {
            let nave = size[0] - a.width_m - a.pier_m;
            if nave < 3.0 || a.width_m < 2.0 || a.pier_m < 1.5 || a.every_m < a.pier_m + 3.0 {
                return Some("aisles leave a nave of 6 m, 3 m between piers of 1.5 m".into());
            }
            if a.height_m < super::MIN_HEADROOM_M || a.height_m > size[1] {
                return Some("aisles too low, or higher than the room".into());
            }
        }
        let steps: f32 = self.ledges.iter().map(|l| l.width_m).sum();
        if steps > 0.0 && steps > size[0].min(size[2]) - 3.0
            || self.ledges.windows(2).any(|l| l[0].y_m >= l[1].y_m)
            || self.ledges.iter().any(|l| l.y_m <= 0.0 || l.width_m < 1.0)
        {
            return Some("ledges go from the lowest up and leave 6 m of floor".into());
        }
        None
    }

    /// The form a room of this size can take: a small room has no aisles, and no
    /// ledge.
    pub fn fitting(&self, size: [f32; 3]) -> RoomForm {
        let mut form = self.clone();
        if form.problem(size).is_some() {
            form.aisles = None;
            form.ledges.clear();
        }
        form
    }

    /// How far below the roof the point is (its own frame, `v` over the floor,
    /// `w` inside the walls).
    fn under_roof(&self, x: f32, v: f32, w: f32, [a, h, b]: [f32; 3]) -> f32 {
        let small = a.min(b);
        let wall = h * self.spring;
        let (rise, up) = (h - wall, v - wall);
        let u = x.abs() / a;
        match self.roof {
            Roof::Sky => OPEN_M,
            Roof::Flat => h - v,
            Roof::Barrel => under_arch(u, up, a, rise),
            Roof::Lancet => under_point(u, up, a, rise),
            Roof::Dome => {
                let r = 1.0 - (w / small).clamp(0.0, 1.0);
                under_arch(r, up, small, rise)
            }
            // seam-ok: the length of a slope
            Roof::Gable => (rise * (1.0 - u) - up) / (rise / a).hypot(1.0),
            Roof::Steps => {
                let n = self.steps as f32;
                let (run, tread) = (small * 0.75 / n, rise / n);
                (0..=self.steps)
                    .map(|k| {
                        let k = k as f32;
                        (k * tread - up).min(w - k * run)
                    })
                    .fold(-OPEN_M, f32::max)
            }
            Roof::Cleft => {
                let lean = small * 0.85 * (up / rise).clamp(0.0, 1.0);
                (h - v).min(w - lean)
            }
            Roof::Bell => {
                let lean = small * 0.8 * (v / h).clamp(0.0, 1.0).powf(1.6);
                (h - v).min(w - lean)
            }
        }
    }

    /// How far inside the room's air the point is, and how high over the floor
    /// or the ledge under it: `l` in its own frame, `v` over its floor.
    pub(super) fn air(&self, l: [f32; 2], v: f32, size: [f32; 3]) -> (f32, f32) {
        let [a, h, b] = size;
        let w = self.plan.inside(l, a, b);
        // The floor and each ledge: how high, and how far the walls stand in
        // below it.
        let mut inset: f32 = self.ledges.iter().map(|l| l.width_m).sum();
        let mut open = v.min(w - inset);
        let mut above = v;
        for ledge in &self.ledges {
            inset -= ledge.width_m;
            open = open.max((v - ledge.y_m).min(w - inset));
            if w < inset + ledge.width_m && v > ledge.y_m - 1.0 {
                above = v - ledge.y_m;
            }
        }
        let closed = match &self.aisles {
            None => self.under_roof(l[0], v, w, size),
            Some(side) => {
                let nave = a - side.width_m - side.pier_m;
                let middle = (nave - l[0].abs()).min(self.under_roof(l[0], v, w, [nave, h, b]));
                // Past the piers, and through between them.
                let low = side.height_m - v;
                let along = (l[1] / side.every_m).round() * side.every_m;
                let pier = side.pier_m * 0.5;
                let (px, pz) = (l[0].abs() - nave - pier, l[1] - along);
                let stands = (pier - px.abs()).min(pier - pz.abs());
                middle.max(low.min(-stands).min(l[0].abs() - nave + 1.0))
            }
        };
        let mut air = open.min(closed);
        if self.ribs > 0 && self.roof == Roof::Dome {
            let turn = TAU / self.ribs as f32;
            let at = l[0].atan2(l[1]);
            let off = (at - (at / turn).round() * turn).abs();
            // seam-ok: the distance from the room's own middle
            let across = off.sin() * l[0].hypot(l[1]);
            let rib = (1.0 - across / 1.1).clamp(0.0, 1.0);
            // Over the highest ledge, so that none lies across a gallery.
            let foot = self.ledges.last().map_or(0.0, |l| l.y_m);
            air -= 0.9 * rib * ((v - foot) / (h * 0.3)).clamp(0.0, 1.0);
        }
        (air, above)
    }
}

impl WayForm {
    /// How far inside the passage the point is: `u` across from the middle, `v`
    /// up from the floor. The old rounded arch has its own code.
    pub(super) fn air(&self, u: f32, v: f32, half: f32, h: f32) -> f32 {
        let side = (half - u).min(v);
        let roof = match self.section {
            Section::Vault | Section::Barrel => under_arch(u / half, v - h * 0.5, half, h * 0.5),
            Section::Square => h - v,
            Section::Lancet => under_point(u / half, v - h * 0.4, half, h * 0.6),
            Section::Trapeze => {
                let lean = half * 0.42 * (v / h).clamp(0.0, 1.0);
                (h - v).min(half - lean - u)
            }
            Section::Steps => {
                let (wall, n) = (h * 0.45, 3.0);
                (0..=3)
                    .map(|k| {
                        let k = k as f32;
                        (wall + k * (h - wall) / n - v).min(half * (1.0 - 0.24 * k) - u)
                    })
                    .fold(-OPEN_M, f32::max)
            }
            Section::Round => {
                let mid = h * 0.42;
                // seam-ok: how far out on an ellipse, not a distance
                (1.0 - (u / half).hypot((v - mid) / (h - mid))) * half.min(h - mid)
            }
            Section::Cleft => {
                let lean = half * 0.8 * ((v - h * 0.35) / (h * 0.65)).clamp(0.0, 1.0);
                (h - v).min(half - lean - u)
            }
        };
        side.min(roof)
    }
}

impl RockForm {
    /// How much of the general roughness this rock keeps.
    pub(super) fn roughness(&self) -> f32 {
        self.jut
            * match self.kind {
                RockKind::Bedded => 1.0,
                RockKind::Earth => 0.9,
                RockKind::Ice => 0.45,
                RockKind::Columns => 0.25,
                RockKind::Dressed => 0.0,
            }
    }

    /// How the other rocks than the bedded one break (metres to add to the open
    /// distance; positive is a hollow in the wall).
    pub(super) fn breaks(&self, seed: u64, p: [f32; 3]) -> f32 {
        match self.kind {
            RockKind::Bedded => 0.0,
            RockKind::Columns => {
                // Six-sided columns on a lattice of triangles: the nearest of
                // two rectangular lattices, one between the other.
                let (s, t) = (self.joint_m, self.joint_m * 3f32.sqrt());
                let near = |ox: f32, oz: f32| {
                    let (i, j) = (((p[0] - ox) / s).round(), ((p[2] - oz) / t).round());
                    // seam-ok: which column of a lattice is nearest
                    let d = (p[0] - ox - i * s).hypot(p[2] - oz - j * t);
                    (d, i as i64 * 2 + i64::from(ox > 0.0), j as i64)
                };
                let (one, two) = (near(0.0, 0.0), near(s * 0.5, t * 0.5));
                let (_, i, j) = if one.0 <= two.0 { one } else { two };
                // Each broken off at heights of its own.
                let key = hash3(seed ^ 0x201, i, j);
                let piece = ((p[1] + 6.0 * unit(key)) / (self.bed_m * 3.0)).floor();
                (unit(hash3(key, piece as i64, 5)) - 0.5) * 2.2 * self.jut
            }
            RockKind::Ice => {
                let flute = noise3(seed ^ 0x202, p[0] * 0.33, p[1] * 0.05, p[2] * 0.33);
                let scoop = noise3(seed ^ 0x203, p[0] * 0.14, p[1] * 0.2, p[2] * 0.14);
                (0.9 * (0.4 - flute.abs()) + 0.7 * scoop) * self.jut
            }
            RockKind::Earth => {
                let lump = noise3(seed ^ 0x204, p[0] * 0.24, p[1] * 0.24, p[2] * 0.24);
                let clod = noise3(seed ^ 0x205, p[0] * 0.55, p[1] * 0.55, p[2] * 0.55);
                (0.9 * lump + 0.35 * clod) * self.jut
            }
            RockKind::Dressed => {
                let course = (p[1] / self.bed_m).floor();
                let slip = 0.5 * self.joint_m * course.rem_euclid(2.0);
                let block = |x: f32| ((x + slip) / self.joint_m).floor() as i64;
                let key = hash3(seed ^ 0x206, block(p[0]), block(p[2]));
                if unit(hash3(key, course as i64, 9)) < self.wear {
                    0.9
                } else {
                    0.0
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(plan: Plan, roof: Roof) -> RoomForm {
        RoomForm {
            plan,
            roof,
            ..Default::default()
        }
    }

    #[test]
    fn a_built_room_has_its_corners_and_its_roof() {
        let size = [8.0, 9.0, 12.0];
        let hall = form(Plan::Box, Roof::Gable);
        // In the corner at head height, where a round room has rock.
        assert!(hall.air([7.0, 11.0], 2.0, size).0 > 0.5);
        assert!(form(Plan::Oval, Roof::Dome).air([7.0, 11.0], 2.0, size).0 < 0.0);
        // Open under the ridge, closed over the eaves.
        assert!(hall.air([0.0, 0.0], 8.0, size).0 > 0.3);
        assert!(hall.air([7.0, 0.0], 8.0, size).0 < 0.0);
        let steps = form(Plan::Box, Roof::Steps);
        assert!(steps.air([0.0, 0.0], 8.5, size).0 > 0.0);
        assert!(steps.air([6.5, 0.0], 8.5, size).0 < 0.0);
        assert!(form(Plan::Oval, Roof::Sky).air([0.0, 0.0], 300.0, size).0 > 3.0);
    }

    #[test]
    fn aisles_open_between_their_piers_and_ledges_carry() {
        let mut nave = form(Plan::Box, Roof::Barrel);
        nave.aisles = Some(Aisles {
            width_m: 4.0,
            height_m: 5.0,
            every_m: 6.0,
            pier_m: 2.0,
        });
        let size = [14.0, 14.0, 20.0];
        assert_eq!(nave.problem(size), None);
        let at = |x: f32, v: f32, z: f32| nave.air([x, z], v, size).0;
        assert!(at(0.0, 12.0, 0.0) > 0.0, "the nave is tall");
        assert!(
            at(12.0, 3.0, 0.0) > 0.5 && at(12.0, 7.0, 0.0) < 0.0,
            "a low aisle"
        );
        assert!(at(9.0, 3.0, 0.0) < 0.0, "a pier");
        assert!(at(9.0, 3.0, 3.0) > 0.3, "between two piers");

        let mut well = form(Plan::Oval, Roof::Dome);
        well.ledges = vec![
            Ledge {
                y_m: 6.0,
                width_m: 3.0,
            },
            Ledge {
                y_m: 12.0,
                width_m: 3.0,
            },
        ];
        let size = [20.0, 24.0, 20.0];
        let at = |x: f32, v: f32| well.air([x, 0.0], v, size).0;
        assert!(
            at(18.0, 13.0) > 0.0 && at(18.0, 11.0) < 0.0,
            "the upper ledge"
        );
        assert!(at(15.0, 7.0) > 0.0 && at(15.0, 5.0) < 0.0, "the lower one");
        assert!((well.air([18.0, 0.0], 13.0, size).1 - 1.0).abs() < 1e-3);
        // Ribs begin over the ledges: none lies across a gallery.
        well.ribs = 8;
        assert!(well.air([16.0, 0.0], 6.3, size).0 > 0.25 && well.air([18.0, 0.0], 12.3, size).0 > 0.25);
    }

    #[test]
    fn every_passage_has_room_to_walk_and_a_section_of_its_own() {
        use Section::*;
        let all = [Vault, Square, Barrel, Lancet, Trapeze, Steps, Round, Cleft];
        let mut seen: Vec<Vec<bool>> = vec![];
        for section in all {
            let way = WayForm { section };
            assert!(way.air(1.0, 1.8, 3.0, 6.0) > 0.0, "{section:?}");
            assert!(way.air(3.2, 1.8, 3.0, 6.0) < 0.0 && way.air(0.0, 6.2, 3.0, 6.0) < 0.0);
            let cut = (0..240)
                .map(|k| way.air((k % 15) as f32 * 0.2, (k / 15) as f32 * 0.4, 3.0, 6.0) > 0.0)
                .collect();
            seen.push(cut);
        }
        for (i, a) in seen.iter().enumerate().skip(1) {
            for b in &seen[i + 1..] {
                assert!(a != b);
            }
        }
    }
}
