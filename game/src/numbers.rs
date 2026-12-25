//! Damage and healing numbers that rise from whoever was hit or healed,
//! each with a short name of what did it (Arnd, 2026-12-07; rules in
//! `data/ui.json` → `damage_feedback.numbers`, the look in the skin's
//! `float_*` text styles). No bouncing and no explosions: a number rises
//! once from the head, eases out and fades.
//!
//! A hit the target's resistance took a good share off says so on a line
//! of its own ("40 resisted"), and a spell resisted whole shows a word
//! instead of a number (Arnd, 2026-12-19: a light hit should not look like
//! a bug).
//!
//! This is the list and its motion; [`crate::combat_hud::CombatHud`] draws
//! it with the skin's fonts.

use engine::prelude::Vec3;
use solvane_rules::endgame::FloatingNumbers;
use solvane_rules::UnitId;

/// What a number says about the player's fight (its colour).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberKind {
    /// Damage the player dealt.
    Dealt,
    /// Damage the player took.
    Taken,
    /// Healing.
    Heal,
}

/// What resistance did to a hit, shown under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    None,
    /// The target's resistance took this much off ("40 resisted").
    Resisted(i64),
    /// A weakness or a lowered resistance added this much ("+20 vulnerable").
    Vulnerable(i64),
}

impl Note {
    /// The line under the number, if any.
    pub fn text(self) -> Option<String> {
        match self {
            Note::None => None,
            Note::Resisted(n) => Some(format!("{n} resisted")),
            Note::Vulnerable(n) => Some(format!("+{n} vulnerable")),
        }
    }

    /// The note for a hit of `amount` that resistance took `resisted` off
    /// (negative: added), once that is at least `min_share` of the blow
    /// before it.
    pub fn of(amount: f32, resisted: f32, min_share: f32) -> Note {
        let before = amount + resisted;
        let n = resisted.abs().round() as i64;
        if !resisted.is_finite() || n < 1 || before <= 0.0 {
            return Note::None;
        }
        if resisted.abs() < min_share * before {
            Note::None
        } else if resisted > 0.0 {
            Note::Resisted(n)
        } else {
            Note::Vulnerable(n)
        }
    }
}

/// One number on its way up.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub unit: UnitId,
    /// On the player's own body (drawn beside it, not over a nameplate).
    pub own: bool,
    /// Where it started, in the world: over the name of whoever was hit,
    /// the chest on the player's own body.
    pub from: Vec3,
    /// "104", "+52"; a word when nothing landed ("Resisted").
    pub amount: String,
    /// `amount` is a word, not a number.
    pub word: bool,
    /// What resistance did to it.
    pub note: Note,
    /// "Smite", "Attack"; empty when causes are off.
    pub cause: String,
    pub kind: NumberKind,
    pub crit: bool,
    pub age_s: f32,
    /// Sideways shift in number widths, so numbers landing together stand
    /// beside each other (0, 1, -1, 2, ...). On the player's own body they
    /// keep to the sides: what hurt to the left (-1, -2, ...), what healed
    /// to the right (1, 2, ...). Seen from behind, the player stands in
    /// front of the foe, and the middle belongs to what the foe takes.
    pub lane: i32,
}

/// A number as it shows this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown<'a> {
    pub number: &'a Number,
    /// World place now (risen).
    pub at: Vec3,
    /// 1 solid, 0 gone.
    pub alpha: f32,
}

/// The numbers in the air.
#[derive(Clone, Debug)]
pub struct Numbers {
    pub rules: FloatingNumbers,
    pub on: bool,
    list: Vec<Number>,
    /// How many were ever shown (for checks).
    pub shown: usize,
}

/// Numbers that land on one body within this many seconds share the air:
/// each takes the next lane.
const TOGETHER_S: f32 = 0.45;

impl Numbers {
    pub fn new(rules: &FloatingNumbers, on: bool) -> Self {
        Self {
            rules: rules.clone(),
            on,
            list: vec![],
            shown: 0,
        }
    }

