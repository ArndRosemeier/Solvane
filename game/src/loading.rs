//! The loading view: a flight down a stone passage, ribbed by arches of
//! engraved bronze and pale moon-glass, with Solvane's own paintings set
//! into its walls like lit windows, toward a silver light where the world
//! waits (`calibration/loading/`: the concepts and the target it follows).
//!
//! It is an Engine loading screen ([`screen`], `World::show_loading`):
//! painted and presented by a thread of its own, so it keeps moving however
//! long a loading step holds the game. The passage is drawn in true
//! perspective with egui meshes (walls in tiled stone, paintings from the
//! skin's image cache, read on background threads), not with a 3D scene:
//! the main thread is busy loading while it shows. The world is put
//! together behind it and it fades out over the world (`World::hide_loading`).

use engine::egui::epaint::{Vertex, WHITE_UV};
use engine::egui::{self, pos2, vec2, Align2, Color32, LayerId, Mesh, Pos2, Shape, Stroke};
use engine::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Seconds of the arrival once the world is ready: the passage's end opens
/// onto the world (drawn behind the screen by then) and the view rushes out
/// through it (`World::hide_loading(FADE_S)`; the paint reads its progress
/// from `LoadingFrame::alpha`).
pub const FADE_S: f32 = 1.6;

/// The paintings on the walls (paths from the skin's folder, `ui/`) and
/// the colour of the light each throws on the stone round it (its average,
/// made once from the picture). The world paintings are the world bible's
/// (`world_bible/art/`, made smaller), the homelands the front end's.
const PAINTINGS: [(&str, [u8; 3]); 19] = [
    ("../assets/loading/pale_crown_horizon.webp", [33, 49, 68]),
    ("../assets/front/homeland_human.webp", [118, 108, 94]),
    (
        "../assets/loading/emerald_reach_underroots.webp",
        [73, 68, 50],
    ),
    ("../assets/front/homeland_elf.webp", [72, 97, 116]),
    (
        "../assets/loading/veridia_heartland_vista.webp",
        [120, 112, 81],
    ),
    ("../assets/front/homeland_dwarf.webp", [72, 76, 91]),
    (
        "../assets/loading/frozen_crown_elder_war.webp",
        [62, 85, 101],
    ),
    ("../assets/front/homeland_orc.webp", [120, 63, 36]),
    (
        "../assets/loading/ashen_archipelago_ruins.webp",
        [68, 64, 55],
    ),
    ("../assets/front/homeland_halfling.webp", [89, 87, 79]),
    (
        "../assets/loading/moon_sundering_cataclysm.webp",
        [44, 54, 61],
    ),
    ("../assets/front/homeland_sylvan.webp", [52, 59, 59]),
    (
        "../assets/loading/torchlit_dungeon_delve.webp",
        [33, 40, 45],
    ),
    ("../assets/front/homeland_giantkin.webp", [64, 90, 122]),
    ("../assets/loading/ten_peoples_lineup.webp", [66, 74, 79]),
    ("../assets/front/homeland_goblin.webp", [58, 65, 75]),
    ("../assets/loading/ashen_blight_wardens.webp", [53, 61, 72]),
    ("../assets/front/homeland_umbral.webp", [60, 65, 93]),
    ("../assets/front/homeland_drakeborn.webp", [78, 71, 71]),
];

/// The stone of the walls and floor, tiling (`game/assets/loading/stone.webp`).
const STONE: &str = "../assets/loading/stone.webp";

/// The files the view draws, for the start-up check.
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    let ui = root.join("ui");
    PAINTINGS
        .iter()
        .map(|(p, _)| *p)
        .chain([STONE])
        .map(|p| ui.join(p))
        .filter(|p| !p.is_file())
        .collect()
}

// ---- the passage, in metres; the eye at x 0, y 0, looking down +z ----

/// Half the passage's width (the walls stand at x = ±HALF_W).
const HALF_W: f32 = 2.0;
/// The floor, below the eye.
const FLOOR: f32 = -1.55;
/// Where the walls turn into the round vault (its centre's height).
const SPRING: f32 = 1.3;
/// One bay: an arch, then a painting on either wall.
const BAY: f32 = 4.0;
/// How fast the view flies down the passage (m/s).
const SPEED: f32 = 1.5;
/// Nearest and farthest drawn depth.
const NEAR: f32 = 0.35;
const FAR: f32 = 80.0;
/// Fog: the depth at which the light at the end has taken 63 %.
const FOG_M: f32 = 30.0;
/// The paintings: width along the wall, bottom, and where the arched top starts.
const PANEL_W: f32 = 2.8;
const PANEL_BOTTOM: f32 = -1.0;
const PANEL_SPRING: f32 = 0.3;
/// The plane they hang in (just inside the wall).
const PANEL_X: f32 = HALF_W - 0.05;
/// The arches: how far they stand in from the wall, and their depth.
const RIB_IN: f32 = 0.17;
const RIB_DEPTH: f32 = 0.26;
/// The light at the end, the colour the far passage melts into.
const FOG: (f32, f32, f32) = (205.0, 200.0, 255.0);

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

/// Light from float channels 0..255 (clamped).
fn lightf(c: (f32, f32, f32), k: f32) -> Color32 {
    let k = k.max(0.0);
    Color32::from_rgba_premultiplied(
        (c.0 * k).clamp(0.0, 255.0) as u8,
        (c.1 * k).clamp(0.0, 255.0) as u8,
        (c.2 * k).clamp(0.0, 255.0) as u8,
        0,
    )
}

