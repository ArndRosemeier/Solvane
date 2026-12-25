//! Old imperial stone: blocks the height of a man, worn at every edge and
//! streaked by a thousand years of rain. Each group of pieces is one mesh of
//! cut blocks near by, the same courses as flat stones from further off, and
//! its plain shapes from across the bay, all in one frame.

use super::super::super::Art;
use super::fit::Ground;
use crate::land::{add_arch, add_box};
use engine::masonry::{masonry_arch, masonry_box, Architecture, Masonry, Shear, Tower};
use engine::prelude::*;
use engine::rng::SplitMix64;
use solvane_base::flat;
use std::f32::consts::TAU;

/// Out to here the stonework is drawn block by block, m.
pub(super) const NEAR_M: f32 = 220.;
/// Out to here its courses still show, stone by stone.
const MID_M: f32 = 900.;
/// The plain shapes show from the bay and from the road in.
pub(super) const FAR_M: f32 = 2400.;
/// How far the green on the stone shows: leaf by leaf, then as tufts.
/// A figure twice life size shows this far.
const FIGURE_M: f32 = 420.;
const GREEN_NEAR_M: f32 = 110.;
const GREEN_FAR_M: f32 = 800.;
/// Sides of a round shaft seen from afar.
const ROUND: usize = 14;

/// The plain shapes' shade: the blocks' own average, joints and all.
fn far_shade() -> Color {
    rgb(214, 210, 200)
}

/// How the old empire cut its stone; `ruin` breaks up a piece's top.
pub(super) fn cut(ruin: f32) -> Masonry {
    Masonry {
        course: [1.25, 1.85],
        block: [2.3, 4.1],
        depth: 0.7,
        joint: 0.05,
        chamfer: 0.12,
        proud: 0.08,
        chipped: 0.7,
        missing: 0.018,
        variation: 0.5,
        ruin,
    }
}

/// Smaller stone for the upper works and mouldings.
pub(super) fn fine(ruin: f32) -> Masonry {
    Masonry {
        course: [0.85, 1.25],
        block: [1.5, 2.6],
        depth: 0.5,
        ..cut(ruin)
    }
}

/// The drums of a column: tall courses of short stones, so it stays round.
pub(super) fn drum() -> Masonry {
    Masonry {
        block: [0.95, 1.35],
        depth: 0.5,
        joint: 0.025,
        chamfer: 0.05,
        proud: 0.015,
        chipped: 0.4,
        variation: 0.32,
        ..cut(0.)
    }
}

/// One flat stone: `p` runs bottom left, bottom right, top right, top left;
/// darker at its foot, as a cut block is under its own edge.
pub(super) fn flat_stone(
    mesh: &mut Mesh,
    p: [Vec3; 4],
    normals: [Vec3; 2],
    tint: f32,
) -> EngineResult<()> {
    flat_face(
        mesh,
        p,
        normals,
        Color {
            r: tint,
            g: tint,
            b: tint,
            a: 1.,
        },
    )
}

/// A flat face in any colour, shaded like [`flat_stone`].
pub(super) fn flat_face(
    mesh: &mut Mesh,
    p: [Vec3; 4],
    normals: [Vec3; 2],
    tint: Color,
) -> EngineResult<()> {
    let mut ids = Vec::with_capacity(4);
    for (i, at) in p.iter().enumerate() {
        let id = mesh.add_point(*at)?;
        // Left and right edges may face differently (a round shaft).
        mesh.set_point_normal(id, normals[usize::from(i == 1 || i == 2)])?;
        let shade = if i < 2 { 0.8 } else { 0.94 };
        mesh.set_point_color(
            id,
            Color {
                r: tint.r * shade,
                g: tint.g * shade,
                b: tint.b * shade,
                a: 1.,
            },
        )?;
        ids.push(id);
    }
    let face = (p[1] - p[0]).cross(p[2] - p[0]);
    if face.dot(normals[0] + normals[1]) < 0. {
        ids.reverse();
    }
    mesh.add_face(&ids)
}

