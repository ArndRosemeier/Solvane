//! The front end (alpha M5): the character list, character creation and
//! the way into the world, on the moon-glass skin, around a 3D preview of
//! the character on a brass dais in a misty night showroom.
//!
//! Composition from the concept views (calibration/front_end/concept): the
//! character is the hero of every screen, portrait or full figure in the middle; panels
//! stand at the edges and never cover it. Creation: the people as a ring of
//! crests on the left with body, calling and deity under it; appearance on
//! the right as sliders with a value word, hair choices and colour swatches;
//! the name and Begin along the bottom.
//!
//! The rules decide what may be picked ([`Rules::classes_of`],
//! [`Rules::deities_of`], [`Rules::new_character`]); this screen only shows
//! them and answers with a [`CharacterSave`].

pub(crate) mod appearance;
mod persona;
use crate::character::{self, Base, Dice, PEOPLES};
use crate::outfit::{Wardrobe, Wear};
use crate::scrying::{Anchor, Chamber, Homelands};
use engine::egui::{pos2, vec2, Align2, Color32, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Glyph};
use serde::Deserialize;
use solvane_rules::save::{
    check_name, default_save_root, now_s, Body, CharacterSave, Listed, Look, NewCharacter, SaveDir,
};
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// Aged bronze with engraved rings and a band of glowing runes on top
/// (params[0].x: how bright the runes are).
const DAIS_WGSL: &str = r#"
fn rune_hash(n: f32) -> f32 {
    return fract(sin(n * 91.345) * 47453.21);
}
fn stroke(d: f32) -> f32 {
    return 1.0 - smoothstep(0.05, 0.09, abs(d));
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    o.metallic = 0.85;
    o.roughness = 0.42;
    let p = m.object_pos.xz;
    let r = length(p);
    let top = step(0.5, m.normal.y);
    // Engraved rings: darker grooves.
    let groove = max(stroke((r - 1.12) * 6.0), max(stroke((r - 1.5) * 6.0), stroke((r - 1.58) * 6.0)));
    o.color = vec4<f32>(base.color.rgb * (1.0 - 0.6 * groove * top), 1.0);
    // Runes between r 1.18 and 1.44, 40 of them round the ring.
    let n = 40.0;
    let a = atan2(p.y, p.x) / 6.2831853 + 0.5;
    let cell = floor(a * n);
    let u = fract(a * n) * 1.6 - 0.3;
    let v = (r - 1.18) / 0.26;
    let inside = step(0.0, v) * step(v, 1.0) * step(0.0, u) * step(u, 1.0);
    let h = rune_hash(cell);
    var g = stroke(u - 0.5);
    if (h > 0.25) { g = max(g, stroke(u - v)); }
    if (h > 0.5) { g = max(g, stroke(u + v - 1.0) * step(0.5, v)); }
    if (h > 0.7) { g = max(g, stroke(v - 0.5) * step(0.2, u) * step(u, 0.8)); }
    if (fract(h * 7.0) > 0.6) { g = max(g, stroke(v - 0.15)); }
    let ring = stroke((r - 1.15) * 9.0) * 0.5;
    let glow = (g * inside + ring) * top;
    let pulse = 0.85 + 0.15 * sin(m.time * 1.3 + cell * 0.7);
    o.emission = vec3<f32>(1.0, 0.42, 0.14) * glow * pulse * m.params[0].x;
    o.color = vec4<f32>(mix(o.color.rgb, vec3<f32>(0.6, 0.25, 0.08), glow * 0.5), 1.0);
    return o;
}
"#;

/// The world every character is made in (the alpha has one).
pub const WORLD: &str = "Veridia";

/// Where the title screen opens the front end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    List,
    Join,
    Create,
}

/// What the front end decided this frame.
pub enum FrontOut {
    Stay,
    /// Into the world with this character (already saved).
    Play(Box<CharacterSave>),
    /// Into a friend's world with this character: the invite code the host was given.
    Join(Box<CharacterSave>, String),
    Quit,
}

#[derive(Deserialize, Clone, Debug)]
struct PeopleLook {
    name: String,
    lore: String,
    hair_colours: Vec<String>,
    eye_colours: Vec<String>,
}

#[derive(Deserialize, Clone, Debug)]
struct ClassLook {
    role: String,
}

/// `data/looks/peoples.json`.
#[derive(Deserialize, Clone, Debug)]
struct PeoplesFile {
    peoples: BTreeMap<String, PeopleLook>,
    classes: BTreeMap<String, ClassLook>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    List,
    Create,
}

/// The same ordered control for new heroes and the pause menu.
pub fn difficulty_choice(
    ui: &SkinUi,
    rules: &Rules,
    centre: engine::egui::Pos2,
    current: solvane_rules::data::Challenge,
    locked: Option<&str>,
) -> solvane_rules::data::Challenge {
    use solvane_rules::data::Challenge;
    let mut mode = current;
    let mut hover = false;
    for (i, label, step) in [(0, "<", -1), (1, ">", 1)] {
        let next = current as i32 + step;
        let option = Challenge::ALL.get(next as usize);
        let hit = ui.button(
            ("difficulty", i),
            Rect::from_center_size(centre + vec2(step as f32 * 112., 0.), vec2(38., 38.)),
            label,
            ButtonKind::Normal,
            locked.is_none() && option.is_some(),
        );
        hover |= hit.hovered;
        if hit.clicked {
            if let Some(selected) = option {
                mode = *selected;
            }
        }
    }
    let name = match mode {
        Challenge::Story => "Story",
        Challenge::Normal => "Normal",
        Challenge::Veteran => "Veteran",
        Challenge::Hard => "Hard",
        Challenge::Legend => "Legend",
    };
    ui.label(
        centre,
        Align2::CENTER_CENTER,
        &format!("Difficulty  ·  {name}"),
        "value",
    );
    let d = &rules.combat.difficulty[mode.key()];
    let summary = format!(
        "Foe damage {:.0}%   ·   Recovery {:.0}%",
        d.mob.damage * 100.,
        d.recovery * 100.
    );
    ui.label(
        centre + vec2(0., 29.),
        Align2::CENTER_CENTER,
        locked.unwrap_or(&summary),
        "caption",
    );
    if hover {
        let stats = format!("Enemy health {:.0}% of Normal", d.mob.hp * 100.);
        ui.tooltip(
            "difficulty_tip",
            centre + vec2(140., -100.),
            &engine::ui_skin::Tooltip {
                title: name,
                title_color: None,
                lines: &[(&stats, "body"), (locked.unwrap_or(&d.description), "quiet")],
                width: 270.,
            },
        );
    }
    mode
}

/// What the creation screen holds while the player chooses.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    difficulty: solvane_rules::data::Challenge,
    people: String,
    body: usize,
    class: String,
    deity: Option<String>,
    name: String,
    look: Look,
    hair_colour: usize,
}

