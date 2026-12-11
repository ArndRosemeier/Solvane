//! The front end (alpha M5): the character list, character creation and
//! the way into the world, on the moon-glass skin, around a 3D preview of
//! the character on a brass dais in a misty night showroom.
//!
//! Composition from the concept views (calibration/front_end/concept): the
//! character is the hero of every screen, full body in the middle; panels
//! stand at the edges and never cover it. Creation: the people as a ring of
//! crests on the left with body, calling and deity under it; appearance on
//! the right as sliders with a value word, hair choices and colour swatches;
//! the name and Begin along the bottom.
//!
//! The rules decide what may be picked ([`Rules::classes_of`],
//! [`Rules::deities_of`], [`Rules::new_character`]); this screen only shows
//! them and answers with a [`CharacterSave`].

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
    #[allow(dead_code)]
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

/// What the creation screen holds while the player chooses.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    people: String,
    body: usize,
    class: String,
    deity: Option<String>,
    name: String,
    look: Look,
    hair_colour: usize,
}

/// The 3D preview: a dais, lamps, mist and the character.
#[derive(Default)]
struct Showroom {
    ground: Vec<EntityId>,
    lamps: Vec<engine::lamps::LampId>,
    fog: Vec<engine::local_fog::LocalFogId>,
    figure: Option<EntityId>,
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
    /// Bases being loaded and dressed on threads, and where they come.
    dressing: BTreeMap<String, std::sync::mpsc::Receiver<Result<AnimatedModel, String>>>,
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
    let mut m = AnimatedModel::load_with(
        base.dir.join(&base.file),
        &base.dir,
        &EngineLimits::default(),
    )?;
    for skin in ["skin", "head"] {
        m.set_look(skin, SurfaceLook::skin());
    }
    if outfit.is_empty() {
        return Ok(m);
    }
    let wear: Vec<Wear> = outfit
        .iter()
        .map(|id| Wear {
            id: id.clone(),
            colour: None,
        })
        .collect();
    Wardrobe::new(&base.garments(), Arc::new(m)).dress(&wear)
}

/// Seconds of the glide from the title's camera to the dais.
const GLIDE_S: f32 = 2.6;
/// The camera's distance from the figure (the lens widens for tall ones).
const CAM_D: f32 = 4.6;

/// Everything but the skin (so the skin can be borrowed while this changes).
struct State {
    rules: &'static Rules,
    game: String,
    saves: SaveDir,
    list: Vec<Listed>,
    screen: Screen,
    picked: usize,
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
    out: Option<FrontOut>,
}

/// One step of the verify script.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    NewCharacter,
    People(String),
    Body(Body),
    Class(String),
    Name(String),
    RandomFace,
    Begin,
}

pub struct Front {
    skin: UiSkin,
    st: State,
}

