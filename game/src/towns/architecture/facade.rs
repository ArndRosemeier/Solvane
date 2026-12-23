//! Curved outer walls built around the exact openings of the weather-tight
//! inner rooms. A wall sweeps through a quarter turn at each free corner.
//! Shared sides stop flush at the neighbouring plot. Where a row ends, the
//! wall goes round the side that shows.
use super::{crown::rib, Batch, Style};
use engine::{
    prelude::*,
    settlement::{
        building::{FreeStretch, HouseShape, HouseStorey, HouseWall, WallOpening, WallSide},
        town::TownBuilding,
    },
};
use std::f32::consts::FRAC_PI_2;

const Y: Vec3 = Vec3::Y;

/// Local metres from the start of an Engine wall, including reversed walls.
pub(super) struct Plane {
    pub origin: Vec3,
    pub along: Vec3,
    pub out: Vec3,
    pub len: f32,
}

impl Plane {
    pub(super) fn new(w: &HouseWall, base: Vec3, u: Vec3, v: Vec3) -> Self {
        let edge = u * (w.a1 - w.a0) as f32 + v * (w.b1 - w.b0) as f32;
        let along = edge.normalize();
        Self {
            origin: base + u * w.a0 as f32 + v * w.b0 as f32,
            along,
            out: u * along.dot(v) - v * along.dot(u),
            len: edge.length(),
        }
    }
}

struct Wall {
    origin: Vec3,
    along: Vec3,
    out: Vec3,
    len: f32,
    height: f32,
    skirt: f32,
    /// Its start and its end are closed. Not where the shell sweeps round a
    /// corner: a cap would lie unseen in the plane of the next wall.
    capped: [bool; 2],
    /// It sweeps round the corner at its end.
    turns: bool,
    crystal: bool,
    upper: bool,
    last: bool,
}

impl Wall {
    fn radius(&self, t: f32) -> f32 {
        projection(t, self.crystal, self.upper, self.last)
    }
}

pub(super) fn projection(t: f32, crystal: bool, upper: bool, last: bool) -> f32 {
    let root = (1. - 4. * t).clamp(0., 1.);
    let flare = ((t - 0.49) / 0.51).clamp(0., 1.);
    let belly = if crystal {
        0.
    } else {
        0.06 * (t * 6.).sin().max(0.)
    };
    0.125
        + belly
        + root * root * if upper { 0.22 } else { 0.205 }
        + flare * flare * if last { 0.76 } else { 0.22 }
}

impl Wall {
    fn pos(&self, s: f32, t: f32) -> Vec3 {
        self.origin + self.along * s + self.out * self.radius(t) + Y * (t * self.height)
    }

    fn rows(&self, bottom: f32, top: f32) -> Vec<f32> {
        let mut rows = vec![bottom];
        for t in [0., 0.105, 0.26, 0.49, 0.68, 0.82, 0.92] {
            if t > bottom + 0.001 && t < top - 0.001 {
                rows.push(t);
            }
        }
        rows.push(top);
        rows
    }

    fn color(&self, t: f32) -> Color {
        let (low, high) = if self.crystal {
            (rgb(89, 157, 166), rgb(250, 246, 218))
        } else {
            (rgb(99, 60, 35), rgb(241, 183, 102))
        };
        low.lerp(high, (t * 3.5 + 0.24).clamp(0., 1.))
    }

