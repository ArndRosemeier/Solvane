//! The loading view: a tunnel of moon-glass and bronze rings with golden
//! runes, turning slowly toward a pale light, drawn while the world loads
//! (`calibration/loading/`: the concept it follows).
//!
//! It is an Engine loading screen ([`screen`], `World::show_loading`):
//! painted and presented by a thread of its own, so it keeps turning however
//! long a loading step holds the game. The world is put together behind it
//! and it fades out over the world (`World::hide_loading`).

use engine::egui::{self, pos2, vec2, Align2, Color32, LayerId, Pos2, Shape, Stroke};
use engine::prelude::*;

/// Seconds the view takes to fade away once the world is ready.
pub const FADE_S: f32 = 0.8;

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Light added on top (egui adds a premultiplied colour with alpha 0):
/// glows, glass and sparks brighten what is under them instead of greying it.
fn light(r: u8, g: u8, b: u8, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied(
        (r as f32 * k) as u8,
        (g as f32 * k) as u8,
        (b as f32 * k) as u8,
        0,
    )
}

/// A small fixed set of rune strokes in a unit box (x along the band, y across it).
const RUNES: [&[[f32; 4]]; 8] = [
    &[
        [0.0, -1.0, 0.0, 1.0],
        [0.0, -0.4, 0.6, -1.0],
        [0.0, 0.1, 0.6, -0.5],
    ],
    &[
        [-0.5, 1.0, 0.0, -1.0],
        [0.0, -1.0, 0.5, 1.0],
        [-0.3, 0.2, 0.3, 0.2],
    ],
    &[
        [0.0, -1.0, 0.0, 1.0],
        [0.0, -1.0, 0.6, -0.4],
        [0.6, -0.4, 0.0, 0.2],
    ],
    &[[-0.5, -1.0, 0.5, 1.0], [0.5, -1.0, -0.5, 1.0]],
    &[[0.0, -1.0, 0.0, 1.0], [-0.5, -0.3, 0.5, 0.3]],
    &[
        [-0.4, -1.0, -0.4, 1.0],
        [0.4, -1.0, 0.4, 1.0],
        [-0.4, -1.0, 0.4, 0.0],
    ],
    &[
        [0.0, -1.0, 0.5, 0.0],
        [0.5, 0.0, 0.0, 1.0],
        [0.0, 1.0, -0.5, 0.0],
        [-0.5, 0.0, 0.0, -1.0],
    ],
    &[
        [-0.5, 1.0, 0.0, -1.0],
        [0.0, -1.0, 0.5, 1.0],
        [0.0, -1.0, 0.0, 1.0],
    ],
];

/// A cheap repeatable hash in 0..1.
fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Draws the loading view. `progress` 0..1 fills the bar under the text;
/// `alpha` fades the whole view (1 while loading, down to 0 as the world shows).
/// The loading screen with `text` under the tunnel, in the menu skin.
pub fn screen(skin: &UiSkin, text: impl Into<String>) -> LoadingScreen {
    let text = text.into();
    LoadingScreen::new(move |ui, f| paint(ui, f, &text))
        .skin(skin)
        .clear(rgb(16, 14, 44))
}