/// An opaque colour from float channels, faded by `alpha` (premultiplied).
fn solid(c: (f32, f32, f32), alpha: f32) -> Color32 {
    let a = alpha.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied(
        (c.0 * a).clamp(0.0, 255.0) as u8,
        (c.1 * a).clamp(0.0, 255.0) as u8,
        (c.2 * a).clamp(0.0, 255.0) as u8,
        (a * 255.0) as u8,
    )
}

fn mix3(a: (f32, f32, f32), b: (f32, f32, f32), k: f32) -> (f32, f32, f32) {
    (
        a.0 + (b.0 - a.0) * k,
        a.1 + (b.1 - a.1) * k,
        a.2 + (b.2 - a.2) * k,
    )
}

fn scale3(a: (f32, f32, f32), k: f32) -> (f32, f32, f32) {
    (a.0 * k, a.1 * k, a.2 * k)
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

/// The cross-section: points round the passage (x, y) with the distance
/// along it (for the stone's texture) and the way in (unit, toward the
/// middle). From the left floor corner up the left wall, over the vault,
/// down the right wall and back across the floor.
struct Profile {
    pts: Vec<(Vec2, f32, Vec2)>,
    /// Where the floor starts (the arches stop there).
    floor_from: usize,
}

fn profile() -> Profile {
    let mut pts: Vec<(Vec2, Vec2)> = vec![];
    for i in 0..3 {
        let y = FLOOR + (SPRING - FLOOR) * i as f32 / 3.0;
        pts.push((Vec2::new(-HALF_W, y), Vec2::X));
    }
    const VAULT: usize = 14;
    for i in 0..=VAULT {
        let a = std::f32::consts::PI * (1.0 - i as f32 / VAULT as f32);
        let d = Vec2::new(a.cos(), a.sin());
        pts.push((Vec2::new(0.0, SPRING) + d * HALF_W, -d));
    }
    for i in 1..=3 {
        let y = SPRING + (FLOOR - SPRING) * i as f32 / 3.0;
        pts.push((Vec2::new(HALF_W, y), -Vec2::X));
    }
    let floor_from = pts.len() - 1;
    for i in 1..=4 {
        let x = HALF_W - 2.0 * HALF_W * i as f32 / 4.0;
        pts.push((Vec2::new(x, FLOOR), Vec2::Y));
    }
    let mut s = 0.0;
    let mut out = vec![];
    for (i, (p, n)) in pts.iter().enumerate() {
        if i > 0 {
            s += (*p - pts[i - 1].0).length();
        }
        out.push((*p, s, *n));
    }
    Profile {
        pts: out,
        floor_from,
    }
}

/// The camera for one frame: where a point of the passage lands on screen.
struct View {
    c0: Pos2,
    focal: f32,
    /// The passage bends a little: far parts drift off the middle and back.
    bend: Vec2,
    /// Where the passage ends (depth): [`FAR`] while loading; on arrival
    /// the open end, nearing fast.
    far: f32,
    /// The fog's depth scale: it thins on arrival, so the world shows.
    fog_m: f32,
}

impl View {
    fn at(&self, p: Vec3) -> Pos2 {
        let z = p.z.max(NEAR * 0.5);
        let k = (z / 40.0).powi(2);
        let x = p.x + self.bend.x * k;
        let y = p.y + self.bend.y * k;
        self.c0 + vec2(x, -y) * (self.focal / z)
    }
}

impl View {
    /// How much of the end's light a point at depth `z` takes.
    fn fog(&self, z: f32) -> f32 {
        // Little near the eye (the stone keeps its dark), all at the end.
        1.0 - (-(z.max(0.0) / self.fog_m).powf(1.6)).exp()
    }
}

/// The arrival's flight: how far past the normal travel the eye has gone
/// `a` (0..1) of the way through it. It ends a metre past the open end,
/// which stood [`FAR`] ahead when the arrival began.
fn arrival_push(a: f32) -> f32 {
    let e = a * a * (3.0 - 2.0 * a);
    (FAR + 1.0 - FADE_S * SPEED) * e
}

/// One painting in the passage this frame.
struct Panel {
    /// Index into [`PAINTINGS`].
    pic: usize,
    /// -1 on the left wall, 1 on the right.
    side: f32,
    /// Its middle along the passage.
    z: f32,
}

impl Panel {
    fn centre(&self) -> Vec3 {
        Vec3::new(self.side * PANEL_X, 0.25, self.z)
    }
}

/// The screen's memory between frames: when each painting first showed
/// (so it fades in, not pops), on whichever thread paints.
#[derive(Default)]
struct Shown {
    since: HashMap<usize, f32>,
}

/// The loading screen with `text` under the passage, in the menu skin.
pub fn screen(skin: &UiSkin, text: impl Into<String>) -> LoadingScreen {
    let text = text.into();
    // A different first painting each time (the same in verify runs, so
    // their frames stay the same).
    let seed = if std::env::var_os("ENGINE_VERIFY").is_some() {
        0
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as u32)
            .unwrap_or(0)
    };
    let shown = Mutex::new(Shown::default());
    let pics: Vec<&str> = PAINTINGS.iter().map(|(p, _)| *p).collect();
    LoadingScreen::new(move |ui, f| paint(ui, f, &text, seed, &shown))
        .skin(skin)
        .clear(rgb(16, 14, 44))
        .images(&pics, false)
        .images(&[STONE], true)
}

