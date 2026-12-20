//! The GM layers on the world map screen: the panel that switches them,
//! the washes and marks, and the reading of the land under the pointer
//! (`gm.rs` samples it). Shown only while the GM switch is on.

use super::gm::{self, CampKind, GmSource, Grid, Layer, Survey, Surveyor};
use engine::egui::{self, pos2, vec2, Align2, Pos2, Rect};
use engine::ui_skin::{Book, ButtonKind, SkinUi, Tooltip};
use solvane_rules::data::Rank;
use std::sync::Arc;

/// At most this many samples in a window (the fine pass): about a second
/// of a few background threads.
const MAX_SAMPLES: f32 = 160_000.0;

/// The marks on top of the wash; any number at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Contours,
    Grid,
    Regions,
    Camps,
    Mobs,
    Ways,
    Reveal,
}

impl Overlay {
    pub const ALL: [Overlay; 7] = [
        Overlay::Contours,
        Overlay::Grid,
        Overlay::Regions,
        Overlay::Camps,
        Overlay::Mobs,
        Overlay::Ways,
        Overlay::Reveal,
    ];

    fn name(self) -> &'static str {
        match self {
            Overlay::Contours => "Contours",
            Overlay::Grid => "Grid",
            Overlay::Regions => "Borders",
            Overlay::Camps => "Camps",
            Overlay::Mobs => "Live mobs",
            Overlay::Ways => "Tunnels",
            Overlay::Reveal => "Reveal all",
        }
    }

    fn tip(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Overlay::Contours => &[
                ("Height lines; every fifth is darker.", "tip"),
                ("5 m apart close in, up to 100 m on the whole map.", "quiet"),
            ],
            Overlay::Grid => &[("A coordinate grid: map x and z, as the cheat menu's teleport takes them.", "tip")],
            Overlay::Regions => &[("Every region's border, its name and level range.", "tip")],
            Overlay::Camps => &[
                ("Every planned camp in its level's colour, its patrol dashed.", "tip"),
                ("Bigger for veterans and bosses, gold ring: a rare, hollow: underground.", "quiet"),
            ],
            Overlay::Mobs => &[("Every living mob the game holds now, in its level's colour.", "tip")],
            Overlay::Ways => &[
                ("Tunnels (crimson made, orange natural) with side rooms and mouths.", "tip"),
                ("Green dashes: ways up onto the tops. Dotted purple: the districts.", "quiet"),
            ],
            Overlay::Reveal => &[(
                "The whole land painted and every place shown, as if all was charted (your save keeps its own chart).",
                "tip",
            )],
        }
    }
}

/// A living mob for the GM map: where and its level.
pub type GmMob = ([f32; 2], u32);

/// The GM layers' state on the map screen.
pub struct GmMap {
    source: Arc<GmSource>,
    surveyor: Option<Surveyor>,
    failed: Option<String>,
    gen: u64,
    grid: Option<(Arc<Grid>, bool)>,
    images: Vec<egui::ColorImage>,
    contour_img: Option<egui::ColorImage>,
    tex: Option<egui::TextureHandle>,
    contour_tex: Option<egui::TextureHandle>,
    stale_tex: bool,
    /// The window asked for and not back yet (rect, step).
    asked: Option<([f32; 4], f32)>,
    /// The view as last seen, and since when it has not moved.
    view: ([f32; 4], f32),
    pub layer: Option<Layer>,
    pub overlays: Vec<Overlay>,
    /// A Ctrl+click on the map: where the GM wants to go (the game takes it).
    pub teleport: Option<[f32; 2]>,
}

impl GmMap {
    pub fn new(source: GmSource) -> Self {
        GmMap {
            source: Arc::new(source),
            surveyor: None,
            failed: None,
            gen: 0,
            grid: None,
            images: Vec::new(),
            contour_img: None,
            tex: None,
            contour_tex: None,
            stale_tex: false,
            asked: None,
            view: ([0.0; 4], 0.0),
            layer: Some(Layer::Landforms),
            overlays: vec![Overlay::Regions, Overlay::Camps, Overlay::Ways],
            teleport: None,
        }
    }

    pub fn shows(&self, o: Overlay) -> bool {
        self.overlays.contains(&o)
    }

    fn toggle(&mut self, o: Overlay) {
        match self.overlays.iter().position(|x| *x == o) {
            Some(i) => {
                self.overlays.remove(i);
            }
            None => self.overlays.push(o),
        }
    }

