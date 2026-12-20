//! Twin oak flights frame the book recess. The broken crown admits rain
//! directly over the bell. All coordinates are local to the Keep.
use super::hall::{brass, oak, Dress, Lancet};
use super::*;
use crate::towns::landmarks::span;
use std::f32::consts::TAU;

mod relics;

const AISLE: f32 = 0.04;
const TOP: f32 = 4.54;
const EDGE: f32 = 55.;
const RUN: f32 = 10.;
const HEIGHT: f32 = 18.5;
pub(in crate::dungeon::keep) const MOUTH: Vec3 = Vec3::new(0., 9., 54.);
pub(in crate::dungeon::keep) const TOLL: u8 = crate::glow::KEEP_TOLL;

fn stairs() -> [crypt::Flight; 2] {
    [-7.5, 7.5].map(|x| crypt::Flight {
        foot: Vec3::new(x, AISLE, EDGE - RUN),
        width: 3.6,
        rise: TOP - AISLE,
    })
}

pub(in crate::dungeon::keep) fn floor(p: Vec3) -> Option<f32> {
    if p.x.abs() > 10. || !(41. ..=64.).contains(&p.z) {
        return None;
    }
    if p.z >= EDGE {
        return Some(TOP);
    }
    stairs()
        .into_iter()
        .find_map(|f| f.height_for_run(p, RUN))
        .or(Some(AISLE))
}

const WEST: f32 = -3.;
const EAST: f32 = 3.;
const FRONT: f32 = 51.;
const BACK: f32 = 57.;
pub(in crate::dungeon::keep) const BREACH: [Vec3; 4] = [
    Vec3::new(WEST, HEIGHT, FRONT),
    Vec3::new(EAST, HEIGHT, FRONT),
    Vec3::new(EAST, HEIGHT, BACK),
    Vec3::new(WEST, HEIGHT, BACK),
];

fn lights() -> impl Iterator<Item = (Lancet, f32)> {
    [-10.5_f32, 10.5]
        .into_iter()
        .flat_map(|x| {
            [45., 53., 61.].map(move |z| {
                (
                    Lancet {
                        sill: Vec3::new(x, 6.5, z),
                        across: Vec3::Z * x.signum(),
                        span: 5.,
                        spring: 7.25,
                        rise: 3.95,
                    },
                    8.,
                )
            })
        })
        .chain([-6.6, 0., 6.6].map(|x| {
            (
                Lancet {
                    sill: Vec3::new(x, 8.75, 64.5),
                    across: -Vec3::X,
                    span: 4.7,
                    spring: 5.,
                    rise: 3.95,
                },
                if x == 0. { 6.4 } else { 6.8 },
            )
        }))
}

pub(in crate::dungeon::keep) fn windows() -> impl Iterator<Item = [Vec3; 4]> {
    lights().map(|(w, _)| w.window())
}

impl Builder {
    pub(super) fn library(&mut self) -> EngineResult<()> {
        let mut d = Dress::default();
        self.belfry(&mut d)?;
        self.reading_room(&mut d)?;
        d.relics()?;
        d.finish(&mut self.library_detail, TOLL)
    }

    fn belfry(&mut self, d: &mut Dress) -> EngineResult<()> {
        self.wall([0., -5., 53.], [22., 5. + AISLE, 24.])?;
        self.wall([0., 10.5, 40.5], [22., HEIGHT - 10.5, 1.])?;
        self.wall([0., AISLE, 64.5], [20., 8.75 - AISLE, 1.])?;
        for x in [-10.5, 10.5] {
            self.wall([x, AISLE, 53.], [1., 6.5 - AISLE, 24.])?;
            for z in [41.65, 49., 57., 64.3] {
                let corner = z < 42. || z > 63.;
                let cap = if corner { 20.7 } else { 19.3 };
                self.wall([x, AISLE, z], [1.68, cap - AISLE, 1.36])?;
                for y in [6., 13.45, cap - 0.42] {
                    self.wall([x, y, z], [1.92, 0.42, 1.7])?;
                }
                self.spire(Vec3::new(x, cap, z), 1.16, if corner { 5.4 } else { 2.9 })?;
            }
        }
        for (w, width) in lights() {
            self.set(
                Architecture::pointed(
                    Vec3::new(width, HEIGHT - w.sill.y, 1.),
                    w.span,
                    w.spring,
                    w.rise,
                    &self.cut,
                    self.seed,
                )?,
                w.sill,
                if w.across.z == 0. { 0. } else { 90. },
                false,
            )?;
            d.tracery(w)?;
            d.broken_glass(w)?;
        }
        for (l, r, a, b) in [
            (-11., 11., 40., FRONT),
            (-11., 11., BACK, 65.),
            (-11., WEST, FRONT, BACK),
            (EAST, 11., FRONT, BACK),
        ] {
            self.wall([(l + r) * 0.5, HEIGHT, (a + b) * 0.5], [r - l, 0.62, b - a])?;
        }
        for i in -4..=4 {
            for z in [40.5, 64.5] {
                self.wall([i as f32 * 2., HEIGHT + 0.62, z], [1., 0.93, 1.])?;
            }
        }
        for (z, y) in [(50., AISLE), (59., TOP)] {
            for x in [-4., 4.] {
                self.wall([x, y, z], [1.14, HEIGHT - y, 1.14])?;
                for h in [y, y + 0.37, 12.85, 13.3] {
                    self.wall([x, h, z], [1.52, 0.33, 1.52])?;
                }
                let ledge = Vec3::new(x, y + 1.98, z - 0.79);
                d.metal.add_box(ledge, [0.65, 0.1, 0.58], iron())?;
                beam(
                    &mut d.metal,
                    ledge + Vec3::new(0., -0.54, 0.27),
                    ledge,
                    0.12,
                    brass(),
                )?;
                for j in -1..=1 {
                    d.candle(
                        ledge + Vec3::new(j as f32 * 0.19, 0.05, 0.),
                        if j == 0 { 0.49 } else { 0.29 },
                    )?;
                }
                for target in [
                    Vec3::new(0., HEIGHT, z),
                    Vec3::new(x.signum() * 10., HEIGHT, z),
                    Vec3::new(x, HEIGHT, 54.),
                ] {
                    let p = Vec3::new(x, 13.5, z);
                    let knee = p.lerp(target, 0.4) - Vec3::Y * 0.86;
                    beam(&mut d.wood, p, knee, 0.42, oak())?;
                    beam(&mut d.wood, knee, target, 0.42, oak())?;
                }
            }
        }
        Ok(())
    }