/// The courses of a piece and each stone's shade, as the cut blocks lie.
struct Courses<'a> {
    m: &'a Masonry,
    rng: &'a mut SplitMix64,
}

impl Courses<'_> {
    fn rows(&mut self, top: f32) -> Vec<[f32; 2]> {
        self.divide(top, self.m.course, 0.6, None)
    }

    /// The shortened first block breaks joint with the previous course.
    fn stones(&mut self, len: f32) -> Vec<[f32; 2]> {
        let first = self.rng.range(self.m.block[0] * 0.4, self.m.block[1]);
        let blocks = self.divide(len, self.m.block, 0.45, Some(first));
        // Preserve the original roll ahead so later tints and joints stay put.
        self.rng.range(self.m.block[0], self.m.block[1]);
        blocks
    }

    fn divide(
        &mut self,
        len: f32,
        [min, max]: [f32; 2],
        stub: f32,
        mut first: Option<f32>,
    ) -> Vec<[f32; 2]> {
        let mut spans = vec![];
        let mut x = 0.;
        while x < len - 1e-3 {
            let mut size = first.take().unwrap_or_else(|| self.rng.range(min, max));
            if len - (x + size) < min * stub {
                size = len - x;
            }
            spans.push([x, (x + size).min(len)]);
            x += size;
        }
        spans
    }

    fn tint(&mut self) -> f32 {
        1. + self.rng.range(-0.5, 0.25) * self.m.variation
    }
}

/// A block as coursed flat stones on its four sides, and its top.
fn coursed_box(mesh: &mut Mesh, foot: Vec3, size: Vec3, c: &mut Courses) -> EngineResult<()> {
    let (hx, hz) = (size.x * 0.5, size.z * 0.5);
    let rows = c.rows(size.y);
    // Each side: where it starts, the way it runs, how long, the way it faces.
    let sides = [
        (Vec3::new(-hx, 0., hz), Vec3::X, size.x, Vec3::Z),
        (Vec3::new(hx, 0., hz), Vec3::NEG_Z, size.z, Vec3::X),
        (Vec3::new(hx, 0., -hz), Vec3::NEG_X, size.x, Vec3::NEG_Z),
        (Vec3::new(-hx, 0., -hz), Vec3::Z, size.z, Vec3::NEG_X),
    ];
    for (start, along, len, out) in sides {
        for [y0, y1] in &rows {
            for [a, b] in c.stones(len) {
                let at = |x: f32, y: f32| foot + start + along * x + Vec3::Y * y;
                let p = [at(a, *y0), at(b, *y0), at(b, *y1), at(a, *y1)];
                flat_stone(mesh, p, [out; 2], c.tint())?;
            }
        }
    }
    let top = |x: f32, z: f32| foot + Vec3::new(x, size.y, z);
    let p = [top(-hx, hz), top(hx, hz), top(hx, -hz), top(-hx, -hz)];
    flat_stone(mesh, p, [Vec3::Y; 2], 1.1)
}

/// A round shaft as rings of flat stones up to `top`, and its top.
fn coursed_shaft(
    mesh: &mut Mesh,
    foot: Vec3,
    radius: [f32; 2],
    [height, top]: [f32; 2],
    c: &mut Courses,
) -> EngineResult<()> {
    let ring = |y: f32, k: usize| {
        let r = radius[0] + (radius[1] - radius[0]) * (y / height).clamp(0., 1.);
        let turn = k as f32 / ROUND as f32 * TAU;
        let out = Vec3::new(turn.cos(), 0., turn.sin());
        (foot + out * r + Vec3::Y * y, out)
    };
    for [y0, y1] in c.rows(top) {
        for k in 0..ROUND {
            let ((a0, na), (b0, nb)) = (ring(y0, k), ring(y0, k + 1));
            let p = [a0, b0, ring(y1, k + 1).0, ring(y1, k).0];
            flat_stone(mesh, p, [na, nb], c.tint())?;
        }
    }
    // The top, as a fan round its middle.
    let lid = |mesh: &mut Mesh, at: Vec3| -> EngineResult<engine::mesh::PointId> {
        let id = mesh.add_point(at)?;
        mesh.set_point_normal(id, Vec3::Y)?;
        Ok(id)
    };
    let middle = lid(mesh, foot + Vec3::Y * top)?;
    for k in 0..ROUND {
        let (a, b) = (lid(mesh, ring(top, k + 1).0)?, lid(mesh, ring(top, k).0)?);
        mesh.add_face(&[middle, a, b])?;
    }
    Ok(())
}