    /// Takes finished windows and uploads the shown layer's picture (call
    /// once a frame while the GM map is open).
    pub fn poll(&mut self, ctx: &egui::Context) {
        if self.surveyor.is_none() && self.failed.is_none() {
            match Surveyor::start(self.source.clone()) {
                Ok(s) => self.surveyor = Some(s),
                Err(e) => {
                    crate::glog!("solvane: {e}");
                    self.failed = Some(e);
                }
            }
        }
        let Some(s) = &self.surveyor else { return };
        for Survey {
            gen,
            grid,
            layers,
            contours,
            fine,
        } in s.finished()
        {
            if gen != self.gen {
                continue;
            }
            if fine {
                self.asked = None;
            }
            self.grid = Some((grid, fine));
            self.images = layers;
            self.contour_img = Some(contours);
            self.stale_tex = true;
        }
        if !self.stale_tex {
            return;
        }
        self.stale_tex = false;
        let opts = egui::TextureOptions::NEAREST;
        let pick = self
            .layer
            .and_then(|l| Layer::ALL.iter().position(|x| *x == l));
        let img = pick.and_then(|i| self.images.get(i)).cloned();
        set_texture(ctx, &mut self.tex, "gm layer", img, opts);
        let lines = self
            .contour_img
            .clone()
            .filter(|_| self.shows(Overlay::Contours));
        set_texture(
            ctx,
            &mut self.contour_tex,
            "gm contours",
            lines,
            egui::TextureOptions::LINEAR,
        );
    }

    /// Asks for the window in view once the view has settled, unless the
    /// grid already covers it finely enough. `px_per_unit` is screen pixels
    /// per design unit.
    pub fn want(&mut self, view: [f32; 4], mpu: f32, px_per_unit: f32, now: f32) {
        let Some(s) = &self.surveyor else { return };
        let mut step = (mpu / px_per_unit.max(0.1) * 2.0).max(1.0);
        let (w, h) = (view[2] - view[0], view[3] - view[1]);
        let b = self.source.bounds;
        let rect = [
            (view[0] - w * 0.25).max(b[0]),
            (view[1] - h * 0.25).max(b[1]),
            (view[2] + w * 0.25).min(b[2]),
            (view[3] + h * 0.25).min(b[3]),
        ];
        let samples = (rect[2] - rect[0]) * (rect[3] - rect[1]) / (step * step);
        if samples > MAX_SAMPLES {
            step *= (samples / MAX_SAMPLES).sqrt();
        }
        let inside = |r: [f32; 4]| {
            let pad = step;
            r[0] <= view[0].max(b[0]) + pad
                && r[1] <= view[1].max(b[1]) + pad
                && r[2] >= view[2].min(b[2]) - pad
                && r[3] >= view[3].min(b[3]) - pad
        };
        let fine_enough = |s: f32| s <= step * 1.6;
        if let Some((g, true)) = &self.grid {
            if inside(g.extent()) && fine_enough(g.step) {
                return;
            }
        }
        if let Some((r, s)) = self.asked {
            if inside(r) && fine_enough(s) {
                return;
            }
        }
        let moved = (0..4).any(|k| (view[k] - self.view.0[k]).abs() > w.max(h) * 0.02);
        if moved {
            self.view = (view, now);
        }
        if self.grid.is_some() && now - self.view.1 < 0.2 {
            return;
        }
        self.gen += 1;
        s.ask(rect, step, self.gen);
        self.asked = Some((rect, step));
    }

    /// The wash and the contours over the land.
    pub fn draw_rasters(&self, ui: &SkinUi, vp: Rect, to_ui: &dyn Fn([f32; 2]) -> Pos2) {
        let Some((g, _)) = &self.grid else { return };
        let e = g.extent();
        let r = Rect::from_min_max(to_ui([e[0], e[1]]), to_ui([e[2], e[3]]));
        let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        for tex in [&self.tex, &self.contour_tex].into_iter().flatten() {
            ui.texture(r, tex.id(), full, Some(vp), 1.0);
        }
    }

