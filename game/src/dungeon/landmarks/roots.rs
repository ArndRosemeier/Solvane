//! Two crossings in a single trunk. The upper walk sits between the
//! shoulders. The hollow below has open bays between its buttresses.
use super::*;
use solvane_areas::dungeon::Crossing;

fn honey() -> Color {
    rgb(255, 164, 47)
}
fn violet() -> Color {
    rgb(175, 75, 255)
}
fn wood() -> Color {
    rgb(154, 138, 139)
}
pub(in crate::dungeon) fn bark() -> EngineResult<TextureLayer> {
    let mut layer = TextureLayer::load(crate::land::textures_dir().join("bark"), 2.45)?;
    layer.limit_texture_size(512);
    Ok(layer)
}

pub(super) fn crossing(
    span: &Crossing,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    let mut m = Casting::default();
    let a = Vec3::from_array(span.from);
    let b = Vec3::from_array(span.to);
    let mid = (a + b) * 0.5;
    let place = Place::new(mid.x, mid.y, mid.z).with_yaw_deg(flat::yaw_along_x(b - a));
    let length = span.length();
    let width = span.width_m;
    let depth = span.depth_m;
    let mut surface = Mesh::new();
    for floor in [0., -depth] {
        let p = Y * (floor - 0.44);
        let size = Vec3::new(length, 0.88, width);
        m.enamel
            .add_box(p - Y * 0.02, size - Y * 0.04, rgb(114, 105, 117))?;
        Casting::grain(&mut surface, floor, length, width)?;
        m.stops.push((p, size * 0.5));
        for s in BOTH {
            let at = Y * floor + Z * (width * 0.5 + 0.14) * s;
            m.stops
                .push((at + Y * 0.58, Vec3::new(length * 0.5, 0.58, 0.27)));
            m.braid(at, length, s)?;
        }
    }
    m.rootlets(length, width, depth)?;
    let bays = (length / 8.).round() as usize;
    for i in 0..bays {
        let f = i as f32;
        let x = length * ((f + 0.5 + 0.29 * (f * 8.3).sin()) / bays as f32 - 0.5);
        let bound = i % 4 == 1;
        m.growth_ring(x, depth, width * 0.5, bound)?;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let hue = if bound { violet() } else { honey() };
        let base = X * x - Y * depth;
        m.lamps.push((base + Y * 3., hue, 7., 10.));
        m.lamps.push((X * x + Y * 3. + Z * side, honey(), 9., 10.));
        for k in BOTH {
            let shoulder = base + Z * (width * 0.5 + 0.8) * k;
            let seed = f * 9.73 + k * 1.94;
            let anchor = shoulder - Z * k * 1.04 - Y * 0.49;
            m.shelf(
                anchor,
                shoulder - Y * 1.14,
                1.42 + 0.73 * seed.sin(),
                cold(),
            )?;
            m.fronds(shoulder + Y * (depth - 1.), seed, depth)?;
            if seed.cos() > -0.5 {
                m.sprout(shoulder + Y * depth, seed, k)?;
            }
            for j in 0..3 {
                let t = seed + j as f32 * 2.3;
                let p = shoulder + X * (t.sin() * 2.) + Y * (1.42 + 0.32 * t.cos()) - Z * k * 0.52;
                m.shelf(
                    anchor + X * (t.sin() * 2.) + Y * 0.46,
                    p,
                    0.29 + 0.17 * t.sin(),
                    rgb(58, 126, 133),
                )?;
            }
            m.shelf(
                anchor + k * X * 1.75,
                shoulder + k * X * 1.75 - Y * 0.96,
                0.84,
                cold(),
            )?;
            m.tendrils(anchor, f + k)?;
        }
        m.lamps.push((base - Y * 4., cold(), 28., 16.));
        if i % 5 == 0 {
            m.crown(X * x, width * 0.5 + 1., 0., false)?;
        }
    }
    let layer = bark()?;
    layer.apply_uv(&mut surface)?;
    layer.apply_triplanar(&mut m.enamel)?;
    batches.push((surface.prepare(), vec![place]));
    m.publish(vec![place], batches, lamps, solids)
}

