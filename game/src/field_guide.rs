//! Contextual field guide. A character keeps learned lessons in its normal save.
//! The live HUD observes the local seat only and never issues gameplay intents.
mod badge;
pub use badge::BadgeLead;
pub(crate) use badge::QUEST as BADGE_QUEST;
pub mod calling;
mod lessons;

use crate::host::{Event, ItemAction};
use crate::intent::PlayerId;
use crate::options::Keys;
use crate::top_bar::Window as Menu;
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};
use lessons::{Lesson, Lesson::*, ALL};
use solvane_rules::{fight::FightEvent, save::GuideProgress, UnitId};

/// An automatic hint. The controls for all tips are in the reader ("?").
const CARD: engine::egui::Vec2 = vec2(430., 102.);
/// How far round the card's emblem the way-finding arrow sits.
const ARROW_OUT: f32 = 25.;

/// Facts sampled from existing UI views. Never scan the world for a hint.
#[derive(Default)]
pub struct Context {
    pub blocked: bool,
    pub badge: Option<BadgeLead>,
    pub tips_off: bool,
    pub dead: bool,
    pub fighting: bool,
    pub moving: bool,
    pub looking: bool,
    pub swimming: bool,
    pub climbing: bool,
    pub lantern: bool,
    pub changed_light: bool,
    pub near: bool,
    pub vendor: bool,
    pub bank: bool,
    pub inn: bool,
    pub mechanism: bool,
    pub exchange: bool,
    pub party: bool,
    pub local_party: bool,
    pub can_recruit: bool,
    pub chatting: bool,
    pub loot: bool,
    pub loot_open: bool,
    pub map: bool,
    pub journal: bool,
    pub factions: bool,
    pub talking: bool,
    pub trading: bool,
    pub banking: bool,
    pub bars: bool,
    pub augments: bool,
    pub wonders: bool,
    pub settings: bool,
    pub portal: bool,
    pub foe: bool,
    pub meditating: bool,
    pub power: Option<f32>,
    pub pet: bool,
    pub grave: bool,
    pub quests: bool,
    pub tracker: Option<Rect>,
    /// How far down that column the quest list reached.
    pub tracker_end: f32,
    pub train: bool,
    pub upgrade: bool,
    pub rune: bool,
    pub scroll: bool,
    pub discovered: bool,
    pub level: u32,
}

#[derive(Default)]
pub struct FieldGuide {
    pub calling: calling::Calling,
    // Mutate only via FieldGuide::advance, including dismissal and review.
    showing: Option<Lesson>,
    visible: f32,
    delay: f32,
    played: f32,
    review: Option<usize>,
    standing_changed: bool,
    new_ability: bool,
    spent: bool,
    points: bool,
    level: u32,
}

impl Context {
    /// Under the quest list, so the card leaves the middle of the view (and the person it
    /// speaks of) free: at the top of the column before the first quest, beside it when quests
    /// or a party fill it.
    fn card_origin(&self) -> engine::egui::Pos2 {
        match self.tracker {
            Some(column) if self.tracker_end + CARD.y <= column.bottom() => {
                pos2(column.left(), column.top().max(self.tracker_end))
            }
            Some(column) => pos2(column.right() + 12., 337.),
            None if self.party => pos2(336., 337.),
            None => crate::combat_hud::left_column(0).min,
        }
    }
}

impl FieldGuide {
    pub fn reviewing(&self) -> bool {
        self.review.is_some()
    }

    fn inventory_lesson(action: ItemAction) -> Lesson {
        match action {
            ItemAction::Wear => Gear,
            ItemAction::Bank => Bank,
            ItemAction::Loot => Loot,
        }
    }

    // The host can still refuse the request.
    pub fn action(book: &mut GuideProgress, intent: &crate::intent::Intent) {
        use crate::intent::Intent;
        match intent {
            Intent::Item(op) => {
                if let Some(action) = ItemAction::of(op) {
                    book.try_action(Self::inventory_lesson(action).id());
                }
            }
            Intent::Interact(_) => book.try_action(Mechanism.id()),
            _ => {}
        }
    }

