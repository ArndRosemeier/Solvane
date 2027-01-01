//! The play screen's HUD on Engine's moon-glass skin (`game/ui/skin.json`,
//! alpha M3): the player's portrait with health and mana crescents and zeal
//! pips, the party frames under it, the target frame (con colour, level and
//! rank, cast bar, target of target, a pointer on its portrait's rim towards
//! it: the minimap is the compass), buffs left of the minimap, the ability
//! arc with cooldown frost and the cast bar, the bags button, the combat log,
//! the place name on arrival and refusals. Drawn from the view model
//! ([`HudInput`]); answers with [`HudOut`].
//!
//! The idle motion is the skin's (`motion` in the skin file): slow ring
//! ticks, moons orbiting portraits, motes off the glass, breathing buff
//! auras. Nothing sweeps along the arc and
//! buffs do not bob (Arnd, 2026-12-06).
//!
//! Icons: where `data/looks/items.json` says (`ui/icons/abilities/<class>/<id>.webp`),
//! else the mock's `ui/img/ab_<id>.webp`, else the socket stays empty.
//! Portraits are indexed during loading from `img/portraits/`.

mod levels;

use crate::numbers::{Note, NumberKind, Numbers};
use crate::view::{CombatView, HudView, Pace, PartyView, Tone};
use crate::spell_text::hiding_ends;
use engine::egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use engine::prelude::*;
use solvane_rules::UnitId;
use std::collections::BTreeMap;
use std::path::Path;

/// `c` at `a` of its strength (labels fade whole with their colour's alpha).
fn fade(c: Color32, a: f32) -> Color32 {
    let a = a.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * a) as u8)
}

/// What the HUD draws this frame: the view model and a few things only the
/// screen knows (keys held, which model a mob wears).
pub struct HudInput<'a> {
    pub combat: &'a CombatView,
    pub pet_preview: &'a dyn Fn(&str) -> Option<(String, &'static str)>,
    pub cue: Option<crate::field_guide::calling::Cue>,
    /// The walking part: heading, places, arrival banner, refusals.
    pub walk: Option<&'a HudView>,
    pub party: &'a [PartyView],
    /// Companions who fell and are on their way home, with their return.
    pub away: &'a [AwayView],
    /// The companion whose orders panel is open (its button stays lit).
    pub companion_open: Option<UnitId>,
    pub class_id: &'a str,
    /// Ability keys held down (the sockets press in), one per socket.
    pub held: &'a [bool],
    /// The bar shown: for each of its sockets, the ability (an index into
    /// `combat.slots`), or none for an empty socket.
    pub bar: &'a [Option<usize>],
    /// The key bound to each socket (Settings, Controls), as its label.
    pub keys: &'a [&'a str],
    /// Which bar is shown (0 or 1) and the key that switches.
    pub bar_no: usize,
    pub switch_key: &'a str,
    /// The key that sits down or stands up (meditation).
    pub sit_key: &'a str,
    /// The key to hold for a walk, by its name.
    pub walk_key: &'a str,
    /// The key that toggles auto-attack (Settings, Controls), as its label.
    pub auto_key: &'a str,
    /// The model the target wears (`creature_redjaw_gnoll`), for its portrait.
    pub target_model: Option<&'a str>,
    /// The people of a dressed humanoid, from the actual variant on screen.
    pub target_people: Option<&'a str>,
    /// What a status on a unit does right now (`spell_text::aura_lines`), asked only
    /// for the one under the pointer.
    pub aura: &'a dyn Fn(UnitId, &str) -> Vec<String>,
}

/// A fallen companion's dimmed seat: who, and how long until they are back.
pub struct AwayView {
    pub name: String,
    pub subtitle: String,
    pub people: String,
    pub returns_in_s: f64,
}

/// The meditation beads beside the player's portrait: middle and radius.
const MEDITATE: (Pos2, f32) = (pos2(184.0, 157.0), 19.0);

/// Where a companion frame's orders button sits, and a friend's voice sign.
pub fn orders_button(row: Rect) -> Pos2 {
    pos2(row.max.x - 20., row.center().y - 23.)
}

/// What the player did on the HUD.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HudOut {
    /// Free column between the occupied party seats and the combat log.
    pub left_column: Option<Rect>,
    /// An ability socket was clicked.
    pub ability: Option<usize>,
    /// An ability socket was right-clicked: open the ability's dialog.
    pub ability_details: Option<usize>,
    /// A portrait was clicked: target that unit.
    pub target: Option<UnitId>,
    /// The bags button was clicked.
    pub bags: bool,
    /// The meditation beads were clicked.
    pub meditate: bool,
    /// The bar's plaque was clicked: show the other bar.
    pub switch_bar: bool,
    /// The auto-attack button was clicked: flip auto-attack.
    pub auto_attack: bool,
    /// A companion's orders button (or a right click on its frame): open
    /// or close its panel.
    pub companion: Option<UnitId>,
    /// One of the player's own buffs was clicked: end it (an index into
    /// the view's `buffs`).
    pub cancel_buff: Option<usize>,
}

/// A gold reticle for missing art. A missing face says nothing about species.
const RETICLE: &str = "icons/abilities/ranger/hunters_mark.webp";

/// Resolve faces only via Portraits::target. Mutate only via Portraits::load.
struct Portraits {
    people: BTreeMap<String, String>,
    creatures: BTreeMap<String, String>,
    aliases: BTreeMap<String, String>,
    players: BTreeMap<String, String>,
}

impl Portraits {
    fn load(ui_dir: &Path, looks: &crate::encounters::CreatureLooks) -> Self {
        let index = |folder: &str| {
            let path = format!("img/portraits/{folder}");
            let mut found = BTreeMap::new();
            let files = std::fs::read_dir(ui_dir.join(&path)).and_then(|d| d.collect::<Result<Vec<_>, _>>());
            match files {
                Err(e) => crate::glog!("solvane: no portraits from {path}: {e}"),
                Ok(files) => {
                    for file in files {
                        let name = file.file_name();
                        if let Some(key) = name.to_str().and_then(|n| n.strip_suffix(".webp")) {
                            found.insert(key.to_string(), format!("{path}/{key}.webp"));
                        }
                    }
                }
            }
            found
        };
        // Use the very file the renderer loads, including renamed variants,
        // without reading any models or duplicating textures in the preload.
        let mut aliases = BTreeMap::new();
        for (id, model) in &looks.models {
            let path = model.path(id, Path::new(""), Path::new(""));
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let source = match stem {
                "creature_slate_gargoyle_v2" => "creature_slate_gargoyle",
                "creature_canyon_scorpion_giant" => "creature_canyon_scorpion",
                _ => stem,
            };
            if source != id {
                aliases.insert(id.clone(), source.to_owned());
            }
        }
        Self {
            people: index("people"),
            creatures: index("creatures"),
            aliases,
            players: index("player"),
        }
    }

    fn target(&self, model: Option<&str>, creature: Option<&str>, people: Option<&str>) -> &str {
        model
            .and_then(|m| {
                self.creatures.get(m).or_else(|| {
                    self.aliases
                        .get(m)
                        .and_then(|source| self.creatures.get(source))
                })
            })
            .or_else(|| creature.and_then(|id| self.creatures.get(id)))
            .or_else(|| people.and_then(|id| self.people.get(id)))
            .map_or(RETICLE, String::as_str)
    }
}

/// The target frame's centre height, design units: high, its portrait (with the
/// pointer standing out of it) just under the top bar's keys (Arnd, 2026-12-19).
pub const TARGET_Y: f32 = 96.0;

