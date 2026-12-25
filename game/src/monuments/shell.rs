//! The skin of a tower far wider than any masonry block tower: ashlar,
//! pillars, corbelled courses and lit windows laid on rock that a dungeon
//! raises (`raises` in `data/dungeons/<id>.json`), standing with its top cut
//! off at a slant, or lying on its side with a torn end.
use engine::prelude::*;
use engine::solids::Solid;
use solvane_areas::monuments::ShellSpec;
use solvane_areas::noise::{fbm2, Rng};
use std::f32::consts::{PI, TAU};

/// How far the skin stands off the rock.
const OFF_M: f32 = 0.55;
const STOREY_M: f32 = 16.;
/// A bay from pillar to pillar, and the flat stretches it is laid in.
const BAYS: usize = 24;
const FLATS: usize = 4;

/// The skin's stone and what glows in it.
pub struct Skin {
    pub stone: Mesh,
    pub glow: Mesh,
}

/// Leaves a piece of the skin out where a dungeon's hall or way comes through.
type Carved<'a> = &'a dyn Fn(Vec3) -> f32;

/// The skin as a surface: `a` round it, `h` along it, `out` metres proud.
struct Face<'a> {
    spec: &'a ShellSpec,
    carved: Carved<'a>,
}

fn marble(p: Vec3) -> Color {
    let stain = fbm2(83, (p.x + p.z) * 0.09, p.y * 0.035, 4) + 0.5;
    rgb(196, 188, 178).lerp(rgb(252, 246, 234), stain.clamp(0., 1.))
}

fn glass(p: Vec3) -> Color {
    let v = fbm2(2203, (p.x + p.y) * 0.16, p.z * 0.16, 4);
    let vein = 1. - (fbm2(91, p.x * 0.3 + p.y * 0.2, p.z * 0.3, 4).abs() * 7.).min(1.);
    rgb(52, 24, 112)
        .lerp(rgb(150, 98, 246), (0.4 + v * 0.8).clamp(0., 1.))
        .lerp(rgb(226, 208, 255), vein * 0.7)
}

