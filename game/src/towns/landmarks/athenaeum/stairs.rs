use super::*;

impl Hall<'_> {
    /// Each slice covers the same two radial lines at both ends, including the riser.
    pub(super) fn segment(
        &mut self,
        a: f32,
        r: f32,
        s: f32,
        y: f32,
        depth: f32,
        c: Color,
    ) -> EngineResult<()> {
        let b = a + STEP;
        let points = [p(a, r, y), p(b, r, y), p(b, s, y), p(a, s, y)];
        let bottom = points.map(|q| q - UP * depth);
        let d = p(a + STEP * 0.5, 1., 0.);
        for (i, n) in [-d, p(b + PI * 0.5, 1., 0.), d, p(a - PI * 0.5, 1., 0.)]
            .into_iter()
            .enumerate()
        {
            let j = (i + 1) % 4;
            quad(
                &mut self.f.enamel,
                &Mat4::IDENTITY,
                [points[i], points[j], bottom[j], bottom[i]],
                n,
                deep(),
            )?;
        }
        quad(&mut self.f.enamel, &Mat4::IDENTITY, points, UP, c)?;
        quad(&mut self.f.enamel, &Mat4::IDENTITY, bottom, -UP, deep())
    }

    pub(super) fn rail(&mut self, a: Vec3, b: Vec3, solid: bool) -> EngineResult<()> {
        for h in [0.12, 1.02] {
            beam(&mut self.f.metal, a + UP * h, b + UP * h, 0.075, brass())?;
        }
        beam(&mut self.f.metal, a, a + UP * 1.1, 0.062, rgb(163, 92, 49))?;
        let mid = (a + b) * 0.5;
        for q in [a, b] {
            for y in [0.15, 0.99] {
                beam(
                    &mut self.f.trim,
                    q + UP * 0.57,
                    mid + UP * y,
                    0.033,
                    brass(),
                )?;
            }
        }
        if solid {
            self.solid(span(a, b, 0.55), v(0.055, 0.56, a.distance(b) * 0.55));
        }
        Ok(())
    }

    pub(super) fn stairs(&mut self) -> EngineResult<()> {
        let mid = (INNER + EDGE) * 0.5;
        for level in -(plan::FLOORS as i32)..0 {
            self.flight(plan::foot(level), level as f32 * H)?;
        }
        for level in 0..3 {
            let start = 21 + level * 48;
            let y = level as f32 * H;
            for k in 0..6 {
                let a = (start + k) as f32 * STEP;
                if level > 0 {
                    // The landing shares the gallery's radial edge, not its top.
                    self.segment(a, INNER, RIM, y, 0.31, cream())?;
                    self.solid(
                        frame(p(a + STEP * 0.5, mid, y - 0.155), a),
                        v(0.32, 0.155, 1.54),
                    );
                }
                self.rail(p(a, INNER, y), p(a + STEP, INNER, y), true)?;
            }
            if level == 2 {
                let a = (start + 6) as f32 * STEP;
                self.rail(p(a, INNER, y), p(a, RIM, y), true)?;
                break;
            }
            self.flight(start + 6, y)?;
        }
        Ok(())
    }

    /// From one floor to the next, beginning at slice `first`.
    fn flight(&mut self, first: usize, y: f32) -> EngineResult<()> {
        let mid = (INNER + EDGE) * 0.5;
        let dy = H / FLIGHT as f32;
        for i in 0..FLIGHT {
            let a = (first + i) as f32 * STEP;
            let b = a + STEP;
            let h = y + i as f32 * dy;
            self.segment(a, INNER, EDGE, h + dy, 0.37, cream())?;
            beam(
                &mut self.f.metal,
                p(a, INNER, h + dy),
                p(a, EDGE, h + dy),
                0.032,
                brass(),
            )?;
            let (u, w) = (p(a, mid, h), p(b, mid, h + dy));
            self.solid(
                span(u, w, -0.13),
                v((EDGE - INNER) * 0.5, 0.13, u.distance(w) * 0.61),
            );
            for r in [INNER, EDGE] {
                self.rail(p(a, r, h), p(b, r, h + dy), true)?;
            }
        }
        Ok(())
    }
}