/// What roots on the old stone, at the giants' scale: turf and scrub on
/// every top the weather can reach, ivy up the shaded faces.
fn turf() -> Ledge {
    Ledge {
        moss_per_m: 3.,
        moss_size: 1.3,
        drape: 0.9,
        tufts_per_m: 2.2,
        tuft_height: 1.9,
        cover: 0.8,
        ..Ledge::default()
    }
}

fn creeper() -> Ivy {
    Ivy {
        vines_per_m: 2.4,
        reach: 1.,
        sprig: 1.,
        density: 8.5,
        hang: 6.5,
        strands_per_m: 0.7,
        color: rgb(84, 122, 58),
    }
}

/// Pieces of one frame: local +X runs along the work.
pub(super) struct Stonework {
    near: Mesh,
    mid: Mesh,
    far: Mesh,
    rng: SplitMix64,
    turf: LedgeGrowth,
    ivy: IvyGrowth,
    /// Whether anything was asked to grow: turf, ivy.
    grows: [bool; 2],
}

impl Stonework {
    pub(super) fn new(seed: u32) -> Self {
        Self {
            near: Mesh::new(),
            mid: Mesh::new(),
            far: Mesh::new(),
            rng: SplitMix64::new(seed as u64 ^ 0x57_0E5),
            turf: LedgeGrowth::new(turf(), seed ^ 0x7E4F),
            ivy: IvyGrowth::new(creeper(), seed ^ 0x1B7),
            grows: [false; 2],
        }
    }

    fn seed(&mut self) -> u32 {
        self.rng.next_u64() as u32
    }

    /// A block `size` across with the middle of its foot at `foot`.
    pub(super) fn ashlar(&mut self, foot: Vec3, size: Vec3, m: &Masonry) -> EngineResult<()> {
        let seed = self.seed();
        self.near
            .append_translated(&masonry_box(size, m, seed)?, foot)?;
        // A ruined top stands lower on average than its full height.
        let worn = size - Vec3::Y * (m.ruin * m.course[0] * 0.6).min(size.y * 0.3);
        coursed_box(
            &mut self.mid,
            foot,
            worn,
            &mut Courses {
                m,
                rng: &mut self.rng,
            },
        )?;
        add_box(
            &mut self.far,
            &Mat4::from_translation(foot),
            worn,
            far_shade(),
        )
    }

    /// A round arch over an opening `size.x` wide that springs at `spring`
    /// (the opening's middle), its frame `size.y` high and `size.z` deep.
    pub(super) fn arch(&mut self, spring: Vec3, size: Vec3, m: &Masonry) -> EngineResult<()> {
        let seed = self.seed();
        let arch = masonry_arch(size, m, seed)?;
        self.near.append_translated(&arch, spring)?;
        // An arch is few stones and all outline: its ring stays as cut.
        self.mid.append_translated(&arch, spring)?;
        add_arch(
            &mut self.far,
            &Mat4::from_translation(spring),
            size,
            far_shade(),
        )
    }

    /// A round shaft standing on `foot`, whole or broken off.
    pub(super) fn shaft(
        &mut self,
        foot: Vec3,
        radius: [f32; 2],
        height: f32,
        shear: Option<Shear>,
        m: &Masonry,
    ) -> EngineResult<()> {
        let seed = self.seed();
        let top = shear.as_ref().map_or(height, |s| (s.low + s.high) * 0.5);
        let tower = Tower {
            radius,
            height,
            shear,
        };
        self.near
            .append_translated(Architecture::tower(&tower, m, seed)?.mesh(), foot)?;
        let mut courses = Courses {
            m,
            rng: &mut self.rng,
        };
        coursed_shaft(&mut self.mid, foot, radius, [height, top], &mut courses)?;
        let middle = foot + Vec3::Y * (top * 0.5);
        let mean = (radius[0] + radius[1]) * 0.5;
        let far = Shape::cylinder(middle, Vec3::Y, mean, top, 12, far_shade())?;
        self.far.append_translated(&far, Vec3::ZERO)
    }