    /// The marks: grid, borders, ways, camps and mobs. Returns the tooltip
    /// for the camp under the pointer.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_marks(
        &self,
        ui: &SkinUi,
        book: &Book,
        vp: Rect,
        mpu: f32,
        hover: Option<Pos2>,
        mobs: &[GmMob],
        to_ui: &dyn Fn([f32; 2]) -> Pos2,
    ) -> Option<(Pos2, String, Vec<String>)> {
        let pen = Pen {
            ui,
            book,
            clip: vp.shrink(2.0),
        };
        if self.shows(Overlay::Grid) {
            self.draw_grid(&pen, mpu, to_ui);
        }
        if self.shows(Overlay::Regions) {
            self.draw_regions(&pen, to_ui);
        }
        if self.shows(Overlay::Ways) {
            self.draw_ways(&pen, mpu, to_ui);
        }
        if self.shows(Overlay::Mobs) {
            for (at, level) in mobs {
                let p = to_ui(*at);
                if pen.clip.contains(p) {
                    pen.square(p, 3.0, &colour(gm::level_colour(*level as f32), 0.95));
                }
            }
        }
        if self.shows(Overlay::Camps) {
            return self.draw_camps(&pen, hover, to_ui);
        }
        None
    }

    fn draw_grid(&self, pen: &Pen, mpu: f32, to_ui: &dyn Fn([f32; 2]) -> Pos2) {
        let every = [100.0, 250.0, 500.0, 1000.0, 2000.0]
            .into_iter()
            .find(|m| m / mpu >= 70.0)
            .unwrap_or(2000.0);
        let c = pen.clip;
        let ink = "#3c2a18@0.4";
        let (lo, hi) = (to_map(c.min, mpu, to_ui), to_map(c.max, mpu, to_ui));
        let mut x = (lo[0] / every).ceil() * every;
        while x < hi[0] {
            let p = to_ui([x, 0.0]).x;
            pen.line(pos2(p, c.min.y), pos2(p, c.max.y), 1.0, ink, None);
            let tag = format!("{x:.0}");
            pen.ui.label(
                pos2(p + 3.0, c.min.y + 10.0),
                Align2::LEFT_CENTER,
                &tag,
                "ink_small",
            );
            x += every;
        }
        let mut z = (lo[1] / every).ceil() * every;
        while z < hi[1] {
            let p = to_ui([0.0, z]).y;
            pen.line(pos2(c.min.x, p), pos2(c.max.x, p), 1.0, ink, None);
            let tag = format!("{z:.0}");
            pen.ui.label(
                pos2(c.min.x + 4.0, p - 8.0),
                Align2::LEFT_CENTER,
                &tag,
                "ink_small",
            );
            z += every;
        }
    }

    fn draw_regions(&self, pen: &Pen, to_ui: &dyn Fn([f32; 2]) -> Pos2) {
        for r in &self.source.regions {
            for ring in &r.outline {
                let pts: Vec<Pos2> = ring.iter().chain(ring.first()).map(|p| to_ui(*p)).collect();
                pen.polyline(&pts, 2.0, "#2a1a0c@0.75", Some((6.0, 4.0)));
            }
            let at = to_ui(r.label_at);
            if pen.clip.shrink(40.0).contains(at) {
                let text = format!("{} · Lv {}–{}", r.name, r.levels[0], r.levels[1]);
                pen.ui
                    .label(at, Align2::CENTER_CENTER, &text, "ink_minor_map");
            }
        }
    }

    fn draw_ways(&self, pen: &Pen, mpu: f32, to_ui: &dyn Fn([f32; 2]) -> Pos2) {
        let s = &self.source;
        for b in &s.districts {
            let [a, c] = [to_ui([b[0], b[1]]), to_ui([b[2], b[3]])];
            let pts = [a, pos2(c.x, a.y), c, pos2(a.x, c.y), a];
            pen.polyline(&pts, 1.5, "#8c3cc8@0.6", Some((2.0, 4.0)));
        }
        for way in &s.ways_up {
            let pts: Vec<Pos2> = way.iter().map(|p| to_ui(*p)).collect();
            pen.polyline(&pts, 2.5, "#2e9e4a@0.9", Some((5.0, 3.0)));
        }
        for w in &s.ways {
            let ink = if w.made { "#c81432" } else { "#ff8c00" };
            let pts: Vec<Pos2> = w.line.iter().map(|p| to_ui(*p)).collect();
            pen.polyline(&pts, 3.0, ink, None);
            for (neck, room, r) in &w.rooms {
                pen.line(to_ui(*neck), to_ui(*room), 1.5, ink, None);
                pen.ring(to_ui(*room), (r / mpu).max(2.0), ink);
            }
            for m in &w.mouths {
                pen.square(to_ui(*m), 5.0, "#ffffff");
            }
        }
    }

    fn draw_camps(
        &self,
        pen: &Pen,
        hover: Option<Pos2>,
        to_ui: &dyn Fn([f32; 2]) -> Pos2,
    ) -> Option<(Pos2, String, Vec<String>)> {
        let mut tip = None;
        for c in &self.source.camps {
            let p = to_ui(c.at);
            if !pen.clip.expand(400.0).contains(p) {
                continue;
            }
            let ink = colour(gm::level_colour(c.levels[1] as f32), 0.95);
            if c.route.len() > 1 {
                let pts: Vec<Pos2> = c.route.iter().map(|q| to_ui(*q)).collect();
                pen.polyline(
                    &pts,
                    1.5,
                    &colour(gm::level_colour(c.levels[1] as f32), 0.8),
                    Some((4.0, 3.0)),
                );
            }
            if !pen.clip.contains(p) {
                continue;
            }
            let size = [4.0, 5.0, 7.0, 9.0, 11.0][gm::rank_order(c.rank) as usize];
            pen.square(p, size + 2.0, "#1e140a@0.85");
            if c.under {
                pen.ring(p, size * 0.5, &ink);
            } else {
                pen.square(p, size, &ink);
            }
            if c.rare {
                pen.ring(p, size * 0.5 + 3.0, "#f0c040");
            }
            if hover.is_some_and(|h| (h - p).length() < size * 0.5 + 4.0) {
                tip = Some((p, c.name.clone(), camp_lines(c)));
            }
        }
        tip
    }

    /// The panel left of the page: the layer and overlay switches and the
    /// reading under the pointer.
    pub fn panel(&mut self, ui: &SkinUi, rect: Rect, under: Option<[f32; 2]>) {
        let book = ui.book("worldmap-gm", rect, false);
        let mid = rect.center().x;
        ui.label(
            pos2(mid, rect.min.y + 28.0),
            Align2::CENTER_CENTER,
            "GM layers",
            "ink_label",
        );
        ui.label(
            pos2(mid, rect.min.y + 58.0),
            Align2::CENTER_CENTER,
            "Land",
            "ink_minor",
        );
        let row = |k: usize, top: f32| {
            Rect::from_center_size(pos2(mid, top + k as f32 * 31.0), vec2(214.0, 27.0))
        };
        for (k, l) in Layer::ALL.iter().enumerate() {
            let on = self.layer == Some(*l);
            let hit = ui.button(
                ("gm-layer", k),
                row(k, rect.min.y + 84.0),
                l.name(),
                kind(on),
                true,
            );
            if hit.clicked {
                self.layer = if on { None } else { Some(*l) };
                self.stale_tex = true;
            }
            if hit.hovered {
                tooltip(
                    ui,
                    ("gm-layer-tip", k),
                    rect.right_top() + vec2(14.0, 70.0 + k as f32 * 31.0),
                    l.name(),
                    l.key(),
                );
            }
        }
        let top = rect.min.y + 84.0 + Layer::ALL.len() as f32 * 31.0;
        ui.label(
            pos2(mid, top + 4.0),
            Align2::CENTER_CENTER,
            "Overlays",
            "ink_minor",
        );
        for (k, o) in Overlay::ALL.iter().enumerate() {
            let on = self.shows(*o);
            let hit = ui.button(
                ("gm-overlay", k),
                row(k, top + 30.0),
                o.name(),
                kind(on),
                true,
            );
            if hit.clicked {
                self.toggle(*o);
                self.stale_tex = true;
            }
            if hit.hovered {
                tooltip(
                    ui,
                    ("gm-overlay-tip", k),
                    pos2(rect.right() + 14.0, top + 16.0 + k as f32 * 31.0),
                    o.name(),
                    o.tip(),
                );
            }
        }
        let y = top + 30.0 + Overlay::ALL.len() as f32 * 31.0;
        ui.ink_rule(
            &book,
            pos2(rect.left() + 20.0, y),
            pos2(rect.right() - 20.0, y),
            0.0,
        );
        for (k, line) in self.reading(under).iter().enumerate() {
            let at = pos2(rect.left() + 18.0, y + 18.0 + k as f32 * 19.0);
            ui.label(at, Align2::LEFT_CENTER, line, "ink_small");
        }
        let hint = "Ctrl+click the map: go there";
        ui.label(
            pos2(mid, rect.max.y - 16.0),
            Align2::CENTER_CENTER,
            hint,
            "ink_small",
        );
    }

    /// What the land is under the pointer, from the latest window.
    fn reading(&self, under: Option<[f32; 2]>) -> Vec<String> {
        if let Some(e) = &self.failed {
            return vec![e.clone()];
        }
        let Some((g, fine)) = &self.grid else {
            return vec!["Surveying the land…".into()];
        };
        let mut out = vec![format!(
            "{:.0} m samples{}",
            g.step,
            if *fine && self.asked.is_none() {
                ""
            } else {
                " · surveying…"
            }
        )];
        let Some(p) = under else {
            out.push("Point at the map to read the land.".into());
            return out;
        };
        let Some(c) = g.at(p) else { return out };
        let deg = g.slope_at(p).unwrap_or(0.0).atan().to_degrees();
        out.push(format!(
            "x {:.0} · z {:.0} · {:.0} m · {deg:.0}°",
            p[0], p[1], c.h
        ));
        if let Some(r) = self.source.regions.get(c.region as usize) {
            out.push(format!("{} (Lv {}–{})", r.name, r.levels[0], r.levels[1]));
        }
        out.push(describe(c));
        let pct = |v: u8| (v as f32 / 2.55).round();
        out.push(format!(
            "Field {}% · homes {}% · wood {}%",
            pct(c.field),
            pct(c.home),
            pct(c.wood)
        ));
        if self.layer == Some(Layer::Reach) && g.step > gm::REACH_STEP_M {
            out.push(format!(
                "Zoom in for reach ({:.0} m samples).",
                gm::REACH_STEP_M
            ));
        }
        out
    }
}

