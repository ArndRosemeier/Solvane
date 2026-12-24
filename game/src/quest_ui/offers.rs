//! One live list per speaker. Topic names stay inside the conversation
//! protocol, including for a witness or a choice that needs a second visit.
use super::*;
use engine::ui_skin::Book;
use solvane_rules::quests::{Access, Person, QuestDef, StepKind};

const ROWS: usize = 7;
/// Locked jobs are listed up to this many levels above the player.
const AHEAD: u32 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
enum State<'a> {
    Continue(usize, Option<&'a str>),
    Offer(&'a str),
    Active,
    Locked(String),
}

pub(super) struct Row<'a> {
    quest: &'a QuestDef,
    state: State<'a>,
}

impl Row<'_> {
    fn action(&self, person: &str) -> Option<Intent> {
        let topic = match self.state {
            State::Continue(step, _) => self
                .quest
                .steps
                .get(step)
                .map(|_| self.quest.step_subject(step)),
            State::Offer(k) => Some(k.to_owned()),
            _ => return None,
        };
        Some(Intent::converse(person, topic))
    }

    fn caption(&self) -> &str {
        match &self.state {
            State::Continue(..) => "Continue",
            State::Offer(_) if self.quest.requires.choice.is_some() => "Available · choose one",
            State::Offer(_) if self.quest.daily => "Available · daily",
            State::Offer(_) => "Available",
            State::Active => "In journal",
            State::Locked(reason) => reason,
        }
    }

    fn order(&self) -> (u8, u32) {
        let rank = match self.state {
            State::Continue(..) => 0,
            State::Offer(_) => 1,
            State::Active => 2,
            State::Locked(_) => 3,
        };
        (rank, self.quest.level)
    }
}

// can_take owns eligibility. Only explain a refusal here, without changing
// the required level to match the recommended level printed on the quest.
fn prerequisite(book: &QuestBook, log: &QuestLog, q: &QuestDef, access: Access<'_>) -> String {
    let r = &q.requires;
    if let Some(class) = r.class.as_ref().filter(|c| *c != access.class) {
        return format!("Requires {class}");
    }
    if let Some(race) = r.race.as_ref().filter(|r| *r != access.race) {
        return format!("Requires {race}");
    }
    if let Some(first) = r
        .done
        .iter()
        .find(|id| !log.done.contains(*id))
        .and_then(|id| book.quest(id))
    {
        return format!("First complete {}", first.title);
    }
    if let Some(group) = &r.after_choice {
        let choices = book
            .file
            .quests
            .iter()
            .filter(|q| q.requires.choice.as_ref() == Some(group));
        if let Some(first) = choices.clone().find(|q| log.active.contains_key(&q.id)) {
            return format!("First complete {}", first.title);
        }
        if let Some(first) = choices.filter_map(|q| book.person(&q.giver)).next() {
            return format!("First finish a choice offered by {}", first.name);
        }
    }
    if let Some(gate) = &r.standing {
        return standing_reason(gate);
    }
    QuestRefusal::NotYet.message()
}

fn standing_reason(gate: &solvane_rules::quests::StandingGate) -> String {
    let faction = gate.faction.replace('_', " ");
    match (&gate.tier, &gate.under) {
        (Some(tier), _) => format!("Requires {tier} with the {faction}"),
        (None, Some(_)) => format!("Not for friends of the {faction}"),
        (None, None) => QuestRefusal::NotYet.message(),
    }
}

pub(super) fn rows<'a>(
    book: &'a QuestBook,
    log: &QuestLog,
    access: Access<'_>,
    person: &'a Person,
) -> Vec<Row<'a>> {
    let mut list = Vec::new();
    for q in &book.file.quests {
        if let Some(active) = log.active.get(&q.id) {
            let step = q.steps.get(active.step);
            let witness = step.and_then(|s| s.witness(&person.id, access.class));
            let state = if let Some(w) = witness {
                State::Continue(active.step, Some(w.keyword.as_str()))
            } else if book.current_contact(log, &q.id) == Some(&person.id) {
                State::Continue(
                    active.step,
                    step.filter(|s| s.kind == StepKind::Talk)
                        .and_then(|s| s.keyword.as_deref()),
                )
            } else if q.giver == person.id {
                State::Active
            } else {
                continue;
            };
            list.push(Row { quest: q, state });
        } else if q.giver == person.id {
            let state = match book.can_take(log, &q.id, access) {
                Ok(()) => {
                    let Some((topic, _)) = person
                        .topics
                        .iter()
                        .find(|(_, t)| t.offer.as_ref() == Some(&q.id))
                    else {
                        continue;
                    };
                    State::Offer(topic)
                }
                Err(QuestRefusal::Done | QuestRefusal::Chosen(_)) => continue,
                Err(QuestRefusal::NotYet) => State::Locked(prerequisite(book, log, q, access)),
                Err(why) => State::Locked(why.message()),
            };
            list.push(Row { quest: q, state });
        }
    }
    // Preserve authored order among peers (Rissa's badge before the dive).
    list.sort_by_key(Row::order);
    list
}

/// The jobs worth reading at `level`, and how many wait further on: a
/// newcomer's first list shows what they can take and what comes next.
pub(super) fn near_level(mut list: Vec<Row<'_>>, level: u32) -> (Vec<Row<'_>>, usize) {
    let all = list.len();
    list.retain(|r| !matches!(r.state, State::Locked(_)) || r.quest.level <= level + AHEAD);
    let later = all - list.len();
    (list, later)
}

