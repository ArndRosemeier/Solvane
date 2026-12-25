//! Navigation is local. Preview and confirmation both go through the host.
use super::*;
use engine::egui::Pos2;
use engine::ui_skin::Book;
use solvane_rules::inventory::{Inventory, ItemOp, Loc};
use solvane_rules::quests::QuestDef;

#[derive(Default)]
pub(super) struct Pages {
    pub tracked: Option<String>,
    pub(super) folded: bool,
    pub(super) hud_page: usize,
    pub(super) reward: Option<usize>,
    completed: bool,
    start: usize,
    detail: usize,
    pub(super) confirm: Option<String>,
}

/// The host interprets the selected index in exactly this order.
fn reward_cards(
    rules: &Rules,
    inv: &Inventory,
    quest: &QuestDef,
) -> Option<Vec<crate::item_view::Card>> {
    let offer = solvane_rules::LootSource::Quest {
        class: &inv.owner.class,
        quest,
    };
    let items = rules.loot(&offer, 0).ok()?.items;
    if quest.equipment && items.is_empty() {
        return None;
    }
    Some(
        items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                crate::item_view::gear_card(
                    rules,
                    inv,
                    item,
                    solvane_rules::inventory::ItemId(u64::MAX - i as u64),
                    rules.items.durability.max,
                    inv.is_upgrade(rules, item),
                    false,
                )
            })
            .collect(),
    )
}

/// The one line that says what a piece does: its damage or its armour.
fn gist(card: &crate::item_view::Card) -> Option<&str> {
    card.lines
        .iter()
        .find(|(_, style)| *style == "tip")
        .map(|(text, _)| text.as_str())
}

/// Where a piece just earned lies in the bags, while it beats what is worn.
fn to_wear(rules: &Rules, inv: &Inventory, names: &[String]) -> Option<Loc> {
    inv.cells().into_iter().find_map(|(at, stack)| {
        let item = stack?.thing.gear()?;
        (names.contains(&item.name) && inv.is_upgrade(rules, item)).then_some(at)
    })
}

impl QuestUi {
    /// The newcomer's run hands `quest` in for its first piece, as the clicks do.
    pub(crate) fn claim_first(
        &mut self,
        host: &Host,
        who: PlayerId,
        person: &str,
        quest: &str,
    ) -> Intent {
        let cards = (host.quests().and_then(|b| b.quest(quest)))
            .zip(host.inventory(who))
            .and_then(|(q, inv)| reward_cards(self.rules, inv, q));
        self.earned = (
            person.into(),
            cards
                .iter()
                .flatten()
                .take(1)
                .map(|c| c.name.clone())
                .collect(),
        );
        self.talk = None;
        Intent::Converse {
            person: person.into(),
            keyword: None,
            choices: vec![(quest.into(), 0)],
        }
    }

    /// "Wear it now" for the gear this person just paid, until it is worn; returns where it ends.
    pub(super) fn wear_earned(
        &mut self,
        ui: &SkinUi,
        t: &Talk,
        inv: &Inventory,
        at: Pos2,
        w: f32,
        out: &mut Vec<Intent>,
    ) -> f32 {
        if self.earned.0 != t.person || !t.reply.review.is_empty() || t.reply.offer.is_some() {
            return at.y;
        }
        let Some(from) = to_wear(self.rules, inv, &self.earned.1) else {
            return at.y;
        };
        let rect = Rect::from_min_size(at, vec2(w, 44.));
        if ui
            .button(
                "wear-earned",
                rect,
                "Wear it now",
                ButtonKind::Primary,
                true,
            )
            .clicked
        {
            out.push(Intent::Item(ItemOp::Equip { from }));
        }
        at.y + 58.
    }

    pub(super) fn dialogue_controls(
        &mut self,
        ui: &SkinUi,
        t: &Talk,
        at: Pos2,
        w: f32,
        now: f32,
        out: &mut Vec<Intent>,
    ) {
        let cell = |x, width| Rect::from_min_size(at + vec2(x, 0.), vec2(width, 36.));
        if ui
            .button(
                "talk-back",
                cell(0., 84.),
                "Back",
                ButtonKind::Normal,
                !self.history.is_empty(),
            )
            .clicked
        {
            if let Some(mut old) = self.history.pop() {
                old.since = now;
                self.talk = Some(old);
                self.choices.clear();
                self.pages.reward = None;
            }
        }
        if ui
            .button(
                "talk-hail",
                cell(92., 94.),
                "Re-hail",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            out.push(Intent::converse(&t.person, None));
        }
        if ui
            .button(
                "talk-done",
                cell(w - 118., 118.),
                "Close",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            self.close_talk();
        }
    }

