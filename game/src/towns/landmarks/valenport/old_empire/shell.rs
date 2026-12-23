//! The shell of the Rotunda's dome: rings of great stones round an oculus,
//! coffered inside, sheeted in copper outside, and broken open. What still
//! stands is worked out ring by ring from the springing up, so no stone
//! hangs in the air: each rests on the ring below, give or take an overhang.

use super::stone::{flat_face, flat_stone};
use engine::prelude::*;
use engine::rng::hash2i;

/// Rings of stones from the springing to the oculus.
pub(super) const RINGS: usize = 17;
/// The height of a ring, degrees up the shell.
const RING_DEG: f32 = 4.5;
/// The width of a stone, degrees round the shell: two to a side of the drum.
pub(super) const STONE_DEG: f32 = 15.;
/// How far a ring may hang out over the one below, degrees round.
const OVERHANG_DEG: f32 = 3.;
/// A stone narrower than this has fallen with its neighbour.
const SLIVER_DEG: f32 = 2.;
/// The coffers: rings `1..=COFFERED` in pairs, and how deep they are cut, m.
const COFFERED: usize = 12;
const COFFER_M: f32 = 0.55;
/// The copper stands this far off the stone, m.
const SHEET_M: f32 = 0.09;

/// The dome's size: both faces of the shell are parts of spheres round one
/// middle, `spring` m above the frame's origin.
#[derive(Clone, Copy)]
pub(super) struct Dome {
    pub inner: f32,
    pub outer: f32,
    pub spring: f32,
}

/// What fell. Angles are degrees round the shell from the middle of the
/// great break, -180..180.
#[derive(Clone, Copy)]
pub(super) struct Break {
    /// Half the break's width at the springing.
    pub foot: f32,
    /// Degrees round that the break's edge gives way per degree up.
    pub lean: f32,
    /// A smaller hole at the back: where its middle is, round and up, and
    /// its half width, all in degrees.
    pub hole: [f32; 3],
    pub seed: u32,
}

/// A part of a ring that stands, from..to in degrees round.
type Span = [f32; 2];

fn noise(seed: u32, a: i32, b: i32) -> f32 {
    (hash2i(seed, a, b) & 0xFFFF) as f32 / 65535.
}

/// `span` without what `cut` takes.
fn without(spans: &[Span], cut: Span) -> Vec<Span> {
    let mut out = vec![];
    for &[a, b] in spans {
        if cut[1] <= a || cut[0] >= b {
            out.push([a, b]);
            continue;
        }
        if cut[0] > a {
            out.push([a, cut[0]]);
        }
        if cut[1] < b {
            out.push([cut[1], b]);
        }
    }
    out
}

/// The parts of `a..b` that `spans` leave open.
fn gaps(span: Span, spans: &[Span]) -> Vec<Span> {
    spans.iter().fold(vec![span], |open, s| without(&open, *s))
}

impl Break {
    /// What weather and time alone took from ring `i`.
    fn raw(&self, i: usize) -> Vec<Span> {
        let up = (i as f32 + 0.5) * RING_DEG;
        let ragged = |side: i32| (noise(self.seed, i as i32, side) - 0.5) * 7.;
        let edge = |side: i32| self.foot + up / self.lean + ragged(side);
        let mut spans = without(&[[-180., 180.]], [-edge(-1), edge(1)]);
        let [round, high, half] = self.hole;
        let reach = half * half - (up - high) * (up - high);
        if reach > 0. {
            // Wider round the shell the higher it lies: a ring is shorter there.
            let wide = reach.sqrt() / up.to_radians().cos().max(0.2) + ragged(7) * 0.4;
            spans = without(&spans, [round - wide, round + wide]);
        }
        spans
    }

    /// The parts of every ring that still stand, from the springing up.
    pub(super) fn rings(&self) -> Vec<Vec<Span>> {
        let mut rings: Vec<Vec<Span>> = Vec::with_capacity(RINGS);
        for i in 0..RINGS {
            let mut spans = self.raw(i);
            if let Some(below) = rings.last() {
                // Only what the ring below carries, and a little overhang.
                let carried: Vec<Span> = below
                    .iter()
                    .map(|[a, b]| [(a - OVERHANG_DEG).max(-180.), (b + OVERHANG_DEG).min(180.)])
                    .collect();
                for open in gaps([-180., 180.], &carried) {
                    spans = without(&spans, open);
                }
            }
            spans.retain(|[a, b]| b - a >= SLIVER_DEG);
            rings.push(spans);
        }
        rings
    }
}

/// One stone of the shell: where it lies and what it shows.
struct Stone {
    ring: usize,
    /// Degrees round, from the middle of the break.
    span: Span,
    /// Whether it is a whole stone of its cell (it keeps its coffer).
    whole: bool,
}

