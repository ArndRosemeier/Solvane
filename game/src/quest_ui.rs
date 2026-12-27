//! Talking to people and the quest journal, in living ink (the concept views
//! in calibration/townsfolk/concept: the person's words in dark ink with red
//! links for local lore, their name as the heading, a levelled list to pick a
//! quest; the journal a book with the quests on the left and the chosen one
//! on the right). Personal quest signs share the live map's priorities.
//!
//! Keys: F talks to the named person standing near, J opens the journal,
//! Escape (or walking away) closes the talk.

#[path = "faction_ui.rs"]
mod factions;
#[path = "quest_pages.rs"]
mod pages;
#[path = "history_book.rs"]
mod history;
mod overlook;
mod loom_key;
mod leads;
mod tracker;
mod compass;
pub use compass::Compass;
mod progress;
mod offers;
mod signs;

use crate::host::{Event, Host};
use crate::intent::{Intent, PlayerId};
use crate::item_icons::ItemIcons;
use crate::items_look::ItemLooks;
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};
use solvane_rules::quests::{Access, News, QuestBook, QuestLog, QuestRefusal, Reply};
use solvane_rules::Rules;
use std::path::Path;

/// A talk under way.
#[derive(Clone, Debug)]
struct Talk {
    person: String,
    reply: Reply,
    /// When the words came (ink writes in from here).
    since: f32,
}

/// One quest in the journal.
#[derive(Clone, Debug)]
pub struct JournalEntry {
    pub id: String,
    pub title: String,
    pub giver: String,
    pub town: String,
    pub summary: String,
    pub line: String,
    pub emblem: String,
}

/// Where quest notes stand (design units, centre of the first) and how far apart: up to three,
/// below the target's frame and above the arrival banner (`combat_hud::BANNER_Y`).
pub const NOTE_TOP: f32 = 252.0;
pub const NOTE_STEP: f32 = 34.0;

/// The quest screens.
pub struct QuestUi {
    skin: std::sync::Arc<UiSkin>,
    rules: &'static Rules,
    /// The world's XP multiplier (`Host::xp_rate`), for the rewards shown.
    xp_rate: f32,
    /// Who reads the journal, for words that name them.
    me: solvane_rules::quests::Speaker,
    /// Map place names by id (for "asked of me by ..., <town>").
    places: std::collections::BTreeMap<String, String>,
    /// The talk page's height, from what it held last frame.
    signs: signs::Signs,
    talk_h: f32,
    talk: Option<Talk>,
    pub journal: bool,
    factions: factions::FactionPage,
    /// The key that opens it, as its title names it (follows Settings).
    pub key: String,
    picked: Option<String>,
    pages: pages::Pages,
    sketch: overlook::Sketch,
    /// The journal shows the Loom-Key.
    key_open: bool,
    talk_key: String,
    offer_page: usize,
    choices: Vec<(String, u32)>,
    history: Vec<Talk>,
    progress: Vec<progress::Notice>,
    icons: ItemIcons,
    /// What the last hand-in paid in gear, and who paid it: worn with one click from their page.
    earned: (String, Vec<String>),
    /// Where the quest list on the HUD ended, for what stands under it.
    pub tracker_end: f32,
    /// Short notes (quest taken, done) and when they came.
    notes: Vec<(String, f32)>,
    /// A long history open in its book (Tivik's link).
    reading: Option<history::Reading>,
}

/// Words for a quest that cannot be taken.
fn refusal_text(why: &QuestRefusal) -> String {
    why.message()
}

impl QuestUi {
    pub fn new(
        ui_dir: &Path,
        rules: &'static Rules,
        places: std::collections::BTreeMap<String, String>,
    ) -> EngineResult<QuestUi> {
        Ok(QuestUi {
            xp_rate: 1.0,
            me: Default::default(),
            places,
            rules,
            signs: Default::default(),
            talk_h: 360.0,
            skin: std::sync::Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            talk: None,
            journal: false,
            factions: Default::default(),
            key: crate::top_bar::key_name(crate::options::Action::Journal.default_key()),
            picked: None,
            pages: Default::default(),
            sketch: Default::default(),
            key_open: false,
            talk_key: crate::top_bar::key_name(crate::options::Action::Talk.default_key()),
            offer_page: 0,
            choices: vec![],
            history: vec![],
            progress: vec![],
            icons: ItemIcons::new(ui_dir, None),
            earned: Default::default(),
            tracker_end: 0.,
            notes: vec![],
            reading: None,
        })
    }