/// Paints one frame of the screen (on its own thread, or on the main one
/// while it fades). `f.progress` 0..1 fills the bar under the text;
/// `f.alpha` fades the whole view (1 while loading, down to 0 as the world
/// shows).
fn paint(ui_frame: &UiFrame, f: &LoadingFrame, text: &str) {
    let (progress, alpha) = (f.progress, f.alpha);
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return;
    }
    let ctx = ui_frame.ctx();
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(LayerId::background());
    let t = f.time;
    let size = screen.size();
    let c0 = screen.center();
    let reach = size.length() * 0.5;

    // Night: deep blue-violet, lighter toward the middle.
    painter.rect_filled(screen, 0.0, rgba(16, 14, 44, alpha));
    for k in 0..16 {
        let f = k as f32 / 16.0;
        painter.circle_filled(
            c0,
            reach * (1.0 - f) * 1.05,
            rgba(62, 48, 128, alpha * 0.09),
        );
    }
    // The tunnel bends a little: far rings drift off the centre and back.
    let bend = |z: f32| -> Pos2 {
        let k = (1.0 - z).powi(2);
        c0 + vec2((t * 0.35).sin() * 60.0 * k, (t * 0.27).cos() * 34.0 * k)
    };
    // The light at the end (drawn again over the far rings below).
    let end = bend(1.0);
    let glow = |painter: &egui::Painter, strength: f32| {
        for k in 0..18 {
            let r = reach * 0.42 * (1.0 - k as f32 / 18.0).powi(2) + 8.0;
            painter.circle_filled(end, r, light(210, 206, 255, alpha * 0.11 * strength));
        }
        painter.circle_filled(end, 14.0, light(255, 255, 255, alpha * strength));
    };
    glow(&painter, 1.0);

    // Star dust streaming past, outward from the light.
    for i in 0..220u32 {
        let a = hash(i) * std::f32::consts::TAU + t * 0.25;
        let speed = 0.12 + hash(i + 999) * 0.25;
        let d = (hash(i + 77) + t * speed).fract();
        let r0 = d * d * reach * 1.1;
        let r1 = r0 * (1.0 + 0.01 + 0.02 * d) + 1.0;
        let dir = vec2(a.cos(), a.sin());
        let gold = i % 3 == 0;
        let col = if gold {
            (255, 170, 90)
        } else {
            (210, 220, 255)
        };
        let fade = (d * 3.0).min(1.0) * (1.0 - d).min(0.3) / 0.3;
        painter.line_segment(
            [end + dir * r0, end + dir * r1],
            Stroke::new(
                1.5 + 2.5 * d,
                light(col.0, col.1, col.2, alpha * 0.9 * fade),
            ),
        );
    }

    // Mist: pale spiral arms turning slowly.
    for arm in 0..5 {
        let base = arm as f32 / 5.0 * std::f32::consts::TAU + t * 0.18;
        let pts: Vec<Pos2> = (0..60)
            .map(|j| {
                let f = j as f32 / 59.0;
                let r = 40.0 + f * reach * 1.05;
                let a = base + f * 2.6;
                bend(1.0 - f) + vec2(a.cos(), a.sin() * 0.92) * r
            })
            .collect();
        painter.add(Shape::line(
            pts.clone(),
            Stroke::new(90.0_f32, light(110, 96, 230, alpha * 0.30)),
        ));
        painter.add(Shape::line(
            pts,
            Stroke::new(36.0_f32, light(150, 140, 250, alpha * 0.28)),
        ));
    }

    // The rings: they come toward the viewer and grow, every other one a
    // pale glass band, the rest bronze with runes; far ones fade into the light.
    const RINGS: usize = 13;
    let travel = t * 0.32;
    let mut rings: Vec<(f32, usize)> = (0..RINGS)
        .map(|i| {
            let z = ((i as f32 - travel).rem_euclid(RINGS as f32)) / RINGS as f32;
            let n = (i as f32 - travel).div_euclid(RINGS as f32) as i64;
            (
                z,
                (i as i64 + n * RINGS as i64).rem_euclid(1 << 20) as usize,
            )
        })
        .collect();
    // Far first, so near rings are drawn over them.
    rings.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (z, id) in rings {
        // z 1 is at the light, 0 at the viewer.
        let depth = 0.12 + z * 2.6;
        let r = reach * 0.42 / depth;
        if r > reach * 1.6 {
            continue;
        }
        let at = bend(z);
        // Far rings melt into the light: paler and fainter with depth.
        let vis = alpha * (1.0 - z).powf(1.2) * ((r / reach * 6.0).min(1.0));
        let haze = z.powf(0.8);
        let mix = |c: (u8, u8, u8)| -> (u8, u8, u8) {
            let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * haze) as u8;
            (m(c.0, 226), m(c.1, 228), m(c.2, 255))
        };
        let col = |c: (u8, u8, u8), a: f32| {
            let c = mix(c);
            rgba(c.0, c.1, c.2, a)
        };
        let lit = |c: (u8, u8, u8), a: f32| {
            let c = mix(c);
            light(c.0, c.1, c.2, a)
        };
        let band = r * 0.075;
        let turn =
            t * (0.06 + 0.03 * (id % 3) as f32) * if id % 2 == 0 { 1.0 } else { -1.0 } + id as f32;
        if id % 2 == 0 {
            // Moon-glass: a pale band with a bright inner edge.
            painter.circle_stroke(
                at,
                r,
                Stroke::new(band * 1.6, lit((150, 165, 235), vis * 0.95)),
            );
            painter.circle_stroke(
                at,
                r,
                Stroke::new(band * 0.7, lit((190, 200, 250), vis * 0.85)),
            );
            painter.circle_stroke(
                at,
                r - band * 0.8,
                Stroke::new(2.0_f32, lit((248, 248, 255), vis)),
            );
            painter.circle_stroke(
                at,
                r + band * 0.8,
                Stroke::new(1.0_f32, lit((200, 210, 255), vis * 0.6)),
            );
        } else {
            // Bronze: two rims, a dark teal band and golden runes on it.
            painter.circle_stroke(at, r, Stroke::new(band, col((58, 38, 26), vis * 0.9)));
            painter.circle_stroke(at, r, Stroke::new(band * 0.8, lit((90, 56, 30), vis * 0.5)));
            for side in [0.5, -0.5] {
                painter.circle_stroke(
                    at,
                    r + band * side,
                    Stroke::new(1.0 + band * 0.14, col((206, 150, 80), vis)),
                );
                painter.circle_stroke(
                    at,
                    r + band * side,
                    Stroke::new(1.0 + band * 0.04, lit((255, 210, 140), vis * 0.7)),
                );
            }
            let count = ((r * std::f32::consts::TAU) / (band * 2.6)).clamp(8.0, 64.0) as usize;
            let glyph = band * 0.36;
            let shine = 0.75 + 0.25 * (t * 2.0 + id as f32).sin();
            for g in 0..count {
                let a = turn + g as f32 / count as f32 * std::f32::consts::TAU;
                let (u, v) = (vec2(-a.sin(), a.cos()), vec2(a.cos(), a.sin()));
                let p = at + v * r;
                let rune = RUNES[(id * 7 + g * 3) % RUNES.len()];
                for s in rune {
                    let a0 = p + u * s[0] * glyph + v * s[1] * glyph;
                    let a1 = p + u * s[2] * glyph + v * s[3] * glyph;
                    painter.line_segment(
                        [a0, a1],
                        Stroke::new(
                            (band * 0.07).max(1.2),
                            lit((255, 220, 140), (vis * shine * 1.6).min(1.0)),
                        ),
                    );
                }
            }
        }
    }

    // The light shines through the far rings.
    glow(&painter, 0.8);

    // The words and the bar, in the skin's lettering.
    let ui = ui_frame.skin(f.skin, t).design_height(900.0);
    let s = ui.size();
    ui.label_faded(
        pos2(s.x * 0.5, s.y * 0.84),
        Align2::CENTER_CENTER,
        text,
        "title",
        alpha,
    );
    let w = s.x * 0.22;
    let k = screen.width() / s.x;
    let left = pos2(c0.x - w * 0.5 * k, screen.top() + s.y * 0.885 * k);
    let p = progress.clamp(0.0, 1.0);
    painter.line_segment(
        [left, left + vec2(w * k, 0.0)],
        Stroke::new(2.0_f32, rgba(90, 80, 70, alpha * 0.6)),
    );
    painter.line_segment(
        [left, left + vec2(w * k * p, 0.0)],
        Stroke::new(2.0_f32, rgba(232, 196, 120, alpha)),
    );
}
