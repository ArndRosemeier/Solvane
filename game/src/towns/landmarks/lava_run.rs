//! Lava led down to the sea in channels of cut basalt bound with bronze
//! ([`Continent::lava_runs`], from calibration/solkara/concept/lava-stair.jpg):
//! walls laid course by course on the land, a fall between two pillars
//! wherever the channel steps down, a stair over it, and a dragon's mouth
//! where the lava comes out of the rock and where it goes over the edge.
use super::*;
use crate::dungeon::landmarks::forms::{self, spike};
use crate::dungeon::landmarks::hewn::{block, stone_of, Dress, SPLIT};
use crate::volcano::{put, quads, Stream};
use solvane_areas::continent::lava_run::{Reach, Run, RunBridge, FREEBOARD_M, WALL_M};
use solvane_areas::noise::Rng;
use solvane_base::flat;
use std::f32::consts::TAU;

const Y: Vec3 = Vec3::Y;
const BOTH: [f32; 2] = [-1., 1.];
/// Metres of a plate of crust, how much lies open between them, how brightly
/// they shine under the open sky, and how fast the lava runs.
const PLATE_M: f32 = 1.5;
const OPEN: f32 = 0.42;
const GLOW: f32 = 5.;
const RUNS_MPS: f32 = 0.7;
/// Cut by drakeborn masons: square, its edges a little knocked.
const CUT: Dress = Dress {
    chip_m: 0.05,
    worn: 0.55,
};
/// The courses of a wall, down from its top. Low down they are heavier.
const COURSE_M: f32 = 0.56;
const HEAVY_M: f32 = 0.95;
const LIGHT_COURSES: usize = 5;
/// Walls are founded this far under the land.
const FOOT_M: f32 = 0.6;
const STRAP_EVERY_M: f32 = 5.2;
const LAMP_EVERY_M: f32 = 9.;
const SOUND_EVERY_M: f32 = 24.;
/// How high a tread of the stair over the lava is, and how deep.
const TREAD_M: [f32; 2] = [0.19, 0.38];

pub(super) fn skin() -> CustomMaterial {
    crate::volcano::skin("lava run", GLOW, [PLATE_M, 0., OPEN])
}

fn light() -> Color {
    rgb(255, 142, 62)
}

fn bronze() -> Color {
    rgb(255, 208, 146)
}

fn worn_bronze() -> Color {
    rgb(196, 148, 104)
}

/// A place on the run, at height nought: its middle, down the flow, across.
struct Spot {
    at: Vec3,
    down: Vec3,
    across: Vec3,
}

/// The dragon's own frame: `out` the way it looks, one unit to a mouth's
/// half width.
struct Head {
    at: Vec3,
    out: Vec3,
    side: Vec3,
    size: f32,
}

impl Head {
    fn p(&self, along: f32, y: f32, x: f32) -> Vec3 {
        self.at + (self.out * along + Y * y + self.side * x) * self.size
    }
}

/// Where the lava leaves a dragon's tongue, in its frame.
const TONGUE: [f32; 2] = [2.4, -0.26];

struct Works<'a> {
    run: &'a Run,
    /// Height of the drawn ground at a place of the world.
    ground: &'a dyn Fn(f32, f32) -> f32,
    foot: Vec3,
    basalt: Mesh,
    red: Mesh,
    bronze: Mesh,
    lit: Mesh,
    melt: Mesh,
    solids: Vec<(Vec3, Vec3, Vec3)>,
    rng: Rng,
}

/// Builds `run` on the drawn `ground`.
pub(super) fn raise(
    run: &Run,
    art: &mut Art,
    ground: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let w = build(run, art, ground)?;
    w.live(art);
    w.publish(art)
}

fn build<'a>(
    run: &'a Run,
    art: &mut Art,
    ground: &'a dyn Fn(f32, f32) -> f32,
) -> EngineResult<Works<'a>> {
    let [x, z] = run.at(0.).0;
    let mut w = Works {
        run,
        ground,
        foot: Vec3::new(x, 0., z),
        basalt: Mesh::new(),
        red: Mesh::new(),
        bronze: Mesh::new(),
        lit: Mesh::new(),
        melt: Mesh::new(),
        solids: vec![],
        rng: Rng::new(engine::rng::name_hash(0, &run.spec.id)),
    };
    for (i, reach) in run.reaches.iter().enumerate() {
        w.walls(reach)?;
        w.sheet(reach)?;
        if let Some(next) = run.reaches.get(i + 1) {
            w.drop(reach, next)?;
        }
    }
    for b in &run.spec.bridges {
        w.stair(b)?;
    }
    w.spring()?;
    w.sea(art)?;
    Ok(w)
}