    /// Keep the same destination even with the active list folded.
    /// Item pictures by the looks the bags use.
    pub fn with_looks(mut self, ui_dir: &Path, looks: Option<ItemLooks>) -> Self {
        self.icons = ItemIcons::new(ui_dir, looks);
        self
    }

    pub fn map_contact<'a>(&self, book: &'a QuestBook, log: &QuestLog, access: Access<'_>) -> Option<&'a str> {
        let leads = self.hud_leads(book, log, access);
        let first = self.pages.preferred(log, &leads)?;
        let lead = leads.iter().find(|l| l.quest.id == first);
        lead.map(|l| l.quest.giver.as_str()).or_else(|| book.current_contact(log, first))
    }

    /// True while a talk, the journal or a history book is open (the game's keys wait).
    pub fn open(&self) -> bool {
        self.talk.is_some() || self.journal || self.reading.is_some()
    }

    pub fn showing_factions(&self) -> bool {
        self.journal && self.factions.open
    }

    pub fn talking_to(&self) -> Option<&str> {
        self.talk.as_ref().map(|t| t.person.as_str())
    }

    /// The quest the person in the talk offers now.
    pub fn offer(&self) -> Option<&str> {
        self.talk.as_ref().and_then(|t| t.reply.offer.as_deref())
    }

    pub fn close_talk(&mut self) {
        self.talk = None;
    }

    /// Follows the host's events for `me`: answers open the talk, quest news become notes.
    pub fn on_event(&mut self, ev: &Event, me: PlayerId, book: &QuestBook, now: f32) -> Option<String> {
        let title = |q: &str| book.quest(q).map_or(q.to_string(), |q| q.title.clone());
        match ev {
            Event::Said { who, reply } if *who == me => {
                if self.talking_to() != Some(&reply.person) {
                    self.offer_page = 0;
                }
                self.choices.clear();
                self.pages.reward = None;
                if let Some(old) = self.talk.take().filter(|t| t.person == reply.person) {
                    if self.history.len() >= 16 { self.history.remove(0); }
                    if old.reply.review.is_empty() && old.reply.offer.is_none() {
                        self.history.push(old);
                    }
                } else {
                    self.history.clear();
                }
                self.talk = Some(Talk {
                    person: reply.person.clone(),
                    reply: reply.clone(),
                    since: now,
                });
            }
            Event::Quest { who, news } if *who == me => {
                if let News::Completed { quest, .. } | News::Abandoned { quest }
                    | News::LeadDismissed { quest } = news
                {
                    self.progress.retain(|n| &n.quest != quest);
                    if self.pages.tracked.as_ref() == Some(quest) {
                        self.pages.toggle_tracking(quest);
                    }
                    if self.picked.as_ref() == Some(quest) {
                        self.select_quest(None);
                    }
                }
                let text = match news {
                    News::Accepted { quest } => {
                        if let Some(q) = book.quest(quest) {
                            self.signs.accepted(&q.giver);
                        }
                        self.offer_page = 0;
                        self.history.clear();
                        format!("Quest taken: {}", title(quest))
                    }
                    News::Progress { quest, step, have, need } if *need > 1 => {
                        return Some(self.show_count(book, quest, *step, *have, *need));
                    }
                    News::Progress { .. } => return None,
                    News::Advanced { quest, step } => {
                        let line = self.next_instruction(book, quest, *step);
                        if let Some(n) = self.progress.iter_mut().find(|n| &n.quest == quest && n.full()) {
                            n.detail = line;
                            return Some(n.line());
                        }
                        format!("{}: {line}", title(quest))
                    }
                    News::Completed { quest, reward } => {
                        format!(
                            "Quest done: {} (+{:.0} XP, {})",
                            title(quest),
                            reward.xp,
                            coin_text(reward.coin)
                        )
                    }
                    News::Abandoned { quest } => format!("Given up: {}", title(quest)),
                    News::LeadDismissed { quest } => format!("Lead dismissed: {}", title(quest)),
                };
                self.notes.push((text, now));
            }
            Event::SealEarned { who, name } if *who == me => {
                self.notes.push((format!("{name}: a piece of the Loom-Key ({})", self.key), now));
                return None;
            }
            Event::QuestRefused { who, why, .. } if *who == me => {
                self.notes.push((refusal_text(why), now));
            }
            _ => return None,
        }
        match ev {
            Event::Said { reply, .. } => Some(format!("{}: {}",
                book.person(&reply.person).map_or(reply.person.as_str(), |p| &p.name),
                reply.text.replace(['[', ']'], "").replace('\n', " "))),
            _ => self.notes.last().map(|(line, _)| line.clone()),
        }
    }

