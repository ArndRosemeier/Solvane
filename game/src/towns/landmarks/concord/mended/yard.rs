//! The fitters' yard on Concord Rise, where the iron for the gap was laid
//! out: spare lengths of rib, joists nobody carried up, the derrick, and the
//! small arch the gangs built first to see whether it would stand.
use super::*;

/// The yard's middle, from the bridge's northern foot.
pub(super) const AT: [f32; 2] = [-34., -72.];
/// The trial arch: a tenth of the span.
const TRIAL: f32 = 16.;

pub(in crate::towns::landmarks::concord) fn build(
    art: &mut Art,
    land: &Continent,
    foot: Vec3,
) -> EngineResult<()> {
    let (x, z) = (foot.x + AT[0], foot.z + AT[1]);
    let at = v(x, land.height(x, z), z);
    let ground = |p: [f32; 2]| land.height(at.x + p[0], at.z + p[1]) - at.y;
    let mut section = Section {
        at,
        art,
        stone: Mesh::new(),
        paving: Mesh::new(),
        trim: Mesh::new(),
        glow: Mesh::new(),
    };
    let mut iron = Iron {
        s: &mut section,
        metal: Mesh::new(),
        small: Mesh::new(),
        wood: Mesh::new(),
        rubble: Mesh::new(),
        glow: Mesh::new(),
        plated: vec![],
        rng: Rng::new(1187),
    };
    iron.trial_arch(&ground)?;
    iron.spare_rib(&ground, [-9., -15.], [6., -19.])?;
    iron.spare_rib(&ground, [-19., 2.], [-14., 15.])?;
    iron.joists(&ground, [12., -8.])?;
    iron.planks(&ground, [13., 6.])?;
    iron.derrick(&ground, [2., 13.])?;
    for (file, p, yaw) in [
        ("pockets/prop_forester_cart.glb", [15., 14.], 32.),
        ("pockets/prop_goblin_scrap_pile.glb", [-8., 11.], 80.),
        ("pockets/prop_goblin_scrap_pile.glb", [7., -13.], 210.),
        ("pockets/prop_barrel.glb", [-5.4, 8.6], 0.),
        ("pockets/prop_barrel.glb", [9.2, 9.8], 70.),
        ("pockets/prop_wheelbarrow.glb", [6.6, 4.6], 140.),
        ("pockets/prop_sawhorse_log.glb", [9.4, 1.2], 95.),
        ("camps/prop_supply_crates.glb", [-11.5, 6.5], 20.),
        ("sovereign/prop_rope_coil.glb", [4.4, 9.7], 0.),
    ] {
        let place = iron.place(v(p[0], ground(p) - 0.04, p[1]), yaw);
        iron.s.art.prop(file, place)?;
    }
    iron.finish()
}

