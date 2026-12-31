//! The shapes of prints on the ground: soles, paws, claws and hooves, what was dragged and what
//! went by without legs. Before a secret in a dungeon (`dungeon/delves/clues.rs`) and along the
//! trails of the open land (`trails.rs`) they are the same.
use crate::dungeon::landmarks::forms::dimmed;
use engine::prelude::*;

/// How far a print lies over its ground.
pub(crate) const OVER_M: f32 = 0.006;

/// Whatever the prints lie on, by its height at (x, z).
pub(crate) struct Ground<'a>(pub &'a dyn Fn(f32, f32) -> f32);

/// One dent of a print: how far it lies to the side and ahead of the middle, half its width and
/// length, and how far it is turned out (radians).
type Dent = ([f32; 2], [f32; 2], f32);

/// The pad and four toes before it.
const PAW: [Dent; 5] = [
    ([0., -0.008], [0.019, 0.019], 0.),
    ([-0.024, 0.017], [0.0085, 0.0085], 0.),
    ([-0.009, 0.027], [0.0095, 0.0095], 0.),
    ([0.009, 0.027], [0.0095, 0.0095], 0.),
    ([0.024, 0.017], [0.0085, 0.0085], 0.),
];
/// Three long toes and a short one behind.
const CLAW: [Dent; 4] = [
    ([0., 0.034], [0.0065, 0.03], 0.),
    ([-0.02, 0.022], [0.006, 0.026], 0.62),
    ([0.02, 0.022], [0.006, 0.026], -0.62),
    ([0., -0.014], [0.007, 0.013], 0.),
];
/// Two halves side by side, narrower in front.
const HOOF: [Dent; 2] = [([-0.0125, 0.], [0.0095, 0.027], -0.13), ([0.0125, 0.], [0.0095, 0.027], 0.13)];