impl Face<'_> {
    /// Whether the skin may lie here: in the rock or under the sky.
    fn shut(&self, points: &[Vec3]) -> bool {
        points.iter().all(|p| (self.carved)(*p) < -0.1)
    }

    fn quad(&self, m: &mut Mesh, q: [Vec3; 4], tint: impl Fn(Vec3) -> Color) -> EngineResult<()> {
        let mid = q.iter().sum::<Vec3>() * 0.25;
        if !self.shut(&q) || !self.shut(&[mid]) {
            return Ok(());
        }
        let mut ids = Vec::with_capacity(4);
        for p in q {
            let id = m.add_point(p)?;
            m.set_point_color(id, tint(p))?;
            ids.push(id);
        }
        m.add_quad(ids[0], ids[1], ids[2], ids[3])
    }

    /// A box laid on the skin: `mid`, its axes and its half sizes.
    fn lay(&self, m: &mut Mesh, mid: Vec3, axes: [Vec3; 3], half: Vec3) -> EngineResult<()> {
        let [x, y] = [axes[0] * half.x, axes[1] * half.y];
        if !self.shut(&[mid, mid - x, mid + x, mid - y, mid + y]) {
            return Ok(());
        }
        crate::dungeon::add_turned_box(m, mid, axes, half, marble(mid))
    }

    /// A round pillar from `a` to `b`, in drums.
    fn pillar(&self, m: &mut Mesh, a: Vec3, b: Vec3, r: f32) -> EngineResult<()> {
        const SIDES: usize = 10;
        const DRUM_M: f32 = 3.2;
        let d = (b - a).normalize();
        let u = d
            .cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y })
            .normalize();
        let v = d.cross(u);
        let drums = (a.distance(b) / DRUM_M).ceil() as usize;
        for k in 0..drums {
            let [a, b] = [k, k + 1].map(|k| a.lerp(b, k as f32 / drums as f32));
            if !self.shut(&[a, a.lerp(b, 0.5), b]) {
                continue;
            }
            for i in 0..SIDES {
                let [p, q] = [i, i + 1].map(|k| {
                    let t = TAU * k as f32 / SIDES as f32;
                    (u * t.cos() + v * t.sin()) * r
                });
                self.quad(m, [a + p, a + q, b + q, b + p], marble)?;
            }
        }
        Ok(())
    }

    fn crest(&self, x: f32, z: f32) -> f32 {
        self.spec.crest + self.spec.lean[0] * x + self.spec.lean[1] * z
    }

    /// How high the standing skin goes at `a`, how long the lying one is.
    fn end(&self, a: f32) -> f32 {
        let r = self.spec.radius;
        self.spec
            .half_length
            .map_or_else(|| self.crest(a.sin() * r, a.cos() * r) + 0.25, |b| b)
    }

    fn start(&self) -> f32 {
        self.spec.half_length.map_or(self.spec.foot, |b| -b)
    }

    fn at(&self, a: f32, h: f32, out: f32) -> Vec3 {
        let r = self.spec.radius + OFF_M + out;
        if self.spec.half_length.is_some() {
            let mid = self.spec.crest - self.spec.radius;
            // Past its widest the side goes straight down into the ground.
            let (s, c) = (a.sin(), a.cos());
            let y = if a.abs() > PI * 0.5 {
                mid - (a.abs() - PI * 0.5) * r
            } else {
                mid + r * c
            };
            return Vec3::new(
                if a.abs() > PI * 0.5 {
                    r * a.signum()
                } else {
                    r * s
                },
                y,
                h,
            );
        }
        let (s, c) = a.sin_cos();
        let r = r + (self.end(a) - h).max(0.) * self.spec.batter;
        Vec3::new(s * r, h, c * r)
    }

    /// Out of the skin, along it, and across, at a point.
    fn axes(&self, a: f32, h: f32) -> [Vec3; 3] {
        let along = if self.spec.half_length.is_some() {
            Vec3::Z
        } else {
            Vec3::Y
        };
        let p = self.at(a, h, 0.);
        let across = (self.at(a + 0.01, h, 0.) - p).normalize();
        let out = if self.spec.half_length.is_some() {
            along.cross(across)
        } else {
            across.cross(along)
        };
        [across, along, out * out.dot(self.at(a, h, 1.) - p).signum()]
    }

    /// The angles the skin runs over.
    fn span(&self) -> (f32, f32) {
        if self.spec.half_length.is_some() {
            (-PI * 0.75, PI * 0.75)
        } else {
            (0., TAU)
        }
    }
}

/// `carved`: how deep in a dungeon's air a point of the shell's own space is.
pub fn build(spec: &ShellSpec, seed: u32, carved: Carved) -> EngineResult<Skin> {
    let face = Face { spec, carved };
    let mut s = Skin {
        stone: Mesh::new(),
        glow: Mesh::new(),
    };
    let mut rng = Rng::new(seed as u64);
    ashlar(&face, &mut s.stone)?;
    let (from, to) = face.span();
    let bay = (to - from) / BAYS as f32;
    let storeys = |a: f32| ((face.end(a) - face.start()) / STOREY_M) as usize + 1;
    for i in 0..BAYS {
        let a = from + bay * i as f32;
        for k in 0..storeys(a) {
            let h = face.start() + STOREY_M * k as f32;
            let top = (h + STOREY_M).min(face.end(a) - 0.3);
            if top > h + 2. {
                face.pillar(
                    &mut s.stone,
                    face.at(a, h, 0.15),
                    face.at(a, top, 0.15),
                    0.72,
                )?;
                for (q, w) in [(h + 1., 0.95), (top - 1.1, 0.95)] {
                    let [x, y, z] = face.axes(a, q);
                    face.lay(
                        &mut s.stone,
                        face.at(a, q, 0.2),
                        [x, y, z],
                        Vec3::new(w, 0.45, w),
                    )?;
                }
            }
            course(&face, &mut s.stone, a, bay, h)?;
            window(&face, &mut s, a + bay * 0.5, h + 5.2, &mut rng)?;
        }
    }
    if spec.half_length.is_some() {
        torn_end(&face, &mut s.stone, &mut rng)?;
        torn_floor(&face, &mut s.stone, &mut rng)?;
    } else {
        glass_rim(&face, &mut s.glow)?;
    }
    cracks(&face, &mut s.glow, &mut rng)?;
    s.glow.set_surface_material(SurfaceMaterial {
        roughness: 0.25,
        emission: spec.glow,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(s)
}

/// The wall itself, a storey's height in four rows.
fn ashlar(face: &Face, m: &mut Mesh) -> EngineResult<()> {
    const ROW_M: f32 = 4.;
    let (from, to) = face.span();
    let n = BAYS * FLATS;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| from + (to - from) * k as f32 / n as f32);
        let mut h = face.start();
        while h < face.end(a).max(face.end(b)) {
            let up = h + ROW_M;
            let [a0, a1] = [h, up].map(|h| face.at(a, h.min(face.end(a)), 0.));
            let [b0, b1] = [h, up].map(|h| face.at(b, h.min(face.end(b)), 0.));
            // Standing, `a` to `b` runs to the right; lying, to the left.
            let q = if face.spec.half_length.is_some() {
                [b0, a0, a1, b1]
            } else {
                [a0, b0, b1, a1]
            };
            face.quad(m, q, marble)?;
            h = up;
        }
    }
    Ok(())
}