    /// F (or a click on the person: `talk_pressed`) talks to `near` (a person
    /// in reach), J toggles the journal (keys as bound in Settings). Escape
    /// and the close buttons shut their windows.
    pub fn keys(
        &mut self,
        input: &Input,
        near: Option<&str>,
        journal: Key,
        talk: Key,
        talk_pressed: bool,
    ) -> Vec<Intent> {
        self.key = crate::top_bar::key_name(journal);
        self.talk_key = crate::top_bar::key_name(talk);
        let mut out = vec![];
        if input.pressed(journal) {
            self.pages.confirm = None;
            self.journal = !self.journal;
        }
        if talk_pressed {
            if let Some(p) = near {
                out.push(Intent::converse(p, None));
            }
        }
        // Walking away ends the talk.
        if let Some(t) = &self.talk {
            if near != Some(t.person.as_str()) {
                self.talk = None;
            }
        }
        out
    }

    /// Open the journal on a particular faction, using its current standing.
    pub fn show_faction(&mut self, id: &str) {
        self.journal = true;
        self.factions.select(self.rules, id);
    }

    /// Open the journal at the page of the Loom-Key.
    pub fn show_key(&mut self) {
        self.journal = true;
        self.key_open = true;
    }

    /// Draws the hint, the talk, the journal and the notes; returns intents.
    pub fn draw(
        &mut self,
        frame: &Frame,
        book: &QuestBook,
        host: &Host,
        who: PlayerId,
        near: Option<&str>,
    ) -> Vec<Intent> {
        let Some(p) = host.player(who) else {
            return vec![];
        };
        self.xp_rate = host.xp_rate();
        self.me = host.speaker(who).unwrap_or_default();
        let (log, access) = (&p.kit.quests, p.kit.quest_access(host.trade_day()));
        let mut out = vec![];
        let now = frame.time;
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, now).design_height(900.0);
        let size = ui.size();
        // The hint: who can be talked to.
        if let (Some(p), None) = (near.and_then(|p| book.person(p)), &self.talk) {
            crate::key_caps::prompt(&ui, &self.talk_key, &format!("Talk to {}", p.name));
        }
        if let Some(t) = self.talk.clone() {
            let talk_ui = frame.ui.skin(&skin, now).design_fit(size.x.max(1260.), 900.);
            self.talk_page(&talk_ui, book, log, access, &t, now, &p.inventory, &mut out);
        }
        if self.journal {
            self.journal_book(&ui, book, log, access, host, who, &mut out);
        }
        self.history_book(&ui, book);
        // Leave the first two rows for counted progress during play.
        let skip = if self.progress.is_empty() { 0 } else { 2 };
        if ui.page_open() {
            // They wait until the page is read and closed.
            self.notes.iter_mut().for_each(|n| n.1 = now);
            return out;
        }
        self.notes.retain(|(_, at)| now - at < 5.0);
        for (i, (text, at)) in self.notes.iter().rev().take(3 - skip).enumerate() {
            ui.toast(pos2(size.x * 0.5, NOTE_TOP + (i + skip) as f32 * NOTE_STEP), text, now - at);
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn talk_page(
        &mut self,
        ui: &SkinUi,
        book: &QuestBook,
        log: &QuestLog,
        access: Access<'_>,
        t: &Talk,
        now: f32,
        inventory: &solvane_rules::inventory::Inventory,
        out: &mut Vec<Intent>,
    ) {
        let Some(person) = book.person(&t.person) else {
            return;
        };
        let size = ui.size();
        let (list, later) = offers::near_level(offers::rows(book, log, access, person), access.level);
        let spread = !list.is_empty() && t.reply.review.is_empty();
        let rect = if spread {
            crate::top_bar::page(size, vec2(1200., 770.))
        } else {
            Rect::from_min_size(pos2(size.x - 640., 80.), vec2(560., self.talk_h))
        };
        // A new answer opens a fresh page, so the ink writes in again.
        let win = ui.window(Window::book(
            ("talk", t.person.as_str(), (t.since * 100.0) as i64),
            rect,
            spread,
        ));
        if win.closed {
            self.talk = None;
            return;
        }
        let page = win.book.expect("a book window has pages");
        if spread {
            self.offer_list(ui, &page, t, &list, later, out);
        }
        let l = page.right.min + vec2(44.0, 40.0);
        let w = page.right.width() - 88.0;
        ui.ink_label(
            &page,
            l,
            Align2::LEFT_TOP,
            &person.name,
            "ink_title",
            0.0,
            0.0,
        );
        if !person.title.is_empty() {
            ui.ink_label(
                &page,
                l + vec2(0.0, 44.0),
                Align2::LEFT_TOP,
                &person.title,
                "ink_sub",
                0.1,
                0.0,
            );
        }
        ui.ink_rule(&page, l + vec2(0.0, 80.0), l + vec2(w, 80.0), 0.15);
        // A job just taken: where it leads, in place of the offer.
        let taken = t.reply.offer.as_deref().filter(|q| log.active.contains_key(*q));
        let way = taken.and_then(|q| book.journal_line(log, q));
        let words = way.unwrap_or_else(|| offers::dialogue(&t.reply.text, person, &list));
        let said = ui.ink_words(
            ("talk-words", t.since.to_bits(), taken.is_some()),
            &page,
            l + vec2(0.0, 98.0),
            w,
            &words,
            "ink_body",
            "ink_red",
            0.25,
        );
        if let Some(k) = said.clicked {
            out.push(Intent::converse(&t.person, Some(k.to_lowercase())));
        }
        let mut y = l.y + 98.0 + said.height + 22.0;
        y += self.history_link(ui, &page, book, t, pos2(l.x, y - 8.0), said.end);
        y = self.next_after(ui, &page, book, log, access, t, pos2(l.x, y), w, said.end);
        y = self.wear_earned(ui, t, inventory, pos2(l.x, y), w, out);
        if !t.reply.review.is_empty() {
            y = self.review(ui, &page, book, log, t, inventory, pos2(l.x, y), w, out);
        }
        if let Some(q) = t.reply.offer.as_deref().and_then(|q| book.quest(q)) {
            ui.ink_rule(&page, pos2(l.x, y), pos2(l.x + w, y), said.end);
            y += 14.0;
            ui.ink_label(
                &page,
                pos2(l.x, y),
                Align2::LEFT_TOP,
                &format!("Lv {}   {}", q.level, q.title),
                "ink_label",
                said.end,
                0.0,
            );
            y += 34.0;
            if taken.is_some() {
                y += 8.0;
                let go = Rect::from_min_size(pos2(l.x, y), vec2(w, 44.0));
                if ui.button(("go", q.id.as_str()), go, "On my way", ButtonKind::Primary, true).clicked {
                    self.talk = None;
                    return;
                }
                y += 44.0;
            } else {
                y = self.offer_terms(ui, &page, book, log, access, q, pos2(l.x, y), w, said.end, out);
            }
        }
        let controls = if spread { (page.right.max.y - 85.).max(y + 6.) } else { y + 6. };
        self.dialogue_controls(ui, t, pos2(l.x, controls), w, now, out);
        y += 50.;
        // Next frame the page fits what it holds.
        self.talk_h = (y - rect.min.y + 44.0).clamp(340.0, 770.0);
    }

    /// What a job asks and pays, and the button that takes it, from `at` down;
    /// returns where it ends.
    #[allow(clippy::too_many_arguments)]
    fn offer_terms(
        &self,
        ui: &SkinUi,
        page: &engine::ui_skin::Book,
        book: &QuestBook,
        log: &QuestLog,
        access: solvane_rules::quests::Access<'_>,
        q: &solvane_rules::quests::QuestDef,
        at: engine::egui::Pos2,
        w: f32,
        ink: f32,
        out: &mut Vec<Intent>,
    ) -> f32 {
        let mut y = at.y;
        let (h, _) = ui.ink_text(
            page,
            pos2(at.x, y),
            w,
            &q.summary,
            "ink_note",
            ink + 0.1,
        );
        y += h + 10.0;
        let reward = self.reward_text(book, log, q);
        let (h, _) = ui.ink_text(page, pos2(at.x, y), w, &reward, "ink_note", ink + 0.2);
        y += h + 18.0;
        let can = book.can_take(log, &q.id, access);
        let take = Rect::from_min_size(pos2(at.x, y), vec2(w, 44.0));
        let ready = page.age > 0.4;
        if ui
            .button(
                ("take", q.id.as_str()),
                take,
                "Take it",
                ButtonKind::Primary,
                ready && can.is_ok(),
            )
            .clicked
        {
            out.push(Intent::AcceptQuest(q.id.clone()));
        }
        y += 44.0;
        if let Err(why) = can {
            y += 40.0;
            ui.ink_label(
                page,
                pos2(at.x, y - 28.0),
                Align2::LEFT_TOP,
                &why.message(),
                "ink_note",
                ink + 0.2,
                0.0,
            );
        }
        y
    }

    #[allow(clippy::too_many_arguments)]
    fn journal_book(
        &mut self,
        ui: &SkinUi,
        book: &QuestBook,
        log: &QuestLog,
        access: Access<'_>,
        host: &Host,
        who: PlayerId,
        out: &mut Vec<Intent>,
    ) {
        let size = ui.size();
        let rect = crate::top_bar::page(size, vec2(1100.0, 640.0));
        let win = ui.window(Window::book("journal", rect, true));
        if win.closed {
            self.pages.confirm = None;
            self.journal = false;
            return;
        }
        let page = win.book.expect("a book window has pages");
        let l = page.left.min + vec2(56.0, 44.0);
        let lw = page.left.width() - 112.0;
        let switch = Rect::from_min_size(l + vec2(lw - 136., 0.), vec2(136., 38.));
        let label = if self.factions.open {
            "Quests"
        } else {
            "Factions"
        };
        if ui
            .button("journal-section", switch, label, ButtonKind::Normal, true)
            .clicked
        {
            self.factions.open = !self.factions.open;
        }
        if self.factions.open {
            self.factions.draw(ui, &page, host, who, &self.key);
            return;
        }
        if self.key_page(ui, &page, switch, book, log) || self.sketch.draw(ui, &page, switch) {
            return;
        }
        let title = crate::top_bar::titled("Quests", &self.key);
        let available = switch.left() - l.x - self.sketch.tab_width() - 8.;
        let style = ["ink_title", "ink_region", "ink_label"]
            .into_iter()
            .find(|s| ui.text_width(&title, s) <= available)
            .unwrap_or("ink_place");
        let leads = book.leads(log, access);
        let next = if leads.is_empty() { String::new() } else { format!("{} next, ", leads.len()) };
        let counts = format!("{} under way, {next}{} done", log.active.len(), log.done.len());
        ui.ink_label(
            &page,
            l,
            Align2::LEFT_TOP,
            &title,
            style,
            0.0,
            0.0,
        );
        ui.ink_label(
            &page,
            l + vec2(0.0, 44.0),
            Align2::LEFT_TOP,
            &counts,
            "ink_sub",
            0.1,
            0.0,
        );
        self.journal_pages(ui, &page, book, log, &leads, access.level, out);
    }
}

impl QuestUi {
    /// A map place's name ("Millwright's Crossing"); its id if the map has none.
    fn place_name(&self, id: &str) -> String {
        self.places
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_string())
    }

