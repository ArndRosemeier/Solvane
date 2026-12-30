//! Where finished quests lead, in the journal, on the HUD's list and at the hand-in: who has
//! the next one, where they are and from which level. The rules find them
//! ([`QuestBook::leads`]); a lead can be tracked like a quest and gives way to it once taken.
use super::*;
use engine::egui::Pos2;
use engine::ui_skin::Book;
use solvane_rules::quests::{post_kind, Access, Lead, Person};

/// What stands before a lead's title, or for its state on the HUD.
pub(super) fn due(lead: &Lead) -> String {
    lead.from_level.map_or("Next".into(), |level| format!("From Lv {level}"))
}

impl QuestUi {
    /// The leads worth a line on the HUD: what somebody else has ready now, and what the
    /// player tracks. (What the same person asks next stands in their own list.)
    pub(super) fn hud_leads<'a>(&self, book: &'a QuestBook, log: &QuestLog, access: Access<'_>) -> Vec<Lead<'a>> {
        let mut leads = book.leads(log, access);
        leads.retain(|l| {
            let elsewhere = l.quest.giver != book.turn_in_of(l.after);
            (l.open() && elsewhere) || self.pages.tracked.as_ref() == Some(&l.quest.id)
        });
        leads
    }

    /// Tracks the quest or lead `id`, as its button in the journal does.
    pub fn track(&mut self, id: &str) {
        self.pages.tracked = Some(id.into());
    }

    /// Whether the HUD's list has anything to show `who`.
    pub fn has_list(&self, book: &QuestBook, host: &Host, who: PlayerId) -> bool {
        host.player(who).is_some_and(|p| {
            let (log, access) = (&p.kit.quests, p.kit.quest_access(host.trade_day()));
            !log.active.is_empty() || !self.hud_leads(book, log, access).is_empty()
        })
    }

    /// "See Darra Coil, Passage Wizard, at the Valenport Way-Spire."
    pub(super) fn see(&self, person: &Person) -> String {
        let title = if person.title.is_empty() { String::new() } else { format!(", {},", person.title) };
        format!("See {}{title} {}.", person.name, self.whereabouts(person))
    }

    fn whereabouts(&self, person: &Person) -> String {
        let town = self.place_name(&person.town);
        if let Some(station) = person.station() {
            return format!("at the {}", self.place_name(station));
        }
        if person.realm().is_some() {
            return "beyond the Veil".into();
        }
        if person.underways().is_some() {
            return format!("in the Underways below {town}");
        }
        if person.camp().or(person.dungeon()).is_some() {
            return format!("at {town}");
        }
        match post_kind(&person.post) {
            Some((post, _)) if post != "pineward" => format!("at the {post} in {town}"),
            _ => format!("in {town}"),
        }
    }

    /// After a hand-in: who has the next job, while it is not this person.
    pub(super) fn next_after(
        &self, ui: &SkinUi, page: &Book, book: &QuestBook, log: &QuestLog, access: Access<'_>, t: &Talk, at: Pos2, w: f32, ink: f32,
    ) -> f32 {
        let mut y = at.y;
        for news in &t.reply.news {
            let News::Completed { quest, .. } = news else { continue };
            for lead in book.leads_after(log, access, quest).iter().filter(|l| l.quest.giver != t.person) {
                let Some(giver) = book.person(&lead.quest.giver) else { continue };
                let when = lead.from_level.map_or(String::new(), |level| format!(" From level {level}."));
                let text = format!("In your journal: {}. {}{when}", lead.quest.title, self.see(giver));
                let (h, _) = ui.ink_text(page, pos2(at.x, y), w, &text, "ink_note", ink);
                y += h + 14.;
            }
        }
        y
    }

