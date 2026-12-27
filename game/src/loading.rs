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
//!
//! The same passage opens in the title room's wall ([`way_in`]): drawn by
//! this code from the room's camera, cut to the mouth's outline, before
//! the loading screen is up. The camera flies in through the mouth and the
//! loading screen goes on with the same flight from [`Z_CUT`]: one passage,
//! no second one to blend into. Its paintings are read once and shared with
//! the loading screen's thread (`UiSkin::share_images`).
//!
//! Under it stands what the wait is for just now ([`Phase`], told by whoever
//! does the work with [`tell`]).

use crate::rng::hash_unit32 as hash;
use engine::egui::epaint::{Vertex, WHITE_UV};
use engine::egui::{self, pos2, vec2, Align2, Color32, LayerId, Mesh, Pos2, Shape, Stroke};
use engine::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

mod phases;
pub mod timeline;
pub use phases::{tell, Phase};

/// Seconds of the arrival once the world is ready: the passage's end opens
/// onto the world (drawn behind the screen by then) and the view rushes out
/// through it (`World::hide_loading(FADE_S)`; the paint reads its progress
/// from `LoadingFrame::alpha`).
pub const FADE_S: f32 = 1.6;

/// The paintings on the walls (paths from the skin's folder, `ui/`) and
/// the colour of the light each throws on the stone round it (its average,
/// made once from the picture). Most are the game itself: screenshots of
/// its towns and places, repainted only in their light, the player and
/// the HUD taken out (Arnd, 2026-12-18: the pictures must not promise what
/// the game does not have; `calibration/loading/README.md`). Four are the
/// world bible's (`world_bible/art/`, made smaller): the sky, the land,
/// its history and its peoples.
const PAINTINGS: [(&str, [u8; 3]); 18] = [
    ("../assets/loading/pale_crown_horizon.webp", [33, 49, 68]),
    ("../assets/loading/valenport.webp", [136, 127, 99]),
    ("../assets/loading/blood_steppe.webp", [193, 122, 82]),
    ("../assets/loading/sylvaris.webp", [135, 123, 105]),
    (
        "../assets/loading/veridia_heartland_vista.webp",
        [120, 112, 81],
    ),
    ("../assets/loading/khaz_durn.webp", [98, 84, 87]),
    ("../assets/loading/fens.webp", [94, 94, 82]),
    ("../assets/loading/grom_vash.webp", [125, 96, 90]),
    ("../assets/loading/concord_span.webp", [180, 136, 101]),
    ("../assets/loading/brambleford.webp", [137, 149, 114]),
    (
        "../assets/loading/moon_sundering_cataclysm.webp",
        [44, 54, 61],
    ),
    ("../assets/loading/vael_root.webp", [130, 124, 103]),
    ("../assets/loading/deep_kennel.webp", [94, 47, 24]),
    ("../assets/loading/nyx_vael.webp", [103, 93, 108]),
    ("../assets/loading/ten_peoples_lineup.webp", [66, 74, 79]),
    ("../assets/loading/cinderwick.webp", [133, 124, 115]),
    ("../assets/loading/blighted_abbey_matron.webp", [77, 62, 59]),
    ("../assets/loading/thornwall.webp", [161, 128, 80]),
];

/// The stone of the walls and floor, tiling (`game/assets/loading/stone.webp`).
const STONE: &str = "../assets/loading/stone.webp";
/// The flagstones of the floor, tiling (`game/assets/loading/floor.webp`).
const FLAGS: &str = "../assets/loading/floor.webp";

/// The files the view draws, for the start-up check.
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    let ui = root.join("ui");
    PAINTINGS
        .iter()
        .map(|(p, _)| *p)
        .chain([STONE, FLAGS])
        .map(|p| ui.join(p))
        .filter(|p| !p.is_file())
        .collect()
}

// ---- the passage, in metres; the eye at x 0, y 0, looking down +z ----

/// Half the passage's width (the walls stand at x = ±HALF_W): the chord
/// of the title room's mouth (11.25 degrees either side on its 10 m wall).
pub const HALF_W: f32 = 1.9509;
/// The floor, below the eye.
pub const FLOOR: f32 = -1.55;
/// Where the walls turn into the round vault (its centre's height).
pub const SPRING: f32 = 1.3;
/// One bay: an arch, then a painting on either wall. The passage starts at
/// its mouth (z = 0, where the first arch's face stands).
const BAY: f32 = 4.0;
/// How fast the view flies down the passage (m/s).
pub const SPEED: f32 = 1.5;
/// Where the loading screen takes the flight over (metres past the mouth):
/// the way in from the title room ends here, at [`SPEED`], looking straight
/// down the passage with the screen's own lens ([`cut_fov_deg`]).
pub const Z_CUT: f32 = 2.0;
/// Nearest and farthest drawn depth.
const NEAR: f32 = 0.35;
const FAR: f32 = 80.0;
/// Fog: the depth at which the light at the end has taken 63 %.
const FOG_M: f32 = 30.0;
/// The paintings: width along the wall, bottom, and where the arched top starts.
const PANEL_W: f32 = 2.8;
const PANEL_BOTTOM: f32 = -1.0;
const PANEL_SPRING: f32 = 0.3;
/// The plane their frames stand in (just inside the wall).
const PANEL_X: f32 = HALF_W - 0.05;
/// How deep the pictures are set into the wall, in niches.
const NICHE: f32 = 0.24;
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
/// Points are given across the passage (x, y) and by their depth along it
/// from the eye (z); the eye may stand off the passage's middle line and
/// look another way (the title room's camera).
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
    /// The eye across the passage, and its right, up and forward.
    eye: Vec2,
    r: Vec3,
    u: Vec3,
    f: Vec3,
    /// The nearest depth a point is drawn at (nearer ones are held there).
    min_z: f32,
}

impl View {
    fn rel(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.x - self.eye.x, p.y - self.eye.y, p.z)
    }

    /// How far ahead of the eye a point is, along its view.
    fn depth(&self, p: Vec3) -> f32 {
        self.rel(p).dot(self.f)
    }

    fn at(&self, p: Vec3) -> Pos2 {
        let d = self.rel(p);
        let z = d.dot(self.f).max(self.min_z);
        let k = (z / 40.0).powi(2);
        let x = d.dot(self.r) + self.bend.x * k;
        let y = d.dot(self.u) + self.bend.y * k;
        self.c0 + vec2(x, -y) * (self.focal / z)
    }
}

/// Where the passage's shapes go: straight to the screen, or (seen from the
/// title room) cut to the mouth's outline first, so the room round it
/// stays as it is.
struct Pen {
    painter: egui::Painter,
    cut: Option<Cut>,
}

struct Cut {
    /// The mouth on screen, its corners counter-clockwise as `inside` reads them.
    poly: Vec<Pos2>,
    bounds: egui::Rect,
    tess: std::cell::RefCell<egui::epaint::Tessellator>,
}