impl Ground<'_> {
    pub fn on(&self, m: &mut Mesh, x: f32, z: f32, up: f32, c: Color) -> EngineResult<PointId> {
        let p = m.add_point(Vec3::new(x, (self.0)(x, z) + up, z))?;
        m.set_point_color(p, c)?;
        Ok(p)
    }

    /// Mud from somebody's soles: a dark wet patch and the paler rim it was pressed up to.
    pub fn sole(&self, m: &mut Mesh, c: Vec2, along: Vec2, size: f32, mud: Color) -> EngineResult<()> {
        const SIDES: usize = 24;
        let side = Vec2::new(-along.y, along.x);
        // Half as wide as a sole is, from heel (-1) to toe (1): broad at the ball, narrow at the waist.
        let sole = |t: f32| 0.034 + 0.026 * (-((t - 0.45) / 0.36).powi(2)).exp() + 0.012 * (-((t + 0.7) / 0.25).powi(2)).exp();
        let ring = |m: &mut Mesh, k: f32, up: f32, c0: Color| -> EngineResult<Vec<PointId>> {
            (0..SIDES)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
                    // (This way round it looks up.)
                    let p = c + (side * a.cos() * sole(a.sin()) + along * a.sin() * 0.165) * size * k;
                    self.on(m, p.x, p.y, up, c0)
                })
                .collect()
        };
        let mid = self.on(m, c.x, c.y, OVER_M, dimmed(mud, 0.28))?;
        let rings = [ring(m, 0.8, OVER_M, dimmed(mud, 0.32))?, ring(m, 1., OVER_M + 0.009, mud)?, ring(m, 1.16, -0.004, dimmed(mud, 0.6))?];
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            m.add_triangle(mid, rings[0][i], rings[0][j])?;
            for r in 1..rings.len() {
                m.add_quad(rings[r - 1][i], rings[r][i], rings[r][j], rings[r - 1][j])?;
            }
        }
        Ok(())
    }

    pub fn paw(&self, m: &mut Mesh, c: Vec2, along: Vec2, size: f32, dust: Color) -> EngineResult<()> {
        self.dents(m, &PAW, c, along, size, dust)
    }

    pub fn claw(&self, m: &mut Mesh, c: Vec2, along: Vec2, size: f32, dust: Color) -> EngineResult<()> {
        self.dents(m, &CLAW, c, along, size, dust)
    }

    pub fn hoof(&self, m: &mut Mesh, c: Vec2, along: Vec2, size: f32, dust: Color) -> EngineResult<()> {
        self.dents(m, &HOOF, c, along, size, dust)
    }

    /// A drop that fell, or anything else round.
    pub fn drop(&self, m: &mut Mesh, c: Vec2, r: f32, color: Color) -> EngineResult<()> {
        self.dents(m, &[([0., 0.], [r, r * 1.2], 0.)], c, Vec2::Y, 1., color)
    }

    fn dents(&self, m: &mut Mesh, dents: &[Dent], c: Vec2, along: Vec2, size: f32, dust: Color) -> EngineResult<()> {
        const SIDES: usize = 10;
        let side = Vec2::new(-along.y, along.x);
        for &([x, z], [wide, long], out) in dents {
            let at = c + (side * x + along * z) * size;
            let ring = |m: &mut Mesh, k: f32, up: f32, c0: Color| -> EngineResult<Vec<PointId>> {
                (0..SIDES)
                    .map(|i| {
                        let round = Vec2::from_angle(std::f32::consts::TAU * i as f32 / SIDES as f32) * Vec2::new(wide, long);
                        let round = Vec2::from_angle(out).rotate(round);
                        let p = at + (side * round.x + along * round.y) * size * k;
                        self.on(m, p.x, p.y, up, c0)
                    })
                    .collect()
            };
            let mid = self.on(m, at.x, at.y, OVER_M, dimmed(dust, 0.4))?;
            let rings = [ring(m, 0.8, OVER_M, dimmed(dust, 0.5))?, ring(m, 1.15, -0.002, dust)?];
            for i in 0..SIDES {
                let j = (i + 1) % SIDES;
                m.add_triangle(mid, rings[0][i], rings[0][j])?;
                m.add_quad(rings[0][i], rings[1][i], rings[1][j], rings[0][j])?;
            }
        }
        Ok(())
    }

    /// A scrape along `way`, `half` as wide as it is: something heavy was dragged, or crept. It lies
    /// flat, because a raised edge on something so narrow reads as a stick.
    pub fn scrape(&self, m: &mut Mesh, way: &[Vec2], half: f32, dust: Color) -> EngineResult<()> {
        let mut before: Option<[PointId; 3]> = None;
        for (i, &p) in way.iter().enumerate() {
            let (a, b) = (way[i.saturating_sub(1)], way[(i + 1).min(way.len() - 1)]);
            let along = (b - a).normalize_or(Vec2::Y);
            let side = Vec2::new(-along.y, along.x);
            // It thins out at both ends, and is nowhere quite as wide as the step before.
            let ragged = 0.75 + 0.25 * (i as f32 * 2.4 + p.x * 9.).sin();
            let half = half * if i == 0 || i + 1 == way.len() { 0.1 } else { ragged };
            let mut row = |k: f32, c: Color| {
                let q = p + side * half * k;
                self.on(m, q.x, q.y, OVER_M, c)
            };
            let row = [row(-1., dimmed(dust, 0.75))?, row(0., dimmed(dust, 0.42))?, row(1., dimmed(dust, 0.75))?];
            if let Some(b) = before {
                for k in 0..2 {
                    m.add_quad(b[k], b[k + 1], row[k + 1], row[k])?;
                }
            }
            before = Some(row);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A back is not drawn, so a print the wrong way round would never be seen.
    #[test]
    fn every_print_looks_up() {
        let ground = Ground(&|x, _| x * 0.1);
        let along = Vec2::from_angle(0.7);
        let mut m = Mesh::new();
        ground.sole(&mut m, Vec2::ZERO, along, 1., rgb(80, 60, 40)).unwrap();
        ground.paw(&mut m, Vec2::X, along, 2., rgb(80, 60, 40)).unwrap();
        ground.claw(&mut m, Vec2::Y, along, 2., rgb(80, 60, 40)).unwrap();
        ground.hoof(&mut m, Vec2::ONE, along, 2., rgb(80, 60, 40)).unwrap();
        ground.scrape(&mut m, &[Vec2::ZERO, along, along * 2., Vec2::new(3., 1.)], 0.2, rgb(80, 60, 40)).unwrap();
        let built = m.build();
        let down = built.indices.chunks(3).filter(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|p| built.positions[p as usize]);
            (b - a).cross(c - a).y <= 0.
        });
        assert_eq!(down.count(), 0);
    }
}