/// Paints one frame of the screen (on its own thread, or on the main one
/// while it fades). `f.progress` 0..1 fills the bar under the text;
/// `f.alpha` fades the whole view (1 while loading, down to 0 as the world
/// shows).
fn paint(ui_frame: &UiFrame, f: &LoadingFrame, text: &str, seed: u32, shown: &Mutex<Shown>) {
    let progress = f.progress;
    // While loading f.alpha is 1; once the world is ready it falls to 0
    // over FADE_S: the arrival. The passage stays solid round its open
    // end (the world shows through that), the words fade quickly.
    let arrive = (1.0 - f.alpha).clamp(0.0, 1.0);
    if arrive >= 1.0 {
        return;
    }
    let alpha = 1.0;
    let words = (1.0 - arrive * 4.0).max(0.0);
    let ctx = ui_frame.ctx();
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(LayerId::background());
    let t = f.time;
    let size = screen.size();
    let c0 = screen.center();
    let skin_ui = ui_frame.skin(f.skin, t);
    let travel = t * SPEED + arrival_push(arrive);
    let view = View {
        c0,
        focal: size.y.max(size.x * 0.5) * 0.78,
        // The bend straightens on arrival, so the way out is ahead.
        bend: Vec2::new((t * 0.21).sin() * 1.6, (t * 0.16).cos() * 0.7) * (1.0 - arrive),
        far: FAR - arrive * FADE_S * SPEED - arrival_push(arrive),
        fog_m: FOG_M * (1.0 + 5.0 * arrive * arrive),
    };
    if view.far < NEAR {
        return;
    }

    // Night under everything (shows only where nothing is drawn yet; on
    // arrival the world is under it instead).
    if arrive <= 0.0 {
        painter.rect_filled(screen, 0.0, rgba(16, 14, 44, alpha));
    }

    // The passage's bays in view, and their paintings.
    let first = (travel / BAY).floor() as i64;
    let bays: Vec<(i64, f32)> = (first..first + (FAR / BAY) as i64 + 2)
        .map(|k| (k, k as f32 * BAY - travel))
        .collect();
    let order = |k: i64, side: usize| -> usize {
        let n = PAINTINGS.len() as i64;
        // Steps of 7 through 19 pictures visit them all before repeating.
        ((k * 2 + side as i64) * 7 + seed as i64).rem_euclid(n) as usize
    };
    let panels: Vec<Panel> = bays
        .iter()
        .flat_map(|&(k, z0)| {
            [0usize, 1].map(|side| Panel {
                pic: order(k, side),
                side: if side == 0 { -1.0 } else { 1.0 },
                z: z0 + BAY * 0.5,
            })
        })
        .filter(|p| p.z + PANEL_W * 0.5 > NEAR && p.z + PANEL_W * 0.5 < view.far)
        .collect();

    let prof = profile();
    walls(
        &painter, &view, &skin_ui, &prof, &panels, &bays, travel, alpha, size.x,
    );

    // The far end of the passage: all light; on arrival it clears and the
    // world (drawn behind the screen by now) shows through the opening.
    let clear = 1.0 - (arrive / 0.35).min(1.0);
    let cap: Vec<Pos2> = prof
        .pts
        .iter()
        .map(|&(p, _, _)| view.at(Vec3::new(p.x, p.y, view.far)))
        .collect();
    if arrive <= 0.0 {
        painter.add(Shape::convex_polygon(
            cap.clone(),
            lightf(FOG, alpha * view.fog(view.far)),
            Stroke::NONE,
        ));
    } else {
        // Light over the world, thinning to nothing (opaque would hide it).
        painter.add(Shape::convex_polygon(
            cap.clone(),
            Color32::from_rgba_premultiplied(
                (FOG.0 * clear) as u8,
                (FOG.1 * clear) as u8,
                (FOG.2 * clear) as u8,
                (255.0 * clear) as u8,
            ),
            Stroke::NONE,
        ));
        // The way out is ringed in moon-glass.
        let mut ring = cap.clone();
        ring.push(cap[0]);
        let k_px = view.focal / view.far;
        painter.add(Shape::line(
            ring.clone(),
            Stroke::new((0.5 * k_px).min(40.0), light(140, 160, 255, 0.25)),
        ));
        painter.add(Shape::line(
            ring,
            Stroke::new((0.06 * k_px).clamp(1.5, 14.0), light(240, 244, 255, 0.9)),
        ));
    }

    // The light at the end.
    let end = view.at(Vec3::new(0.0, 0.35, view.far));
    let reach = size.length() * 0.5;
    let glow = |strength: f32| {
        for k in 0..40 {
            let r = reach * 0.30 * (1.0 - k as f32 / 40.0).powi(2) + 6.0;
            painter.circle_filled(end, r, light(215, 210, 255, alpha * 0.035 * strength));
        }
        painter.circle_filled(end, 9.0, light(255, 255, 255, alpha * strength));
    };
    glow(clear);

    // Mist along the floor, drifting toward the viewer with the flight.
    for i in 0..140u32 {
        let z = 40.0 - ((hash(i * 3 + 1) * 40.0 + travel * 1.1) % 40.0);
        if z < 0.8 || z > view.far {
            continue;
        }
        let x = (hash(i * 3 + 2) * 2.0 - 1.0) * (HALF_W - 0.2);
        let p = view.at(Vec3::new(x, FLOOR + 0.1 + hash(i * 3 + 9) * 0.35, z));
        let r = view.focal * (0.7 + hash(i * 3 + 5) * 0.9) / z;
        let near = (z / 2.0).min(1.0) * (1.0 - view.fog(z) * 0.5);
        painter.circle_filled(p, r, light(96, 84, 200, alpha * 0.06 * near));
        painter.circle_filled(p, r * 0.55, light(150, 140, 240, alpha * 0.06 * near));
    }
    // A bank of it in front, over the floor near the eye.
    let base = screen.bottom();
    for k in 0..10 {
        let f = k as f32 / 10.0;
        let y = base - screen.height() * 0.32 * f;
        painter.rect_filled(
            egui::Rect::from_min_max(pos2(screen.left(), y), pos2(screen.right(), base)),
            0.0,
            light(70, 58, 170, alpha * 0.035 * clear),
        );
    }

    // The paintings and the arches, far to near (each hides what is behind).
    let mut items: Vec<(f32, Item)> = panels.iter().map(|p| (p.z, Item::Panel(p))).collect();
    items.extend(
        bays.iter()
            .filter(|b| b.1 > NEAR + RIB_DEPTH && b.1 + RIB_DEPTH < view.far)
            .map(|b| (b.1, Item::Rib(b.0, b.1))),
    );
    items.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut shown = shown.lock().unwrap_or_else(|e| e.into_inner());
    for (_, item) in items {
        match item {
            Item::Panel(p) => panel(&painter, &view, &skin_ui, p, &mut shown, alpha, t, size.x),
            Item::Rib(k, z) => rib(&painter, &view, &prof, k, z, alpha, t),
        }
    }
    drop(shown);

    // Star dust streaming past, toward the viewer.
    for i in 0..60u32 {
        let speed = 6.0 + hash(i + 999) * 10.0;
        let z = FAR * 0.6 - ((hash(i + 77) * FAR * 0.6 + t * speed) % (FAR * 0.6));
        if z < NEAR * 2.0 || z > view.far {
            continue;
        }
        let a = hash(i) * std::f32::consts::TAU;
        let rr = 0.3 + hash(i + 5) * 1.4;
        let p = Vec3::new(a.cos() * rr, 0.4 + a.sin() * rr * 0.9, z);
        // A short streak: its length on screen grows as it nears, up to a point.
        let tail = p + Vec3::new(0.0, 0.0, (0.25 + speed * 0.03).min(z * 0.08));
        let gold = i % 3 == 0;
        let col = if gold {
            (255, 180, 100)
        } else {
            (215, 222, 255)
        };
        let near = (1.0 - z / (FAR * 0.6)).powf(0.7) * (z / 1.5).min(1.0);
        painter.line_segment(
            [view.at(p), view.at(tail)],
            Stroke::new(
                (view.focal * 0.012 / z).clamp(0.8, 4.0),
                light(col.0, col.1, col.2, alpha * 0.9 * near),
            ),
        );
    }

    // Gold and silver dust hanging in the air, drifting past with the flight.
    for i in 0..220u32 {
        let z = 30.0 - ((hash(i * 5 + 11) * 30.0 + travel) % 30.0);
        if z < 0.6 || z > view.far {
            continue;
        }
        let x = (hash(i * 5 + 12) * 2.0 - 1.0) * (HALF_W - 0.15);
        let y = FLOOR + 0.1 + hash(i * 5 + 13).powf(1.8) * 3.2 + (t * 0.4 + i as f32).sin() * 0.05;
        let tw = (0.5 + 0.5 * (t * (1.5 + hash(i) * 2.5) + i as f32 * 1.7).sin()).powi(2);
        let gold = i % 3 == 0;
        let col = if gold {
            (255, 196, 110)
        } else {
            (220, 226, 255)
        };
        let near = (z / 1.5).min(1.0) * (1.0 - view.fog(z));
        painter.circle_filled(
            view.at(Vec3::new(x, y, z)),
            (view.focal * 0.006 / z).clamp(0.7, 3.0),
            light(col.0, col.1, col.2, alpha * tw * near),
        );
    }

    // The light shines out over the far arches.
    glow(0.55 * clear);

    // A soft dark rim round the view, so the eye goes down the passage.
    {
        let mut rim = Mesh::default();
        let n = 48u32;
        let (rx, ry) = (size.x * 0.5, size.y * 0.5);
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let d = vec2(a.cos(), a.sin());
            for (k, dark) in [(0.62, 0.0), (1.0, 0.45), (1.6, 0.75)] {
                rim.vertices.push(Vertex {
                    pos: c0 + vec2(d.x * rx * k * 1.15, d.y * ry * k * 1.15),
                    uv: WHITE_UV,
                    color: rgba(8, 6, 22, alpha * dark * words),
                });
            }
            let (b, nb) = (i * 3, ((i + 1) % n) * 3);
            for j in 0..2 {
                rim.add_triangle(b + j, b + j + 1, nb + j + 1);
                rim.add_triangle(b + j, nb + j + 1, nb + j);
            }
        }
        painter.add(Shape::mesh(rim));
    }

    // The words and the bar, in the skin's lettering.
    let ui = skin_ui.design_height(900.0);
    let s = ui.size();
    // A dark band behind them so they read over the floor.
    let band_top = screen.top() + screen.height() * 0.76;
    for k in 0..8 {
        let f = k as f32 / 8.0;
        painter.rect_filled(
            egui::Rect::from_min_max(
                pos2(screen.left(), band_top + screen.height() * 0.24 * f * 0.5),
                screen.max,
            ),
            0.0,
            rgba(10, 8, 30, words * 0.11),
        );
    }
    ui.label_faded(
        pos2(s.x * 0.5, s.y * 0.84),
        Align2::CENTER_CENTER,
        text,
        "title",
        words,
    );
    let w = s.x * 0.22;
    let k = screen.width() / s.x;
    let left = pos2(c0.x - w * 0.5 * k, screen.top() + s.y * 0.885 * k);
    let p = progress.clamp(0.0, 1.0);
    painter.line_segment(
        [left, left + vec2(w * k, 0.0)],
        Stroke::new(2.0_f32, rgba(90, 80, 70, words * 0.6)),
    );
    painter.line_segment(
        [left, left + vec2(w * k * p, 0.0)],
        Stroke::new(2.0_f32, rgba(232, 196, 120, words)),
    );
}

