//! Brass Quays. Work in the town's frame, on the town worker. Trained ivy
//! only goes on shop fronts, which settlement ivy skips because of the door.
use super::super::blossom;
use super::{add_box, beam, offset, quad, Art, Street, TownPlan};
use engine::prelude::*;
use engine::settlement::building::{HouseStorey, WallSide};
use engine::settlement::fixtures::fixture_mesh_with;
use engine::settlement::town::{Fixture, FixtureKind, TownBuilding};
use solvane_areas::continent::Continent;

/// Mutate only via Garden::train on the worker, then consume via publish.
pub(super) struct Garden {
    leaves: IvyGrowth,
    strips: usize,
}

// A run of solid masonry at each end of the facade. Leave a margin for
// shutters, corner posts and leaf movement. Never bridge the entrance.
fn cheeks(width: f32, gaps: impl Iterator<Item = (f32, f32)>) -> [(f32, f32); 2] {
    let (a, b) = gaps.fold((width, 0_f32), |(a, b), (l, r)| (a.min(l), b.max(r)));
    [
        (0.12, (a - 0.36).min(2.42)),
        ((b + 0.36).max(width - 2.42), width - 0.12),
    ]
}

impl Garden {
    pub(super) fn new() -> Self {
        Self {
            leaves: IvyGrowth::new(
                Ivy {
                    reach: 1.,
                    density: 15.,
                    vines_per_m: 5.2,
                    sprig: 0.43,
                    hang: 1.65,
                    strands_per_m: 6.5,
                    color: rgb(110, 165, 61),
                },
                0xC1D3,
            ),
            strips: 0,
        }
    }

