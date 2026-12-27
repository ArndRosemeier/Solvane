//! Bridge the facing wings in the same material batches as the houses.
//! All the weight hangs from the buildings. No posts in the walking lanes.
use super::{courts::StreetSpan, crown::panel, Batch, Street};
use crate::towns::landmarks::beam;
use engine::{prelude::*, settlement::town::TownPlan};
mod gantry;
const Y: Vec3 = Vec3::Y;

struct Span {
    a: Vec3,
    b: Vec3,
    into: Vec3,
}

impl Span {
    fn at(&self, t: f32, d: f32) -> Vec3 {
        self.a.lerp(self.b, t) + self.into * d
    }
    fn rope(&self, t: f32, d: f32) -> Vec3 {
        self.at(t, d) - Y * (1.9 * t * (1. - t))
    }
}

impl Batch {
    pub(super) fn common(
        &mut self,
        plan: &TownPlan,
        mount: &StreetSpan,
        space: &mut super::Overhangs<'_>,
    ) -> EngineResult<()> {
        let [x, z] = plan.centre;
        let left = &plan.buildings[mount.first];
        let right = &plan.buildings[mount.first + 1];
        let into = Vec3::new(mount.into[0] as f32, 0., mount.into[1] as f32);
        let timber = rgb(89, 55, 33);
        let gold = rgb(207, 139, 61);
        let mut ends = [0.; 2];
        let mut sockets = [Vec3::ZERO; 2];
        let toward_lane = |i| Vec3::new(into.z, 0., -into.x) * if i == 0 { 1. } else { -1. };
        for (i, p) in sockets.iter_mut().enumerate() {
            let b = [left, right][i];
            let across = toward_lane(i);
            // Both walls can carry a bracket. Pick the inside, streetward
            // corner even if the front door faces the road.
            let forward = Vec3::new(b.vx as f32, 0., b.vz as f32);
            let (side, depth) = if forward.dot(into).abs() > 0.5 {
                (b.hu, b.hv)
            } else {
                (b.hv, b.hu)
            };
            *p = Vec3::new(
                (b.cx - x) as f32,
                (b.floor_y + b.floor_h) as f32,
                (b.cz - z) as f32,
            ) + across * side as f32
                - into * (depth as f32 - 0.18);
            ends[i] = p.dot(into) + 2. * depth as f32 - 0.18;
        }
        // A service crossing needs both walls at the same station. Staggered
        // or narrow entrances still take the lighter hanging market lights.
        if mount.style == Street::Still {
            if let Some(deck) = gantry::crossing(sockets, ends, into) {
                space.reserve(
                    deck.centre,
                    deck.u * (deck.half + 0.28),
                    into * (deck.depth + 0.83),
                );
                return self.gantry(deck, sockets.map(|p| p.y), left.seed);
            }
        }
        // Include the two diagonal braces behind a span of lanterns.
        let across = toward_lane(0);
        let half = (sockets[1] - sockets[0]) * 0.5;
        space.reserve(
            sockets[0] + half + into * 0.56,
            half + across * 0.26,
            into * 1.23,
        );
        for (i, p) in sockets.iter_mut().enumerate() {
            let across = toward_lane(i);
            let root = *p - across * 0.18;
            *p += across * 0.32 + Y * 1.16;
            // A finger wider than the pier it is let into.
            beam(&mut self.wood, root, *p + Y * 0.26, 0.262, timber)?;
            beam(&mut self.frame, *p - Y * 0.09, *p + Y * 0.12, 0.31, gold)?;
            beam(&mut self.wood, root + into * 1.42, *p, 0.15, timber)?;
        }
        let span = Span {
            a: sockets[0],
            b: sockets[1],
            into,
        };
        match mount.style {
            Street::Terrace => self.lintel(&span),
            Street::Still | Street::WarTent => self.festoons(&span, mount.style == Street::Still),
            _ => unreachable!("street court style checked by WorldMap"),
        }
    }

    fn festoons(&mut self, s: &Span, market: bool) -> EngineResult<()> {
        let brass = rgb(189, 119, 53);
        let rope = rgb(77, 51, 32);
        let n = if market { 10 } else { 7 };
        for i in 0..n {
            let at = |f: f32| s.rope((i as f32 + f) / n as f32, 0.);
            let a = at(0.);
            let b = at(1.);
            beam(&mut self.wood, a, b, 0.077, rope)?;
            if market {
                let dye = if i % 2 == 0 {
                    rgb(34, 139, 133)
                } else {
                    rgb(236, 156, 52)
                };
                self.hide_panel(
                    [
                        at(0.06),
                        at(0.94),
                        at(0.86) - Y * 0.39 + s.into * 0.16,
                        at(0.14) - Y * 0.39 + s.into * 0.16,
                    ],
                    dye,
                )?;
                if i % 2 == 1 {
                    self.lantern(a, brass)?;
                }
            } else {
                let tip = at(0.5) + s.into * 0.22 - Y * if i == 3 { 1.19 } else { 0.72 };
                panel(
                    &mut self.hide,
                    [at(0.05), at(0.95), tip],
                    if i % 2 == 0 {
                        rgb(167, 35, 19)
                    } else {
                        rgb(63, 40, 33)
                    },
                )?;
                for edge in [at(0.05), at(0.95)] {
                    beam(&mut self.frame, edge, tip, 0.058, brass)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn lantern(&mut self, p: Vec3, trim: Color) -> EngineResult<()> {
        self.lantern_glass(p, trim, rgb(244, 145, 54))
    }

    pub(super) fn lantern_glass(&mut self, p: Vec3, trim: Color, glass: Color) -> EngineResult<()> {
        beam(&mut self.frame, p, p - Y * 0.28, 0.067, trim)?;
        beam(
            &mut self.glow,
            p - Y * 0.28,
            p - Y * 0.7,
            0.28,
            glass,
        )?;
        for y in [0.26, 0.68] {
            beam(&mut self.frame, p - Y * y, p - Y * (y + 0.07), 0.38, trim)?;
        }
        Ok(())
    }

    fn lintel(&mut self, s: &Span) -> EngineResult<()> {
        let gold = rgb(229, 161, 67);
        let glaze = rgb(35, 141, 137);
        for (i, (inset, width)) in [(0., 0.4), (0.14, 0.32), (0.3, 0.26)]
            .into_iter()
            .enumerate()
        {
            let at = |t| s.at(t, 0.) + Y * i as f32 * 0.31;
            beam(
                &mut self.wood,
                at(inset),
                at(1. - inset),
                width,
                if i == 1 { glaze } else { rgb(100, 50, 33) },
            )?;
            beam(
                &mut self.frame,
                at(inset) + Y * 0.17,
                at(1. - inset) + Y * 0.17,
                0.088,
                gold,
            )?;
        }
        for t in [0.18, 0.5, 0.82] {
            self.lantern(s.at(t, 0.) - Y * 0.16, gold)?;
        }
        Ok(())
    }
}
