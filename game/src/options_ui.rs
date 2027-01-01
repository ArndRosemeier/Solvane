//! The Settings screen on the moon-glass skin: six pages (Display,
//! Graphics, Sound, Voice, Controls, Interface) on one glass panel. It edits an
//! [`Options`] in place; the caller applies what changed and saves it when
//! the screen closes (see `options`). Opened from the game menu (Escape) and
//! from the title screen's Settings plate.

use crate::options::{Action, Options, LOOK_SPEED, QUALITIES, TARGETS};
use crate::voice_chat::VoiceChat;
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use engine::ui_skin::ButtonKind;

/// The pages, in order.
pub const PAGES: [&str; 6] = ["Display", "Graphics", "Sound", "Voice", "Controls", "Interface"];
mod voice;

const PANEL: (f32, f32) = (860.0, 740.0);

/// What the running game tells the screen, for its live lines.
#[derive(Clone, Copy, Debug, Default)]
pub struct Live {
    pub fps: f32,
    /// The render scale Engine draws at now (automatic quality adjusts it).
    pub drawn_scale: f32,
    /// The window in pixels.
    pub window: (u32, u32),
}

/// What happened on the screen this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiOut {
    Stay,
    /// A value changed: apply it.
    Changed,
    /// Done (or Escape): save and go back.
    Closed,
}

#[derive(Default)]
pub struct OptionsUi {
    pub open: bool,
    page: usize,
    /// Waiting for a key for this action.
    listening: Option<Action>,
}

/// What the 3D picture is drawn at now, and how fast.
fn drawn_now(live: &Live, target_fps: u32) -> String {
    let held = match target_fps {
        0 => "automatic off".to_string(),
        fps => format!("holding {fps}"),
    };
    format!(
        "Now: {:.0} % at {:.0} fps ({held})",
        live.drawn_scale * 100.0,
        live.fps
    )
}

/// The graphics page's switch for Engine's stored ground.
fn stored_ground(
    ui: &engine::ui_skin::SkinUi,
    graphics: &mut crate::options::Graphics,
    at: engine::egui::Pos2,
    width: f32,
) {
    ui.label(at, Align2::LEFT_TOP, "Stored ground", "caption");
    let mut on = usize::from(graphics.stored_ground);
    let bar = Rect::from_min_size(at + vec2(0.0, 22.0), vec2(width, 34.0));
    if ui.choice("opt_ground", bar, &["Off", "On"], &mut on) {
        graphics.stored_ground = on == 1;
    }
    for (i, line) in [
        "Faster: keeps the ground's look in video memory (225 MB).",
        "Switches itself off while that memory is short.",
    ]
    .iter()
    .enumerate()
    {
        let y = 62.0 + 18.0 * i as f32;
        ui.label(at + vec2(0.0, y), Align2::LEFT_TOP, line, "quiet");
    }
}

/// The Interface page.
fn interface(ui: &engine::ui_skin::SkinUi, i: &mut crate::options::Interface, left: f32, right: f32, top: f32, col_w: f32) {
    for (id, x, y, label, setting) in [
        ("opt_numbers", left, top, "Damage and healing numbers", &mut i.combat_numbers),
        ("opt_fps", left, top + 100., "Frame rate in the corner", &mut i.show_fps),
        ("opt_onboarding", right, top, "Onboarding tips", &mut i.onboarding_tips),
        ("opt_quest_signs", left, top + 200., "Overhead quest signs", &mut i.quest_signs),
        ("opt_locked_quests", right, top + 200., "Show locked quests", &mut i.locked_quests),
    ] {
        let mut v = usize::from(*setting);
        ui.label(pos2(x, y), Align2::LEFT_TOP, label, "caption");
        let bar = Rect::from_min_size(pos2(x, y + 22.0), vec2(col_w, 34.0));
        if ui.choice(id, bar, &["Off", "On"], &mut v) {
            *setting = v == 1;
        }
    }
    let note = |y: f32, text: &str| ui.label(pos2(right, y), Align2::LEFT_TOP, text, "quiet");
    note(top + 64., "Applies to all characters on this computer.");
    note(top + 86., "Open ? to read lessons at any time.");
}

impl OptionsUi {
    /// Whether this page is the one shown.
    fn on(&self, page: &str) -> bool {
        self.open && PAGES[self.page] == page
    }

    pub fn show(&mut self) {
        self.open = true;
        self.listening = None;
    }