impl Iron<'_, '_> {
    /// Two short ribs, a hand's width of road and every hanger in its place,
    /// laid the way the ground is most level.
    fn trial_arch(&mut self, ground: &dyn Fn([f32; 2]) -> f32) -> EngineResult<()> {
        let n = 16;
        let rise = |i: usize| {
            let t = i as f32 / n as f32 * 2. - 1.;
            2.9 * (1. - t * t)
        };
        let s = |i: usize| (i as f32 / n as f32 - 0.5) * TRIAL;
        let fall = |a: [f32; 2]| (ground(a) - ground([-a[0], -a[1]])).abs();
        let cross = fall([0., s(0)]) < fall([s(0), 0.]);
        // Along the arch, up, and across it.
        let to = move |a: f32, y: f32, b: f32| if cross { v(b, y, a) } else { v(a, y, b) };
        let seat = |a: f32| ground(if cross { [0., a] } else { [a, 0.] });
        let base = seat(s(0)).max(seat(s(n))) + 0.55;
        for end in [s(0), s(n)] {
            let low = seat(end) - 0.5;
            let courses = ((base + 0.1 - low) / 0.55).ceil();
            let tall = (base + 0.1 - low) / courses;
            for k in 0..courses as usize {
                let wide = 1. + (courses - 1. - k as f32) * 0.09;
                for half in [-0.5, 0.5] {
                    let c = to(end, low + (k as f32 + 0.5) * tall, half * 1.3 * wide);
                    let size = to(0.78 * wide, tall * 0.5, 0.66 * wide) * v(1., 1.02, 1.);
                    let axes = hewn::axes(self.rng.range([-1.5, 1.5]));
                    hewn::block(
                        &mut self.rubble,
                        c,
                        axes,
                        size,
                        ashlar(),
                        SPLIT,
                        &mut self.rng,
                    )?;
                }
            }
            self.s
                .solid(to(end, low, 0.), to(1.6, base - low + 0.1, 2.6));
        }
        for sign in [-1., 1.] {
            let z = sign * 0.86;
            for i in 0..n {
                let (a, b) = (
                    to(s(i), base + rise(i), z),
                    to(s(i + 1), base + rise(i + 1), z),
                );
                let dye = iron(&mut self.rng);
                joist(&mut self.metal, a, b, 0.2, 0.34, dye)?;
                rivet(
                    &mut self.small,
                    a + to(0., 0., sign * 0.11),
                    to(0., 0., sign),
                    0.05,
                    tarred(),
                )?;
                if i > 0 {
                    bar(
                        &mut self.metal,
                        to(s(i), base + 0.35, z),
                        a,
                        0.06,
                        0.06,
                        tarred(),
                    )?;
                }
            }
            // The tie runs a little inside the arch it holds.
            let tie = z - sign * 0.02;
            joist(
                &mut self.metal,
                to(s(0), base + 0.3, tie),
                to(s(n), base + 0.3, tie),
                0.16,
                0.24,
                iron(&mut self.rng),
            )?;
        }
        for i in 0..38 {
            let along = (i as f32 + 0.5) / 38. - 0.5;
            if i % 11 == 7 {
                continue;
            }
            let k = self.rng.range([0.6, 1.]);
            let dye = rgb((178. * k) as u8, (168. * k) as u8, (158. * k) as u8);
            block(
                &mut self.wood,
                to(along * TRIAL, base + 0.42, 0.),
                to(0.38, 0.06, 1.6),
                dye,
            )?;
        }
        self.s.solid(to(0., base + 0.1, 0.), to(TRIAL, 0.38, 2.));
        for i in [5, 8, 11] {
            let y = base + rise(i);
            bar(
                &mut self.metal,
                to(s(i), y, -0.86),
                to(s(i), y, 0.86),
                0.12,
                0.12,
                iron(&mut self.rng),
            )?;
        }
        Ok(())
    }

    /// A length of bow rib on sleepers in the grass, never needed.
    fn spare_rib(
        &mut self,
        ground: &dyn Fn([f32; 2]) -> f32,
        a: [f32; 2],
        b: [f32; 2],
    ) -> EngineResult<()> {
        let end = |p: [f32; 2]| v(p[0], ground(p), p[1]);
        let (a, b) = (end(a), end(b));
        let along = (b - a).normalize();
        let across = along.cross(Vec3::Y).normalize();
        let up = across.cross(along);
        let long = a.distance(b);
        let corner =
            |s: f32, e: f32, t: f32| a + along * s + across * (e * 1.4) + up * (0.45 + t * 1.05);
        for k in 0..4 {
            let s = (k as f32 + 0.5) / 4. * long;
            let dye = rgb(120, 98, 78);
            bar(
                &mut self.wood,
                corner(s, -1.35, -0.24),
                corner(s, 1.35, -0.24),
                0.32,
                0.4,
                dye,
            )?;
        }
        for (e, t) in [(-1., 0.), (1., 0.), (-1., 1.), (1., 1.)] {
            joist(
                &mut self.metal,
                corner(0., e, t),
                corner(long, e, t),
                0.3,
                0.26,
                iron(&mut self.rng),
            )?;
        }
        let n = (long / 1.7) as usize;
        for i in 0..n {
            let (s, q) = (i as f32 / n as f32 * long, (i + 1) as f32 / n as f32 * long);
            let odd = 0.012 * (i % 2) as f32;
            // Clear of the joists' webs, and the posts clear of the lattice.
            for e in [-1.05, 1.05] {
                let (lo, hi) = if i % 2 == 0 { (s, q) } else { (q, s) };
                let dye = iron(&mut self.rng);
                cut(
                    &mut self.metal,
                    corner(lo, e, 0.),
                    corner(hi, e, 1.),
                    0.07 + odd,
                    0.16,
                    dye,
                )?;
                cut(
                    &mut self.metal,
                    corner(s + 0.1, e * 1.0136, 0.),
                    corner(s + 0.1, e * 1.0136, 1.),
                    0.1,
                    0.18,
                    dye,
                )?;
            }
            let (lo, hi) = if i % 2 == 0 { (-1., 1.) } else { (1., -1.) };
            bar(
                &mut self.metal,
                corner(s, lo, 1.08),
                corner(q, hi, 1.08),
                0.07,
                0.14,
                iron(&mut self.rng),
            )?;
        }
        let lie = span(a, b, 0.);
        let mid = (a + b) * 0.5 + up * 0.95;
        self.s.art.solid(
            Place {
                position: self.s.at + mid,
                ..lie
            },
            v(1.55, 0.85, long * 0.5),
        );
        Ok(())
    }

