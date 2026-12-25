//! The fitters' gallery: down a flight at the northern gate in the parapet,
//! along the eastern side under the floor beams and up again in the south.
//! No lane lies over another in plan, as in the pilots' stair.
use super::*;

#[derive(Clone, Copy)]
struct Flat {
    w: f32,
    e: f32,
    n: f32,
    s: f32,
    y: f32,
}

impl Flat {
    fn contains(self, x: f32, z: f32) -> bool {
        (self.w..=self.e).contains(&x) && (self.n..=self.s).contains(&z)
    }
}

pub(super) const LOW: f32 = CLEARANCE - 8.;
const IN: f32 = 7.4;
const OUT: f32 = 10.8;
const STEEP: f32 = 13.;
const NORTH: Flat = Flat {
    w: HALF,
    e: OUT,
    n: 15.,
    s: 20.,
    y: CLEARANCE,
};
const SOUTH: Flat = Flat {
    w: HALF,
    e: OUT,
    n: 140.,
    s: 145.,
    y: CLEARANCE,
};
const WALK: Flat = Flat {
    w: IN,
    e: OUT,
    n: NORTH.s + STEEP,
    s: SOUTH.n - STEEP,
    y: LOW,
};
/// Where something has nested, and where the fitters kept their winch.
const NEST: Flat = Flat {
    w: OUT,
    e: 18.6,
    n: 52.,
    s: 66.,
    y: LOW,
};
const SHOP: Flat = Flat {
    w: OUT,
    e: 20.4,
    n: 90.,
    s: 108.,
    y: LOW,
};

/// Out of the walker's sight until they come round the drum.
pub(in crate::towns::landmarks::concord) const STRONGBOX: Vec3 = Vec3::new(19.5, LOW, 105.6);

/// The parapet is open here.
pub(super) fn gate(sign: f32, z: f32) -> bool {
    sign > 0.
        && [NORTH, SOUTH]
            .iter()
            .any(|g| z > g.n + 0.01 && z < g.s - 0.01)
}

/// Height over the sea of what one stands on beside the road.
pub(in crate::towns::landmarks::concord) fn floor(x: f32, z: f32) -> Option<f32> {
    if let Some(f) = [NORTH, SOUTH, WALK, NEST, SHOP]
        .iter()
        .find(|f| f.contains(x, z))
    {
        return Some(f.y);
    }
    if !(IN..=OUT).contains(&x) {
        return None;
    }
    let down = if (NORTH.s..=WALK.n).contains(&z) {
        (z - NORTH.s) / STEEP
    } else if (WALK.s..=SOUTH.n).contains(&z) {
        (SOUTH.n - z) / STEEP
    } else {
        return None;
    };
    Some(CLEARANCE + (LOW - CLEARANCE) * down)
}

impl Iron<'_, '_> {
    pub(super) fn gallery(&mut self) -> EngineResult<()> {
        for f in [NORTH, SOUTH, WALK, NEST, SHOP] {
            self.grating(f)?;
        }
        self.flight(v(0., CLEARANCE, NORTH.s), v(0., LOW, WALK.n))?;
        self.flight(v(0., CLEARANCE, SOUTH.n), v(0., LOW, WALK.s))?;
        self.guards()?;
        self.slings()
    }

    /// A frame of joists with planks across, a few of them iron.
    fn grating(&mut self, f: Flat) -> EngineResult<()> {
        let mid = v((f.w + f.e) * 0.5, f.y - 0.32, (f.n + f.s) * 0.5);
        self.s.solid(mid, v(f.e - f.w, 0.32, f.s - f.n));
        let dye = iron(&mut self.rng);
        // A platform's frame lies a little under the walk's, where they meet.
        let low = if f.w == OUT { 0.016 } else { 0. };
        for x in [f.w + 0.12, f.e - 0.12] {
            joist(
                &mut self.metal,
                v(x, f.y - 0.27 - low, f.n),
                v(x, f.y - 0.27 - low, f.s),
                0.2,
                0.34,
                dye,
            )?;
        }
        let ribs = ((f.s - f.n) / 2.4).ceil() as usize;
        for i in 0..=ribs {
            let z = f.n + 0.1 + (f.s - f.n - 0.2) * i as f32 / ribs as f32;
            bar(
                &mut self.metal,
                v(f.w + 0.2, f.y - 0.24 - low, z),
                v(f.e - 0.2, f.y - 0.24 - low, z),
                0.12,
                0.2,
                dye,
            )?;
        }
        let mut z = f.n + 0.01;
        while z < f.s - 0.08 {
            let w = self.rng.range([0.2, 0.34]).min(f.s - z);
            let k = self.rng.range([0.5, 1.]);
            let old = rgb((178. * k) as u8, (170. * k) as u8, (162. * k) as u8);
            let sunk = self.rng.range([0.004, 0.022]);
            let (a, b) = (
                f.w + self.rng.range([0., 0.05]),
                f.e - self.rng.range([0., 0.07]),
            );
            let c = v((a + b) * 0.5, f.y - sunk - 0.07, z + w * 0.5);
            let (mesh, dye) = if self.rng.chance(0.12) {
                (&mut self.metal, tarred())
            } else {
                (&mut self.wood, old)
            };
            block(mesh, c, v(b - a, 0.07, w - 0.02), dye)?;
            z += w;
        }
        Ok(())
    }

