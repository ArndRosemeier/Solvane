//! The class overview on the character creation screen: everything about a
//! calling at one level, set by one slider (Arnd 2026-12-14: "a very big and
//! detailed overview over the selected class ... with numbers and a level
//! slider").
//!
//! The words come from the same seams as the game's own windows, so the
//! overview reads what the game plays: the sheet from
//! [`Rules::player_sheet`] (the simulator's gear model at item level =
//! level), its numbers from [`spell_text::sheet_lines`] (the inventory's
//! character sheet), each ability from [`spell_text::ability_details`] drawn
//! by [`spell_card::details`] (augment book, hall master), and a summon's
//! window from [`spell_card::PetInfo`].
//!
//! [`overview`] is engine-free (tested without a GPU); [`ClassOverview`]
//! draws it.

use crate::augment_ui::resource_name;
use crate::spell_card::{self, column, Item, PetInfo};
use crate::spell_text::{self, ability_details, attribute_lines, AbilityDetails};
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::ui_skin::{ButtonKind, Glyph, SkinUi, Window};
use solvane_rules::data::{Ability, ArmorWeight, Attr, Challenge, Rarity, Resource, WeaponStyle};
use solvane_rules::fight::refill_seconds;
use solvane_rules::sheet::{GearSpec, Sheet};
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The gear the numbers assume: a full kit of one of these grades at item
/// level = level, picked for the class ([`Rules::picked_gear`]).
pub const GEAR: [(Rarity, &str); 3] = [
    (Rarity::Common, "Common"),
    (Rarity::Uncommon, "Uncommon"),
    (Rarity::Rare, "Rare"),
];

/// A difficulty's name.
pub fn difficulty_name(mode: Challenge) -> &'static str {
    match mode {
        Challenge::Story => "Story",
        Challenge::Normal => "Normal",
        Challenge::Veteran => "Veteran",
        Challenge::Hard => "Hard",
        Challenge::Legend => "Legend",
    }
}

/// What the numbers are worked out for: level, gear grade, difficulty.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub level: u32,
    pub rarity: Rarity,
    pub difficulty: Challenge,
}

/// A player of `class` and `race` in typical gear at `at`.
pub fn class_sheet(rules: &Rules, class: &str, race: &str, at: Setting) -> Option<Sheet> {
    let spec = GearSpec {
        ilvl: at.level.max(1),
        rarity: at.rarity,
    };
    let gear = rules.picked_gear(class, at.level.max(1), spec).ok()?;
    rules
        .player_sheet_with(class, race, at.level.max(1), &gear, at.difficulty.key())
        .ok()
}

/// "2 min 54 s", "18 s".
fn duration(s: f32) -> String {
    let s = s.round().max(0.0) as u32;
    if s >= 60 {
        format!("{} min {} s", s / 60, s % 60)
    } else {
        format!("{s} s")
    }
}

/// Everything the overview says about a class at one level, in words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Overview {
    pub class: String,
    pub name: String,
    pub level: u32,
    /// The left column: section titles and their lines.
    pub sections: Vec<(String, Vec<Line>)>,
    /// The class's abilities by level: id, name, level, spell or skill.
    pub abilities: Vec<(String, String, u32, bool)>,
}

/// One line of a section.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// Label and value.
    Row(String, String),
    /// A sentence; `true` when it is reached at this level.
    Text(String, bool),
}

fn armour_name(a: ArmorWeight) -> &'static str {
    match a {
        ArmorWeight::Cloth => "cloth",
        ArmorWeight::Leather => "leather",
        ArmorWeight::Chain => "chain",
        ArmorWeight::Plate => "plate",
    }
}