enum Item<'a> {
    Panel(&'a Panel),
    Rib(i64, f32),
}

/// The light a point of wall gets: a little from the night, coloured light
/// from the paintings near it, pale light from the glass arches.
fn wall_light(p: Vec3, panels: &[Panel], bays: &[(i64, f32)]) -> (f32, f32, f32) {
    let mut c = (24.0, 24.0, 50.0);
    for pn in panels {
        let d = p - pn.centre();
        if d.z.abs() > 4.0 {
            continue;
        }
        // Light spills onto the wall beside the painting and the vault and
        // floor in front of it.
        let same = if p.x * pn.side > 0.0 { 1.0 } else { 0.35 };
        let k = (-(d.z * d.z) / 3.4 - (d.y * d.y) / 2.6).exp() * same;
        let pc = glow_colour(PAINTINGS[pn.pic].1);
        c = (c.0 + pc.0 * k, c.1 + pc.1 * k, c.2 + pc.2 * k);
    }
    for &(k, z) in bays {
        let d = p.z - z;
        if d.abs() > 2.5 {
            continue;
        }
        let glass = k.rem_euclid(2) == 1;
        let (col, s) = if glass {
            ((150.0, 165.0, 255.0), 0.55)
        } else {
            ((255.0, 190.0, 110.0), 0.25)
        };
        // An arch passing the eye lights nothing it would flash across.
        let s = s * ((z - 0.8) / 2.0).clamp(0.0, 1.0);
        let e = (-(d * d) / 0.6).exp() * s;
        c = (c.0 + col.0 * e, c.1 + col.1 * e, c.2 + col.2 * e);
    }
    // The vault darkens toward its crown, away from the paintings and arches.
    let up = ((p.y - SPRING) / HALF_W).clamp(0.0, 1.0);
    scale3(c, 1.0 - 0.55 * up)
}