    pub(super) fn train(
        &mut self,
        s: &mut Street,
        b: &TownBuilding,
        floors: &[HouseStorey],
        origin: Vec3,
        u: Vec3,
        v: Vec3,
    ) -> EngineResult<()> {
        let out = -v;
        let rot = Mat4::from_rotation_y(out.x.atan2(out.z));
        for (i, floor) in floors.iter().enumerate() {
            let Some(w) = floor.walls.iter().find(|w| w.id == WallSide::Front) else {
                continue;
            };
            let width = (w.a1 - w.a0) as f32;
            let y = (floor.y0 - floors[0].y0) as f32;
            let h = (floor.y1 - floor.y0) as f32;
            let left = origin + u * w.a0 as f32 + v * w.b0 as f32 + Vec3::Y * y;
            // Water darkens the lower course. Exclude every opening, even
            // a low shop window, with a reveal on both sides.
            if i == 0 {
                let mut x = 0.06;
                let mut key = b.seed;
                while x < width - 0.46 {
                    key = key.wrapping_mul(1664525).wrapping_add(1013904223);
                    let span = (0.32 + (key % 41) as f32 * 0.01).min(width - x - 0.05);
                    let end = x + span;
                    if w.opens
                        .iter()
                        .all(|o| end + 0.08 < o.s0 as f32 || x - 0.08 > o.s1 as f32)
                    {
                        let base = left + u * ((x + end) * 0.5);
                        let f = Mat4::from_translation(base) * rot;
                        let rise = 0.29 + ((key >> 8) % 7) as f32 * 0.012;
                        let c = [
                            rgb(110, 82, 71),
                            rgb(166, 120, 87),
                            rgb(147, 106, 85),
                            rgb(141, 118, 94),
                        ];
                        add_box(
                            &mut s.stone,
                            &offset(f, 0., -0.035, 0.03),
                            Vec3::new(span - 0.014, rise, 0.105),
                            c[(key >> 16) as usize % 4],
                        )?;
                        if key % 5 != 0 {
                            add_box(
                                &mut s.stone,
                                &offset(f, 0., rise - 0.035, 0.045),
                                Vec3::new(span - 0.01, 0.065, 0.128),
                                rgb(185, 157, 121),
                            )?;
                        }
                    }
                    x = end;
                }
            }
            for (j, window) in w.opens.iter().enumerate() {
                if window.door || window.t0 < 0.41 {
                    continue;
                }
                let sill =
                    left + u * ((window.s0 + window.s1) * 0.5) as f32 + Vec3::Y * window.t0 as f32;
                s.runoff(
                    Mat4::from_translation(sill) * rot,
                    (window.s1 - window.s0) as f32,
                    window.t0 as f32,
                    floor.tint,
                    b.seed.rotate_left((i * 3 + j) as u32),
                )?;
            }
            if i == 0 && b.style.awning.is_none() && h > 2.65 {
                if let Some(door) = w.opens.iter().find(|o| o.door) {
                    let a = door.s0 as f32;
                    let b1 = door.s1 as f32;
                    let clear = a > 0.74
                        && b1 + 0.74 < width
                        && w.opens
                            .iter()
                            .filter(|o| !o.door)
                            .all(|o| o.s1 as f32 <= a - 0.74 || o.s0 as f32 >= b1 + 0.74);
                    if clear {
                        let top = left + u * ((a + b1) * 0.5) + Vec3::Y * door.t1 as f32;
                        s.lintel(Mat4::from_translation(top) * rot, (b1 - a) * 0.5, b.seed)?;
                    }
                }
            }
            let ends = cheeks(width, w.opens.iter().map(|o| (o.s0 as f32, o.s1 as f32)));
            for (end, (a, bound)) in ends.into_iter().enumerate() {
                let span = bound - a;
                if span < 0.58 || self.strips >= 110 {
                    continue;
                }
                let at = left + u * ((a + bound) * 0.5);
                // The trellis follows the actual wall plane on each jetty.
                // The vine starts at the plinth or a supported upper trough.
                let f = Mat4::from_translation(at) * rot;
                let start = if i == 0 {
                    let foot = (b.ground_y - b.floor_y) as f32;
                    foot.min(0.)
                } else {
                    add_box(
                        &mut s.oak,
                        &offset(f, 0., 0.04, 0.16),
                        Vec3::new(span, 0.22, 0.36),
                        rgb(192, 148, 100),
                    )?;
                    add_box(
                        &mut s.canvas,
                        &offset(f, 0., 0.22, 0.17),
                        Vec3::new(span + 0.04, 0.06, 0.38),
                        rgb(175, 106, 52),
                    )?;
                    self.leaves.hang(
                        &[
                            at - u * span * 0.45 + out * 0.33 + Vec3::Y * 0.26,
                            at + u * span * 0.45 + out * 0.33 + Vec3::Y * 0.26,
                        ],
                        out,
                    );
                    if b.seed.wrapping_add(end as u32) % 3 != 0 && span > 1.05 {
                        blossom(
                            &mut s.canvas,
                            offset(f, 0., 0.29, 0.35),
                            1.2,
                            b.seed.rotate_left(end as u32 + 1),
                        )?;
                    }
                    0.23
                };
                for k in [-1., 1.] {
                    add_box(
                        &mut s.oak,
                        &offset(f, k * span * 0.32, start, 0.053),
                        Vec3::new(0.048, h - start - 0.27, 0.07),
                        rgb(171, 128, 81),
                    )?;
                }
                for j in 0..4 {
                    let y = start + (h - start - 0.35) * (j as f32 + 0.5) / 4.;
                    add_box(
                        &mut s.oak,
                        &offset(f, 0., y, 0.085),
                        Vec3::new(span * 0.89, 0.054, 0.045),
                        rgb(209, 168, 104),
                    )?;
                }
                self.leaves.climb(
                    at + Vec3::Y * start + out * 0.095,
                    u,
                    out,
                    span,
                    h - start - 0.16,
                );
                self.strips += 1;
            }
            // Trailing baskets between the upper windows soften long shop rows.
            if (i == 0 && b.floor_y - b.ground_y < 1.15) || i > 2 || self.strips >= 110 {
                continue;
            }
            for (j, o) in w.opens.iter().enumerate() {
                if o.door || o.t0 < 0.58 || (j as u32 ^ b.seed) % 3 == 0 || self.strips >= 110 {
                    continue;
                }
                let p = left + u * ((o.s0 + o.s1) * 0.5) as f32 + Vec3::Y * (o.t0 as f32 - 0.17);
                let f = Mat4::from_translation(p) * rot;
                let width = ((o.s1 - o.s0) as f32 + 0.24).min(1.65);
                add_box(
                    &mut s.oak,
                    &offset(f, 0., -0.11, 0.19),
                    Vec3::new(width, 0.2, 0.42),
                    rgb(187, 121, 68),
                )?;
                for side in [-1., 1.] {
                    add_box(
                        &mut s.canvas,
                        &offset(f, side * (width * 0.5 - 0.19), -0.13, 0.2),
                        Vec3::new(0.07, 0.24, 0.45),
                        rgb(65, 118, 101),
                    )?;
                }
                self.leaves.hang(
                    &[
                        p - u * width * 0.45 + out * 0.4 + Vec3::Y * 0.12,
                        p + u * width * 0.45 + out * 0.4 + Vec3::Y * 0.12,
                    ],
                    out,
                );
                blossom(
                    &mut s.canvas,
                    offset(f, 0., 0.14, 0.41),
                    0.84,
                    b.seed.rotate_left(j as u32),
                )?;
                self.strips += 1;
            }
        }
        Ok(())
    }