fn stones(rings: &[Vec<Span>], range: Span) -> Vec<Stone> {
    let mut out = vec![];
    for (ring, spans) in rings.iter().enumerate() {
        for &[a, b] in spans {
            let (a, b) = (a.max(range[0]), b.min(range[1]));
            let mut cell = (a / STONE_DEG).floor();
            while cell * STONE_DEG < b - 1e-3 {
                let lo = (cell * STONE_DEG).max(a);
                let hi = ((cell + 1.) * STONE_DEG).min(b);
                if hi - lo > 1e-3 {
                    let whole = hi - lo > STONE_DEG - 1e-3;
                    out.push(Stone {
                        ring,
                        span: [lo, hi],
                        whole,
                    });
                }
                cell += 1.;
            }
        }
    }
    out
}

/// The shell's meshes in one frame.
#[derive(Default)]
pub(super) struct Skin {
    /// Every stone with its coffer and joints.
    pub cut: Mesh,
    /// The same stones, plain on both faces.
    pub plain: Mesh,
    /// The copper that still clings outside.
    pub sheets: Mesh,
}

struct Frame {
    dome: Dome,
    /// Degrees round that the frame's +Z looks to.
    faces: f32,
}

impl Frame {
    /// A point of the shell `r` m from its middle, `round` and `up` degrees.
    fn at(&self, r: f32, round: f32, up: f32) -> Vec3 {
        self.out(round, up) * r + Vec3::Y * self.dome.spring
    }

    /// The way out of the shell there. Local +X lies at fewer degrees round.
    fn out(&self, round: f32, up: f32) -> Vec3 {
        let (a, e) = ((self.faces - round).to_radians(), up.to_radians());
        Vec3::new(e.cos() * a.sin(), e.sin(), e.cos() * a.cos())
    }

    /// A face of the shell at radius `r` (or `r[1]` at its top), seen from
    /// `side` (1 outside, -1 inside).
    fn face(
        &self,
        mesh: &mut Mesh,
        r: [f32; 2],
        round: Span,
        up: Span,
        side: f32,
        tint: f32,
    ) -> EngineResult<()> {
        let p = [
            self.at(r[0], round[0], up[0]),
            self.at(r[0], round[1], up[0]),
            self.at(r[1], round[1], up[1]),
            self.at(r[1], round[0], up[1]),
        ];
        let mid = (up[0] + up[1]) * 0.5;
        flat_stone(
            mesh,
            p,
            [
                self.out(round[0], mid) * side,
                self.out(round[1], mid) * side,
            ],
            tint,
        )
    }

    /// A sheet of old copper over a stone's outer face, gone green.
    fn sheet(&self, mesh: &mut Mesh, round: Span, up: Span, shade: f32) -> EngineResult<()> {
        let r = self.dome.outer + SHEET_M;
        let p = [
            self.at(r, round[0], up[0]),
            self.at(r, round[1], up[0]),
            self.at(r, round[1], up[1]),
            self.at(r, round[0], up[1]),
        ];
        let mid = (up[0] + up[1]) * 0.5;
        // Old verdigris: dull and grey-green, not fresh paint.
        let c = rgb(70, 124, 114);
        let tint = Color {
            r: c.r * shade,
            g: c.g * shade,
            b: c.b * shade,
            a: 1.,
        };
        flat_face(
            mesh,
            p,
            [self.out(round[0], mid), self.out(round[1], mid)],
            tint,
        )
    }

    /// A flat face through four points that looks towards `hint`.
    fn facet(&self, mesh: &mut Mesh, p: [Vec3; 4], hint: Vec3, tint: f32) -> EngineResult<()> {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or_zero();
        let n = if n.dot(hint) < 0. { -n } else { n };
        flat_stone(mesh, p, [n; 2], tint)
    }

    /// The shell's thickness shown at `round`, looking towards `towards`
    /// degrees round: the end of a stone where its neighbour fell.
    fn end(
        &self,
        mesh: &mut Mesh,
        round: f32,
        up: Span,
        towards: f32,
        tint: f32,
    ) -> EngineResult<()> {
        let d = self.dome;
        let p = [
            self.at(d.inner, round, up[0]),
            self.at(d.outer, round, up[0]),
            self.at(d.outer, round, up[1]),
            self.at(d.inner, round, up[1]),
        ];
        let hint = self.out(round + towards, up[0]) - self.out(round, up[0]);
        self.facet(mesh, p, hint, tint)
    }