    pub fn event(
        &mut self,
        book: &mut GuideProgress,
        event: &Event,
        me: PlayerId,
        unit: UnitId,
        hostile: impl Fn(UnitId) -> bool,
    ) {
        let learned = match event {
            Event::ItemHandled { who, action } if *who == me => Self::inventory_lesson(*action),
            Event::RunesMoved { who, set, .. } if *who == me && !set.is_empty() => Rune,
            Event::AugmentsSet { who, .. } if *who == me => Augment,
            Event::BarsSet { who, .. } if *who == me => Bars,
            Event::Traded { who, .. } if *who == me => Vendor,
            Event::Served {
                who,
                offer: solvane_rules::services::Offer::Bind,
                ..
            } if *who == me => Inn,
            Event::Trained { who, .. } | Event::Scribed { who, .. } if *who == me => {
                self.new_ability = true;
                if matches!(event, Event::Trained { .. }) {
                    Train
                } else {
                    Learn
                }
            }
            Event::LevelUp { who, learned, .. } if *who == me => {
                self.new_ability |= !learned.is_empty();
                return;
            }
            Event::Standing { who, .. } | Event::Warned { who, .. } if *who == me => {
                self.standing_changed = true;
                return;
            }
            Event::PartyChat { who, .. } if *who == me => Chat,
            Event::Exchanged { players, .. } if players.contains(&me) => Exchange,
            Event::Quest { who, news } if *who == me => {
                use solvane_rules::quests::News;
                match news {
                    News::Completed { quest, .. } if quest == BADGE_QUEST => {
                        book.complete(Badge.id())
                    }
                    News::Abandoned { quest } if quest == BADGE_QUEST => {
                        book.retire(Badge.id(), false)
                    }
                    _ => {}
                }
                Quest
            }
            Event::Recovered { who, .. } if *who == me => Recovery,
            Event::PortalChannel { who, .. } if *who == me => {
                book.try_action(Portal.id());
                return;
            }
            Event::DoorOpened(door) if door.by == Some(me) => Portal,
            Event::Released { who } | Event::Raised { who, .. } if *who == me => Death,
            Event::CacheLooted { who, .. } | Event::ProgressKeyFound { who, .. } if *who == me => {
                Mechanism
            }
            Event::Fight(
                FightEvent::Used {
                    unit: actor,
                    target,
                    ..
                }
                | FightEvent::Swing {
                    unit: actor,
                    target,
                },
            ) if *actor == unit && hostile(*target) => Attack,
            _ => return,
        };
        book.complete(learned.id());
    }

    /// Check learned actions even under a window. A player who found the
    /// control independently should never be asked to do it all over again.
    fn observe(&mut self, b: &mut GuideProgress, c: &Context) {
        for (lesson, did) in [
            // DeathUi teaches release and revival. Count the resolution above.
            (Move, c.moving),
            (Camera, c.looking),
            (Map, c.map),
            (Talk, c.talking),
            (Quest, c.quests),
            (Journal, c.journal),
            (Faction, c.factions),
            (Target, c.foe),
            (Meditate, c.meditating),
            (Companion, c.local_party),
            (Lantern, c.changed_light),
            (Wonders, c.wonders),
        ] {
            if did {
                b.complete(lesson.id());
            }
        }
        // Opening a window is enough for a lesson about finding that
        // window. A lesson about trading or spending needs a result.
        for (lesson, opened) in [
            (Loot, c.loot_open),
            (Vendor, c.trading),
            (Bank, c.banking),
            (Bars, c.bars),
            (Augment, c.augments),
            (Chat, c.party && c.chatting),
            (Settings, c.settings),
        ] {
            if opened {
                b.try_action(lesson.id());
            }
        }
        self.spent |= c.power.is_some_and(|p| p < 0.88);
    }