    fn flight(&mut self, top: Vec3, foot: Vec3) -> EngineResult<()> {
        let mid = (IN + OUT) * 0.5;
        let (a, b) = (top.with_x(mid), foot.with_x(mid));
        let slab = span(a, b, -0.12);
        let half = v(OUT - IN, 0.24, a.distance(b)) * 0.5;
        self.s.art.solid(
            Place {
                position: self.s.at + slab.position,
                ..slab
            },
            half,
        );
        let dye = iron(&mut self.rng);
        // Clear of the toe board's face.
        for x in [IN + 0.13, OUT - 0.13] {
            joist(
                &mut self.metal,
                a.with_x(x) - Vec3::Y * 0.12,
                b.with_x(x) - Vec3::Y * 0.12,
                0.14,
                0.44,
                dye,
            )?;
        }
        const TREADS: usize = 34;
        for i in 0..TREADS {
            let p = a.lerp(b, (i as f32 + 0.5) / TREADS as f32);
            let k = self.rng.range([0.6, 1.]);
            let old = rgb((178. * k) as u8, (170. * k) as u8, (162. * k) as u8);
            block(
                &mut self.wood,
                p - Vec3::Y * 0.07,
                v(OUT - IN - 0.24, 0.075, 0.35),
                old,
            )?;
            // The worn nosing shines.
            let nose = p + (b - a).with_y(0.).normalize() * 0.175 - Vec3::Y * 0.055;
            block(
                &mut self.small,
                nose,
                v(OUT - IN - 0.26, 0.066, 0.03),
                brass(),
            )?;
        }
        for x in [IN, OUT] {
            self.guard(a.with_x(x), b.with_x(x))?;
        }
        Ok(())
    }