    /// Work made stone by stone elsewhere (a dome's shell): `cut` shows near
    /// by, `plain` from further off.
    pub(super) fn skin(&mut self, cut: &Mesh, plain: &Mesh) -> EngineResult<()> {
        self.near.append_translated(cut, Vec3::ZERO)?;
        self.mid.append_translated(plain, Vec3::ZERO)?;
        self.far.append_translated(plain, Vec3::ZERO)
    }

    /// Turf and scrub along a top's lip from `a` to `b`, which faces `out`
    /// and runs `depth` m back.
    pub(super) fn sod(&mut self, a: Vec3, b: Vec3, out: Vec3, depth: f32) {
        self.turf.edge(&[a, b], out, depth);
        self.grows[0] = true;
    }

    /// Ivy up a face `width` wide and `height` high that faces `out`, from
    /// the middle of its foot.
    pub(super) fn climb(&mut self, foot: Vec3, along: Vec3, out: Vec3, [width, height]: [f32; 2]) {
        self.ivy.climb(foot, along, out, width, height);
        self.grows[1] = true;
    }

    /// Ivy hanging off a lip from `a` to `b` that faces `out`.
    pub(super) fn trail(&mut self, a: Vec3, b: Vec3, out: Vec3) {
        self.ivy.hang(&[a, b], out);
        self.grows[1] = true;
    }

    /// Hands the pieces to the town at `at`, weathered as one.
    pub(super) fn publish(mut self, art: &mut Art, at: Place) -> EngineResult<()> {
        if self.near.face_count() == 0 {
            return Ok(());
        }
        if self.grows[0] {
            // Rooted on the stone as it stands: nothing floats over a gap.
            // A lip where every tuft lost its footing grows nothing.
            if let Ok(turf) = self.turf.settle_on(&self.near).build() {
                art.levels(vec![(turf.near, GREEN_NEAR_M), (turf.far, GREEN_FAR_M)], at);
            }
        }
        if self.grows[1] {
            let ivy = self.ivy.build()?;
            art.levels(vec![(ivy.near, GREEN_NEAR_M), (ivy.far, GREEN_FAR_M)], at);
        }
        let mut levels = Vec::with_capacity(3);
        for (mut mesh, reach) in [(self.near, NEAR_M), (self.mid, MID_M), (self.far, FAR_M)] {
            weather(&mut mesh)?;
            levels.push((mesh, reach));
        }
        art.levels(levels, at);
        Ok(())
    }
}

/// A fallen block or two at `p` where they came down and nobody carted them
/// off: tumbled, tipped and half sunk in the turf.
pub(super) fn tumbled(
    art: &mut Art,
    ground: &Ground,
    p: Vec2,
    rng: &mut SplitMix64,
) -> EngineResult<()> {
    let mut heap = Stonework::new(rng.next_u64() as u32);
    let big = Vec3::new(rng.range(2.6, 4.), rng.range(1.3, 1.8), rng.range(1.7, 2.5));
    heap.ashlar(Vec3::ZERO, big, &cut(0.))?;
    if rng.chance(0.6) {
        let small = Vec3::new(
            rng.range(1.4, 2.2),
            rng.range(0.9, 1.3),
            rng.range(1.2, 1.8),
        );
        heap.ashlar(
            Vec3::new(rng.range(-0.8, 0.8), big.y - 0.15, rng.range(-0.3, 0.3)),
            small,
            &fine(0.),
        )?;
    }
    let at = Place {
        pitch_degrees: rng.range(-16., 16.),
        roll_degrees: rng.range(-20., 20.),
        ..Place::new(p.x, ground.foot(p, 2.) - 0.45, p.y).with_yaw_deg(rng.range(0., 360.))
    };
    art.solid(
        Place::new(p.x, at.position.y + big.y * 0.5, p.y).with_yaw_deg(at.yaw_degrees),
        big * 0.5,
    );
    heap.publish(art, at)
}