impl Pen {
    fn plain(ctx: &egui::Context) -> Pen {
        Pen {
            painter: ctx.layer_painter(LayerId::background()),
            cut: None,
        }
    }

    fn cut(ctx: &egui::Context, mut poly: Vec<Pos2>) -> Pen {
        let area: f32 = (0..poly.len())
            .map(|i| {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                a.x * b.y - b.x * a.y
            })
            .sum();
        if area < 0.0 {
            poly.reverse();
        }
        let tess = egui::epaint::Tessellator::new(
            ctx.pixels_per_point(),
            Default::default(),
            ctx.fonts(|f| f.font_image_size()),
            ctx.fonts(|f| f.texture_atlas().lock().prepared_discs()),
        );
        Pen {
            painter: ctx.layer_painter(LayerId::background()),
            cut: Some(Cut {
                bounds: egui::Rect::from_points(&poly),
                poly,
                tess: std::cell::RefCell::new(tess),
            }),
        }
    }

    fn add(&self, shape: impl Into<Shape>) {
        let shape = shape.into();
        let Some(cut) = &self.cut else {
            self.painter.add(shape);
            return;
        };
        let rect = shape.visual_bounding_rect();
        if !rect.intersects(cut.bounds) {
            return;
        }
        if [
            rect.left_top(),
            rect.right_top(),
            rect.left_bottom(),
            rect.right_bottom(),
        ]
        .iter()
        .all(|&p| cut.inside(p))
        {
            self.painter.add(shape);
            return;
        }
        let mesh = match shape {
            Shape::Mesh(m) => Arc::unwrap_or_clone(m),
            other => {
                let mut m = Mesh::default();
                cut.tess.borrow_mut().tessellate_shape(other, &mut m);
                m
            }
        };
        let m = cut.mesh(&mesh);
        if !m.indices.is_empty() {
            self.painter.add(Shape::mesh(m));
        }
    }

    fn line_segment(&self, points: [Pos2; 2], stroke: impl Into<Stroke>) {
        self.add(Shape::LineSegment {
            points,
            stroke: stroke.into(),
        });
    }

    fn circle_filled(&self, center: Pos2, radius: f32, color: Color32) {
        self.add(Shape::circle_filled(center, radius, color));
    }

    fn rect_filled(&self, rect: egui::Rect, rounding: f32, color: Color32) {
        self.add(Shape::rect_filled(rect, rounding, color));
    }
}

impl Cut {
    /// How far inside edge `i` a point is (negative: outside).
    fn side(&self, i: usize, p: Pos2) -> f32 {
        let (a, b) = (self.poly[i], self.poly[(i + 1) % self.poly.len()]);
        (b - a).x * (p - a).y - (b - a).y * (p - a).x
    }

    fn inside(&self, p: Pos2) -> bool {
        (0..self.poly.len()).all(|i| self.side(i, p) >= 0.0)
    }

    /// The part of `m` inside the outline (triangles cut along its edges;
    /// texture places and colours carried along).
    fn mesh(&self, m: &Mesh) -> Mesh {
        let mut out = Mesh::with_texture(m.texture_id);
        let mut cur: Vec<Vertex> = Vec::with_capacity(12);
        let mut next: Vec<Vertex> = Vec::with_capacity(12);
        // Which edges each point is outside of (once per point, not per
        // triangle): a triangle outside one edge with all three corners is
        // dropped, one inside with all three is kept whole.
        let outside: Vec<u64> = m
            .vertices
            .iter()
            .map(|v| {
                (0..self.poly.len().min(64))
                    .filter(|&e| self.side(e, v.pos) < 0.0)
                    .fold(0u64, |acc, e| acc | 1 << e)
            })
            .collect();
        for tri in m.indices.chunks_exact(3) {
            let o = [tri[0], tri[1], tri[2]].map(|i| outside[i as usize]);
            if o[0] & o[1] & o[2] != 0 {
                continue;
            }
            let vs = [
                m.vertices[tri[0] as usize],
                m.vertices[tri[1] as usize],
                m.vertices[tri[2] as usize],
            ];
            if o[0] | o[1] | o[2] == 0 {
                let b = out.vertices.len() as u32;
                out.vertices.extend_from_slice(&vs);
                out.add_triangle(b, b + 1, b + 2);
                continue;
            }
            cur.clear();
            cur.extend_from_slice(&vs);
            for e in 0..self.poly.len() {
                next.clear();
                for i in 0..cur.len() {
                    let (p, q) = (cur[i], cur[(i + 1) % cur.len()]);
                    let (dp, dq) = (self.side(e, p.pos), self.side(e, q.pos));
                    if dp >= 0.0 {
                        next.push(p);
                    }
                    if (dp >= 0.0) != (dq >= 0.0) {
                        next.push(lerp_vertex(p, q, dp / (dp - dq)));
                    }
                }
                std::mem::swap(&mut cur, &mut next);
                if cur.len() < 3 {
                    break;
                }
            }
            if cur.len() >= 3 {
                let b = out.vertices.len() as u32;
                out.vertices.extend_from_slice(&cur);
                for i in 1..cur.len() as u32 - 1 {
                    out.add_triangle(b, b + i, b + i + 1);
                }
            }
        }
        out
    }
}

fn lerp_vertex(a: Vertex, b: Vertex, k: f32) -> Vertex {
    let c = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    let (ca, cb) = (a.color.to_array(), b.color.to_array());
    Vertex {
        pos: a.pos + (b.pos - a.pos) * k,
        uv: a.uv + (b.uv - a.uv) * k,
        color: Color32::from_rgba_premultiplied(
            c(ca[0], cb[0]),
            c(ca[1], cb[1]),
            c(ca[2], cb[2]),
            c(ca[3], cb[3]),
        ),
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
    (FAR + 1.0 - FADE_S * SPEED) * engine::ease::s_curve(a)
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
    /// The words on the phase the loading is in.
    caption: phases::Caption,
}

/// Which painting hangs where: a different order each session, the same
/// for the title room's mouth and the loading screen (and fixed in verify
/// runs, so their frames stay the same).
fn seed() -> u32 {
    static SEED: OnceLock<u32> = OnceLock::new();
    *SEED.get_or_init(|| {
        if engine::env::verify_run() {
            0
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as u32)
                .unwrap_or(0)
        }
    })
}

/// The passage as the title room shows it: its own skin (the paintings
/// decoded once, shared with the loading screen's thread) and when each
/// painting first showed. The loading screen takes it over.
struct Way {
    skin: UiSkin,
    shown: Arc<Mutex<Shown>>,
}

static WAY: Mutex<Option<Way>> = Mutex::new(None);

fn with_way<R>(skin: &UiSkin, f: impl FnOnce(&Way) -> R) -> R {
    let mut way = WAY.lock().unwrap_or_else(|e| e.into_inner());
    let way = way.get_or_insert_with(|| Way {
        // Its own memory (textures of the main thread's context), and the
        // decoded pictures kept for the loading screen's first frame.
        skin: skin.detached().share_images(),
        shown: Arc::default(),
    });
    f(way)
}

