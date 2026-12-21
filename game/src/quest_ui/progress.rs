//! Counted objectives have two lines below the target, independent of the
//! journal, its folded list, the currently pinned job and onboarding tips.
use super::*;
use solvane_rules::quests::StepKind;

pub(super) struct Notice {
    pub quest: String,
    title: String,
    pub detail: String,
    have: u32,
    need: u32,
    remaining: f32,
}

impl Notice {
    pub fn full(&self) -> bool {
        self.have >= self.need
    }

    pub fn line(&self) -> String {
        format!(
            "{} · {} {}/{}",
            self.title, self.detail, self.have, self.need
        )
    }
}

impl QuestUi {
    pub(super) fn next_instruction(&self, book: &QuestBook, quest: &str, step: usize) -> String {
        if let Some(q) = book.quest(quest) {
            if step >= q.steps.len() {
                if let Some(person) = book.person(book.turn_in_of(q)) {
                    return format!("Return to {}", person.name);
                }
                return "Ready to turn in".into();
            }
        }
        "New directions in your journal".into()
    }

    pub(super) fn show_count(
        &mut self,
        book: &QuestBook,
        quest: &str,
        step: usize,
        have: u32,
        need: u32,
    ) -> String {
        let q = book.quest(quest);
        // Parallel objectives use the current step index too. Only label
        // the creature when the event identifies one unambiguous target.
        let target = q
            .filter(|q| q.objectives.is_empty())
            .and_then(|q| q.steps.get(step))
            .filter(|s| s.kind == StepKind::Kill && s.targets.len() == 1)
            .and_then(|s| self.rules.creature(&s.targets[0]).ok());
        let n = Notice {
            quest: quest.into(),
            title: q.map_or(quest, |q| &q.title).into(),
            detail: target.map_or("Quest progress", |c| &c.name).into(),
            have,
            need,
            remaining: 6.,
        };
        let line = n.line();
        self.progress.retain(|old| old.quest != quest);
        self.progress.push(n);
        line
    }

    /// The clock only runs while the HUD can show the notice. A second
    /// kill replaces the first count, even if a loot window was in front.
    pub(super) fn draw_count(&mut self, ui: &SkinUi, dt: f32) {
        let Some(n) = self.progress.last_mut() else {
            return;
        };
        let middle = pos2(ui.size().x * 0.5, NOTE_TOP + NOTE_STEP * 0.5);
        let rect = Rect::from_center_size(middle, vec2(390., 62.));
        ui.glass_panel(rect, [12., 4., 12., 4.]);
        let at = rect.min + vec2(20., 16.);
        ui.map_pin(at, MapPin::Quest, 1.);
        let title = tracker::shorten(&n.title, |s| ui.text_width(s, "name") <= 330.);
        ui.label(at + vec2(18., 0.), Align2::LEFT_CENTER, &title, "name");
        let detail = tracker::shorten(&n.detail, |s| ui.text_width(s, "field") <= 270.);
        ui.label(at + vec2(-6., 23.), Align2::LEFT_CENTER, &detail, "field");
        let color = if n.full() { "good" } else { "count" };
        ui.label(
            rect.max - vec2(14., 23.),
            Align2::RIGHT_CENTER,
            &format!("{}/{}", n.have, n.need),
            color,
        );
        let bar = Rect::from_min_size(at + vec2(-6., 36.), vec2(rect.width() - 28., 5.));
        ui.notched_bar(bar, n.have as f32 / n.need as f32, 0);
        n.remaining -= dt.clamp(0., 0.1);
        if n.remaining <= 0. {
            self.progress.pop();
        }
    }
}