/// A moulded course over one bay at `h`, on a row of corbels.
fn course(face: &Face, m: &mut Mesh, a: f32, bay: f32, h: f32) -> EngineResult<()> {
    const CORBELS: usize = 7;
    for k in 0..FLATS {
        let q = a + bay * (k as f32 + 0.5) / FLATS as f32;
        if h > face.end(q) - 1.5 {
            continue;
        }
        let half = face
            .at(q - bay * 0.5 / FLATS as f32, h, 0.)
            .distance(face.at(q + bay * 0.5 / FLATS as f32, h, 0.))
            * 0.5;
        let axes = face.axes(q, h);
        // Neighbours lap on the curve: every other one is a hair thicker.
        let hair = if k % 2 == 1 { 0.008 } else { 0. };
        for (up, out, [w, tall, deep]) in [
            (0., 0.4, [0.06, 0.34, 0.62]),
            (0.55, 0.2, [0.03, 0.22, 0.4]),
        ] {
            face.lay(
                m,
                face.at(q, h + up, out),
                axes,
                Vec3::new(half + w, tall + hair, deep + hair),
            )?;
        }
    }
    for k in 0..CORBELS {
        let q = a + bay * (k as f32 + 0.5) / CORBELS as f32;
        if h < face.end(q) - 1.5 {
            face.lay(
                m,
                face.at(q, h - 0.7, 0.3),
                face.axes(q, h),
                Vec3::new(0.26, 0.42, 0.42),
            )?;
        }
    }
    Ok(())
}

/// A pointed window, its frame and sill, with light in it or none.
fn window(face: &Face, s: &mut Skin, a: f32, h: f32, rng: &mut Rng) -> EngineResult<()> {
    const ROWS: usize = 8;
    let (half, tall) = (1.15, 6.);
    let lit = rng.f32();
    let bright = rng.range([0.35, 1.]);
    if h + tall + 2. > face.end(a) || h < face.start() + 3. {
        return Ok(());
    }
    let [across, along, out] = face.axes(a, h);
    let foot = face.at(a, h, 0.);
    // The skin leans back over the window's height.
    let up = (face.at(a, h + tall, 0.) - foot) / tall;
    let spot = |u: f32, v: f32, off: f32| {
        let wide = half * (1. - ((v - 0.66).max(0.) / 0.34).powi(2));
        foot + across * u * wide + up * v * tall + out * off
    };
    let turned = across.cross(along).dot(out) < 0.;
    let tone = |v: f32| match lit {
        x if x < 0.5 => rgb(22, 13, 10).lerp(rgb(236, 142, 66), (1.1 - v) * bright),
        x if x < 0.78 => rgb(16, 10, 34).lerp(rgb(132, 84, 226), (1. - v * 0.6) * bright),
        _ => rgb(8, 8, 13),
    };
    for j in 0..ROWS {
        let [v0, v1] = [j, j + 1].map(|k| k as f32 / ROWS as f32);
        let mut q = [
            spot(-1., v0, 0.07),
            spot(1., v0, 0.07),
            spot(1., v1, 0.07),
            spot(-1., v1, 0.07),
        ];
        if turned {
            q.reverse();
        }
        face.quad(&mut s.glow, q, |p| tone((p - foot).dot(up) / tall))?;
        for u in [-1., 1.] {
            let (p, q) = (spot(u * 1.18, v0, 0.2), spot(u * 1.18, v1, 0.2));
            face.pillar(&mut s.stone, p, q, 0.3)?;
        }
    }
    face.pillar(&mut s.stone, spot(0., 0., 0.12), spot(0., 1., 0.12), 0.09)?;
    for v in [0.22, 0.44, 0.66] {
        face.pillar(&mut s.stone, spot(-1., v, 0.12), spot(1., v, 0.12), 0.07)?;
    }
    face.lay(
        &mut s.stone,
        foot - along * 0.3 + out * 0.3,
        [across, along, out],
        Vec3::new(half + 0.75, 0.24, 0.5),
    )
}