/// The light a painting throws: its own colour, brighter and a little
/// more saturated (green beside a forest, orange beside the badlands).
fn glow_colour(avg: [u8; 3]) -> (f32, f32, f32) {
    let c = (avg[0] as f32, avg[1] as f32, avg[2] as f32);
    let grey = (c.0 + c.1 + c.2) / 3.0;
    let sat = |v: f32| (grey + (v - grey) * 2.4).max(0.0) * 2.4 + 10.0;
    (sat(c.0), sat(c.1), sat(c.2))
}

/// The stone of walls, vault and floor, lit, then the end's light over it.
#[allow(clippy::too_many_arguments)]
fn walls(
    painter: &egui::Painter,
    view: &View,
    skin_ui: &SkinUi,
    prof: &Profile,
    panels: &[Panel],
    bays: &[(i64, f32)],
    travel: f32,
    alpha: f32,
    width: f32,
) {
    // Depths of the rings of vertices: close together near the eye (the
    // texture is laid flat on each triangle), farther apart away from it.
    let mut zs = vec![NEAR];
    while *zs.last().unwrap_or(&view.far) < view.far {
        let z = zs[zs.len() - 1];
        zs.push((z * 1.09 + 0.12).min(view.far));
    }
    let stone = skin_ui.image_texture(STONE, width, true);
    let mut mesh = Mesh::with_texture(stone.map(|s| s.0).unwrap_or_default());
    let mut haze = Mesh::default();
    const TILE: f32 = 2.4;
    for (zi, &z) in zs.iter().enumerate() {
        let f = view.fog(z);
        for (i, &(p, s, _)) in prof.pts.iter().enumerate() {
            let w = Vec3::new(p.x, p.y, z);
            let at = view.at(w);
            let floor = i >= prof.floor_from;
            // Stone right beside the eye stays dark (it would fill the edges).
            let near = ((z - 0.3) / 3.0).clamp(0.4, 1.0);
            let c = scale3(
                wall_light(w, panels, bays),
                if floor { 0.8 * near } else { near },
            );
            let tex = if stone.is_some() {
                scale3(c, (1.0 - f) / 255.0 * 1.25)
            } else {
                scale3((59.0, 75.0, 86.0), (1.0 - f) * c.0 / 255.0)
            };
            mesh.vertices.push(Vertex {
                pos: at,
                uv: pos2(s / TILE, (z + travel) / TILE),
                color: solid((tex.0 * 255.0, tex.1 * 255.0, tex.2 * 255.0), alpha),
            });
            haze.vertices.push(Vertex {
                pos: at,
                uv: WHITE_UV,
                color: lightf(FOG, f * alpha),
            });
            if zi > 0 && i > 0 {
                let n = prof.pts.len() as u32;
                let (a, b) = (
                    (zi as u32 - 1) * n + i as u32 - 1,
                    (zi as u32 - 1) * n + i as u32,
                );
                let (c2, d) = (zi as u32 * n + i as u32 - 1, zi as u32 * n + i as u32);
                for m in [&mut mesh, &mut haze] {
                    m.add_triangle(a, b, d);
                    m.add_triangle(a, d, c2);
                }
            }
        }
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::mesh(haze));
}