    fn choose(&self, b: &GuideProgress, c: &Context) -> Option<Lesson> {
        if c.dead {
            return None;
        }
        if c.swimming {
            return (!b.quiet(Swim.id())).then_some(Swim);
        }
        if c.fighting || c.meditating {
            return None;
        }
        if c.climbing {
            return (!b.quiet(Climb.id())).then_some(Climb);
        }
        if c.foe {
            return (!b.quiet(Attack.id())).then_some(Attack);
        }
        let town = c.near && !c.vendor;
        let elapsed = self.played;
        let low = c.power.is_some_and(|p| p < 0.65);
        [
            (Recovery, c.grave),
            (Loot, c.loot),
            (Badge, c.badge.is_some()),
            (Meditate, low && !c.moving),
            (Mechanism, c.mechanism),
            (Move, elapsed > 2. && c.level == 1),
            (Bank, c.bank),
            (Inn, c.inn),
            (Train, c.train),
            (Vendor, c.vendor),
            (Talk, town),
            (Quest, town && b.done(Talk.id())),
            (Exchange, c.exchange),
            (Learn, c.scroll),
            (Rune, c.rune),
            (Gear, c.upgrade),
            (Reserve, self.spent),
            (Pet, c.pet),
            (Bars, self.new_ability || c.level >= 2),
            (Journal, c.quests),
            (Faction, self.standing_changed),
            (Augment, self.points),
            (Portal, c.portal),
            (Chat, c.party),
            (Lantern, c.lantern && elapsed > 12.),
            (Camera, elapsed > 7. && c.level == 1),
            (Map, elapsed > 16.),
            (Target, elapsed > 28. && !c.near),
            (Wonders, c.discovered && elapsed > 42.),
            (Companion, c.can_recruit && elapsed > 90.),
            (Settings, elapsed > 150. && c.level == 1),
        ]
        .into_iter()
        .find(|(lesson, ready)| *ready && !b.quiet(lesson.id()))
        .map(|(l, _)| l)
    }

    fn retire(&mut self, b: &mut GuideProgress, dismissed: bool) {
        if let Some(l) = self.showing.take() {
            b.retire(l.id(), dismissed);
        }
        self.visible = 0.;
        self.delay = 8.;
    }

    fn advance(&mut self, b: &mut GuideProgress, c: &Context, dt: f32, hovering: bool) {
        self.observe(b, c);
        if c.blocked || c.fighting || c.dead {
            self.review = None;
        }
        if c.fighting || c.dead {
            self.showing = None;
            self.visible = 0.;
            return;
        }
        if c.blocked || self.review.is_some() {
            return;
        }
        let dt = dt.clamp(0., 0.1);
        self.played += dt;
        self.delay = (self.delay - dt).max(0.);
        if c.tips_off || b.muted() {
            self.showing = None;
            self.visible = 0.;
            return;
        }
        let next = self.choose(b, c);
        if self.showing != next {
            if self.showing.is_some() {
                self.delay = self.delay.max(if self.visible < 1. { 1. } else { 4. });
            }
            self.showing = None;
            self.visible = 0.;
            if self.delay == 0. || matches!(next, Some(Swim | Climb | Badge)) {
                self.showing = next;
            }
        }
        if self.showing.is_some() && self.showing != Some(Badge) && !hovering {
            self.visible += dt;
            if self.visible >= 12. {
                self.retire(b, false);
            }
        }
    }

    fn toggle_review(&mut self) {
        if self.review.take().is_none() {
            self.review = Some(
                ALL.iter()
                    .position(|l| Some(*l) == self.showing)
                    .unwrap_or(0),
            );
        }
    }

    /// The card's round picture: a click opens the reader, and an arrow on
    /// its rim shows the way when the lesson leads somewhere.
    fn emblem(
        &mut self,
        ui: &SkinUi,
        at: engine::egui::Pos2,
        lesson: Lesson,
        c: &Context,
        reading: bool,
    ) {
        let icon = match lesson {
            Move | Camera | Map | Swim | Climb | Lantern => Menu::Map,
            Gear | Loot | Learn | Vendor | Bank | Inn | Exchange => Menu::Inventory,
            Rune | Augment => Menu::Augments,
            Attack | Target | Bars | Reserve | Meditate | Train | Pet => Menu::ActionBars,
            Mechanism | Wonders | Portal => Menu::Wonders,
            Settings => Menu::Settings,
            _ => Menu::Journal,
        }
        .icon();
        let badge = ui.medallion(
            "guide-badge",
            at + vec2(29., 26.),
            20.,
            Glyph::Image(&icon),
            "",
            true,
            true,
        );
        if badge.clicked && !reading {
            self.review = ALL.iter().position(|l| *l == lesson);
        }
        // The way to go, turning with the view, on the emblem's rim.
        if let Some(deg) = c
            .badge
            .filter(|_| lesson == Badge)
            .and_then(BadgeLead::bearing)
        {
            let (sin, cos) = deg.to_radians().sin_cos();
            ui.map_pin(
                at + vec2(29., 26.) + vec2(sin, -cos) * ARROW_OUT,
                MapPin::Pointer(deg),
                1.,
            );
        }
    }

