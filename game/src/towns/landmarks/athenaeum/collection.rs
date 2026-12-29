use super::*;

#[derive(serde::Deserialize)]
pub(super) struct Work {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) caption: String,
}

pub(super) fn load() -> EngineResult<Vec<Work>> {
    let works: Vec<Work> = serde_json::from_str(include_str!(
        "../../../../../data/world/veridia/athenaeum.json"
    ))
    .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    if works.len() != 18 {
        return Err(EngineError::InvalidValue(
            "The rotunda needs six works per floor".into(),
        ));
    }
    Ok(works)
}

/// Reach of a work's oil, plaque and title: the far side of the rotunda,
/// two floors up, so a whole work is always seen together.
pub(super) const WORK_REACH: f32 = 75.;

/// The hall's daylight and each work's lamp light the oils and plaques. The
/// glow is only a trace, so they never shine brighter than the wall
/// beside them (emission counts three times the surface's own colour).
pub(super) fn finish(mesh: &mut Mesh, emission: f32) {
    mesh.set_surface_material(SurfaceMaterial {
        roughness: 0.87,
        emission,
        ..SurfaceMaterial::DEFAULT
    });
}

pub(super) fn painting(id: &str, glow: f32) -> EngineResult<Mesh> {
    let path = crate::game_root()
        .join("assets/props/athenaeum")
        .join(format!("{id}.jpg"));
    let pixels = image::open(&path)
        .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))?
        .into_rgba8();
    let mut m = Inscription::new(SignFont::Roman, 6.76, 4.44)
        .curved(R - 0.18)
        .panel(Color::WHITE)?;
    m.set_albedo_rgba(pixels.width(), pixels.height(), pixels.into_raw())?;
    finish(&mut m, glow);
    Ok(m)
}

impl Hall<'_> {
    pub(super) fn hang(&mut self, work: &Work, a: f32, y: f32) -> EngineResult<()> {
        let angle = a + solvane_areas::cellars::PAINTING_ASIDE_M / R;
        let pos = self.place(frame(p(angle, R - 0.18, y + 2.88), angle + PI));
        self.art
            .levels(vec![(painting(&work.id, 0.1)?, WORK_REACH)], pos);
        self.frame_art(angle, y + 2.88, 6.76, 4.44)?;
        let b = a - 3.72 / R;
        let at = |h: f32| frame(p(b, R - 0.18, y + h), b + PI);
        self.frame_art(b, y + 1.82, 2.25, 1.94)?;
        let plate = Inscription::new(SignFont::Calligraphy, 2.25, 1.94).curved(R - 0.18);
        let mut text =
            plate
                .paragraph()
                .painted(&work.caption, rgb(51, 26, 10), rgb(250, 220, 172))?;
        finish(&mut text, 0.05);
        self.art
            .levels(vec![(text, WORK_REACH)], self.place(at(1.82)));
        let head = Inscription::new(SignFont::Roman, 2.45, 0.52).curved(R - 0.18);
        let mut name = head.raised(&work.title, 0.034, brass())?;
        finish(&mut name, 0.08);
        self.art
            .levels(vec![(name, WORK_REACH)], self.place(at(3.43)));
        self.art.levels(
            vec![(
                Inscription::new(SignFont::Roman, 2.77, 0.86)
                    .curved(R - 0.12)
                    .panel(deep())?,
                WORK_REACH,
            )],
            self.place(frame(p(b, R - 0.12, y + 3.43), b + PI)),
        );
        self.lamp(p(b, R - 1.6, y + 3.6), 6.5, 6.);
        Ok(())
    }

    pub(super) fn frame_art(&mut self, a: f32, h: f32, w: f32, height: f32) -> EngineResult<()> {
        for (off, r, t, c) in [
            (0.08, R - 0.18, 0.20, rgb(133, 72, 35)),
            (0.025, R - 0.30, 0.06, brass()),
            (0.155, R - 0.30, 0.072, brass()),
        ] {
            let half = (w * 0.5 + off) / (R - 0.18);
            let d = height * 0.5 + off;
            for s in [-1., 1.] {
                let b = a + s * half;
                // A vertical beam has no heading. Align each upright with
                // the tangent of the frame so its brass clears the wood.
                add_box(
                    &mut self.f.metal,
                    &frame(p(b, r, h - d), b).to_matrix(),
                    v(t, 2. * d, t),
                    c,
                )?;
                // End each curved rail inside its own upright. Its end cap
                // must not reach the side of another moulding at the corner.
                let run = half - t * 0.32 / r;
                let edge = |i: usize| p(a + run * (i as f32 / 6. - 1.), r, h + s * d);
                for i in 0..12 {
                    beam(&mut self.f.metal, edge(i), edge(i + 1), t, c)?;
                }
            }
        }
        for s in [-1., 1.] {
            let z = h + s * (height * 0.5 + 0.1);
            for k in -2..=2 {
                let b = a + k as f32 * w * 0.19 / R;
                for u in [-1., 1.] {
                    for side in [-1., 1.] {
                        beam(
                            &mut self.f.trim,
                            p(b + u * 0.014, R - 0.35, z),
                            p(b, R - 0.35, z + side * 0.14),
                            0.041,
                            brass(),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
}