    pub(super) fn publish(self, art: &mut Art, at: Place) -> EngineResult<()> {
        if self.strips > 0 {
            art.ivy(self.leaves.build()?, at);
        }
        Ok(())
    }
}

// Engine seats the complete fixture against the lowest ground under its feet.
// Read that result on the worker, including the quay override and sack positions.
fn seated(f: &Fixture, height: &dyn Fn(f64, f64) -> f64) -> f32 {
    // The first thing drawn is the counter (the well's own ring). A sack beside
    // it may slump lower: how high the first corner stands over the bare
    // fixture's foot tells where that foot is in the dressed one.
    let drawn = |dressed: bool| {
        fixture_mesh_with(
            std::slice::from_ref(f),
            height,
            [f.x, 0., f.z],
            true,
            dressed,
            &|_, _| true,
        )
        .position
    };
    let (bare, dressed) = (drawn(false), drawn(true));
    let foot = (bare.iter().map(|p| p[1])).fold(f32::INFINITY, f32::min);
    dressed[0][1] - (bare[0][1] - foot)
}

impl Street {
    pub(super) fn stalls(&mut self, plan: &TownPlan, land: &Continent) -> EngineResult<()> {
        let height = |x: f64, z: f64| {
            plan.harbour
                .as_ref()
                .and_then(|h| h.floor(x, z))
                .unwrap_or_else(|| land.height(x as f32, z as f32) as f64)
        };
        for f in &plan.fixtures {
            if !matches!(
                f.kind,
                FixtureKind::Well | FixtureKind::Stall | FixtureKind::Fishstall
            ) {
                continue;
            }
            let at = Vec3::new(
                (f.x - plan.centre[0]) as f32,
                seated(f, &height),
                (f.z - plan.centre[1]) as f32,
            );
            let frame = Mat4::from_translation(at) * Mat4::from_rotation_y(-f.yaw as f32);
            if f.kind == FixtureKind::Well {
                self.well(frame)?;
            } else {
                self.fit_counter(frame, f.kind == FixtureKind::Fishstall, f.id)?;
            }
        }
        Ok(())
    }