    fn draw_lesson(ui: &SkinUi, at: engine::egui::Pos2, lesson: Lesson, c: &Context, keys: &Keys) {
        let (title, lines) = match (lesson, c.badge) {
            (Badge, Some(lead)) => lead.copy(keys),
            _ => (lesson.title(), lesson.lines(keys)),
        };
        ui.label_colored(
            at + vec2(66., 25.),
            Align2::LEFT_CENTER,
            title,
            "name",
            ui.skin().color("brass_hi"),
        );
        for (i, line) in lines.iter().enumerate() {
            crate::key_caps::draw(ui, at + vec2(18., 58. + i as f32 * 24.), line, "small");
        }
    }

    pub fn draw(
        &mut self,
        frame: &Frame,
        skin: &UiSkin,
        b: &mut GuideProgress,
        c: &Context,
        keys: &Keys,
        rules: &solvane_rules::Rules,
        class: &str,
        prefs: &mut crate::options_ui::Prefs,
    ) {
        if self.level != c.level {
            self.level = c.level;
            self.points = rules.augment_points(class, c.level).unwrap_or_default() > 0;
        }
        let ui = frame.ui.skin(skin, frame.time).design_height(900.);
        let at = c.card_origin();
        let card = Rect::from_min_size(at, CARD);
        self.advance(
            b,
            c,
            frame.dt,
            ui.pointer().is_some_and(|p| card.contains(p)),
        );
        if c.blocked || c.fighting || c.dead {
            return;
        }
        let help = ui.round_toggle(
            "field-guide",
            pos2(184., 201.),
            15.,
            Glyph::Text("?"),
            "",
            self.review.is_some(),
        );
        if help.hovered {
            ui.tooltip(
                "guide-tip",
                pos2(208., 185.),
                &Tooltip {
                    title: "Field guide",
                    title_color: None,
                    lines: &[("Browse lessons or change automatic tips.", "quiet")],
                    width: 300.,
                },
            );
        }
        if help.clicked {
            self.toggle_review();
        }
        let review = self.review;
        let Some(lesson) = review.map(|i| ALL[i]).or(self.showing) else {
            return;
        };
        b.see(lesson.id());
        let rect = if review.is_some() {
            Rect::from_min_size(at, vec2(card.width(), 276.))
        } else {
            card
        };
        if review.is_some() {
            if ui
                .window(Window::glass("guide-reader", rect, [12.; 4]).no_close_button())
                .closed
            {
                self.review = None;
                return;
            }
        } else {
            // A hint behaves like other HUD content, leaving Escape for the game.
            ui.hit_rect("guide-surface", rect);
            ui.glass_panel(rect, [12.; 4]);
        }
        ui.wheel_rect("guide-panel", rect);
        self.emblem(&ui, at, lesson, c, review.is_some());
        Self::draw_lesson(&ui, at, lesson, c, keys);
        let close = ui.round_button(
            "guide-close",
            at + vec2(405., 24.),
            12.,
            Glyph::Text("x"),
            "",
        );
        if close.hovered && review.is_none() {
            ui.tooltip(
                "guide-close-tip",
                at + vec2(CARD.x + 8., 0.),
                &Tooltip {
                    title: "Hide this tip",
                    title_color: None,
                    lines: &[(
                        "The ? button beside the portrait turns all tips off.",
                        "quiet",
                    )],
                    width: 260.,
                },
            );
        }
        if close.clicked {
            if self.review.take().is_none() {
                self.retire(b, true);
            }
            return;
        }
        let button = |id: &str, x: f32, y: f32, w: f32, text: &str| {
            ui.button(
                ("guide", id),
                Rect::from_min_size(at + vec2(x, y), vec2(w, 32.)),
                text,
                ButtonKind::Normal,
                true,
            )
            .clicked
        };
        let Some(page) = review else { return };
        let caption = if c.tips_off {
            "Enable tips for all characters"
        } else {
            "Turn off tips for all characters"
        };
        if button("profile-tips", 13., 230., 401., caption) {
            prefs.set_onboarding_tips(c.tips_off);
            self.showing = None;
            self.visible = 0.;
            self.delay = 0.;
            return;
        }
        // Chapters jump directly to their first topic, even after a reset.
        for (i, (name, first)) in [
            ("Travel", Move),
            ("Quests", Badge),
            ("Combat", Target),
            ("Items", Loot),
            ("Party", Pet),
            ("World", Swim),
        ]
        .into_iter()
        .enumerate()
        {
            if button(
                name,
                13. + (i % 3) as f32 * 136.,
                105. + (i / 3) as f32 * 36.,
                130.,
                name,
            ) {
                self.review = ALL.iter().position(|l| *l == first);
            }
        }
        if button("prev", 13., 190., 44., "<") {
            self.review = Some((page + ALL.len() - 1) % ALL.len());
        }
        ui.label(
            at + vec2(98., 206.),
            Align2::CENTER_CENTER,
            &format!("{} / {}", page + 1, ALL.len()),
            "number",
        );
        if button("next", 139., 190., 44., ">") {
            self.review = Some((page + 1) % ALL.len());
        }
        if !c.tips_off
            && button(
                "tips",
                202.,
                190.,
                116.,
                if b.muted() {
                    "Unmute hero"
                } else {
                    "Mute hero"
                },
            )
        {
            b.set_muted(!b.muted());
            self.showing = None;
            self.delay = 8.;
        }
        if button("reset", 324., 190., 90., "Restart") {
            b.reset();
            self.review = Some(0);
            self.showing = None;
            self.delay = 0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_lesson_stands_under_the_quest_list_or_beside_a_full_column() {
        for seats in 0..=3 {
            let column = crate::combat_hud::left_column(seats);
            for end in [column.top(), column.top() + 120., column.bottom()] {
                let c = Context {
                    tracker: Some(column),
                    tracker_end: end,
                    party: seats > 0,
                    ..Default::default()
                };
                let card = Rect::from_min_size(c.card_origin(), CARD);
                let list = Rect::from_min_max(column.min, pos2(column.right(), end));
                assert!(card.top() >= end || card.left() > list.right());
                assert!(card.bottom() <= column.bottom());
            }
        }
    }

    fn ready() -> FieldGuide {
        FieldGuide {
            played: 5.,
            ..Default::default()
        }
    }

    #[test]
    fn doing_an_action_early_skips_its_lesson_even_inside_a_window() {
        let (mut g, mut b) = (ready(), GuideProgress::default());
        let mut c = Context {
            level: 1,
            ..Default::default()
        };
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, Some(Move));
        c.blocked = true;
        c.map = true;
        c.moving = true;
        g.advance(&mut b, &c, 0.1, false);
        assert!(b.done("map") && b.done("move"));
        c.blocked = false;
        c.map = false;
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, None);
    }