/// How a class fights with its weapon: style and swing time, and a bow
/// class's blades for a foe at close quarters (the Ranger).
fn weapon_line(cl: &solvane_rules::data::ClassDef, s: &Sheet) -> String {
    let num = spell_text::num;
    let mut line = format!(
        "{}, one blow every {} s",
        style_name(cl.weapon.style),
        num((s.delay * 100.0).round() / 100.0)
    );
    if let (Some(c), Some(arms)) = (&cl.weapon.close, &s.close) {
        line.push_str(&format!(
            "; within {} m {}, one blow every {} s",
            num(c.within),
            style_name(c.style),
            num((arms.delay * 100.0).round() / 100.0)
        ));
    }
    line
}

fn style_name(s: WeaponStyle) -> &'static str {
    match s {
        WeaponStyle::OneHand => "one-handed",
        WeaponStyle::OneHandShield => "one-handed with a shield",
        WeaponStyle::TwoHand => "two-handed",
        WeaponStyle::DualWield => "a weapon in each hand",
        WeaponStyle::Ranged => "a bow or crossbow",
        WeaponStyle::Staff => "a staff",
        WeaponStyle::Unarmed => "bare hands and fist weapons",
    }
}

fn attr_name(a: Attr) -> &'static str {
    match a {
        Attr::Str => "Strength",
        Attr::Dex => "Dexterity",
        Attr::Res => "Resonance",
    }
}