    fn joists(&mut self, ground: &dyn Fn([f32; 2]) -> f32, at: [f32; 2]) -> EngineResult<()> {
        let y = ground(at);
        for z in [-2.4, 2.4] {
            bar(
                &mut self.wood,
                v(at[0] - 1.5, y + 0.08, at[1] + z),
                v(at[0] + 1.5, y + 0.08, at[1] + z),
                0.3,
                0.5,
                rgb(112, 92, 74),
            )?;
        }
        for (row, n) in [5, 4, 2].into_iter().enumerate() {
            for i in 0..n {
                let x = at[0] + (i as f32 - (n - 1) as f32 * 0.5) * 0.52;
                let slip = self.rng.range([-0.5, 0.5]);
                let turn = self.rng.range([-0.05, 0.05]);
                let lift = y + 0.58 + row as f32 * 0.46;
                let dye = iron(&mut self.rng);
                joist(
                    &mut self.metal,
                    v(x - turn, lift, at[1] - 3.6 + slip),
                    v(x + turn, lift, at[1] + 3.6 + slip),
                    0.34,
                    0.44,
                    dye,
                )?;
            }
        }
        self.s.solid(v(at[0], y, at[1]), v(2.7, 1.75, 7.4));
        Ok(())
    }

    fn planks(&mut self, ground: &dyn Fn([f32; 2]) -> f32, at: [f32; 2]) -> EngineResult<()> {
        let y = ground(at) - 0.1;
        for row in 0..7 {
            for i in 0..5 {
                if row == 6 && i > 2 {
                    continue;
                }
                let k = self.rng.range([0.6, 1.05]);
                let dye = rgb((184. * k) as u8, (168. * k) as u8, (150. * k) as u8);
                let p = v(
                    at[0] + self.rng.range([-0.3, 0.3]),
                    y + 0.2 + row as f32 * 0.14 + (i % 2) as f32 * 0.012,
                    at[1] + (i as f32 - 2.) * 0.44,
                );
                let axes = hewn::axes(self.rng.range([-2.5, 2.5]));
                crate::dungeon::add_turned_box(&mut self.wood, p, axes, v(2.5, 0.055, 0.2), dye)?;
            }
        }
        self.s.solid(v(at[0], y, at[1]), v(5., 1.2, 2.3));
        Ok(())
    }

    /// The derrick that loaded the carts, a joist still in its slings.
    fn derrick(&mut self, ground: &dyn Fn([f32; 2]) -> f32, at: [f32; 2]) -> EngineResult<()> {
        let y = ground(at);
        let (foot, top) = (v(at[0], y - 0.4, at[1]), v(at[0], y + 7.4, at[1]));
        let old = rgb(150, 124, 98);
        bar(&mut self.wood, foot, top, 0.42, 0.42, old)?;
        self.s.solid(foot, v(0.6, 7.8, 0.6));
        for (dx, dz) in [(-5., 2.6), (-3.4, -4.6), (3., 5.4)] {
            let p = [at[0] + dx, at[1] + dz];
            let peg = v(p[0], ground(p), p[1]);
            bar(
                &mut self.wood,
                top - Vec3::Y * 0.2,
                peg,
                0.045,
                0.045,
                rgb(186, 160, 116),
            )?;
            bar(
                &mut self.wood,
                peg - Vec3::Y * 0.3,
                peg + Vec3::Y * 0.5,
                0.16,
                0.16,
                old,
            )?;
        }
        let head = v(at[0] + 4.6, y + 6.5, at[1] - 3.);
        bar(&mut self.wood, foot + Vec3::Y * 1.5, head, 0.28, 0.32, old)?;
        bar(
            &mut self.wood,
            top - Vec3::Y * 0.1,
            head,
            0.06,
            0.06,
            rgb(186, 160, 116),
        )?;
        let hook = head.with_y(y + 3.3);
        bar(&mut self.wood, head, hook, 0.05, 0.05, rgb(186, 160, 116))?;
        block(&mut self.metal, hook, v(0.3, 0.5, 0.22), brass())?;
        let sway = v(0.94, 0.05, 0.34).normalize() * 2.6;
        let low = hook - Vec3::Y * 1.5;
        joist(
            &mut self.metal,
            low - sway,
            low + sway,
            0.34,
            0.44,
            iron(&mut self.rng),
        )?;
        for s in [-0.6, 0.6] {
            bar(
                &mut self.wood,
                hook,
                low + sway * s,
                0.034,
                0.034,
                rgb(186, 160, 116),
            )?;
        }
        Ok(())
    }
}
