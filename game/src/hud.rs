//! The play screen's HUD, drawn from [`HudView`] with egui.
//!
//! M0 keeps it to what walking needs, already in the theme's spirit
//! (chapter 05 §5.3: a HUD that recedes; thin brass lines, no boxes): a
//! compass strip with the landmarks on it, the place name as you arrive,
//! a short line when something is refused, and the controls for the first
//! seconds. The themed HUD (Engine `UiSkin`) replaces this in M3.

use crate::view::{HudView, Pace};
use engine::ui::egui::{self, Align2, Color32, FontId, Pos2, Shape, Stroke};
use solvane_areas::SiteKind;

const BRASS: Color32 = Color32::from_rgb(226, 204, 150);
const PALE: Color32 = Color32::from_rgb(244, 236, 214);

fn fade(c: Color32, a: f32) -> Color32 {
    let a = a.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * a) as u8)
}

/// Text with a soft dark shadow, so it reads on bright sky and barley.
fn text(p: &egui::Painter, at: Pos2, align: Align2, s: &str, size: f32, color: Color32) {
    let font = FontId::proportional(size);
    let shadow = fade(Color32::BLACK, color.a() as f32 / 255.0 * 0.55);
    for (dx, dy) in [(1.0, 1.0), (0.0, 1.5), (1.5, 0.0)] {
        p.text(at + egui::vec2(dx, dy), align, s, font.clone(), shadow);
    }
    p.text(at, align, s, font, color);
}

/// Compass letters in Engine's yaw. Engine's sky puts the noon sun at +Z
/// (south) and sunrise at +X (east), so yaw 0 faces south, 90 east, 180
/// north and 270 west (turning right lowers the yaw).
const CARDINALS: [(f32, &str); 8] = [
    (0.0, "S"),
    (45.0, "SE"),
    (90.0, "E"),
    (135.0, "NE"),
    (180.0, "N"),
    (225.0, "NW"),
    (270.0, "W"),
    (315.0, "SW"),
];

/// Where a bearing sits on the strip: -1 (left end) .. 1 (right end), or
/// None outside the strip's 180 degrees.
fn strip_x(bearing: f32, heading: f32) -> Option<f32> {
    let rel = crate::bot::angle_diff(bearing, heading);
    // Higher yaw is to the left on screen.
    (rel.abs() <= 90.0).then_some(-rel / 90.0)
}

