//! What the gangs left on it: names, lamps, a toll gate that still asks for
//! carts, the winch that turns and the sheds that hang under the road.
use super::gallery::LOW;
use super::*;
use crate::dungeon::landmarks::forms::hoop;
use engine::texgen::RoofLayer;

/// About four hundred goblins signed the ironwork, half on either truss.
const NAMES_A_SIDE: usize = 200;
const WARM: (u8, u8, u8) = (255, 176, 92);

fn warm() -> Color {
    rgb(WARM.0, WARM.1, WARM.2)
}

impl Iron<'_, '_> {
    pub(super) fn works(&mut self) -> EngineResult<()> {
        self.signatures()?;
        self.lamps()?;
        self.toll_gate()?;
        self.barrier()?;
        self.winch()?;
        self.sheds()?;
        self.furnish()
    }

    pub(super) fn place(&self, p: Vec3, yaw: f32) -> Place {
        let p = self.s.at + p;
        Place::new(p.x, p.y, p.z).with_yaw_deg(yaw)
    }

    /// A brass tally for each, on the inner face of the parapets, scratched
    /// rather than engraved.
    fn signatures(&mut self) -> EngineResult<()> {
        for sign in [-1., 1.] {
            let mut left = NAMES_A_SIDE;
            let mut z = 5.4;
            while left > 0 && z < GAP - 5. {
                z += self.rng.range([0.43, 0.6]);
                // A name needs a plate to be riveted to.
                if !self
                    .plated
                    .iter()
                    .any(|&(side, a, b)| side == sign && (a..b).contains(&z))
                {
                    continue;
                }
                let rows = self.rng.count([1, 2]) as usize;
                for row in 0..rows.min(left) {
                    let y = CLEARANCE + 0.78 - row as f32 * 0.27 + self.rng.range([-0.05, 0.05]);
                    self.tally(sign, y, z)?;
                    left -= 1;
                }
            }
        }
        Ok(())
    }

    fn tally(&mut self, sign: f32, y: f32, z: f32) -> EngineResult<()> {
        let turn = self.rng.range([-0.12, 0.12]);
        let (s, c) = turn.sin_cos();
        let axes = [Vec3::X, v(0., c, s), v(0., -s, c)];
        let half = v(
            0.01,
            self.rng.range([0.055, 0.08]),
            self.rng.range([0.13, 0.2]),
        );
        let p = v((GIRDER - 0.062) * sign, y, z);
        let dye = match self.rng.count([0, 5]) {
            0 => copper(),
            1 => verdigris(),
            _ => brass(),
        };
        crate::dungeon::add_turned_box(&mut self.small, p, axes, half, dye)?;
        let strokes = self.rng.count([4, 8]);
        let step = half.z * 1.6 / strokes as f32;
        for k in 0..strokes {
            let along = -half.z * 0.8 + (k as f32 + 0.5) * step;
            let tall = half.y * self.rng.range([0.3, 0.62]);
            let slant = self.rng.range([-0.5, 0.5]) * step;
            let face = p - Vec3::X * (sign * 0.012);
            let a = face + axes[2] * (along - slant) - axes[1] * tall;
            let b = face + axes[2] * (along + slant) + axes[1] * tall;
            bar(&mut self.small, a, b, 0.008, 0.009, tarred())?;
        }
        Ok(())
    }