/// Where the stroke went through: a band of glass along the cut's rim and
/// a little way down the wall.
fn glass_rim(face: &Face, m: &mut Mesh) -> EngineResult<()> {
    const IN_M: f32 = 2.8;
    let n = BAYS * FLATS;
    for i in 0..n {
        let edge = [i, i + 1].map(|k| {
            let a = TAU * k as f32 / n as f32;
            let top = face.at(a, face.end(a), 0.14);
            let inner = Vec3::new(a.sin(), 0., a.cos()) * (face.spec.radius - IN_M);
            // The band's lower edge is where the glass ran.
            let run = 1.2 + 2.2 * (fbm2(17, k as f32 % n as f32 * 0.41, 0., 3) + 0.5).clamp(0., 1.);
            let low = face.at(a, face.end(a) - run, 0.14);
            [
                low,
                top + Vec3::Y * 0.05,
                Vec3::new(inner.x, face.crest(inner.x, inner.z) + 0.3, inner.z),
            ]
        });
        let [a, b] = edge;
        for k in 0..2 {
            face.quad(m, [a[k], b[k], b[k + 1], a[k + 1]], glass)?;
        }
    }
    Ok(())
}

/// Thin glowing cracks that run from the stroke into the wall.
fn cracks(face: &Face, m: &mut Mesh, rng: &mut Rng) -> EngineResult<()> {
    let (from, to) = face.span();
    for _ in 0..9 {
        let mut a = rng.range([from * 0.6, to * if from < 0. { 0.6 } else { 1. }]);
        let mut h = face.end(a);
        let mut wide = rng.range([0.14, 0.24]);
        for _ in 0..rng.range([8., 18.]) as usize {
            let (b, g) = (a + rng.range([-0.035, 0.035]), h - rng.range([0.8, 2.]));
            if g < face.start() {
                break;
            }
            let [across, along, out] = face.axes(a, g);
            let (p, q) = (face.at(a, h, 0.05), face.at(b, g, 0.05));
            let w = (q - p).cross(out).normalize() * wide;
            let turned = across.cross(along).dot(out) < 0.;
            let mut strip = [p - w, p + w, q + w * 0.8, q - w * 0.8];
            if (strip[1] - strip[0]).cross(strip[2] - strip[0]).dot(out) < 0. {
                strip.reverse();
            }
            debug_assert!(!turned || face.spec.half_length.is_some());
            face.quad(m, strip, |_| rgb(182, 140, 255))?;
            (a, h, wide) = (b, g, wide * 0.8);
        }
    }
    Ok(())
}

/// The lying tower's near end, torn open: broken wall ends round the hole,
/// no two as long.
fn torn_end(face: &Face, m: &mut Mesh, rng: &mut Rng) -> EngineResult<()> {
    const STONES: usize = 44;
    let b = face.end(0.);
    for i in 0..STONES {
        let a = -PI * 0.56 + PI * 1.12 * i as f32 / (STONES - 1) as f32;
        for (ring, inward) in [(0, 0.9), (1, 2.5), (2, 4.1)] {
            let long = rng.range([0.7, 3.4 - ring as f32 * 0.8]);
            let [across, along, out] = face.axes(a, b);
            let half = Vec3::new(
                // Nor as wide as the one behind it: their sides would be one plane.
                (0.85 + 0.021 * ((i * 7 + ring * 5) % 12) as f32) * (1. - inward * 0.035),
                // Neighbours lap: no two next to each other are as deep or as thick.
                long * 0.5 + 0.4 + 0.012 * ((i + 2 * ring) % 4) as f32,
                0.86 + 0.012 * (i % 2) as f32,
            );
            face.lay(
                m,
                face.at(a, b + long * 0.5 - 0.4, -inward),
                [across, along, out],
                half,
            )?;
        }
    }
    Ok(())
}