    /// "Reward: 1,200 XP, 3 silver 20 copper" (a data error shows as itself).
    fn reward_text(&self, book: &QuestBook, log: &QuestLog, q: &solvane_rules::quests::QuestDef) -> String {
        match book.payout(self.rules, q, log.active.get(&q.id)) {
            Ok(r) => {
                let mut text = format!("Reward: {:.0} XP, {}", r.xp * self.xp_rate, coin_text(r.coin));
                if q.daily { text.push_str(" · Daily bounty"); }
                if q.equipment {
                    if let Some(solvane_rules::world_rules::ItemReward::Roll { choice, rarity }) =
                        self.rules.quests.rewards.item.get(&q.size)
                    {
                        text.push_str(&format!(", choose 1 of {choice} {rarity:?} items (Lv {})", q.level));
                    }
                }
                if let Some(keepsake) = q.keepsake {
                    text.push_str(&format!(", the {}", keepsake.name()));
                }
                if let (Some(class), Some(id)) = (&q.requires.class, &q.teaches) {
                    if let Ok(ability) = self.rules.class_ability(class, id) {
                        text.push_str(&format!(", learn {}", ability.name));
                    }
                }
                // Let the page wrap the list. A single pledge can affect six factions.
                for (i, (id, value)) in r.standing.into_iter().enumerate() {
                    let name = self
                        .rules
                        .factions
                        .factions
                        .iter()
                        .find(|f| f.id == id)
                        .map_or(id.as_str(), |f| f.name.as_str());
                    text.push_str(if i == 0 { "\n" } else { ", " });
                    text.push_str(&format!("{name} {}", crate::view::standing_score(value)));
                }
                text
            }
            Err(e) => format!("Reward: {e}"),
        }
    }
}

/// Copper as gold, silver and copper.
fn coin_text(c: u64) -> String {
    solvane_rules::inventory::coin_text(c)
}