/// One painting: the picture in an arched bronze frame with a moon-glass lip.
#[allow(clippy::too_many_arguments)]
fn panel(
    painter: &egui::Painter,
    view: &View,
    skin_ui: &SkinUi,
    p: &Panel,
    shown: &mut Shown,
    alpha: f32,
    t: f32,
    width: f32,
) {
    let (path, avg) = PAINTINGS[p.pic];
    let z0 = p.z - PANEL_W * 0.5;
    let rad = PANEL_W * 0.5;
    let apex = PANEL_SPRING + rad;
    let h = apex - PANEL_BOTTOM;
    // The outline (bottom left round the arch to bottom right), in u 0..1
    // along the wall (from the side the viewer sees as left) and height.
    let top = |u: f32| PANEL_SPRING + rad * (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0).sqrt();
    let world = |u: f32, y: f32| -> Vec3 {
        // Left wall: the viewer faces -x, so its left is +z.
        let z = if p.side < 0.0 {
            z0 + (1.0 - u) * PANEL_W
        } else {
            z0 + u * PANEL_W
        };
        Vec3::new(p.side * PANEL_X, y, z)
    };
    let mid = p.z.max(NEAR);
    let f = view.fog(mid);
    let px = view.focal * PANEL_W / mid;

    // The picture: a grid laid in perspective (columns, rows up to the arch).
    let tex = skin_ui.image_texture(path, px.min(width), false);
    let fade = match tex {
        Some(_) => {
            let since = *shown.since.entry(p.pic).or_insert(t);
            ((t - since) / 0.6).clamp(0.0, 1.0)
        }
        None => 0.0,
    };
    const COLS: usize = 12;
    const ROWS: usize = 10;
    // Behind the picture (and before it shows): dark glass glowing in its colour.
    let back = mix3(
        (
            avg[0] as f32 * 0.6,
            avg[1] as f32 * 0.6,
            avg[2] as f32 * 0.7,
        ),
        FOG,
        f,
    );
    let mut under = Mesh::default();
    let mut pic = Mesh::with_texture(tex.map(|t| t.0).unwrap_or_default());
    let mut haze = Mesh::default();
    let aspect = tex.map(|t| t.1).unwrap_or(1.0);
    let want = PANEL_W / h;
    let (cw, ch) = if aspect > want {
        (want / aspect, 1.0)
    } else {
        (1.0, aspect / want)
    };
    let lum = 1.0 - f;
    for j in 0..=COLS {
        let u = j as f32 / COLS as f32;
        let yt = top(u);
        for r in 0..=ROWS {
            let y = PANEL_BOTTOM + (yt - PANEL_BOTTOM) * r as f32 / ROWS as f32;
            let w = world(u, y);
            let at = view.at(Vec3::new(w.x, w.y, w.z.max(NEAR)));
            let v = 1.0 - (y - PANEL_BOTTOM) / h;
            under.vertices.push(Vertex {
                pos: at,
                uv: WHITE_UV,
                color: solid(back, alpha),
            });
            pic.vertices.push(Vertex {
                pos: at,
                uv: pos2(0.5 - cw * 0.5 + u * cw, 0.5 - ch * 0.5 + v * ch),
                color: solid((255.0 * lum, 255.0 * lum, 255.0 * lum), alpha * fade),
            });
            haze.vertices.push(Vertex {
                pos: at,
                uv: WHITE_UV,
                color: lightf(FOG, f * alpha * fade),
            });
            if j > 0 && r > 0 {
                let n = ROWS as u32 + 1;
                let (a, b) = (
                    (j as u32 - 1) * n + r as u32 - 1,
                    (j as u32 - 1) * n + r as u32,
                );
                let (c, d) = (j as u32 * n + r as u32 - 1, j as u32 * n + r as u32);
                for m in [&mut under, &mut pic, &mut haze] {
                    m.add_triangle(a, c, d);
                    m.add_triangle(a, d, b);
                }
            }
        }
    }
    // Its light on the stone round it: a soft ring outside the frame.
    {
        let gc = glow_colour(avg);
        let c = p.centre();
        let mut halo = Mesh::default();
        let n = 26u32;
        for j in 0..n {
            let u = j as f32 / (n - 1) as f32;
            // The outline from bottom left over the arch to bottom right.
            let e = world(u, top(u));
            let e0 = if j == 0 {
                world(0.0, PANEL_BOTTOM)
            } else if j == n - 1 {
                world(1.0, PANEL_BOTTOM)
            } else {
                e
            };
            let e = if j == 0 || j == n - 1 {
                (e + e0) * 0.5
            } else {
                e
            };
            let out = c + (e - c) * 1.45;
            for (q, k) in [(e, 0.22), (out, 0.0)] {
                halo.vertices.push(Vertex {
                    pos: view.at(Vec3::new(q.x, q.y, q.z.max(NEAR))),
                    uv: WHITE_UV,
                    color: lightf(gc, alpha * k * (1.0 - f)),
                });
            }
            if j > 0 {
                let b = (j - 1) * 2;
                halo.add_triangle(b, b + 1, b + 3);
                halo.add_triangle(b, b + 3, b + 2);
            }
        }
        painter.add(Shape::mesh(halo));
    }
    painter.add(Shape::mesh(under));
    if tex.is_some() {
        painter.add(Shape::mesh(pic));
        painter.add(Shape::mesh(haze));
    }

    // The frame: bronze moulding round the outline, a gold edge, the glass lip.
    let mut outline: Vec<Vec3> = vec![world(0.0, PANEL_BOTTOM)];
    for j in 0..=24 {
        let u = j as f32 / 24.0;
        outline.push(world(u, top(u)));
    }
    outline.push(world(1.0, PANEL_BOTTOM));
    outline.push(world(0.0, PANEL_BOTTOM));
    let bronze = mix3((40.0, 28.0, 22.0), FOG, f);
    let gold = mix3((236.0, 182.0, 96.0), FOG, f * 0.8);
    for pair in outline.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.z < NEAR && b.z < NEAR {
            continue;
        }
        let (a, b) = (
            Vec3::new(a.x, a.y, a.z.max(NEAR)),
            Vec3::new(b.x, b.y, b.z.max(NEAR)),
        );
        let z = (a.z + b.z) * 0.5;
        let k = view.focal / z;
        let seg = [view.at(a), view.at(b)];
        painter.line_segment(seg, Stroke::new(0.10 * k, solid(bronze, alpha)));
        painter.line_segment(
            seg,
            Stroke::new(0.09 * k, light(255, 190, 100, alpha * 0.10 * (1.0 - f))),
        );
        painter.line_segment(seg, Stroke::new((0.03 * k).max(1.0), solid(gold, alpha)));
        painter.line_segment(
            seg,
            Stroke::new(
                (0.012 * k).max(0.8),
                light(255, 230, 170, alpha * (1.0 - f)),
            ),
        );
    }
    // The glass lip inside the frame shines a little in the painting's colour.
    let lip = (
        avg[0] as f32 * 1.4 + 120.0,
        avg[1] as f32 * 1.4 + 120.0,
        avg[2] as f32 * 1.4 + 140.0,
    );
    let shine = 0.55 + 0.25 * (t * 1.3 + p.pic as f32).sin();
    let inner: Vec<Pos2> = outline
        .iter()
        .map(|w| {
            let c = p.centre();
            let q = c + (*w - c) * 0.95;
            view.at(Vec3::new(q.x, q.y, q.z.max(NEAR)))
        })
        .collect();
    painter.add(Shape::line(
        inner,
        Stroke::new(
            (0.025 * view.focal / mid).max(1.0),
            lightf(lip, alpha * shine * (1.0 - f) * 0.7),
        ),
    ));
}