    /// Opens a page by name (demos and shots).
    pub fn show_page(&mut self, name: &str) {
        self.show();
        if let Some(i) = PAGES.iter().position(|p| p.eq_ignore_ascii_case(name)) {
            self.page = i;
        }
    }

    /// Draws the screen and edits `o`. Call while `open`.
    pub fn frame(
        &mut self,
        frame: &Frame,
        skin: &UiSkin,
        now: f32,
        o: &mut Options,
        live: Live,
        voices: &mut VoiceChat,
    ) -> UiOut {
        if !self.open {
            return UiOut::Stay;
        }
        let before = o.clone();
        let ui = frame.ui.skin(skin, now).design_height(900.0);
        let s = ui.size();
        let panel = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.5), vec2(PANEL.0, PANEL.1));
        let key = crate::top_bar::key_name(o.controls.keys().get(crate::options::Action::Settings));
        let title = crate::top_bar::titled("Settings", &key);
        let win = ui.window(engine::ui_skin::Window::titled("options", panel, &title).modal());
        let left = panel.min.x + 44.0;
        let right = panel.min.x + PANEL.0 * 0.5 + 22.0;
        let col_w = PANEL.0 * 0.5 - 66.0;
        let top = panel.min.y + 150.0;
        let mut page = self.page;
        if ui.choice(
            "opt_pages",
            Rect::from_min_size(pos2(left, panel.min.y + 76.0), vec2(PANEL.0 - 88.0, 40.0)),
            &PAGES,
            &mut page,
        ) {
            self.page = page;
            self.listening = None;
        }
        // A labelled row of choices: caption above, the bar below (64 high).
        let row = |id: &str, x: f32, y: f32, label: &str, opts: &[&str], sel: &mut usize| {
            ui.label(pos2(x, y), Align2::LEFT_TOP, label, "caption");
            ui.choice(
                id,
                Rect::from_min_size(pos2(x, y + 22.0), vec2(col_w, 34.0)),
                opts,
                sel,
            )
        };
        let note = |x: f32, y: f32, text: &str| {
            ui.label(pos2(x, y), Align2::LEFT_TOP, text, "quiet");
        };
        let on_off = |b: bool| usize::from(b);
        let (ww, wh) = live.window;
        let px = |k: f32| {
            format!(
                "{} x {}",
                (ww as f32 * k).round() as u32,
                (wh as f32 * k).round() as u32
            )
        };
        match self.page {
            0 => {
                let d = &mut o.display;
                let mut v = on_off(d.full_screen());
                if row(
                    "opt_full",
                    left,
                    top,
                    "Window",
                    &["Windowed", "Full screen"],
                    &mut v,
                ) {
                    d.set_full_screen(v == 1);
                }
                note(left, top + 62.0, "Ctrl+Enter switches it in play, too.");
                let mut v = on_off(d.vsync);
                if row(
                    "opt_vsync",
                    left,
                    top + 100.0,
                    "Vertical sync",
                    &["Off", "On"],
                    &mut v,
                ) {
                    d.vsync = v == 1;
                }
                note(
                    left,
                    top + 162.0,
                    "On: no tearing; the frame rate stops at the screen's.",
                );
                ui.label(pos2(right, top), Align2::LEFT_TOP, "Now", "caption");
                let lines = [
                    format!("Window: {}", px(1.0)),
                    format!(
                        "3D picture: {} ({:.0} %)",
                        px(live.drawn_scale),
                        live.drawn_scale * 100.0
                    ),
                    format!("Frame rate: {:.0} fps", live.fps),
                ];
                for (i, l) in lines.iter().enumerate() {
                    ui.label(
                        pos2(right, top + 26.0 + i as f32 * 26.0),
                        Align2::LEFT_TOP,
                        l,
                        "body",
                    );
                }
                note(
                    right,
                    top + 120.0,
                    "Full screen uses the desktop's resolution;",
                );
                note(
                    right,
                    top + 140.0,
                    "the render scale (Graphics) sets the 3D's.",
                );
            }
            1 => {
                let g = &mut o.graphics;
                let mut q = QUALITIES.iter().position(|n| *n == g.quality).unwrap_or(2);
                if row(
                    "opt_quality",
                    left,
                    top,
                    "Quality",
                    &["Low", "Medium", "High", "Ultra"],
                    &mut q,
                ) {
                    g.quality = QUALITIES[q].to_string();
                }
                note(left, top + 62.0, "Shadows, light, detail and grass reach.");
                let mut v = on_off(g.taa);
                if row(
                    "opt_taa",
                    left,
                    top + 100.0,
                    "Anti-aliasing (TAA)",
                    &["Off", "On"],
                    &mut v,
                ) {
                    g.taa = v == 1;
                }
                note(
                    left,
                    top + 162.0,
                    "Off: no upscaling, edges and leaves shimmer.",
                );
                let mut k = g.render_scale;
                if ui.slider(
                    "opt_scale",
                    Rect::from_min_size(pos2(left, top + 210.0), vec2(col_w, 44.0)),
                    "Render scale",
                    &format!("{:.0} %  ({})", k * 100.0, px(k)),
                    &mut k,
                    0.5..=1.0,
                ) {
                    g.render_scale = (k * 20.0).round() / 20.0;
                }
                note(
                    left,
                    top + 262.0,
                    "The 3D picture's size; TAA brings it up to the window.",
                );
                let mut t = TARGETS.iter().position(|&f| f == g.target_fps).unwrap_or(0);
                if row(
                    "opt_target",
                    right,
                    top,
                    "Automatic quality: hold",
                    &["Off", "30", "60", "90", "120", "144"],
                    &mut t,
                ) {
                    g.target_fps = TARGETS[t];
                }
                note(
                    right,
                    top + 62.0,
                    "Adjusts render scale, texture resolution",
                );
                note(
                    right,
                    top + 80.0,
                    "and detail to hold your target frame rate.",
                );
                let mut m = g.min_render_scale;
                if ui.slider(
                    "opt_min_scale",
                    Rect::from_min_size(pos2(right, top + 110.0), vec2(col_w, 44.0)),
                    "Lowest render scale",
                    &format!("{:.0} %  ({})", m * 100.0, px(m)),
                    &mut m,
                    0.5..=1.0,
                ) {
                    g.min_render_scale = (m * 20.0).round() / 20.0;
                }
                let now_line = drawn_now(&live, g.target_fps);
                ui.label(
                    pos2(right, top + 190.0),
                    Align2::LEFT_TOP,
                    &now_line,
                    "body",
                );
                stored_ground(&ui, g, pos2(right, top + 226.0), col_w);
            }
            2 => {
                let s = &mut o.sound;
                let rows: [(&str, &str, &mut f32); 6] = [
                    ("opt_master", "Master", &mut s.master),
                    ("opt_soundtrack", "Music", &mut s.soundtrack),
                    ("opt_bard", "Bard songs", &mut s.bard),
                    (
                        "opt_effects",
                        "Effects (fights, steps, spells)",
                        &mut s.effects,
                    ),
                    (
                        "opt_ambience",
                        "Ambience (wind, birds, towns)",
                        &mut s.ambience,
                    ),
                    ("opt_ui", "Interface", &mut s.interface),
                ];
                for (i, (id, label, v)) in rows.into_iter().enumerate() {
                    let (x, y) = if i < 4 {
                        (left, top + i as f32 * 72.0)
                    } else {
                        (right, top + (i - 4) as f32 * 72.0)
                    };
                    let mut k = *v;
                    if ui.slider(
                        id,
                        Rect::from_min_size(pos2(x, y), vec2(col_w, 44.0)),
                        label,
                        &format!("{:.0} %", k * 100.0),
                        &mut k,
                        0.0..=1.0,
                    ) {
                        *v = (k * 100.0).round() / 100.0;
                    }
                }
                note(
                    left,
                    top + 300.0,
                    "Bard songs: your own and your friends' weaving.",
                );
            }
            3 => voice::page(&ui, o, voices, left, right, top, col_w),
            4 => self.controls(&ui, frame, o, left, right, top, col_w),
            _ => interface(&ui, &mut o.interface, left, right, top, col_w),
        }
        let by = panel.max.y - 72.0;
        let mut out = UiOut::Stay;
        if ui
            .button(
                "opt_defaults",
                Rect::from_min_size(pos2(left, by), vec2(230.0, 46.0)),
                "This page's defaults",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            let d = Options::default();
            match self.page {
                0 => o.display = d.display,
                1 => o.graphics = d.graphics,
                2 => o.sound = d.sound,
                3 => o.voice = d.voice,
                4 => o.controls = d.controls,
                _ => o.interface = d.interface,
            }
            self.listening = None;
        }
        let done = ui
            .button(
                "opt_done",
                Rect::from_min_size(pos2(panel.max.x - 44.0 - 200.0, by), vec2(200.0, 46.0)),
                "Done",
                ButtonKind::Primary,
                true,
            )
            .clicked;
        // Escape while a key is being bound only stops listening.
        if win.escaped && self.listening.is_some() {
            self.listening = None;
        } else if done || win.closed {
            self.open = false;
            self.listening = None;
            out = UiOut::Closed;
        }
        if out == UiOut::Stay && *o != before {
            out = UiOut::Changed;
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn controls(
        &mut self,
        ui: &engine::ui_skin::SkinUi,
        frame: &Frame,
        o: &mut Options,
        left: f32,
        right: f32,
        top: f32,
        col_w: f32,
    ) {
        let c = &mut o.controls;
        let mut k = c.look_speed;
        if ui.slider(
            "opt_look",
            Rect::from_min_size(pos2(left, top), vec2(col_w, 44.0)),
            "Mouse look speed",
            &format!("{:.0} %", k / 0.15 * 100.0),
            &mut k,
            LOOK_SPEED.0..=LOOK_SPEED.1,
        ) {
            c.look_speed = (k * 100.0).round() / 100.0;
        }
        let mut v = usize::from(c.invert_y);
        ui.label(
            pos2(right, top - 4.0),
            Align2::LEFT_TOP,
            "Invert mouse",
            "caption",
        );
        if ui.choice(
            "opt_invert",
            Rect::from_min_size(pos2(right, top + 18.0), vec2(col_w, 32.0)),
            &["Off", "On"],
            &mut v,
        ) {
            c.invert_y = v == 1;
        }
        // A key for the action we wait on: the first key pressed binds it.
        if let Some(a) = self.listening {
            if let Some(key) = frame.input.last_key_down() {
                c.bind(a, key);
                self.listening = None;
            }
        }
        let keys = c.keys();
        let all = Action::all();
        let per = all.len().div_ceil(2);
        let y0 = top + 66.0;
        // Rows close enough that every action and the two lines of fixed
        // keys stand above the page's buttons.
        let row = 406.8 / per as f32;
        for (i, a) in all.iter().enumerate() {
            let (x, y) = if i < per {
                (left, y0 + i as f32 * row)
            } else {
                (right, y0 + (i - per) as f32 * row)
            };
            let r = Rect::from_min_size(pos2(x, y), vec2(col_w, row - 2.0));
            let waiting = self.listening == Some(*a);
            let kind = if waiting {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            };
            if ui.button(("opt_key", i), r, "", kind, true).clicked {
                self.listening = if waiting { None } else { Some(*a) };
            }
            ui.label(
                pos2(r.min.x + 14.0, r.center().y),
                Align2::LEFT_CENTER,
                &a.label(),
                "body",
            );
            let key = if waiting {
                "press a key".to_string()
            } else {
                keys.get(*a).as_str().to_string()
            };
            ui.label(
                pos2(r.max.x - 14.0, r.center().y),
                Align2::RIGHT_CENTER,
                &key,
                "value",
            );
        }
        let fixed_y = y0 + per as f32 * row + 4.0;
        ui.label(
            pos2(left, fixed_y),
            Align2::LEFT_TOP,
            "Fixed: Escape menu / clear target, Ctrl+Enter full screen, Ctrl+Shift+F12 cheats, right mouse turns, left mouse looks round.",
            "quiet",
        );
        ui.label(
            pos2(left, fixed_y + 18.0),
            Align2::LEFT_TOP,
            "F10 screenshot, Shift+F10 screenshot without the HUD (saved in Pictures/Solvane).",
            "quiet",
        );
    }
}