    /// A stone's bed or top shown over `round`, at `up` degrees.
    fn bed(
        &self,
        mesh: &mut Mesh,
        round: Span,
        up: f32,
        above: bool,
        tint: f32,
    ) -> EngineResult<()> {
        let d = self.dome;
        let p = [
            self.at(d.inner, round[0], up),
            self.at(d.inner, round[1], up),
            self.at(d.outer, round[1], up),
            self.at(d.outer, round[0], up),
        ];
        let lift = if above { 1. } else { -1. };
        let mid = (round[0] + round[1]) * 0.5;
        let hint = self.out(mid, up + lift) - self.out(mid, up);
        self.facet(mesh, p, hint, tint)
    }

    /// Half a coffer on a stone's inner face: the frame round it, the bevels
    /// and the sunk panel; `lower` is the half below the coffer's middle.
    fn coffer(
        &self,
        mesh: &mut Mesh,
        round: Span,
        up: Span,
        lower: bool,
        tint: f32,
    ) -> EngineResult<()> {
        let (r, deep) = (self.dome.inner, self.dome.inner + COFFER_M);
        // The frame's width and the bevel's, degrees round and up.
        let (fr, fu, br, bu) = (2.3, 1.15, 1.1, 0.55);
        let [a, b] = round;
        // The band along the coffer's foot or head, then its open end.
        let (band, rest) = if lower {
            ([up[0], up[0] + fu], [up[0] + fu, up[1]])
        } else {
            ([up[1] - fu, up[1]], [up[0], up[1] - fu])
        };
        self.face(mesh, [r; 2], round, band, -1., tint)?;
        self.face(mesh, [r; 2], [a, a + fr], rest, -1., tint)?;
        self.face(mesh, [r; 2], [b - fr, b], rest, -1., tint)?;
        let sunk = if lower {
            [rest[0] + bu, rest[1]]
        } else {
            [rest[0], rest[1] - bu]
        };
        self.face(
            mesh,
            [deep; 2],
            [a + fr + br, b - fr - br],
            sunk,
            -1.,
            tint * 0.78,
        )?;
        let inward = -self.out((a + b) * 0.5, (up[0] + up[1]) * 0.5);
        let corner =
            |round: f32, up: f32, back: bool| self.at(if back { deep } else { r }, round, up);
        // The bevel under the band (or over it), then the two at the sides.
        let (edge, set) = if lower {
            (rest[0], sunk[0])
        } else {
            (rest[1], sunk[1])
        };
        let across = [
            corner(a + fr, edge, false),
            corner(b - fr, edge, false),
            corner(b - fr - br, set, true),
            corner(a + fr + br, set, true),
        ];
        self.facet(mesh, across, inward, tint * 0.7)?;
        for (front, back) in [(a + fr, a + fr + br), (b - fr, b - fr - br)] {
            let side = [
                corner(front, rest[0], false),
                corner(back, sunk[0], true),
                corner(back, sunk[1], true),
                corner(front, rest[1], false),
            ];
            self.facet(mesh, side, inward, tint * 0.86)?;
        }
        Ok(())
    }
}

/// Whether the copper still clings to this stone: in broad patches, and
/// never on a stone at the break.
fn sheeted(seed: u32, s: &Stone) -> bool {
    let cell = (s.span[0] / STONE_DEG).floor() as i32;
    s.whole
        && noise(seed ^ 0xC0, cell.div_euclid(2), s.ring as i32 / 3) < 0.9
        && noise(seed ^ 0x5E, cell, s.ring as i32) < 0.95
}