/// One arch: bronze with golden runes on even bays, moon-glass on odd ones.
fn rib(painter: &egui::Painter, view: &View, prof: &Profile, k: i64, z: f32, alpha: f32, t: f32) {
    let arch: Vec<(Vec2, f32, Vec2)> = prof.pts[..=prof.floor_from].to_vec();
    let front = z - RIB_DEPTH * 0.5;
    let back = z + RIB_DEPTH * 0.5;
    let f = view.fog(front);
    let glass = k.rem_euclid(2) == 1;
    // An arch fades as it passes over the eye (it would fill the screen).
    let alpha = alpha * ((front - 0.5) / 1.5).clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return;
    }
    let outer = |p: Vec2, zz: f32| view.at(Vec3::new(p.x, p.y, zz));
    let inner = |p: Vec2, n: Vec2, zz: f32| {
        let q = p + n * RIB_IN;
        view.at(Vec3::new(q.x, q.y, zz))
    };
    // The underside (between front and back, at the inner edge), then the face.
    let mut soffit = Mesh::default();
    let mut face = Mesh::default();
    // Glass close by covers much of the screen: it glows less there.
    let gk = ((front - 1.0) / 5.0).clamp(0.3, 1.0);
    let (under_col, face_col) = if glass {
        (
            lightf((110.0, 122.0, 220.0), alpha * 0.4 * gk * (1.0 - f)),
            lightf((165.0, 178.0, 250.0), alpha * 0.6 * gk * (1.0 - f * 0.7)),
        )
    } else {
        (
            solid(mix3((30.0, 21.0, 18.0), FOG, f), alpha),
            solid(mix3((52.0, 36.0, 26.0), FOG, f), alpha),
        )
    };
    for (i, &(p, _, n)) in arch.iter().enumerate() {
        soffit.vertices.push(Vertex {
            pos: inner(p, n, front),
            uv: WHITE_UV,
            color: under_col,
        });
        soffit.vertices.push(Vertex {
            pos: inner(p, n, back),
            uv: WHITE_UV,
            color: under_col,
        });
        face.vertices.push(Vertex {
            pos: outer(p, front),
            uv: WHITE_UV,
            color: face_col,
        });
        face.vertices.push(Vertex {
            pos: inner(p, n, front),
            uv: WHITE_UV,
            color: face_col,
        });
        if i > 0 {
            let b = (i as u32 - 1) * 2;
            for m in [&mut soffit, &mut face] {
                m.add_triangle(b, b + 1, b + 3);
                m.add_triangle(b, b + 3, b + 2);
            }
        }
    }
    painter.add(Shape::mesh(soffit));
    painter.add(Shape::mesh(face));
    let k_px = view.focal / front;
    let outer_line: Vec<Pos2> = arch.iter().map(|&(p, _, _)| outer(p, front)).collect();
    let inner_line: Vec<Pos2> = arch.iter().map(|&(p, _, n)| inner(p, n, front)).collect();
    if glass {
        // A bright inner edge and a fainter outer one.
        // Bloom round the glass, then its edges, then glints along it.
        let mid_line: Vec<Pos2> = arch
            .iter()
            .map(|&(p, _, n)| inner(p, n * 0.5, front))
            .collect();
        painter.add(Shape::line(
            mid_line.clone(),
            Stroke::new(0.45 * k_px, light(120, 140, 255, alpha * 0.10 * (1.0 - f))),
        ));
        painter.add(Shape::line(
            mid_line,
            Stroke::new(0.25 * k_px, light(150, 170, 255, alpha * 0.12 * (1.0 - f))),
        ));
        painter.add(Shape::line(
            inner_line,
            Stroke::new(
                (0.02 * k_px).max(1.2),
                light(248, 248, 255, alpha * (1.0 - f * 0.6)),
            ),
        ));
        painter.add(Shape::line(
            outer_line,
            Stroke::new(
                (0.012 * k_px).max(1.0),
                light(200, 210, 255, alpha * 0.6 * (1.0 - f)),
            ),
        ));
        let total = arch[arch.len() - 1].1;
        for g in 0..40u32 {
            let s = hash(g * 13 + k as u32) * total;
            let i = arch
                .iter()
                .position(|a| a.1 >= s)
                .unwrap_or(arch.len() - 1)
                .max(1);
            let (a, b) = (arch[i - 1], arch[i]);
            let w = ((s - a.1) / (b.1 - a.1).max(1e-4)).clamp(0.0, 1.0);
            let q = a.0 + (b.0 - a.0) * w + a.2 * RIB_IN * hash(g * 7 + 3);
            let tw = (0.5 + 0.5 * (t * (2.0 + hash(g) * 3.0) + g as f32).sin()).powi(3);
            painter.circle_filled(
                view.at(Vec3::new(q.x, q.y, front)),
                (0.012 * k_px).clamp(0.8, 3.0),
                light(240, 244, 255, alpha * tw * (1.0 - f)),
            );
        }
        return;
    }
    // Bronze: gold rims and runes along the middle of the band.
    let rim = solid(mix3((206.0, 150.0, 80.0), FOG, f), alpha);
    painter.add(Shape::line(
        outer_line,
        Stroke::new((0.022 * k_px).max(1.0), rim),
    ));
    painter.add(Shape::line(
        inner_line,
        Stroke::new((0.022 * k_px).max(1.0), rim),
    ));
    let shine = 0.75 + 0.25 * (t * 2.0 + k as f32).sin();
    let glyph = RIB_IN * 0.3;
    let step = RIB_IN * 1.3;
    let total = arch[arch.len() - 1].1;
    let count = (total / step) as usize;
    let rune_col = light(255, 220, 140, (alpha * shine * 1.4 * (1.0 - f)).min(1.0));
    let width = (0.012 * k_px).max(1.0);
    for g in 0..count {
        let s = (g as f32 + 0.5) * step;
        // The point on the arch at arc length s.
        let i = arch
            .iter()
            .position(|a| a.1 >= s)
            .unwrap_or(arch.len() - 1)
            .max(1);
        let (a, b) = (arch[i - 1], arch[i]);
        let w = ((s - a.1) / (b.1 - a.1).max(1e-4)).clamp(0.0, 1.0);
        let p = a.0 + (b.0 - a.0) * w;
        let n = (a.2 + (b.2 - a.2) * w).normalize_or_zero();
        let tang = (b.0 - a.0).normalize_or_zero();
        let c = p + n * RIB_IN * 0.5;
        let rune = RUNES[((k.rem_euclid(97) as usize) * 7 + g * 3) % RUNES.len()];
        for st in rune {
            let a0 = c + tang * st[0] * glyph + n * st[1] * glyph;
            let a1 = c + tang * st[2] * glyph + n * st[3] * glyph;
            painter.line_segment(
                [
                    view.at(Vec3::new(a0.x, a0.y, front - 0.01)),
                    view.at(Vec3::new(a1.x, a1.y, front - 0.01)),
                ],
                Stroke::new(width, rune_col),
            );
        }
    }
}

/// Paints the screen on the main thread, every frame, as the loading
/// screen's own thread would (calibration shots: `calibration/loading`);
/// `alpha` below 1 shows the arrival, as `World::hide_loading` fades it.
pub fn preview(ui: &UiFrame, skin: &UiSkin, time: f32, progress: f32, alpha: f32, text: &str) {
    static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);
    let frame = LoadingFrame {
        time,
        progress,
        alpha,
        skin,
    };
    let mut keep = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    let shown = Mutex::new(keep.take().unwrap_or_default());
    paint(ui, &frame, text, 0, &shown);
    *keep = Some(shown.into_inner().unwrap_or_else(|e| e.into_inner()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_there() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(missing_files(root), Vec::<PathBuf>::new());
    }
}