/// The player's settings for the whole run: the values, where they are
/// kept and the screen. `main.rs` holds one and shares it between the title,
/// the front end and the world.
pub struct Prefs {
    pub opts: Options,
    /// `None` in a test run: nothing is kept.
    path: Option<std::path::PathBuf>,
    pub ui: OptionsUi,
    /// The last save failed: shown on the screen and in the corner until a
    /// save works.
    pub problem: Option<String>,
    /// The values as last applied to the world.
    applied: Option<Options>,
    /// The microphone and the friends' voices.
    pub voice: VoiceChat,
}

impl Prefs {
    /// Reads the settings (`path` from `options::path`). A file that cannot
    /// be read is an error that names it. A `silent` run never listens.
    pub fn load(path: Option<std::path::PathBuf>, silent: bool) -> Result<Prefs, String> {
        let opts = match &path {
            Some(p) => Options::load(p)?,
            // A test run (verify, a demo) keeps a window, whatever the
            // player's default.
            None => {
                let mut o = Options::default();
                o.display.set_full_screen(false);
                o
            }
        };
        Ok(Prefs {
            opts,
            path,
            ui: OptionsUi::default(),
            problem: None,
            applied: None,
            voice: VoiceChat::new(silent),
        })
    }

    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    /// The field guide changes this outside the settings screen.
    pub fn set_onboarding_tips(&mut self, enabled: bool) {
        self.opts.interface.onboarding_tips = enabled;
        self.save();
    }