/// The storey that tore open, across a lying shell's end: broken rings of
/// stones on ribs that meet in the middle, and the way in through them.
fn torn_floor(face: &Face, m: &mut Mesh, rng: &mut Rng) -> EngineResult<()> {
    const RING_M: f32 = 1.75;
    const RIBS: usize = 10;
    let spec = face.spec;
    let mid = Vec3::Y * (spec.crest - spec.radius);
    // The rock behind leans back as it rises, and scree lies against its foot.
    let at = |p: Vec3, proud: f32| {
        let p = mid + p;
        p.with_z(face.end(0.) + (spec.crest - p.y) * (spec.batter + 0.17) + proud)
    };
    let open = |p: Vec3, room: f32| {
        spec.mouth
            .is_none_or(|[x, y, r]| (p.x - x).hypot(p.y - y) > r + room)
    };
    let edge = spec.radius - 4.6;
    for ring in 0..(edge / RING_M) as usize {
        let r = edge - RING_M * (ring as f32 + 0.5);
        let n = (TAU * r / 2.3).ceil().max(5.) as usize;
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5 * (ring % 2) as f32) / n as f32;
            let out = Vec3::new(a.sin(), a.cos(), 0.);
            // It broke in steps: whole runs of stones stand out or lie deep.
            let p = at(out * r, 0.);
            let step = (fbm2(911, p.x * 0.16, p.y * 0.16, 3) * 2.4).clamp(-0.7, 1.);
            let proud = 0.35 + step + rng.range([-0.25, 0.3]);
            if p.y < spec.foot || !open(p, 0.9) || rng.range([0., 1.]) < 0.06 {
                continue;
            }
            let tilt = rng.range([-0.05, 0.05]);
            let across = Vec3::new(out.y, -out.x, tilt).normalize();
            let half = Vec3::new(PI * r / n as f32 - 0.04, RING_M * 0.5 - 0.04, 2.6);
            face.lay(
                m,
                at(out * r, proud - 2.2),
                [across, out, across.cross(out)],
                half,
            )?;
        }
    }
    for i in 0..RIBS {
        let a = TAU * (i as f32 + 0.5) / RIBS as f32;
        let out = Vec3::new(a.sin(), a.cos(), 0.);
        let across = Vec3::new(out.y, -out.x, 0.);
        let whole = rng.range([0.35, 0.95]);
        for k in 0..12 {
            let r = edge - 0.8 - k as f32 * 1.42;
            let p = at(out * r, 0.);
            if r < edge * (1. - whole) || p.y < spec.foot || !open(p, 1.2) {
                break;
            }
            let half = Vec3::new(rng.range([0.5, 0.6]), 0.69, 1.1);
            face.lay(m, at(out * r, 1.25), [across, out, Vec3::Z], half)?;
        }
    }
    let Some([x, y, r]) = spec.mouth else {
        return Ok(());
    };
    const STONES: usize = 22;
    for i in 0..STONES {
        let a = TAU * i as f32 / STONES as f32;
        let out = Vec3::new(a.sin(), a.cos(), 0.);
        let p = Vec3::new(x, y, 0.) - mid + out * (r + 0.5);
        let half = Vec3::new(PI * r / STONES as f32, rng.range([0.8, 1.15]), 1.2);
        let proud = rng.range([0.9, 1.5]);
        face.lay(
            m,
            at(p, proud),
            [Vec3::new(out.y, -out.x, 0.), out, Vec3::Z],
            half,
        )?;
    }
    Ok(())
}