impl Works<'_> {
    fn spot(&self, down_m: f32) -> Spot {
        // Past either end it goes straight on.
        let d = down_m.clamp(0., self.run.length_m());
        let ([x, z], [dx, dz]) = self.run.at(d);
        let down = Vec3::new(dx, 0., dz);
        Spot {
            at: Vec3::new(x, 0., z) - self.foot + down * (down_m - d),
            down,
            across: Vec3::new(dz, 0., -dx),
        }
    }

    fn land(&self, p: Vec3) -> f32 {
        (self.ground)(p.x + self.foot.x, p.z + self.foot.z)
    }

    fn outer(&self) -> f32 {
        self.run.outer_m()
    }

    fn half(&self) -> f32 {
        self.run.half_m()
    }

    /// The middle of a stretch of a line `off` metres from the run's middle,
    /// `long` metres as it is walked there, and how far down the run it ends.
    fn stretch(
        &self,
        off: f32,
        from_m: f32,
        long: f32,
        to_m: f32,
    ) -> Option<(Vec3, Vec3, f32, f32)> {
        let point = |d: f32| {
            let s = self.spot(d);
            s.at + s.across * off
        };
        let a = point(from_m);
        let mut end = from_m;
        while end < to_m {
            end = (end + 0.05).min(to_m);
            let b = point(end);
            let far = a.distance(b);
            if far >= long || (end >= to_m && far > 0.12) {
                return Some(((a + b) * 0.5, (b - a) / far, far, end));
            }
        }
        None
    }

    fn bends(&self, d: f32) -> bool {
        let first = self.spot(d).down;
        [0.6, 1.4]
            .iter()
            .any(|k| first.dot(self.spot(d + k).down) < 0.999)
    }

    fn stop(&mut self, mid: Vec3, down: Vec3, h: Vec3) {
        self.solids.push((mid, down, h));
    }

    /// Stone by stone, the shade of each its own.
    fn stone(&mut self, at: Vec3, axes: [Vec3; 3], h: Vec3) -> EngineResult<()> {
        self.sooted(at, axes, h, 0.)
    }

    /// [`Self::stone`], blackened by as much `soot` (0..1).
    fn sooted(&mut self, at: Vec3, axes: [Vec3; 3], h: Vec3, soot: f32) -> EngineResult<()> {
        let t = self.rng.f32();
        let dye = rgb(104, 97, 101)
            .lerp(rgb(168, 154, 146), t)
            .lerp(rgb(30, 26, 27), soot);
        block(&mut self.basalt, at, axes, h, dye, CUT, &mut self.rng)
    }

    /// How many bays the bronze bands part a wall into. A window comes
    /// between every two of them.
    fn bays([from, to]: [f32; 2]) -> usize {
        ((to - from) / STRAP_EVERY_M).round().max(1.) as usize
    }

    /// How black the smoke of the next window has made a stone `d` metres
    /// down the run, its middle `up` metres over the lava.
    fn soot(ends: [f32; 2], d: f32, up: f32) -> f32 {
        let bay = (ends[1] - ends[0]) / Self::bays(ends) as f32;
        let k = ((d - ends[0]) / bay).round();
        let off = (d - ends[0] - k * bay).abs();
        let there = k > 0. && k < Self::bays(ends) as f32 && up > -0.45;
        if there {
            (1. - off / 0.95).max(0.) * 0.9
        } else {
            0.
        }
    }

    /// How a wall `high` metres over its foundation is coursed: the top of
    /// each course under the wall's own top, and how high the course is.
    fn courses(high: f32) -> Vec<(f32, f32)> {
        let (mut under, mut out) = (0., vec![]);
        while under < high {
            let h = if out.len() < LIGHT_COURSES {
                COURSE_M
            } else {
                HEAVY_M
            };
            out.push((under, h));
            under += h;
        }
        out
    }

    /// Both walls of a reach, laid in courses that break joint.
    fn walls(&mut self, r: &Reach) -> EngineResult<()> {
        let top = r.level + FREEBOARD_M;
        let last = r.to_m >= self.run.length_m() - 0.01;
        // Over a drop the upper wall goes on a little past the fall.
        let to = if last { r.to_m } else { r.to_m + 0.3 };
        let from = if r.from_m > 0. { r.from_m + 0.3 } else { 0. };
        for side in BOTH {
            let off = side * (self.half() + WALL_M * 0.5);
            let mut d = from;
            let mut lowest = top;
            while let Some((mid, down, long, end)) = self.stretch(off, d, 1.6, to - 0.06) {
                let edge = |k: f32| self.land(mid + down * k * long * 0.5);
                let low = [-1., 0., 1.].map(edge).into_iter().fold(top, f32::min) - FOOT_M;
                lowest = lowest.min(low);
                // What closes the joints behind the stones, and stops a walker.
                let h = Vec3::new(WALL_M * 0.36, (top - 0.08 - low) * 0.5, long * 0.5 + 0.02);
                let core = mid.with_y(low + h.y);
                let axes = [Y.cross(down), Y, down];
                add_turned(&mut self.basalt, core, axes, h, rgb(62, 58, 60))?;
                self.stop(
                    mid.with_y((low + top) * 0.5),
                    down,
                    Vec3::new(WALL_M * 0.5, (top - low) * 0.5, long * 0.5),
                );
                d = end;
            }
            for (k, (under, high)) in Self::courses(top - lowest).into_iter().enumerate() {
                let mut d = from;
                let heavy = high > COURSE_M;
                let mut first = true;
                loop {
                    let long = match (self.bends(d), heavy) {
                        (true, _) => self.rng.range([0.5, 0.75]),
                        (_, true) => self.rng.range([1.2, 2.]),
                        _ => self.rng.range([0.75, 1.45]),
                    };
                    // Every other course starts with half a stone.
                    let long = if first && k % 2 == 1 {
                        long * 0.5
                    } else {
                        long
                    };
                    first = false;
                    let Some((mid, down, long, end)) = self.stretch(off, d, long, to) else {
                        break;
                    };
                    d = end;
                    let y = top - under - high * 0.5;
                    if y + high * 0.5 < self.land(mid) - 0.1 {
                        continue;
                    }
                    let thick =
                        WALL_M * 0.5 * self.rng.range([0.95, 1.07]) + if heavy { 0.05 } else { 0. };
                    let h = Vec3::new(thick, high * 0.5 - 0.008, long * 0.5 - 0.007);
                    let soot = Self::soot([from, to], d - long * 0.5, y - r.level);
                    self.sooted(mid.with_y(y), [Y.cross(down), Y, down], h, soot)?;
                }
            }
            self.bind(side, r, [from, to])?;
            self.cinders(side, [from, to])?;
        }
        Ok(())
    }

    /// The bronze: an edge over the lava, and bands down the outside.
    fn bind(&mut self, side: f32, r: &Reach, [from, to]: [f32; 2]) -> EngineResult<()> {
        let top = r.level + FREEBOARD_M;
        let mut d = from + 0.05;
        while let Some((mid, down, long, end)) = {
            let long = if self.bends(d) { 0.5 } else { 1.7 };
            self.stretch(side * (self.half() + 0.03), d, long, to - 0.05)
        } {
            d = end;
            let axes = [Y.cross(down), Y, down];
            let y = top + self.rng.range([0.015, 0.035]) - 0.07;
            add_turned(
                &mut self.bronze,
                mid.with_y(y),
                axes,
                Vec3::new(0.075, 0.1, long * 0.5 - 0.015),
                worn_bronze(),
            )?;
        }
        let n = Self::bays([from, to]);
        for i in 0..n {
            let d = from + (to - from) * (i as f32 + 0.5) / n as f32;
            let s = self.spot(d);
            let face = s.at + s.across * side * (self.outer() + 0.05);
            let low = self.land(face) - 0.2;
            let axes = [s.across * side, Y, s.down * side];
            let high = (top + 0.09 - low) * 0.5;
            add_turned(
                &mut self.bronze,
                face.with_y(low + high),
                axes,
                Vec3::new(0.035, high, 0.15),
                worn_bronze(),
            )?;
            for k in BOTH {
                let edge =
                    (face + s.across * side * 0.03 + s.down * k * 0.136).with_y(low + high + 0.004);
                add_turned(
                    &mut self.bronze,
                    edge,
                    axes,
                    Vec3::new(0.03, high, 0.022),
                    bronze(),
                )?;
            }
            let over = s.at + s.across * side * (self.half() + WALL_M * 0.5 + 0.02);
            add_turned(
                &mut self.bronze,
                over.with_y(top + 0.075),
                axes,
                Vec3::new(WALL_M * 0.5 + 0.03, 0.03, 0.12),
                bronze(),
            )?;
            let mut y = top - 0.22;
            while y > low + 0.3 {
                let out = s.across * side;
                let stud = (face + out * 0.02).with_y(y);
                spike(
                    &mut self.bronze,
                    &[
                        (stud, 0.075),
                        (stud + out * 0.035, 0.07),
                        (stud + out * 0.075, 0.015),
                    ],
                    7,
                    bronze(),
                )?;
                y -= 0.48;
            }
        }
        for i in 0..n {
            // Midway from band to band, where the wall stands high enough.
            let d = from + (to - from) * i as f32 / n as f32;
            if i > 0 {
                self.grille(side, d, r.level)?;
            }
        }
        Ok(())
    }

    /// What the lava spits over the wall: cinders in heaps along its foot.
    fn cinders(&mut self, side: f32, [from, to]: [f32; 2]) -> EngineResult<()> {
        let mut d = from;
        while d < to {
            d += self.rng.range([0.1, 0.62]);
            let near = self.rng.f32();
            let s = self.spot(d);
            let out = self.outer() + 0.12 + near * near * 1.1;
            let at = s.at + s.across * side * out;
            let size = self.rng.range([0.05, 0.13]) * (1.3 - near * 0.7);
            let on = self.land(at) + size * 0.2;
            let axes = crate::dungeon::landmarks::hewn::axes(self.rng.range([0., 360.]));
            let h = Vec3::new(
                size,
                size * self.rng.range([0.5, 0.9]),
                size * self.rng.range([0.7, 1.2]),
            );
            block(
                &mut self.basalt,
                at.with_y(on),
                axes,
                h,
                rgb(46, 42, 44),
                SPLIT,
                &mut self.rng,
            )?;
        }
        Ok(())
    }

    /// A barred window low in the wall: one sees the lava from the foot of it.
    fn grille(&mut self, side: f32, d: f32, level: f32) -> EngineResult<()> {
        const HALF: [f32; 2] = [0.62, 0.3];
        let s = self.spot(d);
        let out = s.across * side;
        let face = s.at + out * (self.outer() + 0.05);
        let mid = level - 0.42;
        let near = BOTH
            .iter()
            .any(|k| self.spot(d + k * 1.2).down.dot(s.down) < 0.995);
        if near || self.land(face + out * 0.3) > mid - HALF[1] - 0.25 {
            return Ok(());
        }
        let axes = [out, Y, s.down * side];
        let at =
            |along: f32, y: f32, off: f32| (face + axes[2] * along + out * off).with_y(mid + y);
        let row = |m: &mut Mesh, y: f32| {
            (0..=4)
                .map(|k| {
                    let a = (k as f32 * 0.5 - 1.) * HALF[0];
                    put(m, at(a, y, 0.012), Vec2::new(d + a, y), [1., 0.1, 0.3])
                })
                .collect::<EngineResult<Vec<_>>>()
        };
        let sheet = [
            row(&mut self.melt, -HALF[1])?,
            row(&mut self.melt, HALF[1])?,
        ];
        quads(&mut self.melt, &sheet)?;
        for k in BOTH {
            // (Its top a finger over the bed joint of the stones it is let into.)
            add_turned(
                &mut self.bronze,
                at(0., k * HALF[1], 0.),
                axes,
                Vec3::new(0.09, 0.067, HALF[0] + 0.1),
                bronze(),
            )?;
            add_turned(
                &mut self.bronze,
                at(k * HALF[0], 0., 0.028),
                axes,
                Vec3::new(0.055, HALF[1] - 0.05, 0.05),
                worn_bronze(),
            )?;
        }
        for k in -2..=2 {
            let x = k as f32 * 0.2;
            forms::beam(
                &mut self.bronze,
                at(x, -HALF[1], 0.05),
                at(x, HALF[1], 0.05),
                0.045,
                worn_bronze(),
            )?;
        }
        Ok(())
    }

    /// The lava of a reach, hottest where it comes in.
    fn sheet(&mut self, r: &Reach) -> EngineResult<()> {
        const ACROSS: usize = 6;
        let wide = self.half() + 0.1;
        let from = if r.from_m > 0. { r.from_m - 0.1 } else { 0.08 };
        let to = r.to_m + 0.2;
        let rows = ((to - from) / 0.7).ceil() as usize;
        let mut sheet = vec![];
        for i in 0..=rows {
            let d = from + (to - from) * i as f32 / rows as f32;
            let s = self.spot(d);
            let heat = 1. - 0.25 * d / self.run.length_m();
            let row = (0..=ACROSS)
                .map(|k| {
                    let c = (k as f32 / ACROSS as f32 * 2. - 1.) * wide;
                    let bank = (c.abs() / wide).min(1.);
                    let at = (s.at + s.across * c).with_y(r.level);
                    put(
                        &mut self.melt,
                        at,
                        Vec2::new(c, d),
                        [heat, bank, RUNS_MPS * (1. - 0.7 * bank * bank)],
                    )
                })
                .collect::<EngineResult<Vec<_>>>()?;
            sheet.push(row);
        }
        quads(&mut self.melt, &sheet)
    }

    /// Courses across the run, `wide` to either side, between two heights.
    fn across(&mut self, d: f32, wide: f32, thick: f32, [low, top]: [f32; 2]) -> EngineResult<()> {
        let s = self.spot(d);
        let axes = [s.down, Y, s.across];
        let h = Vec3::new(thick * 0.36, (top - 0.08 - low) * 0.5, wide - 0.06);
        add_turned(
            &mut self.basalt,
            s.at.with_y(low + h.y),
            axes,
            h,
            rgb(62, 58, 60),
        )?;
        self.stop(
            s.at.with_y((low + top) * 0.5),
            s.down,
            Vec3::new(wide, (top - low) * 0.5, thick * 0.5),
        );
        for (k, (under, high)) in Self::courses(top - low).into_iter().enumerate() {
            let n =
                ((wide * 2. / if high > COURSE_M { 1.5 } else { 1.05 }).round() as usize).max(2);
            let step = wide * 2. / n as f32;
            let shift = if k % 2 == 1 { step * 0.5 } else { 0. };
            for i in 0..=n {
                let a = (-wide + step * i as f32 - shift).max(-wide);
                let b = (-wide + step * (i + 1) as f32 - shift).min(wide);
                if b - a < 0.1 {
                    continue;
                }
                let deep = thick * 0.5 * self.rng.range([0.93, 1.05]);
                let at = (s.at + s.across * (a + b) * 0.5).with_y(top - under - high * 0.5);
                self.stone(
                    at,
                    axes,
                    Vec3::new(deep, high * 0.5 - 0.008, (b - a) * 0.5 - 0.007),
                )?;
            }
        }
        Ok(())
    }

    /// Where the channel steps down: the wall it falls over, the bronze lip,
    /// the fall itself, and a pillar at either hand.
    fn drop(&mut self, up: &Reach, low: &Reach) -> EngineResult<()> {
        let d = up.to_m;
        let half = self.half();
        self.across(d, half + 0.12, 0.5, [low.level - 0.5, up.level - 0.14])?;
        let s = self.spot(d);
        let axes = [s.across, Y, s.down];
        let lip = s.at.with_y(up.level - 0.09) + s.down * 0.14;
        add_turned(
            &mut self.bronze,
            lip,
            axes,
            Vec3::new(half - 0.02, 0.05, 0.42),
            bronze(),
        )?;
        let from = s.at.with_y(up.level - 0.12) + s.down * 0.5;
        let to = self.spot(d + 1.25).at.with_y(low.level);
        let rng = &mut self.rng;
        Stream {
            from,
            to,
            wide: half * 0.86,
            behind: &[0.55, 0.2],
        }
        .draw(&mut self.melt, || rng.range([0.93, 1.04]))?;
        for side in BOTH {
            self.pillar(&s, side, up.level + FREEBOARD_M)?;
        }
        Ok(())
    }

    /// A pillar with a red cap and a pair of bronze horns over it.
    fn pillar(&mut self, s: &Spot, side: f32, wall_top: f32) -> EngineResult<()> {
        const HALF: f32 = 0.47;
        let foot = s.at + s.across * side * (self.half() + WALL_M * 0.5 + 0.06);
        let axes = [s.across * side, Y, s.down * side];
        let corners = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
            .map(|(a, b)| self.land(foot + (axes[0] * a + axes[2] * b) * HALF));
        let low = corners.into_iter().fold(f32::MAX, f32::min) - FOOT_M;
        let top = wall_top + 0.85;
        let n = ((top - low) / 0.62).round().max(2.) as usize;
        let high = (top - low) / n as f32;
        for i in 0..n {
            let grow = if i == 0 {
                0.07
            } else {
                self.rng.range([-0.015, 0.015])
            };
            let at = foot.with_y(low + high * (i as f32 + 0.5));
            self.stone(
                at,
                axes,
                Vec3::new(HALF + grow, high * 0.5 - 0.006, HALF + grow),
            )?;
        }
        self.stop(
            foot.with_y((low + top) * 0.5),
            s.down,
            Vec3::new(HALF, (top - low) * 0.5, HALF),
        );
        let cap = foot.with_y(top + 0.09);
        block(
            &mut self.red,
            cap,
            axes,
            Vec3::new(HALF + 0.1, 0.1, HALF + 0.1),
            rgb(178, 72, 46),
            CUT,
            &mut self.rng,
        )?;
        add_turned(
            &mut self.bronze,
            foot.with_y(top - 0.13),
            axes,
            Vec3::new(HALF + 0.04, 0.045, HALF + 0.04),
            bronze(),
        )?;
        let seed = self.rng.f32().to_bits().into();
        for (k, long) in [(-1., 1.), (1., 0.8)] {
            let root = cap + axes[2] * k * 0.2 + Y * 0.02;
            let point = |out: f32, up: f32| {
                root + (axes[2] * k * out + axes[0] * out * 0.3 + Y * up) * long
            };
            let horn = [
                (point(0., 0.), 0.13),
                (point(0.14, 0.32), 0.11),
                (point(0.17, 0.62), 0.075),
                (point(0.08, 0.92), 0.02),
            ];
            spike(&mut self.bronze, &horn, seed, bronze())?;
        }
        Ok(())
    }

    /// A stair of red stone up one side of the walls and down the other.
    fn stair(&mut self, b: &RunBridge) -> EngineResult<()> {
        let s = self.spot(b.at_m);
        let axes = [s.down, Y, s.across];
        let deck = self.run.reach_at(b.at_m).level + FREEBOARD_M + 0.3;
        let reach = self.outer() + 0.2;
        let half = b.width_m * 0.5;
        let red = |rng: &mut Rng| rgb(176, 72, 47).lerp(rgb(228, 142, 92), rng.f32());
        for i in 0..3 {
            let x = (i as f32 - 1.) * b.width_m / 3.;
            let at = (s.at + s.down * x).with_y(deck - 0.14 - self.rng.range([0., 0.012]));
            let dye = red(&mut self.rng);
            let h = Vec3::new(
                half / 3. - 0.01,
                0.14,
                reach + self.rng.range([-0.03, 0.03]),
            );
            block(&mut self.red, at, axes, h, dye, CUT, &mut self.rng)?;
        }
        self.stop(
            s.at.with_y(deck - 0.14),
            s.across,
            Vec3::new(half, 0.14, reach),
        );
        for end in BOTH {
            let [rise, deep] = TREAD_M;
            let mut feet = vec![];
            for k in 1..40 {
                let top = deck - rise * k as f32;
                let mid = s.at + s.across * end * (reach + deep * (k as f32 - 0.5));
                let ground = BOTH.map(|w| self.land(mid + s.down * w * half));
                let low = ground[0].min(ground[1]) - 0.4;
                if top < ground[0].min(ground[1]) + 0.04 {
                    break;
                }
                feet.push(mid.with_y(top));
                let split = self.rng.range([-0.22, 0.22]);
                for w in BOTH {
                    let dye = red(&mut self.rng);
                    // Every other tread a little wider, so no two sides are one plane.
                    let wide = half + 0.012 * (k % 2) as f32;
                    let (a, b) = if w < 0. {
                        (-wide, split)
                    } else {
                        (split, wide)
                    };
                    let at = (mid + s.down * (a + b) * 0.5)
                        .with_y((top + low) * 0.5 - self.rng.range([0., 0.01]));
                    let h = Vec3::new((b - a) * 0.5 - 0.006, (top - low) * 0.5, deep * 0.5 + 0.02);
                    block(&mut self.red, at, axes, h, dye, CUT, &mut self.rng)?;
                }
                self.stop(
                    mid.with_y((top + low) * 0.5),
                    s.across,
                    Vec3::new(half, (top - low) * 0.5, deep * 0.5),
                );
            }
            self.rail(&s, end, [half, reach, deck], &feet)?;
        }
        Ok(())
    }

    /// The rails over one half of the stair, from its middle to its foot.
    fn rail(
        &mut self,
        s: &Spot,
        end: f32,
        [half, reach, deck]: [f32; 3],
        feet: &[Vec3],
    ) -> EngineResult<()> {
        for side in BOTH {
            let edge = s.down * side * (half - 0.1);
            let mut line = vec![
                (s.at + s.across * end * 0.02).with_y(deck),
                (s.at + s.across * end * (reach - 0.12)).with_y(deck),
            ];
            line.extend(feet.last().copied());
            if end > 0. {
                // A post where the two halves of the rail meet.
                let p = s.at.with_y(deck) + edge;
                forms::beam(
                    &mut self.bronze,
                    p - Y * 0.06,
                    p + Y * 1.08,
                    0.14,
                    worn_bronze(),
                )?;
            }
            for (i, w) in line.windows(2).enumerate() {
                let (a, b) = (w[0] + edge, w[1] + edge);
                for (y, thick) in [(0.98, 0.11), (0.55, 0.06)] {
                    forms::beam(&mut self.bronze, a + Y * y, b + Y * y, thick, bronze())?;
                }
                let posts = (a.distance(b) / 0.85).round().max(1.) as usize;
                for k in 1..=posts {
                    let p = a.lerp(b, k as f32 / posts as f32);
                    let thick = if k == posts { 0.15 } else { 0.07 };
                    forms::beam(
                        &mut self.bronze,
                        p - Y * 0.06,
                        p + Y * if k == posts { 1.16 } else { 0.97 },
                        thick,
                        worn_bronze(),
                    )?;
                    if k == posts {
                        let seed = (i as u64 + 3) * 77;
                        spike(
                            &mut self.bronze,
                            &[
                                (p + Y * 1.14, 0.1),
                                (p + Y * 1.3, 0.12),
                                (p + Y * 1.5, 0.02),
                            ],
                            seed,
                            bronze(),
                        )?;
                    }
                }
                if i == 0 {
                    let mid = (a + b) * 0.5 + Y * 0.5;
                    self.stop(mid, s.across, Vec3::new(0.06, 0.5, a.distance(b) * 0.5));
                }
            }
        }
        Ok(())
    }

    /// Out of the rock over the head of the run, from a dragon's mouth.
    fn spring(&mut self) -> EngineResult<()> {
        let lip = Vec3::from_array(self.run.spec.spring) - self.foot;
        let first = self.run.reaches[0];
        let wide = self.outer() + 0.06;
        let low = {
            let s = self.spot(0.);
            BOTH.map(|k| self.land(s.at + s.across * k * wide))
                .into_iter()
                .fold(f32::MAX, f32::min)
                - FOOT_M
        };
        self.across(-0.2, wide, 0.55, [low, first.level + FREEBOARD_M + 0.05])?;
        let to = self.spot(1.3).at.with_y(first.level);
        let out = (to - lip).with_y(0.).normalize();
        let head = Head {
            at: lip - (out * TONGUE[0] + Y * TONGUE[1]),
            out,
            side: Y.cross(out),
            size: 1.,
        };
        // The pier it looks out of, let into the hill behind.
        let axes = [head.side, Y, out];
        for (k, back) in [0.9, -0.35, -1.6].into_iter().enumerate() {
            let at = head.p(back, 0., 0.);
            let low = self.land(at) - FOOT_M;
            let top = head.at.y + if k == 0 { -0.8 } else { 2.2 };
            let n = ((top - low) / 0.7).ceil().max(1.) as usize;
            let high = (top - low) / n as f32;
            for i in 0..n {
                let y = low + high * (i as f32 + 0.5);
                let grow = self.rng.range([-0.03, 0.03]);
                for side in BOTH {
                    let h = Vec3::new(0.72 + grow, high * 0.5 - 0.007, 0.62);
                    self.stone(at.with_y(y) + head.side * side * (0.74 + grow), axes, h)?;
                }
            }
            self.stop(
                at.with_y((top + low) * 0.5),
                out,
                Vec3::new(1.45, (top - low) * 0.5, 0.62),
            );
        }
        self.dragon(&head)?;
        self.fall(lip, to, head.size)
    }

    fn fall(&mut self, lip: Vec3, to: Vec3, size: f32) -> EngineResult<()> {
        let rng = &mut self.rng;
        Stream {
            from: lip,
            to,
            wide: 0.6 * size,
            behind: &[2.6, 1.7, 0.9, 0.3],
        }
        .draw(&mut self.melt, || rng.range([0.92, 1.06]))
    }

    /// The end of the run: a tower over the shore with a dragon's head that
    /// spits the lava into the sea, black rock where it lands, and steam.
    fn sea(&mut self, art: &mut Art) -> EngineResult<()> {
        let end = self.run.length_m();
        let last = self.run.reaches[self.run.reaches.len() - 1];
        let s = self.spot(end);
        let wide = self.outer() + 0.1;
        let low = [-wide, 0., wide]
            .map(|k| self.land(s.at + s.across * k + s.down * 0.4))
            .into_iter()
            .fold(f32::MAX, f32::min)
            - FOOT_M;
        self.across(end + 0.2, wide, 0.6, [low, last.level + 1.5])?;
        // Buttresses to either side of the head carry the tower down.
        let axes = [s.across, Y, s.down];
        for side in BOTH {
            let foot = s.at + s.across * side * (wide - 0.3) + s.down * 0.85;
            let low = self.land(foot + s.down * 0.4) - FOOT_M;
            let top = last.level + 2.1;
            let n = ((top - low) / 0.9).round() as usize;
            let high = (top - low) / n as f32;
            for i in 0..n {
                // They lean back as they rise.
                let lean = 0.55 * (1. - i as f32 / n as f32);
                let h = Vec3::new(0.52 + lean * 0.3, high * 0.5 - 0.007, 0.5 + lean);
                self.stone(
                    foot.with_y(low + high * (i as f32 + 0.5)) + s.down * lean,
                    axes,
                    h,
                )?;
            }
            self.stop(
                foot.with_y((low + top) * 0.5),
                s.down,
                Vec3::new(0.52, (top - low) * 0.5, 0.5),
            );
            let cap = foot.with_y(top + 0.1);
            block(
                &mut self.red,
                cap,
                axes,
                Vec3::new(0.66, 0.11, 0.64),
                rgb(178, 72, 46),
                CUT,
                &mut self.rng,
            )?;
        }
        let size = 1.6;
        let at = (s.at + s.down * 0.6).with_y(last.level + 0.35);
        let head = Head {
            at,
            out: s.down,
            side: Y.cross(s.down),
            size,
        };
        self.dragon(&head)?;
        let lip = head.p(TONGUE[0], TONGUE[1], 0.);
        let pool = Vec3::from_array(self.run.pool) - self.foot;
        self.fall(lip, pool, size)?;
        self.pool(pool)?;
        let at = self.foot + pool;
        for (k, (rate, wide)) in [(9., 1.2), (6., 3.)].into_iter().enumerate() {
            let steam = ParticleEmitter::smoke(at + Y * 0.6, 3.4)
                .with_blend(ParticleBlend::Alpha)
                .with_spread(Vec3::new(wide, 0.3, wide))
                .with_velocity(Vec3::new(0.5, 3.4 - k as f32, 0.3))
                .with_velocity_jitter(Vec3::new(0.8, 0.9, 0.8))
                .with_lifetime(7.)
                .with_color(rgba(248, 244, 240, 150))
                .with_secondary_color(rgba(214, 214, 224, 40))
                .with_rate(rate)
                .with_seed(k as u32 + 71);
            art.spray_when(steam, 1., |_| true);
        }
        art.voice("lava", at + Y);
        Ok(())
    }

    /// A round of lava where it lands, and the rock it has made there.
    fn pool(&mut self, at: Vec3) -> EngineResult<()> {
        const ROUND: usize = 22;
        let mut rows = vec![];
        for ring in 0..=5 {
            let t = ring as f32 / 5.;
            let row = (0..=ROUND)
                .map(|k| {
                    let a = TAU * k as f32 / ROUND as f32;
                    let r = (0.05 + 3.3 * t)
                        * (1. + 0.16 * (a * 3. + 0.7).sin() + 0.09 * (a * 5.).cos());
                    let p = at + Vec3::new(a.sin() * r, 0.25 - 0.62 * t * t, a.cos() * r);
                    put(
                        &mut self.melt,
                        p,
                        Vec2::new(a.sin() * r, a.cos() * r),
                        [1. - 0.55 * t, t * t, 0.5 * (1. - t)],
                    )
                })
                .collect::<EngineResult<Vec<_>>>()?;
            rows.push(row);
        }
        quads(&mut self.melt, &rows)?;
        for i in 0..34 {
            let a = i as f32 * 2.4 + self.rng.range([-0.2, 0.2]);
            let far = self.rng.range([2.9, 5.6]);
            let size = self.rng.range([0.35, 1.05]) * (1.25 - far * 0.1);
            let p = at + Vec3::new(a.sin(), 0., a.cos()) * far;
            let yaw = Quat::from_euler(
                engine::glam::EulerRot::YXZ,
                a * 3.,
                self.rng.range([-0.4, 0.4]),
                self.rng.range([-0.4, 0.4]),
            );
            let axes = [Vec3::X, Y, Vec3::Z].map(|v| yaw * v);
            let h = Vec3::new(
                size,
                size * self.rng.range([0.5, 0.8]),
                size * self.rng.range([0.6, 1.]),
            );
            let low = self.land(p) + size * 0.15;
            block(
                &mut self.basalt,
                p.with_y(low),
                axes,
                h,
                rgb(66, 62, 66),
                SPLIT,
                &mut self.rng,
            )?;
        }
        Ok(())
    }

    /// A dragon's head of carved basalt with horns and teeth of bronze.
    fn dragon(&mut self, h: &Head) -> EngineResult<()> {
        let slate = rgb(118, 110, 114);
        let ash = rgb(160, 148, 140);
        // Along, the middle's height, half the width, half the height.
        let skull = [
            [-1.5, 1.35, 0.72, 0.5],
            [-0.5, 1.3, 1.02, 0.92],
            [0.45, 1.36, 1.06, 0.9],
            [1.05, 1.26, 0.98, 0.76],
            [1.35, 1.0, 0.8, 0.54],
            [2.3, 0.84, 0.66, 0.41],
            [2.75, 0.86, 0.68, 0.44],
            [3.15, 0.74, 0.5, 0.3],
        ];
        loft(&mut self.basalt, h, &skull, slate)?;
        let jaw = [
            [-0.6, -0.42, 0.9, 0.42],
            [0.5, -0.52, 0.86, 0.34],
            [1.7, -0.66, 0.68, 0.22],
            [2.4, -0.72, 0.52, 0.19],
            [2.62, -0.74, 0.4, 0.12],
        ];
        loft(&mut self.basalt, h, &jaw, slate)?;
        for side in BOTH {
            let p = |a: f32, y: f32, x: f32| h.p(a, y, x * side);
            let r = |r: f32| r * h.size;
            let mut horn = |path: &[(Vec3, f32)], seed: u64, bright: bool| {
                let (mesh, dye) = if bright {
                    (&mut self.bronze, bronze())
                } else {
                    (&mut self.basalt, ash)
                };
                spike(mesh, path, seed, dye)
            };
            // The brow, the great horn, the crest behind the cheek.
            horn(
                &[
                    (p(0.35, 1.95, 0.72), r(0.2)),
                    (p(1.1, 1.82, 0.8), r(0.24)),
                    (p(1.75, 1.42, 0.62), r(0.07)),
                ],
                5,
                false,
            )?;
            horn(
                &[
                    (p(0.3, 1.9, 0.66), r(0.34)),
                    (p(-0.35, 2.55, 0.98), r(0.27)),
                    (p(-1.05, 2.95, 1.2), r(0.19)),
                    (p(-1.75, 3.02, 1.2), r(0.11)),
                    (p(-2.3, 2.85, 1.02), r(0.02)),
                ],
                11,
                true,
            )?;
            for (k, (y, long)) in [(1.35, 1.25), (0.85, 1.05), (0.3, 0.8)]
                .into_iter()
                .enumerate()
            {
                horn(
                    &[
                        (p(0.1, y, 0.9), r(0.22)),
                        (p(-0.4 * long, y + 0.08, 1.2), r(0.14)),
                        (p(-1.0 * long, y + 0.22, 1.42), r(0.02)),
                    ],
                    21 + k as u64,
                    false,
                )?;
            }
            for (k, (along, x, long)) in [
                (2.88, 0.42, 0.62),
                (2.45, 0.56, 0.42),
                (2.0, 0.6, 0.34),
                (1.55, 0.68, 0.4),
            ]
            .into_iter()
            .enumerate()
            {
                horn(
                    &[
                        (p(along, 0.68, x), r(0.1)),
                        (p(along + 0.03, 0.42 - long * 0.5, x), r(0.075)),
                        (p(along - 0.04, 0.42 - long, x * 0.96), r(0.012)),
                    ],
                    31 + k as u64,
                    true,
                )?;
            }
            for (k, along) in [2.3, 1.8, 1.3].into_iter().enumerate() {
                horn(
                    &[
                        (p(along, -0.6, 0.6), r(0.08)),
                        (p(along - 0.02, -0.32, 0.64), r(0.055)),
                        (p(along - 0.05, -0.1, 0.63), r(0.012)),
                    ],
                    41 + k as u64,
                    true,
                )?;
            }
            horn(
                &[
                    (p(2.95, 1.1, 0.3), r(0.14)),
                    (p(3.12, 1.12, 0.32), r(0.12)),
                    (p(3.22, 1.02, 0.3), r(0.04)),
                ],
                51,
                false,
            )?;
            let eye = p(1.28, 1.4, 0.83);
            spike(
                &mut self.lit,
                &[
                    (eye - h.side * side * r(0.12), r(0.17)),
                    (eye, r(0.15)),
                    (eye + h.side * side * r(0.08), r(0.03)),
                ],
                61,
                rgb(255, 137, 27),
            )?;
        }
        for (k, along) in [0.9, 0.3, -0.35, -1.0].into_iter().enumerate() {
            let root = h.p(along, 2.05 - 0.08 * k as f32, 0.);
            let tip = root + (Y * 0.55 - h.out * 0.4) * h.size;
            spike(
                &mut self.basalt,
                &[
                    (root - Y * 0.2, 0.17 * h.size),
                    (root.lerp(tip, 0.4), 0.13 * h.size),
                    (tip, 0.02),
                ],
                71 + k as u64,
                ash,
            )?;
        }
        self.stop(h.p(1., 0.5, 0.), h.out, Vec3::new(1., 1.4, 1.8) * h.size);
        Ok(())
    }

    /// Its light by night, its sound, and embers at the falls.
    fn live(&self, art: &mut Art) {
        let long = self.run.length_m();
        let n = (long / LAMP_EVERY_M).round() as usize;
        for i in 0..n {
            let d = long * (i as f32 + 0.5) / n as f32;
            let at = self.foot + self.spot(d).at.with_y(self.run.reach_at(d).level + 1.3);
            art.fixtures
                .push((Lamp::point(at, light(), 3.6, 11.), Exposure::Open));
        }
        for d in (0..(long / SOUND_EVERY_M) as usize).map(|i| (i as f32 + 0.5) * SOUND_EVERY_M) {
            art.voice(
                "lava",
                self.foot + self.spot(d).at.with_y(self.run.reach_at(d).level),
            );
        }
        let half = self.half();
        for w in self.run.reaches.windows(2) {
            let at = self.foot + self.spot(w[0].to_m + 1.2).at.with_y(w[1].level + 0.1);
            art.emitter(
                ParticleEmitter::embers(at, 1.)
                    .with_rate(16.)
                    .with_spread(Vec3::new(half * 0.6, 0.05, half * 0.6))
                    .with_velocity(Y * 2.2)
                    .with_velocity_jitter(Vec3::new(0.9, 1., 0.9))
                    .with_acceleration(Vec3::NEG_Y * 2.4)
                    .with_lifetime(1.7)
                    .with_size(0.03),
            );
        }
    }

    fn publish(mut self, art: &mut Art) -> EngineResult<()> {
        let at = Place::new(self.foot.x, self.foot.y, self.foot.z);
        for (mid, down, h) in self.solids {
            let p = self.foot + mid;
            art.solid(
                Place::new(p.x, p.y, p.z).with_yaw_deg(flat::yaw_of(down)),
                h,
            );
        }
        stone_of("forge_basalt", 2.4, &mut self.basalt)?;
        texture_layer(NaturalLayer::Limestone).apply_scaled(&mut self.red, 1.24)?;
        for mut mesh in [self.basalt, self.red] {
            mesh.set_surface_material(SurfaceMaterial::STONE.with_variation(48., 5.));
            mesh.set_growth(Growth {
                moss: 0.,
                lichen: 0.02,
                stains: 0.7,
            })?;
            art.add(mesh, at);
        }
        machines::worn_brass(&mut self.bronze)?;
        self.lit.set_surface_material(SurfaceMaterial {
            emission: 5.6,
            ..SurfaceMaterial::DEFAULT
        });
        self.bronze.append_translated(&self.lit, Vec3::ZERO)?;
        art.add(self.bronze, at);
        for (offset, part, _) in self.melt.spatial_parts(48., 0.) {
            let p = at.position + offset;
            art.lava.push((part.prepare(), Place::new(p.x, p.y, p.z)));
        }
        Ok(())
    }
}

