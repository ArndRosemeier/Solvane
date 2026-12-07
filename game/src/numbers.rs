//! Damage and healing numbers that rise from whoever was hit or healed,
//! each with a short name of what did it (Arnd, 2026-12-07; rules in
//! `data/ui.json` → `damage_feedback.numbers`, the look in the skin's
//! `float_*` text styles). No bouncing and no explosions: a number rises
//! once from the head, eases out and fades.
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

/// One number on its way up.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub unit: UnitId,
    /// On the player's own body (drawn beside it, not over a nameplate).
    pub own: bool,
    /// Where it started, in the world: over the name of whoever was hit,
    /// the chest on the player's own body.
    pub from: Vec3,
    /// "104", "+52".
    pub amount: String,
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
    /// is shortened here.
    #[allow(clippy::too_many_arguments)]
    pub fn push(
        &mut self,
        unit: UnitId,
        own: bool,
        head: Vec3,
        amount: f32,
        cause: &str,
        kind: NumberKind,
        crit: bool,
    ) {
        let n = amount.round() as i64;
        if !self.on || n < 1 || !head.is_finite() {
            return;
        }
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
            amount: match kind {
                NumberKind::Heal => format!("+{n}"),
                _ => n.to_string(),
            },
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
            "Sun-Lance Smite",
            NumberKind::Dealt,
            true,
        );
        n.push(7, false, head, 43.0, "Attack", NumberKind::Dealt, false);
        n.push(7, false, head, 12.0, "Burning", NumberKind::Dealt, false);
        n.push(
            3,
            false,
            head,
            52.0,
            "Hearth-Light Mend",
            NumberKind::Heal,
            false,
        );
        n.push(3, false, head, 0.2, "Graze", NumberKind::Taken, false);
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
        n.push(7, false, head, 20.0, "Attack", NumberKind::Dealt, false);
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
        n.push(1, true, head, 14.0, "Attack", NumberKind::Taken, false);
        n.push(
            1,
            true,
            head,
            25.0,
            "Hamstring Bite",
            NumberKind::Taken,
            true,
        );
        n.push(
            1,
            true,
            head,
            60.0,
            "Hearth-Light Mend",
            NumberKind::Heal,
            false,
        );
        n.push(1, true, head, 8.0, "Renewal", NumberKind::Heal, false);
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
            "Attack",
            NumberKind::Dealt,
            false,
        );
        assert_eq!(n.now().next().unwrap().number.cause, "");
    }
}