/// What lies at a sample, in words.
fn describe(c: &gm::Sample) -> String {
    let mut parts: Vec<String> = Vec::new();
    if c.level > 0 {
        parts.push(format!("mob level {}", c.level));
    }
    for (flag, name) in [
        (gm::WATER, "water"),
        (gm::ROAD, "road"),
        (gm::MADE, "made tunnel"),
        (gm::PATCH, "patch"),
    ] {
        if c.is(flag) {
            parts.push(name.into());
        }
    }
    if c.is(gm::WAY) && !c.is(gm::MADE) {
        parts.push("natural way".into());
    } else if c.is(gm::ROCK) && !c.is(gm::WAY) {
        parts.push("rock overhead".into());
    }
    for (v, name) in [(c.cliff, "cliff"), (c.talus, "talus"), (c.top, "flat top")] {
        if v > 100 {
            parts.push(name.into());
        }
    }
    let mut s = parts.join(" · ");
    if let Some(f) = s.get_mut(0..1) {
        f.make_ascii_uppercase();
    }
    s
}

fn camp_lines(c: &gm::GmCamp) -> Vec<String> {
    let rank = match c.rank {
        Rank::Minion => "minions",
        Rank::Standard => "standard",
        Rank::Veteran => "veteran",
        Rank::Boss => "boss",
        Rank::Sovereign => "sovereign",
    };
    let levels = if c.levels[0] == c.levels[1] {
        format!("Lv {}", c.levels[0])
    } else {
        format!("Lv {}–{}", c.levels[0], c.levels[1])
    };
    if c.under && c.count == 0 {
        return vec![format!("{levels} · generated encounter"), c.id.clone()];
    }
    let mut lines = vec![
        format!("{levels} · {} mobs · strongest {rank}", c.count),
        c.creatures.clone(),
    ];
    let mut what: Vec<&str> = Vec::new();
    match c.kind {
        CampKind::Starter => what.push("start town ring"),
        CampKind::Watch => what.push("town watch"),
        CampKind::Roamer => what.push("roams now and then"),
        CampKind::Wild => {}
    }
    if c.rare {
        what.push("has a rare");
    }
    if c.under {
        what.push("underground");
    }
    if c.route.len() > 1 {
        what.push("patrols");
    }
    if !what.is_empty() {
        lines.push(what.join(" · "));
    }
    lines.push(format!("{} at {:.0}, {:.0}", c.id, c.at[0], c.at[1]));
    lines
}