    pub(super) fn review(
        &mut self,
        ui: &SkinUi,
        page: &Book,
        book: &QuestBook,
        log: &QuestLog,
        t: &Talk,
        inv: &Inventory,
        mut at: Pos2,
        w: f32,
        out: &mut Vec<Intent>,
    ) -> f32 {
        let Some(id) = t.reply.review.get(self.choices.len()) else {
            return at.y;
        };
        let Some(q) = book.quest(id) else { return at.y };
        ui.ink_label(
            page,
            at,
            Align2::LEFT_TOP,
            &format!("Lv {}   {}", q.level, q.title),
            "ink_label",
            0.15,
            0.,
        );
        at.y += 34.;
        let mut reward = self.reward_text(book, log, q);
        if q.equipment {
            if let Ok(class) = self.rules.class(&inv.owner.class) {
                reward.insert_str(0, &format!("{} · ", class.name));
            }
        }
        let (h, _) = ui.ink_text(page, at, w, &reward, "ink_note", 0.2);
        at.y += h + 14.;
        let Some(cards) = reward_cards(self.rules, inv, q) else {
            ui.label(at, Align2::LEFT_TOP, "Equipment unavailable.", "tip");
            return at.y + 38.;
        };
        let last = self.choices.len() + 1 == t.reply.review.len();
        let mut hovered = None;
        for (index, card) in cards.iter().enumerate() {
            let gist = gist(card);
            let text_w = w - 78.;
            let name_h = ui.paragraph_height(text_w, &card.name, "body");
            let gist_h = gist.map_or(0., |g| ui.paragraph_height(text_w, g, "small"));
            let rect = Rect::from_min_size(at, vec2(w, (name_h + gist_h + 12.).max(58.)));
            let kind = if self.pages.reward == Some(index) {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            };
            let hit = ui.button(("reward", id, index), rect, "", kind, page.age > 0.35);
            if let Some(icon) = self.icons.of(&card.icon) {
                let place = Rect::from_min_size(
                    rect.min + vec2(8., (rect.height() - 46.) / 2.),
                    vec2(46., 46.),
                );
                ui.picture(place, &icon, 1.);
            }
            crate::inventory_ui::upgrade_mark(ui, rect, card);
            let text = rect.min + vec2(66., (rect.height() - name_h - gist_h) / 2.);
            ui.paragraph_colored(
                text,
                text_w,
                &card.name,
                "body",
                crate::inventory_ui::card_colour(card),
            );
            if let Some(g) = gist {
                ui.paragraph(text + vec2(0., name_h), text_w, g, "small");
            }
            if hit.hovered {
                hovered = Some(index);
            }
            if hit.clicked {
                self.pages.reward = Some(index);
            }
            at.y += rect.height() + 6.;
        }
        if let Some(i) = hovered.or(self.pages.reward) {
            if let Some(card) = cards.get(i) {
                crate::inventory_ui::item_tip(
                    ui,
                    ("reward-tip", id, i),
                    pos2(at.x - 464., 140.),
                    card,
                    400.,
                );
            }
        }
        let choice = if cards.is_empty() {
            Some(0)
        } else {
            self.pages.reward
        };
        let action = if choice.is_none() {
            "Choose your reward"
        } else if last {
            "Hand in"
        } else {
            "Next"
        };
        let confirm = ui.button(
            ("claim", id),
            Rect::from_min_size(at, vec2(w, 42.)),
            action,
            ButtonKind::Primary,
            choice.is_some() && page.age > 0.35,
        );
        if let Some(index) = choice.filter(|_| confirm.clicked) {
            self.pages.reward = None;
            self.choices.push((id.clone(), index as u32));
            if self.earned.0 != t.person || self.choices.len() == 1 {
                self.earned = (t.person.clone(), vec![]);
            }
            self.earned
                .1
                .extend(cards.get(index).map(|c| c.name.clone()));
            if last {
                out.push(Intent::Converse {
                    person: t.person.clone(),
                    keyword: t.reply.keyword.clone(),
                    choices: std::mem::take(&mut self.choices),
                });
                self.talk = None;
            }
        }
        at.y += 48.;
        at.y
    }