    /// A ship's lantern on a bracket, its flame behind bars.
    fn lantern(&mut self, hook: Vec3, drop: f32) -> EngineResult<()> {
        let p = hook - Vec3::Y * drop;
        bar(
            &mut self.metal,
            hook,
            p + Vec3::Y * 0.42,
            0.03,
            0.03,
            tarred(),
        )?;
        for (dy, w, h, dye) in [
            (-0.3, 0.34, 0.07, brass()),
            (0.24, 0.38, 0.06, brass()),
            (0.3, 0.26, 0.09, copper()),
            (0.39, 0.12, 0.08, brass()),
        ] {
            block(&mut self.metal, p + Vec3::Y * dy, v(w, h, w), dye)?;
        }
        block(
            &mut self.glow,
            p - Vec3::Y * 0.2,
            v(0.13, 0.32, 0.13),
            warm(),
        )?;
        for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let c = p + v(x * 0.13, -0.24, z * 0.13);
            block(&mut self.metal, c, v(0.028, 0.49, 0.028), tarred())?;
        }
        self.s.art.lanterns.push(self.s.at + p);
        Ok(())
    }

    fn lamps(&mut self) -> EngineResult<()> {
        for (i, z) in [25., 45., 65., 85., 105., 125.].into_iter().enumerate() {
            // Under the cross frames, first left and then right of the carts.
            let x = if i % 2 == 0 { -4.4 } else { 4.4 };
            let y = bow(z) - 0.95;
            let drop = (y - CLEARANCE - 4.6).max(0.6);
            self.lantern(v(x, y, z), drop)?;
        }
        for z in [40., 72., 88., 118.] {
            self.lantern(v(8.2, 30.6, z), 2.6)?;
        }
        Ok(())
    }

    /// The board over the road, the barrier and the money box. On foot it
    /// is free, so the pole stands open.
    fn toll_gate(&mut self) -> EngineResult<()> {
        let z = 11.;
        for sign in [-1., 1.] {
            let foot = v(sign * 5.55, CLEARANCE, z);
            let dye = iron(&mut self.rng);
            bar(
                &mut self.metal,
                foot + Vec3::Y * 0.04,
                foot + Vec3::Y * 5.6,
                0.36,
                0.36,
                dye,
            )?;
            block(&mut self.metal, foot, v(0.62, 0.3, 0.62), tarred())?;
            self.s.solid(foot, v(0.5, 5.6, 0.5));
            bar(
                &mut self.metal,
                foot + v(0., 3.9, 0.),
                foot + v(-sign * 1.5, 5.4, 0.),
                0.16,
                0.2,
                dye,
            )?;
        }
        joist(
            &mut self.metal,
            v(-5.9, CLEARANCE + 5.75, z),
            v(5.9, CLEARANCE + 5.75, z),
            0.34,
            0.46,
            iron(&mut self.rng),
        )?;
        for (k, face) in [(0., 180.), (0.44, 0.)] {
            let board = v(0., CLEARANCE + 4.55, z - 0.22 + k);
            block(
                &mut self.wood,
                board - Vec3::Y * 0.55,
                v(6.4, 1.1, 0.08),
                rgb(150, 126, 98),
            )?;
            let text = if face > 90. {
                "ON FOOT FREE"
            } else {
                "CARTS PAY"
            };
            let sign = Inscription::new(SignFont::Noble, 5.6, 0.8).raised(text, 0.05, brass())?;
            let out = if face > 90. { -0.045 } else { 0.045 };
            self.s
                .art
                .fixed(sign, self.place(board + Vec3::Z * out, face), false);
        }
        for x in [-2.4, 2.4] {
            for dz in [-0.2, 0.2] {
                bar(
                    &mut self.metal,
                    v(x, CLEARANCE + 5.05, z + dz),
                    v(x, CLEARANCE + 5.6, z + dz),
                    0.05,
                    0.05,
                    tarred(),
                )?;
            }
        }
        Ok(())
    }

    /// The pole that stops a cart, up as it is all day, with its counterweight.
    fn barrier(&mut self) -> EngineResult<()> {
        let pivot = v(-4.75, CLEARANCE + 1.05, 8.4);
        for dx in [-0.17, 0.17] {
            block(
                &mut self.metal,
                v(pivot.x + dx, CLEARANCE + 0.03, pivot.z),
                v(0.09, 1.27, 0.4),
                iron(&mut self.rng),
            )?;
        }
        block(
            &mut self.metal,
            pivot.with_y(CLEARANCE),
            v(0.7, 0.09, 0.8),
            tarred(),
        )?;
        self.s.solid(pivot.with_y(CLEARANCE), v(0.6, 2., 0.7));
        let up = v(0.34, 1., 0.).normalize();
        for k in 0..9 {
            let (a, b) = (0.5 + k as f32 * 0.72, 0.5 + (k + 1) as f32 * 0.72);
            let dye = if k % 2 == 0 {
                rgb(150, 52, 40)
            } else {
                rgb(204, 190, 164)
            };
            let thin = 0.17 - k as f32 * 0.008;
            bar(
                &mut self.wood,
                pivot + up * a,
                pivot + up * b,
                thin,
                thin,
                dye,
            )?;
        }
        cut(
            &mut self.metal,
            pivot - up * 0.75,
            pivot + up * 0.55,
            0.26,
            0.26,
            iron(&mut self.rng),
        )?;
        cut(
            &mut self.metal,
            pivot - up * 0.95,
            pivot - up * 0.45,
            0.32,
            0.42,
            tarred(),
        )?;
        Ok(())
    }

    /// A geared drum with its rope over the side, still turning.
    fn winch(&mut self) -> EngineResult<()> {
        let axle = v(17.2, LOW + 1.5, 99.);
        for dz in [-1.5, 1.5] {
            for dx in [-0.9, 0.9] {
                bar(
                    &mut self.metal,
                    axle + v(dx, -1.5, dz),
                    axle + v(0., 0.12, dz),
                    0.2,
                    0.2,
                    iron(&mut self.rng),
                )?;
            }
            block(
                &mut self.metal,
                axle + v(0., -0.2, dz),
                v(0.5, 0.4, 0.3),
                brass(),
            )?;
        }
        self.s.solid(v(axle.x, LOW, axle.z), v(2.1, 2.4, 3.4));
        let round = |m: &mut Mesh, r: f32, long: f32, dz: f32, dye: Color| {
            m.append_translated(
                &Mesh::cylinder(axle + Vec3::Z * dz, Vec3::Z, r, long, 20, dye)?,
                Vec3::ZERO,
            )
        };
        round(&mut self.metal, 0.1, 3.7, 0., tarred())?;
        round(&mut self.wood, 0.42, 2.2, 0., rgb(150, 120, 86))?;
        for k in 0..13 {
            hoop(
                &mut self.wood,
                axle + Vec3::Z * (k as f32 * 0.13 - 0.78),
                Vec3::X,
                Vec3::Y,
                0.45,
                0.12,
                rgb(190, 160, 112),
            )?;
        }
        let wheel = crate::towns::landmarks::cinderwick::wheel(1.25)?;
        let hub = self.place(axle + Vec3::Z * 1.95, 0.);
        self.s.art.wheel(wheel, hub, 9.);
        // The fall goes out over a jib and down to a crate above the surf.
        let head = v(23.4, LOW + 4.6, 99.);
        bar(
            &mut self.metal,
            v(19.6, LOW, 99.),
            head,
            0.26,
            0.3,
            iron(&mut self.rng),
        )?;
        bar(
            &mut self.metal,
            v(16.2, LOW + 3.6, 97.),
            head,
            0.09,
            0.09,
            tarred(),
        )?;
        bar(
            &mut self.metal,
            v(16.2, LOW, 97.),
            v(16.2, LOW + 3.7, 97.),
            0.2,
            0.2,
            tarred(),
        )?;
        bar(
            &mut self.wood,
            axle + Vec3::Y * 0.5,
            head,
            0.05,
            0.05,
            rgb(190, 160, 112),
        )?;
        bar(
            &mut self.wood,
            head,
            v(head.x, 10.4, head.z),
            0.05,
            0.05,
            rgb(190, 160, 112),
        )?;
        block(
            &mut self.wood,
            v(head.x, 8.2, head.z),
            v(1.7, 1.5, 1.7),
            rgb(150, 118, 84),
        )?;
        for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
            bar(
                &mut self.wood,
                v(head.x, 10.45, head.z),
                v(head.x + x, 9.6, head.z + z),
                0.04,
                0.04,
                rgb(190, 160, 112),
            )?;
        }
        Ok(())
    }

    /// Three sheds slung on chains under the road: patched boards, a tin
    /// roof and a stove pipe each, no two level.
    fn sheds(&mut self) -> EngineResult<()> {
        let mut tin = Mesh::new();
        for (x, y, z, w, d, turn) in [
            (-6.2, 19.6, 48., 4.6, 5.6, 6.),
            (-3.4, 20.8, 74., 5.8, 4.8, -4.),
            (-7.4, 18.7, 112., 4.4, 6.4, 9.),
        ] {
            let place = Place::new(x, y, z)
                .with_yaw_deg(turn)
                .with_roll_deg(turn * 0.3);
            let m = place.to_matrix();
            self.shed(&mut tin, m, w, d)?;
            for (sx, sz) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let eave = m.transform_point3(v(sx * w * 0.5, 2.85, sz * d * 0.5));
                let hook = v(eave.x.clamp(-7.2, 7.2) * 0.96, 26.4, eave.z);
                bar(&mut self.metal, eave, hook, 0.08, 0.08, tarred())?;
            }
        }
        texture_layer(RoofLayer::Corrugated).apply_triplanar(&mut tin)?;
        let at = self.place(Vec3::ZERO, 0.);
        self.s.art.add(tin, at);
        Ok(())
    }

    fn shed(&mut self, tin: &mut Mesh, m: Mat4, w: f32, d: f32) -> EngineResult<()> {
        let local = |p: Vec3| m * Mat4::from_translation(p);
        add_box(
            &mut self.wood,
            &local(v(0., -0.2, 0.)),
            v(w + 0.5, 0.2, d + 0.5),
            rgb(128, 108, 84),
        )?;
        for (long, off, side) in [(w, d * 0.5, true), (d, w * 0.5, false)] {
            for sign in [-1., 1.] {
                let mut s = -long * 0.5;
                while s < long * 0.5 - 0.05 {
                    let b = self.rng.range([0.22, 0.4]).min(long * 0.5 - s);
                    let k = self.rng.range([0.55, 1.1]);
                    let dye = rgb((160. * k) as u8, (132. * k) as u8, (102. * k) as u8);
                    let c = s + b * 0.5;
                    // A window in the middle of each wall, lit from the stove.
                    let open = c.abs() < 0.62;
                    let out = off * sign + self.rng.range([-0.015, 0.015]);
                    let size = |h: f32| {
                        if side {
                            v(b - 0.015, h, 0.09)
                        } else {
                            v(0.09, h, b - 0.015)
                        }
                    };
                    let at = |y: f32| if side { v(c, y, out) } else { v(out, y, c) };
                    if open {
                        add_box(&mut self.wood, &local(at(0.)), size(1.1), dye)?;
                        add_box(&mut self.wood, &local(at(2.1)), size(0.9), dye)?;
                    } else {
                        add_box(
                            &mut self.wood,
                            &local(at(0.)),
                            size(3. - self.rng.range([0., 0.05])),
                            dye,
                        )?;
                    }
                    s += b;
                }
                let pane = if side {
                    v(1.3, 1., 0.03)
                } else {
                    v(0.03, 1., 1.3)
                };
                let back = (off - 0.1) * sign;
                let at = if side {
                    v(0., 1.1, back)
                } else {
                    v(back, 1.1, 0.)
                };
                add_box(&mut self.glow, &local(at), pane, rgb(120, 66, 28))?;
            }
        }
        for sign in [-1., 1.] {
            let slope = m
                * Mat4::from_translation(v(sign * (w * 0.27), 3.42, 0.))
                * Mat4::from_rotation_z(-sign * 0.5);
            let dye = if sign > 0. {
                rgb(176, 92, 64)
            } else {
                rgb(150, 104, 84)
            };
            add_box(tin, &slope, v(w * 0.68, 0.06, d + 0.9), dye)?;
        }
        let flue = m.transform_point3(v(w * 0.24, 3.2, d * 0.2));
        let top = m.transform_point3(v(w * 0.24, 5.2, d * 0.2));
        bar(&mut self.metal, flue, top, 0.24, 0.24, tarred())?;
        self.s.art.steam.push(self.s.at + top);
        Ok(())
    }

    /// Finished models: the nest, the chest and what the fitters needed.
    fn furnish(&mut self) -> EngineResult<()> {
        let things = [
            ("sovereign/prop_siren_nest.glb", v(15.4, LOW, 59.), 40.),
            ("sovereign/prop_rope_coil.glb", v(12.2, LOW, 95.2), 10.),
            ("sovereign/prop_rope_coil.glb", v(18.9, LOW, 104.6), 70.),
            ("camps/prop_supply_crates.glb", v(18.4, LOW, 93.), 80.),
        ];
        for (file, p, yaw) in things {
            let at = self.place(p, yaw);
            self.s.art.prop(file, at)?;
        }
        Ok(())
    }
}