/// Starts reading the passage's pictures (background threads), so the
/// mouth and then the loading screen show them at once. Call it every
/// frame while the title room is up.
pub fn warm(ui: &UiFrame, skin: &UiSkin, time: f32) {
    with_way(skin, |way| {
        let s = ui.skin(&way.skin, time);
        for (p, _) in PAINTINGS {
            let _ = s.image_texture(p, 256.0, false);
        }
        let _ = s.image_texture(STONE, 256.0, true);
        let _ = s.image_texture(FLAGS, 256.0, true);
    });
}

/// The title room is gone: its passage is let go (a loading screen that
/// took it over keeps its own copy).
pub fn forget_way() {
    *WAY.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The camera that looks into the passage from the title room, in the
/// passage's own frame (metres: x right across it as one looks in, y up
/// from the loading view's eye height, z in from the mouth).
#[derive(Clone, Copy, Debug)]
pub struct WayCam {
    pub eye: Vec3,
    pub target: Vec3,
    /// Vertical field of view (degrees).
    pub fov_deg: f32,
}

/// The loading screen's lens for a window `w` x `h`: the field of view the
/// way in must end with, so the cut does not show.
pub fn cut_fov_deg(w: f32, h: f32) -> f32 {
    let focal = h.max(w * 0.5) * 0.78;
    2.0 * (0.5 * h / focal.max(1.0)).atan().to_degrees()
}

/// Draws the passage behind the title room's mouth, seen by `cam`, over
/// the room (only inside the mouth's outline while the camera is in the
/// room). Nothing when the mouth is out of view.
pub fn way_in(ui: &UiFrame, skin: &UiSkin, cam: WayCam, time: f32) {
    with_way(skin, |way| {
        let size = ui.ctx().screen_rect().size();
        let f = (cam.target - cam.eye).normalize_or_zero();
        if f == Vec3::ZERO || size.y <= 0.0 {
            return;
        }
        let r = Vec3::Y.cross(f).normalize_or_zero();
        let focal = 0.5 * size.y / (cam.fov_deg.to_radians() * 0.5).tan().max(1e-3);
        let eye = Lens {
            eye: cam.eye,
            f,
            r,
            u: f.cross(r),
            focal,
            portal: true,
        };
        draw(ui, &way.skin, eye, time, 0.0, 0.0, "", 0.0, &way.shown);
    });
}

/// The loading screen with `text` under the passage, in the menu skin.
/// After the title room's way in it goes on with that passage (same
/// pictures, same order, already read).
pub fn screen(skin: &UiSkin, text: impl Into<String>) -> LoadingScreen {
    let text = text.into();
    let way = WAY.lock().unwrap_or_else(|e| e.into_inner());
    let (skin, shown) = match way.as_ref() {
        Some(w) => (w.skin.clone(), w.shown.clone()),
        None => (skin.clone(), Arc::default()),
    };
    drop(way);
    let start = Mutex::new(None);
    let pics: Vec<&str> = PAINTINGS.iter().map(|(p, _)| *p).collect();
    LoadingScreen::new(move |ui, f| paint(ui, f, &text, &start, &shown))
        .skin(&skin)
        .clear(rgb(16, 14, 44))
        .images(&pics, false)
        .images(&[STONE, FLAGS], true)
}

/// Paints one frame of the screen (on its own thread, or on the main one
/// while it fades). `f.progress` 0..1 fills the bar under the text;
/// `f.alpha` fades the whole view (1 while loading, down to 0 as the world
/// shows). `start`: the screen's first frame's time.
fn paint(
    ui_frame: &UiFrame,
    f: &LoadingFrame,
    text: &str,
    start: &Mutex<Option<f32>>,
    shown: &Mutex<Shown>,
) {
    // While loading f.alpha is 1; once the world is ready it falls to 0
    // over FADE_S: the arrival. The passage stays solid round its open
    // end (the world shows through that), the words fade quickly.
    let arrive = (1.0 - f.alpha).clamp(0.0, 1.0);
    let t = f.time;
    let t0 = *start
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert(t);
    let size = ui_frame.ctx().screen_rect().size();
    // The flight goes on from where the way in left it.
    let eye = Lens {
        eye: Vec3::new(0.0, 0.0, Z_CUT + (t - t0) * SPEED + arrival_push(arrive)),
        f: Vec3::Z,
        r: Vec3::X,
        u: Vec3::Y,
        focal: size.y.max(size.x * 0.5) * 0.78,
        portal: false,
    };
    let words = ((t - t0) / 0.8).clamp(0.0, 1.0) * (1.0 - arrive * 4.0).max(0.0);
    draw(
        ui_frame, f.skin, eye, t, arrive, f.progress, text, words, shown,
    );
}

/// Where the passage is seen from: the eye (passage frame, z from the
/// mouth), its forward, right and up, the lens's focal length in points.
/// `portal`: seen from the title room, cut to the mouth.
struct Lens {
    eye: Vec3,
    f: Vec3,
    r: Vec3,
    u: Vec3,
    focal: f32,
    portal: bool,
}

/// One frame of the passage: seen through `lens`, `arrive` 0..1 into the
/// arrival, the bar at `progress`, `text` faded by `words`.
#[allow(clippy::too_many_arguments)]
fn draw(
    ui_frame: &UiFrame,
    skin: &UiSkin,
    lens: Lens,
    t: f32,
    arrive: f32,
    progress: f32,
    text: &str,
    words: f32,
    shown: &Mutex<Shown>,
) {
    if arrive >= 1.0 {
        return;
    }
    let alpha = 1.0;
    let ctx = ui_frame.ctx();
    let screen = ctx.screen_rect();
    let size = screen.size();
    let c0 = screen.center();
    let skin_ui = ui_frame.skin(skin, t);
    // Distances below are from the eye along the passage (z) and across
    // it from the eye's line (x, y): the view turns them to the screen.
    let travel = lens.eye.z;
    // How far in the eye is: the passage's own feel (its bend, the mist
    // bank by the eye, the dark rim) grows as it flies in.
    let inside = engine::ease::ease((travel + 1.0) / (Z_CUT + 4.0));
    // Seen from the room until the eye is through the mouth.
    let portal = lens.portal && travel < -0.05;
    let mut view = View {
        c0,
        focal: lens.focal,
        // The bend straightens on arrival, so the way out is ahead.
        bend: Vec2::new((t * 0.21).sin() * 1.6, (t * 0.16).cos() * 0.7) * (1.0 - arrive) * inside,
        far: FAR - arrive * FADE_S * SPEED - arrival_push(arrive),
        fog_m: FOG_M * (1.0 + 5.0 * arrive * arrive),
        eye: Vec2::new(lens.eye.x, lens.eye.y),
        r: lens.r,
        u: lens.u,
        f: lens.f,
        min_z: NEAR * 0.5,
    };
    if view.far < NEAR {
        return;
    }
    let prof = profile();
    // The nearest depth drawn: the mouth from the room, else just past the eye.
    let near0 = if portal { -travel } else { NEAR };
    let pen = if portal {
        // The mouth's outline on screen; all of it must be ahead of the eye
        // (else the room's camera looks away and nothing shows).
        view.min_z = 0.01;
        let mouth: Vec<Vec3> = prof
            .pts
            .iter()
            .map(|&(p, _, _)| Vec3::new(p.x, p.y, -travel))
            .collect();
        if lens.f.z <= 0.0 || mouth.iter().any(|&p| view.depth(p) < 0.02) {
            return;
        }
        let poly: Vec<Pos2> = mouth.iter().map(|&p| view.at(p)).collect();
        let bb = egui::Rect::from_points(&poly);
        if !bb.intersects(screen) {
            return;
        }
        Pen::cut(ctx, poly)
    } else {
        Pen::plain(ctx)
    };
    let painter = &pen;

    // Night under everything (shows only where nothing is drawn yet; on
    // arrival the world is under it instead).
    if arrive <= 0.0 {
        painter.rect_filled(screen, 0.0, rgba(16, 14, 44, alpha));
    }

    // The passage's bays in view (from its mouth on), each with the middle
    // of its arch, and their paintings.
    let first = (travel / BAY).floor().max(0.0) as i64;
    let bays: Vec<(i64, f32)> = (first..first + (FAR / BAY) as i64 + 2)
        .map(|k| (k, k as f32 * BAY + RIB_DEPTH * 0.5 - travel))
        .collect();
    let seed = seed();
    let order = |k: i64, side: usize| -> usize {
        let n = PAINTINGS.len() as i64;
        // Steps of 7 through 18 pictures visit them all before repeating.
        ((k * 2 + side as i64) * 7 + seed as i64).rem_euclid(n) as usize
    };
    let panels: Vec<Panel> = bays
        .iter()
        .flat_map(|&(k, z)| {
            [0usize, 1].map(|side| Panel {
                pic: order(k, side),
                side: if side == 0 { -1.0 } else { 1.0 },
                z: z - RIB_DEPTH * 0.5 + BAY * 0.5,
            })
        })
        .filter(|p| p.z + PANEL_W * 0.5 > NEAR && p.z + PANEL_W * 0.5 < view.far)
        .collect();

    walls(
        painter, &view, &skin_ui, &prof, &panels, &bays, travel, near0, alpha, size.x,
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
    // (40 soft discs added up, drawn as one shaded disc: one shape to cut
    // to the mouth instead of forty.)
    let glow = |strength: f32| {
        let radius = |k: u32| reach * 0.30 * (1.0 - k as f32 / 40.0).powi(2) + 6.0;
        let one = light(215, 210, 255, alpha * 0.035 * strength).to_array();
        let at = |rho: f32| {
            let n = (0..40).filter(|&k| radius(k) > rho).count() as u32;
            let c = |v: u8| (v as u32 * n).min(255) as u8;
            Color32::from_rgba_premultiplied(c(one[0]), c(one[1]), c(one[2]), 0)
        };
        let (rings, segs) = (20u32, 40u32);
        let mut m = Mesh::default();
        m.vertices.push(Vertex {
            pos: end,
            uv: WHITE_UV,
            color: at(0.0),
        });
        for j in 1..=rings {
            let rho = radius(0) * (j as f32 / rings as f32).powf(1.6);
            let color = at(rho - 1e-3);
            for i in 0..segs {
                let a = i as f32 / segs as f32 * std::f32::consts::TAU;
                m.vertices.push(Vertex {
                    pos: end + vec2(a.cos(), a.sin()) * rho,
                    uv: WHITE_UV,
                    color,
                });
            }
            for i in 0..segs {
                let (a, b) = (1 + (j - 1) * segs + i, 1 + (j - 1) * segs + (i + 1) % segs);
                if j == 1 {
                    m.add_triangle(0, a, b);
                } else {
                    let (pa, pb) = (a - segs, b - segs);
                    m.add_triangle(pa, a, b);
                    m.add_triangle(pa, b, pb);
                }
            }
        }
        painter.add(Shape::mesh(m));
        painter.circle_filled(end, 9.0, light(255, 255, 255, alpha * strength));
    };
    glow(clear);

    floor_mist(painter, &view, travel, near0, alpha);
    // Thick rolling banks of it down the middle of the passage, melting
    // into the light at the end.
    mist_bank(painter, &view, travel, t, near0, alpha * clear);
    // A bank of it in front, over the floor near the eye.
    let base = screen.bottom();
    for k in 0..10 {
        let f = k as f32 / 10.0;
        let y = base - screen.height() * 0.32 * f;
        painter.rect_filled(
            egui::Rect::from_min_max(pos2(screen.left(), y), pos2(screen.right(), base)),
            0.0,
            light(70, 58, 170, alpha * 0.035 * clear * inside),
        );
    }

    // The paintings and the arches, far to near (each hides what is behind).
    let mut items: Vec<(f32, Item)> = panels.iter().map(|p| (p.z, Item::Panel(p))).collect();
    items.extend(
        bays.iter()
            .filter(|b| {
                b.1 > NEAR.max(near0) + RIB_DEPTH * 0.5 - 0.01 && b.1 + RIB_DEPTH < view.far
            })
            .map(|b| (b.1, Item::Rib(b.0, b.1))),
    );
    items.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut shown = shown.lock().unwrap_or_else(|e| e.into_inner());
    for (_, item) in items {
        match item {
            Item::Panel(p) => panel(painter, &view, &skin_ui, p, &mut shown, alpha, t, size.x),
            Item::Rib(k, z) => rib(painter, &view, &prof, k, z, alpha, t),
        }
    }
    let phase = (words > 0.0)
        .then(|| shown.caption.step(phases::reached(), t))
        .flatten();
    drop(shown);

    // Star dust streaming past, toward the viewer.
    for i in 0..60u32 {
        let speed = 6.0 + hash(i + 999) * 10.0;
        let z = FAR * 0.6 - ((hash(i + 77) * FAR * 0.6 + t * speed) % (FAR * 0.6));
        if z < NEAR * 2.0 || z > view.far || z < near0 {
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
        let z = 30.0 - ((hash(i * 5 + 11) * 30.0 + travel).rem_euclid(30.0));
        if z < 0.6 || z > view.far || z < near0 {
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
    let rim_k = inside * (1.0 - arrive * 4.0).max(0.0);
    if rim_k > 0.0 {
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
                    color: rgba(8, 6, 22, alpha * dark * rim_k),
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

    if words > 0.0 {
        captions(&painter, skin_ui, screen, text, progress, phase, words);
    }
}

/// The words and the bar, in the skin's lettering: `text`, how far the
/// loading is, and the phase it is in with a line on what is being done
/// (with that line's own strength).
fn captions(
    painter: &Pen,
    skin_ui: SkinUi,
    screen: egui::Rect,
    text: &str,
    progress: f32,
    phase: Option<(Phase, f32)>,
    words: f32,
) {
    let ui = skin_ui.design_height(900.0);
    let s = ui.size();
    let c0 = screen.center();
    // A dark band behind them so they read over the floor.
    let band_top = screen.top() + screen.height() * 0.72;
    for k in 0..8 {
        let f = k as f32 / 8.0;
        painter.rect_filled(
            egui::Rect::from_min_max(
                pos2(screen.left(), band_top + screen.height() * 0.28 * f * 0.5),
                screen.max,
            ),
            0.0,
            rgba(10, 8, 30, words * 0.11),
        );
    }
    ui.label_faded(
        pos2(s.x * 0.5, s.y * 0.81),
        Align2::CENTER_CENTER,
        text,
        "title",
        words,
    );
    let w = s.x * 0.22;
    let k = screen.width() / s.x;
    let left = pos2(c0.x - w * 0.5 * k, screen.top() + s.y * 0.85 * k);
    let p = progress.clamp(0.0, 1.0);
    painter.line_segment(
        [left, left + vec2(w * k, 0.0)],
        Stroke::new(2.0_f32, rgba(90, 80, 70, words * 0.6)),
    );
    painter.line_segment(
        [left, left + vec2(w * k * p, 0.0)],
        Stroke::new(2.0_f32, rgba(232, 196, 120, words)),
    );
    if let Some((phase, k)) = phase {
        let (name, what) = phase.words();
        for (y, line, style) in [(0.895, name, "legend"), (0.93, what, "banner_sub")] {
            ui.label_faded(
                pos2(s.x * 0.5, s.y * y),
                Align2::CENTER_CENTER,
                line,
                style,
                words * k,
            );
        }
    }
}

enum Item<'a> {
    Panel(&'a Panel),
    Rib(i64, f32),
}

/// A soft blot of light: bright at `c`, fading to nothing at the ellipse
/// `rx` x `ry` (screen points) round it.
fn soft_blot(painter: &Pen, c: Pos2, rx: f32, ry: f32, color: Color32) {
    const N: u32 = 18;
    let mut m = Mesh::default();
    m.vertices.push(Vertex {
        pos: c,
        uv: WHITE_UV,
        color,
    });
    for i in 0..N {
        let a = i as f32 / N as f32 * std::f32::consts::TAU;
        for (k, col) in [
            (0.45, color.gamma_multiply(0.55)),
            (1.0, Color32::TRANSPARENT),
        ] {
            m.vertices.push(Vertex {
                pos: c + vec2(a.cos() * rx * k, a.sin() * ry * k),
                uv: WHITE_UV,
                color: col,
            });
        }
    }
    for i in 0..N {
        let (a, b) = (1 + i * 2, 1 + ((i + 1) % N) * 2);
        m.add_triangle(0, a, b);
        m.add_triangle(a, a + 1, b + 1);
        m.add_triangle(a, b + 1, b);
    }
    painter.add(Shape::mesh(m));
}

/// Mist along the floor, drifting toward the viewer with the flight.
fn floor_mist(painter: &Pen, view: &View, travel: f32, near0: f32, alpha: f32) {
    for i in 0..140u32 {
        let z = 40.0 - ((hash(i * 3 + 1) * 40.0 + travel * 1.1).rem_euclid(40.0));
        if z < 0.8 || z > view.far || z < near0 {
            continue;
        }
        let x = (hash(i * 3 + 2) * 2.0 - 1.0) * (HALF_W - 0.2);
        let p = view.at(Vec3::new(x, FLOOR + 0.1 + hash(i * 3 + 9) * 0.35, z));
        let r = view.focal * (0.7 + hash(i * 3 + 5) * 0.9) / z;
        let near = (z / 2.0).min(1.0) * (1.0 - view.fog(z) * 0.5);
        painter.circle_filled(p, r, light(96, 84, 200, alpha * 0.06 * near));
        painter.circle_filled(p, r * 0.55, light(150, 140, 240, alpha * 0.06 * near));
    }
}

/// Banks of violet mist rolling along the floor toward the viewer, thick
/// down the middle and paling into the end's light far off.
fn mist_bank(painter: &Pen, view: &View, travel: f32, t: f32, near0: f32, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    const SPAN: f32 = 36.0;
    // Far to near, so nearer banks lie over farther ones.
    let mut puffs: Vec<(f32, u32)> = (0..48u32)
        .map(|i| {
            let drift = travel * 0.9 + t * 0.35;
            let z = SPAN + 2.0 - (hash(i * 7 + 401) * SPAN + drift).rem_euclid(SPAN);
            (z, i)
        })
        .filter(|&(z, _)| z > 2.0 && z > near0 && z < view.far)
        .collect();
    puffs.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (z, i) in puffs {
        let sway = (t * (0.2 + hash(i * 7 + 403) * 0.3) + i as f32).sin() * 0.25;
        let x = (hash(i * 7 + 402) * 2.0 - 1.0) * (HALF_W - 0.6) * 0.8 + sway;
        let y = FLOOR + 0.3 + hash(i * 7 + 404) * 0.5;
        let at = view.at(Vec3::new(x, y, z));
        let k = view.focal / z;
        let rx = k * (0.8 + hash(i * 7 + 405) * 0.8);
        let ry = k * (0.45 + hash(i * 7 + 406) * 0.4);
        let f = view.fog(z);
        // Fades in from the eye, thickest in the middle distance.
        let near = ((z - 1.5) / 2.5).clamp(0.0, 1.0);
        let col = mix3((165.0, 140.0, 245.0), FOG, f * 0.8);
        // A body that hides some of the floor, so the banks read as shapes.
        let a = (alpha * 0.55 * near).clamp(0.0, 1.0);
        let body = scale3(col, a);
        soft_blot(
            painter,
            at,
            rx,
            ry,
            Color32::from_rgba_premultiplied(
                body.0 as u8,
                body.1 as u8,
                body.2 as u8,
                (a * 255.0) as u8,
            ),
        );
        // Its crown catches the light from the end.
        let crown = view.at(Vec3::new(x, y + 0.22, z));
        let pale = mix3((190.0, 175.0, 255.0), FOG, f * 0.6);
        soft_blot(
            painter,
            crown,
            rx * 0.6,
            ry * 0.5,
            lightf(pale, alpha * 0.3 * near),
        );
    }
}

/// The light a point of wall gets: a little from the night, coloured light
/// from the paintings near it, pale light from the glass arches.
fn wall_light(p: Vec3, panels: &[&Panel], bays: &[(i64, f32)]) -> (f32, f32, f32) {
    let mut c = (24.0, 24.0, 50.0);
    for pn in panels {
        let d = p - pn.centre();
        if d.z.abs() > 4.0 {
            continue;
        }
        // Light spills onto the wall beside the painting and the vault and
        // floor in front of it.
        let same = if p.x * pn.side > 0.0 { 1.0 } else { 0.35 };
        let k = if p.y <= FLOOR + 0.01 {
            // A pool of its light on the floor before it.
            let off = HALF_W - p.x * pn.side;
            (-(d.z * d.z) / 3.0 - (off * off) / 2.0).exp() * 1.4
        } else {
            (-(d.z * d.z) / 3.4 - (d.y * d.y) / 2.6).exp() * same
        };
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

/// Depths from `near` to `far` for rings of vertices with a texture laid
/// flat between them (egui draws no perspective-correct texture): each
/// ring a share of its depth past the last, chosen so that the flat-laid
/// texture stands at most about 0.3 px off where it belongs on screen,
/// with a lens of `focal` px, wherever it slides between the rings. The
/// error grows with focal x share squared / depth (0.23 px measured on the
/// walls with focal 599 px); no step is longer than `max_step` m.
fn depth_steps(near: f32, far: f32, focal: f32, max_step: f32) -> Vec<f32> {
    const PX: f32 = 0.3;
    const K: f32 = 0.757;
    let mut zs = vec![near];
    let mut z = near;
    while z < far {
        let d = z.max(NEAR);
        let share = (PX * d / (K * focal.max(1.0))).sqrt().clamp(0.012, 0.08);
        z = (z + (d * share).max(0.01).min(max_step)).min(far);
        zs.push(z);
    }
    zs
}

/// The stone of walls, vault and floor, lit, then the end's light over it.
#[allow(clippy::too_many_arguments)]
fn walls(
    painter: &Pen,
    view: &View,
    skin_ui: &SkinUi,
    prof: &Profile,
    panels: &[Panel],
    bays: &[(i64, f32)],
    travel: f32,
    near0: f32,
    alpha: f32,
    width: f32,
) {
    // Depths of the rings of vertices, a steady share of the depth apart
    // ([`depth_steps`]): the stone is laid flat on each triangle and slides
    // through the rings as the eye flies on, so rings far apart let it swim.
    let zs = depth_steps(near0, view.far, view.focal, f32::INFINITY);
    let stone = skin_ui.image_texture(STONE, width, true);
    let flags = skin_ui.image_texture(FLAGS, width, true);
    let mut mesh = Mesh::with_texture(stone.map(|s| s.0).unwrap_or_default());
    let mut floor_mesh = Mesh::with_texture(flags.map(|s| s.0).unwrap_or_default());
    // The wet shine of the flagstones: the end's light and the paintings'
    // colours lying on them.
    // Laid on the same flagstones, so the joints stay dark and the stones shine.
    let mut sheen = Mesh::with_texture(flags.map(|s| s.0).unwrap_or_default());
    let wet = if flags.is_some() { 2.4 } else { 1.0 };
    let mut haze = Mesh::default();
    const TILE: f32 = 2.4;
    for (zi, &z) in zs.iter().enumerate() {
        let f = view.fog(z);
        // Only the paintings and arches near this ring light it.
        let near_panels: Vec<&Panel> = panels.iter().filter(|pn| (pn.z - z).abs() <= 4.0).collect();
        let near_bays: Vec<(i64, f32)> = bays
            .iter()
            .copied()
            .filter(|b| (b.1 - z).abs() <= 2.5)
            .collect();
        for (i, &(p, s, _)) in prof.pts.iter().enumerate() {
            let w = Vec3::new(p.x, p.y, z);
            let at = view.at(w);
            let floor = i >= prof.floor_from;
            // Stone right beside the eye stays dark (it would fill the edges).
            let near = ((z - 0.3) / 3.0).clamp(0.4, 1.0);
            let lit = wall_light(w, &near_panels, &near_bays);
            let c = if floor {
                // Warm, damp stone underfoot.
                let k = 0.8 * near;
                (lit.0 * k * 1.15, lit.1 * k, lit.2 * k * 0.82)
            } else {
                scale3(lit, near)
            };
            let textured = if floor {
                flags.is_some()
            } else {
                stone.is_some()
            };
            let tex = if textured {
                scale3(c, (1.0 - f) / 255.0 * 1.25)
            } else {
                scale3((59.0, 75.0, 86.0), (1.0 - f) * c.0 / 255.0)
            };
            let color = solid((tex.0 * 255.0, tex.1 * 255.0, tex.2 * 255.0), alpha);
            let uv = if floor {
                pos2(p.x / TILE, (z + travel) / TILE)
            } else {
                pos2(s / TILE, (z + travel) / TILE)
            };
            mesh.vertices.push(Vertex { pos: at, uv, color });
            floor_mesh.vertices.push(Vertex { pos: at, uv, color });
            sheen.vertices.push(Vertex {
                pos: at,
                uv,
                color: if floor {
                    floor_sheen(w, lit, f, alpha * wet)
                } else {
                    Color32::TRANSPARENT
                },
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
                let on_floor = i > prof.floor_from;
                let surface = if on_floor { &mut floor_mesh } else { &mut mesh };
                surface.add_triangle(a, b, d);
                surface.add_triangle(a, d, c2);
                haze.add_triangle(a, b, d);
                haze.add_triangle(a, d, c2);
                if on_floor {
                    sheen.add_triangle(a, b, d);
                    sheen.add_triangle(a, d, c2);
                }
            }
        }
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::mesh(floor_mesh));
    painter.add(Shape::mesh(sheen));
    painter.add(Shape::mesh(haze));
}

/// The shine on the damp flagstones at `w` (on the floor): the light at the
/// end lying down the middle of the floor, brighter farther off where the
/// stone is seen at a grazing angle, and the paintings' light (`lit`) as a
/// warm gloss.
fn floor_sheen(w: Vec3, lit: (f32, f32, f32), fog: f32, alpha: f32) -> Color32 {
    let graze = (w.z / (w.z + 10.0)).powf(1.4);
    let middle = (-(w.x * w.x) / 0.9).exp();
    let end = 0.16 * graze * middle * (1.0 - fog * 0.6);
    let gloss = 0.4 * (1.0 - fog);
    let c = (
        255.0 * end + lit.0 * gloss * 1.2,
        232.0 * end + lit.1 * gloss,
        205.0 * end + lit.2 * gloss * 0.7,
    );
    lightf(c, alpha)
}

/// The top of a painting's outline at `u` (0..1 along it): straight sides
/// up to [`PANEL_SPRING`], then a round arch.
fn panel_top(u: f32) -> f32 {
    let rad = PANEL_W * 0.5;
    PANEL_SPRING + rad * (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0).sqrt()
}

/// A point of painting `p` at `u` along it (from the viewer's left) and
/// height `y`, in the plane `x` from the passage's middle.
fn panel_point(p: &Panel, u: f32, y: f32, x: f32) -> Vec3 {
    let z0 = p.z - PANEL_W * 0.5;
    // Left wall: the viewer faces -x, so its left is +z.
    let z = if p.side < 0.0 {
        z0 + (1.0 - u) * PANEL_W
    } else {
        z0 + u * PANEL_W
    };
    Vec3::new(p.side * x, y, z)
}

/// The outline of a painting in (u, height): up its left side, over the
/// arch, down its right side and back along the sill.
fn panel_outline() -> Vec<(f32, f32)> {
    let mut out = vec![(0.0, PANEL_BOTTOM)];
    out.extend((0..=24).map(|j| {
        let u = j as f32 / 24.0;
        (u, panel_top(u))
    }));
    out.extend([(1.0, PANEL_BOTTOM), (0.0, PANEL_BOTTOM)]);
    out
}

/// The sides of a painting's niche, between the wall and the picture: the
/// passage's stone, lit by the picture toward the back. Drawn after the
/// picture, so the near side hides its edge as the eye passes.
fn niche(
    painter: &Pen,
    view: &View,
    p: &Panel,
    stone: Option<egui::TextureId>,
    f: f32,
    alpha: f32,
) {
    let glow = glow_colour(PAINTINGS[p.pic].1);
    let shade = |deep: bool| {
        let (base, lit) = if deep { (0.30, 0.55) } else { (0.10, 0.12) };
        let c = (
            40.0 * base + glow.0 * lit,
            40.0 * base + glow.1 * lit,
            60.0 * base + glow.2 * lit,
        );
        let c = scale3(c, 1.0 - f);
        if stone.is_some() {
            solid(scale3(c, 1.6), alpha)
        } else {
            solid(scale3(c, 0.5), alpha)
        }
    };
    let mut m = Mesh::with_texture(stone.unwrap_or_default());
    let uv = |s: f32, d: f32| {
        if stone.is_some() {
            pos2(s / 2.4, d / 2.4)
        } else {
            WHITE_UV
        }
    };
    let mut s = 0.0;
    let mut last: Option<Vec3> = None;
    for (i, &(u, y)) in panel_outline().iter().enumerate() {
        let front = panel_point(p, u, y, PANEL_X);
        if let Some(l) = last {
            s += (front - l).length();
        }
        last = Some(front);
        for (x, deep) in [(PANEL_X, false), (HALF_W + NICHE, true)] {
            let w = panel_point(p, u, y, x);
            m.vertices.push(Vertex {
                pos: view.at(Vec3::new(w.x, w.y, w.z.max(NEAR))),
                uv: uv(s, x - PANEL_X),
                color: shade(deep),
            });
        }
        if i > 0 {
            let b = (i as u32 - 1) * 2;
            m.add_triangle(b, b + 1, b + 3);
            m.add_triangle(b, b + 3, b + 2);
        }
    }
    painter.add(Shape::mesh(m));
}

/// Where a painting's columns stand (u 0..1 along it, from the viewer's
/// left): a steady share of their depth apart, as the walls' rings
/// ([`depth_steps`]), so the picture keeps its shape as the eye passes; at
/// least twelve, for the arch. `z0`: its near end, `side` its wall.
fn panel_columns(z0: f32, side: f32, focal: f32) -> Vec<f32> {
    // (A part nearer than NEAR is held there: one column for it.)
    let lo = z0.max(NEAR).min(z0 + PANEL_W);
    let mut zs = depth_steps(lo, z0 + PANEL_W, focal, PANEL_W / 12.0);
    if lo > z0 {
        zs.insert(0, z0);
    }
    let mut us: Vec<f32> = zs
        .into_iter()
        .map(|z| {
            let k = ((z - z0) / PANEL_W).clamp(0.0, 1.0);
            if side < 0.0 {
                1.0 - k
            } else {
                k
            }
        })
        .collect();
    us.sort_by(f32::total_cmp);
    us
}

/// One painting: the picture in an arched bronze frame with a moon-glass lip.
#[allow(clippy::too_many_arguments)]
fn panel(
    painter: &Pen,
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
    let h = PANEL_SPRING + PANEL_W * 0.5 - PANEL_BOTTOM;
    // The outline in u 0..1 along the wall (from the side the viewer sees
    // as left) and height; the frame stands in the wall's plane.
    let top = panel_top;
    let world = |u: f32, y: f32| panel_point(p, u, y, PANEL_X);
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
    let us = panel_columns(z0, p.side, view.focal);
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
    for (j, &u) in us.iter().enumerate() {
        let yt = top(u);
        for r in 0..=ROWS {
            let y = PANEL_BOTTOM + (yt - PANEL_BOTTOM) * r as f32 / ROWS as f32;
            let w = panel_point(p, u, y, HALF_W + NICHE);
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
    let stone = skin_ui.image_texture(STONE, width, true).map(|s| s.0);
    niche(painter, view, p, stone, f, alpha);

    // The frame: bronze moulding round the outline, a gold edge, the glass lip.
    let outline: Vec<Vec3> = panel_outline()
        .into_iter()
        .map(|(u, y)| world(u, y))
        .collect();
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

/// The face of an arch, across its band from the outer edge to the inner:
/// bronze with a lit outer bevel, a flat middle for the runes and a dark
/// inner bevel; or moon-glass in facets that catch the light unevenly.
#[allow(clippy::too_many_arguments)]
fn rib_face(
    view: &View,
    arch: &[(Vec2, f32, Vec2)],
    k: i64,
    front: f32,
    f: f32,
    alpha: f32,
    gk: f32,
    glass: bool,
) -> Mesh {
    // Where the band's strips meet (share of RIB_IN in from the outer edge).
    const CUTS: [f32; 4] = [0.0, 0.2, 0.8, 1.0];
    let bronze = [
        (128.0, 92.0, 54.0),
        (58.0, 40.0, 28.0),
        (58.0, 40.0, 28.0),
        (26.0, 18.0, 13.0),
    ];
    if glass {
        return glass_face(view, arch, k, front, f, alpha * gk);
    }
    let mut m = Mesh::default();
    for (i, &(p, _, n)) in arch.iter().enumerate() {
        // Hammered metal: each run of the band a little lighter or darker.
        let beat = 0.85 + 0.3 * hash(i as u32 * 31 + k as u32 * 7);
        for (j, cut) in CUTS.iter().enumerate() {
            let q = p + n * RIB_IN * cut;
            let (r, g, b) = bronze[j];
            let color = solid(mix3((r * beat, g * beat, b * beat), FOG, f), alpha);
            m.vertices.push(Vertex {
                pos: view.at(Vec3::new(q.x, q.y, front)),
                uv: WHITE_UV,
                color,
            });
        }
        if i > 0 {
            let (a, b) = ((i as u32 - 1) * 4, i as u32 * 4);
            for j in 0..3 {
                m.add_triangle(a + j, a + j + 1, b + j + 1);
                m.add_triangle(a + j, b + j + 1, b + j);
            }
        }
    }
    m
}

/// The face of a moon-glass arch, cut like crystal: every facet (a run of
/// the band between two points of the arch, in one of three strips) is lit
/// on its own, so the band breaks into bright and dark planes.
fn glass_face(
    view: &View,
    arch: &[(Vec2, f32, Vec2)],
    k: i64,
    front: f32,
    f: f32,
    alpha: f32,
) -> Mesh {
    const CUTS: [f32; 4] = [0.0, 0.3, 0.7, 1.0];
    let mut m = Mesh::default();
    let at = |p: Vec2, n: Vec2, cut: f32| {
        let q = p + n * RIB_IN * cut;
        view.at(Vec3::new(q.x, q.y, front))
    };
    for i in 1..arch.len() {
        let (p0, _, n0) = arch[i - 1];
        let (p1, _, n1) = arch[i];
        for j in 0..3 {
            let h = hash(i as u32 * 31 + j as u32 * 7 + k as u32 * 131);
            // The middle strip holds the glow; the bevels catch it unevenly.
            let base = if j == 1 { 0.75 } else { 0.25 };
            let spark = if h > 0.86 { 1.6 } else { 0.35 + 0.9 * h };
            let tone = if (i + j) % 3 == 0 {
                (200.0, 225.0, 255.0)
            } else {
                (150.0, 160.0, 250.0)
            };
            let color = lightf(tone, alpha * base * spark * (1.0 - f * 0.7));
            let b = m.vertices.len() as u32;
            for pos in [
                at(p0, n0, CUTS[j]),
                at(p1, n1, CUTS[j]),
                at(p1, n1, CUTS[j + 1]),
                at(p0, n0, CUTS[j + 1]),
            ] {
                m.vertices.push(Vertex {
                    pos,
                    uv: WHITE_UV,
                    color,
                });
            }
            m.add_triangle(b, b + 1, b + 2);
            m.add_triangle(b, b + 2, b + 3);
        }
    }
    m
}

/// One arch: bronze with golden runes on even bays, moon-glass on odd ones.
fn rib(painter: &Pen, view: &View, prof: &Profile, k: i64, z: f32, alpha: f32, t: f32) {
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
    // Glass close by covers much of the screen: it glows less there.
    let gk = ((front - 1.0) / 5.0).clamp(0.3, 1.0);
    let under_col = if glass {
        lightf((110.0, 122.0, 220.0), alpha * 0.55 * gk * (1.0 - f))
    } else {
        solid(mix3((30.0, 21.0, 18.0), FOG, f), alpha)
    };
    for (i, &(p, _, n)) in arch.iter().enumerate() {
        for zz in [front, back] {
            soffit.vertices.push(Vertex {
                pos: inner(p, n, zz),
                uv: WHITE_UV,
                color: under_col,
            });
        }
        if i > 0 {
            let b = (i as u32 - 1) * 2;
            soffit.add_triangle(b, b + 1, b + 3);
            soffit.add_triangle(b, b + 3, b + 2);
        }
    }
    painter.add(Shape::mesh(soffit));
    painter.add(Shape::mesh(rib_face(
        view, &arch, k, front, f, alpha, gk, glass,
    )));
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
            mid_line.clone(),
            Stroke::new(0.25 * k_px, light(150, 170, 255, alpha * 0.12 * (1.0 - f))),
        ));
        // The glow inside the crystal: a bright core along its middle.
        painter.add(Shape::line(
            mid_line,
            Stroke::new(
                (0.06 * k_px).max(1.0),
                light(200, 215, 255, alpha * 0.45 * gk * (1.0 - f * 0.7)),
            ),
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
    // The outer bevel's ridge catches the light.
    let ridge: Vec<Pos2> = arch
        .iter()
        .map(|&(p, _, n)| inner(p, n * 0.2, front))
        .collect();
    painter.add(Shape::line(
        ridge,
        Stroke::new(
            (0.008 * k_px).max(0.8),
            light(255, 214, 150, alpha * 0.8 * (1.0 - f)),
        ),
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
    // The pictures count as shown already, as after the way in from the
    // title room (they don't fade in again at the cut).
    let shown = Mutex::new(keep.take().unwrap_or_else(|| Shown {
        since: (0..PAINTINGS.len()).map(|i| (i, -10.0)).collect(),
        ..Shown::default()
    }));
    // From the passage's start, as a screen shown at time 0 would be.
    paint(ui, &frame, text, &Mutex::new(Some(0.0)), &shown);
    *keep = Some(shown.into_inner().unwrap_or_else(|e| e.into_inner()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_there() {
        let root = solvane_base::repo::game();
        assert_eq!(missing_files(root), Vec::<PathBuf>::new());
    }

    /// The farthest the stone laid flat between rings (as egui draws it)
    /// lands from where it belongs, in pixels, on the left wall seen down
    /// the passage with a lens of `focal` px on a `w` x `h` screen.
    fn worst_swim(zs: &[f32], focal: f32, w: f32, h: f32) -> f32 {
        let x = -HALF_W;
        let at = |y: f32, z: f32| Vec2::new(focal * x / z, -focal * y / z);
        let ys: Vec<f32> = (0..4)
            .map(|i| FLOOR + (SPRING - FLOOR) * i as f32 / 3.0)
            .collect();
        let mut worst = 0.0f32;
        for z in zs.windows(2) {
            for y in ys.windows(2) {
                let corners = [(y[0], z[0]), (y[1], z[0]), (y[1], z[1]), (y[0], z[1])];
                for tri in [[0, 1, 2], [0, 2, 3]] {
                    let p = tri.map(|i| corners[i]);
                    for a in 0..=8 {
                        for b in 0..=8 - a {
                            let (a, b) = (a as f32 / 8.0, b as f32 / 8.0);
                            let c = 1.0 - a - b;
                            let s = at(p[0].0, p[0].1) * a
                                + at(p[1].0, p[1].1) * b
                                + at(p[2].0, p[2].1) * c;
                            if s.x.abs() > w * 0.5 || s.y.abs() > h * 0.5 {
                                continue;
                            }
                            // The depth the texture shows there, and the true one.
                            let shown = p[0].1 * a + p[1].1 * b + p[2].1 * c;
                            let z = focal * x / s.x;
                            let y = -s.y * z / focal;
                            worst = worst.max((at(y, shown) - s).length());
                        }
                    }
                }
            }
        }
        worst
    }

    /// The stone on the walls must not swim as the eye flies on (Arnd,
    /// 2026-12-18: "wobbling up and down wall textures"): the rings stood
    /// 9 % of their depth apart and let it drift 4 px at 768 lines.
    #[test]
    fn the_stone_holds_still_on_the_walls() {
        for (w, h) in [(1376.0f32, 768.0f32), (1920.0, 1080.0), (3840.0, 2160.0)] {
            let focal = h.max(w * 0.5) * 0.78;
            let zs = depth_steps(NEAR, FAR, focal, f32::INFINITY);
            let swim = worst_swim(&zs, focal, w, h);
            assert!(swim < 0.5, "{w}x{h}: {swim} px");
            assert!(zs.len() < 260, "{w}x{h}: {} rings", zs.len());
        }
    }
}