    pub(super) fn journal_pages(
        &mut self,
        ui: &SkinUi,
        page: &Book,
        book: &QuestBook,
        log: &QuestLog,
        out: &mut Vec<Intent>,
    ) {
        let l = page.left.min + vec2(56., 44.);
        let w = page.left.width() - 112.;
        let switch = Rect::from_min_size(l + vec2(w - 136., 44.), vec2(136., 36.));
        let tab = if self.pages.completed {
            "Active"
        } else {
            "Completed"
        };
        if ui
            .button("journal-history", switch, tab, ButtonKind::Normal, true)
            .clicked
        {
            self.pages.completed = !self.pages.completed;
            self.pages.start = 0;
            self.picked = None;
        }
        let mut ids: Vec<_> = if self.pages.completed {
            log.done.iter().collect()
        } else {
            log.active.keys().collect()
        };
        ids.retain(|id| book.quest(id).is_some());
        ids.sort_by_key(|id| book.quest(id).unwrap().level);
        let count = (((page.left.height() - 218.) / 46.).floor() as usize).max(1);
        let n = ids.len().div_ceil(count).max(1);
        self.pages.start = self.pages.start.min(n - 1);
        let bottom = page.left.max.y - 90.;
        if n > 1 {
            navigate(
                ui,
                "journal-list",
                pos2(l.x, bottom),
                w,
                &mut self.pages.start,
                n,
            );
        }
        let visible = &ids[self.pages.start * count..];
        if !visible
            .iter()
            .take(count)
            .any(|id| Some(id.as_str()) == self.picked.as_deref())
        {
            self.select_quest(visible.first().map(|id| id.to_string()));
        }
        if ids.is_empty() {
            let text = if self.pages.completed {
                "No quests completed yet."
            } else if log.done.is_empty() && book.quest(crate::field_guide::BADGE_QUEST).is_some() {
                "Looking for work? Find Rissa Brass at the market scales in Cinderwick. Select “One Badge, Two Owners” from her quests, then choose “Take it”."
            } else {
                "Ask about work in town. Merchants and keepers also have a Talk button."
            };
            ui.ink_text(page, l + vec2(0., 100.), w, text, "ink_note", 0.2);
        }
        for (i, id) in visible.iter().take(count).enumerate() {
            let q = book.quest(id).unwrap();
            let ready = log.active.get(*id).is_some_and(|a| a.ready(q));
            let text = format!(
                "{:2}   {}{}",
                q.level,
                if ready { "Ready · " } else { "" },
                q.title
            );
            let at = l + vec2(0., 98. + 46. * i as f32);
            let style = if self.picked.as_deref() == Some(id.as_str()) {
                "ink_label"
            } else {
                "ink_note"
            };
            ui.ink_label(page, at, Align2::LEFT_TOP, &text, style, 0.12, 0.);
            ui.ink_rule(page, at + vec2(0., 34.), at + vec2(w, 34.), 0.15);
            if ui
                .hit_rect(
                    ("journal-row", id.as_str()),
                    Rect::from_min_size(at, vec2(w, 40.)),
                )
                .clicked
            {
                self.select_quest(Some(id.to_string()));
            }
        }
        if let Some(q) = self.picked.as_deref().and_then(|id| book.quest(id)) {
            self.detail(ui, page, book, log, q, out);
        }
    }

    fn select_quest(&mut self, id: Option<String>) {
        self.picked = id;
        self.pages.detail = 0;
        self.pages.confirm = None;
    }

    fn detail(
        &mut self,
        ui: &SkinUi,
        page: &Book,
        book: &QuestBook,
        log: &QuestLog,
        q: &QuestDef,
        out: &mut Vec<Intent>,
    ) {
        let r = page.right.min + vec2(56., 44.);
        let w = page.right.width() - 112.;
        ui.ink_label(page, r, Align2::LEFT_TOP, &q.title, "ink_label", 0.15, 0.);
        if let Some(g) = book.person(&q.giver) {
            let by = format!(
                "Lv {}   ·   {}, {}",
                q.level,
                g.name,
                self.place_name(&g.town)
            );
            ui.ink_text(page, r + vec2(0., 40.), w, &by, "ink_note", 0.2);
        }
        let active = log.active.get(&q.id).filter(|_| !self.pages.completed);
        let step = active.map_or(q.steps.len(), |a| a.step);
        let mut leaves = vec![
            (
                "Journal",
                active
                    .and_then(|_| book.journal_line(log, &q.id))
                    .unwrap_or_else(|| q.completion(log).to_owned()),
            ),
            ("Reward", self.reward_text(book, log, q)),
            ("Offered", q.offer.clone()),
        ];
        if let Some(active) = active {
            if !q.objectives.is_empty() {
                leaves.insert(1, ("Objectives", active.objective_lines(q).join("\n")));
            }
        }
        for s in q.steps.iter().take(step) {
            leaves.push(("Completed", s.text.clone()));
        }
        let bottom = page.right.max.y - 90.;
        self.pages.detail = self.pages.detail.min(leaves.len() - 1);
        navigate(
            ui,
            "journal-detail",
            pos2(r.x, bottom - 58.),
            w,
            &mut self.pages.detail,
            leaves.len(),
        );
        let (heading, body) = &leaves[self.pages.detail];
        let h = if self.pages.detail == 0 {
            ui.ink_text(page, r + vec2(0., 94.), w, &q.summary, "ink_body", 0.25)
                .0
                + 12.
        } else {
            0.
        };
        ui.ink_label(
            page,
            r + vec2(0., 94. + h),
            Align2::LEFT_TOP,
            heading,
            "ink_label",
            0.3,
            0.,
        );
        ui.ink_text(
            page,
            r + vec2(0., 130. + h),
            w,
            &body.replace(['[', ']'], ""),
            "ink_note",
            0.32,
        );
        if self.pages.completed {
            return;
        }
        let confirming = self.pages.confirm.as_ref() == Some(&q.id);
        let tracked = self.pages.tracked.as_ref() == Some(&q.id);
        let left = Rect::from_min_size(pos2(r.x, bottom), vec2(w * 0.42, 40.));
        let right = Rect::from_min_size(pos2(r.x + w * 0.46, bottom), vec2(w * 0.54, 40.));
        if ui
            .button(
                "track",
                left,
                if confirming {
                    "Cancel"
                } else if tracked {
                    "Untrack"
                } else {
                    "Track"
                },
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            if confirming {
                self.pages.confirm = None;
            } else {
                self.pages.toggle_tracking(&q.id);
            }
        }
        if ui
            .button(
                ("abandon", &q.id, confirming),
                right,
                if confirming {
                    "Confirm abandon"
                } else {
                    "Give up"
                },
                ButtonKind::Danger,
                page.age > 0.4,
            )
            .clicked
        {
            if confirming {
                out.push(Intent::AbandonQuest(q.id.clone()));
                self.pages.confirm = None;
            } else {
                self.pages.confirm = Some(q.id.clone());
            }
        }
    }
}