    /// A hit or a heal on `unit`, whose head is at `head` (`own`: it is
    /// the player's own body). `cause` is the full name of what did it; it
    /// is shortened here. `resisted`: what the target's resistance took
    /// off a hit (negative: what a weakness added).
    #[allow(clippy::too_many_arguments)]
    pub fn push(
        &mut self,
        unit: UnitId,
        own: bool,
        head: Vec3,
        amount: f32,
        resisted: f32,
        cause: &str,
        kind: NumberKind,
        crit: bool,
    ) {
        let n = amount.round() as i64;
        if !self.on || n < 1 || !head.is_finite() {
            return;
        }
        let note = match kind {
            NumberKind::Heal => Note::None,
            _ => Note::of(amount, resisted, self.rules.resisted_min_share),
        };
        let amount = match kind {
            NumberKind::Heal => format!("+{n}"),
            _ => n.to_string(),
        };
        self.add(unit, own, head, amount, false, note, cause, kind, crit);
    }

    /// A word in place of a number, for a blow or spell that did nothing
    /// ("Resisted", "Immune").
    pub fn push_word(
        &mut self,
        unit: UnitId,
        own: bool,
        head: Vec3,
        word: &str,
        cause: &str,
        kind: NumberKind,
    ) {
        if !self.on || word.is_empty() || !head.is_finite() {
            return;
        }
        self.add(
            unit,
            own,
            head,
            word.into(),
            true,
            Note::None,
            cause,
            kind,
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        unit: UnitId,
        own: bool,
        head: Vec3,
        amount: String,
        word: bool,
        note: Note,
        cause: &str,
        kind: NumberKind,
        crit: bool,
    ) {
        let max = self.rules.max_on_screen.max(1) as usize;
        while self.list.len() >= max {
            self.list.remove(0);
        }
        // The first free lane among those that landed with it.
        let taken: Vec<i32> = self
            .list
            .iter()
            .filter(|o| o.unit == unit && o.age_s < TOGETHER_S)
            .map(|o| o.lane)
            .collect();
        let lane = (0..)
            .map(|i: i32| match (own, kind) {
                (true, NumberKind::Heal) => i + 1,
                (true, _) => -i - 1,
                _ if i % 2 == 1 => (i + 1) / 2,
                _ => -i / 2,
            })
            .find(|l| !taken.contains(l))
            .unwrap_or(0);
        self.list.push(Number {
            unit,
            own,
            from: head,
            amount,
            word,
            note,
            cause: if self.rules.cause {
                short_cause(cause, self.rules.cause_max_chars as usize)
            } else {
                String::new()
            },
            kind,
            crit,
            age_s: 0.0,
            lane,
        });
        self.shown += 1;
    }

    /// `dt` seconds on: older numbers are gone.
    pub fn tick(&mut self, dt: f32) {
        let life = self.rules.life_s.max(0.1);
        for n in &mut self.list {
            n.age_s += dt.max(0.0);
        }
        self.list.retain(|n| n.age_s < life);
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Where each number is now: it rises fast and eases out, solid for the
    /// first 60 % of its life, then fading.
    pub fn now(&self) -> impl Iterator<Item = Shown<'_>> {
        let (life, rise) = (self.rules.life_s.max(0.1), self.rules.rise_m);
        self.list.iter().map(move |n| {
            let t = (n.age_s / life).clamp(0.0, 1.0);
            let up = rise * (1.0 - (1.0 - t) * (1.0 - t));
            let alpha = if t < 0.6 { 1.0 } else { (1.0 - t) / 0.4 };
            Shown {
                number: n,
                at: n.from + Vec3::Y * up,
                alpha,
            }
        })
    }
}

/// A short name for a cause, at most `max` characters where the words
/// allow: the part before a bracket, a slash or an ampersand ("Bash /
/// Pommel Slam" is "Bash"), then the part before " of " ("Judgment of
/// Vaelor" is "Judgment"), then as many whole words as fit.
pub fn short_cause(name: &str, max: usize) -> String {
    let max = max.max(3);
    let mut s = name.trim();
    for cut in [" (", " / ", " & "] {
        if let Some((head, _)) = s.split_once(cut) {
            if !head.trim().is_empty() {
                s = head.trim();
            }
        }
    }
    let len = |s: &str| s.chars().count();
    if len(s) <= max {
        return s.to_string();
    }
    if let Some((head, _)) = s.split_once(" of ") {
        if !head.is_empty() && len(head) <= max {
            return head.to_string();
        }
    }
    let mut out = String::new();
    for w in s.split_whitespace() {
        let more = if out.is_empty() {
            len(w)
        } else {
            len(&out) + 1 + len(w)
        };
        if more > max {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    if out.is_empty() {
        out = s.chars().take(max).collect();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> FloatingNumbers {
        FloatingNumbers {
            life_s: 1.2,
            rise_m: 1.0,
            max_on_screen: 4,
            cause: true,
            cause_max_chars: 14,
            resisted_min_share: 0.1,
            note: String::new(),
        }
    }

    #[test]
    fn causes_are_shortened_at_their_seams() {
        let s = |n| short_cause(n, 14);
        assert_eq!(s("Smite"), "Smite");
        assert_eq!(s("Sun-Lance Smite"), "Sun-Lance");
        assert_eq!(s("Flash of Dawn"), "Flash of Dawn");
        assert_eq!(s("Bash / Pommel Slam"), "Bash");
        assert_eq!(s("Malo (Hex of Ruin)"), "Malo");
        assert_eq!(s("Gouge & Throat-Cut"), "Gouge");
        assert_eq!(s("Judgment of Vaelor"), "Judgment");
        assert_eq!(s("Tempest of the Shattered Peak"), "Tempest");
        assert_eq!(s("Conjure Armaments & Provisions"), "Conjure");
        assert_eq!(s("Cauterizing Grenade"), "Cauterizing");
        assert_eq!(s("Supercalifragilistic"), "Supercalifragi");
        assert_eq!(s("Attack"), "Attack");
    }

    #[test]
    fn numbers_rise_fade_and_stand_beside_each_other() {
        let mut n = Numbers::new(&rules(), true);
        let head = Vec3::new(1.0, 1.8, 2.0);
        n.push(
            7,
            false,
            head,
            104.4,
            0.0,
            "Sun-Lance Smite",
            NumberKind::Dealt,
            true,
        );
        n.push(
            7,
            false,
            head,
            43.0,
            0.0,
            "Attack",
            NumberKind::Dealt,
            false,
        );
        n.push(
            7,
            false,
            head,
            12.0,
            0.0,
            "Burning",
            NumberKind::Dealt,
            false,
        );
        n.push(
            3,
            false,
            head,
            52.0,
            0.0,
            "Hearth-Light Mend",
            NumberKind::Heal,
            false,
        );
        n.push(3, false, head, 0.2, 0.0, "Graze", NumberKind::Taken, false);
        assert_eq!(n.len(), 4, "less than 1 shows nothing");
        let v: Vec<_> = n.now().map(|s| s.number.clone()).collect();
        assert_eq!(
            v.iter().map(|x| x.amount.as_str()).collect::<Vec<_>>(),
            ["104", "43", "12", "+52"]
        );
        assert_eq!(v[0].cause, "Sun-Lance");
        assert_eq!(v[3].cause, "Hearth-Light");
        // Three on one body at once: three lanes; another body starts at 0.
        assert_eq!(v.iter().map(|x| x.lane).collect::<Vec<_>>(), [0, 1, -1, 0]);

        // Half way: risen most of the way, still solid.
        n.tick(0.6);
        let s = n.now().next().unwrap();
        assert!(s.at.y > head.y + 0.7 && s.at.y < head.y + 1.0, "{}", s.at.y);
        assert_eq!(s.alpha, 1.0);
        // A later hit on the same body takes the middle lane again.
        n.push(
            7,
            false,
            head,
            20.0,
            0.0,
            "Attack",
            NumberKind::Dealt,
            false,
        );
        assert_eq!(n.now().last().unwrap().number.lane, 0);
        assert_eq!(n.len(), 4, "the oldest made room (4 at most)");
        // Near the end: fading; then gone.
        n.tick(0.5);
        assert!(n.now().next().unwrap().alpha < 0.3);
        n.tick(0.2);
        assert_eq!(n.len(), 1, "only the late one is left");
        assert_eq!(n.shown, 5);
    }

    #[test]
    fn on_the_players_own_body_numbers_keep_to_the_sides() {
        let mut n = Numbers::new(&rules(), true);
        let head = Vec3::new(0.0, 1.6, 0.0);
        n.push(1, true, head, 14.0, 0.0, "Attack", NumberKind::Taken, false);
        n.push(
            1,
            true,
            head,
            25.0,
            0.0,
            "Hamstring Bite",
            NumberKind::Taken,
            true,
        );
        n.push(
            1,
            true,
            head,
            60.0,
            0.0,
            "Hearth-Light Mend",
            NumberKind::Heal,
            false,
        );
        n.push(1, true, head, 8.0, 0.0, "Renewal", NumberKind::Heal, false);
        let lanes: Vec<i32> = n.now().map(|s| s.number.lane).collect();
        assert_eq!(lanes, [-1, -2, 1, 2]);
    }

    #[test]
    fn switched_off_shows_nothing() {
        let mut n = Numbers::new(&rules(), false);
        n.push(
            1,
            false,
            Vec3::ZERO,
            50.0,
            0.0,
            "Attack",
            NumberKind::Dealt,
            false,
        );
        assert!(n.is_empty());
        let mut r = rules();
        r.cause = false;
        let mut n = Numbers::new(&r, true);
        n.push(
            1,
            false,
            Vec3::ZERO,
            50.0,
            0.0,
            "Attack",
            NumberKind::Dealt,
            false,
        );
        assert_eq!(n.now().next().unwrap().number.cause, "");
    }

    #[test]
    fn a_hit_says_what_resistance_took_off_once_it_is_a_good_share() {
        let mut n = Numbers::new(&rules(), true);
        let head = Vec3::new(0.0, 1.8, 0.0);
        // 60 landed of 100: 40 resisted shows.
        n.push(
            4,
            false,
            head,
            60.0,
            40.0,
            "Sun-Lance Smite",
            NumberKind::Dealt,
            false,
        );
        // 95 of 100: a twentieth is the usual run of things, no line.
        n.push(
            4,
            false,
            head,
            95.0,
            5.0,
            "Attack",
            NumberKind::Dealt,
            false,
        );
        // A weakness added 25 to 100.
        n.push(
            4,
            false,
            head,
            125.0,
            -25.0,
            "Smite",
            NumberKind::Dealt,
            true,
        );
        // Heals have no resistance.
        n.push(1, true, head, 50.0, 30.0, "Mend", NumberKind::Heal, false);
        let notes: Vec<_> = n.now().map(|s| s.number.note.text()).collect();
        assert_eq!(
            notes,
            [
                Some("40 resisted".into()),
                None,
                Some("+25 vulnerable".into()),
                None
            ]
        );
        // A spell resisted whole: a word, with what it was.
        n.push_word(4, false, head, "Resisted", "Mesmerize", NumberKind::Dealt);
        let w = n.now().last().unwrap().number;
        assert!(w.word && w.amount == "Resisted" && w.cause == "Mesmerize");
        assert_eq!(n.shown, 5);
        let mut off = Numbers::new(&rules(), false);
        off.push_word(4, false, head, "Immune", "Mesmerize", NumberKind::Dealt);
        assert!(off.is_empty());
    }
}