    // Rain tracks start under the sill ends. A few have taken the wash
    // off in steps, exposing short, staggered courses of warm clay brick.
    // Stay inside the window's own bay even beside a deep shop door.
    fn runoff(
        &mut self,
        f: Mat4,
        width: f32,
        drop: f32,
        tint: [u8; 3],
        seed: u32,
    ) -> EngineResult<()> {
        if width < 0.55 || drop < 0.41 {
            return Ok(());
        }
        let side = if seed & 1 == 0 { -1. } else { 1. };
        for j in 0..7 {
            let hash = seed.rotate_left(4 * j);
            let edge = if j < 4 { side } else { -side };
            let x = edge * (width * 0.47 - (j % 4) as f32 * 0.057);
            let depth = drop.min(1.35) * (0.32 + (hash % 63) as f32 * 0.01);
            let k = 0.49 + ((hash >> 8) % 33) as f32 * 0.01;
            let [r, g, b] = tint.map(|c| (c as f32 * k) as u8);
            let point = |dx, h| Vec3::new(x + dx, h, 0.017);
            quad(
                &mut self.canvas,
                &f,
                [
                    point(-0.027, -0.02),
                    point(0.027, -0.02),
                    point(0.014, -depth * 0.84),
                    point(-0.001, -depth),
                ],
                Vec3::Z,
                rgb(r, g, b),
            )?;
        }
        if seed % 3 != 1 && width > 0.9 && drop > 0.62 {
            let brick = [rgb(151, 81, 49), rgb(200, 125, 68), rgb(112, 63, 48)];
            // Irregular lime mortar backing behind the broken wash.
            let m = |x, y: f32| Vec3::new(x * side, -y, 0.024);
            quad(
                &mut self.canvas,
                &f,
                [m(-0.3, 0.09), m(0.42, 0.12), m(0.36, 0.58), m(-0.06, 0.46)],
                Vec3::Z,
                rgb(158, 133, 101),
            )?;
            for (j, (dx, y, w)) in [
                (0.24, 0.27, 0.30),
                (-0.05, 0.27, 0.25),
                (0.12, 0.40, 0.32),
                (0.21, 0.53, 0.19),
            ]
            .into_iter()
            .enumerate()
            {
                add_box(
                    &mut self.stone,
                    &offset(f, dx * side, -y, 0.012),
                    Vec3::new(w, 0.111, 0.05),
                    brick[(seed as usize + j) % 3],
                )?;
            }
        }
        Ok(())
    }

    // The traders use a bracket above the lintel. Backboards, hooks and
    // hanging pots are outboard of the jambs. Nothing crosses the threshold.
    fn lintel(&mut self, f: Mat4, half: f32, seed: u32) -> EngineResult<()> {
        let oak = rgb(213, 160, 103);
        let brass = rgb(228, 167, 74);
        let dye = [rgb(43, 117, 106), rgb(141, 48, 29), rgb(52, 89, 120)][seed as usize % 3];
        let at = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
        let span = half + 0.62;
        add_box(
            &mut self.oak,
            &offset(f, 0., 0.08, 0.12),
            Vec3::new(2. * span, 0.18, 0.31),
            oak,
        )?;
        for side in [-1., 1.] {
            let x = (half + 0.37) * side;
            add_box(
                &mut self.oak,
                &offset(f, x, -1.34, 0.08),
                Vec3::new(0.16, 1.56, 0.19),
                oak,
            )?;
            beam(
                &mut self.oak,
                at(x, -0.36, 0.12),
                at(x, 0.13, 0.6),
                0.081,
                oak,
            )?;
            add_box(
                &mut self.canvas,
                &offset(f, x, 0.09, 0.36),
                Vec3::new(0.115, 0.11, 0.78),
                brass,
            )?;
            let pot = offset(f, x, -0.92, 0.54);
            for dz in [-0.16, 0.16] {
                beam(
                    &mut self.canvas,
                    at(x, 0.15, 0.54),
                    at(x, -0.68, 0.54 + dz),
                    0.023,
                    brass,
                )?;
            }
            for (y, rise, w, c) in [
                (0., 0.14, 0.24, dye),
                (0.14, 0.16, 0.36, dye),
                (0.27, 0.055, 0.4, brass),
            ] {
                crate::land::add_cylinder(
                    &mut self.canvas,
                    &offset(pot, 0., y, 0.),
                    Vec3::new(w, rise, w),
                    c,
                )?;
            }
            let p = at(x, -0.58, 0.54);
            for k in -2..=2 {
                let t = k as f32 * 0.63;
                let tip = p + f.transform_vector3(Vec3::new(0.22 * t.sin(), 0.28 * t.cos(), 0.09));
                beam(
                    &mut self.canvas,
                    p - Vec3::Y * 0.08,
                    tip,
                    0.054,
                    rgb(104, 136, 51),
                )?;
            }
            // Only the central tendrils trail over the pot.
            blossom(
                &mut self.canvas,
                offset(pot, 0., 0.35, 0.13) * Mat4::from_scale(Vec3::new(0.54, 0.83, 1.)),
                0.74,
                seed,
            )?;
        }
        let board = offset(f, 0., 0.16, 0.31);
        self.canvas.append_translated(
            &Mesh::cylinder(
                at(0., 0.16, 0.28),
                f.transform_vector3(Vec3::Z),
                0.285,
                0.09,
                16,
                dye,
            )?,
            Vec3::ZERO,
        )?;
        super::compass(&mut self.canvas, &offset(board, 0., 0., 0.018), 0.26)
    }