fn kind(on: bool) -> ButtonKind {
    if on {
        ButtonKind::Primary
    } else {
        ButtonKind::Normal
    }
}

fn tooltip(ui: &SkinUi, id: impl std::hash::Hash, at: Pos2, title: &str, lines: &[(&str, &str)]) {
    let tip = Tooltip {
        title,
        title_color: None,
        lines,
        width: 280.0,
    };
    ui.tooltip(id, at, &tip);
}

/// A hex ink with its alpha, as the skin reads colours.
fn colour(rgb: [u8; 3], alpha: f32) -> String {
    format!("#{:02x}{:02x}{:02x}@{alpha:.2}", rgb[0], rgb[1], rgb[2])
}

fn set_texture(
    ctx: &egui::Context,
    slot: &mut Option<egui::TextureHandle>,
    name: &str,
    img: Option<egui::ColorImage>,
    opts: egui::TextureOptions,
) {
    match (img, slot.as_mut()) {
        (None, _) => *slot = None,
        (Some(img), Some(tex)) => tex.set(img, opts),
        (Some(img), None) => *slot = Some(ctx.load_texture(name, img, opts)),
    }
}

/// A design point back to the map (the inverse of `to_ui`, which is a
/// translation and a uniform scale).
fn to_map(p: Pos2, mpu: f32, to_ui: &dyn Fn([f32; 2]) -> Pos2) -> [f32; 2] {
    let o = to_ui([0.0, 0.0]);
    [(p.x - o.x) * mpu, (p.y - o.y) * mpu]
}