    #[test]
    fn combat_pauses_help_and_recovery_only_uses_the_players_actions() {
        let (mut g, mut b) = (ready(), GuideProgress::default());
        let mut c = Context {
            fighting: true,
            power: Some(0.35),
            ..Default::default()
        };
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, None);
        c.fighting = false;
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, Some(Meditate));
        c.meditating = true;
        g.advance(&mut b, &c, 0.1, false);
        assert!(b.done("meditate"));
        assert_eq!(g.showing, None);
        c.meditating = false;
        for _ in 0..55 {
            g.advance(&mut b, &c, 0.1, false);
        }
        assert_eq!(g.showing, Some(Reserve));
    }

    #[test]
    fn only_a_local_result_demonstrates_an_action() {
        use crate::intent::Intent;
        use solvane_rules::inventory::{ItemOp, Loc};
        let (mut g, mut b) = (FieldGuide::default(), GuideProgress::default());
        let me = PlayerId(1);
        g.event(&mut b, &Event::Equipped { who: me }, me, 0, |_| false);
        assert!(!b.done("gear"));
        let solo = Context {
            chatting: true,
            ..Default::default()
        };
        g.observe(&mut b, &solo);
        assert!(!b.done(Chat.id()));
        let mut drag = GuideProgress::default();
        FieldGuide::action(
            &mut drag,
            &Intent::Item(ItemOp::Move {
                from: Loc::Pack(0),
                to: Loc::Worn(0),
            }),
        );
        assert!(drag.lesson(Gear.id()).tried && !drag.done(Gear.id()));
        FieldGuide::action(&mut b, &Intent::Item(ItemOp::Equip { from: Loc::Pack(0) }));
        assert!(b.lesson("gear").tried && !b.done("gear"));
        let wore = |who| Event::ItemHandled {
            who,
            action: ItemAction::Wear,
        };
        g.event(&mut b, &wore(PlayerId(2)), me, 0, |_| false);
        assert!(!b.done("gear"));
        g.event(&mut b, &wore(me), me, 0, |_| false);
        assert!(b.done("gear"));
        FieldGuide::action(&mut b, &Intent::Interact("sluice".into()));
        assert!(b.lesson("mechanism").tried && !b.done("mechanism"));
        for (unit, target, expected) in [(0, 1, false), (1, 2, false), (0, 2, true)] {
            g.event(
                &mut b,
                &Event::Fight(FightEvent::Swing { unit, target }),
                me,
                0,
                |id| id == 2,
            );
            assert_eq!(b.done(Attack.id()), expected);
        }
    }

    #[test]
    fn closing_a_card_silences_it_without_teaching_the_action() {
        let (mut g, mut b) = (ready(), GuideProgress::default());
        let c = Context {
            vendor: true,
            ..Default::default()
        };
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, Some(Vendor));
        g.retire(&mut b, true);
        assert!(b.lesson("vendor").dismissed && !b.done("vendor"));
        assert_ne!(g.choose(&b, &c), Some(Vendor));
    }

    #[test]
    fn opening_a_window_only_counts_as_trying_the_transaction() {
        let (mut g, mut b) = (ready(), GuideProgress::default());
        g.observe(
            &mut b,
            &Context {
                loot_open: true,
                trading: true,
                banking: true,
                augments: true,
                bars: true,
                chatting: true,
                party: true,
                ..Default::default()
            },
        );
        for lesson in [Loot, Vendor, Bank, Augment, Bars, Chat] {
            assert!(b.lesson(lesson.id()).tried && !b.done(lesson.id()));
        }
    }

    #[test]
    fn profile_switch_hides_active_and_new_tips_without_muting_the_hero() {
        let (mut g, mut b) = (ready(), GuideProgress::default());
        let mut c = Context {
            swimming: true,
            ..Default::default()
        };
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, Some(Swim));
        c.tips_off = true;
        g.advance(&mut b, &c, 0.1, false);
        assert!(g.showing.is_none());
        assert!(!b.muted() && !b.done(Swim.id()));
        let mut other = ready();
        other.advance(&mut GuideProgress::default(), &c, 0.1, false);
        assert!(other.showing.is_none());
        c.tips_off = false;
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, Some(Swim));
    }

    #[test]
    fn interrupted_tips_are_not_spent_and_completed_tips_stay_quiet() {
        let (mut g, mut b) = (ready(), GuideProgress::default());
        let mut c = Context {
            loot: true,
            ..Default::default()
        };
        for _ in 0..160 {
            g.advance(&mut b, &c, 0.1, true);
        }
        assert!(!b.done("loot"));
        c.blocked = true;
        for _ in 0..160 {
            g.advance(&mut b, &c, 0.1, false);
        }
        assert!(!b.done("loot"));
        c.blocked = false;
        for _ in 0..125 {
            g.advance(&mut b, &c, 0.1, false);
        }
        assert!(b.quiet("loot") && !b.done("loot"));
        assert!(!b.lesson("loot").dismissed);
        g.event(
            &mut b,
            &Event::ItemHandled {
                who: PlayerId(0),
                action: ItemAction::Loot,
            },
            PlayerId(0),
            0,
            |_| false,
        );
        assert!(b.done("loot"));
        b.set_muted(true);
        c.swimming = true;
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, None);
        b.reset();
        g.advance(&mut b, &c, 0.1, false);
        assert_eq!(g.showing, Some(Swim));
    }
}