    /// The journal's page of a lead.
    pub(super) fn lead_page(&self, ui: &SkinUi, page: &Book, book: &QuestBook, log: &QuestLog, level: u32, lead: &Lead) {
        let r = page.right.min + vec2(56., 44.);
        let w = page.right.width() - 112.;
        let q = lead.quest;
        ui.ink_label(page, r, Align2::LEFT_TOP, &q.title, "ink_label", 0.15, 0.);
        let Some(giver) = book.person(&q.giver) else { return };
        let by = format!("Lv {}   ·   {}, {}", q.level, giver.name, self.place_name(&giver.town));
        ui.ink_text(page, r + vec2(0., 40.), w, &by, "ink_note", 0.2);
        let work = lead.from_level.map_or("There is work for you now.".into(), |from| {
            format!("There is work for you from level {from}. You are level {level}.")
        });
        let mut at = r + vec2(0., 94.);
        for (heading, words) in [
            ("Optional lead", format!("{} {work} You can dismiss this reminder and ask again later.", self.see(giver))),
            ("What led here", format!("{}\n{}", lead.after.title, self.spoken(lead.after.completion(log)))),
        ] {
            ui.ink_label(page, at, Align2::LEFT_TOP, heading, "ink_label", 0.25, 0.);
            let (h, _) = ui.ink_text(page, at + vec2(0., 36.), w, &words, "ink_note", 0.32);
            at.y += h + 58.;
        }
    }

    /// Somebody's words as the journal keeps them: said to this player, without the links.
    pub(super) fn spoken(&self, words: &str) -> String {
        solvane_rules::quests::fill(words, &self.me).replace(['[', ']'], "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn done(ids: &[&str]) -> QuestLog {
        let mut log = QuestLog::default();
        log.done.extend(ids.iter().map(|id| id.to_string()));
        log
    }

    #[test]
    fn a_lead_is_on_the_list_once_open_or_tracked_and_leads_to_its_giver() {
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules).unwrap();
        let mut ui = QuestUi::new(&crate::game_root().join("ui"), rules, Default::default()).unwrap();
        let mut log = done(&["the_drawer_that_hums"]);
        let next = "an_ear_on_the_line";
        let ids = |ui: &QuestUi, log: &QuestLog, level: u32| -> Vec<String> {
            ui.hud_leads(&book, log, level.into()).iter().map(|l| l.quest.id.clone()).collect()
        };
        assert!(!ids(&ui, &log, 5).iter().any(|id| id == next));
        ui.pages.toggle_tracking(next);
        assert!(ids(&ui, &log, 5).iter().any(|id| id == next));
        assert_eq!(ui.map_contact(&book, &log, 5.into()), Some("darra_coil"));
        ui.pages.toggle_tracking(next);
        assert!(ids(&ui, &log, 8).iter().any(|id| id == next));
        // Taken, it is a quest under way like any other.
        book.accept(&mut log, next, 8).unwrap();
        assert!(!ids(&ui, &log, 8).iter().any(|id| id == next));
        assert_eq!(ui.pages.preferred(&log, &[]), Some(next));
    }

    #[test]
    fn a_dismissed_tenant_leaves_the_tracker_and_map_even_when_pinned() {
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules).unwrap();
        let mut ui = QuestUi::new(&crate::game_root().join("ui"), rules, Default::default()).unwrap();
        let mut log = done(&["number_twelve"]);
        let id = "the_upstairs_rats";
        ui.track(id);
        ui.select_quest(Some(id.into()));
        assert_eq!(ui.map_contact(&book, &log, 3.into()), Some("vela_velvet"));
        let news = book.dismiss_lead(&mut log, id, 3.into()).unwrap();
        assert!(ui.hud_leads(&book, &log, 3.into()).iter().all(|l| l.quest.id != id));
        assert_ne!(ui.map_contact(&book, &log, 3.into()), Some("vela_velvet"));
        let event = Event::Quest { who: PlayerId(1), news };
        ui.on_event(&event, PlayerId(2), &book, 1.);
        assert_eq!(ui.pages.tracked.as_deref(), Some(id));
        ui.on_event(&event, PlayerId(1), &book, 1.);
        assert!(ui.pages.tracked.is_none() && ui.picked.is_none());
    }

    #[test]
    fn directions_name_the_post_and_the_town() {
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules).unwrap();
        let names = [("valenport", "Valenport"), ("valenport_way_spire", "Valenport Way-Spire"), ("cinderwick", "Cinderwick")];
        let names = names.map(|(id, name)| (id.to_owned(), name.to_owned())).into();
        let ui = QuestUi::new(&crate::game_root().join("ui"), rules, names).unwrap();
        let see = |id: &str| ui.see(book.person(id).unwrap());
        assert_eq!(see("darra_coil"), "See Darra Coil, Passage Wizard, at the Valenport Way-Spire.");
        assert!(see("boro_rivet").ends_with("at the smithy in Cinderwick."), "{}", see("boro_rivet"));
    }
}