    pub fn set_population(&mut self, population: solvane_areas::overland_cells::Population) {
        self.opts.population = population;
        self.save();
    }

    /// The XP multiplier of worlds hosted here; the next world entered has it.
    pub fn set_xp_rate(&mut self, rate: solvane_rules::XpRate) {
        self.opts.xp_rate = rate;
        self.save();
    }

    pub fn set_map_peril(&mut self, enabled: bool) {
        self.opts.interface.map_peril = enabled;
        self.save();
    }

    fn save(&mut self) {
        if let Some(p) = &self.path {
            self.problem = self
                .opts
                .save(p)
                .err()
                .map(|e| format!("Settings not saved: {e}"));
        }
    }

    /// Every frame, before anything is drawn: display and graphics into the
    /// world where they changed, and Ctrl+Enter's full screen into the
    /// settings (kept at once). The microphone opens and closes here.
    pub fn keep_in_step(&mut self, world: &mut World) -> EngineResult<()> {
        if self.applied.is_some() && world.fullscreen() != self.opts.display.full_screen() {
            self.opts.display.set_full_screen(world.fullscreen());
            if let Some(a) = &mut self.applied {
                a.display.set_full_screen(world.fullscreen());
            }
            self.save();
        }
        self.apply(world)?;
        if !self.ui.on("Voice") {
            self.voice.end_try_out();
        }
        self.voice.keep(world, &self.opts.voice);
        Ok(())
    }