fn pct(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

/// What a class of people `race` is at `at`.
pub fn overview(rules: &Rules, class: &str, race: &str, at: Setting) -> Option<Overview> {
    let level = at.level;
    let cl = rules.class(class).ok()?;
    let s = class_sheet(rules, class, race, at)?;
    let num = spell_text::num;
    let mut sections = vec![];

    // Attributes, with what ten points give at this level.
    let mut attrs = vec![];
    for ((label, value), a) in
        attribute_lines(&s)
            .into_iter()
            .zip([Attr::Str, Attr::Dex, Attr::Res])
    {
        let grow = cl.attribute_growth.get(&a).copied().unwrap_or(0.0);
        attrs.push(Line::Row(
            label,
            format!("{value} (+{} a level)", num(grow)),
        ));
        let parts: Vec<String> = rules
            .attribute_worth(class, level, a, 10.0)
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, x)| x.abs() >= 0.0005)
            .map(|(d, x)| {
                if d.is_fraction() {
                    format!("+{:.1}% {}", x * 100.0, d.name())
                } else {
                    format!("+{x:.0} {}", d.name())
                }
            })
            .filter(|t| !t.starts_with("+0 ") && !t.starts_with("+0.0%"))
            .collect();
        if !parts.is_empty() {
            attrs.push(Line::Text(
                format!("10 {}: {}", attr_name(a), parts.join(", ")),
                true,
            ));
        }
    }
    sections.push(("Attributes".to_string(), attrs));

    // The sheet the game fights with, and the pools.
    let mut fight: Vec<Line> = spell_text::sheet_lines(rules, &s, s.max_hp)
        .into_iter()
        .map(|(l, v)| Line::Row(l, v))
        .collect();
    for p in &cl.pools {
        let max = s.pool_max.get(&p.resource).copied().unwrap_or(p.max);
        let name = resource_name(p.resource);
        let mut v = format!("{max:.0}");
        if !p.starts_full {
            v.push_str(", starts empty and builds in a fight");
            if p.decay_rest == 0.0 {
                v.push_str(", kept until spent");
            }
        }
        fight.push(Line::Row(capital(name), v));
    }
    fight.push(Line::Row("Weapon".into(), weapon_line(cl, &s)));
    fight.push(Line::Text(
        format!(
            "Health {:.0} at level 1, +{} a level, plus what Strength gives",
            cl.hp_base,
            num(cl.hp_per_level)
        ),
        true,
    ));
    sections.push(("At this level".to_string(), fight));

    // Rest between fights: standing and sitting (/sit, the meditation beads).
    let mut rest = vec![];
    let mut pools: Vec<(String, Option<Resource>)> = vec![("Health".into(), None)];
    for p in cl
        .pools
        .iter()
        .filter(|p| p.starts_full && (p.regen_rest > 0.0 || p.regen_rest_pct > 0.0))
    {
        pools.push((capital(resource_name(p.resource)), Some(p.resource)));
    }
    for (name, r) in pools {
        let t =
            |from: f32, sit: bool| duration(refill_seconds(rules, &s, at.difficulty, r, from, sit));
        rest.push(Line::Row(
            name,
            format!(
                "empty to full {} standing, {} sitting; from 60% {} sitting",
                t(0.0, false),
                t(0.0, true),
                t(0.6, true)
            ),
        ));
    }
    rest.push(Line::Text(
        "Recovery is slow near empty and quick near full. Sitting recovers 50% faster; moving, casting or a fight ends it".into(),
        true,
    ));
    sections.push(("Rest".to_string(), rest));

    // Skills: fixed by class (and people), no skill-ups.
    let mut skills = vec![];
    let mut cannot = vec![];
    for sk in &rules.progression.skills.list {
        let v = rules.skill(class, race, &sk.id).unwrap_or(0.0);
        if v > 0.0 {
            skills.push(Line::Row(sk.name.clone(), pct(v)));
        } else {
            cannot.push(sk.name.clone());
        }
    }
    if !cannot.is_empty() {
        skills.push(Line::Text(
            format!("Not for this calling: {}", cannot.join(", ")),
            true,
        ));
    }
    skills.push(Line::Text(
        "Skills are fixed by calling and people: they multiply what they cover".into(),
        true,
    ));
    sections.push(("Skills".to_string(), skills));

    // How the class is built.
    let mut make = vec![
        Line::Row("Armour".into(), capital(armour_name(cl.armor))),
        Line::Row("Profile".into(), capital(&cl.attribute_profile)),
        Line::Row("Dodge".into(), format!("{} base", pct(cl.dodge))),
    ];
    if cl.parry > 0.0 {
        make.push(Line::Row("Parry".into(), format!("{} base", pct(cl.parry))));
    }
    if cl.block > 0.0 {
        make.push(Line::Row(
            "Block".into(),
            format!("{} with a shield", pct(cl.block)),
        ));
    }
    if !cl.description.is_empty() {
        make.push(Line::Text(cl.description.clone(), true));
    }
    sections.push(("The calling".to_string(), make));

    // Mastery paths, tier by tier.
    let tiers = &rules.progression.masteries.tier_levels;
    if !cl.masteries.is_empty() {
        let mut m = vec![Line::Text(
            "One path is active at a time; its tiers open at their levels".into(),
            true,
        )];
        for path in &cl.masteries {
            m.push(Line::Row(path.name.clone(), capital(&path.role)));
            for (i, t) in path.tiers.iter().enumerate() {
                let lv = tiers.get(i).copied().unwrap_or(t.level).max(t.level);
                m.push(Line::Text(format!("Level {lv}: {}", t.text), lv <= level));
            }
        }
        sections.push(("Mastery paths".to_string(), m));
    }

    // Class traits that are always on (Iron Constitution, Zen Meditation).
    if !cl.passives.is_empty() {
        let p = cl
            .passives
            .iter()
            .map(|p| {
                Line::Text(
                    format!("Level {}, {}: {}", p.level, p.name, p.text),
                    p.level <= level,
                )
            })
            .collect();
        sections.push(("Traits".to_string(), p));
    }

    // Utilities: travel, tracking, buffs outside fights.
    if !cl.utility_spells.is_empty() {
        let u = cl
            .utility_spells
            .iter()
            .map(|u| {
                Line::Text(
                    format!("Level {}, {}: {}", u.level, u.name, u.description),
                    u.level <= level,
                )
            })
            .collect();
        sections.push(("Utilities".to_string(), u));
    }

    // What the people add.
    if let Ok(rc) = rules.race(race) {
        if !rc.perks.is_empty() {
            let p = rc
                .perks
                .iter()
                .map(|p| Line::Text(format!("{}: {}", p.name, p.text), true))
                .collect();
            sections.push((format!("As one of the {}", rc.name), p));
        }
    }

    let mut abilities: Vec<(String, String, u32, bool)> = cl
        .abilities
        .iter()
        .map(|a| (a.id.clone(), a.name.clone(), a.level, a.spell))
        .collect();
    abilities.sort_by_key(|a| a.2);
    Some(Overview {
        class: class.into(),
        name: cl.name.clone(),
        level,
        sections,
        abilities,
    })
}