/// A groom id as words: "Hair_S_UpdoBraids" -> "Updo braids".
fn groom_name(id: &str) -> String {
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

/// The face sliders the screen shows (five that change a face most at a
/// glance); Random face rolls all of them.
fn shown_sliders(base: &Base) -> Vec<&character::FaceSlider> {
    const FIRST: [&str; 5] = [
        "face.width",
        "jaw.width",
        "cheekbones",
        "nose.width",
        "brows.ridge",
    ];
    let mut out: Vec<_> = FIRST
        .iter()
        .filter_map(|n| base.look.face.iter().find(|f| f.slider == *n))
        .collect();
    for f in &base.look.face {
        if out.len() >= 5 {
            break;
        }
        if !out.iter().any(|o| o.slider == f.slider) {
            out.push(f);
        }
    }
    out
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
            draft: Draft {
                people: String::new(),
                body: 0,
                class: String::new(),
                deity: None,
                name: String::new(),
                look: Look {
                    body: Body::F,
                    height_m: 1.7,
                    face_seed: 1,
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
                .base_outfit,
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
            out: None,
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
        let over_ui = frame.ui.ctx().is_pointer_over_area();
        if frame.input.mouse_down(MouseButton::Left) && !over_ui {
            st.show.yaw += frame.input.look_delta(0.35).0;
        }
        let glide = st.camera(world, frame.time);
        let esc = frame
            .ui
            .ctx()
            .input(|i| i.key_pressed(engine::egui::Key::Escape));
        if esc && st.screen == Screen::Create && !st.list.is_empty() {
            st.screen = Screen::List;
        }
        // The panels come in as the glide settles.
        if glide > 0.8 {
            let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
            ui.vignette(0.9);
            match st.screen {
                Screen::List => st.list_screen(&ui, frame.time),
                Screen::Create => st.create_screen(&ui, frame.time),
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
        let d = &mut self.draft;
        d.people = people.into();
        d.body = if body == Body::F { 0 } else { 1 };
        d.look.body = body;
        d.look.height_m = if body == Body::F {
            (mid * 0.965).max(lo)
        } else {
            (mid * 1.02).min(hi)
        };
        d.look.hair = base.look.default.get("hair").cloned().unwrap_or_default();
        d.look.beard = base.look.default.get("beard").cloned().unwrap_or_default();
        if let Some(p) = self.looks.peoples.get(people) {
            d.look.eye_colour = p.eye_colours.first().cloned().unwrap_or_default();
        }
        let hairs = hair_colours(&base, self.looks.peoples.get(people));
        d.hair_colour = d.hair_colour.min(hairs.len().saturating_sub(1));
        d.look.hair_colour = hairs.get(d.hair_colour).cloned().unwrap_or_default();
        // The people's own skin first (palette entry 0 is the texture's own).
        d.look.skin_colour = base.palette("skin").first().cloned().unwrap_or_default();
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
        self.draft.look.face = character::random_face(&base, &mut d);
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
            .and_then(|c| self.saves.save_character(&c).map(|_| c));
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
            "{people}-{}|{}|{}|{}|{}|{:.2}",
            look.body.id(),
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
            // Loading and dressing a base takes a moment: a thread does it, and the
            // figure changes when it is ready (a verify run waits, for fixed frames).
            if !self.show.cache.contains_key(&ck) {
                let verify = std::env::var_os("ENGINE_VERIFY").is_some_and(|v| !v.is_empty());
                if !self.show.dressing.contains_key(&ck) {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let (b, outfit) = (base.clone(), self.base_outfit.clone());
                    let job = move || {
                        let _ = tx.send(dressed_base(&b, &outfit).map_err(|e| e.to_string()));
                    };
                    if verify {
                        job();
                    } else {
                        std::thread::Builder::new()
                            .name("front-dress".into())
                            .spawn(move || {
                                engine::parallel::background_thread();
                                job()
                            })?;
                    }
                    self.show.dressing.insert(ck.clone(), rx);
                }
                let got = match self.show.dressing[&ck].try_recv() {
                    Ok(r) => Some(r),
                    Err(std::sync::mpsc::TryRecvError::Empty) => None,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        Some(Err("the dressing thread stopped".to_string()))
                    }
                };
                let Some(got) = got else {
                    return Ok(());
                };
                self.show.dressing.remove(&ck);
                let m = got.map_err(|e| {
                    EngineError::InvalidValue(format!("dressing the {ck} base failed: {e}"))
                })?;
                self.show.cache.insert(ck.clone(), Arc::new(m));
            }
            let mut model = (*self.show.cache[&ck]).clone();
            character::dress(&mut model, &base, look)?;
            let model = Arc::new(model);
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
                }
            }
            self.show.base = Some(base);
            self.show.dressed = Some(key);
            self.show.dressed_at = now;
        }
        let (Some(f), Some(base)) = (self.show.figure, self.show.base.clone()) else {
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
        for (morph, w) in character::face_weights(&base, look) {
            world.set_morph_weight(f, &morph, w)?;
        }
        Ok(())
    }

    /// Chest-height camera that keeps the whole figure in frame, whatever
    /// its height: a fixed distance (the orrery stands behind it), the lens
    /// widening for tall figures. After the title it glides in from the
    /// title's camera, turning from the orrery to the dais. Returns how far
    /// the glide has come (1 when there is none).
    fn camera(&mut self, world: &mut World, now: f32) -> f32 {
        let h = if self.show.height > 0.5 {
            self.show.height
        } else {
            1.8
        };
        let target_y = 0.12 + h * 0.52;
        // The figure (and a little air) fills about 80 % of the height.
        let fov = 2.0 * ((h * 1.05 + 0.6) * 0.5 / (CAM_D - 0.4)).atan().to_degrees();
        let fov = fov.max(32.0);
        let a = self.show.anchor;
        let eye = a.p(Vec3::new(0.0, target_y + h * 0.04, CAM_D));
        let target = a.p(Vec3::new(0.0, target_y, 0.0));
        let mut k = 1.0;
        let (eye, target, fov) = match self.show.glide {
            Some((e0, t0, since, f0)) => {
                k = ((now - since) / GLIDE_S).clamp(0.0, 1.0);
                if k >= 1.0 {
                    self.show.glide = None;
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
        let d = (target - eye).normalize_or_zero();
        world.look_first_person(eye, d.x.atan2(d.z).to_degrees(), d.y.asin().to_degrees());
        k
    }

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
        let right = Rect::from_min_size(pos2(w - 340.0, 260.0), vec2(300.0, 400.0));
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
            .button("quit", b(4.0), "Quit", ButtonKind::Normal, true)
            .clicked
        {
            self.out = Some(FrontOut::Quit);
        }
    }

    fn create_screen(&mut self, ui: &SkinUi, now: f32) {
        let w = ui.size().x;
        let rules = self.rules;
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
            pos2(left.center().x, 680.0),
            Align2::CENTER_TOP,
            &title_case(&self.draft.class),
            "heading",
        );
        ui.label(
            pos2(left.center().x, 708.0),
            Align2::CENTER_TOP,
            role,
            "quiet",
        );
        ui.label(
            pos2(left.center().x, 746.0),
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
            let y = 772.0;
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

        // ---- right: appearance
        let right = Rect::from_min_size(pos2(w - 400.0, 40.0), vec2(370.0, 800.0));
        ui.titled_panel(right, "Appearance");
        let base = self.base(&self.draft.people, self.draft.look.body);
        let row = |y: f32| Rect::from_min_size(pos2(right.min.x + 30.0, y), vec2(310.0, 40.0));
        let mut y = 92.0;
        let [lo, hi] = rules
            .character
            .races
            .get(&self.draft.people)
            .map_or([1.5, 2.0], |r| r.height_m);
        let mut h = self.draft.look.height_m;
        if ui.slider(
            "height",
            row(y),
            "Height",
            &format!("{h:.2} m"),
            &mut h,
            lo..=hi,
        ) {
            self.draft.look.height_m = h;
        }
        y += 54.0;
        for f in shown_sliders(&base) {
            let mut v = self
                .draft
                .look
                .face
                .get(&f.slider)
                .copied()
                .unwrap_or(f.base);
            let k = ((v - f.min) / (f.max - f.min).max(1e-4)).clamp(0.0, 1.0);
            let word =
                ["Much less", "Less", "Even", "More", "Much more"][(k * 4.0).round() as usize];
            if ui.slider(
                ("face", f.slider.as_str()),
                row(y),
                &title_case(&f.slider),
                word,
                &mut v,
                f.min.min(f.max)..=f.max.max(f.min),
            ) {
                self.draft.look.face.insert(f.slider.clone(), v);
            }
            y += 54.0;
        }
        // Skin: the people's palette, when its base has one.
        let skins = base.palette("skin");
        if !skins.is_empty() {
            ui.label(
                pos2(right.min.x + 30.0, y + 8.0),
                Align2::LEFT_CENTER,
                "Skin",
                "caption",
            );
            for (i, c) in skins.iter().enumerate().take(7) {
                let at = pos2(right.min.x + 110.0 + i as f32 * 34.0, y + 8.0);
                if ui
                    .swatch(
                        ("skin", i),
                        at,
                        12.0,
                        hex(c),
                        self.draft.look.skin_colour == *c,
                    )
                    .clicked
                {
                    self.draft.look.skin_colour = c.clone();
                }
            }
            y += 36.0;
        }
        let mut tone = self.draft.look.skin_tone;
        let word = if tone < -0.35 {
            "Darker"
        } else if tone > 0.35 {
            "Lighter"
        } else {
            "Native"
        };
        if ui.slider("tone", row(y), "Skin tone", word, &mut tone, -1.0..=1.0) {
            self.draft.look.skin_tone = tone;
        }
        y += 58.0;
        // Hair and beard: step through the base's pieces.
        for (kind, label) in [("hair", "Hair"), ("beard", "Beard")] {
            let pieces: Vec<String> = base.pieces(kind).map(|p| p.id.clone()).collect();
            if pieces.is_empty() {
                continue;
            }
            let mut opts = vec![String::new()];
            opts.extend(pieces);
            let now_id = if kind == "hair" {
                &self.draft.look.hair
            } else {
                &self.draft.look.beard
            };
            let i = opts.iter().position(|o| o == now_id).unwrap_or(0);
            ui.label(
                pos2(right.min.x + 30.0, y + 10.0),
                Align2::LEFT_CENTER,
                label,
                "caption",
            );
            let shown = if opts[i].is_empty() {
                "None".to_string()
            } else {
                groom_name(&opts[i])
            };
            ui.label(
                pos2(right.center().x + 30.0, y + 10.0),
                Align2::CENTER_CENTER,
                &shown,
                "value",
            );
            let step = |d: i32| ((i as i32 + d).rem_euclid(opts.len() as i32)) as usize;
            let mut to = None;
            if ui
                .button(
                    (kind, "prev"),
                    Rect::from_min_size(pos2(right.min.x + 120.0, y - 4.0), vec2(30.0, 28.0)),
                    "<",
                    ButtonKind::Normal,
                    true,
                )
                .clicked
            {
                to = Some(step(-1));
            }
            if ui
                .button(
                    (kind, "next"),
                    Rect::from_min_size(pos2(right.max.x - 60.0, y - 4.0), vec2(30.0, 28.0)),
                    ">",
                    ButtonKind::Normal,
                    true,
                )
                .clicked
            {
                to = Some(step(1));
            }
            if let Some(j) = to {
                let v = opts[j].clone();
                if kind == "hair" {
                    self.draft.look.hair = v;
                } else {
                    self.draft.look.beard = v;
                }
            }
            y += 44.0;
        }
        ui.label(
            pos2(right.center().x, y),
            Align2::CENTER_TOP,
            "Hair colour",
            "caption",
        );
        let colours = hair_colours(&base, self.looks.peoples.get(&self.draft.people));
        for (i, c) in colours.iter().enumerate().take(6) {
            let at = pos2(right.min.x + 50.0 + i as f32 * 54.0, y + 42.0);
            if ui
                .swatch(
                    ("hair_colour", i),
                    at,
                    16.0,
                    hex(c),
                    self.draft.hair_colour == i,
                )
                .clicked
            {
                self.draft.hair_colour = i;
                self.draft.look.hair_colour = c.clone();
            }
        }
        y += 80.0;
        if ui
            .button(
                "random_face",
                Rect::from_min_size(pos2(right.min.x + 30.0, y), vec2(150.0, 40.0)),
                "Random face",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            self.random_face();
        }
        if ui
            .button(
                "surprise",
                Rect::from_min_size(pos2(right.max.x - 180.0, y), vec2(150.0, 40.0)),
                "Surprise me",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            self.surprise();
        }
        y += 58.0;
        let lore = self
            .looks
            .peoples
            .get(&self.draft.people)
            .map_or(String::new(), |p| p.lore.clone());
        let role = self
            .looks
            .classes
            .get(&self.draft.class)
            .map_or(String::new(), |c| c.role.clone());
        let card = Rect::from_min_max(
            pos2(right.min.x + 18.0, y),
            pos2(right.max.x - 18.0, right.max.y - 18.0),
        );
        if card.height() > 60.0 {
            ui.card("lore", card, false);
            let hgt = ui.paragraph(
                card.min + vec2(14.0, 12.0),
                card.width() - 28.0,
                &lore,
                "body",
            );
            ui.paragraph(
                card.min + vec2(14.0, 22.0 + hgt),
                card.width() - 28.0,
                &format!("{}: {role}", title_case(&self.draft.class)),
                "quiet",
            );
        }

        // ---- bottom: name, back, begin
        let cx = w * 0.5;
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
        let hairs: Vec<String> = base.pieces("hair").map(|h| h.id.clone()).collect();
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
        if let Some(c) = d.pick(&base.palette("skin")) {
            self.draft.look.skin_colour = c.clone();
        }
    }
}