    fn well(&mut self, f: Mat4) -> EngineResult<()> {
        let at = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
        let bronze = rgb(205, 119, 51);
        let gold = rgb(239, 177, 73);
        let patina = rgb(53, 134, 116);
        let rope = rgb(204, 167, 116);
        // The beam and bucket belong to the well fixture. Give it a wound
        // drum, a line reaching the bucket, braces and a copper ridge.
        beam(
            &mut self.canvas,
            at(0., 1.4, 0.),
            at(0., 1.65, 0.),
            0.04,
            rope,
        )?;
        let axis = f.transform_vector3(Vec3::Z);
        for k in -4_i32..=4 {
            let p = at(0., 1.65, k as f32 * 0.049);
            self.canvas.append_translated(
                &Mesh::cylinder(
                    p,
                    axis,
                    if k.abs() == 4 { 0.146 } else { 0.107 },
                    0.046,
                    10,
                    if k.abs() == 4 { bronze } else { rope },
                )?,
                Vec3::ZERO,
            )?;
        }
        beam(
            &mut self.canvas,
            at(0., 2.61, -1.),
            at(0., 2.61, 1.),
            0.087,
            bronze,
        )?;
        for side in [-1., 1.] {
            let z = side * 0.72;
            for x in [-0.65, 0.65] {
                beam(
                    &mut self.oak,
                    at(0., 1.73, z),
                    at(x * 0.84, 2.2, z),
                    0.072,
                    rope,
                )?;
                beam(
                    &mut self.canvas,
                    at(x, 2.15, side * 0.95),
                    at(0., 2.6, side * 0.95),
                    0.063,
                    bronze,
                )?;
            }
            for y in [0.81, 1.49, 1.81, 2.08] {
                add_box(
                    &mut self.canvas,
                    &offset(f, 0., y, z),
                    Vec3::new(0.19, 0.054, 0.19),
                    gold,
                )?;
            }
            let eave = side * 0.65;
            beam(
                &mut self.canvas,
                at(eave, 2.15, -0.95),
                at(eave, 2.15, 0.95),
                0.088,
                patina,
            )?;
            for k in 0..5 {
                let z = -0.95 + k as f32 * 0.38;
                let tip = Vec3::new(eave, 1.89 + 0.07 * (k % 2) as f32, z + 0.19);
                self.cloth(
                    f,
                    [
                        Vec3::new(eave, 2.16, z),
                        Vec3::new(eave, 2.16, z + 0.38),
                        tip + Vec3::Z * 0.045,
                        tip - Vec3::Z * 0.045,
                    ],
                    if k % 2 == 0 { patina } else { gold },
                )?;
            }
        }
        Ok(())
    }

