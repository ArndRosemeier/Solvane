//! The augment book (K): learned class abilities on the left page, the chosen
//! one on the right with the augments on it and those that fit. Hovering an
//! augment shows what it does and the ability's new cast time and cost;
//! "Apply" asks once more with the old and new side by side, then the host
//! takes `respec.refund_s` + `respec.apply_s` out of a fight to make the change
//! (`host_augments.rs`, `systems/AUGMENTS.md`). Below the ability: the free
//! augments that fit and the runes in the bags that fit
//! (each set into one ability; taken out, it goes back to the bags).

mod mastery;

use crate::host::{Event, MasteryChoice};
use crate::intent::{Intent, PlayerId};
use crate::item_view::{rarity_name, rarity_rgb, rune_effect, rune_level_line, rune_price};
use engine::egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};
use solvane_rules::augments::{is_rune_pick, pick_augment, pick_make, ranks, AugmentDef, Picks};
use solvane_rules::inventory::{Goods, Inventory, Thing};
use solvane_rules::data::{Ability, Rarity, Resource};
use solvane_rules::Rules;
use solvane_rules::sheet::Sheet;
use crate::spell_card::{self, PetInfo};
use crate::spell_text::{ability_details, costs, num, AbilityDetails};
use std::path::{Path, PathBuf};

/// A pool's name in words ("mana", "ley charge").
pub fn resource_name(r: Resource) -> &'static str {
    match r {
        Resource::Mana => "mana",
        Resource::Endurance => "endurance",
        Resource::Ki => "ki",
        Resource::Focus => "focus",
        Resource::Zeal => "zeal",
        Resource::Dread => "dread",
        Resource::Momentum => "momentum",
        Resource::Edge => "edge",
        Resource::LeyCharge => "ley charge",
        Resource::Hp => "health",
        Resource::Power => "power",
    }
}

/// "Cast 1.5 s, 8.0% mana" ("Instant" without a cast time, "free" without costs).
pub fn price_line(rules: &Rules, ab: &Ability, level: u32) -> String {
    let cast = cast_text(ab);
    format!("{cast}, {}", costs(rules, ab, level))
}

/// The sheet decides what is learned. Start previews from the class definitions
/// so mastery and the draft are each applied once, without the current augments.
pub fn abilities(rules: &Rules, class: &str, sheet: &Sheet) -> Vec<Ability> {
    rules.powers_by_level(class).into_iter()
        .filter(|a| sheet.abilities.iter().any(|known| known.id == a.id))
        .cloned()
        .collect()
}

/// The ability as it would be with `picks` (cast time and costs priced in).
pub fn with_picks(
    rules: &Rules,
    class: &str,
    ab: &Ability,
    picks: &[String],
) -> Option<Ability> {
    let main = rules
        .class(class)
        .ok()
        .and_then(|c| c.pools.first())
        .map(|p| p.resource);
    rules
        .augmented(class, ab, picks, main)
        .ok()
        .map(|(a, _)| a)
}

/// The runes in the bags (not the bank), one entry per kind with its count,
/// in the order first found.
pub fn carried_runes(rules: &Rules, inv: &Inventory) -> Vec<(Goods, u32)> {
    let mut out: Vec<(Goods, u32)> = vec![];
    for (_, s) in inv.cells() {
        let Some(s) = s else { continue };
        let Thing::Goods(g) = &s.thing else { continue };
        if rules.rune_augment(g).is_none() {
            continue;
        }
        match out.iter_mut().find(|(h, _)| h.id == g.id) {
            Some((_, n)) => *n += s.count,
            None => out.push((g.clone(), s.count)),
        }
    }
    out
}

/// What the tray under an ability offers: the free augments that fit it
/// and the runes this class may set into it, with how
/// many are left to add (bags, plus those it held before, less the draft).
pub fn tray<'r>(
    rules: &'r Rules,
    class: &str,
    ab: &Ability,
    runes: &[(Goods, u32)],
    old: &[String],
    draft: &[String],
) -> Vec<(String, &'r AugmentDef, Option<u32>)> {
    let mut out: Vec<(String, &AugmentDef, Option<u32>)> = fitting(rules, class, ab)
        .into_iter()
        .filter(|d| d.price.is_free())
        .map(|d| (d.id.clone(), d, None))
        .collect();
    let count = |v: &[String], pick: &str| v.iter().filter(|p| p.as_str() == pick).count() as u32;
    let mut picks: Vec<(String, u32)> = runes.iter().map(|(g, n)| (g.id.clone(), *n)).collect();
    for pick in old.iter().filter(|p| is_rune_pick(p)) {
        if !picks.iter().any(|(p, _)| p == pick) {
            picks.push((pick.clone(), 0));
        }
    }
    let mut found = vec![];
    for (pick, in_bags) in picks {
        let Some(g) = rules.pick_rune(&pick) else { continue };
        let Ok(def) = rules.usable_rune(class, &g) else { continue };
        if rules.augment_fits(class, ab, &def.id).is_err() {
            continue;
        }
        let left = (in_bags + count(old, &pick)).saturating_sub(count(draft, &pick));
        found.push((pick, def, Some(left)));
    }
    // By name, the strongest first.
    let strength = |pick: &str| rules.rune_strength(pick_make(pick));
    found.sort_by(|a, b| {
        (a.1.name.cmp(&b.1.name)).then_with(|| strength(&b.0).total_cmp(&strength(&a.0)))
    });
    out.extend(found);
    out
}

/// The augments of the class's pool that fit `ab`.
pub fn fitting<'r>(rules: &'r Rules, class: &str, ab: &Ability) -> Vec<&'r AugmentDef> {
    let pool = rules.augments.pools.get(class).cloned().unwrap_or_default();
    pool.iter()
        .filter(|id| rules.augment_fits(class, ab, id).is_ok())
        .filter_map(|id| rules.augment(id).ok())
        .collect()
}

/// Points not yet spent, with `ability`'s picks replaced by `draft` (a rune
/// takes one too: `Rules::takes_point`).
pub fn points_left(
    rules: &Rules,
    class: &str,
    level: u32,
    picks: &Picks,
    ability: &str,
    draft: &[String],
) -> i64 {
    let have = rules.augment_points(class, level).unwrap_or(0) as i64;
    let spent = rules.points_spent(
        (picks.iter())
            .filter(|(a, _)| a.as_str() != ability)
            .flat_map(|(_, v)| v),
    );
    have - spent as i64 - rules.points_spent(draft) as i64
}