    // One uninterrupted stretch beside, above or below a real opening.
    fn panel(
        &self,
        m: &mut Mesh,
        left: f32,
        right: f32,
        bottom: f32,
        top: f32,
    ) -> EngineResult<()> {
        if right - left < 0.001 || top - bottom < 0.001 {
            return Ok(());
        }
        for pair in self.rows(bottom, top).windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let p = |s, t| self.pos(s, t);
            face(
                m,
                [p(left, a), p(left, b), p(right, b), p(right, a)],
                self.color((a + b) * 0.5),
            )?;
        }
        if self.last && top == 1. {
            let cap = |s| self.origin + self.along * s + Y * self.height;
            face(
                m,
                [
                    self.pos(left, 1.),
                    cap(left),
                    cap(right),
                    self.pos(right, 1.),
                ],
                self.color(1.),
            )?;
        }
        Ok(())
    }

    fn corner(&self, m: &mut Mesh) -> EngineResult<()> {
        let center = self.origin + self.along * self.len;
        let ring = |k: usize, t: f32| {
            let (s, c) = (k as f32 * FRAC_PI_2 / 6.).sin_cos();
            center + (self.out * c + self.along * s) * self.radius(t) + Y * t * self.height
        };
        let rows = self.rows(-self.skirt, 1.);
        for k in 0..6 {
            for pair in rows.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                face(
                    m,
                    [ring(k, a), ring(k, b), ring(k + 1, b), ring(k + 1, a)],
                    self.color((a + b) * 0.5),
                )?;
            }
            if !self.last {
                continue;
            }
            let top = center + Y * self.height;
            let ids = [top, ring(k + 1, 1.), ring(k, 1.)].map(|p| m.add_point(p));
            let [a, b, c] = ids;
            let (a, b, c) = (a?, b?, c?);
            for id in [a, b, c] {
                m.set_point_color(id, self.color(1.))?;
            }
            m.add_triangle(a, b, c)?;
        }
        let stem = if self.crystal {
            rgb(255, 235, 182)
        } else {
            rgb(137, 82, 43)
        };
        // A finger below the shell's foot, clear of the underside of a row's end.
        let sunk = (self.skirt * self.height).max(0.012);
        let side = (self.along - self.out).normalize();
        let outward = (self.along + self.out).normalize();
        for sign in [-1., 1.] {
            let d = side * sign;
            let foot = if sign < 0. {
                self.pos(self.len - 0.48, 0.)
            } else {
                ring(6, 0.) - self.out * 0.48
            };
            let node = ring(3, 0.43) + outward * 0.09;
            let bend = ring(3, 0.72) + outward * 0.18 + d * 0.15;
            let end = if sign < 0. {
                self.pos(self.len - 0.8, 1.)
            } else {
                ring(6, 1.) + self.out * (-0.8)
            };
            rib(
                m,
                [
                    (foot - Y * sunk, 0.16),
                    (foot + Y * 0.10, 0.18),
                    (ring(3, 0.19) + d * 0.23 + outward * 0.08, 0.135),
                    (node, 0.12),
                    (bend, 0.13),
                    (bend.lerp(end, 0.55) + Y * 0.13, 0.17),
                    (end, 0.08),
                ],
                stem,
            )?;
        }
        let point = |i| ring(3, i) + outward * 0.065;
        rib(
            m,
            [
                (point(0.), 0.22),
                (point(0.28), 0.14),
                (point(0.53), 0.105),
                (point(0.76), 0.135),
                (point(0.90), 0.155),
                (point(1.), 0.19),
            ],
            stem,
        )
    }

    // Bow out each clear bay into a tall petal. The coloured centre runs
    // up a raised spine. The two sides turn independently towards the light.
    fn bay(&self, m: &mut Mesh, l: f32, r: f32) -> EngineResult<()> {
        self.panel(m, l, r, -self.skirt, 1.)?;
        let width = r - l;
        if width < 1.18 {
            return Ok(());
        }
        let count = (width / 2.95).ceil() as usize;
        let span = width / count as f32;
        let half = (span * 0.41 - 0.09).min(1.05);
        let (dark, light, trim) = if self.crystal {
            (rgb(23, 89, 113), rgb(104, 199, 206), rgb(238, 193, 97))
        } else {
            (rgb(63, 80, 40), rgb(167, 189, 78), rgb(155, 87, 36))
        };
        for i in 0..count {
            let mid = l + span * (i as f32 + 0.5);
            let section = if self.crystal {
                [
                    (0.07, 0.07),
                    (0.17, 0.58),
                    (0.35, 0.96),
                    (0.49, 1.),
                    (0.68, 0.77),
                    (0.82, 0.37),
                    (0.92, 0.025),
                ]
            } else {
                [
                    (0.07, 0.06),
                    (0.17, 0.44),
                    (0.35, 0.83),
                    (0.49, 1.),
                    (0.68, 0.92),
                    (0.82, 0.57),
                    (0.92, 0.025),
                ]
            };
            let spine = section.map(|(t, w)| {
                let skew = if self.crystal {
                    0.
                } else {
                    (t - 0.5) * half * 0.51
                };
                self.pos(mid + skew, t) + self.out * (0.059 + 0.16 * w)
            });
            for sign in [-1., 1.] {
                let rim = std::array::from_fn::<_, 7, _>(|j| {
                    let (_, w) = section[j];
                    spine[j] + self.along * sign * half * w - self.out * 0.16 * w
                });
                for j in 0..6 {
                    let mut q = [spine[j], spine[j + 1], rim[j + 1], rim[j]];
                    if sign < 0. {
                        q.reverse();
                    }
                    face(
                        m,
                        q,
                        dark.lerp(light, if j < 3 { 0.19 * j as f32 } else { 0.82 }),
                    )?;
                }
                let radius = if self.crystal { 0.039 } else { 0.074 };
                rib(m, rim.map(|p| (p, radius)), trim)?;
                if self.crystal {
                    rib(
                        m,
                        [
                            (spine[1], 0.025),
                            (spine[2].lerp(rim[2], 0.56) + self.out * 0.016, 0.024),
                            (rim[4], 0.019),
                        ],
                        trim,
                    )?;
                } else {
                    for j in 1..4 {
                        rib(
                            m,
                            [
                                (spine[j], 0.027),
                                (spine[j].lerp(rim[j + 1], 0.65) + self.out * 0.034, 0.019),
                                (rim[j + 1], 0.01),
                            ],
                            rgb(201, 165, 73),
                        )?;
                    }
                }
            }
            rib(m, spine.map(|p| (p, 0.028)), trim)?;
        }
        Ok(())
    }

    // Closes the shell where it stops flush at a neighbour.
    fn cap(&self, m: &mut Mesh, at_end: bool) -> EngineResult<()> {
        let s = if at_end { self.len } else { 0. };
        let inside = |t: f32| self.origin + self.along * s + Y * (self.height * t);
        for pair in self.rows(-self.skirt, 1.).windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let mut q = [self.pos(s, a), self.pos(s, b), inside(b), inside(a)];
            if !at_end {
                q.reverse();
            }
            face(m, q, self.lining())?;
        }
        Ok(())
    }

    fn lining(&self) -> Color {
        if self.crystal {
            rgb(162, 200, 196)
        } else {
            rgb(134, 81, 39)
        }
    }

    // Splayed reveals return the curved exterior to the old window frame.
    fn reveal(&self, m: &mut Mesh, l: f32, r: f32, bottom: f32, top: f32) -> EngineResult<()> {
        let lining = self.lining();
        // Splayed a finger into the opening, over the edge of the window's frame.
        let e = 0.014;
        let (up, down) = (top - e / self.height, bottom + e / self.height);
        let inside = |s: f32, t: f32| {
            let s = s.clamp(l + e, r - e);
            let t = if bottom > 0. {
                t.clamp(down, up)
            } else {
                t.min(up)
            };
            self.origin + self.along * s + Y * (self.height * t)
        };
        for pair in self.rows(bottom, top).windows(2) {
            let (a, b) = (pair[0], pair[1]);
            face(
                m,
                [self.pos(l, a), self.pos(l, b), inside(l, b), inside(l, a)],
                lining,
            )?;
            face(
                m,
                [inside(r, a), inside(r, b), self.pos(r, b), self.pos(r, a)],
                lining,
            )?;
        }
        face(
            m,
            [
                inside(l, top),
                self.pos(l, top),
                self.pos(r, top),
                inside(r, top),
            ],
            lining,
        )?;
        if bottom > 0. {
            face(
                m,
                [
                    self.pos(l, bottom),
                    inside(l, bottom),
                    inside(r, bottom),
                    self.pos(r, bottom),
                ],
                lining,
            )?;
        }
        Ok(())
    }
}