/// The player's buffs: the first beside the minimap, each further one to its
/// left, and a new row below before they reach the target frame. A new buff
/// moves none of the others.
struct BuffRows {
    first: Pos2,
    per_row: usize,
}

impl BuffRows {
    const STEP: f32 = 72.0;
    const ROW: f32 = 78.0;
    /// How far a buff's glow and its time reach from its middle.
    const REACH: f32 = 39.0;

    fn of(width: f32) -> BuffRows {
        let first = pos2(width - crate::world_map::MINIMAP_LEFT - Self::REACH, 52.0);
        let target_end = width * 0.5 + 172.0;
        let more = ((first.x - Self::REACH - target_end) / Self::STEP).max(0.0);
        BuffRows { first, per_row: 1 + more as usize }
    }

    fn row(&self, row: usize) -> Pos2 {
        self.first + vec2(0.0, row as f32 * Self::ROW)
    }

    /// Draws them; what is hovered or clicked counts through all rows.
    fn draw(&self, ui: &SkinUi<'_>, buffs: &[Buff]) -> BuffsHit {
        let mut all = BuffsHit::default();
        for (row, some) in buffs.chunks(self.per_row).enumerate() {
            let hit = ui.buffs_hit(("buffs", row), self.row(row), -Self::STEP, some);
            let of_all = |i: usize| row * self.per_row + i;
            if let Some(i) = hit.hovered {
                all.hovered = Some(of_all(i));
                all.hovered_at = hit.hovered_at;
            }
            all.clicked = all.clicked.or(hit.clicked.map(of_all));
        }
        all
    }
}

/// The experience bar: centred under the ability arc, in design units.
const XP_BAR_Y: f32 = 884.0;
const XP_BAR_W: f32 = 380.0;
/// A second pool with more points than this shows as a bar, not pips.
const MAX_PIPS: usize = 10;
const BEADS: &str = "icons/items/meditation_beads.webp";
const PLAYER_RADIUS: f32 = 50.0;
/// The breath bar, well over the ability arc (design units).
const BREATH_BAR_Y: f32 = 560.0;
const BREATH_BAR_W: f32 = 260.0;

/// How wide the tooltip of a buff or debuff is.
const AURA_TIP_W: f32 = 300.0;

/// How long a buff or debuff still holds, in words.
fn time_left(left: Option<f32>) -> String {
    match left {
        None => "Lasts while it holds".into(),
        Some(s) if s > 60.0 => format!("{} min left", (s / 60.0).ceil()),
        Some(s) => format!("{} s left", s.ceil()),
    }
}