/// The thread returns the reusable dressed body and the current variation.
struct Fitting {
    key: String,
    body: String,
    result: engine::parallel::Job<Result<(Arc<AnimatedModel>, Arc<AnimatedModel>), String>>,
}

/// The 3D preview: a dais, lamps, mist and the character.
#[derive(Default)]
struct Showroom {
    ground: Vec<EntityId>,
    lamps: Vec<engine::lamps::LampId>,
    fog: Vec<engine::local_fog::LocalFogId>,
    figure: Option<EntityId>,
    face: crate::face::Face,
    /// What the figure wears now (people, body, hair, beard, colour, tone), to rebuild on change.
    dressed: Option<String>,
    dressed_at: f32,
    base: Option<Base>,
    scale: f32,
    /// The figure's height in metres (for the camera).
    height: f32,
    yaw: f32,
    /// Loaded bases dressed in the base outfit, by "people-body".
    cache: BTreeMap<String, Arc<AnimatedModel>>,
    /// One worker at most, even when a slider or colour changes rapidly.
    fitting: Option<Fitting>,
    framing: Option<(f32, f32)>,
    /// The scrying chamber round the dais, and where it stands.
    chamber: Option<Chamber>,
    anchor: Anchor,
    /// The camera glides in from the title's: from (eye, target) since when.
    glide: Option<(Vec3, Vec3, f32, f32)>,
    /// Frames in a row with every material compiled (the room shows at 2).
    ready_frames: u32,
}

/// A base loaded, its skin given the skin look, dressed in `outfit` (the
/// people's own garments, fitted by Actors; Engine keeps them over the skin).
fn dressed_base(base: &Base, outfit: &[String]) -> EngineResult<AnimatedModel> {
    let mut m = base.model()?;
    if outfit.is_empty() {
        let count = m.meshes.len();
        crate::physique::preview(&mut m, count)?;
        return Ok(m);
    }
    let wear: Vec<Wear> = outfit
        .iter()
        .map(|id| Wear {
            id: id.clone(),
            colour: None,
        })
        .collect();
    let first = m.meshes.len();
    let mut model = Wardrobe::new(&base.garments(), Arc::new(m)).dress(&wear)?;
    crate::physique::preview(&mut model, first)?;
    Ok(model)
}

/// Seconds of the glide from the title's camera to the dais.
const GLIDE_S: f32 = 2.6;
/// The camera's distance from the figure (the lens widens for tall ones).
const CAM_D: f32 = 4.6;
const PERSONA_ZOOM: f32 = 1.055;

/// Everything but the skin (so the skin can be borrowed while this changes).
struct State {
    rules: &'static Rules,
    game: String,
    saves: SaveDir,
    list: Vec<Listed>,
    screen: Screen,
    picked: usize,
    zoom: f32,
    section: usize,
    previous: Option<Look>,
    face_page: usize,
    draft: Draft,
    looks: PeoplesFile,
    /// Garments the figure wears on the dais (the game's base outfit).
    base_outfit: Vec<String>,
    /// Every people's two base bodies, loaded at start (a missing one stops the game).
    bases: BTreeMap<String, Base>,
    homelands: Homelands,
    show: Showroom,
    note: Option<(String, f32)>,
    /// Why the last game ended (a co-op session closed, a join failed), shown on the list
    /// until another character is played.
    notice: Option<String>,
    /// The "Join a friend" row is open, with the code typed so far.
    joining: Option<String>,
    confirm_delete: bool,
    dice: Dice,
    /// A scripted front end for verify runs: (seconds, what to do).
    script: Vec<(f32, Step)>,
    still: bool,
    pending_expression: Option<crate::face::Expression>,
    out: Option<FrontOut>,
    /// The class overview window (its button is under the calling).
    overview: crate::class_overview::ClassOverview,
}

/// One step of the verify script.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    NewCharacter,
    People(String),
    Preview(String, Option<[f32; 5]>),
    Persona(String, solvane_rules::save::Disposition, Option<crate::face::Expression>),
    Body(Body),
    Class(String),
    Name(String),
    RandomFace,
    /// Opens the class overview at a level, with an ability picked and,
    /// when `true`, its pet's window over it.
    Overview(u32, Option<String>, bool),
    Begin,
}

impl Step {
    /// A named portrait or a full-figure preset for the front demo.
    pub fn preview(input: &str) -> EngineResult<Self> {
        let (people, preset) = input
            .trim()
            .split_once(':')
            .map_or((input.trim(), None), |(p, b)| (p, Some(b)));
        if !PEOPLES.contains(&people) {
            return Err(EngineError::InvalidValue(format!(
                "unknown preview people {people}"
            )));
        }
        if let Some((mood, gesture)) = preset.and_then(persona::parse) {
            return Ok(Self::Persona(people.into(), mood, gesture));
        }
        let values = preset
            .map(|b| {
                crate::physique::PRESETS
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(b))
                    .map(|(_, v)| *v)
                    .ok_or_else(|| EngineError::InvalidValue(format!("unknown preview build {b}")))
            })
            .transpose()?;
        Ok(Self::Preview(people.into(), values))
    }
}

pub struct Front {
    skin: UiSkin,
    st: State,
}

