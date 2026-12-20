//! Perspective rings and filaments for Engine's independent presentation
//! thread. Nothing here needs the streaming world, textures or a game tick.
use super::journey::{Form, Passage, Style};
use engine::egui::{self, vec2, Color32, Mesh, Pos2, Vec2};
use engine::prelude::*;
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub(super) fn screen(p: Passage) -> LoadingScreen {
    let [r, g, b] = p.start.ink;
    let start = OnceLock::new();
    LoadingScreen::new(move |ui, f| {
        let t = (f.time - *start.get_or_init(|| f.time)).max(0.);
        paint(ui, p, t, 1. - f.alpha);
    })
    .clear(rgb(r, g, b))
}

pub(super) fn paint(ui: &UiFrame, p: Passage, t: f32, exit: f32) {
    let ctx = ui.ctx();
    let rect = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("journey"),
    ));
    painter.add(egui::Shape::mesh(draw(p, rect, t, exit)));
}

fn fade(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    super::blend(a, b, t)
}
fn dye(rgb: [u8; 3], alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], (alpha * 255.) as u8)
}

struct Lens {
    centre: Pos2,
    reach: f32,
    time: f32,
    iris: f32,
    alpha: f32,
    s: Style,
}

impl Lens {
    fn new(p: Passage, rect: egui::Rect, t: f32, exit: f32) -> Self {
        let exit = exit.clamp(0., 1.);
        let shift = (t * 0.36 + exit).min(1.);
        let mut s = p.start;
        s.light = fade(s.light, p.end.light, shift);
        s.spark = fade(s.spark, p.end.spark, shift);
        s.ink = fade(s.ink, p.end.ink, shift);
        let reach = rect.size().length() * 0.55;
        let time = t * s.rate;
        let bend =
            vec2((time * 0.77).sin(), (time * 0.97).sin()) * rect.height() * 0.067 * (1. - exit);
        Self {
            centre: rect.center() + bend,
            reach,
            time,
            iris: exit * exit * reach * 1.12,
            alpha: (1. - exit) * 4.,
            s,
        }
    }

    // Radius from the perspective divide. Depth wraps offscreen, never at
    // the near clip. Moving the opening out uncovers the rendered world.
    fn project(&self, z: f32) -> f32 {
        self.iris + self.reach * 0.88 / (z + 0.38)
    }

    fn ring(&self, z: f32) -> Vec2 {
        let r = self.project(z);
        let bend = vec2((z * 0.28 + self.time).sin(), (z * 0.19 - self.time).cos());
        bend * (r - self.iris) * 0.12
    }

    fn contour(&self, a: f32, z: f32) -> f32 {
        let phase = self.s.twist * (self.time + z * 0.35);
        let q = (a + phase) * self.s.rays as f32;
        let tooth = q.cos();
        let facet = (q / TAU + 0.5).rem_euclid(1.) - 0.5;
        match self.s.form {
            Form::Prism => 1. + 0.34 * facet.abs(),
            Form::Gear => 1. + 0.08 * (tooth * 5.).clamp(-1., 1.),
            Form::Forge => 1. / (facet * TAU / 8.).cos(),
            Form::Seal => 1. + 0.05 * tooth.max(0.).powi(4),
            Form::Vine => 1. + 0.095 * (q + (z * 0.53).sin()).cos() + 0.055 * (q * 2. - z).sin(),
            Form::Tide => 1. + 0.115 * (q + (q * 0.5 + z).sin()).cos(),
            Form::Leaf => 1. + 0.095 * tooth + 0.06 * (q * 2. + z).sin(),
            Form::Scale => 1. + 0.18 * tooth.abs(),
            Form::Ice => 1. + 0.22 * facet.abs() + 0.04 * (q * 4.).sin(),
            Form::Rift => 1. + 0.14 * tooth + 0.046 * (a * 27. + z * 1.4).sin(),
        }
    }

    fn at(&self, z: f32, a: f32) -> Pos2 {
        let r = self.project(z);
        self.centre
            + self.ring(z)
            + Vec2::angled(a) * (self.iris + (r - self.iris) * self.contour(a, z))
    }

    // A continuous opaque backing even when the passage curves sharply.
    fn lining(&self, m: &mut Mesh) {
        let s = self.s;
        let radii = [0., 0.035, 0.12, 0.31, 0.66, 1.3];
        let base = if s.form == Form::Rift { s.ink } else { s.spark };
        let alpha = self.alpha.min(1.);
        for (i, &r) in radii.iter().enumerate() {
            let color = match i {
                0 => base,
                1 => s.light,
                2 => fade(s.ink, s.light, 0.37),
                _ => s.ink,
            };
            for j in 0..=96 {
                let a = TAU * (j % 96) as f32 / 96.;
                let glow = 0.105 * (1. + (a * 3. + self.time + r * 6.).sin());
                let c = fade(color, s.light, glow);
                let pt = self.centre + Vec2::angled(a) * (self.iris + self.reach * r);
                m.colored_vertex(pt, dye(c, alpha));
                if i > 0 && j > 0 {
                    connect(m, 97);
                }
            }
        }
    }