impl Casting {
    /// Worn wood follows the fibres of the trunk. Keep the relief within
    /// three centimetres of the flat collider down the middle of the walk.
    /// One skin follows the whole walk. Its UVs turn the bark grain along
    /// the root and bend around knots. Shared edges leave no overlapping strips.
    fn grain(mesh: &mut Mesh, y: f32, length: f32, width: f32) -> EngineResult<()> {
        let lanes = (width / 0.14).ceil() as usize;
        let steps = (length / 0.6).ceil() as usize;
        let mut previous = Vec::new();
        let mut row = Vec::with_capacity(lanes + 1);
        for i in 0..=steps {
            let x = length * (i as f32 / steps as f32 - 0.5);
            for j in 0..=lanes {
                let t = j as f32 / lanes as f32;
                let z = width * (t - 0.5);
                let wave = 0.21 * (0.54 * x + z + y).sin() + 0.1 * (x + 1.53 * z).sin();
                let h = (z * 16. + x * 0.41 + 2.7 * wave).cos();
                let p = Vec3::new(x, y + 0.024 * h, z + wave * (PI * t).sin());
                let point = mesh.add_point(p)?;
                let shade = (143. + 13. * h + 18. * (z * 3. + 0.48 * x).sin()) as u8;
                mesh.set_point_color(point, rgb(shade, shade - 5, shade - 10))?;
                mesh.set_point_uv(
                    point,
                    [z / 3.3 + wave * 0.24, x / 7.6 + 0.16 * (z + x * 0.47).sin()],
                )?;
                row.push(point);
                if i > 0 && j > 0 {
                    mesh.add_face(&[previous[j - 1], previous[j], point, row[j - 1]])?;
                }
            }
            std::mem::swap(&mut previous, &mut row);
            row.clear();
        }
        Ok(())
    }

    fn rootlets(&mut self, length: f32, width: f32, depth: f32) -> EngineResult<()> {
        for j in 0..9 {
            let f = j as f32;
            let path: [_; 65] = std::array::from_fn(|i| {
                let x = length * (i as f32 / 64. - 0.5);
                let a = x * 0.37 + f * 1.62;
                let p = X * x - Y * (depth + 0.94 + 0.49 * a.cos())
                    + Z * (width * (f / 8. - 0.5) + 0.64 * (x * 0.26 + f).sin());
                (p, 0.66 + 0.19 * a.sin())
            });
            root(&mut self.enamel, path, 1., wood())?;
        }
        Ok(())
    }

    fn sprout(&mut self, from: Vec3, seed: f32, side: f32) -> EngineResult<()> {
        let lean = X * seed.cos() + Z * side * 0.6;
        for i in 0..4 {
            let f = i as f32;
            let path: [_; 12] = std::array::from_fn(|j| {
                let t = j as f32 / 11.;
                let a = seed + f + t * 5.;
                let h = 2.85 + f * 0.68 + 1.6 * seed.sin();
                let offset = lean * (t * 3.) + X * (0.67 * a.sin()) + Z * (0.48 * a.cos());
                (from + offset + Y * (h * t - 0.4), 0.045 + 0.54 * (1. - t))
            });
            root(&mut self.enamel, path, 1., wood())?;
            if i % 2 == 0 {
                self.shelf(path[5].0, path[6].0 - Z * side * 0.32, 0.52, honey())?;
            }
        }
        Ok(())
    }

    // From the open bays, let secondary roots run back into the arch
    // and break into fine trailing vines away from the headroom.
    fn fronds(&mut self, top: Vec3, seed: f32, depth: f32) -> EngineResult<()> {
        for j in 0..13 {
            let f = j as f32;
            let phase = seed * 5. + f * 2.32;
            let start = top + X * (1.9 * phase.sin()) - Z * phase.cos() * 0.48;
            // The first point lies up in the braid the vine grows from.
            let path: [_; 11] = std::array::from_fn(|i| {
                let t = i.saturating_sub(1) as f32 / 9.;
                let a = phase + 7.3 * t;
                let length = (0.32 + 0.24 * (phase * 2.8).cos()) * depth;
                let p = start + X * (t * phase.sin() + 0.22 * a.sin()) - Y * (t * length)
                    + Z * (0.19 * a.cos())
                    + Y * if i == 0 { 0.9 } else { 0. };
                (p, 0.012 + (0.09 + 0.06 * phase.cos()) * (1. - t))
            });
            root(&mut self.enamel, path, 0., rgb(104, 127, 82))?;
            if j % 3 == 0 {
                let p = path[6].0;
                rib(
                    &mut self.light,
                    [(p, 0.065), (p - Y * 0.36, 0.014)],
                    honey(),
                )?;
            }
        }
        Ok(())
    }