/// An ability's words for a player of `class` and `race` at `level`: an
/// ability above the level is shown at the level it is learned.
pub fn ability_at(
    rules: &Rules,
    class: &str,
    race: &str,
    at: Setting,
    ab: &Ability,
) -> AbilityDetails {
    let at = Setting {
        level: at.level.max(ab.level),
        ..at
    };
    let sheet = class_sheet(rules, class, race, at);
    ability_details(rules, ab, sheet.as_ref())
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// The overview window: open it on a class, draw it every frame after the
/// screen it belongs to (it is modal).
pub struct ClassOverview {
    ui_dir: PathBuf,
    /// Class and people it shows, when open.
    open: Option<(String, String)>,
    level: f32,
    gear: usize,
    difficulty: Challenge,
    picked: Option<String>,
    shown: Option<Overview>,
    details: Option<((String, u32, usize, Challenge), AbilityDetails)>,
    icons: BTreeMap<String, Option<String>>,
    left_scroll: f32,
    list_scroll: f32,
    detail_scroll: f32,
    pet: PetInfo,
}

impl ClassOverview {
    /// `ui_dir`: the game's `ui/` folder (ability icons).
    pub fn new(ui_dir: &Path) -> Self {
        ClassOverview {
            ui_dir: ui_dir.to_path_buf(),
            open: None,
            level: 1.0,
            gear: 1,
            difficulty: Challenge::Normal,
            picked: None,
            shown: None,
            details: None,
            icons: BTreeMap::new(),
            left_scroll: 0.0,
            list_scroll: 0.0,
            detail_scroll: 0.0,
            pet: PetInfo::default(),
        }
    }

    /// Opens it on `class` for people `race` on difficulty `mode` (keeps
    /// the level last used).
    pub fn open(&mut self, rules: &Rules, class: &str, race: &str, mode: Challenge) {
        self.difficulty = mode;
        let same = self.open.as_ref().is_some_and(|(c, _)| c == class);
        self.open = Some((class.into(), race.into()));
        self.shown = None;
        self.details = None;
        self.pet.close();
        if !same {
            self.picked = None;
            self.left_scroll = 0.0;
            self.list_scroll = 0.0;
            self.detail_scroll = 0.0;
        }
        // The icons once, not a file check every frame.
        self.icons.clear();
        if let Ok(cl) = rules.class(class) {
            for a in &cl.abilities {
                let p = format!("icons/abilities/{class}/{}.webp", a.id);
                let have = self.ui_dir.join(&p).exists().then_some(p);
                self.icons.insert(a.id.clone(), have);
            }
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        self.open = None;
        self.pet.close();
    }

    /// The level the numbers are at.
    pub fn level(&self) -> u32 {
        self.level.round().max(1.0) as u32
    }

    /// Sets the level (demos and tests).
    pub fn set_level(&mut self, level: u32) {
        self.level = level as f32;
    }

    /// Picks an ability (demos): its description shows on the right.
    pub fn pick(&mut self, ability: &str) {
        self.picked = Some(ability.into());
    }

    /// Opens the pet window of the picked ability's summon (demos).
    pub fn open_pet(&mut self, rules: &Rules) -> bool {
        let Some((class, _)) = &self.open else {
            return false;
        };
        let pet = (rules.class(class).ok())
            .and_then(|c| {
                c.abilities
                    .iter()
                    .find(|a| Some(&a.id) == self.picked.as_ref())
            })
            .and_then(|a| a.effects.summon.clone());
        if let Some(p) = pet {
            let class = class.clone();
            self.pet.open(rules, &p, self.level(), Some(&class), None);
            return true;
        }
        false
    }

    /// Whether the pet window is open (demos).
    pub fn pet_open(&self) -> bool {
        self.pet.is_open()
    }

    /// Draws the window when open; Escape or its close button shuts it.
    pub fn draw(&mut self, ui: &SkinUi, rules: &Rules) {
        let Some((class, race)) = self.open.clone() else {
            return;
        };
        let cap = rules.progression.level_cap.max(1);
        let level = self.level().min(cap);
        let at = Setting {
            level,
            rarity: GEAR[self.gear.min(GEAR.len() - 1)].0,
            difficulty: self.difficulty,
        };
        if self
            .shown
            .as_ref()
            .is_none_or(|o| o.level != level || o.class != class)
        {
            self.shown = overview(rules, &class, &race, at);
        }
        let Some(ov) = self.shown.clone() else {
            self.open = None;
            return;
        };
        if self.picked.is_none() {
            self.picked = ov.abilities.first().map(|a| a.0.clone());
        }

        let size = ui.size();
        let w = 1340.0_f32.min(size.x - 30.0);
        let h = 850.0_f32.min(size.y - 30.0);
        let rect = Rect::from_center_size(pos2(size.x * 0.5, size.y * 0.5), vec2(w, h));
        let people = rules.race(&race).map_or(race.clone(), |r| r.name.clone());
        let title = format!("{}: the calling at a glance", ov.name);
        // Glass over a lit room: darken it almost away so the text reads.
        ui.dim(0.92);
        let win = ui.window(Window::titled("class-overview", rect, &title).modal());
        let x0 = rect.min.x + 34.0;
        let top = rect.min.y + 66.0;

        // ---- the one level slider, and the gear the numbers assume
        let mut lv = self.level.clamp(1.0, cap as f32);
        let slider = Rect::from_min_size(pos2(x0 + 50.0, top), vec2(340.0, 36.0));
        if ui.slider(
            "co-level",
            slider,
            "Level",
            &format!("{level} of {cap}"),
            &mut lv,
            1.0..=cap as f32,
        ) {
            self.level = lv.round();
        }
        let step = |id: &str, x: f32, t: &str| {
            ui.button(
                ("co-step", id),
                Rect::from_min_size(pos2(x, top + 4.0), vec2(34.0, 34.0)),
                t,
                ButtonKind::Normal,
                true,
            )
            .clicked
        };
        if step("down", x0, "<") {
            self.level = (level.saturating_sub(1)).max(1) as f32;
        }
        if step("up", slider.max.x + 16.0, ">") {
            self.level = (level + 1).min(cap) as f32;
        }
        let names: Vec<&str> = GEAR.iter().map(|g| g.1).collect();
        let mut gear = self.gear;
        let gear_rect =
            Rect::from_min_size(pos2(slider.max.x + 70.0, top + 2.0), vec2(320.0, 34.0));
        if ui.choice("co-gear", gear_rect, &names, &mut gear) {
            self.gear = gear;
            self.shown = None;
            self.details = None;
        }
        let names: Vec<&str> = Challenge::ALL.iter().map(|d| difficulty_name(*d)).collect();
        let mut diff = self.difficulty as usize;
        let diff_rect =
            Rect::from_min_size(pos2(gear_rect.max.x + 20.0, top + 2.0), vec2(440.0, 34.0));
        if ui.choice("co-difficulty", diff_rect, &names, &mut diff) {
            self.difficulty = Challenge::ALL[diff.min(Challenge::ALL.len() - 1)];
            self.shown = None;
            self.details = None;
        }
        ui.label(
            pos2(x0, top + 46.0),
            Align2::LEFT_TOP,
            &format!(
                "{people} {}: a kit picked for the calling at item level {level}, {} difficulty",
                ov.name,
                difficulty_name(self.difficulty)
            ),
            "quiet",
        );

        // ---- three columns
        let body_top = top + 84.0;
        let bottom = rect.max.y - 34.0;
        let left = Rect::from_min_max(pos2(x0, body_top), pos2(x0 + 400.0, bottom));
        let list = Rect::from_min_max(
            pos2(left.max.x + 26.0, body_top),
            pos2(left.max.x + 346.0, bottom),
        );
        let right = Rect::from_min_max(
            pos2(list.max.x + 26.0, body_top),
            pos2(rect.max.x - 34.0, bottom),
        );

        let mut items = vec![];
        for (head, lines) in &ov.sections {
            items.push(Item::Heading(head.clone()));
            for l in lines {
                match l {
                    Line::Row(a, b) => items.push(Item::Row(a.clone(), b.clone())),
                    Line::Text(t, now) => items.push(Item::Para(
                        spell_card::sentence(t),
                        if *now { "body" } else { "quiet" },
                        true,
                    )),
                }
            }
        }
        column(ui, "co-left", left, &items, &mut self.left_scroll);

        // The abilities, by level; those above the level are faded.
        ui.label_colored(
            pos2(list.min.x, list.min.y + 18.0 - 34.0),
            Align2::LEFT_CENTER,
            &format!("Abilities ({})", ov.abilities.len()),
            "caption",
            ui.skin().color("gold"),
        );
        let row_h = 62.0;
        let visible = (list.height() / row_h).floor().max(1.0);
        let max_scroll = (ov.abilities.len() as f32 - visible).max(0.0);
        let wheel = ui.wheel_rect("co-list", list).wheel.y;
        self.list_scroll = (self.list_scroll - wheel / 60.0).clamp(0.0, max_scroll);
        let first = self.list_scroll.round() as usize;
        for (i, (id, name, alv, spell)) in ov.abilities.iter().enumerate().skip(first) {
            let y = list.min.y + row_h * 0.5 + (i - first) as f32 * row_h;
            if y + row_h * 0.5 > list.max.y + 0.5 {
                break;
            }
            let reached = *alv <= level;
            let picked = self.picked.as_deref() == Some(id.as_str());
            let at = pos2(list.min.x + 28.0, y);
            let icon = self.icons.get(id).cloned().flatten();
            let glyph = icon
                .as_deref()
                .map_or(Glyph::Text(&name[..1]), Glyph::Image);
            let hit = ui.medallion(("co-ab", id.as_str()), at, 24.0, glyph, "", picked, reached);
            let row = ui.hit_rect(
                ("co-ab-row", id.as_str()),
                Rect::from_min_size(pos2(at.x + 30.0, y - 24.0), vec2(list.width() - 58.0, 48.0)),
            );
            let alpha = if reached { 1.0 } else { 0.5 };
            ui.label_faded(
                at + vec2(36.0, -9.0),
                Align2::LEFT_CENTER,
                name,
                if picked { "heading" } else { "body" },
                alpha,
            );
            let sub = format!(
                "{}, level {alv}{}",
                if *spell { "Spell" } else { "Skill" },
                if reached { "" } else { " (not yet)" }
            );
            ui.label_faded(
                at + vec2(36.0, 13.0),
                Align2::LEFT_CENTER,
                &sub,
                "small",
                alpha,
            );
            if (hit.clicked || row.clicked) && !picked {
                self.picked = Some(id.clone());
                self.detail_scroll = 0.0;
            }
        }
        if self.list_scroll > 0.05 {
            ui.label_faded(
                pos2(list.max.x, list.min.y - 10.0),
                Align2::RIGHT_CENTER,
                "more above",
                "small",
                0.7,
            );
        }
        if self.list_scroll < max_scroll - 0.05 {
            ui.label_faded(
                pos2(list.max.x, list.max.y + 10.0),
                Align2::RIGHT_CENTER,
                "more below",
                "small",
                0.7,
            );
        }

        // The picked ability in full, at the level (or where it is learned).
        let ab = (rules.class(&class).ok()).and_then(|c| {
            c.abilities
                .iter()
                .find(|a| Some(&a.id) == self.picked.as_ref())
        });
        if let Some(ab) = ab {
            let key = (
                ab.id.clone(),
                level.max(ab.level),
                self.gear,
                self.difficulty,
            );
            if self.details.as_ref().is_none_or(|(k, _)| *k != key) {
                self.details = Some((key, ability_at(rules, &class, &race, at, ab)));
            }
            if let Some((_, d)) = &self.details {
                ui.label(
                    pos2(right.min.x, right.min.y + 18.0 - 34.0),
                    Align2::LEFT_CENTER,
                    &d.name,
                    "heading",
                );
                let mut y = right.min.y + 4.0;
                if ab.level > level {
                    ui.label_colored(
                        pos2(right.min.x, y + 8.0),
                        Align2::LEFT_CENTER,
                        &format!("Learned at level {}: shown as it is then", ab.level),
                        "small",
                        ui.skin().color("gold"),
                    );
                    y += 26.0;
                }
                let body = Rect::from_min_max(pos2(right.min.x, y), right.max);
                let pet_name = (d.pet.as_deref())
                    .and_then(|p| rules.pet(p).ok())
                    .map(|p| p.name.clone());
                let pet = d.pet.clone();
                let out = spell_card::details(
                    ui,
                    ("co-details", ab.id.as_str()),
                    body,
                    d,
                    pet_name.as_deref(),
                    &mut self.detail_scroll,
                );
                if out.pet_info {
                    if let Some(p) = pet {
                        self.pet
                            .open(rules, &p, level.max(ab.level), Some(&class), None);
                    }
                }
            }
        }
        if win.closed {
            self.close();
            return;
        }
        self.pet.draw(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    #[test]
    #[ignore = "slow: loads every rules file"]
    fn every_class_overview_grows_with_level_and_names_its_pets() {
        let r = rules();
        let at = |level| Setting {
            level,
            rarity: Rarity::Uncommon,
            difficulty: Challenge::Normal,
        };
        for c in r.classes.keys() {
            let lo = overview(r, c, "human", at(1)).expect(c);
            let hi = overview(r, c, "human", at(50)).expect(c);
            assert!(!lo.abilities.is_empty(), "{c}");
            let hp = |o: &Overview| {
                o.sections
                    .iter()
                    .flat_map(|s| &s.1)
                    .find_map(|l| match l {
                        Line::Row(a, b) if a == "Health" => b.parse::<f32>().ok(),
                        _ => None,
                    })
                    .expect("health")
            };
            assert!(hp(&hi) > hp(&lo), "{c}: health grows");
            let cl = r.class(c).unwrap();
            for a in &cl.abilities {
                let d = ability_at(r, c, "human", at(1), a);
                assert!(d.kind.contains(&a.level.to_string()), "{c} {}", a.id);
                if let Some(p) = &d.pet {
                    assert!(r.pet(p).is_ok(), "{c}: pet {p}");
                }
            }
        }
    }

    /// Arnd 2026-12-14: a warrior's attack power dropped from Common to
    /// Rare gear (the model kit had no affix stats).
    #[test]
    #[ignore = "slow: loads every rules file"]
    fn better_gear_never_makes_a_class_weaker() {
        let r = rules();
        for c in ["warrior", "rogue", "wizard", "cleric"] {
            let s = |rarity| {
                let at = Setting {
                    level: 30,
                    rarity,
                    difficulty: Challenge::Normal,
                };
                class_sheet(r, c, "human", at).unwrap()
            };
            let (lo, mid, hi) = (s(Rarity::Common), s(Rarity::Uncommon), s(Rarity::Rare));
            let power = |s: &Sheet| s.attack_power + s.spell_power;
            assert!(
                power(&lo) < power(&mid) && power(&mid) < power(&hi),
                "{c}: {} {} {}",
                power(&lo),
                power(&mid),
                power(&hi)
            );
            assert!(lo.max_hp < hi.max_hp, "{c} health");
        }
    }
}
