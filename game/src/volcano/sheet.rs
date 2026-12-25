//! The lava as it lies on the land: a sheet down each flow, in pieces, and
//! the crater's lake. Made on a worker from the flows the land was shaped by.
use engine::prelude::*;
use solvane_areas::continent::volcano::{Flow, FlowPoint, Volcano};
use solvane_base::flat;
use std::f32::consts::TAU;

/// Points of a flow in one piece (four metres apart).
const PIECE: usize = 14;
/// Columns across a flow, and how far past its edge the sheet goes on
/// under the bank.
const ACROSS: usize = 8;
const UNDER: f32 = 1.3;

/// A mesh round `at`.
pub struct Sheet {
    pub mesh: PreparedMesh,
    pub at: Vec3,
}

pub fn prepare(v: &Volcano) -> EngineResult<Vec<Sheet>> {
    let mut out = vec![lake(v)?];
    for f in &v.flows {
        out.extend(flow(f)?);
    }
    Ok(out)
}

/// A point of the sheet: metres across and down the flow, how hot it is,
/// how near the bank, how fast it runs (as `lava.wgsl` reads them).
pub(crate) fn put(
    m: &mut Mesh,
    at: Vec3,
    uv: Vec2,
    [heat, bank, fast]: [f32; 3],
) -> EngineResult<PointId> {
    let id = m.add_point(at)?;
    m.set_point_uv(id, uv.to_array())?;
    let [r, g, b] = [heat, bank, fast / 8.0].map(|v| v.clamp(0.0, 1.0));
    m.set_point_color(id, Color::rgb01(r, g, b)?)?;
    Ok(id)
}

/// Metres a second at a point: fast where it is steep and narrow.
fn speed(a: &FlowPoint, b: &FlowPoint) -> f32 {
    let fall = (a.y - b.y).max(0.0) / flat::dist(a.at, b.at).max(0.1);
    (0.25 + 5.5 * fall) * (7.0 / a.half_m).clamp(0.35, 1.2) * (0.3 + 0.7 * a.heat)
}

fn flow(f: &Flow) -> EngineResult<Vec<Sheet>> {
    // One more row, past the end, under its front.
    let mut points = f.points.clone();
    let n = points.len();
    let (a, b) = (points[n - 2], points[n - 1]);
    let on = Vec2::from(b.at)
        + (Vec2::from(b.at) - Vec2::from(a.at)).normalize_or_zero() * b.half_m * UNDER;
    points.push(FlowPoint {
        at: on.to_array(),
        y: b.y - 0.5,
        half_m: b.half_m * 0.75,
        heat: b.heat,
    });
    let last = points.len() - 1;
    let row = |i: usize| {
        let (p, q) = (&points[i.max(1) - 1], &points[(i + 1).min(last)]);
        let along = (Vec2::from(q.at) - Vec2::from(p.at)).normalize_or(Vec2::Y);
        (along, speed(p, q))
    };
    let mut down = vec![0.0];
    for w in points.windows(2) {
        down.push(down[down.len() - 1] + flat::dist(w[0].at, w[1].at));
    }
    let mut out = vec![];
    for from in (0..last).step_by(PIECE) {
        let to = (from + PIECE).min(last);
        let mid = &points[(from + to) / 2];
        let at = Vec3::new(mid.at[0], mid.y, mid.at[1]);
        let mut m = Mesh::new();
        let mut rows = vec![];
        for i in from..=to {
            let p = &points[i];
            let (along, fast) = row(i);
            let right = Vec2::new(along.y, -along.x);
            let ids = (0..=ACROSS)
                .map(|k| {
                    let c = (k as f32 / ACROSS as f32 * 2.0 - 1.0) * UNDER;
                    let xz = Vec2::from(p.at) + right * c * p.half_m;
                    let bank = c.abs().min(1.0);
                    let y = p.y + 0.12 * (1.0 - bank * bank) - 0.25 * (c.abs() - 1.0).max(0.0);
                    // It drags along its banks.
                    let fast = fast * (1.0 - 0.8 * bank * bank);
                    put(
                        &mut m,
                        Vec3::new(xz.x, y, xz.y) - at,
                        Vec2::new(c * p.half_m, down[i]),
                        [p.heat, bank, fast],
                    )
                })
                .collect::<EngineResult<Vec<_>>>()?;
            rows.push(ids);
        }
        quads(&mut m, &rows)?;
        out.push(Sheet {
            mesh: m.prepare(),
            at,
        });
    }
    Ok(out)
}