/// "2 runes leave your bags, 1 comes back" for a change from `old` to `new`
/// ("" when no rune moves).
pub fn rune_moves(old: &[String], new: &[String]) -> String {
    let runes = |v: &[String]| {
        let mut v: Vec<String> = v.iter().filter(|p| is_rune_pick(p)).cloned().collect();
        v.sort();
        v
    };
    let (mut was, will) = (runes(old), runes(new));
    let mut set = 0;
    for p in will {
        match was.iter().position(|w| *w == p) {
            Some(i) => {
                was.remove(i);
            }
            None => set += 1,
        }
    }
    let n = |k: usize, one: &str, many: &str| match k {
        1 => format!("1 rune {one}"),
        _ => format!("{k} runes {many}"),
    };
    match (set, was.len()) {
        (0, 0) => String::new(),
        (s, 0) => n(s, "leaves your bags", "leave your bags"),
        (0, b) => n(b, "comes back to your bags", "come back to your bags"),
        (s, b) => format!(
            "{}, {}",
            n(s, "leaves your bags", "leave your bags"),
            n(b, "comes back", "come back")
        ),
    }
}

/// "Searing II, Hobbling" (or "none").
pub fn picks_text(rules: &Rules, picks: &[String]) -> String {
    let v: Vec<String> = ranks(picks)
        .iter()
        .map(|p| {
            let name = rules
                .augment(&p.augment)
                .map_or(p.augment.clone(), |d| d.name.clone());
            if p.rank > 1 {
                format!("{name} {}", roman(p.rank))
            } else {
                name
            }
        })
        .collect();
    if v.is_empty() {
        "none".to_string()
    } else {
        v.join(", ")
    }
}

fn roman(n: u32) -> &'static str {
    [
        "", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X",
    ]
    .get(n as usize)
    .copied()
    .unwrap_or("+")
}

fn grade_color(grade: Rarity) -> Color32 {
    let [r, g, b] = rarity_rgb(grade);
    Color32::from_rgb(r, g, b)
}

/// What the player sees of their own character, for the book.
pub struct BookView<'a> {
    pub class: &'a str,
    /// Use `abilities` for the book's list and rune shortcuts.
    pub sheet: &'a Sheet,
    pub picks: &'a Picks,
    pub mastery: MasteryChoice,
    /// The runes in the bags, by kind with their count (`carried_runes`).
    pub runes: &'a [(Goods, u32)],
    /// The change under way: ability, seconds left, seconds in all.
    pub busy: Option<(&'a str, f32, f32)>,
    pub fighting: bool,
}

/// The augment screens.
pub struct AugmentUi {
    skin: std::sync::Arc<UiSkin>,
    rules: &'static Rules,
    ui_dir: PathBuf,
    pub open: bool,
    /// The key that opens it, as its title names it (follows Settings).
    pub key: String,
    picked: Option<String>,
    /// The picks being edited for `picked`.
    draft: Vec<String>,
    /// Showing the old-and-new page before applying.
    confirm: bool,
    paths: bool,
    notes: Vec<(String, f32)>,
    /// Steps of `SOLVANE_DEMO=augments` already taken.
    demo_step: u8,
    /// The augment the card shows when the pointer is on none (the last one added).
    focus: Option<String>,
    /// The ability list's first row: wanted and shown (eased), in rows.
    scroll: f32,
    scroll_shown: f32,
    /// Gems flying from the tray into the orbit: augment, from, when.
    flights: Vec<(String, Pos2, f32)>,
    /// When the screen opened (it fades in) and the last frame's time.
    opened_at: f32,
    last_t: f32,
    /// When `focus` was set: the augment's card gives way to the ability's
    /// description a few seconds after the last augment was added.
    focus_at: f32,
    /// The description column's scroll (design units).
    detail_scroll: f32,
    /// The description of the chosen ability, and what it was made for.
    details: Option<(String, AbilityDetails)>,
    /// The pet window opened from a summoning spell's (i).
    pet_info: PetInfo,
    /// A rune clicked in the bags: the book opens on an ability it fits,
    /// with its card shown.
    pending_rune: Option<String>,
    /// An ability right-clicked: the game opens its dialog (taken once).
    pub ask: Option<String>,
    /// Draft for a private comparison. This never goes to the world host.
    pub preview: Option<(String, Vec<String>, Vec<String>)>,
}

/// Where things sit on the screen (design units, 900 high).
struct Layout {
    w: f32,
    list_x: f32,
    list_top: f32,
    list_bottom: f32,
    row_h: f32,
    center: Pos2,
    orbit: f32,
    tray_y: f32,
    card: Rect,
}

impl Layout {
    fn new(size: Vec2) -> Layout {
        let w = size.x;
        let card = Rect::from_min_max(pos2(w - 420.0, 120.0), pos2(w - 50.0, 624.0));
        let cx = 360.0 + (card.min.x - 30.0 - 360.0) * 0.5;
        Layout {
            w,
            list_x: 110.0,
            list_top: 150.0,
            list_bottom: 870.0,
            row_h: 112.0,
            center: pos2(cx, 300.0),
            orbit: 162.0,
            tray_y: 652.0,
            card,
        }
    }

    /// Where the `i`th of `n` gems of the tray sits (rows of up to 8).
    fn tray(&self, i: usize, n: usize) -> Pos2 {
        let per = n.div_ceil(n.div_ceil(8).max(1)).max(1);
        let row = i / per;
        let in_row = n.saturating_sub(row * per).min(per);
        let step = 88.0;
        let x0 = self.center.x - (in_row as f32 - 1.0) * step * 0.5;
        pos2(
            x0 + (i % per) as f32 * step,
            self.tray_y + row as f32 * 104.0,
        )
    }

    /// Where the `i`th of `n` placed gems rides on the orbit at time `t`.
    fn orbit_at(&self, i: usize, n: usize, t: f32) -> Pos2 {
        let a = (-90.0 + i as f32 * 360.0 / n.max(1) as f32 + t * 6.0).to_radians();
        self.center + vec2(a.cos(), a.sin()) * self.orbit
    }
}

fn ease_out(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    1.0 - (1.0 - k) * (1.0 - k) * (1.0 - k)
}

/// "Cast 0.3 s" / "Instant".
fn cast_text(ab: &Ability) -> String {
    if ab.cast > 0.0 {
        format!("Cast {} s", num(ab.cast))
    } else {
        "Instant".to_string()
    }
}