/// An eight-sided carving through `sections` (along, height, half width, half
/// height, in the head's frame), closed at both ends, every face flat.
fn loft(m: &mut Mesh, h: &Head, sections: &[[f32; 4]], dye: Color) -> EngineResult<()> {
    let ring = |[along, y, w, t]: [f32; 4]| {
        let (cw, ct) = (w * 0.56, t * 0.48);
        [
            (cw, t),
            (w, ct),
            (w, -ct),
            (cw, -t),
            (-cw, -t),
            (-w, -ct),
            (-w, ct),
            (-cw, t),
        ]
        .map(|(x, dy)| h.p(along, y + dy, x))
    };
    let mid = |[along, y, ..]: [f32; 4]| h.p(along, y, 0.);
    for w in sections.windows(2) {
        let (a, b) = (ring(w[0]), ring(w[1]));
        let core = (mid(w[0]) + mid(w[1])) * 0.5;
        for i in 0..8 {
            let j = (i + 1) % 8;
            // Two flat faces each: the four corners are not in one plane.
            for (k, tri) in [[a[i], a[j], b[j]], [a[i], b[j], b[i]]]
                .into_iter()
                .enumerate()
            {
                let c = (tri[0] + tri[1] + tri[2]) / 3.;
                let shade = 0.9 + 0.05 * ((i * 3 + k) % 5) as f32;
                facet(m, &tri, c - core, forms::dimmed(dye, shade))?;
            }
        }
    }
    for (s, way) in [(sections[0], -1.), (sections[sections.len() - 1], 1.)] {
        facet(m, &ring(s), h.out * way, dye)?;
    }
    Ok(())
}