    fn apply(&mut self, world: &mut World) -> EngineResult<()> {
        if self.applied.as_ref() != Some(&self.opts) {
            self.opts.apply_view(world, self.applied.as_ref())?;
            self.applied = Some(self.opts.clone());
        }
        Ok(())
    }

    /// The screen, while open: edits, applies and keeps (on Done). Returns
    /// what happened.
    pub fn screen(
        &mut self,
        world: &mut World,
        frame: &Frame,
        skin: &UiSkin,
    ) -> EngineResult<UiOut> {
        if !self.ui.open {
            return Ok(UiOut::Stay);
        }
        let live = Live {
            fps: frame.fps,
            drawn_scale: world.render_scale(),
            window: (frame.width, frame.height),
        };
        let out = self.ui.frame(frame, skin, frame.time, &mut self.opts, live, &mut self.voice);
        if let Some(p) = &self.problem {
            let ui = frame.ui.skin(skin, frame.time).design_height(900.0);
            let s = ui.size();
            ui.label(
                pos2(s.x * 0.5, s.y * 0.5 + PANEL.1 * 0.5 + 14.0),
                Align2::CENTER_TOP,
                p,
                "body",
            );
        }
        if out != UiOut::Stay {
            self.apply(world)?;
        }
        if out == UiOut::Closed {
            self.save();
        }
        Ok(out)
    }

    /// The corner line (Interface: frame rate), and a failed save.
    pub fn overlay(&self, world: &World, frame: &Frame, skin: &UiSkin) {
        if !self.opts.interface.show_fps && self.problem.is_none() {
            return;
        }
        let ui = frame.ui.skin(skin, frame.time).design_height(900.0);
        let s = ui.size();
        let mut y = 8.0;
        if self.opts.interface.show_fps {
            ui.label(
                pos2(s.x - 12.0, y),
                Align2::RIGHT_TOP,
                &format!(
                    "{:.0} fps  {:.0} %",
                    frame.fps,
                    world.render_scale() * 100.0
                ),
                "quiet",
            );
            y += 20.0;
        }
        if let Some(p) = &self.problem {
            ui.label(pos2(s.x - 12.0, y), Align2::RIGHT_TOP, p, "quiet");
        }
    }
}