impl AugmentUi {
    pub fn new(ui_dir: &Path, rules: &'static Rules) -> EngineResult<AugmentUi> {
        Ok(AugmentUi {
            skin: std::sync::Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            rules,
            ui_dir: ui_dir.to_path_buf(),
            open: false,
            key: crate::top_bar::key_name(crate::options::Action::Augments.default_key()),
            picked: None,
            draft: vec![],
            confirm: false,
            paths: false,
            notes: vec![],
            demo_step: 0,
            focus: None,
            scroll: 0.0,
            scroll_shown: 0.0,
            flights: vec![],
            opened_at: 0.0,
            last_t: 0.0,
            focus_at: 0.0,
            detail_scroll: 0.0,
            details: None,
            pet_info: PetInfo::default(),
            pending_rune: None,
            ask: None,
            preview: None,
        })
    }

    /// `SOLVANE_DEMO=augments`, `t` seconds in: the screen opens on `ability`
    /// (2 s, its full description on the card), `augment` flies onto it
    /// (3 s), the old-and-new page (4.5 s), confirmed (6 s), and the pet
    /// window of an Earth Elemental opens over the book (7 s).
    pub fn demo(&mut self, t: f32, ability: &str, augment: &str) -> Vec<Intent> {
        let steps = [2.0, 3.0, 4.5, 6.0, 7.0];
        let mut out = vec![];
        while (self.demo_step as usize) < steps.len() && t >= steps[self.demo_step as usize] {
            match self.demo_step {
                0 => {
                    self.open = true;
                    self.picked = Some(ability.to_string());
                    self.draft.clear();
                }
                1 => {
                    self.draft.push(augment.to_string());
                    self.focus = Some(augment.to_string());
                    self.flights
                        .push((augment.to_string(), pos2(f32::NAN, 0.0), self.last_t));
                }
                2 => self.confirm = true,
                3 => {
                    out.push(Intent::Augment {
                        ability: ability.to_string(),
                        picks: self.draft.clone(),
                    });
                    self.confirm = false;
                }
                _ => {
                    self.focus = None;
                    self.open = true;
                    self.pet_info
                        .open(self.rules, "earth_elemental", 10, Some("magician"), None);
                }
            }
            self.demo_step += 1;
        }
        out
    }

    /// The pet window's contents while it is open (demo checks).
    pub fn pet_shown(&self) -> Option<&crate::spell_text::PetDetails> {
        self.pet_info.shown()
    }

    /// Opens the book on the rune `pick` (its goods id), clicked in the bags:
    /// on the chosen ability if the rune fits it, else the first that it fits.
    pub fn open_on_rune(&mut self, pick: String) {
        self.open = true;
        self.confirm = false;
        self.paths = false;
        self.pending_rune = Some(pick);
    }