pub(crate) fn quads(m: &mut Mesh, rows: &[Vec<PointId>]) -> EngineResult<()> {
    for w in rows.windows(2) {
        for k in 0..w[0].len() - 1 {
            m.add_quad(w[0][k], w[1][k], w[1][k + 1], w[0][k + 1])?;
        }
    }
    Ok(())
}

/// A stream of melt that falls through the air, as a closed tube.
pub(crate) struct Stream<'a> {
    pub from: Vec3,
    pub to: Vec3,
    /// Half of how wide it goes over the lip.
    pub wide: f32,
    /// How far behind the lip it begins, nearest last.
    pub behind: &'a [f32],
}

impl Stream<'_> {
    /// `ragged` gives how much of its width it has at each step down.
    pub fn draw(&self, m: &mut Mesh, mut ragged: impl FnMut() -> f32) -> EngineResult<()> {
        const ROUND: usize = 10;
        let Stream {
            from,
            to,
            wide,
            behind,
        } = *self;
        let level = (to - from).with_y(0.0);
        let out = level.normalize_or(Vec3::Z);
        let side = Vec3::Y.cross(out);
        let drop = from.y - to.y + 0.25;
        let steps = ((drop / 0.8) as usize).max(16);
        // Down the trough behind the lip, over it, and in a bow to the foot.
        let mut line: Vec<Vec3> = behind
            .iter()
            .map(|t| from - out * *t + Vec3::Y * *t * 0.06)
            .collect();
        line.extend((0..=steps).map(|i| {
            let t = i as f32 / steps as f32;
            from + level * t - Vec3::Y * drop * t * t
        }));
        let mut run = 0.0;
        let mut tube = vec![];
        for (i, p) in line.iter().enumerate() {
            let on = line[(i + 1).min(line.len() - 1)] - line[i.max(1) - 1];
            let up = side.cross(on.normalize_or(out)).normalize_or(Vec3::Y);
            let fallen = (from.y - p.y).max(0.0);
            run += if i > 0 { p.distance(line[i - 1]) } else { 0.0 };
            // It draws together as it falls, and breaks a little.
            let a = wide * (1.0 - 0.4 * (fallen / 4.0).min(1.0)) * ragged();
            let b = a * 0.34;
            let ids = (0..=ROUND)
                .map(|k| {
                    let (sin, cos) = (std::f32::consts::TAU * k as f32 / ROUND as f32).sin_cos();
                    let at = *p + side * cos * a + up * sin * b;
                    put(
                        m,
                        at,
                        Vec2::new(cos * a, run),
                        [1.0, cos.abs().powi(3) * 0.35, 1.2 + fallen],
                    )
                })
                .collect::<EngineResult<Vec<_>>>()?;
            tube.push(ids);
        }
        quads(m, &tube)
    }
}

/// The lake, a round sheet that goes on under its shore.
fn lake(v: &Volcano) -> EngineResult<Sheet> {
    let s = &v.spec;
    let mid = Vec3::new(s.at[0], s.lake.y_m, s.at[1]);
    const ROUND: usize = 40;
    const RINGS: usize = 9;
    let reach = s.lake.radius_m * 1.28;
    let mut m = Mesh::new();
    let mut rows = vec![];
    for j in 0..=RINGS {
        let r = reach * (j as f32 / RINGS as f32).max(0.004);
        let ids = (0..=ROUND)
            .map(|i| {
                let (sin, cos) = (TAU * i as f32 / ROUND as f32).sin_cos();
                let d = Vec2::new(sin, cos);
                let p = d * r;
                let shore = (r / s.lake.radius_m).min(1.0);
                put(
                    &mut m,
                    Vec3::new(p.x, 0.0, p.y),
                    p,
                    [1.0 - 0.25 * shore, shore.powi(4) * 0.8, 0.0],
                )
            })
            .collect::<EngineResult<Vec<_>>>()?;
        rows.push(ids);
    }
    quads(&mut m, &rows)?;
    Ok(Sheet {
        mesh: m.prepare(),
        at: mid,
    })
}