fn face(m: &mut Mesh, points: [Vec3; 4], color: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&points, 0.);
    let [a, b, c, d] = points.map(|p| {
        let id = m.add_point(p)?;
        m.set_point_color(id, color)?;
        Ok::<_, EngineError>(id)
    });
    m.add_quad(a?, b?, c?, d?)
}

/// A stretch that begins or stops this near a corner (m) reaches it.
const NEAR: f64 = 0.3;

/// Whether the side wall that begins where `w` stops shows from there on.
fn shows_past_the_end(
    w: &HouseWall,
    level: &HouseStorey,
    storey: usize,
    free: &[FreeStretch],
) -> bool {
    let next = (level.walls.iter()).find(|n| (n.a0 - w.a1).hypot(n.b0 - w.b1) < 0.01);
    next.is_some_and(|n| {
        (free.iter()).any(|s| s.storey == storey && s.side == n.id && s.from < NEAR)
    })
}

/// Whether the side wall that stops where `w` begins shows up to there.
fn shows_before_the_start(
    w: &HouseWall,
    level: &HouseStorey,
    storey: usize,
    free: &[FreeStretch],
) -> bool {
    let before = (level.walls.iter()).find(|n| (n.a1 - w.a0).hypot(n.b1 - w.b0) < 0.01);
    before.is_some_and(|n| {
        let len = (n.a1 - n.a0).hypot(n.b1 - n.b0);
        (free.iter()).any(|s| s.storey == storey && s.side == n.id && s.to > len - NEAR)
    })
}