pub(super) fn navigate(ui: &SkinUi, key: &str, at: Pos2, w: f32, index: &mut usize, total: usize) {
    for (forward, x, label, enabled) in [
        (false, 0., "Previous", *index > 0),
        (true, w - 116., "Next", *index + 1 < total),
    ] {
        if ui
            .button(
                (key, forward),
                Rect::from_min_size(at + vec2(x, 0.), vec2(116., 36.)),
                label,
                ButtonKind::Normal,
                enabled,
            )
            .clicked
        {
            if forward {
                *index += 1;
            } else {
                *index -= 1;
            }
        }
    }
    ui.label(
        at + vec2(w / 2., 18.),
        Align2::CENTER_CENTER,
        &format!("{} / {}", *index + 1, total),
        "ink_note",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::inventory::Owner;
    use solvane_rules::items::ItemStat;
    use solvane_rules::LootSource;

    #[test]
    fn hand_in_previews_follow_the_real_offer_and_compare_live_gear() {
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(data.join("world/veridia/quests.json"), &rules).unwrap();
        let quest = book.quest("one_badge_two_owners").unwrap();
        let owner = Owner {
            class: "warrior".into(),
            level: 1,
        };
        let inv = Inventory::new_character(&rules, owner, 0, 11).unwrap();
        let offer = LootSource::Quest {
            class: &inv.owner.class,
            quest,
        };
        let items = rules.loot(&offer, 0).unwrap().items;
        let cards = reward_cards(&rules, &inv, quest).unwrap();
        assert_eq!(cards.len(), items.len());
        for (card, item) in cards.iter().zip(&items) {
            assert_eq!(card.name, item.name);
            assert_eq!(card.upgrade, inv.is_upgrade(&rules, item));
        }
        let weapon = inv.worn()[0].item;
        assert!(cards[0]
            .lines
            .iter()
            .any(|(l, _)| l == &format!("Replacing {}", weapon.name)));
        assert!(cards[1]
            .lines
            .iter()
            .any(|(l, _)| l.ends_with("slot empty")));

        // The same offer must reflect changed equipment, including lost effects.
        let mut old = items[0].clone();
        *old.stats.entry(ItemStat::Str).or_default() += 12.;
        old.magic = !items[0].magic;
        old.aspect = Some("tide_flash".into());
        let lost = rules.item_aspect(&old).unwrap();
        let mut changed = Inventory::new(&rules, inv.owner.clone(), 0);
        changed.wear_new(&rules, vec![old]);
        let updated = reward_cards(&rules, &changed, quest).unwrap();
        let lines = &updated[0].lines;
        assert!(lines.contains(&("-12 Strength".into(), "bad")));
        assert!(lines.contains(&(format!("Lose {}", lost.name), "bad")));
        let silver = if items[0].magic { "Gain" } else { "Lose" };
        assert!(lines
            .iter()
            .any(|(l, _)| l == &format!("{silver} silvered attacks")));
    }
}