/// `12345.6` as `12,346`.
fn thousands(v: f32) -> String {
    let n = v.max(0.0).round() as u64;
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// What the HUD keeps between frames.
pub struct CombatHud {
    pub levels: levels::LevelFeedback,
    skin: UiSkin,
    // Mutate only via CombatHud::index_icons on the play preparation worker.
    icons: BTreeMap<String, BTreeMap<String, String>>,
    windows: Vec<String>,
    dir: std::path::PathBuf,
    /// Log lines with their palette style, newest last.
    pub log: Vec<(String, Tone)>,
    /// Seconds since combat ended (the HUD fades parts out of combat).
    calm_s: f32,
    /// Last displayed state, only to announce changes in the log.
    was_meditating: bool,
    /// The player's portrait, relative to the skin's folder.
    portrait: String,
    portraits: Portraits,
    /// HUD parts that hide out of combat (`data/ui.json` hud.hide_out_of_combat).
    pub hide_out_of_combat: Vec<String>,
    /// The row of debuffs under the target frame (`data/ui.json` `target_debuffs`).
    target_debuffs: solvane_rules::endgame::TargetDebuffs,
}

/// The HUD parts of `data/ui.json` that hide out of combat.
fn hide_list(ui_dir: &Path) -> Vec<String> {
    let path = ui_dir.join("../../data/ui.json");
    let read = || -> Result<Vec<String>, String> {
        let v: serde_json::Value = solvane_base::files::read_json(&path)?;
        serde_json::from_value(v["hud"]["hide_out_of_combat"].clone())
            .map_err(|e| format!("{}: hud.hide_out_of_combat: {e}", path.display()))
    };
    read().unwrap_or_else(|e| {
        crate::glog!("solvane: {e}; every HUD part stays shown");
        vec![]
    })
}

fn shown(calm_s: f32, hide: &[String], part: &str) -> bool {
    calm_s < 12.0 || !hide.iter().any(|h| h == part)
}

/// The `i`th party frame under the player (design units).
pub fn party_row(i: usize) -> Rect {
    Rect::from_min_size(pos2(18., 259. + 98. * i as f32), vec2(302., 94.))
}

const LOG_TOP: f32 = 726.;

/// The ability arc (design units, 900 high): its circle, half the angle from
/// one socket to the next, and how far past the last one the bar's plaque sits.
const ARC_R: f32 = 1500.;
const ARC_Y: f32 = 2280.;
const ARC_HALF_STEP: f32 = 1.4;
const PLAQUE_PAST: f32 = 3.9;
const PLAQUE_R: f32 = 24.;

/// Half the angle a bar of `slots` spans.
fn arc_spread(slots: usize) -> f32 {
    (slots as f32 - 1.0).max(1.0) * ARC_HALF_STEP
}

/// How far left of the middle a full bar reaches, its plaque included.
fn arc_reach() -> f32 {
    ARC_R * (arc_spread(solvane_rules::bars::SLOTS) + PLAQUE_PAST).to_radians().sin() + PLAQUE_R
}

/// The combat log, kept clear of the ability arc where the screen is wide enough.
fn log_place(screen_w: f32) -> Rect {
    let room = screen_w * 0.5 - arc_reach() - 8. - 24.;
    Rect::from_min_size(pos2(24., LOG_TOP), vec2(room.clamp(220., 360.), 150.))
}

pub(crate) fn left_column(seats: usize) -> Rect {
    let next = party_row(seats.min(3));
    Rect::from_min_max(next.min, pos2(next.left() + 324., LOG_TOP - 8.))
}

/// Party and pet names share the row with controls or health.
pub(crate) fn hud_name(ui: &SkinUi<'_>, name: &str, room: f32) -> String {
    if ui.text_width(name, "name") <= room {
        return name.to_owned();
    }
    let mut short: String = name.chars().take(32).collect();
    let space = room - ui.text_width("…", "name");
    while ui.text_width(&short, "name") > space && short.pop().is_some() {}
    short.push('…');
    short
}

impl CombatHud {
    pub fn load(
        ui_dir: &Path,
        looks: &crate::encounters::CreatureLooks,
        target_debuffs: solvane_rules::endgame::TargetDebuffs,
    ) -> EngineResult<Self> {
        Ok(CombatHud {
            levels: Default::default(),
            skin: UiSkin::load(ui_dir.join("skin.json"))?,
            icons: BTreeMap::new(),
            dir: ui_dir.to_path_buf(),
            log: vec![],
            calm_s: 99.0,
            was_meditating: false,
            portrait: RETICLE.into(),
            portraits: Portraits::load(ui_dir, looks),
            windows: crate::top_bar::Window::ALL.map(|w| w.icon()).into(),
            hide_out_of_combat: hide_list(ui_dir),
            target_debuffs,
        })
    }

    /// Prefer the player's own painting over the one for their people.
    pub fn set_player_portrait(&mut self, model: Option<&str>, people: &str) {
        self.portrait = model
            .and_then(|m| self.portraits.players.get(m))
            .map_or_else(
                || self.portraits.target(None, None, Some(people)),
                String::as_str,
            )
            .to_owned();
    }

    /// Prime the skin's procedural textures on the loading frame. Its cache
    /// keys include the design scale. The first cooldown otherwise paints
    /// the frost from scratch on the very frame a summon arrives.
    pub fn warm_combat(&self, frame: &Frame) {
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let off = pos2(-3000.0, -3000.0);
        // The player frame adds the crescent gauge materials, even at rest.
        ui.portrait(
            "warm_player",
            off,
            &Portrait {
                radius: PLAYER_RADIUS,
                health: 1.0,
                power: Some(1.0),
                ..Default::default()
            },
        );
        ui.hotbar(
            "warm_cooldown",
            &Hotbar {
                center: off,
                radius: 1500.0,
                spread_deg: 1.4,
                slots: &[AbilitySlot {
                    cooldown_left: 1.0,
                    cooldown_total: 2.0,
                    usable: true,
                    ..Default::default()
                }],
                gcd: 0.0,
                cast: None,
            },
        );
        ui.log(Rect::from_min_size(off, vec2(360.0, 150.0)), &[]);
        ui.target(
            "warm_target",
            off,
            &Target {
                health: 1.0,
                ..Default::default()
            },
        );
    }

    /// The two skins have separate texture caches. Keep the menu and pet
    /// images on the same skin that draws their medallions.
    fn entry_paths(&self, class: &str, known: &[String]) -> (Vec<&str>, Vec<&str>) {
        let combat = self
            .portraits
            .people
            .values()
            // Creature paintings still load on demand.
            .chain(self.portraits.players.values())
            .map(String::as_str)
            .chain([RETICLE, BEADS])
            .chain(known.iter().filter_map(|id| self.icon_path(class, id)))
            .collect();
        let mut menu: Vec<&str> = self.windows.iter().map(String::as_str).collect();
        for path in crate::pet_ui::PetUi::images().chain(crate::voice_ui::IMAGES) {
            menu.push(path);
        }
        (combat, menu)
    }

    /// Poll both batches every loading frame so one never waits for the
    /// other to finish. No file lookups or decoding here.
    pub fn poll_art(
        &self,
        frame: &Frame,
        menu_skin: &UiSkin,
        class: &str,
        known: &[String],
    ) -> EngineResult<bool> {
        let (combat, menu) = self.entry_paths(class, known);
        let combat_ready = frame
            .ui
            .skin(&self.skin, frame.time)
            .poll_preload(&combat)?;
        let menu_ready = frame.ui.skin(menu_skin, frame.time).poll_preload(&menu)?;
        Ok(combat_ready && menu_ready)
    }

    /// A few words beside the pointer, which is at `px` of the window.
    pub fn beside_pointer(&self, frame: &Frame, px: Vec2, words: &str) {
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        if !ui.page_open() {
            let at = px * (ui.size().y / frame.height as f32);
            crate::key_caps::draw(&ui, pos2(at.x + 22., at.y + 6.), words, "small");
        }
    }

    pub fn say(&mut self, line: String, tone: Tone) {
        self.log.push((line, tone));
        if self.log.len() > 60 {
            self.log.remove(0);
        }
    }

    /// A target status's icon: its class ability's, else the one its tags pick.
    pub fn status_icon(&self, d: &crate::view::TargetStatus) -> String {
        d.ability
            .as_ref()
            .and_then(|(class, id)| self.icon(class, id))
            .unwrap_or_else(|| format!("icons/abilities/status/{}.webp", d.status_icon))
    }

    /// Resolve file names during play preparation, including those of later
    /// levels and other party members whose effects may appear on a target.
    pub fn index_icons(
        &mut self,
        items: &crate::items_look::ItemLooks,
        rules: &solvane_rules::load::Rules,
    ) {
        self.icons.clear();
        let mut add = |class: &str, ability: &str| {
            let path = items.ability_path(&self.dir, class, ability);
            if let Some(path) = path {
                self.icons
                    .entry(class.to_owned())
                    .or_default()
                    .insert(ability.to_owned(), path);
            }
        };
        for class in rules.classes.values() {
            for ability in &class.abilities {
                add(&class.id, &ability.id);
            }
            for utility in &class.utilities {
                add(&class.id, &utility.id);
            }
        }
        for ability in &rules.gm.abilities {
            add("gm", &ability.id);
        }
    }

    fn icon_path(&self, class: &str, ability: &str) -> Option<&str> {
        let class = if ability.starts_with("gm_") {
            "gm"
        } else {
            class
        };
        self.icons.get(class)?.get(ability).map(String::as_str)
    }

    /// The icon of `ability` (relative to the ui folder), as the HUD shows it.
    pub fn icon(&self, class: &str, ability: &str) -> Option<String> {
        self.icon_path(class, ability).map(str::to_owned)
    }

    /// Draws the HUD; returns what was clicked.
    /// The numbers rising from whoever was hit or healed
    /// ([`crate::numbers`]): the amount, and under it a short name of the
    /// cause. `world` says where each is on the screen. Returns how many
    /// were in view.
    pub fn numbers(&self, frame: &Frame, world: &World, numbers: &Numbers) -> usize {
        if numbers.is_empty() {
            return 0;
        }
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = ui.size();
        let mut drawn = 0;
        for s in numbers.now() {
            let Some(p) = world.screen_point(s.at, size.x, size.y) else {
                continue;
            };
            if p.x < -60.0 || p.x > size.x + 60.0 || p.y < -40.0 || p.y > size.y + 40.0 {
                continue;
            }
            let n = s.number;
            let (style, color) = match (n.kind, n.crit) {
                // A blow or spell that did nothing says so in pale blue.
                _ if n.word => ("float_number", "glass"),
                (NumberKind::Heal, crit) => {
                    (if crit { "float_crit" } else { "float_number" }, "good")
                }
                (NumberKind::Taken, crit) => {
                    (if crit { "float_crit" } else { "float_number" }, "bad")
                }
                (NumberKind::Dealt, true) => ("float_crit", "gold"),
                (NumberKind::Dealt, false) => ("float_number", "text"),
            };
            // Numbers that landed together stand beside each other, the
            // outer ones a little higher.
            let lane = n.lane as f32;
            // Over a foe's nameplate (its text is about this tall); beside
            // the player's own chest.
            let lift = if n.own { 0.0 } else { 34.0 };
            let at = pos2(p.x + lane * 80.0, p.y - lift - lane.abs() * 12.0);
            let color = ui.skin().color(color);
            let r = ui.label_colored(
                at,
                Align2::CENTER_BOTTOM,
                &n.amount,
                style,
                fade(color, s.alpha),
            );
            let mut below = r.bottom() - 3.0;
            if !n.cause.is_empty() {
                let c = ui.label_colored(
                    pos2(at.x, below),
                    Align2::CENTER_TOP,
                    &n.cause,
                    "float_cause",
                    fade(color, s.alpha * 0.9),
                );
                below = c.bottom() - 2.0;
            }
            // What resistance took off it (pale blue) or a weakness added (orange).
            if let Some(text) = n.note.text() {
                let tone = match n.note {
                    Note::Vulnerable(_) => "hit",
                    _ => "glass",
                };
                ui.label_colored(
                    pos2(at.x, below),
                    Align2::CENTER_TOP,
                    &text,
                    "float_cause",
                    fade(ui.skin().color(tone), s.alpha * 0.95),
                );
            }
            drawn += 1;
        }
        drawn
    }

    pub fn draw(&mut self, frame: &Frame, input: &HudInput) -> HudOut {
        let v = input.combat;
        let meditating = v.meditation == Some(true);
        if meditating != self.was_meditating {
            self.was_meditating = meditating;
            if meditating {
                self.say("You meditate to recover your reserves.".into(), Tone::Heal);
            } else {
                self.say("Your meditation ends.".into(), Tone::Quiet);
            }
        }
        let class_id = input.class_id;
        let held = input.held;
        let mut out = HudOut::default();
        let dt = frame.dt;
        self.calm_s = if v.in_combat { 0.0 } else { self.calm_s + dt };
        // Parts `data/ui.json` hides out of combat stay a while after it.
        let show_party = shown(self.calm_s, &self.hide_out_of_combat, "party_frames");
        let show_tot = shown(self.calm_s, &self.hide_out_of_combat, "target_of_target");
        let icons: Vec<Option<String>> = v
            .slots
            .iter()
            .map(|s| self.icon(class_id, &s.ability))
            .collect();
        let buff_icons: Vec<String> = v
            .buffs
            .iter()
            .map(|b| {
                b.ability
                    .as_ref()
                    .and_then(|(class, a)| self.icon(class, a))
                    .unwrap_or_else(|| "img/ab_ward_of_courage.webp".into())
            })
            .collect();
        let debuff_icons: Vec<String> = v
            .target
            .iter()
            .flat_map(|t| &t.debuffs)
            .map(|d| self.status_icon(d))
            .collect();
        let target_image = v.target.as_ref().map(|t| {
            if t.unit == v.unit {
                return self.portrait.as_str();
            }
            self.portraits.target(
                input.target_model,
                t.creature.as_ref().map(|(id, _)| id.as_str()),
                t.people.as_deref().or(input.target_people),
            )
        });
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let w = ui.size().x;
        let cx = w * 0.5;

        // The player.
        let subtitle = format!("{} · level {}", v.class, v.level);
        let me = ui.portrait(
            "me",
            pos2(104.0, 104.0),
            &Portrait {
                image: Some(self.portrait.as_str()),
                radius: PLAYER_RADIUS,
                health: v.health,
                power: v.power,
                name: &v.name,
                subtitle: &subtitle,
                threat: v.threatened,
                label: LabelSide::Below,
            },
        );
        if me.clicked {
            out.target = Some(v.unit);
        }
        Self::draw_meditation(v, &ui, &mut out, input);
        Self::draw_recovery(v, &ui);

        self.draw_party(show_party, input, v, &ui, &mut out);

        self.draw_target(v, &ui, cx, target_image, show_tot, &debuff_icons, input.aura);

        Self::draw_buffs(v, &buff_icons, input, &ui, &mut out);

        // The ability arc and the cast bar on it.
        let slots: Vec<AbilitySlot> = input
            .bar
            .iter()
            .enumerate()
            .map(|(i, at)| {
                let key = input.keys.get(i).copied().unwrap_or("");
                let pressed = held.get(i).copied().unwrap_or(false);
                match at.and_then(|j| v.slots.get(j).map(|s| (j, s))) {
                    Some((j, s)) => AbilitySlot {
                        image: icons[j].as_deref(),
                        key,
                        cooldown_left: s.cooldown_left,
                        cooldown_total: s.cooldown_total.max(0.1),
                        usable: s.usable,
                        pressed,
                        active: s.active,
                    },
                    // An empty socket: dark glass with its key.
                    None => AbilitySlot {
                        image: None,
                        key,
                        cooldown_left: 0.0,
                        cooldown_total: 0.1,
                        usable: false,
                        pressed: false,
                        active: false,
                    },
                }
            })
            .collect();
        let spread = arc_spread(slots.len());
        let bar = ui.hotbar(
            "abilities",
            &Hotbar {
                center: pos2(cx, ARC_Y),
                radius: ARC_R,
                spread_deg: spread,
                slots: &slots,
                // No global cooldown in Solvane: abilities wait only on their own.
                gcd: 0.0,
                cast: v.cast.as_ref().map(|(n, p)| (n.as_str(), *p)),
            },
        );
        out.ability = bar.clicked;
        out.ability_details = bar.secondary_clicked;
        Self::draw_lesson(&ui, input, spread, cx);
        Self::draw_bar_ends(spread, cx, input, &ui, &mut out, v, &bar);
        self.draw_breath_and_xp(v, cx, &ui);

        let seats = if show_party { input.party.len() + input.away.len() } else { 0 };
        out.left_column = (!self.draw_log(&ui)).then(|| left_column(seats));

        // The bags, bottom right (I or B opens them too).
        let bags = ui.round_button(
            "bags",
            ui.at(Anchor::BottomRight, vec2(80.0, 96.0)),
            40.0,
            Glyph::Bag,
            "Bags  I",
        );
        out.bags = bags.clicked;

        Self::draw_notices(input, cx, &ui);
        out
    }

    /// The meditation toggle beside the player's portrait.
    fn draw_meditation(v: &CombatView, ui: &SkinUi<'_>, out: &mut HudOut, input: &HudInput<'_>) {
        if let Some(on) = v.meditation {
            // Just outside the mana crescent. Keep the portrait's self-target click.
            let (at, radius) = MEDITATE;
            let hit = ui.round_toggle("meditate", at, radius, Glyph::Image(BEADS), "", on);
            out.meditate = hit.clicked;
            if hit.hovered {
                ui.tooltip(
                    "meditate-tip",
                    at + vec2(28.0, -30.0),
                    &Tooltip {
                        title: if on { "End meditation" } else { "Meditate" },
                        title_color: None,
                        lines: &[
                            ("Sit: health and reserves recover 50% faster.", "quiet"),
                            ("Moving, casting or fighting ends it.", "quiet"),
                            (&format!("Click, press {} or type /sit", input.sit_key), "quiet"),
                        ],
                        width: 280.0,
                    },
                );
            }
        }
    }

    /// Recovery chevrons beside the player's crescents, and the class's pips.
    fn draw_recovery(v: &CombatView, ui: &SkinUi<'_>) {
        // Recovery: a stack of chevrons beside each crescent, lit by how
        // fast health (left, red) and the main pool (right, blue) refill.
        let gauges = [
            (&v.recovery.hp, pos2(20.0, 100.0), "health", "hp"),
            (&v.recovery.pool, pos2(190.0, 92.0), "power", "pool"),
        ];
        for (g, at, color, key) in gauges {
            let Some(g) = g else { continue };
            let ink = if g.per_second < 0. { "bad" } else if g.per_second > 0. { "good" } else { "brass_hi" };
            let edge = if key == "hp" { 40. } else { 173. };
            ui.label_colored(pos2(edge, 25.), Align2::CENTER_CENTER,
                &crate::recovery_view::rate(g.per_second), "number", ui.skin().color(ink));
            let hit = ui.rate_chevrons(
                ("recovery", key),
                at,
                &RateChevrons {
                    color,
                    level: g.level.min(crate::recovery_view::CHEVRONS as f32),
                    count: crate::recovery_view::CHEVRONS,
                    boosted: g.boosted,
                    idle: g.idle,
                },
            );
            if hit.hovered {
                let lines: Vec<(&str, &str)> =
                    g.lines.iter().map(|(t, st)| (t.as_str(), *st)).collect();
                ui.tooltip(
                    ("recovery-tip", key),
                    at + vec2(18.0, -20.0),
                    &Tooltip {
                        title: &g.title,
                        title_color: None,
                        lines: &lines,
                        width: 300.0,
                    },
                );
            }
        }
        if let Some((name, have, max)) = &v.pips {
            if *max <= MAX_PIPS as f32 {
                ui.pips(
                    pos2(104.0, 236.0),
                    max.round() as usize,
                    have.floor() as usize,
                );
            } else {
                // Too many points for a row of pips (Ranger Focus has 100):
                // a short notched bar with the pool's name.
                let r = Rect::from_center_size(pos2(104.0, 236.0), vec2(120.0, 6.0));
                ui.notched_bar(r, have / max.max(1.0), 10);
                ui.label_colored(
                    r.center_bottom() + vec2(0.0, 6.0),
                    Align2::CENTER_TOP,
                    name,
                    "small",
                    ui.skin().color("text_dim"),
                );
            }
        }
    }

    /// The other seats of the party and the pet below the player.
    fn draw_party(&self, show_party: bool, input: &HudInput<'_>, v: &CombatView, ui: &SkinUi<'_>, out: &mut HudOut) {
        // Three other seats below the player. Keep chat clear at y = 560.
        // A pet has its own controls and never consumes a player seat.
        if show_party {
            for (i, m) in input.party.iter().enumerate() {
                let row = party_row(i);
                let centre = row.center().y;
                let selected = v.target.as_ref().is_some_and(|t| t.unit == m.unit);
                let (hp, max_hp) = m.hp;
                let hit = ui.hit_rect(("party-row", m.unit), row);
                let face = ui.portrait(
                    ("party", m.unit),
                    pos2(65., centre),
                    &Portrait {
                        image: Some(self.portraits.target(None, None, Some(&m.people))),
                        radius: 23.,
                        health: if m.dead { 0. } else { hp / max_hp.max(1.) },
                        power: m.power.map(|p| p.fraction()),
                        name: "",
                        subtitle: "",
                        threat: m.threatened,
                        label: LabelSide::Hidden,
                    },
                );
                let panel = Rect::from_min_max(pos2(113., centre - 39.), pos2(row.max.x, centre + 39.));
                ui.glass_panel(panel, [8.; 4]);
                let left = |dy| pos2(panel.min.x + 10., centre + dy);
                let right = |dy| pos2(panel.max.x - 10., centre + dy);
                let accent = ui.skin().color(if selected || hit.hovered || face.hovered { "frost" } else { "brass_hi" });
                // A companion's orders button, or a friend's voice sign
                // (`voice_ui`), takes the top right corner.
                let room = panel.width() - 46.;
                let name = hud_name(ui, &m.name, room);
                ui.label_colored(left(-26.), Align2::LEFT_CENTER, &name, "name", accent);
                ui.label(left(-9.), Align2::LEFT_CENTER, &m.subtitle, "small");
                let health = if m.dead { "Fallen".to_string() } else {
                    format!("{:.0} / {:.0}", hp.ceil(), max_hp.ceil())
                };
                let red = ui.skin().color("health_hi");
                ui.label_colored(left(8.), Align2::LEFT_CENTER, "HP", "number", red);
                ui.label_colored(right(8.), Align2::RIGHT_CENTER, &health, "number", red);
                if let Some(power) = m.power {
                    let blue = ui.skin().color("power_hi");
                    let label = crate::augment_ui::resource_name(power.kind);
                    let value = format!("{:.0} / {:.0}", power.current.floor(), power.max.floor());
                    ui.label_colored(left(25.), Align2::LEFT_CENTER, label, "number", blue);
                    ui.label_colored(right(25.), Align2::RIGHT_CENTER, &value, "number", blue);
                }
                if hit.clicked || face.clicked {
                    out.target = Some(m.unit);
                }
                if m.companion {
                    let open = input.companion_open == Some(m.unit);
                    let orders = ui.round_toggle(
                        ("party-orders", m.unit),
                        orders_button(row),
                        11.,
                        Glyph::Text("..."),
                        "",
                        open,
                    );
                    if orders.clicked || hit.secondary_clicked || face.secondary_clicked {
                        out.companion = Some(m.unit);
                    }
                    if orders.hovered {
                        if let Some(p) = ui.pointer() {
                            ui.tooltip(
                                ("party-orders-tip", m.unit),
                                p + vec2(14., 20.),
                                &Tooltip {
                                    title: &m.name,
                                    title_color: None,
                                    lines: &[("Orders, details and parting ways.", "tip"), ("Right-click the frame works too.", "tip")],
                                    width: 250.,
                                },
                            );
                        }
                    }
                }
            }
            // Fallen companions keep a dimmed seat with their return time.
            for (k, a) in input.away.iter().enumerate() {
                let i = input.party.len() + k;
                if i >= 3 {
                    break;
                }
                let row = party_row(i);
                let centre = row.center().y;
                ui.portrait(
                    ("away", k),
                    pos2(65., centre),
                    &Portrait {
                        image: Some(self.portraits.target(None, None, Some(&a.people))),
                        radius: 23.,
                        health: 0.,
                        power: None,
                        name: "",
                        subtitle: "",
                        threat: false,
                        label: LabelSide::Hidden,
                    },
                );
                let dim = ui.skin().color("text_dim");
                let left = |dy| pos2(113. + 10., centre + dy);
                ui.label_colored(left(-18.), Align2::LEFT_CENTER, &a.name, "name", fade(dim, 0.8));
                ui.label_colored(left(0.), Align2::LEFT_CENTER, &a.subtitle, "small", fade(dim, 0.8));
                let s = a.returns_in_s.max(0.).ceil() as u32;
                let back = format!("Fell · back in {}m {:02}s", s / 60, s % 60);
                ui.label_colored(left(18.), Align2::LEFT_CENTER, &back, "small", dim);
            }
        }
    }

    /// The target's portrait, its cast and the target of the target.
    fn draw_target(&self, v: &CombatView, ui: &SkinUi<'_>, cx: f32, target_image: Option<&str>, show_tot: bool, debuff_icons: &Vec<String>, aura: &dyn Fn(UnitId, &str) -> Vec<String>) {
        // The target.
        if let Some(t) = &v.target {
            let sub = target_subtitle(t);
            let [r, g, b] = t.con.srgb();
            ui.target(
                "target",
                pos2(cx, TARGET_Y),
                &Target {
                    name: &t.name,
                    name_color: Some(Color32::from_rgb(r, g, b)),
                    name_look: t.look,
                    subtitle: &sub,
                    image: target_image,
                    health: t.health,
                    cast: t.cast.as_ref().map(|(n, p)| (n.as_str(), *p)),
                    target_of_target: t.target_of_target.as_deref().filter(|_| show_tot),
                    astrolabe: None,
                    toward_deg: t.toward_deg,
                    dead: t.dead,
                },
            );
            // Its debuffs and damage over time, in a row under the health
            // bar: the player's own lit warm, the rest cool.
            if !t.dead && !t.debuffs.is_empty() {
                let cfg = &self.target_debuffs;
                let stacks: Vec<String> =
                    t.debuffs.iter().map(|d| format!("x{}", d.stacks)).collect();
                let row: Vec<Buff> = t
                    .debuffs
                    .iter()
                    .zip(debuff_icons)
                    .zip(&stacks)
                    .map(|((d, img), n)| Buff {
                        image: img,
                        left: d.left,
                        total: d.total.max(0.1),
                        warm: d.mine,
                        label: (d.stacks > 1).then_some(n.as_str()),
                    })
                    .collect();
                let start = pos2(
                    cx - (row.len() as f32 - 1.0) * cfg.spacing * 0.5,
                    TARGET_Y + cfg.below,
                );
                if let Some(i) = ui.buffs("target-debuffs", start, cfg.spacing, &row) {
                    let d = &t.debuffs[i];
                    let kind = if d.dot { "Damage over time" } else { "Debuff" };
                    let left = time_left(d.left);
                    let by = format!("From {}", if d.mine { "you" } else { d.caster.as_str() });
                    let does = aura(t.unit, &d.status);
                    let mut lines = vec![(kind, "quiet")];
                    lines.extend(does.iter().map(|l| (l.as_str(), "tip")));
                    lines.extend([(by.as_str(), "quiet"), (left.as_str(), "quiet")]);
                    ui.tooltip(
                        ("target-debuff-tip", i),
                        start + vec2(i as f32 * cfg.spacing + 30.0, 30.0),
                        &Tooltip {
                            title: &d.name,
                            title_color: None,
                            lines: &lines,
                            width: AURA_TIP_W,
                        },
                    );
                }
            }
        }
    }

    /// Buffs and debuffs, left of the minimap (`BuffRows`), with their tooltips.
    fn draw_buffs(v: &CombatView, buff_icons: &Vec<String>, input: &HudInput<'_>, ui: &SkinUi<'_>, out: &mut HudOut) {
        let buffs: Vec<Buff> = v
            .buffs
            .iter()
            .zip(buff_icons)
            .map(|(b, img)| Buff {
                image: img,
                left: b.left,
                total: b.total.max(0.1),
                warm: b.good,
                label: None,
            })
            .collect();
        if !buffs.is_empty() {
            let hit = BuffRows::of(ui.size().x).draw(ui, &buffs);
            // A click ends one's own buff (invisibility before a pull, a
            // song); a foe's debuff stays. The tooltip says which.
            out.cancel_buff = hit.clicked.filter(|i| v.buffs[*i].can_end);
            if let Some(i) = hit.hovered {
                let b = &v.buffs[i];
                let left = time_left(b.left);
                let how = if b.can_end {
                    Some("Click to end it")
                } else {
                    (b.good && b.left.is_none()).then_some("Always with you")
                };
                let does = (input.aura)(v.unit, &b.status);
                let ends = b.hiding.map(|h| hiding_ends(h, input.walk_key) + ".");
                let from = b.from.as_ref().map(|n| format!("From {n}"));
                let mut lines: Vec<(&str, &str)> = does.iter().map(|l| (l.as_str(), "tip")).collect();
                lines.extend(ends.as_deref().map(|l| (l, "tip")));
                lines.extend(from.as_deref().map(|l| (l, "quiet")));
                lines.push((left.as_str(), "quiet"));
                lines.extend(how.map(|l| (l, "quiet")));
                ui.tooltip(
                    ("buff-tip", i),
                    hit.hovered_at + vec2(-120.0, 44.0),
                    &Tooltip {
                        title: &b.name,
                        title_color: None,
                        lines: &lines,
                        width: AURA_TIP_W,
                    },
                );
            }
        }
    }

    /// The ends of the ability arc: which bar is shown, auto-attack, and the slot's tooltip.
    fn draw_lesson(ui: &SkinUi<'_>, input: &HudInput<'_>, spread: f32, cx: f32) {
        let Some(cue) = &input.cue else { return };
        let i = cue.socket;
        let Some(slot) = input.bar[i].and_then(|j| input.combat.slots.get(j)) else { return };
        let key = input.keys.get(i).copied().unwrap_or("");
        let step = 2. * spread / (input.bar.len() - 1).max(1) as f32;
        let angle = (step * i as f32 - spread).to_radians();
        let at = pos2(cx, ARC_Y) + vec2(angle.sin(), -angle.cos()) * ARC_R;
        let gold = fade(ui.skin().color("brass_hi"), cue.alpha);
        let text = format!("[{key}]  {}", slot.name);
        ui.label_colored(at - vec2(0., 82.), Align2::CENTER_CENTER, cue.description, "body", gold);
        ui.label_colored(at - vec2(0., 58.), Align2::CENTER_CENTER, &text, "name", gold);
        ui.label_colored(at - vec2(0., 39.), Align2::CENTER_CENTER, "▼", "number", gold);
    }

    fn draw_bar_ends(spread: f32, cx: f32, input: &HudInput<'_>, ui: &SkinUi<'_>, out: &mut HudOut, v: &CombatView, bar: &engine::ui_skin::HotbarHit) {
        // Which bar is shown, at the arc's left end; clicking it shows the other.
        {
            let a = -(spread + PLAQUE_PAST).to_radians();
            let at = pos2(cx, ARC_Y) + vec2(a.sin(), -a.cos()) * ARC_R;
            let numeral = if input.bar_no == 0 { "I" } else { "II" };
            let hit = ui.round_button(
                "bar-switch",
                at,
                PLAQUE_R,
                Glyph::Text(numeral),
                input.switch_key,
            );
            if hit.clicked {
                out.switch_bar = true;
            }
            if hit.hovered {
                ui.tooltip(
                    "bar-switch-tip",
                    at + vec2(-40.0, -130.0),
                    &Tooltip {
                        title: &format!("Bar {numeral} of II"),
                        title_color: None,
                        lines: &[(&format!("Switch bars: {}", input.switch_key), "quiet")],
                        width: 220.0,
                    },
                );
            }
        }
        // Auto-attack, at the arc's right end (mirroring the plaque): crossed
        // swords, lit while the player swings by themselves
        // (auto-attack/reference/paintover-on.webp).
        {
            let a = (spread + 4.6_f32).to_radians();
            let at = pos2(cx, ARC_Y) + vec2(a.sin(), -a.cos()) * ARC_R;
            let hit = ui.round_toggle(
                "auto-attack",
                at,
                28.0,
                Glyph::Swords,
                input.auto_key,
                v.auto_attack,
            );
            if hit.clicked {
                out.auto_attack = true;
            }
            if hit.hovered {
                let state = if v.auto_attack {
                    "On: you swing at your target by yourself"
                } else {
                    "Off: you swing only with abilities"
                };
                ui.tooltip(
                    "auto-attack-tip",
                    at + vec2(-200.0, -150.0),
                    &Tooltip {
                        title: "Auto-attack",
                        title_color: None,
                        lines: &[
                            (state, "quiet"),
                            (&format!("Click or press {}", input.auto_key), "quiet"),
                        ],
                        width: 260.0,
                    },
                );
            }
        }
        if let Some(i) = bar
            .hovered
            .and_then(|i| input.bar.get(i).copied().flatten())
        {
            let s = &v.slots[i];
            let q = format!(
                "{} · {}{}",
                if s.cast_s > 0.0 {
                    format!("{} s cast", s.cast_s)
                } else {
                    "Instant".into()
                },
                if s.cooldown_total > 0.0 {
                    format!("{} s cooldown", s.cooldown_total)
                } else {
                    "no cooldown".into()
                },
                if s.range_m > 6.0 {
                    format!(" · {} m", s.range_m)
                } else {
                    String::new()
                }
            );
            let mut lines = vec![(q.as_str(), "quiet")];
            if !s.description.is_empty() {
                lines.push((s.description.as_str(), "tip"));
            }
            let forecast = (input.pet_preview)(&s.ability);
            if let Some((text, tone)) = &forecast {
                lines.push((text.as_str(), *tone));
            }
            let ends = s.hiding.map(|h| hiding_ends(h, input.walk_key) + ".");
            lines.extend(ends.as_deref().map(|l| (l, "tip")));
            ui.tooltip(
                ("ability", i),
                bar.hovered_at + vec2(-130.0, -190.0),
                &Tooltip {
                    title: &s.name,
                    title_color: None,
                    lines: &lines,
                    width: 280.0,
                },
            );
        }
    }

    /// Breath under water, the experience notches and the auto-attack glow.
    fn draw_breath_and_xp(&self, v: &CombatView, cx: f32, ui: &SkinUi<'_>) {
        // Breath, while it is not full: a bar over the ability arc that
        // empties under water and turns red as it runs out.
        if let Some(b) = v.breath {
            let r = Rect::from_center_size(pos2(cx, BREATH_BAR_Y), vec2(BREATH_BAR_W, 8.0));
            ui.notched_bar(r, b, 10);
            ui.label_colored(
                r.left_center() - vec2(10.0, 0.0),
                Align2::RIGHT_CENTER,
                "Breath",
                "small",
                ui.skin().color(if b < 0.25 { "bad" } else { "good" }),
            );
        }
        // Experience under the arc: ten notches, a word for the Ashen debt
        // beside it, the numbers on hover.
        let xp_bar = Rect::from_center_size(pos2(cx, XP_BAR_Y), vec2(XP_BAR_W, 6.0));
        ui.notched_bar(xp_bar, v.xp.fill(), 10);
        if v.xp.debt > 0.5 {
            ui.label_colored(
                xp_bar.right_center() + vec2(10.0, 0.0),
                Align2::LEFT_CENTER,
                "Ashen debt",
                "small",
                ui.skin().color("bad"),
            );
        }
        let mut hover = xp_bar.expand2(vec2(4.0, 8.0));
        if let Some(label) = self.levels.label {
            ui.label_colored(
                xp_bar.left_center() - vec2(10.0, 0.0),
                Align2::RIGHT_CENTER,
                label,
                "small",
                ui.skin().color("brass_hi"),
            );
            hover.min.x -= 100.;
        }
        if ui.pointer().is_some_and(|p| hover.contains(p)) {
            let title = format!("Level {}", v.xp.level);
            let progress = if v.xp.need > 0.0 {
                format!(
                    "{} / {} experience ({:.0}%)",
                    thousands(v.xp.xp),
                    thousands(v.xp.need),
                    v.xp.fill() * 100.0
                )
            } else {
                "The highest level".into()
            };
            let debt = format!(
                "Ashen debt: {} (half of every gain pays it)",
                thousands(v.xp.debt)
            );
            let mut lines = vec![(progress.as_str(), "quiet")];
            if v.xp.debt > 0.5 {
                lines.push((debt.as_str(), "tip"));
            }
            lines.extend(self.levels.lines.iter().map(|line| (line.as_str(), "tip")));
            ui.tooltip(
                "xp",
                pos2(cx - 210.0, XP_BAR_Y - 72.0 - 24.0 * lines.len() as f32),
                &Tooltip {
                    title: &title,
                    title_color: None,
                    lines: &lines,
                    width: 420.0,
                },
            );
        }
        if v.auto_attack {
            ui.label(
                pos2(cx, 900.0 - 150.0),
                engine::egui::Align2::CENTER_CENTER,
                "Attacking",
                "small",
            );
        }
    }

    /// True while the player is reading the expanded combat log.
    fn draw_log(&self, ui: &SkinUi<'_>) -> bool {
        // The combat log is always there (systems/ENDGAME_UI.md).
        if !self.log.is_empty() {
            // A single kill can affect more factions than the short pane holds.
            // Hover the log to read the burst without covering the fight at rest.
            let mut rect = log_place(ui.size().x);
            let reading = ui.pointer().is_some_and(|p| rect.contains(p));
            if reading {
                rect.min.y -= 240.0;
                rect.max.x = 504.0;
            }
            let tail: Vec<(&str, &str)> = self
                .log
                .iter()
                .rev()
                .take(if reading { 20 } else { 7 })
                .rev()
                .map(|(t, tone)| (t.as_str(), tone.colour()))
                .collect();
            ui.log(rect, &tail);
            return reading;
        }
        false
    }

    /// The place name as one arrives, a refusal, auto-run and the controls at first.
    fn draw_notices(input: &HudInput<'_>, cx: f32, ui: &SkinUi<'_>) {
        // The place name as you arrive, a refusal, auto-run, the controls at first.
        if let Some(w) = input.walk {
            // (never behind the words of the defeat window)
            if let Some(b) = w.banner.as_ref().filter(|_| !input.combat.dead) {
                let a = b.alpha();
                let title = b.title.to_uppercase();
                let at = pos2(cx, BANNER_Y);
                ui.label_colored(
                    at,
                    Align2::CENTER_CENTER,
                    &title,
                    "banner",
                    fade(ui.skin().color("brass_hi"), a),
                );
                if let Some(sub) = &b.subtitle {
                    ui.label_colored(
                        at + vec2(0.0, 34.0),
                        Align2::CENTER_CENTER,
                        sub,
                        "banner_sub",
                        fade(ui.skin().color("text"), a),
                    );
                }
            }
            if let Some((msg, age)) = &w.refusal {
                ui.toast(pos2(cx, 900.0 * 0.62), msg, *age);
            }
            if w.pace == Pace::AutoRun {
                ui.label(
                    pos2(cx, 900.0 - 178.0),
                    Align2::CENTER_CENTER,
                    "Auto-run",
                    "small",
                );
            }
        }
    }
}


/// The arrival banner's title line (design units): below the third quest note, so a quest
/// line never lands on the place name (both show when a kill finishes a step on arrival).
pub const BANNER_Y: f32 = 360.0;

/// The line under the target's name: its level and rank word, or "Slain"
/// ("level 12 · Veteran"). The kind is left out: the name says it.
fn target_subtitle(t: &crate::view::TargetView) -> String {
    if t.dead {
        return "Slain".to_string();
    }
    match t.rank_word.as_str() {
        "" => format!("level {}", t.level),
        rank => format!("level {} · {rank}", t.level),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrival_banner_clears_the_quest_notes() {
        use crate::quest_ui::{NOTE_STEP, NOTE_TOP};
        // A toast is about 30 units tall, the banner title about 40.
        let notes_end = NOTE_TOP + 2.0 * NOTE_STEP + 15.0;
        assert!(BANNER_Y - 20.0 > notes_end, "banner {BANNER_Y} vs notes to {notes_end}");
        assert!(BANNER_Y + 34.0 + 12.0 < 900.0 * 0.62 - 15.0, "banner subtitle vs refusals");
    }

    #[test]
    fn every_line_of_the_log_has_a_colour_of_the_skin() {
        let skin = UiSkin::load(solvane_base::repo::game().join("ui/skin.json")).unwrap();
        for tone in Tone::ALL {
            skin.color(tone.colour());
            let asked = format!("colour {:?}", tone.colour());
            let unknown = engine::ui_skin::unknown_names();
            assert!(!unknown.iter().any(|n| n.starts_with(&asked)), "{tone:?}: {unknown:?}");
        }
    }

    #[test]
    fn entry_art_uses_the_drawing_paths_on_each_skin() {
        let root = solvane_base::repo::game();
        let rules = solvane_rules::test_rules();
        let looks =
            crate::encounters::CreatureLooks::load(&root.join("../data/looks/creatures.json"))
                .unwrap();
        let items =
            crate::items_look::ItemLooks::load(root.join("../data/looks/items.json")).unwrap();
        let mut hud =
            CombatHud::load(&root.join("ui"), &looks, rules.ui.target_debuffs.clone()).unwrap();
        hud.index_icons(&items, &rules);
        hud.set_player_portrait(None, "elf");
        let (combat, menu) = hud.entry_paths(
            "paladin",
            &["flash_of_dawn".into(), "gm_gate".into(), "unknown".into()],
        );
        assert!(combat.contains(&hud.portrait.as_str()));
        for path in [
            RETICLE,
            BEADS,
            &hud.icon("paladin", "flash_of_dawn").unwrap(),
            &hud.icon("paladin", "gm_gate").unwrap(),
        ] {
            assert!(combat.contains(&path));
            assert!(!menu.contains(&path));
        }
        assert!(!combat.iter().any(|path| path.contains("unknown")));
        for path in crate::pet_ui::PetUi::images() {
            assert!(menu.contains(&path));
            assert!(!combat.contains(&path));
        }
        for window in crate::top_bar::Window::ALL {
            assert!(menu.contains(&window.icon().as_str()));
        }
        // The play loop cannot switch back to synchronous image reads.
        let main = concat!(include_str!("main.rs"), include_str!("play_loop.rs"));
        assert!(main.contains(".index_icons("));
        assert!(main.contains(".poll_art("));
        assert!(!main.contains(".preload("));
        assert!(!include_str!("pet_ui.rs").contains(".preload("));
        let hud = include_str!("combat_hud.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!hud.contains(".preload("));
    }

    #[test]
    fn recruiting_after_a_quiet_minute_still_shows_the_group() {
        let hide = hide_list(&solvane_base::repo::game().join("ui"));
        assert!(shown(11.9, &hide, "target_of_target"));
        assert!(!shown(12., &hide, "target_of_target"));
        for calm in [0., 12., 60., 99.] {
            assert!(shown(calm, &hide, "party_frames"));
        }
    }

    #[test]
    fn the_target_frame_stays_under_the_top_bar() {
        // How far above the frame's centre its portrait reaches, pointer
        // included (Engine `Target`: portrait 34 below the centre, tip 62 out).
        const TARGET_REACH_UP: f32 = 62.0 - 34.0;
        // The bar's buttons, and their key letters under them (about 14 high).
        let bar = crate::top_bar::layout(9, 1600.0);
        let keys_end = bar.at(0).y + bar.radius + 3.0 + 14.0;
        assert!(TARGET_Y - TARGET_REACH_UP > keys_end + 2.0, "{keys_end}");
        // Its debuffs stay above the refusal line.
        assert!(TARGET_Y + 150.0 + 30.0 < 900.0 * 0.62 - 15.0);
    }

    // Pages take the screen (Engine `ui.window`), so only what stays beside
    // the HUD while one plays can collide.
    #[test]
    fn panels_keep_off_the_hud_and_each_other() {
        for width in [1200., 1440., 1600., 2100.] {
            let s = vec2(width, 900.);
            let mid = width * 0.5;
            let at = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
            let hud = [
                ("player", at(0., 0., 214., 250.)),
                ("target", at(mid - 172., 68., mid + 172., TARGET_Y + 180.)),
                ("minimap", at(width - crate::world_map::MINIMAP_LEFT, 0., width, 280.)),
                ("hotbar", at(mid - arc_reach(), 730., mid + arc_reach(), 900.)),
                ("log", log_place(width)),
            ];
            assert!(width < 1400. || log_place(width).max.x < mid - arc_reach(), "log over the bar at {width}");
            let loot = crate::inventory_ui::loot_place(s, 92. + 4. * 64. + 70.);
            let pet = crate::pet_ui::bounds(s, None, false);
            let ask = crate::trade_ui::exchange_ui::ask_place(s);
            let mut panels = vec![("loot", loot), ("pet", pet), ("trade?", ask)];
            for row in 0..3 {
                let orders = crate::companion_ui::bounds(s, row);
                assert!(!orders.intersects(party_row(row)));
                assert!(orders.max.y <= 552., "over the chat's lines");
                panels.push(("orders", orders));
            }
            for (name, p) in &panels {
                assert!(Rect::from_min_size(Pos2::ZERO, s).contains_rect(*p), "{name} at {width}");
                for (part, r) in &hud {
                    assert!(!p.intersects(*r), "{name} over the {part} at {width}: {p:?} {r:?}");
                }
            }
            assert!(!loot.intersects(pet), "loot over the pet at {width}");
        }
    }

    #[test]
    fn buffs_stand_left_of_the_minimap_and_clear_of_the_target() {
        for width in [1200., 1440., 1600., 2100.] {
            let rows = BuffRows::of(width);
            assert!(rows.per_row >= 2, "{} at {width}", rows.per_row);
            assert!(rows.first.x + BuffRows::REACH <= width - crate::world_map::MINIMAP_LEFT);
            let last = rows.first.x - (rows.per_row - 1) as f32 * BuffRows::STEP;
            assert!(last - BuffRows::REACH >= width * 0.5 + 172., "over the target at {width}");
            // Three rows end above the lowest place of the loot window.
            assert!(rows.row(2).y + 45. < 284.);
        }
    }

    #[test]
    fn party_rows_clear_the_player_and_chat() {
        assert!(party_row(0).min.y > 250.);
        // The player's own voice sign stays with their portrait.
        let player = Rect::from_min_max(Pos2::ZERO, pos2(214., 250.));
        let own = crate::voice_ui::own_bounds();
        assert!(player.contains_rect(own));
        for (at, radius) in [MEDITATE, crate::field_guide::HELP] {
            assert!(!own.intersects(Rect::from_center_size(at, vec2(2. * radius, 2. * radius))));
        }
        for i in 1..3 {
            assert!(party_row(i - 1).max.y < party_row(i).min.y);
        }
        assert!(party_row(2).max.y < 560.);
    }

    #[test]
    fn big_numbers_get_commas() {
        assert_eq!(thousands(11825.4), "11,825");
        assert_eq!(thousands(999.0), "999");
        assert_eq!(thousands(1_234_567.0), "1,234,567");
    }

    #[test]
    fn target_portraits_use_the_actual_model_then_kind_or_people_then_a_reticle() {
        let root = solvane_base::repo::game();
        let looks =
            crate::encounters::CreatureLooks::load(&root.join("../data/looks/creatures.json"))
                .unwrap();
        let portraits = Portraits::load(&root.join("ui"), &looks);
        let missing: Vec<_> = looks
            .models
            .keys()
            .filter(|model| portraits.target(Some(model), None, None) == RETICLE)
            .collect();
        assert!(missing.is_empty(), "Missing model portraits {missing:?}");
        let image = |kind, variant: usize| {
            let model = &looks.models_of(kind).unwrap()[variant];
            portraits.target(Some(model), Some(kind), None)
        };
        assert_eq!(
            image("redjaw_scout", 0),
            "img/portraits/creatures/creature_redjaw_gnoll.webp"
        );
        assert_eq!(
            image("redjaw_scout", 1),
            "img/portraits/creatures/creature_redjaw_gnoll_ashpelt.webp"
        );
        assert_eq!(
            image("redjaw_pup", 0),
            "img/portraits/creatures/creature_redjaw_pup.webp"
        );
        for (model, expected) in [
            ("starter-boar-piglet", "starter-boar-piglet"),
            ("starter-field-rat", "starter-field-rat"),
            ("deep-den-rare", "grey-wolf"),
            ("starter-warthog-piglet", "starter-warthog-piglet"),
            ("creature_slate_gargoyle_v2", "creature_slate_gargoyle"),
            ("creature_canyon_scorpion_giant", "creature_canyon_scorpion"),
        ] {
            assert_eq!(
                portraits.target(Some(model), None, None),
                format!("img/portraits/creatures/{expected}.webp"),
                "{model}"
            );
        }
        assert_eq!(
            portraits.target(None, None, Some("elf")),
            "img/portraits/people/elf.webp"
        );
        assert_eq!(
            portraits.target(Some("guard#2"), None, Some("orc")),
            "img/portraits/people/orc.webp"
        );
        assert_eq!(
            portraits.target(Some("missing"), Some("missing"), None),
            RETICLE
        );
        assert_eq!(portraits.target(None, None, Some("missing")), RETICLE);
        assert!(root.join("ui").join(RETICLE).is_file());
    }
}