    /// The frame follows the existing pitch. +X faces customers. Everything
    /// stays inside the canopy, leaving the two side posts free for vendors.
    fn fit_counter(&mut self, f: Mat4, fish: bool, id: usize) -> EngineResult<()> {
        let (end, rear, h) = if fish {
            (1.2, -1.35, 1.85)
        } else {
            (1.3, -1.55, 1.95)
        };
        let dye = [
            rgb(46, 125, 124),
            rgb(184, 52, 32),
            rgb(236, 156, 52),
            rgb(70, 102, 142),
        ][id % 4];
        let oak = rgb(223, 177, 116);
        let edge = rgb(252, 193, 90);
        let dark = rgb(70, 46, 34);
        let at = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
        let side = if id % 2 == 0 { -1. } else { 1. };
        // The tall end pole marks the counter above the crowd. The tilted
        // split tail attaches to a crossbar at the back of the canopy.
        let z = side * end;
        let pole = h + 1.23;
        beam(
            &mut self.oak,
            at(rear, h + 0.12, z),
            at(rear, pole, z),
            0.065,
            oak,
        )?;
        beam(
            &mut self.canvas,
            at(rear - 0.05, pole - 0.11, z),
            at(rear + 0.62, pole - 0.11, z),
            0.047,
            edge,
        )?;
        let p =
            |x: f32, y: f32| Vec3::new(rear + x, pole - y, z + 0.049 * (x * 13. + y * 4.).sin());
        for i in 0..6 {
            let a = 0.045 + 0.09 * i as f32;
            let b = a + 0.09;
            let tip = |x: f32| p(x, 0.65 + 0.62 * (x - 0.315).abs());
            self.cloth(
                f,
                [p(a, 0.11), p(b, 0.11), tip(b), tip(a)],
                if i == 0 || i == 5 { edge } else { dye },
            )?;
        }
        // Uneven slats, two worn brass bands and a small woven apron.
        for j in 0..12 {
            let z = j as f32 * 0.195 - 1.0725;
            let sun = ((j + id) % 5) as f32 * 0.062;
            add_box(
                &mut self.oak,
                &offset(f, 0.417, 0.048, z),
                Vec3::new(0.048, 0.84, 0.19),
                oak.lerp(dark, sun),
            )?;
        }
        // The upper band runs up into the shelf.
        for y in [0.09, 0.845] {
            add_box(
                &mut self.canvas,
                &offset(f, 0.45, y, 0.),
                Vec3::new(0.055, 0.055, 2.4),
                edge,
            )?;
        }
        let cloth = offset(f, 0.49, 0.9, side * 0.25);
        for i in 0..8 {
            let a = (i as f32 - 4.) * 0.115;
            let b = a + 0.115;
            let pt = |z: f32, t: f32| {
                Vec3::new(
                    0.016 * (z * 27.).cos() + 0.015 * t,
                    -t * (0.39 + 0.074 * (z * 7.).cos()),
                    z,
                )
            };
            self.cloth(
                cloth,
                [pt(a, 0.), pt(b, 0.), pt(b, 1.), pt(a, 1.)],
                if i == 1 || i == 6 { edge } else { dye },
            )?;
        }
        add_box(
            &mut self.oak,
            &offset(f, 0.445, 0.89, 0.),
            Vec3::new(0.146, 0.047, 2.42),
            oak,
        )?;

        // Rails between the awning uprights. A dyed windbreak on one end
        // shields the hanging stock. Cloth has folds, a sag and a woven hem.
        for z in [-end, end] {
            beam(
                &mut self.oak,
                at(rear, h + 0.19, z),
                at(0.45, h - 0.09, z),
                0.072,
                oak,
            )?;
            for y in [0.65, 1.22, h - 0.16] {
                add_box(
                    &mut self.canvas,
                    &offset(f, 0.45, y, z),
                    Vec3::new(0.137, 0.067, 0.132),
                    edge,
                )?;
            }
        }
        let drape = |t: f32, v: f32| {
            Vec3::new(
                rear + (0.45 - rear) * t,
                h + 0.18 - 0.28 * t - v * (0.92 + 0.14 * (t * 5.).sin()),
                side * (end + 0.041 * (t * 28.).sin()),
            )
        };
        for j in 0..12 {
            let a = j as f32 / 12.;
            let b = (j + 1) as f32 / 12.;
            for (p, q, c) in [
                (0., 0.87, if j % 4 == 0 { rgb(240, 198, 134) } else { dye }),
                (0.87, 0.92, edge),
                (0.92, 1., dye),
            ] {
                self.cloth(f, [drape(a, p), drape(b, p), drape(b, q), drape(a, q)], c)?;
            }
        }
        let rail = h - 0.18;
        beam(
            &mut self.oak,
            at(0.45, rail, -end),
            at(0.45, rail, end),
            0.076,
            oak,
        )?;
        // Caged lantern on the sheltered end. Only a luminous pane, no light.
        let z = side * (end - 0.17);
        let y = rail - 0.44;
        beam(
            &mut self.canvas,
            at(0.45, rail, z),
            at(0.45, y + 0.28, z),
            0.027,
            dark,
        )?;
        add_box(
            &mut self.amber,
            &offset(f, 0.45, y, z),
            Vec3::new(0.145, 0.26, 0.145),
            rgb(255, 178, 61),
        )?;
        for dy in [-0.03, 0.26] {
            add_box(
                &mut self.canvas,
                &offset(f, 0.45, y + dy, z),
                Vec3::new(0.21, 0.039, 0.21),
                edge,
            )?;
        }
        for x in [0.376, 0.524] {
            for dz in [-0.074, 0.074] {
                add_box(
                    &mut self.canvas,
                    &offset(f, x, y, z + dz),
                    Vec3::new(0.02, 0.26, 0.02),
                    dark,
                )?;
            }
        }
        // Dried silver catch or strings of peppers under one side of the
        // lintel. Keep the centre open for talking across the counter.
        for n in 0..4 {
            let z = -side * (end - 0.17 - n as f32 * 0.151);
            let top = rail - 0.08 - (n % 3) as f32 * 0.056;
            let p = at(0.45, top, z);
            beam(&mut self.canvas, at(0.45, rail, z), p, 0.019, edge)?;
            let colors = if fish {
                [rgb(150, 198, 194), rgb(90, 142, 163)]
            } else {
                [rgb(245, 80, 23), rgb(254, 165, 32)]
            };
            for j in 0..if fish { 1 } else { 4 } {
                let b = p - Vec3::Y * j as f32 * 0.069;
                let tip = b - Vec3::Y * if fish { 0.26 } else { 0.105 };
                let d = f.transform_vector3(Vec3::new(
                    0.026,
                    0.,
                    if j % 2 == 0 { 0.048 } else { -0.05 },
                ));
                let c = colors[(id + j + n) % 2];
                let mid = b.lerp(tip, 0.42);
                let up = Vec3::Y * 0.017;
                self.cloth(Mat4::IDENTITY, [b + up, mid + d, tip, mid - d * 0.58], c)?;
                if fish {
                    self.cloth(
                        Mat4::IDENTITY,
                        [b - d * 0.12, b + d * 0.12, b + up * 4. + d, b + up * 4. - d],
                        c,
                    )?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rain_and_spalled_masonry_stop_inside_the_sill_bay() {
        for seed in 0..6 {
            let mut s = Street::default();
            s.runoff(Mat4::IDENTITY, 1., 0.7, [180, 150, 110], seed)
                .unwrap();
            assert!(s.canvas.face_count() > 0);
            for mesh in [&s.canvas, &s.stone] {
                if let Some((lo, hi)) = mesh.bounds() {
                    assert!(lo.y >= -0.7 && hi.y <= 0. && lo.x >= -0.5 && hi.x <= 0.5);
                    assert!(hi.z <= 0.04);
                }
            }
        }
    }

    #[test]
    fn market_wares_keep_the_seller_and_shoppers_clear() {
        for fish in [false, true] {
            for id in 0..2 {
                let mut s = Street::default();
                s.fit_counter(Mat4::IDENTITY, fish, id).unwrap();
                for mesh in [&s.canvas, &s.oak, &s.amber] {
                    let (lo, hi) = mesh.bounds().unwrap();
                    assert!(lo.y >= 0. && hi.y <= 3.25 && hi.x <= 0.6 && lo.x >= -1.65);
                    assert!(lo.z >= -1.39 && hi.z <= 1.39);
                    assert!(mesh.face_count() < 450);
                }
            }
        }
    }

    #[test]
    fn well_trimmings_stay_inside_the_gable_and_above_the_rim() {
        let mut s = Street::default();
        s.well(Mat4::IDENTITY).unwrap();
        for m in [&s.canvas, &s.oak] {
            let (lo, hi) = m.bounds().unwrap();
            assert!(lo.x >= -0.72 && hi.x <= 0.72 && lo.z >= -1.06 && hi.z <= 1.06);
            assert!(lo.y > 0.75 && hi.y < 2.7);
        }
    }

    #[test]
    fn trellises_leave_the_outer_openings_and_an_empty_strip_clear() {
        let ends = cheeks(9., [(6., 7.), (1.2, 3.), (4., 5.)].into_iter());
        assert!(ends[0].1 <= 0.85 && ends[1].0 >= 7.35);
        assert!(cheeks(6., [(0., 6.)].into_iter())
            .iter()
            .all(|(a, b)| b <= a));
    }
}