    /// Opens or shuts the book (the top bar's button).
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.confirm = false;
    }

    /// K (as bound in Settings) opens and closes the book (Escape and the
    /// close button shut its window, the question first).
    pub fn keys(&mut self, input: &Input, book: Key) {
        self.key = crate::top_bar::key_name(book);
        if input.pressed(book) {
            self.open = !self.open;
            self.confirm = false;
        }
    }

    /// Notes for `me`: a change started, done or refused.
    pub fn on_event(&mut self, ev: &Event, me: PlayerId, class: &str, now: f32) {
        let name = |id: &str| {
            self.rules
                .class_ability(class, id)
                .map_or(id.to_string(), |a| a.name.clone())
        };
        let text = match ev {
            Event::AugmentStarted {
                who,
                ability,
                seconds,
            } if *who == me => format!("Changing {}: {seconds:.0} s", name(ability)),
            Event::AugmentsSet { who, ability } if *who == me => {
                format!("{} is changed", name(ability))
            }
            Event::LevelUp { who, level, .. }
                if *who == me && self.rules.progression.masteries.tier_levels.contains(level) =>
            {
                format!("Mastery tier available. Open Augments ({}) to see your paths.", self.key)
            }
            Event::MasteryChosen { who, path } if *who == me => format!("You follow {path}."),
            Event::MasteryRefused { who, why } | Event::AugmentRefused { who, why }
                if *who == me => why.clone(),
            Event::RunesMoved { who, back, waiting, .. }
                if *who == me && !(back.is_empty() && waiting.is_empty()) =>
            {
                let mut t = vec![];
                if !back.is_empty() {
                    t.push(format!("Back in your bags: {}", back.join(", ")));
                }
                if !waiting.is_empty() {
                    t.push(format!("No room yet for {}: it waits", waiting.join(", ")));
                }
                t.join(". ")
            }
            _ => return,
        };
        self.notes.push((text, now));
    }

    fn icon(&self, class: &str, ability: &str) -> Option<String> {
        let p = format!("icons/abilities/{class}/{ability}.webp");
        self.ui_dir.join(&p).exists().then_some(p)
    }

    fn emblem(&self, pick: &str) -> Option<String> {
        let p = format!("icons/augments/{}.webp", pick_augment(pick));
        self.ui_dir.join(&p).exists().then_some(p)
    }

    /// A pick as a gem: its augment's emblem, and a rune's grade as a diamond.
    fn gem(&self, ui: &SkinUi, id: &str, at: Pos2, size: f32, alpha: f32) {
        if let Some(e) = self.emblem(id) {
            ui.picture(Rect::from_center_size(at, Vec2::splat(size)), &e, alpha);
        }
        if is_rune_pick(id) {
            let grade = pick_make(id).grade;
            ui.label_colored(
                at + vec2(0.35, -0.35) * size,
                Align2::CENTER_CENTER,
                "◆",
                "body",
                grade_color(grade).gamma_multiply(alpha),
            );
        }
    }

    /// Draws the screen (when open), the change under way and the notes; returns intents.
    pub fn draw(&mut self, frame: &Frame, v: &BookView) -> Vec<Intent> {
        let mut out = vec![];
        let now = frame.time;
        if !self.open {
            self.opened_at = now;
        }
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, now).design_height(900.0);
        let size = ui.size();
        if self.open {
            self.screen(&ui, v, now, &mut out);
            // Modal over the book, so drawn after it.
            self.pet_info.draw(&ui);
        } else {
            self.pet_info.close();
        }
        if let Some((ability, left, total)) = v.busy {
            let name = self
                .rules
                .class_ability(v.class, ability)
                .map_or(ability.to_string(), |a| a.name.clone());
            frame.ui.bar(
                Anchor::Bottom,
                &format!("Changing {name}"),
                (total - left).max(0.0),
                total.max(0.01),
                rgb(196, 160, 90),
            );
        }
        self.notes.retain(|(_, at)| now - at < 5.0);
        // Over the open screen at the top (the newest only), else below the target's frame.
        let (y0, n) = if self.open { (40.0, 1) } else { (150.0, 3) };
        for (i, (text, at)) in self.notes.iter().rev().take(n).enumerate() {
            ui.toast(pos2(size.x * 0.5, y0 + i as f32 * 34.0), text, now - at);
        }
        self.last_t = now;
        out
    }

    fn title(&self, ui: &SkinUi, v: &BookView, fade: f32) {
        let rules = self.rules;
        // Title and the points to spend.
        ui.label_faded(
            pos2(60.0, 52.0),
            Align2::LEFT_CENTER,
            &crate::top_bar::titled("Augments", &self.key),
            "title",
            fade,
        );
        let free = points_left(rules, v.class, v.sheet.level, v.picks, "", &[]);
        let pts = if free == 1 {
            "1 point to spend".to_string()
        } else {
            format!("{free} points to spend")
        };
        ui.label_colored(
            pos2(62.0, 92.0),
            Align2::LEFT_CENTER,
            &pts,
            "heading",
            ui.skin().color("gold"),
        );
    }

    /// The ability list's wheel: scrolls it, and the shown scroll eases after.
    fn scroll_list(&mut self, ui: &SkinUi, list: Rect, max_scroll: f32, dt: f32) {
        let wheel = ui.wheel_rect("augment-list", list).wheel.y;
        if wheel.abs() > 0.0 {
            self.scroll = (self.scroll - wheel / 60.0).clamp(0.0, max_scroll);
        }
        self.scroll = self.scroll.clamp(0.0, max_scroll);
        self.scroll_shown += (self.scroll - self.scroll_shown) * (1.0 - (-dt * 12.0).exp());
    }

    fn select(&mut self, ability: Option<&Ability>, picks: &Picks) {
        self.picked = ability.map(|a| a.id.clone());
        self.draft = ability.and_then(|a| picks.get(&a.id)).cloned().unwrap_or_default();
        self.focus = None;
        self.flights.clear();
        self.confirm = false;
    }

    #[allow(clippy::too_many_arguments)]
    fn screen(
        &mut self,
        ui: &SkinUi,
        v: &BookView,
        now: f32,
        out: &mut Vec<Intent>,
    ) {
        let rules = self.rules;
        let size = ui.size();
        let lay = Layout::new(size);
        let dt = (now - self.last_t).clamp(0.0, 0.1);
        let age = now - self.opened_at;
        let fade = ease_out(age / 0.35);
        let full = Rect::from_min_size(Pos2::ZERO, size);
        let win = ui.window(Window::bare("augments", full).no_close_button());
        // The backdrop fills the screen whatever its shape (cropped, never stretched).
        let bw = size.x.max(size.y * 16.0 / 9.0);
        let back = Rect::from_center_size(full.center(), vec2(bw, bw * 9.0 / 16.0));
        ui.picture(back, "img/augments/backdrop.webp", fade);
        ui.vignette(0.9);
        // The close button goes on top of the backdrop (drawn first, the backdrop hid it).
        let close = ui.round_button(
            "augments-close",
            pos2(lay.w - 50.0, 52.0),
            20.0,
            Glyph::Close,
            "",
        );
        if win.closed || close.clicked {
            self.open = false;
            self.confirm = false;
            return;
        }

        if self.mastery_page(ui, v, out) {
            return;
        }
        self.title(ui, v, fade);
        let mut abs = abilities(rules, v.class, v.sheet);
        if let Some(path) = v.mastery.current {
            path.price_abilities(v.sheet.level, &mut abs);
        }
        if let Some(pick) = self.pending_rune.take() {
            let fits = |a: &Ability| rules.augment_fits(v.class, a, pick_augment(&pick)).is_ok();
            let on = (abs.iter())
                .find(|a| self.picked.as_deref() == Some(a.id.as_str()) && fits(a))
                .or_else(|| abs.iter().find(|a| fits(a)));
            if let Some(a) = on {
                if self.picked.as_deref() != Some(a.id.as_str()) {
                    self.select(Some(a), v.picks);
                }
                self.focus = Some(pick);
                self.focus_at = now;
            }
        }
        if self
            .picked
            .as_ref()
            .is_none_or(|p| !abs.iter().any(|a| &a.id == p))
        {
            self.select(abs.first(), v.picks);
        }

        // The ability column: big icons, scrolled by the wheel when there are many.
        let visible = ((lay.list_bottom - lay.list_top) / lay.row_h)
            .floor()
            .max(1.0);
        let max_scroll = (abs.len() as f32 - visible).max(0.0);
        let list = Rect::from_min_max(pos2(0.0, lay.list_top), pos2(360.0, lay.list_bottom));
        self.scroll_list(ui, list, max_scroll, dt);
        for (i, a) in abs.iter().enumerate() {
            let y = lay.list_top + lay.row_h * 0.5 + (i as f32 - self.scroll_shown) * lay.row_h;
            if y < lay.list_top + 20.0 || y > lay.list_bottom - 20.0 {
                continue;
            }
            // Rows slide in one after another when the screen opens.
            let k = ease_out((age - 0.05 * i as f32) / 0.3);
            if k <= 0.0 {
                continue;
            }
            let at = pos2(lay.list_x - 40.0 * (1.0 - k), y);
            let picked = self.picked.as_deref() == Some(a.id.as_str());
            let icon = self.icon(v.class, &a.id);
            let glyph = icon
                .as_deref()
                .map_or(Glyph::Text(&a.name[..1]), Glyph::Image);
            let hit = ui.medallion(("aug-ab", a.id.as_str()), at, 44.0, glyph, "", picked, true);
            if hit.secondary_clicked {
                self.ask = Some(a.id.clone());
            }
            let style = if picked { "heading" } else { "body" };
            ui.label_faded(
                at + vec2(62.0, -8.0),
                Align2::LEFT_CENTER,
                &a.name,
                style,
                k,
            );
            let n = v.picks.get(&a.id).map_or(0, Vec::len);
            if n > 0 {
                let t = if n == 1 {
                    "1 augment".to_string()
                } else {
                    format!("{n} augments")
                };
                ui.label_colored(
                    at + vec2(62.0, 16.0),
                    Align2::LEFT_CENTER,
                    &t,
                    "small",
                    ui.skin().color("gold"),
                );
            }
            if hit.clicked && !picked {
                self.select(Some(a), v.picks);
            }
        }
        if self.scroll_shown > 0.05 {
            ui.label_faded(
                pos2(lay.list_x, lay.list_top - 4.0),
                Align2::CENTER_CENTER,
                "more above",
                "small",
                0.7,
            );
        }
        if self.scroll_shown < max_scroll - 0.05 {
            ui.label_faded(
                pos2(lay.list_x, lay.list_bottom + 4.0),
                Align2::CENTER_CENTER,
                "more below",
                "small",
                0.7,
            );
        }

        let Some(ab) = self
            .picked
            .as_ref()
            .and_then(|p| abs.iter().find(|a| &a.id == p))
            .cloned()
        else {
            return;
        };
        let old = v.picks.get(&ab.id).cloned().unwrap_or_default();
        let new_ab = with_picks(rules, v.class, &ab, &self.draft);
        let left = points_left(rules, v.class, v.sheet.level, v.picks, &ab.id, &self.draft);
        if self.confirm {
            // The old-and-new panel alone over the backdrop.
            self.confirm_panel(ui, v, &ab, &old, new_ab.as_ref(), now, out);
            return;
        }

        // The chosen ability, large, in the orrery that swings in when it is chosen.
        let orr = ui.orrery(
            ("aug-orrery", ab.id.as_str()),
            lay.center,
            lay.orbit - 26.0,
            lay.orbit + 26.0,
        );
        let _ = orr;
        let icon = self.icon(v.class, &ab.id);
        let glyph = icon
            .as_deref()
            .map_or(Glyph::Text(&ab.name[..1]), Glyph::Image);
        ui.medallion(
            ("aug-big", ab.id.as_str()),
            lay.center,
            104.0,
            glyph,
            "",
            true,
            true,
        );
        ui.label(
            lay.center + vec2(0.0, lay.orbit + 62.0),
            Align2::CENTER_CENTER,
            &ab.name,
            "title",
        );
        let line = new_ab
            .as_ref()
            .map_or("does not fit".to_string(), |a| price_line(rules, a, v.sheet.level));
        ui.label(
            lay.center + vec2(0.0, lay.orbit + 98.0),
            Align2::CENTER_CENTER,
            &line,
            "quiet",
        );

        // The augments on it ride the orbit; a click takes one off.
        let mut hover: Option<(String, bool)> = None;
        let n = self.draft.len();
        let mut take_off: Option<usize> = None;
        for (i, id) in self.draft.iter().enumerate() {
            let target = lay.orbit_at(i, n, now);
            // A gem just added flies there from the tray.
            let fl = self.flights.iter().find(|f| &f.0 == id);
            let (at, k) = match fl {
                Some((_, from, t0)) if !from.x.is_nan() => {
                    let k = ease_out((now - t0) / 0.45);
                    (*from + (target - *from) * k, k)
                }
                Some((_, _, t0)) => (target, ease_out((now - t0) / 0.45)),
                None => (target, 1.0),
            };
            let hit = ui.hit_disc(("aug-draft", i), at, 30.0);
            let over = hit.hovered;
            let s = 56.0 * (0.6 + 0.4 * k) * if over { 1.15 } else { 1.0 };
            self.gem(ui, id, at, s, fade);
            if over {
                hover = Some((id.clone(), true));
                if hit.clicked {
                    take_off = Some(i);
                }
            }
        }
        if let Some(i) = take_off {
            let id = self.draft.remove(i);
            self.flights.retain(|f| f.0 != id);
            if self.focus.as_deref() == Some(id.as_str()) {
                self.focus = None;
            }
        }
        self.flights.retain(|f| now - f.2 < 1.0);

        // The tray: the free augments that fit (points) and the runes in the
        // bags that fit (each once); a click adds it.
        let fits = tray(rules, v.class, &ab, v.runes, &old, &self.draft);
        for (i, (pick, d, runes_left)) in fits.iter().enumerate() {
            let at = lay.tray(i, fits.len());
            let k = ease_out((age - 0.2 - 0.03 * i as f32) / 0.3);
            if k <= 0.0 {
                continue;
            }
            let at = at + vec2(0.0, 30.0 * (1.0 - k));
            let hit = ui.hit_disc(("aug-tray", i), at, 36.0);
            let over = hit.hovered;
            let can = left > 0 && runes_left.is_none_or(|n| n > 0);
            let pulse = if runes_left.is_none() {
                1.0 + 0.03 * (now * 2.0 + i as f32).sin()
            } else {
                1.0
            };
            let s = 72.0 * pulse * if over && can { 1.12 } else { 1.0 };
            let alpha = k * if can { 1.0 } else { 0.4 };
            self.gem(ui, pick, at, s, alpha);
            let (tag, col) = match runes_left {
                None => ("FREE".to_string(), ui.skin().color("moon")),
                Some(n) => {
                    let make = pick_make(pick); // the grade is the colour
                    (format!("Level {} ×{n}", rules.rune_level(make)), grade_color(make.grade))
                }
            };
            ui.label_colored(
                at + vec2(0.0, 44.0),
                Align2::CENTER_CENTER,
                &tag,
                "small",
                col.gamma_multiply(alpha),
            );
            if over {
                hover = Some((pick.clone(), false));
                if hit.clicked && can {
                    self.draft.push(pick.clone());
                    self.focus = Some(pick.clone());
                    self.focus_at = now;
                    self.flights.push((pick.clone(), at, now));
                }
            }
            let _ = d;
        }
        let label_y = lay.tray_y - 48.0;
        let what = if left > 0 {
            format!("Add an augment or set a rune ({left} points left)")
        } else {
            "No points left: take one off to add another".to_string()
        };
        ui.label(
            pos2(lay.center.x, label_y),
            Align2::CENTER_CENTER,
            &what,
            "caption",
        );

        // The card: only the augment under the pointer (or the last one added), else the ability.
        if now - self.focus_at > 4.0 {
            self.focus = None;
        }
        let shown = hover.clone().or_else(|| {
            self.focus.clone().map(|f| {
                let on = self.draft.contains(&f);
                (f, on)
            })
        });
        self.card(ui, &lay, v, &ab, new_ab.as_ref(), shown, left);

        self.draft_actions(ui, &lay, v, &ab, &old, left, new_ab.is_some());
    }

    #[allow(clippy::too_many_arguments)]
    fn draft_actions(
        &mut self,
        ui: &SkinUi,
        lay: &Layout,
        v: &BookView,
        ab: &Ability,
        old: &[String],
        left: i64,
        valid: bool,
    ) {
        let changed = self.draft != old;
        let why = if v.fighting {
            Some("Not while you are fighting")
        } else if v.busy.is_some() {
            Some("A change is under way")
        } else if left < 0 {
            Some("Not enough points")
        } else {
            None
        };
        let by = lay.list_bottom - 30.0;
        let width = ((lay.center.x - 340.) / 1.5).clamp(112., 160.);
        let button = |i: f32| {
            Rect::from_center_size(pos2(lay.center.x + i * (width + 10.), by), vec2(width, 44.))
        };
        let ready = changed && why.is_none() && valid;
        if ui
            .button(
                ("aug-try", ab.id.as_str()),
                button(-1.),
                "Try in dojo",
                ButtonKind::Normal,
                ready,
            )
            .clicked
        {
            self.preview = Some((ab.id.clone(), old.to_vec(), self.draft.clone()));
        }
        let apply = button(0.);
        if ui
            .button(("aug-apply", ab.id.as_str()), apply, "Apply", ButtonKind::Primary, ready)
            .clicked
        {
            self.confirm = true;
        }
        let undo = button(1.);
        if ui
            .button(("aug-undo", ab.id.as_str()), undo, "Undo", ButtonKind::Normal, changed)
            .clicked
        {
            self.draft = old.to_vec();
            self.focus = None;
        }
        if let Some(w) = why.filter(|_| changed) {
            ui.label_colored(
                pos2(lay.center.x, by + 40.0),
                Align2::CENTER_CENTER,
                w,
                "small",
                ui.skin().color("bad"),
            );
        }
    }

    /// The card on the right: one augment (what it does, its price, the
    /// ability's cast and cost before and after), or the ability when none.
    #[allow(clippy::too_many_arguments)]
    fn card(
        &mut self,
        ui: &SkinUi,
        lay: &Layout,
        v: &BookView,
        ab: &Ability,
        now_ab: Option<&Ability>,
        shown: Option<(String, bool)>,
        left: i64,
    ) {
        let rules = self.rules;
        let r = lay.card;
        if shown.is_some() {
            ui.titled_panel(r, "");
        }
        let x = r.min.x + 30.0;
        let w = r.width() - 60.0;
        let cx = r.center().x;
        let Some((id, on)) = shown else {
            self.ability_card(ui, lay, v, ab, now_ab);
            return;
        };
        let Ok(d) = rules.augment(pick_augment(&id)) else { return };
        if let Some(e) = self.emblem(&id) {
            ui.picture(
                Rect::from_center_size(pos2(cx, r.min.y + 80.0), vec2(120.0, 120.0)),
                &e,
                1.0,
            );
        }
        let mut y = r.min.y + 152.0;
        ui.label(pos2(cx, y), Align2::CENTER_CENTER, &d.name, "heading");
        // On the ring show the current rank. In the tray preview one more.
        let mut with = self.draft.clone();
        if !on {
            with.push(id.clone());
        }
        let placed = ranks(&with).into_iter().find(|p| p.augment == d.id);
        let rank = placed.as_ref().map_or(1, |p| p.rank);
        let factors = placed.map_or((1.0, 1.0), |p| rules.placed_factors(d, &p));
        y += 28.0;
        let (tag, col) = if is_rune_pick(&id) {
            let grade = pick_make(&id).grade;
            let effect = rune_effect(d, factors);
            (
                format!("{} · Rank {} · {effect}", rarity_name(grade), roman(rank)),
                grade_color(grade),
            )
        } else {
            (format!("Rank {}", roman(rank)), ui.skin().color("moon"))
        };
        ui.label_colored(pos2(cx, y), Align2::CENTER_CENTER, &tag, "small", col);
        y += 22.0;
        if is_rune_pick(&id) {
            let level = rune_level_line(rules, pick_make(&id));
            ui.label(pos2(cx, y), Align2::CENTER_CENTER, &level, "small");
            y += 22.0;
        }
        let price = if d.price.is_free() {
            "Free".to_string()
        } else {
            rune_price(d, factors.1)
        };
        ui.label(pos2(cx, y), Align2::CENTER_CENTER, &price, "small");
        y += 22.0;
        y += ui.paragraph(pos2(x, y), w, &format!("Base effect · {}", d.text), "body") + 16.0;
        // Before and after: with it on, or with one rank taken off.
        let base = now_ab.cloned().unwrap_or_else(|| ab.clone());
        let mut next = self.draft.clone();
        if on {
            if let Some(i) = next.iter().rposition(|p| p == &id) {
                next.remove(i);
            }
        } else {
            next.push(id.clone());
        }
        let after = with_picks(rules, v.class, ab, &next);
        let good = ui.skin().color("good");
        let head = if on { "without it" } else { "with it" };
        ui.label(pos2(x + 70.0, y), Align2::LEFT_CENTER, "now", "small");
        ui.label(pos2(x + w, y), Align2::RIGHT_CENTER, head, "small");
        y += 24.0;
        for (name, b, a) in [
            ("Cast", cast_text(&base), after.as_ref().map(cast_text)),
            (
                "Cost",
                costs(rules, &base, v.sheet.level),
                after.as_ref().map(|a| costs(rules, a, v.sheet.level)),
            ),
        ] {
            ui.label(pos2(x, y), Align2::LEFT_CENTER, name, "stat");
            let a = a.unwrap_or_else(|| "does not fit".to_string());
            let changed = a != b;
            let col = if changed {
                good
            } else {
                ui.skin().color("text_dim")
            };
            ui.label(pos2(x + 70.0, y), Align2::LEFT_CENTER, &b, "stat_value");
            ui.label_colored(
                pos2(x + w, y),
                Align2::RIGHT_CENTER,
                &format!("→ {a}"),
                "stat_value",
                col,
            );
            y += 30.0;
        }
        y += 10.0;
        let rune = is_rune_pick(&id);
        let hint = if on && rune {
            "Set into the ability. Click it on the ring to take it out: the rune goes back to your bags.".to_string()
        } else if on {
            "On the ability. Click it on the ring to take it off.".to_string()
        } else if left <= 0 {
            "No points left.".to_string()
        } else if rune {
            "Click to set this rune into the ability (one point). It is used only here, until you take it out.".to_string()
        } else {
            "Click to add it (one point).".to_string()
        };
        ui.paragraph(pos2(x, y), w, &hint, "quiet");
    }

    /// The card when no augment is shown: the ability's full description
    /// (what it does at the player's level, with the picks' cast and cost),
    /// the augments on it, and the (i) of the pet it summons. Taller than an
    /// augment's card: it reaches down the whole right side.
    fn ability_card(
        &mut self,
        ui: &SkinUi,
        lay: &Layout,
        v: &BookView,
        ab: &Ability,
        now_ab: Option<&Ability>,
    ) {
        let rules = self.rules;
        let r = Rect::from_min_max(lay.card.min, pos2(lay.card.max.x, lay.list_bottom - 10.0));
        ui.titled_panel(r, "");
        let x = r.min.x + 30.0;
        let w = r.width() - 60.0;
        let shown_ab = now_ab.unwrap_or(ab);
        // Remade only when the ability, its picks or the sheet's numbers change.
        let key = format!(
            "{}|{:?}|{:?}|{:?}",
            ab.id,
            self.draft,
            (shown_ab.cast, shown_ab.costs.len(), v.mastery.current.map(|path| &path.id)),
            (v.sheet.level, v.sheet.weapon_dps.to_bits(), v.sheet.spell_power.to_bits(), v.sheet.attack_power.to_bits())
        );
        if self.details.as_ref().is_none_or(|(k, _)| k != &key) {
            let same_ability = self.details.as_ref().is_some_and(|(_, d)| d.id == ab.id);
            if !same_ability {
                self.detail_scroll = 0.0;
            }
            self.details = Some((key, ability_details(rules, shown_ab, Some(v.sheet))));
        }
        let Some((_, d)) = &self.details else { return };
        ui.label(
            pos2(r.center().x, r.min.y + 36.0),
            Align2::CENTER_CENTER,
            &ab.name,
            "heading",
        );
        let mut y = r.min.y + 62.0;
        if !self.draft.is_empty() {
            let on_it = picks_text(rules, &self.draft);
            y += ui.paragraph(pos2(x, y), w, &format!("Augments on it: {on_it}"), "small") + 6.0;
        }
        let hint = "Point at an augment to see what it does and what it costs.";
        let body = Rect::from_min_max(pos2(x, y + 4.0), pos2(x + w, r.max.y - 48.0));
        let pet_name = d
            .pet
            .as_deref()
            .and_then(|p| rules.pet(p).ok())
            .map(|p| p.name.clone());
        let out = spell_card::details(
            ui,
            ("aug-details", ab.id.as_str()),
            body,
            d,
            pet_name.as_deref(),
            &mut self.detail_scroll,
        );
        if out.pet_info {
            if let Some(p) = d.pet.clone() {
                // The pet as the picks being edited would make it.
                let boon = rules.pet_boon(v.class, ab, &self.draft).ok();
                self.pet_info
                    .open(rules, &p, v.sheet.level, Some(v.class), boon.as_ref());
            }
        }
        ui.paragraph(pos2(x, r.max.y - 38.0), w, hint, "quiet");
    }

    /// Old and new side by side before anything changes, and how long the change takes.
    #[allow(clippy::too_many_arguments)]
    fn confirm_panel(
        &mut self,
        ui: &SkinUi,
        v: &BookView,
        ab: &Ability,
        old: &[String],
        new_ab: Option<&Ability>,
        now: f32,
        out: &mut Vec<Intent>,
    ) {
        let rules = self.rules;
        let Some(new_ab) = new_ab else {
            self.confirm = false;
            return;
        };
        let size = ui.size();
        let r = Rect::from_center_size(pos2(size.x * 0.5, 430.0), vec2(820.0, 470.0));
        let title = format!("Change {}?", ab.name);
        if ui
            .window(Window::titled("aug-confirm", r, &title).modal().over_page().no_close_button())
            .closed
        {
            self.confirm = false;
            return;
        }
        let now_ab = with_picks(rules, v.class, ab, old).unwrap_or_else(|| ab.clone());
        let icon = self.icon(v.class, &ab.id);
        for (col, title, a, picks) in [
            (0.0, "Now", &now_ab, old.to_vec()),
            (1.0, "After the change", new_ab, self.draft.clone()),
        ] {
            let x0 = r.min.x + 40.0 + col * 400.0;
            let w = 340.0;
            let cx = x0 + w * 0.5;
            let mut y = r.min.y + 80.0;
            ui.label(
                pos2(cx, y),
                Align2::CENTER_CENTER,
                title,
                if col > 0.5 { "heading" } else { "caption" },
            );
            y += 86.0;
            let glyph = icon
                .as_deref()
                .map_or(Glyph::Text(&ab.name[..1]), Glyph::Image);
            ui.medallion(
                ("aug-conf", col as i32),
                pos2(cx, y),
                38.0,
                glyph,
                "",
                col > 0.5,
                true,
            );
            // Its augments as small gems round the icon.
            let n = picks.len();
            for (i, id) in picks.iter().enumerate() {
                let a_deg = -90.0 + i as f32 * 360.0 / n.max(1) as f32 + now * 6.0;
                let at =
                    pos2(cx, y) + vec2(a_deg.to_radians().cos(), a_deg.to_radians().sin()) * 58.0;
                self.gem(ui, id, at, 30.0, 1.0);
            }
            y += 92.0;
            let changed = |t: String, o: String| {
                let c = if col > 0.5 && t != o { "good" } else { "text" };
                (t, ui.skin().color(c))
            };
            let (t, c) = changed(cast_text(a), cast_text(&now_ab));
            ui.label_colored(pos2(cx, y), Align2::CENTER_CENTER, &t, "stat_value", c);
            y += 28.0;
            let (t, c) = changed(costs(rules, a, v.sheet.level), costs(rules, &now_ab, v.sheet.level));
            ui.label_colored(pos2(cx, y), Align2::CENTER_CENTER, &t, "stat_value", c);
            y += 30.0;
            let names = match picks_text(rules, &picks).as_str() {
                "none" => "no augments".to_string(),
                t => t.to_string(),
            };
            let _ = (w, x0);
            ui.label(pos2(cx, y), Align2::CENTER_CENTER, &names, "quiet");
        }
        let rs = &rules.augments.respec;
        let secs = if old.is_empty() { 0.0 } else { rs.refund_s }
            + if self.draft.is_empty() {
                0.0
            } else {
                rs.apply_s
            };
        ui.label(
            pos2(r.center().x, r.max.y - 96.0),
            Align2::CENTER_CENTER,
            &format!("The change takes {secs:.0} s out of a fight; a fight breaks it off."),
            "quiet",
        );
        let moved = rune_moves(old, &self.draft);
        if !moved.is_empty() {
            ui.label(
                pos2(r.center().x, r.max.y - 124.0),
                Align2::CENTER_CENTER,
                &moved,
                "quiet",
            );
        }
        let ready = !v.fighting && v.busy.is_none();
        let ok =
            Rect::from_center_size(pos2(r.center().x - 90.0, r.max.y - 44.0), vec2(160.0, 44.0));
        if ui
            .button(
                ("aug-confirm", ab.id.as_str()),
                ok,
                "Confirm",
                ButtonKind::Primary,
                ready,
            )
            .clicked
        {
            out.push(Intent::Augment {
                ability: ab.id.clone(),
                picks: self.draft.clone(),
            });
            self.confirm = false;
        }
        let back =
            Rect::from_center_size(pos2(r.center().x + 90.0, r.max.y - 44.0), vec2(160.0, 44.0));
        if ui
            .button(
                ("aug-back", ab.id.as_str()),
                back,
                "Back",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            self.confirm = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> &'static Rules {
        solvane_rules::test_rules()
    }

    fn paladin_book(r: &Rules) -> Vec<Ability> {
        let gear = solvane_rules::sheet::GearSpec { ilvl: 10, rarity: Rarity::Uncommon };
        let sheet = r.player_sheet("paladin", "human", 10, gear, "normal").unwrap();
        abilities(r, "paladin", &sheet)
    }

    #[test]
    fn augments_list_just_the_learned_class_powers() {
        let r = rules();
        let class = "necromancer";
        let gear = solvane_rules::sheet::GearSpec { ilvl: 12, rarity: Rarity::Uncommon };
        let mut sheet = r.player_sheet(class, "human", 12, gear, "normal").unwrap();
        r.add_utilities(&mut sheet, class, 12).unwrap();
        let listed = |sheet: &Sheet| abilities(r, class, sheet).into_iter().map(|a| a.id).collect::<Vec<_>>();
        let mut expected: Vec<_> = r.class_spells(class).filter(|a| a.level <= 12).collect();
        expected.sort_by_key(|a| a.level);
        assert!(listed(&sheet).iter().eq(expected.iter().map(|a| &a.id)));
        let rune = r.graded_rune("emboldening", 12, Rarity::Uncommon).unwrap();
        let picks = Picks::from([("funeral_procession".into(), vec![rune.id])]);
        r.apply_augments(&mut sheet, class, &picks).unwrap();
        assert!(sheet.augments.contains_key("funeral_procession"));
        sheet.abilities.retain(|a| a.id != "funeral_procession");
        assert!(r.apply_augments(&mut sheet, class, &picks).is_err());
        assert!(!listed(&sheet).iter().any(|id| id == "funeral_procession"));
    }

    #[test]
    fn the_book_prices_and_counts_like_the_rules() {
        let r = rules();
        let abs = paladin_book(r);
        assert!(abs.iter().all(|a| a.level <= 10) && abs.len() >= 4);
        let smite = abs.iter().find(|a| a.id == "sun_lance_smite").unwrap();
        let fits = fitting(r, "paladin", smite);
        assert!(fits.iter().any(|d| d.id == "searing"));
        let searing = r.graded_rune("searing", 10, Rarity::Uncommon).unwrap().id;
        let with = with_picks(r, "paladin", smite, std::slice::from_ref(&searing)).unwrap();
        assert!(with.cast > smite.cast, "a priced augment adds cast time");
        assert_ne!(price_line(r, &with, 10), price_line(r, smite, 10));
        // The cleanse keeps its effect, but stronger runes lower the price
        // shown on a two-rank draft even before Apply is clicked.
        let heal = abs.iter().find(|a| a.id == "hearth_light_mend").unwrap();
        let rune = |grade| r.graded_rune("purifying", 10, grade).unwrap().id;
        let plain = [rune(Rarity::Uncommon), rune(Rarity::Uncommon)];
        let before = with_picks(r, "paladin", heal, &plain).unwrap();
        let rare = [rune(Rarity::Rare), rune(Rarity::Rare)];
        let after = with_picks(r, "paladin", heal, &rare).unwrap();
        assert!(after.cast < before.cast && after.cast > heal.cast);
        assert_ne!(price_line(r, &before, 10), price_line(r, &after, 10));

        // Runes take a point like neutral picks.
        let have = r.augment_points("paladin", 10).unwrap() as i64;
        let mut picks = Picks::new();
        picks.insert("flash_of_dawn".into(), vec!["hobbling".into(), searing.clone()]);
        let free = fits.iter().find(|d| d.price.is_free()).unwrap().id.clone();
        assert_eq!(
            points_left(r, "paladin", 10, &picks, "sun_lance_smite", &[searing.clone(), free]),
            have - 4
        );
        assert_eq!(points_left(r, "paladin", 10, &picks, "flash_of_dawn", &[]), have);
        assert_eq!(
            picks_text(r, &[searing.clone(), searing.clone(), "hobbling".into()]),
            format!(
                "{} II, {}",
                r.augment("searing").unwrap().name,
                r.augment("hobbling").unwrap().name
            )
        );
    }

    /// The tray offers the free augments that fit and the runes in the bags
    /// that fit, each as many times as there are runes; none it may not use.
    #[test]
    fn the_tray_offers_free_augments_and_carried_runes_only() {
        let r = rules();
        let abs = paladin_book(r);
        let smite = abs.iter().find(|a| a.id == "sun_lance_smite").unwrap();
        let rare = r.graded_rune("searing", 10, Rarity::Rare).unwrap();
        let foreign = (r.augments.augments.iter())
            .find(|a| !a.price.is_free() && !r.augments.pools["paladin"].contains(&a.id))
            .unwrap();
        let other = r.graded_rune(&foreign.id, 10, Rarity::Rare).unwrap();
        let runes = vec![(rare.clone(), 2), (other, 1)];
        let offered = tray(r, "paladin", smite, &runes, &[], &[]);
        assert!(offered.iter().filter(|(_, _, n)| n.is_none()).all(|(_, d, _)| d.price.is_free()));
        let priced: Vec<_> = offered.iter().filter(|(_, _, n)| n.is_some()).collect();
        assert_eq!(priced.len(), 1, "only the paladin's rune, not unlearned ones");
        assert_eq!((priced[0].0.as_str(), priced[0].2), (rare.id.as_str(), Some(2)));
        // One in the draft leaves one; one set before counts as there.
        let draft = vec![rare.id.clone()];
        let left = |old: &[String], draft: &[String]| {
            tray(r, "paladin", smite, &runes, old, draft)
                .into_iter()
                .find(|(p, _, _)| *p == rare.id)
                .unwrap()
                .2
        };
        assert_eq!(left(&[], &draft), Some(1));
        assert_eq!(left(&draft, &draft), Some(2));
        assert_eq!(rune_moves(&[], &draft), "1 rune leaves your bags");
        assert_eq!(rune_moves(&draft, &[]), "1 rune comes back to your bags");
        assert_eq!(rune_moves(&draft, &draft), "");
    }
}
