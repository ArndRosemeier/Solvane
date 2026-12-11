//! A quick look into a dungeon's carved rock without Engine:
//! `warren_view <id> <eye x,y,z> <look x,y,z> <out.ppm> [width height]`.
//!
//! The warren's `open` is sampled on a 1 m grid round the eye (Engine's
//! voxel size) and read back trilinearly, so the walls come out about as
//! smooth as Engine's voxel ground draws them; then rays march through it,
//! lit by a lamp at the eye and the warren's own torches and braziers. For
//! judging the shape of the rock while carving, not the final look.
use solvane_areas::dungeon::{LightKind, Warren};
use std::io::Write;
use std::path::PathBuf;

const REACH_M: f32 = 70.0;
const STEP_M: f32 = 1.0;

struct Grid {
    o: [f32; 3],
    n: [usize; 3],
    v: Vec<f32>,
}

impl Grid {
    fn new(w: &Warren, eye: [f32; 3]) -> Grid {
        let o = [eye[0] - REACH_M, eye[1] - REACH_M * 0.5, eye[2] - REACH_M];
        let n = [
            (2.0 * REACH_M / STEP_M) as usize + 1,
            (REACH_M / STEP_M) as usize + 1,
            (2.0 * REACH_M / STEP_M) as usize + 1,
        ];
        let mut v = vec![0.0; n[0] * n[1] * n[2]];
        for j in 0..n[1] {
            for k in 0..n[2] {
                for i in 0..n[0] {
                    let p = [
                        o[0] + i as f32 * STEP_M,
                        o[1] + j as f32 * STEP_M,
                        o[2] + k as f32 * STEP_M,
                    ];
                    v[(j * n[2] + k) * n[0] + i] = w.open(p);
                }
            }
        }
        Grid { o, n, v }
    }

    fn at(&self, p: [f32; 3]) -> f32 {
        let f = [
            (p[0] - self.o[0]) / STEP_M,
            (p[1] - self.o[1]) / STEP_M,
            (p[2] - self.o[2]) / STEP_M,
        ];
        let i = [f[0].floor(), f[1].floor(), f[2].floor()];
        if (0..3).any(|k| i[k] < 0.0 || i[k] as usize + 1 >= self.n[k]) {
            return -10.0;
        }
        let (ix, iy, iz) = (i[0] as usize, i[1] as usize, i[2] as usize);
        let (u, v, w) = (f[0] - i[0], f[1] - i[1], f[2] - i[2]);
        let g = |a: usize, b: usize, c: usize| {
            self.v[((iy + b) * self.n[2] + iz + c) * self.n[0] + ix + a]
        };
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        l(
            l(
                l(g(0, 0, 0), g(1, 0, 0), u),
                l(g(0, 1, 0), g(1, 1, 0), u),
                v,
            ),
            l(
                l(g(0, 0, 1), g(1, 0, 1), u),
                l(g(0, 1, 1), g(1, 1, 1), u),
                v,
            ),
            w,
        )
    }
}

fn parse3(s: &str) -> [f32; 3] {
    let v: Vec<f32> = s.split(',').map(|x| x.parse().unwrap()).collect();
    [v[0], v[1], v[2]]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let w = Warren::load(&data.join("dungeons"), &a[0]).expect("warren");
    let (eye, look) = (parse3(&a[1]), parse3(&a[2]));
    let (wd, ht): (usize, usize) = if a.len() > 5 {
        (a[4].parse().unwrap(), a[5].parse().unwrap())
    } else {
        (640, 360)
    };
    let g = Grid::new(&w, eye);
    let lights: Vec<([f32; 3], f32)> = w
        .light_spots()
        .into_iter()
        .map(|s| match s.kind {
            LightKind::Torch => (s.at, 7.0),
            LightKind::Brazier => ([s.at[0], s.at[1] + 1.2, s.at[2]], 8.0 * s.size),
            LightKind::Fire => ([s.at[0], s.at[1] + 0.8, s.at[2]], 10.0),
        })
        .filter(|(p, _)| dot(sub(*p, eye), sub(*p, eye)).sqrt() < REACH_M)
        .collect();
    let fwd = norm(sub(look, eye));
    let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
    let up = cross(right, fwd);
    let tan = (70.0f32.to_radians() * 0.5).tan();
    let mut img = vec![0u8; wd * ht * 3];
    for y in 0..ht {
        for x in 0..wd {
            let sx = (2.0 * (x as f32 + 0.5) / wd as f32 - 1.0) * tan * wd as f32 / ht as f32;
            let sy = (1.0 - 2.0 * (y as f32 + 0.5) / ht as f32) * tan;
            let d = norm([
                fwd[0] + right[0] * sx + up[0] * sy,
                fwd[1] + right[1] * sx + up[1] * sy,
                fwd[2] + right[2] * sx + up[2] * sy,
            ]);
            let mut t = 0.3;
            let mut hit = None;
            while t < REACH_M * 0.95 {
                let p = [eye[0] + d[0] * t, eye[1] + d[1] * t, eye[2] + d[2] * t];
                let o = g.at(p);
                if o <= 0.0 {
                    hit = Some(p);
                    break;
                }
                t += (o * 0.5).clamp(0.05, 1.0);
            }
            let c = match hit {
                None => [0.55, 0.62, 0.7],
                Some(p) => {
                    let e = 0.25;
                    let n = norm([
                        g.at([p[0] - e, p[1], p[2]]) - g.at([p[0] + e, p[1], p[2]]),
                        g.at([p[0], p[1] - e, p[2]]) - g.at([p[0], p[1] + e, p[2]]),
                        g.at([p[0], p[1], p[2] - e]) - g.at([p[0], p[1], p[2] + e]),
                    ]);
                    // Limestone: a little warmer and darker bed by bed.
                    let bed = ((p[1] * 0.45).floor() * 12.9898).sin().abs();
                    let albedo = [0.62 - 0.08 * bed, 0.58 - 0.08 * bed, 0.52 - 0.06 * bed];
                    // A lamp at the eye, the warren's fires, a little fill.
                    let mut l = [0.14f32, 0.15, 0.17];
                    let to_eye = sub(eye, p);
                    let de = dot(to_eye, to_eye).sqrt();
                    let ke = dot(n, norm(to_eye)).max(0.0) * 1.4 / (1.0 + (de / 14.0).powi(2));
                    for k in 0..3 {
                        l[k] += ke * [0.55, 0.55, 0.6][k];
                    }
                    for (lp, reach) in &lights {
                        let v = sub(*lp, p);
                        let dl = dot(v, v).sqrt();
                        if dl > *reach * 2.0 {
                            continue;
                        }
                        let fall = (1.0 - dl / (*reach * 2.0)).max(0.0).powi(2);
                        let k = dot(n, norm(v)).max(0.0) * fall * 1.6;
                        for (c, warm) in l.iter_mut().zip([1.0, 0.62, 0.3]) {
                            *c += k * warm;
                        }
                    }
                    let fog = (-t / 90.0).exp();
                    [
                        (albedo[0] * l[0]) * fog,
                        (albedo[1] * l[1]) * fog,
                        (albedo[2] * l[2]) * fog,
                    ]
                }
            };
            let o = (y * wd + x) * 3;
            for k in 0..3 {
                img[o + k] = (c[k].max(0.0).powf(1.0 / 2.2) * 255.0).min(255.0) as u8;
            }
        }
    }
    let mut f = std::fs::File::create(&a[3]).unwrap();
    write!(f, "P6\n{wd} {ht}\n255\n").unwrap();
    f.write_all(&img).unwrap();
}