/// Ink lines clipped to the page (the skin's strokes are not clipped).
struct Pen<'a, 'b> {
    ui: &'a SkinUi<'b>,
    book: &'a Book,
    clip: Rect,
}

impl Pen<'_, '_> {
    fn line(&self, a: Pos2, b: Pos2, width: f32, ink: &str, dash: Option<(f32, f32)>) {
        if let Some((a, b)) = clip_segment(a, b, self.clip) {
            self.ui
                .ink_stroke(self.book, &[a, b], width, ink, dash, 0.0, 0.0);
        }
    }

    fn polyline(&self, pts: &[Pos2], width: f32, ink: &str, dash: Option<(f32, f32)>) {
        for w in pts.windows(2) {
            self.line(w[0], w[1], width, ink, dash);
        }
    }

    fn square(&self, p: Pos2, size: f32, ink: &str) {
        let h = size * 0.5;
        self.line(p - vec2(h, 0.0), p + vec2(h, 0.0), size, ink, None);
    }

    fn ring(&self, p: Pos2, r: f32, ink: &str) {
        let pts: Vec<Pos2> = (0..=16)
            .map(|k| {
                let a = k as f32 / 16.0 * std::f32::consts::TAU;
                p + vec2(a.cos(), a.sin()) * r
            })
            .collect();
        self.polyline(&pts, 1.5, ink, None);
    }
}

/// The part of a segment inside a rectangle (Liang-Barsky).
pub fn clip_segment(a: Pos2, b: Pos2, r: Rect) -> Option<(Pos2, Pos2)> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (p, q) in [
        (-d.x, a.x - r.min.x),
        (d.x, r.max.x - a.x),
        (-d.y, a.y - r.min.y),
        (d.y, r.max.y - a.y),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    (t0 <= t1).then(|| (a + d * t0, a + d * t1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_are_clipped_to_the_page() {
        let r = Rect::from_min_max(pos2(0.0, 0.0), pos2(10.0, 10.0));
        let (a, b) = clip_segment(pos2(-5.0, 5.0), pos2(15.0, 5.0), r).unwrap();
        assert_eq!((a, b), (pos2(0.0, 5.0), pos2(10.0, 5.0)));
        assert!(clip_segment(pos2(-5.0, -5.0), pos2(-1.0, 20.0), r).is_none());
        let inside = (pos2(2.0, 2.0), pos2(3.0, 4.0));
        assert_eq!(clip_segment(inside.0, inside.1, r), Some(inside));
        assert_eq!(colour([255, 0, 16], 0.5), "#ff0010@0.50");
    }

    #[test]
    fn the_reading_names_what_lies_there() {
        let mut c = gm::Sample {
            level: 12,
            cliff: 200,
            ..Default::default()
        };
        c.flags = gm::ROAD;
        assert_eq!(describe(&c), "Mob level 12 · road · cliff");
        c.flags = gm::WAY | gm::ROCK;
        assert_eq!(describe(&c), "Mob level 12 · natural way · cliff");
        c.flags = gm::ROCK;
        c.cliff = 0;
        assert_eq!(describe(&c), "Mob level 12 · rock overhead");
    }
}