/// The shell between `range` degrees round, in a frame whose +Z looks to
/// `faces` degrees round.
pub(super) fn build(dome: Dome, brk: &Break, faces: f32, range: Span) -> EngineResult<Skin> {
    let rings = brk.rings();
    let frame = Frame { dome, faces };
    let mut skin = Skin::default();
    let standing = |ring: usize, at: f32| {
        rings
            .get(ring)
            .is_some_and(|r| r.iter().any(|[a, b]| at > *a && at < *b))
    };
    for s in stones(&rings, range) {
        let cell = (s.span[0] / STONE_DEG).floor() as i32;
        let tint = 0.78 + noise(brk.seed, cell, s.ring as i32) * 0.34;
        let up = [s.ring as f32 * RING_DEG, (s.ring + 1) as f32 * RING_DEG];
        let [a, b] = s.span;
        // Outside: two stones to a cell low down, breaking joint ring by ring.
        let wide = dome.outer * up[0].to_radians().cos() * (b - a).to_radians();
        let joint = a + (b - a) * (0.36 + 0.28 * noise(brk.seed ^ 0x77, cell, s.ring as i32));
        if s.whole && wide > 3.4 {
            frame.face(&mut skin.cut, [dome.outer; 2], [a, joint], up, 1., tint)?;
            frame.face(
                &mut skin.cut,
                [dome.outer; 2],
                [joint, b],
                up,
                1.,
                tint * 0.93 + 0.04,
            )?;
        } else {
            frame.face(&mut skin.cut, [dome.outer; 2], s.span, up, 1., tint)?;
        }
        frame.face(&mut skin.plain, [dome.outer; 2], s.span, up, 1., tint)?;
        // Inside: in shade, so darker; a coffer where the stone is whole.
        let shade = tint * 0.8;
        frame.face(&mut skin.plain, [dome.inner; 2], s.span, up, -1., shade)?;
        if s.whole && (1..=COFFERED).contains(&s.ring) {
            frame.coffer(&mut skin.cut, s.span, up, s.ring % 2 == 1, shade)?;
        } else {
            frame.face(&mut skin.cut, [dome.inner; 2], s.span, up, -1., shade)?;
        }
        // What a fallen neighbour lays bare: ends, top and bed.
        for mesh in [&mut skin.cut, &mut skin.plain] {
            if !standing(s.ring, a - 0.2) {
                frame.end(mesh, a, up, -1., tint * 0.9)?;
            }
            if !standing(s.ring, b + 0.2) {
                frame.end(mesh, b, up, 1., tint * 0.9)?;
            }
            let above = rings.get(s.ring + 1).map_or(&[][..], |r| r.as_slice());
            for open in gaps(s.span, above) {
                frame.bed(mesh, open, up[1], true, tint)?;
            }
            if s.ring > 0 {
                for open in gaps(s.span, &rings[s.ring - 1]) {
                    frame.bed(mesh, open, up[0], false, tint * 0.7)?;
                }
            }
        }
        if sheeted(brk.seed, &s) {
            let green = 0.8 + noise(brk.seed ^ 0x9, cell, s.ring as i32) * 0.4;
            frame.sheet(&mut skin.sheets, s.span, up, green)?;
        }
    }
    Ok(skin)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brk() -> Break {
        Break {
            foot: 45.,
            lean: 1.6,
            hole: [150., 45., 9.],
            seed: 7,
        }
    }

    #[test]
    fn every_ring_rests_on_the_one_below_and_the_break_faces_its_way() {
        let rings = brk().rings();
        assert_eq!(rings.len(), RINGS);
        for i in 1..RINGS {
            for [a, b] in &rings[i] {
                assert!(b - a >= SLIVER_DEG);
                // Every stretch of a ring lies over the ring below, but for
                // an overhang at its ends and a gap it can bridge.
                if b - a > 2. * OVERHANG_DEG + 0.1 {
                    for [x, y] in gaps(
                        [*a + OVERHANG_DEG + 0.01, *b - OVERHANG_DEG - 0.01],
                        &rings[i - 1],
                    ) {
                        assert!(
                            y - x <= 2. * OVERHANG_DEG + 0.1,
                            "ring {i} hangs in the air at {x}..{y}"
                        );
                    }
                }
            }
        }
        let stands = |i: usize, at: f32| rings[i].iter().any(|[a, b]| at >= *a && at <= *b);
        assert!(
            (0..RINGS).all(|i| !stands(i, 0.)),
            "the break is open from the springing to the oculus"
        );
        assert!(
            (0..RINGS).all(|i| stands(i, -170.)),
            "the back stands whole"
        );
        assert!(
            stands(0, 150.) && !stands(10, 150.) && stands(RINGS - 1, 150.),
            "a hole in the back"
        );
        // The break widens upwards.
        let width = |i: usize| {
            gaps([-180., 180.], &rings[i])
                .iter()
                .map(|[a, b]| b - a)
                .fold(0., f32::max)
        };
        assert!(width(0) > 80. && width(RINGS - 1) > width(0) + 60.);
    }

    #[test]
    fn a_sector_is_cut_with_coffers_and_closed_at_the_break() {
        let dome = Dome {
            inner: 18.,
            outer: 19.7,
            spring: 25.,
        };
        let whole = build(dome, &brk(), -120., [-135., -105.]).unwrap();
        let mut one = Mesh::new();
        flat_stone(
            &mut one,
            [Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y, Vec3::Y],
            [Vec3::Z; 2],
            1.,
        )
        .unwrap();
        let faces = |m: &Mesh| m.face_count() / one.face_count();
        // Two stones a ring, both faces, and the oculus' rim on top; a
        // coffer on twelve rings; copper on most.
        assert_eq!(faces(&whole.plain), RINGS * 2 * 2 + 2);
        assert!(faces(&whole.cut) > faces(&whole.plain) + 12 * 2 * 6);
        assert!(faces(&whole.sheets) > 8 && faces(&whole.sheets) <= RINGS * 2);
        let edge = build(dome, &brk(), 60., [45., 75.]).unwrap();
        assert!(
            edge.plain.face_count() > 0,
            "the break's edge keeps its lower rings"
        );
        let open = build(dome, &brk(), 0., [-15., 15.]).unwrap();
        assert_eq!(open.cut.face_count(), 0);
    }
}