    fn braid(&mut self, at: Vec3, length: f32, side: f32) -> EngineResult<()> {
        for j in 0..6 {
            let path: [_; 65] = std::array::from_fn(|i| {
                let x = (i as f32 / 64. - 0.5) * length;
                let t = x * 0.32 * side + 0.36 * (x * 1.1).cos() + j as f32 * TAU / 6.;
                let p = at
                    + X * x
                    + Z * side * (0.68 + 0.44 * t.cos())
                    + Y * (0.59
                        + 0.58 * t.sin()
                        + 0.29 * (x * 0.7).sin()
                        + 0.15 * (x * 1.21 + side).cos());
                (
                    p,
                    if j == 2 {
                        0.038
                    } else {
                        0.46 + 0.1 * (t * 2.7).sin()
                    },
                )
            });
            if j == 2 {
                root(&mut self.light, path, 0., honey())?;
            } else {
                root(&mut self.enamel, path, 1., wood())?;
            }
        }
        Ok(())
    }

    fn growth_ring(&mut self, x: f32, depth: f32, r: f32, bound: bool) -> EngineResult<()> {
        let path = |k: f32, offset: f32| -> [(Vec3, f32); 19] {
            std::array::from_fn(|i| {
                let a = PI * i as f32 / 18.;
                let t = a.sin();
                let lean = 2.45 * (x * 0.36 + k).sin();
                let p = X * (x + (a * 3. + k + x).sin() * 1.55 + lean * a.cos())
                    + Z * k
                        * (r + 0.7
                            + t * (1.88 + 1.15 * (x + a * 4.).cos() + 0.73 * (x * k + 1.2).sin())
                            + offset)
                    + Y * ((t * 0.25 - 0.5 - a.cos() * (depth * 0.5 + 0.6)) - depth * 0.5);
                (p, 1.04 + 0.34 * (a * 2.).cos() + 0.21 * (x + a * 7.).sin())
            })
        };
        for s in BOTH {
            root(&mut self.enamel, path(s, 0.), 1., wood())?;
            root(
                &mut self.light,
                path(s, -0.82).map(|(p, _)| (p, 0.057)),
                0.,
                if bound { violet() } else { honey() },
            )?;
            let host = path(s, 0.12);
            for dir in BOTH {
                let fork: [_; 13] = std::array::from_fn(|i| {
                    let t = i as f32 / 12.;
                    let (p, _) = host[i + 4];
                    (
                        p + X * dir * (t * 3.8 + (t * 8. + x).sin() * 0.48) - Z * s * t * t * 1.75,
                        0.65 - 0.47 * t,
                    )
                });
                root(&mut self.enamel, fork, 1., wood())?;
            }
            if bound {
                for j in [-1.0_f32, 0., 1.] {
                    let p = path(s, 1.).map(|(p, _)| (p + X * j * 0.3, 0.23));
                    root(&mut self.bronze, p, 0., rgb(119, 52, 163))?;
                }
            }
        }
        // The arch and its vein pass above the hollow, below the upper walk.
        let crown = X * x - Y * 0.92;
        for j in [-1.0_f32, 0., 1.] {
            let path: [_; 13] = std::array::from_fn(|i| {
                let t = i as f32 / 6. - 1.;
                (
                    crown + Z * (r + 1.) * t - Y * (t * t * 3. + j.abs() * 0.35)
                        + X * (j + 0.68 * (t * 3. + x).sin()),
                    if j == 0. { 0.15 } else { 0.87 },
                )
            });
            if j == 0. {
                root(
                    &mut self.light,
                    path.map(|(p, r)| (p - Y * 0.45, r)),
                    0.,
                    honey(),
                )?;
            } else {
                root(&mut self.enamel, path, 1., wood())?;
            }
        }
        Ok(())
    }

    fn tendrils(&mut self, base: Vec3, f: f32) -> EngineResult<()> {
        for i in 0..7 {
            let q = f * 5.7 + i as f32;
            let path: [_; 7] = std::array::from_fn(|j| {
                let t = j as f32 / 6.;
                (
                    base + X * ((i as f32 - 3.) * 0.42 + t * (q + t * 4.).sin()) + Z * t * q.cos()
                        - Y * t * (6. + 4. * q.cos()),
                    0.02 + 0.17 * (1. - t),
                )
            });
            root(&mut self.enamel, path, 1., wood())?;
        }
        Ok(())
    }