    fn ribs(&self, m: &mut Mesh) {
        let s = self.s;
        let n = usize::from(s.rays).max(8) * 12;
        let shift = (self.time * 2.35).rem_euclid(1.);
        for k in (0..32).rev() {
            let z = k as f32 + 1. - shift;
            let glow = (1. - z / 32.).min(1.) * self.alpha.min(1.);
            let stride = (n + 1) as u32;
            for (i, (dz, strength)) in [
                (0.32, 0.),
                (0.08, 0.33),
                (0.0, 1.),
                (-0.034, 0.45),
                (-0.19, 0.),
            ]
            .into_iter()
            .enumerate()
            {
                for j in 0..=n {
                    let a = (j % n) as f32 * TAU / n as f32;
                    let light = (a * 3. + z * 0.81 - self.time).sin() * 0.5 + 0.5;
                    let c = fade(s.light, s.spark, light * strength);
                    let alpha = glow * strength * (0.24 + 0.63 * light);
                    m.colored_vertex(self.at(z + dz, a), dye(c, alpha));
                    if j > 0 && i > 0 {
                        connect(m, stride)
                    }
                }
            }
        }
    }

    fn strands(&self, m: &mut Mesh) {
        let s = self.s;
        let rays = s.rays as usize;
        for i in 0..rays * 3 {
            let strand = (i / rays) as f32;
            let phase = (i % rays) as f32 * TAU / rays as f32;
            for j in 0..=80 {
                let z = 0.14 + (j as f32 * 0.063).powi(2);
                let sway = (z * 0.67 + self.time * 1.6 + phase * 2. + strand).sin();
                let wave = if matches!(s.form, Form::Leaf | Form::Vine | Form::Tide) {
                    0.28
                } else {
                    0.11
                };
                let a = phase - s.twist * (self.time + z * 0.35) + wave * sway;
                let width = if strand == 0. { 0.17 } else { 0.024 };
                let glow = (0.50 + 0.39 * sway) * (1. - z / 27.) * self.alpha.min(1.);
                let c = if strand == 0. { s.light } else { s.spark };
                // A soft ribbon with a bright moving crease. Both sides
                // feather to zero even when it fills the screen.
                for (i, (side, weight)) in [(-1., 0.), (0., 0.86), (0.28, 0.33), (1., 0.)]
                    .into_iter()
                    .enumerate()
                {
                    m.colored_vertex(self.at(z, a + side * width), dye(c, glow * weight));
                    if j > 0 && i > 0 {
                        connect(m, 4)
                    }
                }
            }
        }
    }

    fn motes(&self, m: &mut Mesh) {
        let s = self.s;
        for i in 0..260 {
            let seed = crate::rng::hash_unit32(i + 702);
            let d = crate::rng::hash_unit32(i + 139);
            let z = (d * 23. - self.time * (1.55 + seed * 3.)).rem_euclid(23.);
            let a = seed * TAU + self.time * s.twist + 0.19 * (z * 0.62 + seed * 27.).sin();
            let ray = Vec2::angled(a);
            let r = self.project(z) - self.iris;
            let pt = self.centre + ray * (self.iris + r * (0.76 + 0.55 * d));
            let axis = ray * (0.006 + 0.055 * seed * seed) * r;
            let wing = ray.rot90()
                * r
                * if matches!(s.form, Form::Leaf | Form::Vine | Form::Ice) {
                    0.015
                } else {
                    0.005
                };
            let alpha = self.alpha.min(1.) * (1. - z / 23.) * (z * 6.).min(1.);
            let k = m.vertices.len() as u32;
            for (p, w) in [
                (pt + axis, 1.),
                (pt + wing, 0.72),
                (pt - axis, 0.),
                (pt - wing, 0.55),
            ] {
                m.colored_vertex(p, dye(s.spark, alpha * w));
            }
            m.add_triangle(k, k + 1, k + 2);
            m.add_triangle(k, k + 2, k + 3);
        }
    }
}

fn connect(m: &mut Mesh, stride: u32) {
    let b = m.vertices.len() as u32 - 1;
    let a = b - stride;
    m.add_triangle(a - 1, a, b);
    m.add_triangle(a - 1, b, b - 1);
}

fn draw(p: Passage, rect: egui::Rect, t: f32, exit: f32) -> Mesh {
    let lens = Lens::new(p, rect, t, exit);
    let mut m = Mesh::default();
    let rays = usize::from(lens.s.rays);
    let count = 6 * 97 + 32 * 5 * (12 * rays.max(8) + 1) + rays * 3 * 81 * 4 + 260 * 4;
    m.vertices.reserve(count);
    m.indices.reserve(6 * count);
    lens.lining(&mut m);
    lens.ribs(&mut m);
    lens.strands(&mut m);
    lens.motes(&mut m);
    m
}