pub fn draw(ctx: &egui::Context, v: &HudView, time_s: f32) {
    let screen = ctx.screen_rect();
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("solvane_hud"),
    ));
    let (w, h) = (screen.width(), screen.height());
    let scale = (h / 768.0).clamp(0.75, 2.0);

    // Compass: a thin line fading out at both ends, ticks, cardinal letters,
    // the places as small brass marks, a notch for where you face.
    let cx = w * 0.5;
    let cy = 30.0 * scale;
    let half = 260.0 * scale;
    let segments = 48;
    for i in 0..segments {
        let a = i as f32 / segments as f32 * 2.0 - 1.0;
        let b = (i + 1) as f32 / segments as f32 * 2.0 - 1.0;
        let alpha = 1.0 - ((a + b) * 0.5).abs().powf(2.0);
        p.line_segment(
            [Pos2::new(cx + a * half, cy), Pos2::new(cx + b * half, cy)],
            Stroke::new(1.0 * scale, fade(BRASS, alpha * 0.8)),
        );
    }
    let mut deg = 0.0;
    while deg < 360.0 {
        if let Some(x) = strip_x(deg, v.heading_deg) {
            let alpha = 1.0 - x.abs().powf(2.0);
            let at = Pos2::new(cx + x * half, cy);
            if let Some((_, name)) = CARDINALS.iter().find(|(d, _)| (*d - deg).abs() < 0.1) {
                let size = if name.len() == 1 { 15.0 } else { 11.0 } * scale;
                text(
                    &p,
                    at - egui::vec2(0.0, 4.0 * scale),
                    Align2::CENTER_BOTTOM,
                    name,
                    size,
                    fade(PALE, alpha),
                );
            } else {
                p.line_segment(
                    [
                        at - egui::vec2(0.0, 3.0 * scale),
                        at + egui::vec2(0.0, 3.0 * scale),
                    ],
                    Stroke::new(1.0 * scale, fade(BRASS, alpha * 0.7)),
                );
            }
        }
        deg += 15.0;
    }
    // Where you face: a small notch under the line.
    let n = Pos2::new(cx, cy + 3.0 * scale);
    p.add(Shape::convex_polygon(
        vec![
            n,
            n + egui::vec2(-4.0 * scale, 6.0 * scale),
            n + egui::vec2(4.0 * scale, 6.0 * scale),
        ],
        BRASS,
        Stroke::NONE,
    ));
    // Only the named place nearest the middle gets its name, so they never overlap.
    let named = v
        .marks
        .iter()
        .filter(|m| m.kind != SiteKind::Poi)
        .filter_map(|m| strip_x(m.bearing_deg, v.heading_deg).map(|x| (x.abs(), m.label.clone())))
        .filter(|(x, _)| *x < 0.35)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, l)| l);
    for m in &v.marks {
        let Some(x) = strip_x(m.bearing_deg, v.heading_deg) else {
            continue;
        };
        let alpha = 1.0 - x.abs().powf(2.0);
        let at = Pos2::new(cx + x * half, cy);
        let r = match m.kind {
            SiteKind::Landmark => 4.5,
            SiteKind::Spot => 3.5,
            SiteKind::Poi => 2.0,
        } * scale;
        let diamond = vec![
            at + egui::vec2(0.0, -r),
            at + egui::vec2(r, 0.0),
            at + egui::vec2(0.0, r),
            at + egui::vec2(-r, 0.0),
        ];
        p.add(Shape::convex_polygon(
            diamond,
            fade(PALE, alpha),
            Stroke::new(1.0_f32, fade(Color32::BLACK, alpha * 0.4)),
        ));
        // Names for the big places when they are near the middle.
        if named.as_deref() == Some(m.label.as_str()) {
            let label = format!("{}  {:.0} m", m.label, m.distance_m);
            let a = alpha * (1.0 - x.abs() / 0.35).min(1.0);
            text(
                &p,
                at + egui::vec2(0.0, 12.0 * scale),
                Align2::CENTER_TOP,
                &label,
                11.5 * scale,
                fade(PALE, a * 0.85),
            );
        }
    }

    // The place name as you arrive.
    if let Some(b) = &v.banner {
        let a = b.alpha();
        let at = Pos2::new(cx, h * 0.2);
        let title = b.title.to_uppercase();
        text(
            &p,
            at,
            Align2::CENTER_CENTER,
            &title,
            34.0 * scale,
            fade(PALE, a),
        );
        let line = 150.0 * scale * (0.6 + 0.4 * a);
        let y = at.y + 26.0 * scale;
        for side in [-1.0f32, 1.0] {
            p.line_segment(
                [
                    Pos2::new(cx + side * 14.0 * scale, y),
                    Pos2::new(cx + side * line, y),
                ],
                Stroke::new(1.0 * scale, fade(BRASS, a * 0.9)),
            );
        }
        p.add(Shape::convex_polygon(
            vec![
                Pos2::new(cx, y - 4.0 * scale),
                Pos2::new(cx + 4.0 * scale, y),
                Pos2::new(cx, y + 4.0 * scale),
                Pos2::new(cx - 4.0 * scale, y),
            ],
            fade(BRASS, a),
            Stroke::NONE,
        ));
        if let Some(sub) = &b.subtitle {
            text(
                &p,
                Pos2::new(cx, y + 16.0 * scale),
                Align2::CENTER_CENTER,
                sub,
                15.0 * scale,
                fade(BRASS, a),
            );
        }
    }

    // A refused intent: one short line, fading.
    if let Some((msg, age)) = v.refusal {
        let a = (1.0 - age / 2.0).clamp(0.0, 1.0);
        text(
            &p,
            Pos2::new(cx, h * 0.62),
            Align2::CENTER_CENTER,
            msg,
            17.0 * scale,
            fade(Color32::from_rgb(240, 160, 130), a),
        );
    }

    // Auto-run shows while on; the controls for the first seconds.
    if v.pace == Pace::AutoRun {
        text(
            &p,
            Pos2::new(cx, h - 70.0 * scale),
            Align2::CENTER_CENTER,
            "Auto-run",
            14.0 * scale,
            fade(BRASS, 0.9),
        );
    }
    let hint_a = (1.0 - (time_s - 10.0) / 2.0).clamp(0.0, 1.0);
    if hint_a > 0.0 {
        text(
            &p,
            Pos2::new(cx, h - 36.0 * scale),
            Align2::CENTER_CENTER,
            "W / S  run    A / D  turn    Q / E  step aside    Space  jump    R  auto-run    Shift  walk    right mouse  look",
            13.0 * scale,
            fade(PALE, hint_a * 0.8),
        );
    }
}