impl Batch {
    /// `free`: the stretches of a row house's side walls that show.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn facade(
        &mut self,
        style: Style,
        b: &TownBuilding,
        shell: &HouseShape,
        base: Vec3,
        u: Vec3,
        v: Vec3,
        free: &[FreeStretch],
    ) -> EngineResult<()> {
        for (storey, level) in shell.storeys.iter().enumerate() {
            for w in &level.walls {
                let plane = Plane::new(w, base + Y * level.y0 as f32, u, v);
                let h = (level.y1 - level.y0) as f32;
                let turns = !b.attached || shows_past_the_end(w, level, storey, free);
                let wall = Wall {
                    origin: plane.origin,
                    along: plane.along,
                    out: plane.out,
                    len: plane.len,
                    height: h,
                    skirt: if level.y0 == 0. {
                        ((b.floor_y - b.ground_y) as f32 + 0.3).max(0.1) / h
                    } else {
                        0.
                    },
                    crystal: style == Style::Crystal,
                    capped: [
                        b.attached && !shows_before_the_start(w, level, storey, free),
                        !turns,
                    ],
                    turns,
                    upper: level.y0 > 0.,
                    last: level.y1 == shell.top,
                };
                if b.attached && matches!(w.id, WallSide::Left | WallSide::Right) {
                    let here = free.iter().filter(|s| s.storey == storey && s.side == w.id);
                    for stretch in here {
                        self.row_end(&wall, &w.opens, stretch)?;
                    }
                    continue;
                }
                self.wall(&wall, &w.opens)?;
            }
        }
        Ok(())
    }

    /// The part of a side wall that shows, as a wall of its own.
    fn row_end(
        &mut self,
        wall: &Wall,
        openings: &[WallOpening],
        stretch: &FreeStretch,
    ) -> EngineResult<()> {
        let from = if stretch.from < NEAR {
            0.
        } else {
            stretch.from
        };
        let whole = stretch.to > f64::from(wall.len) - NEAR;
        let to = if whole {
            f64::from(wall.len)
        } else {
            stretch.to
        };
        let part = Wall {
            origin: wall.origin + wall.along * from as f32,
            len: (to - from) as f32,
            capped: [from > 0., !whole],
            turns: whole,
            ..*wall
        };
        let holes: Vec<WallOpening> = (openings.iter())
            .filter(|o| o.s0 > from && o.s1 < to)
            .map(|o| WallOpening {
                s0: o.s0 - from,
                s1: o.s1 - from,
                ..*o
            })
            .collect();
        self.wall(&part, &holes)?;
        if part.upper {
            // Seen from below where only a lower neighbour's roof is under it.
            let m = if part.crystal {
                &mut self.frame
            } else {
                &mut self.wood
            };
            let inner = |s: f32| part.origin + part.along * s;
            face(
                m,
                [
                    part.pos(0., 0.),
                    part.pos(part.len, 0.),
                    inner(part.len),
                    inner(0.),
                ],
                part.color(0.),
            )?;
        }
        Ok(())
    }

    fn wall(&mut self, wall: &Wall, openings: &[WallOpening]) -> EngineResult<()> {
        let mut holes = openings.to_vec();
        holes.sort_by(|a, b| a.s0.total_cmp(&b.s0));
        let m = if wall.crystal {
            &mut self.frame
        } else {
            &mut self.wood
        };
        let mut start = 0.;
        let lower = -wall.skirt;
        for o in holes {
            let (l, r) = (o.s0 as f32, o.s1 as f32);
            let (bottom, top) = (o.t0 as f32 / wall.height, o.t1 as f32 / wall.height);
            wall.bay(m, start, l)?;
            wall.panel(m, l, r, top, 1.)?;
            // Return to the original threshold below the door. Keep
            // the steps and the full entrance width clear.
            if !o.door {
                wall.panel(m, l, r, lower, bottom)?;
            } else if lower < 0. {
                let edge = |s: f32, t: f32| {
                    wall.origin + wall.along * s + wall.out * 0.085 + Y * (t * wall.height)
                };
                face(
                    m,
                    [edge(l, lower), edge(l, 0.), edge(r, 0.), edge(r, lower)],
                    wall.color(0.),
                )?;
            }
            wall.reveal(m, l, r, bottom, top)?;
            start = r;
        }
        wall.bay(m, start, wall.len)?;
        if wall.turns {
            wall.corner(m)?;
        }
        for (at_end, capped) in [false, true].into_iter().zip(wall.capped) {
            if capped {
                wall.cap(m, at_end)?;
            }
        }
        Ok(())
    }
}