/// One flat, convex face that looks the way of `out`.
fn facet(m: &mut Mesh, points: &[Vec3], out: Vec3, dye: Color) -> EngineResult<()> {
    let n = (points[1] - points[0])
        .cross(points[2] - points[0])
        .normalize_or_zero();
    let turned = n.dot(out) < 0.;
    let mut ids = vec![];
    for i in 0..points.len() {
        let id = m.add_point(points[if turned { points.len() - 1 - i } else { i }])?;
        m.set_point_normal(id, if turned { -n } else { n })?;
        m.set_point_color(id, dye)?;
        ids.push(id);
    }
    for i in 1..ids.len() - 1 {
        m.add_triangle(ids[0], ids[i], ids[i + 1])?;
    }
    Ok(())
}

fn add_turned(m: &mut Mesh, at: Vec3, axes: [Vec3; 3], h: Vec3, dye: Color) -> EngineResult<()> {
    crate::dungeon::add_turned_box(m, at, axes, h, dye)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "slow: build Veridia"]
    fn the_first_flame_runs_clear_and_a_stair_leads_over_it() -> EngineResult<()> {
        let data = solvane_base::repo::data();
        let land = crate::land::game_continent(&data, crate::land::game_area()?, 8.)?;
        let land = std::sync::Arc::new(land);
        let ground = |x: f32, z: f32| land.drawn_height(x, z);
        for run in land.lava_runs() {
            let mut art = Art::default();
            raise(run, &mut art, &ground)?;
            let cover = crate::space::TownCover::new(art.cover().collect());
            // Over it and back: a floor under every step, none higher than a
            // walker climbs, room for the head, and off the lava's burning.
            for b in &run.spec.bridges {
                let ([x, z], [dx, dz]) = run.at(b.at_m);
                let far = run.outer_m() + 7.;
                let mut before: Option<f32> = None;
                for i in 0..=400 {
                    let k = far * (i as f32 / 200. - 1.);
                    let (x, z) = (x + dz * k, z - dx * k);
                    let up = Vec3::new(x, 0., z);
                    let foot = (0..800)
                        .map(|s| run.reach_at(b.at_m).level + 1.6 - s as f32 * 0.01)
                        .find(|y| {
                            *y <= ground(x, z)
                                || cover.blocks(up.with_y(y + 0.005), up.with_y(y - 0.005))
                        })
                        .expect("a floor");
                    assert!(
                        before.is_none_or(|y| (foot - y).abs() < 0.3),
                        "a step to {foot} at {up:?}"
                    );
                    assert!(
                        !cover.blocks(up.with_y(foot + 0.32), up.with_y(foot + 2.3)),
                        "blocked at {up:?}"
                    );
                    assert!(
                        land.lava_at(x, z).is_none_or(|l| foot > l + 0.5),
                        "burnt at {up:?}"
                    );
                    before = Some(foot);
                }
            }
            let mut art = Art::default();
            let w = build(run, &mut art, &ground)?;
            let mut flat = engine::zfight::ZFightCheck::new();
            let (rock, foot) = (land.clone(), w.foot);
            let mut loose = engine::floating::FloatCheck::new(move |p| {
                p.y < rock.drawn_height(p.x + foot.x, p.z + foot.z)
            });
            for (name, mesh) in [
                ("basalt", &w.basalt),
                ("red", &w.red),
                ("bronze", &w.bronze),
                ("lit", &w.lit),
                ("lava", &w.melt),
            ] {
                println!("{name}: {} triangles", mesh.face_count());
                flat.add(name, mesh, Place::default());
                loose.add(name, mesh, Place::default());
            }
            let flat = flat.run();
            // Nobody sees the undersides in the joints, nor what lies inside a wall.
            let spots = flat.spots(2.);
            let buried = |s: &engine::zfight::Clash| {
                let off = |m: f64| w.foot + (s.at + s.normal * m).as_vec3();
                cover.blocks(off(0.03), off(0.05))
            };
            let seen = || spots.iter().filter(|s| s.normal.y > -0.9 && !buried(s));
            for s in seen().take(25) {
                let names = s.sources.map(|i| flat.source_name(i));
                println!(
                    "{:.2} m² at {:.2} facing {:.1}, {names:?} {:?}",
                    s.area,
                    s.at,
                    s.normal,
                    s.colors.map(engine::zfight::hex)
                );
            }
            let worst = seen().map(|s| s.area).fold(0., f64::max);
            let loose = loose.run();
            println!("{loose}");
            let hanging = loose
                .hanging()
                .filter(|i| i.size() > 0.1 && i.nearest.is_none_or(|n| n > 0.05))
                .count();
            assert!(worst < 0.05, "{worst:.2} m² flickers");
            assert_eq!(hanging, 0, "pieces hang in the air");
        }
        Ok(())
    }
}