/// What stops walkers at the foot of the skin at `place`, cut up so that the
/// ways through it stay open.
pub fn solids(spec: &ShellSpec, place: &Place, carved: Carved) -> Vec<Solid> {
    let face = Face { spec, carved };
    let world = |p| place.to_matrix().transform_point3(p);
    let mut out = vec![];
    let mut wall = |mid: Vec3, half: Vec3, yaw: f32| {
        let turn = Quat::from_rotation_y(yaw.to_radians());
        let clear = (0..9).all(|i| {
            let [u, v] = [i % 3, i / 3].map(|k| k as f32 - 1.);
            let long = if half.x > half.z {
                Vec3::X * half.x
            } else {
                Vec3::Z * half.z
            };
            face.shut(&[mid + turn * long * u + Vec3::Y * half.y * v])
        });
        if clear {
            out.push(Solid::cuboid(world(mid), half, place.yaw_degrees + yaw));
        }
    };
    const TALL_M: f32 = 4.;
    if let Some(b) = spec.half_length {
        let low = spec.crest - spec.radius - 20.;
        let n = (b * 2. / TALL_M).ceil();
        for i in 0..n as usize {
            let z = -b + (i as f32 + 0.5) * b * 2. / n;
            for (s, k) in [-1., 1.]
                .into_iter()
                .flat_map(|s| (0..6).map(move |k| (s, k)))
            {
                let mid = Vec3::new(s * spec.radius, low + (k as f32 + 0.5) * TALL_M, z);
                wall(mid, Vec3::new(OFF_M + 0.1, TALL_M * 0.5, b / n), 0.);
            }
        }
        return out;
    }
    const SIDES: usize = 48;
    for i in 0..SIDES {
        let a = TAU * i as f32 / SIDES as f32;
        let p = face.at(a, spec.foot, -0.4);
        for k in 0..7 {
            let mid = p.with_y(spec.foot + (k as f32 + 0.5) * TALL_M);
            let half = Vec3::new(p.x.hypot(p.z) * PI / SIDES as f32, TALL_M * 0.5, 0.5);
            wall(mid, half, a.to_degrees());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(half_length: Option<f32>) -> ShellSpec {
        ShellSpec {
            radius: 20.,
            crest: 60.,
            lean: [0., if half_length.is_some() { 0. } else { -0.5 }],
            batter: 0.05,
            foot: 20.,
            half_length,
            mouth: half_length.map(|_| [0., 38., 6.]),
            glow: 1.,
        }
    }

    #[test]
    #[ignore = "slow: it lays both real towers and looks through all their faces"]
    fn no_face_of_a_shell_flickers() {
        use solvane_areas::monuments::{MonumentsFile, Shape};
        let path = crate::game_root().join("../data/world/veridia/monuments.json");
        let file: MonumentsFile =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut causes = 0;
        for m in &file.monuments {
            for (i, p) in m.pieces.iter().enumerate() {
                let Shape::Shell(spec) = &p.shape else {
                    continue;
                };
                crate::flicker::notes();
                let skin = build(spec, m.seed + i as u32, &|_| -9.).unwrap();
                crate::flicker::placed(Place::default());
                let mut check = engine::zfight::ZFightCheck::new();
                check.add("stone", &skin.stone, Place::default());
                check.add("glow", &skin.glow, Place::default());
                let notes = crate::flicker::notes();
                let found =
                    crate::flicker::Flickers::new(&check, &notes, Vec3::ZERO, "glow", |_| false);
                causes += found.print(&format!("{} {i}", m.place), (60, 0.9));
            }
        }
        assert_eq!(
            causes, 0,
            "causes of faces that fight over the same place (printed above)"
        );
    }

    #[test]
    #[ignore = "slow: 324 ms, it lays two whole towers twice"]
    fn a_shell_stands_off_its_rock_and_ends_at_the_cut() {
        for half in [None, Some(30.)] {
            let s = spec(half);
            let skin = build(&s, 5, &|_| -9.).unwrap();
            // A hall through the wall takes its stones out, and what stops walkers.
            let hall = |p: Vec3| 5. - (p - Vec3::new(20.5, 34., 0.)).length();
            let cut = build(&s, 5, &hall).unwrap();
            assert!(cut.stone.face_count() < skin.stone.face_count());
            let stops = |c: Carved| solids(&s, &Place::default(), c).len();
            let (whole, less) = (stops(&|_| -9.), stops(&hall));
            assert!(less < whole && less * 10 > whole * 8, "{less} of {whole}");
            let (lo, hi) = skin.stone.bounds().unwrap();
            assert!(hi.x > 20.5 && lo.x < -20.5);
            // Nothing over the slant's high side or the lying tower's back.
            assert!(hi.y < if half.is_some() { 63. } else { 72. }, "{hi}");
            assert!(skin.glow.face_count() > 100);
        }
        let face = Face {
            spec: &spec(None),
            carved: &|_| -9.,
        };
        assert!((face.end(0.) - 50.25).abs() < 0.01 && (face.end(PI) - 70.25).abs() < 0.01);
    }
}