/// A groom id as words: "Hair_S_UpdoBraids" -> "Updo braids".
fn groom_name(id: &str) -> String {
    // The exported short and long beards can share the same style name.
    match id {
        "Beard_L_Full" => return "Long full".into(),
        "Beard_S_Full" => return "Short full".into(),
        "Beard_M_Curly" => return "Curly".into(),
        "Beard_S_Curly" => return "Short curls".into(),
        "Hair_S_SideSweptFringe" => return "Side fringe".into(),
        _ => {}
    }
    let last = id.rsplit('_').next().unwrap_or(id);
    let mut out = String::new();
    for (i, ch) in last.chars().enumerate() {
        if i > 0 && ch.is_uppercase() {
            out.push(' ');
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn title_case(id: &str) -> String {
    let mut s = id.replace(['_', '.'], " ");
    if let Some(f) = s.get(0..1) {
        let up = f.to_uppercase();
        s.replace_range(0..1, &up);
    }
    s
}

/// Hair colours to offer: the base's own palette (tints made for its
/// texture), else the people's colours from `peoples.json`.
fn hair_colours(base: &Base, people: Option<&PeopleLook>) -> Vec<String> {
    let own = base.palette("hair");
    if !own.is_empty() {
        return own;
    }
    people.map(|p| p.hair_colours.clone()).unwrap_or_default()
}

fn hex(c: &str) -> Color32 {
    let v = |i: usize| u8::from_str_radix(c.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128);
    if c.len() >= 7 {
        Color32::from_rgb(v(1), v(3), v(5))
    } else {
        Color32::GRAY
    }
}

impl Front {
    /// The front end with the saves in `SOLVANE_SAVES` (or the user's data folder).
    pub fn new(root: &Path, rules: &'static Rules, game: &str) -> EngineResult<Front> {
        let bad = |e: String| EngineError::InvalidValue(e);
        let skin = UiSkin::load(root.join("ui/skin.json"))?;
        let text = std::fs::read_to_string(root.join("../data/looks/peoples.json"))
            .map_err(|e| bad(format!("data/looks/peoples.json: {e}")))?;
        let looks: PeoplesFile = serde_json::from_str(&text)
            .map_err(|e| bad(format!("data/looks/peoples.json: {e}")))?;
        let saves = SaveDir::new(default_save_root(), rules);
        let list = saves.characters(game);
        let screen = if list.is_empty() {
            Screen::Create
        } else {
            Screen::List
        };
        let mut st = State {
            rules,
            game: game.into(),
            saves,
            list,
            screen,
            picked: 0,
            zoom: 1.0,
            section: 0,
            previous: None,
            face_page: 0,
            draft: Draft {
                difficulty: Default::default(),
                people: String::new(),
                body: 0,
                class: String::new(),
                deity: None,
                name: String::new(),
                look: Look {
                    body: Body::F,
                    height_m: 1.7,
                    face_seed: 1,
                    persona: Default::default(),
                    face: BTreeMap::new(),
                    skin_tone: 0.0,
                    hair: String::new(),
                    beard: String::new(),
                    hair_colour: "#3b2618".into(),
                    eye_colour: String::new(),
                    skin_colour: String::new(),
                },
                hair_colour: 1,
            },
            looks,
            base_outfit: crate::items_look::ItemLooks::load(root.join("../data/looks/items.json"))
                .map_err(bad)?
                .armour
                .base_outfit.clone(),
            bases: Base::all(root)?,
            homelands: Homelands::load(root, &PEOPLES)?,
            show: Showroom::default(),
            note: None,
            notice: std::env::var("SOLVANE_NOTICE")
                .ok()
                .filter(|n| !n.is_empty()),
            joining: None,
            confirm_delete: false,
            dice: Dice(now_s()),
            script: vec![],
            still: false,
            pending_expression: None,
            out: None,
            overview: crate::class_overview::ClassOverview::new(&root.join("ui")),
        };
        st.set_people("human", Body::F);
        Ok(Front { skin, st })
    }

    /// Whether any character is saved (the title screen offers Continue).
    pub fn has_characters(&self) -> bool {
        self.st.list.iter().any(|l| l.save.is_ok())
    }

    /// The newest character that loads (the title screen's Continue).
    pub fn newest(&self) -> Option<CharacterSave> {
        self.st
            .list
            .iter()
            .find_map(|l| l.save.as_ref().ok().cloned())
    }

    /// Opened from the title screen: the list, the list with "Join a
    /// friend" open, or creation (always creation when nobody is saved).
    pub fn open(&mut self, at: Open) {
        self.st.joining = None;
        self.st.picked = 0;
        self.st.screen = if self.st.list.is_empty() {
            Screen::Create
        } else {
            match at {
                Open::List => Screen::List,
                Open::Join => {
                    self.st.joining = Some(String::new());
                    Screen::List
                }
                Open::Create => Screen::Create,
            }
        };
        if self.st.screen == Screen::Create {
            self.st.draft.name.clear();
            self.st.random_face();
        }
    }

    /// The chamber stands in the title room's alcove (the room turned by
    /// `turn` degrees, [`crate::title::Title::room_turn`]).
    pub fn set_room(&mut self, turn: f32) {
        self.st.show.anchor = Anchor::in_room(turn);
    }

    /// Builds the chamber and dresses the figure ahead of time (while the
    /// title shows), so its materials compile and the figure loads before
    /// the camera turns to them.
    pub fn prepare(&mut self, world: &mut World, now: f32) -> EngineResult<()> {
        let st = &mut self.st;
        if st.show.chamber.is_none() {
            st.build_room(world, now)?;
        }
        let look = st.shown_look();
        st.figure(world, now, look.as_ref())
    }

    /// The camera glides over from where it is now (the title's).
    pub fn glide_from(&mut self, world: &World, now: f32) {
        let c = world.camera();
        self.st.show.glide = Some((c.eye(), c.target(), now, c.fov_y_degrees()));
        // The title held its view until every material (the chamber's too)
        // had compiled.
        self.st.show.ready_frames = 2;
    }

    /// Where the saves are.
    pub fn save_dir(&self) -> &SaveDir {
        &self.st.saves
    }

    /// A scripted front end (verify runs): at each time, one step.
    pub fn script(&mut self, steps: Vec<(f32, Step)>, seed: u64) {
        self.st.script = steps;
        self.st.dice = Dice(seed);
        self.st.set_people("human", Body::F);
    }

    /// The front end's scene goes; the world is the game's again.
    pub fn leave(&mut self, world: &mut World) {
        let s = &mut self.st.show;
        for e in s.ground.drain(..).chain(s.figure.take()) {
            world.despawn(e);
        }
        if let Some(mut c) = s.chamber.take() {
            c.leave(world);
        }
        for l in s.lamps.drain(..) {
            world.remove_lamp(l);
        }
        for f in s.fog.drain(..) {
            world.local_fog_mut().remove(f);
        }
        s.dressed = None;
        s.fitting = None;
        s.framing = None;
    }

    /// "Entering the world": the loading screen goes up (on its own
    /// thread) and stays until the world shows.
    /// The menu skin (lettering, pictures).
    pub fn skin(&self) -> &UiSkin {
        &self.skin
    }

    pub fn show_loading(&self, world: &mut World, text: &str) {
        world.show_loading(crate::loading::screen(&self.skin, text));
    }

    /// The line shown on the front end (why the player is back: a co-op
    /// session that ended), or none.
    pub fn set_notice(&mut self, notice: Option<String>) {
        self.st.notice = notice;
    }

    /// Back from the world (Save and quit to menu): the list again, newest first.
    pub fn back(&mut self) {
        self.st.list = self.st.saves.characters(&self.st.game);
        self.st.screen = Screen::List;
        self.st.picked = 0;
        self.st.out = None;
    }

    pub fn frame(&mut self, world: &mut World, frame: &Frame) -> EngineResult<FrontOut> {
        let st = &mut self.st;
        if st.show.chamber.is_none() {
            st.build_room(world, frame.time)?;
        }
        // Black until every material has compiled (they compile on worker
        // threads; a thing wearing one is not drawn until then), so the room
        // shows whole. Coming from the title it already has.
        if st.show.ready_frames < 2 {
            st.show.ready_frames = if world.materials_ready() {
                st.show.ready_frames + 1
            } else {
                0
            };
            let ctx = frame.ui.ctx();
            ctx.layer_painter(engine::egui::LayerId::new(
                engine::egui::Order::Foreground,
                engine::egui::Id::new("front_black"),
            ))
            .rect_filled(ctx.screen_rect(), 0.0, Color32::BLACK);
            if st.show.ready_frames < 2 {
                return Ok(FrontOut::Stay);
            }
        }
        st.run_script(frame.time);
        // The figure: the look being made, or the picked save's.
        let look = st.shown_look();
        st.figure(world, frame.time, look.as_ref())?;
        if let Some(c) = st.show.chamber.as_mut() {
            c.frame(world, frame.time, look.as_ref().map(|l| l.0.as_str()))?;
        }
        // Drag in the middle turns the figure.
        let over_ui = frame.ui.pointer_over_ui() || frame.ui.ctx().is_pointer_over_area();
        if frame.input.mouse_down(MouseButton::Left) && !over_ui {
            st.show.yaw += frame.input.look_delta(0.35).0;
        }
        if st.screen == Screen::Create && !st.overview.is_open() {
            let scroll = frame.ui.ctx().input(|i| {
                let middle = i.pointer.hover_pos().is_some_and(|p| {
                    (p.x - i.screen_rect().center().x).abs() < i.screen_rect().width() * 0.22
                });
                if middle {
                    i.smooth_scroll_delta.y
                } else {
                    0.0
                }
            });
            st.zoom = (st.zoom + scroll * 0.0035).clamp(0.0, 1.10);
        }
        let zoom = if st.screen == Screen::Create {
            st.zoom
        } else {
            0.0
        };
        let glide = st.show.camera(world, frame.time, zoom);
        if let Some(f) = st.show.figure {
            use crate::face::Activity;
            let editing = st.screen == Screen::Create;
            if !editing || st.section != 2 || st.overview.is_open() {
                st.show.face.cancel();
            } else if glide > 0.8 && st.show.fitting.is_none() {
                if let Some(gesture) = st.pending_expression.take() {
                    st.show.face.input(None, Some(gesture));
                }
            }
            let activity = if editing && (st.section == 0 || st.still) {
                Activity::Still
            } else if editing && glide >= 1.0 && zoom > 0.7 && st.show.yaw.to_radians().cos() > 0.88 {
                Activity::Portrait
            } else {
                Activity::Idle
            };
            let persona = look.as_ref().map(|(_, l)| l.persona).unwrap_or_default();
            st.show.face.update(world, f, frame.dt, persona, activity)?;
        }
        let esc = frame.ui.escape_for_game();
        if esc && st.screen == Screen::Create && !st.list.is_empty() {
            st.screen = Screen::List;
        }
        // The panels come in as the glide settles.
        if glide > 0.8 {
            let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
            // Reserve room between the panels for the name and navigation
            // even in a 4:3 window or split-screen desktop.
            let ui = if st.screen == Screen::Create && ui.size().x < 1380.0 {
                ui.design_fit(1380.0, 900.0)
            } else {
                ui
            };
            ui.vignette(0.9);
            match st.screen {
                Screen::List => {
                    st.overview.close();
                    st.list_screen(&ui, frame.time);
                }
                Screen::Create => {
                    st.create_screen(&ui, frame.time);
                    // Modal: drawn over the screen it belongs to.
                    st.overview.draw(&ui, st.rules);
                }
            }
            if let Some((text, at)) = &st.note {
                let age = frame.time - at;
                if age < 4.0 {
                    ui.toast(pos2(ui.size().x * 0.5, 120.0), text, age);
                }
            }
            let w = ui.size().x;
            ui.label(
                pos2(w - 16.0, 884.0),
                Align2::RIGHT_BOTTOM,
                &format!("Solvane {}", st.game),
                "quiet",
            );
        }
        world.report(
            "front_screen",
            if st.screen == Screen::List {
                "list"
            } else {
                "create"
            },
        );
        world.report("front_characters", st.list.len());
        world.report("front_overview", st.overview.is_open());
        world.report("front_overview_pet", st.overview.pet_open());
        Ok(st.out.take().unwrap_or(FrontOut::Stay))
    }
}

impl State {
    fn say(&mut self, text: impl Into<String>, now: f32) {
        self.note = Some((text.into(), now));
    }

    fn run_script(&mut self, now: f32) {
        while self.script.first().is_some_and(|(t, _)| *t <= now) {
            let (_, step) = self.script.remove(0);
            match step {
                Step::NewCharacter => self.screen = Screen::Create,
                Step::Persona(p, mood, gesture) => {
                    if self.draft.people != p {
                        self.set_people(&p, self.draft.look.body);
                    }
                    self.draft.look.persona.disposition = mood;
                    self.section = 2;
                    self.zoom = PERSONA_ZOOM;
                    self.pending_expression = gesture;
                }
                Step::Preview(p, build) => {
                    self.set_people(&p, self.draft.look.body);
                    self.section = usize::from(build.is_some());
                    self.zoom = if build.is_some() { 0.0 } else { 1.0 };
                    crate::physique::set(&mut self.draft.look, build.unwrap_or_default());
                }
                Step::People(p) => {
                    let b = self.draft.look.body;
                    self.set_people(&p, b);
                }
                Step::Body(b) => {
                    let p = self.draft.people.clone();
                    self.set_people(&p, b);
                }
                Step::Class(c) => self.set_class(&c),
                Step::Name(n) => self.draft.name = n,
                Step::RandomFace => self.random_face(),
                Step::Overview(level, ability, pet) => {
                    self.overview
                        .open(self.rules, &self.draft.class, &self.draft.people, self.draft.difficulty);
                    self.overview.set_level(level);
                    if let Some(a) = ability {
                        self.overview.pick(&a);
                    }
                    if pet {
                        self.overview.open_pet(self.rules);
                    }
                }
                Step::Begin => self.begin(now),
            }
        }
    }

    fn base(&self, people: &str, body: Body) -> Base {
        // Front::new loaded all of them, and people come from PEOPLES.
        self.bases[&format!("{people}-{}", body.id())].clone()
    }

    /// A new people (or body): height in the middle of its range (women 7 %
    /// shorter), its default hair, a calling it may take, a random face.
    fn set_people(&mut self, people: &str, body: Body) {
        let Some(r) = self.rules.character.races.get(people) else {
            return;
        };
        let [lo, hi] = r.height_m;
        let mid = (lo + hi) * 0.5;
        let base = self.base(people, body);
        self.face_page = 0;
        self.previous = None;
        let d = &mut self.draft;
        d.people = people.into();
        d.body = if body == Body::F { 0 } else { 1 };
        d.look.body = body;
        d.look.height_m = if body == Body::F {
            (mid * 0.965).max(lo)
        } else {
            (mid * 1.02).min(hi)
        };
        d.look.hair = base
            .portrait
            .hair
            .get(body.id())
            .filter(|id| base.pieces("hair").any(|piece| &piece.id == *id))
            .or_else(|| base.look.default.get("hair"))
            .cloned()
            .unwrap_or_default();
        d.look.beard = base.look.default.get("beard").cloned().unwrap_or_default();
        if let Some(p) = self.looks.peoples.get(people) {
            d.look.eye_colour = p.eye_colours.first().cloned().unwrap_or_default();
        }
        let hairs = hair_colours(&base, self.looks.peoples.get(people));
        d.hair_colour = d.hair_colour.min(hairs.len().saturating_sub(1));
        d.look.hair_colour = hairs.get(d.hair_colour).cloned().unwrap_or_default();
        // The native colour can be anywhere in the palette, or unique to this body.
        d.look.skin_colour = base.look.colours.get("skin").cloned().unwrap_or_default();
        d.look.skin_tone = 0.0;
        let classes = self
            .rules
            .classes_of(people)
            .map(|c| c.to_vec())
            .unwrap_or_default();
        if !classes.contains(&self.draft.class) {
            let c = classes.first().cloned().unwrap_or_default();
            self.set_class(&c);
        } else {
            let c = self.draft.class.clone();
            self.set_class(&c);
        }
        self.random_face();
    }

    fn set_class(&mut self, class: &str) {
        self.draft.class = class.into();
        let ds = self
            .rules
            .deities_of(&self.draft.people, class)
            .unwrap_or_default();
        if !ds.contains(&self.draft.deity) {
            // A deity rather than none, when the class may have one.
            self.draft.deity = ds.iter().find(|d| d.is_some()).cloned().flatten();
            if !ds.contains(&self.draft.deity) {
                self.draft.deity = ds.first().cloned().flatten();
            }
        }
    }

    fn random_face(&mut self) {
        let base = self.base(&self.draft.people, self.draft.look.body);
        self.draft.look.face_seed = self.dice.roll();
        let mut d = Dice(self.draft.look.face_seed);
        let shape = crate::physique::weights(&self.draft.look);
        self.draft.look.face = character::random_face(&base, &mut d);
        crate::physique::set(&mut self.draft.look, shape);
    }

    fn begin(&mut self, now: f32) {
        if let Err(e) = check_name(self.draft.name.trim()) {
            self.say(e.0, now);
            return;
        }
        let name = self.draft.name.trim().to_string();
        if self.saves.taken(&name) {
            self.say(format!("There is already a character called {name}."), now);
            return;
        }
        let n = NewCharacter {
            name,
            people: self.draft.people.clone(),
            class: self.draft.class.clone(),
            deity: self.draft.deity.clone(),
            look: self.draft.look.clone(),
            world: WORLD.into(),
            seed: self.draft.look.face_seed ^ 0x5eed,
        };
        let made = self
            .rules
            .new_character(&n, &self.game, now_s())
            .and_then(|mut c| {
                c.difficulty = self.draft.difficulty;
                self.saves.save_character(&c).map(|_| c)
            });
        match made {
            Ok(c) => self.out = Some(FrontOut::Play(Box::new(c))),
            Err(e) => self.say(e.0, now),
        }
    }

    // ------------------------------------------------------------- the room

    fn build_room(&mut self, world: &mut World, now: f32) -> EngineResult<()> {
        // The scrying chamber (calibration/front_end/concept/b_mirror.webp):
        // the dark bronze dais with its ring of runes before a great
        // moon-glass mirror showing the chosen people's homeland, in an
        // alcove of the title's observatory (its sky, grade and lens stay).
        let a = self.show.anchor;
        let bronze = world.add_material(
            CustomMaterial::new("front_dais", crate::title::lit(DAIS_WGSL))
                .param(0, [1.3, 0.0, 0.0, 0.0]),
        )?;
        let dais = world.spawn(Shape::cylinder(
            (0.0, 0.0, 0.0),
            (0.0, 1.0, 0.0),
            1.7,
            0.12,
            96,
            rgb(48, 35, 24),
        )?);
        world.set_place(dais, a.place(Vec3::new(0.0, 0.06, 0.0), 0.0))?;
        world.set_custom_material(dais, bronze)?;
        self.show.ground = vec![dais];
        self.show.chamber = Some(Chamber::build(world, a, &self.homelands, now)?);
        Ok(())
    }

    /// The figure's look: the one being made, or the picked save's.
    fn shown_look(&self) -> Option<(String, Look)> {
        match self.screen {
            Screen::Create => Some((self.draft.people.clone(), self.draft.look.clone())),
            Screen::List => self
                .list
                .get(self.picked)
                .and_then(|l| l.save.as_ref().ok())
                .map(|s| (s.people.clone(), s.look.clone())),
        }
    }

    /// The figure on the dais: rebuilt when its people, hair or colours
    /// change (at most every 0.12 s while a slider moves); face sliders and
    /// height change it live.
    fn figure(
        &mut self,
        world: &mut World,
        now: f32,
        look: Option<&(String, Look)>,
    ) -> EngineResult<()> {
        let Some((people, look)) = look else {
            if let Some(f) = self.show.figure.take() {
                world.despawn(f);
                self.show.dressed = None;
            }
            return Ok(());
        };
        let key = format!(
            "{people}-{}|{}|{}|{}|{}|{}|{}|{:.2}",
            look.body.id(),
            look.eye_colour,
            look.face_seed,
            look.hair,
            look.beard,
            look.hair_colour,
            look.skin_colour,
            look.skin_tone
        );
        let changed = self.show.dressed.as_deref() != Some(key.as_str());
        if changed && (self.show.figure.is_none() || now - self.show.dressed_at > 0.12) {
            let base = self.base(people, look.body);
            let ck = format!("{people}-{}", look.body.id());
            if self.show.fitting.is_none() {
                let cached = self.show.cache.get(&ck).cloned();
                let (b, outfit, choice) = (base.clone(), self.base_outfit.clone(), look.clone());
                let result = engine::parallel::Job::start("front-dress", move || {
                    let fit = || -> EngineResult<_> {
                        let body = match cached {
                            Some(m) => m,
                            None => Arc::new(dressed_base(&b, &outfit)?),
                        };
                        let mut model = (*body).clone();
                        character::dress(&mut model, &b, &choice)?;
                        crate::face::add_smirk(&mut model);
                        Ok((body, Arc::new(model)))
                    };
                    fit().map_err(|e| e.to_string())
                })?;
                self.show.fitting = Some(Fitting {
                    key: key.clone(),
                    body: ck.clone(),
                    result,
                });
            }
            let fitting = self.show.fitting.take().unwrap();
            let ready =
                if engine::env::verify_run() || engine::env::path("ENGINE_SCREENSHOT").is_some() {
                    fitting.result.wait()
                } else if let Some(done) = fitting.result.poll() {
                    done
                } else {
                    self.show.fitting = Some(fitting);
                    return Ok(());
                }
                .map_err(EngineError::InvalidValue)?;
            let (body, model) = ready.map_err(|e| {
                EngineError::InvalidValue(format!("dressing {} failed: {e}", fitting.body))
            })?;
            self.show.cache.insert(fitting.body, body);
            // Never show a stale look over newer choices.
            if fitting.key != key {
                return Ok(());
            }
            match self.show.figure {
                Some(f) if self.show.base.as_ref() == Some(&base) => {
                    world.set_animated_model(f, model)?
                }
                _ => {
                    if let Some(f) = self.show.figure.take() {
                        world.despawn(f);
                    }
                    let f = world.spawn_animated_shared(
                        model,
                        self.show.anchor.place(Vec3::new(0.0, 0.12, 0.0), 0.0),
                    )?;
                    world.play_animation(f, "idle")?;
                    self.show.figure = Some(f);
                    self.show.face = crate::face::Face::new(look.face_seed);
                }
            }
            self.show.base = Some(base);
            self.show.dressed = Some(key.clone());
            self.show.dressed_at = now;
        }
        // During rapid switching keep the previous figure intact until its
        // replacement is dressed, including its proportions and animation.
        if self.show.dressed.as_deref() != Some(key.as_str()) {
            return Ok(());
        }
        let (Some(f), Some(base)) = (self.show.figure, self.show.base.as_ref()) else {
            return Ok(());
        };
        self.show.scale = base.scale(look);
        self.show.height = look.height_m;
        world.set_place(
            f,
            self.show
                .anchor
                .place(Vec3::new(0.0, 0.12, 0.0), self.show.yaw)
                .with_scale(self.show.scale),
        )?;
        for (name, w) in crate::physique::KEYS
            .into_iter()
            .zip(crate::physique::weights(look))
        {
            world.set_morph_weight(f, name, w)?;
        }
        for (morph, w) in character::face_weights(base, look) {
            world.set_morph_weight(f, &morph, w)?;
        }
        Ok(())
    }
}

impl Showroom {
    /// Zoom from a full figure to an eye-level portrait, whatever
    /// its height: a fixed distance (the orrery stands behind it), the lens
    /// widening for tall figures. After the title it glides in from the
    /// title's camera, turning from the orrery to the dais. Returns how far
    /// the glide has come (1 when there is none).
    fn camera(&mut self, world: &mut World, now: f32, goal: f32) -> f32 {
        let h = if self.height > 0.5 { self.height } else { 1.8 };
        let (last, t) = self.framing.unwrap_or((goal, now));
        let z = goal + (last - goal) * (-10.0 * (now - t).max(0.0)).exp();
        self.framing = Some((z, now));
        // Keep the eye line just above centre, leaving room for tall grooms.
        // A fixed aim avoids tying camera motion to the idle animation.
        let target_y = 0.12 + h * (0.46 + 0.435 * z);
        let height = h * (1.44 - 1.04 * z);
        let fov = 2.0 * (height * 0.5 / (CAM_D - 0.12)).atan().to_degrees();
        let a = self.anchor;
        let eye = a.p(Vec3::new(0.0, target_y + h * 0.04, CAM_D));
        let target = a.p(Vec3::new(0.0, target_y, 0.0));
        let mut k = 1.0;
        let (eye, target, fov) = match self.glide {
            Some((e0, t0, since, f0)) => {
                k = ((now - since) / GLIDE_S).clamp(0.0, 1.0);
                if k >= 1.0 {
                    self.glide = None;
                }
                let e = crate::title::ease(k);
                // Back out of the orrery while turning round to the dais:
                // the direction turns through the side away from the orrery.
                let d0 = (t0 - e0).normalize_or_zero();
                let d1 = (target - eye).normalize_or_zero();
                let y0 = d0.x.atan2(d0.z);
                let mut y1 = d1.x.atan2(d1.z);
                while y1 - y0 > std::f32::consts::PI {
                    y1 -= std::f32::consts::TAU;
                }
                while y1 - y0 < -std::f32::consts::PI {
                    y1 += std::f32::consts::TAU;
                }
                let yaw = y0 + (y1 - y0) * e;
                let pitch = d0.y.asin() + (d1.y.asin() - d0.y.asin()) * e;
                let dir = Vec3::new(
                    yaw.sin() * pitch.cos(),
                    pitch.sin(),
                    yaw.cos() * pitch.cos(),
                );
                // A little lift in the middle of the move.
                let p = e0.lerp(eye, e) + Vec3::Y * 0.35 * (std::f32::consts::PI * e).sin();
                (p, p + dir, f0 + (fov - f0) * e)
            }
            None => (eye, target, fov),
        };
        world.set_camera_lens(fov, 0.05);
        // Preserve the portrait lens. look_first_person resets the field of view.
        world.look_at_up(eye, target, Vec3::Y);
        k
    }
}

impl State {
    // ------------------------------------------------------------- screens

    fn list_screen(&mut self, ui: &SkinUi, now: f32) {
        let w = ui.size().x;
        ui.label(pos2(48.0, 40.0), Align2::LEFT_TOP, "SOLVANE", "title");
        let left = Rect::from_min_size(pos2(40.0, 96.0), vec2(360.0, 700.0));
        ui.titled_panel(left, "Characters");
        let mut y = left.min.y + 64.0;
        let mut pick = None;
        for (i, l) in self.list.iter().enumerate().take(7) {
            let r =
                Rect::from_min_size(pos2(left.min.x + 18.0, y), vec2(left.width() - 36.0, 80.0));
            if ui.card(("save", i), r, i == self.picked).clicked {
                pick = Some(i);
            }
            match &l.save {
                Ok(s) => {
                    let crest = format!("img/front/crest_{}.webp", s.people);
                    ui.medallion(
                        ("crest", i),
                        r.min + vec2(40.0, 40.0),
                        26.0,
                        Glyph::Image(&crest),
                        "",
                        false,
                        true,
                    );
                    ui.label(
                        r.min + vec2(80.0, 14.0),
                        Align2::LEFT_TOP,
                        &s.name,
                        "heading",
                    );
                    let people = self
                        .looks
                        .peoples
                        .get(&s.people)
                        .map_or(s.people.clone(), |p| p.name.clone());
                    let line = format!("{people} {}, level {}", title_case(&s.class), s.level);
                    ui.label(r.min + vec2(80.0, 44.0), Align2::LEFT_TOP, &line, "body");
                }
                Err(e) => {
                    let f = l
                        .file
                        .file_name()
                        .map_or(String::new(), |f| f.to_string_lossy().into_owned());
                    ui.label(r.min + vec2(18.0, 12.0), Align2::LEFT_TOP, &f, "heading");
                    ui.paragraph(r.min + vec2(18.0, 38.0), r.width() - 36.0, &e.0, "quiet");
                }
            }
            y += 92.0;
        }
        if let Some(i) = pick {
            self.picked = i;
            self.confirm_delete = false;
        }
        if let Some(n) = &self.notice {
            let r = Rect::from_min_size(pos2(w * 0.5 - 260.0, 96.0), vec2(520.0, 86.0));
            ui.card("notice", r, false);
            ui.paragraph(r.min + vec2(16.0, 14.0), r.width() - 32.0, n, "body");
        }
        let right = Rect::from_min_size(pos2(w - 340.0, 190.0), vec2(300.0, 470.0));
        ui.titled_panel(right, "");
        let b = |k: f32| {
            Rect::from_min_size(
                pos2(right.min.x + 30.0, right.min.y + 30.0 + k * 70.0),
                vec2(240.0, 52.0),
            )
        };
        let playable = self.list.get(self.picked).is_some_and(|l| l.save.is_ok());
        if ui
            .button(
                "enter",
                b(0.0),
                "Enter world",
                ButtonKind::Primary,
                playable,
            )
            .clicked
        {
            if let Some(Ok(s)) = self.list.get(self.picked).map(|l| &l.save) {
                self.out = Some(FrontOut::Play(Box::new(s.clone())));
            }
        }
        if ui
            .button(
                "join",
                b(1.0),
                "Join a friend",
                ButtonKind::Normal,
                playable,
            )
            .clicked
        {
            self.joining = match self.joining {
                Some(_) => None,
                None => Some(String::new()),
            };
        }
        if let Some(code) = &mut self.joining {
            let row = Rect::from_min_size(
                pos2(right.min.x - 30.0, right.max.y + 16.0),
                vec2(330.0, 120.0),
            );
            ui.card("join_row", row, false);
            ui.label(
                row.min + vec2(16.0, 12.0),
                Align2::LEFT_TOP,
                "Your friend's invite code",
                "quiet",
            );
            let field = ui.text_field(
                "code",
                Rect::from_min_size(row.min + vec2(16.0, 52.0), vec2(180.0, 44.0)),
                code,
                "Code",
                12,
            );
            let ok = !code.trim().is_empty() && playable;
            let go = ui.button(
                "join_go",
                Rect::from_min_size(row.min + vec2(210.0, 50.0), vec2(104.0, 48.0)),
                "Join",
                ButtonKind::Primary,
                ok,
            );
            if ok && (go.clicked || field.submitted) {
                let code = code.trim().to_uppercase();
                if let Some(Ok(s)) = self.list.get(self.picked).map(|l| &l.save) {
                    self.out = Some(FrontOut::Join(Box::new(s.clone()), code));
                }
            }
        }
        if ui
            .button("new", b(2.0), "New character", ButtonKind::Normal, true)
            .clicked
        {
            self.screen = Screen::Create;
            self.draft.name.clear();
            self.random_face();
        }
        let del = if self.confirm_delete {
            "Really delete?"
        } else {
            "Delete"
        };
        if ui
            .button(
                "delete",
                b(3.0),
                del,
                ButtonKind::Danger,
                !self.list.is_empty(),
            )
            .clicked
        {
            if self.confirm_delete {
                if let Some(l) = self.list.get(self.picked) {
                    let stem = l
                        .file
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    match self.saves.delete_character(&stem) {
                        Ok(()) => self.say(format!("{stem} was deleted."), now),
                        Err(e) => self.say(e.0, now),
                    }
                }
                self.list = self.saves.characters(&self.game);
                self.picked = 0;
                self.confirm_delete = false;
            } else {
                self.confirm_delete = true;
            }
        }
        if ui
            .button("manual", b(4.0), "Player manual", ButtonKind::Normal, true)
            .clicked
        {
            if let Err(message) = crate::manual::open() {
                self.say(message, now);
            }
        }
        if ui
            .button("quit", b(5.0), "Quit", ButtonKind::Normal, true)
            .clicked
        {
            self.out = Some(FrontOut::Quit);
        }
    }

    fn create_screen(&mut self, ui: &SkinUi, now: f32) {
        let w = ui.size().x;
        let rules = self.rules;
        self.framing(ui);
        // ---- left: people, body, calling, deity
        let left = Rect::from_min_size(pos2(30.0, 40.0), vec2(370.0, 800.0));
        ui.titled_panel(left, "People");
        let c = pos2(left.center().x, 230.0);
        let mut new_people = None;
        for (i, p) in PEOPLES.iter().enumerate() {
            let a = i as f32 / PEOPLES.len() as f32 * std::f32::consts::TAU;
            let at = c + vec2(a.sin() * 122.0, -a.cos() * 122.0);
            let crest = format!("img/front/crest_{p}.webp");
            let name = self
                .looks
                .peoples
                .get(*p)
                .map_or(p.to_string(), |x| x.name.clone());
            if ui
                .medallion(
                    ("people", i),
                    at,
                    25.0,
                    Glyph::Image(&crest),
                    &name,
                    self.draft.people == *p,
                    true,
                )
                .clicked
            {
                new_people = Some(p.to_string());
            }
        }
        let pname = self
            .looks
            .peoples
            .get(&self.draft.people)
            .map_or(String::new(), |p| p.name.clone());
        ui.label(c + vec2(0.0, -10.0), Align2::CENTER_CENTER, &pname, "title");
        let crest = format!("img/front/crest_{}.webp", self.draft.people);
        let _ = crest;
        let mut body = self.draft.body;
        if ui.choice(
            "body",
            Rect::from_min_size(pos2(left.min.x + 55.0, 410.0), vec2(260.0, 36.0)),
            &["Woman", "Man"],
            &mut body,
        ) {
            let b = if body == 0 { Body::F } else { Body::M };
            let p = self.draft.people.clone();
            self.set_people(&p, b);
        }
        if let Some(p) = new_people {
            let b = self.draft.look.body;
            self.set_people(&p, b);
        }
        ui.label(
            pos2(left.center().x, 466.0),
            Align2::CENTER_TOP,
            "Calling",
            "caption",
        );
        let classes: Vec<String> = rules.classes.keys().cloned().collect();
        let allowed = rules
            .classes_of(&self.draft.people)
            .map(|c| c.to_vec())
            .unwrap_or_default();
        let mut new_class = None;
        for (i, cl) in classes.iter().enumerate() {
            let (col, row) = (i % 5, i / 5);
            let at = pos2(
                left.min.x + 57.0 + col as f32 * 64.0,
                506.0 + row as f32 * 62.0,
            );
            let sigil = format!("img/front/sigil_{cl}.webp");
            let ok = allowed.contains(cl);
            // No names under the sigils (they run into each other): the picked
            // calling is named under the grid.
            if ui
                .medallion(
                    ("class", i),
                    at,
                    22.0,
                    Glyph::Image(&sigil),
                    "",
                    self.draft.class == *cl,
                    ok,
                )
                .clicked
            {
                new_class = Some(cl.clone());
            }
        }
        if let Some(cl) = new_class {
            self.set_class(&cl);
        }
        let role = self
            .looks
            .classes
            .get(&self.draft.class)
            .map_or("", |c| c.role.split(" · ").next().unwrap_or(""));
        ui.label(
            pos2(left.center().x, 670.0),
            Align2::CENTER_TOP,
            &title_case(&self.draft.class),
            "heading",
        );
        ui.label(
            pos2(left.center().x, 696.0),
            Align2::CENTER_TOP,
            role,
            "quiet",
        );
        // Everything about the calling: abilities, numbers by level, pets.
        let more = Rect::from_center_size(pos2(left.center().x, 738.0), vec2(220.0, 34.0));
        let hit = ui.button(
            "class_overview",
            more,
            "Class overview",
            ButtonKind::Normal,
            !self.draft.class.is_empty(),
        );
        if hit.clicked {
            let (c, p) = (self.draft.class.clone(), self.draft.people.clone());
            self.overview.open(rules, &c, &p, self.draft.difficulty);
        }
        if hit.hovered && !self.overview.is_open() {
            ui.tooltip(
                "class_overview_tip",
                more.right_top() + vec2(12.0, 0.0),
                &engine::ui_skin::Tooltip {
                    title: "Class overview",
                    title_color: None,
                    lines: &[(
                        "Every ability with its numbers, health, attributes and skills, by level",
                        "quiet",
                    )],
                    width: 260.0,
                },
            );
        }
        ui.label(
            pos2(left.center().x, 764.0),
            Align2::CENTER_TOP,
            "Deity",
            "caption",
        );
        let ds = rules
            .deities_of(&self.draft.people, &self.draft.class)
            .unwrap_or_default();
        let names: Vec<String> = ds
            .iter()
            .map(|d| match d {
                None => "None".to_string(),
                Some(id) => rules
                    .character
                    .deities
                    .iter()
                    .find(|x| &x.id == id)
                    .map_or(id.clone(), |x| {
                        x.name.split(',').next().unwrap_or(&x.name).to_string()
                    }),
            })
            .collect();
        // A stepper: there can be up to eight deities, too many for one bar.
        let at = ds.iter().position(|d| *d == self.draft.deity).unwrap_or(0);
        if !names.is_empty() {
            let y = 786.0;
            ui.label(
                pos2(left.center().x, y + 18.0),
                Align2::CENTER_CENTER,
                &names[at],
                "value",
            );
            let n = names.len() as i32;
            let mut to = None;
            if ui
                .button(
                    "deity_prev",
                    Rect::from_min_size(pos2(left.min.x + 40.0, y), vec2(36.0, 36.0)),
                    "<",
                    ButtonKind::Normal,
                    n > 1,
                )
                .clicked
            {
                to = Some((at as i32 - 1).rem_euclid(n) as usize);
            }
            if ui
                .button(
                    "deity_next",
                    Rect::from_min_size(pos2(left.max.x - 76.0, y), vec2(36.0, 36.0)),
                    ">",
                    ButtonKind::Normal,
                    n > 1,
                )
                .clicked
            {
                to = Some((at as i32 + 1).rem_euclid(n) as usize);
            }
            if let Some(j) = to {
                self.draft.deity = ds[j].clone();
            }
        }

        self.appearance(ui);

        self.draft.difficulty =
            difficulty_choice(ui, rules, pos2(w * 0.5, 746.), self.draft.difficulty, None);
        // ---- bottom: name, back, begin
        let cx = w * 0.5 + if self.list.is_empty() { -6.0 } else { 54.0 };
        let yb = 806.0;
        let field = ui.text_field(
            "name",
            Rect::from_min_size(pos2(cx - 210.0, yb), vec2(250.0, 44.0)),
            &mut self.draft.name,
            "Name",
            16,
        );
        let ok = check_name(self.draft.name.trim()).is_ok();
        let begin = ui.button(
            "begin",
            Rect::from_min_size(pos2(cx + 52.0, yb - 4.0), vec2(170.0, 52.0)),
            "Begin",
            ButtonKind::Primary,
            ok,
        );
        if begin.clicked || (field.submitted && ok) {
            self.begin(now);
        }
        if !self.list.is_empty()
            && ui
                .button(
                    "back",
                    Rect::from_min_size(pos2(cx - 330.0, yb + 2.0), vec2(100.0, 40.0)),
                    "Back",
                    ButtonKind::Normal,
                    true,
                )
                .clicked
        {
            self.screen = Screen::List;
        }
        if !self.draft.name.trim().is_empty() {
            if let Err(e) = check_name(self.draft.name.trim()) {
                ui.label(
                    pos2(cx - 85.0, yb - 10.0),
                    Align2::CENTER_BOTTOM,
                    &e.0,
                    "quiet",
                );
            }
        }
    }

    /// Everything at random (inside the people's ranges), keeping people,
    /// body, calling and name.
    fn surprise(&mut self) {
        let p = self.draft.people.clone();
        let Some(r) = self.rules.character.races.get(&p) else {
            return;
        };
        let [lo, hi] = r.height_m;
        let base = self.base(&p, self.draft.look.body);
        self.random_face();
        let mut d = Dice(self.draft.look.face_seed ^ 0xabcdef);
        self.draft.look.height_m = lo + (hi - lo) * (0.2 + 0.6 * d.unit());
        self.draft.look.skin_tone = (d.unit() - 0.5) * 0.8;
        crate::physique::set(
            &mut self.draft.look,
            std::array::from_fn(|_| d.normal() * 0.36),
        );
        let hairs: Vec<String> = base.creator_pieces("hair").into_iter().map(|h| h.id.clone()).collect();
        if let Some(h) = d.pick(&hairs) {
            self.draft.look.hair = h.clone();
        }
        if self.draft.look.body == Body::M {
            let beards: Vec<String> = base.pieces("beard").map(|h| h.id.clone()).collect();
            if let Some(b) = d.pick(&beards) {
                self.draft.look.beard = b.clone();
            }
        }
        let hairs = hair_colours(&base, self.looks.peoples.get(&p));
        let n = hairs.len().max(1);
        self.draft.hair_colour = (d.roll() % n as u64) as usize;
        self.draft.look.hair_colour = hairs
            .get(self.draft.hair_colour)
            .cloned()
            .unwrap_or_default();
        if let Some(c) = self
            .looks
            .peoples
            .get(&self.draft.people)
            .and_then(|p| d.pick(&p.eye_colours))
        {
            self.draft.look.eye_colour = c.clone();
        }
        if let Some(c) = d.pick(&base.palette("skin")) {
            self.draft.look.skin_colour = c.clone();
        }
    }
}