    fn reading_room(&mut self, d: &mut Dress) -> EngineResult<()> {
        self.wall(
            [0., AISLE, (EDGE + 64.) * 0.5],
            [20., TOP - AISLE, 64. - EDGE],
        )?;
        for f in stairs() {
            self.set(
                Architecture::stair(f.width, f.rise, RUN, f.steps(), &self.cut, self.seed)?,
                f.foot,
                0.,
                false,
            )?;
            let along = Vec3::new(0., f.rise, RUN);
            let tread = RUN / f.steps() as f32;
            for k in 1..=f.steps() {
                let p = f.foot + along * (k as f32 / f.steps() as f32);
                d.wood.add_box(
                    p - Vec3::Z * tread * 0.5,
                    [f.width, 0.036, tread - 0.008],
                    if k % 2 == 0 { oak() } else { rgb(112, 72, 48) },
                )?;
                d.metal
                    .add_box(p - Vec3::Z * tread, [f.width, 0.045, 0.028], brass())?;
            }
            for side in [-1., 1.] {
                let p = f.foot + Vec3::X * side * (f.width * 0.5 - 0.09);
                self.balustrade(d, p, p + along)?;
                let q = p + along;
                let end = if side == f.foot.x.signum() {
                    side * 10.
                } else {
                    0.
                };
                self.balustrade(d, q, Vec3::new(end, TOP, EDGE))?;
            }
        }
        for (y, z, count) in [(AISLE, EDGE - 0.36, 5), (TOP, 63.64, 9)] {
            for i in 0..count {
                let x = (i - count / 2) as f32 * 2.08;
                let p = Vec3::new(x, y, z);
                self.timber(
                    d,
                    Place::new(x, y + 1.96, z),
                    Vec3::new(2.06, 3.92, 0.54),
                    rgb(44, 27, 24),
                )?;
                d.stacks(p, i)?;
            }
        }
        Ok(())
    }

    fn balustrade(&mut self, d: &mut Dress, a: Vec3, b: Vec3) -> EngineResult<()> {
        for h in [0.18, 1.08] {
            let v = Vec3::Y * h;
            self.timber(
                d,
                span(a + v, b + v, 0.),
                Vec3::new(0.16, 0.16, a.distance(b)),
                oak(),
            )?;
        }
        let count = (a.distance(b) / 0.42).ceil() as i32;
        for i in 0..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            let width = if i % 5 == 0 { 0.13 } else { 0.063 };
            d.metal
                .add_box(p + Vec3::Y * 0.6, [width, 0.98, width], iron())?;
            d.metal.add_box(
                p + Vec3::Y * 0.93,
                [width + 0.04, 0.13, width + 0.04],
                brass(),
            )?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_library_flights_meet_the_same_guarded_landing() {
        for flight in stairs() {
            let mut last = AISLE;
            for step in 0..flight.steps() {
                let p = flight.foot + Vec3::Z * (RUN * (step as f32 + 0.5) / flight.steps() as f32);
                let height = floor(p).unwrap();
                assert!((height - last - flight.rise / flight.steps() as f32).abs() < 0.001);
                assert!(2. * (height - last) < 0.35);
                last = height;
            }
            assert!((last - floor(flight.foot + Vec3::Z * RUN).unwrap()).abs() < 0.001);
        }
        assert_eq!(floor(Vec3::new(0., 0., 53.8)), Some(AISLE));
        assert_eq!(floor(Vec3::new(0., 0., 60.)), Some(TOP));
        assert_eq!(floor(Vec3::new(0., 0., 40.)), None);
        assert_eq!(windows().count(), 9);
        let art = include_str!("library/relics.rs");
        assert!(!art.contains(".solids") && !art.contains("add_collider_box("));
    }
}