    /// Posts, two rails and the toe board, with one body for all of it.
    fn guard(&mut self, a: Vec3, b: Vec3) -> EngineResult<()> {
        let n = (a.distance(b) / 1.9).ceil().max(1.) as usize;
        let dye = iron(&mut self.rng);
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            let lean = v(
                self.rng.range([-0.04, 0.04]),
                0.,
                self.rng.range([-0.04, 0.04]),
            );
            bar(
                &mut self.metal,
                p - Vec3::Y * 0.3,
                p + Vec3::Y * 1.14 + lean,
                0.075,
                0.075,
                dye,
            )?;
        }
        for (y, w, dye) in [
            (1.12, 0.085, rgb(132, 112, 92)),
            (0.62, 0.05, dye),
            (0.08, 0.05, dye),
        ] {
            let up = Vec3::Y * y;
            let h = if y < 0.1 { 0.16 } else { w };
            // A flight's rails stand proud of the level ones they run into.
            let w = if a.y == b.y { w } else { w + 0.012 };
            bar(&mut self.metal, a + up, b + up, w, h, dye)?;
        }
        let body = span(a, b, 0.6);
        let half = v(0.14, 1.2, a.distance(b)) * 0.5;
        self.s.art.solid(
            Place {
                position: self.s.at + body.position,
                ..body
            },
            half,
        );
        Ok(())
    }

    fn guards(&mut self) -> EngineResult<()> {
        let hi = |x: f32, z: f32| v(x, CLEARANCE, z);
        let lo = |x: f32, z: f32| v(x, LOW, z);
        let edges = [
            (hi(HALF + 0.35, NORTH.n), hi(OUT, NORTH.n)),
            (hi(OUT, NORTH.n), hi(OUT, NORTH.s)),
            (hi(HALF + 0.35, NORTH.s), hi(IN, NORTH.s)),
            (hi(HALF + 0.35, SOUTH.s), hi(OUT, SOUTH.s)),
            (hi(OUT, SOUTH.n), hi(OUT, SOUTH.s)),
            (hi(HALF + 0.35, SOUTH.n), hi(IN, SOUTH.n)),
            (lo(IN, WALK.n), lo(IN, WALK.s)),
            (lo(OUT, WALK.n), lo(OUT, NEST.n)),
            (lo(OUT, NEST.n), lo(NEST.e, NEST.n)),
            // One rail is gone beside the nest.
            (lo(NEST.e, NEST.n), lo(NEST.e, NEST.n + 4.6)),
            (lo(NEST.e, NEST.s - 5.4), lo(NEST.e, NEST.s)),
            (lo(NEST.e, NEST.s), lo(OUT, NEST.s)),
            (lo(OUT, NEST.s), lo(OUT, SHOP.n)),
            (lo(OUT, SHOP.n), lo(SHOP.e, SHOP.n)),
            (lo(SHOP.e, SHOP.n), lo(SHOP.e, SHOP.s)),
            (lo(SHOP.e, SHOP.s), lo(OUT, SHOP.s)),
            (lo(OUT, SHOP.s), lo(OUT, WALK.s)),
        ];
        for (a, b) in edges {
            self.guard(a, b)?;
        }
        Ok(())
    }

    /// What all of it hangs from.
    fn slings(&mut self) -> EngineResult<()> {
        for i in 0..=9 {
            let z = 35. + i as f32 * 10.;
            let dye = iron(&mut self.rng);
            let mouth = NEST.contains(OUT, z) || SHOP.contains(OUT, z);
            let reach = if mouth { IN + 0.1 } else { OUT + 0.35 };
            joist(
                &mut self.metal,
                v(7.2, 30.86, z),
                v(reach, 30.86, z),
                0.26,
                0.5,
                dye,
            )?;
            bar(
                &mut self.metal,
                v(IN - 0.16, LOW - 0.42, z),
                v(IN - 0.16, 30.6, z),
                0.13,
                0.13,
                dye,
            )?;
            cut(
                &mut self.metal,
                v(IN - 0.3, LOW - 0.52, z),
                v(OUT + 0.3, LOW - 0.52, z),
                0.2,
                0.18,
                dye,
            )?;
            // The platforms are walked onto: no rod in their mouths.
            if !mouth {
                bar(
                    &mut self.metal,
                    v(OUT + 0.18, LOW - 0.42, z),
                    v(OUT + 0.18, 30.7, z),
                    0.13,
                    0.13,
                    dye,
                )?;
            }
            // Knee braces back to the lattice under the road, broader than
            // the posts they clasp.
            cut(
                &mut self.metal,
                v(5.45, 26.6, z),
                v(IN - 0.1, LOW - 0.4, z),
                0.3,
                0.16,
                dye,
            )?;
        }
        for (f, posts) in [(NEST, [53., 65.]), (SHOP, [91., 107.])] {
            for z in posts {
                let dye = iron(&mut self.rng);
                let eye = v(f.e - 0.05, LOW - 0.3, z);
                let up = v(RIB + 0.4, bow(z) - 0.4, z);
                bar(&mut self.metal, eye, up, 0.12, 0.12, dye)?;
                block(
                    &mut self.metal,
                    eye - Vec3::Y * 0.22,
                    v(0.5, 0.34, 0.6),
                    tarred(),
                )?;
                joist(
                    &mut self.metal,
                    v(IN - 0.34, LOW - 0.62, z),
                    v(f.e - 0.1, LOW - 0.62, z),
                    0.3,
                    0.42,
                    dye,
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
/// Down to the gallery, onto both platforms and up again.
pub(in crate::towns::landmarks::concord) fn route() -> Vec<Vec3> {
    let x = 9.1;
    vec![
        v(0., CLEARANCE, 17.5),
        v(x, CLEARANCE, 17.5),
        v(x, CLEARANCE, NORTH.s),
        v(x, LOW, WALK.n),
        v(x, LOW, 54.),
        v(13., LOW, 54.),
        v(x, LOW, 54.),
        v(x, LOW, 92.),
        v(13., LOW, 92.),
        v(x, LOW, 92.),
        v(x, LOW, WALK.s),
        v(x, CLEARANCE, SOUTH.n),
        v(x, CLEARANCE, 142.5),
        v(0., CLEARANCE, 142.5),
    ]
}