/// A conversation may still link to lore, directions and Tivik's books.
/// Keep the speaker's words, but don't offer a second, unlabelled way to
/// start a job or commit to a quest step.
pub(super) fn dialogue(text: &str, person: &Person, rows: &[Row<'_>]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, tail)) = rest.split_once('[') {
        let Some((word, after)) = tail.split_once(']') else {
            break;
        };
        out.push_str(before);
        let key = word.trim().to_lowercase();
        if person.topics.get(&key).is_some_and(|t| t.offer.is_some())
            || rows
                .iter()
                .any(|r| matches!(r.state, State::Continue(_, Some(k)) if k == key))
        {
            out.push_str(word);
        } else {
            out.push('[');
            out.push_str(word);
            out.push(']');
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

impl QuestUi {
    /// The verify run follows the same list and chooses its first open job.
    pub(crate) fn first_offer(&self, host: &Host, who: PlayerId) -> Option<Intent> {
        let book = host.quests()?;
        let person = book.person(self.talking_to()?)?;
        let kit = &host.player(who)?.kit;
        rows(
            book,
            &kit.quests,
            kit.quest_access(host.trade_day()),
            person,
        )
        .iter()
        .find(|r| matches!(r.state, State::Offer(_)))?
        .action(&person.id)
    }

    pub(super) fn offer_list(
        &mut self,
        ui: &SkinUi,
        page: &Book,
        t: &Talk,
        list: &[Row<'_>],
        later: usize,
        out: &mut Vec<Intent>,
    ) {
        let at = page.left.min + vec2(48., 38.);
        let w = page.left.width() - 96.;
        let n = list.len().div_ceil(ROWS);
        self.offer_page = self.offer_page.min(n - 1);
        ui.ink_label(page, at, Align2::LEFT_TOP, "Quests", "ink_title", 0., 0.);
        let available = list
            .iter()
            .filter(|r| matches!(r.state, State::Offer(_)))
            .count();
        ui.ink_label(
            page,
            at + vec2(w, 10.),
            Align2::RIGHT_TOP,
            &format!("{available} available"),
            "ink_sub",
            0.,
            0.,
        );
        ui.ink_label(
            page,
            at + vec2(0., 46.),
            Align2::LEFT_TOP,
            "Recommended level",
            "ink_sub",
            0.,
            0.,
        );
        ui.ink_rule(page, at + vec2(0., 78.), at + vec2(w, 78.), 0.);
        for (i, row) in list
            .iter()
            .skip(ROWS * self.offer_page)
            .take(ROWS)
            .enumerate()
        {
            let q = row.quest;
            let pos = at + vec2(0., 79. + i as f32 * 78.);
            let rect = Rect::from_min_size(pos, vec2(w, 78.));
            let selected = t.reply.offer.as_deref() == Some(q.id.as_str());
            let enabled = matches!(row.state, State::Continue(..) | State::Offer(_)) && !selected;
            let hit = ui.hit_rect(("speaker-quest", &t.person, &q.id), rect);
            let focus = selected || (hit.hovered && enabled);
            let level = format!("Lv {}", q.level);
            ui.ink_label(
                page,
                pos + vec2(0., 23.),
                Align2::LEFT_TOP,
                &level,
                if focus { "ink_place" } else { "ink_label" },
                0.,
                0.,
            );
            let title = if ui.text_width(&q.title, "ink_label") <= w - 76. {
                "ink_label"
            } else {
                "ink_minor"
            };
            ui.ink_label(
                page,
                pos + vec2(76., 10.),
                Align2::LEFT_TOP,
                &q.title,
                title,
                0.,
                0.,
            );
            let caption = if selected { "Viewing" } else { row.caption() };
            let style = if enabled || selected {
                "ink_note"
            } else {
                "ink_sub"
            };
            let style = if ui.text_width(caption, style) <= w - 76. {
                style
            } else {
                "ink_small"
            };
            ui.ink_label(
                page,
                pos + vec2(76., 39.),
                Align2::LEFT_TOP,
                caption,
                style,
                0.,
                0.,
            );
            if enabled && matches!(row.state, State::Offer(_)) {
                ui.ink_label(
                    page,
                    pos + vec2(w, 38.),
                    Align2::RIGHT_TOP,
                    "View",
                    "ink_note",
                    0.,
                    0.,
                );
            }
            ui.ink_rule(page, rect.left_bottom(), rect.right_bottom(), 0.);
            if enabled && hit.clicked && page.age >= 0.25 {
                out.extend(row.action(&t.person));
            }
        }
        let last = list.len() - ROWS * (n - 1);
        if later > 0 && self.offer_page == n - 1 && last < ROWS {
            let text = format!("{later} more as you gain levels");
            let pos = at + vec2(76., 79. + last as f32 * 78. + 23.);
            ui.ink_label(page, pos, Align2::LEFT_TOP, &text, "ink_sub", 0., 0.);
        }
        if n > 1 {
            let foot = pos2(at.x, page.left.max.y - 85.);
            pages::navigate(ui, "speaker-quests", foot, w, &mut self.offer_page, n);
        }
    }
}

#[cfg(test)]
mod tests;