/// The old empire's limestone after its centuries: stained, mossed, crusted.
fn weather(mesh: &mut Mesh) -> EngineResult<()> {
    crate::towns::landmarks::limestone(mesh)?;
    mesh.set_growth(Growth {
        moss: 0.5,
        lichen: 0.7,
        stains: 1.,
    })
}

/// The figures the empire set on its arches and columns: its legates, consuls
/// and matrons, twice life size and more.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Figure {
    Legate,
    /// The legate whose raised arm broke off at the elbow.
    LegateBroken,
    Consul,
    /// The consul without his open hand.
    ConsulBroken,
    Matron,
}

impl Figure {
    /// As fate deals them: one in three has lost something.
    pub(super) fn pick(roll: u32) -> Self {
        const DEAL: [Figure; 6] = [
            Figure::Legate,
            Figure::Consul,
            Figure::Matron,
            Figure::LegateBroken,
            Figure::Matron,
            Figure::ConsulBroken,
        ];
        DEAL[roll as usize % DEAL.len()]
    }

    fn file(self) -> &'static str {
        match self {
            Self::Legate => "imperial_legate.glb",
            Self::LegateBroken => "imperial_legate_broken.glb",
            Self::Consul => "imperial_consul.glb",
            Self::ConsulBroken => "imperial_consul_broken.glb",
            Self::Matron => "imperial_matron.glb",
        }
    }

    /// Stands the figure with its soles at `feet`, looking along `front`:
    /// one of our own people carved in the old stone (tools/statues,
    /// valenport.json).
    pub(super) fn stand(self, art: &mut Art, feet: Vec3, front: Vec2) -> EngineResult<()> {
        let root = crate::pockets::props_dir().join("statues");
        let mut mesh = crate::material_assets::mesh(root.join(self.file()), &root)?;
        weather(&mut mesh)?;
        // A carving faces its own -Z.
        let yaw = flat::yaw_of(-front);
        art.levels(
            vec![(mesh, FIGURE_M)],
            Place::new(feet.x, feet.y, feet.z).with_yaw_deg(yaw),
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distant_stone_keeps_the_courses_of_the_cut_blocks() {
        let m = cut(0.);
        let mut rng = SplitMix64::new(3);
        let mut c = Courses {
            m: &m,
            rng: &mut rng,
        };
        let rows = c.rows(26.);
        assert_eq!((rows[0][0], rows[rows.len() - 1][1]), (0., 26.));
        for (i, [y0, y1]) in rows.iter().enumerate() {
            // The last course takes up what is left, never a sliver.
            let h = y1 - y0;
            assert!(
                h >= m.course[0] * 0.6 && h <= m.course[1] * 1.6,
                "course {i}: {h}"
            );
            assert!(i == 0 || rows[i - 1][1] == *y0);
        }
        let stones = c.stones(23.);
        assert_eq!((stones[0][0], stones[stones.len() - 1][1]), (0., 23.));
        assert!(stones.windows(2).all(|w| w[0][1] == w[1][0]));
        // One flat stone per cut block, give or take: a pier of 5 x 26 x 6.6 m.
        let mut mesh = Mesh::new();
        coursed_box(&mut mesh, Vec3::ZERO, Vec3::new(5., 26., 6.6), &mut c).unwrap();
        assert!(
            (60..260).contains(&mesh.face_count()),
            "{}",
            mesh.face_count()
        );
        let mut shaft = Mesh::new();
        coursed_shaft(&mut shaft, Vec3::ZERO, [1.9, 1.7], [27., 14.], &mut c).unwrap();
        let rings = shaft.face_count() / ROUND - 1;
        assert!((7..=12).contains(&rings), "{rings}");
    }
}