    // Anchor inside the host branch or trunk. Underside caps grow out
    // and down, while those on standing roots turn up toward the light.
    fn shelf(&mut self, stem: Vec3, p: Vec3, r: f32, tint: Color) -> EngineResult<()> {
        let neck = stem.lerp(p, 0.68) - Y * r * 0.21;
        root(
            &mut self.enamel,
            [
                (stem, 0.13 * r),
                (neck, 0.17 * r),
                (p - Y * r * 0.1, 0.24 * r),
            ],
            0.,
            rgb(168, 186, 172),
        )?;
        let heart = rgb(38, 96, 104);
        toadstool(
            &mut self.enamel,
            p,
            r,
            [heart, rgb(150, 214, 205), rgb(52, 84, 88)],
        )?;
        // Light seeps out along the rim, in drops and not as a hoop of wire.
        for i in 0..14 {
            let a = (i as f32 + 0.4 * (i as f32 * 2.3).sin()) * TAU / 14.;
            let d = X * a.cos() + Z * a.sin();
            let rim =
                p + (d * (1. + 0.08 * (5. * a).sin()) + Y * (0.07 * (3. * a).cos() - 0.03)) * r;
            boss(
                &mut self.light,
                rim,
                r * (0.026 + 0.016 * (i as f32 * 1.7).sin()),
                tint,
            )?;
        }
        Ok(())
    }

    /// An arch of roots over `p`. Its ends go on `foot` metres into the ground.
    fn crown(&mut self, p: Vec3, r: f32, foot: f32, bound: bool) -> EngineResult<()> {
        for j in 0..5 {
            let path: [_; 21] = std::array::from_fn(|i| {
                let a = PI * i as f32 / 20.;
                let warp = (a * 3. + p.x + j as f32 * 0.43).cos();
                let sunk = if i % 20 == 0 { foot } else { 0. };
                (
                    p + Z * (r + 0.22 * j as f32 + 0.48 * warp) * a.cos()
                        + Y * ((r + 1.6 + warp) * a.sin() - sunk)
                        + X * ((j as f32 - 2.) * 0.51 + 0.61 * (a * 5. + j as f32).sin()),
                    if j == 1 { 0.11 } else { 0.53 },
                )
            });
            if j == 1 {
                root(
                    &mut self.light,
                    path,
                    0.,
                    if bound { violet() } else { honey() },
                )?;
            } else {
                root(&mut self.enamel, path, 1., wood())?;
            }
        }
        Ok(())
    }

    pub(super) fn grove(&mut self, form: Form) -> EngineResult<()> {
        if form == Form::RootArch {
            // Mouth convention is local Z forward. The living arch faces local X.
            // The land beside a way in falls away: 3 m were not enough at the Root Maw.
            self.crown(Vec3::ZERO, 5., 5., false)?;
            self.lamps.push((Y * 3., honey(), 30., 12.));
        } else {
            let bound = form == Form::Tangle;
            let hue = if bound { violet() } else { cold() };
            for i in 0..8 {
                let f = i as f32;
                let d = X * (f * 2.4).sin() + Z * (f * 2.4).cos();
                let base = d * (1.9 + f.sin());
                root(
                    &mut self.enamel,
                    [
                        (base - Y, 0.56),
                        (d * 0.7 + Y * 2., 0.58),
                        (Y * 5. - d * 0.4, 0.42),
                        (Y * 9. + d * 3., 0.08),
                    ],
                    1.,
                    wood(),
                )?;
                if !bound || i % 2 == 1 {
                    let height = 1.25 + f * 0.62;
                    let anchor = (d * 0.7 + Y * 2.)
                        .lerp(Y * 5. - d * 0.4, ((height - 2.8) / 3.).clamp(0., 1.));
                    self.shelf(
                        anchor,
                        d * 1.2 + Y * height,
                        0.72 + 0.45 * (f * 2.).cos(),
                        hue,
                    )?;
                }
                if bound {
                    rib(
                        &mut self.light,
                        [
                            (base, 0.08),
                            (d * 1.1 + Y * 2., 0.11),
                            (Y * 5. - d * 0.79, 0.09),
                            (Y * 8. + d * 2., 0.035),
                        ],
                        hue,
                    )?;
                }
            }
            self.stops.push((Y * 2.4, Vec3::new(1.35, 2.4, 1.35)));
            self.lamps.push((Y * 4., hue, 25., 11.));
        }
        bark()?.apply_triplanar(&mut self.enamel)
    }
}
