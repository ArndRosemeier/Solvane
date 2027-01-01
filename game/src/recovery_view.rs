//! The recovery gauges beside the player's portrait: how fast health and
//! the main pool come back right now, and a tooltip that says why.
//!
//! The rates come from `Fight::recovery_rates` (the rules), so the gauge
//! shows exactly what the fight does: the slow-when-low curve, sitting,
//! combat, difficulty, songs and heals over time, and song upkeep.

use solvane_base::words::{capital, spaced};
use solvane_rules::data::Resource;
use solvane_rules::fight::{Fight, Gauge, RecoverySource, Unit};
use solvane_rules::UnitId;

/// The holder of a boost status in a source passed to the namer: the
/// player.
pub const SELF: UnitId = usize::MAX;

/// Chevrons in each stack: three cover up to three times normal.
pub const CHEVRONS: usize = 3;

/// Both gauges as the HUD draws them.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RecoveryView {
    pub hp: Option<GaugeView>,
    pub pool: Option<GaugeView>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GaugeView {
    /// Chevrons lit, 0..CHEVRONS: all at the best rate there is now (the
    /// pool full, these buffs, sitting and fight); -1 drains.
    pub level: f32,
    /// Points per second now.
    pub per_second: f32,
    /// The rate against normal (standing, rested, unbuffed, full).
    pub normal: f32,
    /// Full and nothing draining: the stack dims.
    pub idle: bool,
    /// Sitting speeds it up.
    pub boosted: bool,
    pub title: String,
    /// Tooltip lines with their text style.
    pub lines: Vec<(String, &'static str)>,
}

/// The gauges for `unit` (the player): health always, the main pool when it
/// is one that refills by itself (mana, endurance; not rage that builds).
pub fn recovery(f: &Fight<'_>, unit: UnitId) -> RecoveryView {
    let u = f.unit(unit);
    if !u.alive() {
        return RecoveryView::default();
    }
    let rates = f.recovery_rates(unit);
    let refills = u.sheet().pools.first().is_some_and(|p| p.starts_full);
    let name = |src: &RecoverySource| source_name(f, unit, src);
    RecoveryView {
        hp: Some(gauge_view(&rates.hp, &name)),
        pool: rates
            .pool
            .as_ref()
            .filter(|_| refills)
            .map(|g| gauge_view(g, &name)),
    }
}

/// Who and what a part of the rate is, in words ("Hymn of Restoration
/// from Brannoc").
fn source_name(f: &Fight<'_>, me: UnitId, src: &RecoverySource) -> String {
    let named = |holder: UnitId, status: &str| {
        let holder = if holder == SELF { me } else { holder };
        let what = status_name(f.unit(holder), status);
        if holder == me {
            what
        } else {
            format!("{what} from {}", f.unit(holder).sheet().name)
        }
    };
    match src {
        RecoverySource::Pets { major, minor } => format!("Upkeep ({major} major, {minor} minor)"),
        RecoverySource::Natural => "Natural recovery".into(),
        RecoverySource::Decay => "Fades out of a fight".into(),
        RecoverySource::Upkeep(s) => format!("Upkeep of {}", status_name(f.unit(me), s)),
        RecoverySource::Status(s, from) => named(*from, s),
        RecoverySource::Pulse(s, from) => named(*from, s),
        RecoverySource::Steady => "Worn gear and buffs".into(),
    }
}

/// The ability that puts status `id` on, by its name, else the id in words.
fn status_name(holder: &Unit, id: &str) -> String {
    holder
        .sheet()
        .abilities
        .iter()
        .find(|a| a.id == id || a.effects.statuses.iter().any(|s| s.id == id))
        .map(|a| a.name.clone())
        .unwrap_or_else(|| capital(&spaced(id)))
}

fn pool_word(r: Resource) -> String {
    match r {
        Resource::Hp => "Health".into(),
        other => format!("{other:?}"),
    }
}

pub fn pet_preview(f: &Fight<'_>, owner: UnitId, ability: &str) -> Option<(String, &'static str)> {
    let a = f.unit(owner).ability(ability)?;
    let (b, spent, net) = f.pet_forecast(owner, a)?;
    let cost = if spent > 0. { format!("{spent:.0} {:?} now. ", b.resource) } else { String::new() };
    let text = format!("{cost}After casting, {} major and {} minor. Upkeep {} {:?}. Net {}.",
        b.major, b.minor, rate(-b.per_second), b.resource, rate(net));
    Some((text, if net < 0. { "bad" } else { "good" }))
}

pub(crate) fn rate(v: f32) -> String {
    if v == 0. { return "0/s".into(); }
    let sign = if v < 0.0 { "\u{2212}" } else { "+" };
    let a = v.abs();
    if a < 0.05 {
        format!("{sign}<0.05/s")
    } else if a >= 10.0 {
        format!("{sign}{a:.0}/s")
    } else {
        format!("{sign}{a:.1}/s")
    }
}

fn duration(s: f32) -> String {
    let s = s.round() as u32;
    match s {
        0..=59 => format!("{s} s"),
        60..=3599 if s % 60 == 0 => format!("{} min", s / 60),
        60..=3599 => format!("{} min {} s", s / 60, s % 60),
        _ => format!("{} h {} min", s / 3600, s % 3600 / 60),
    }
}

/// The view of one gauge; `name` puts a part's source in words.
pub fn gauge_view(g: &Gauge, name: &dyn Fn(&RecoverySource) -> String) -> GaugeView {
    let what = pool_word(g.resource);
    let full = g.current >= g.max - 1e-3;
    // All chevrons lit at the best rate there is now (the pool full, the
    // same buffs, sitting and fight): only a low pool dims them. A drain
    // turns the bottom one down.
    let best = g.of_peak();
    let level = if g.per_second < 0.0 {
        -1.0
    } else if full {
        CHEVRONS as f32
    } else {
        CHEVRONS as f32 * best
    };
    let normal = g.ratio();
    let mut lines: Vec<(String, &'static str)> = Vec::new();
    let pct = |x: f32| format!("{:.0} %", (x * 100.0).round());
    let faster = pct(g.sit_mult - 1.0);
    let speed = if full && g.per_second >= 0.0 {
        format!("{what} is full.")
    } else if g.per_second < 0.0 {
        format!("Draining: {}.", rate(g.per_second),)
    } else if g.per_second == 0.0 {
        "Not recovering.".to_string()
    } else {
        format!(
            "{}: {} of the best it can do now (with {} full).",
            rate(g.per_second),
            pct(best),
            what.to_lowercase()
        )
    };
    let tone = if g.per_second < 0.0 || (!full && best < 0.5) {
        "bad"
    } else if best > 0.95 {
        "good"
    } else {
        "text_body"
    };
    lines.push((speed, tone));
    if g.per_second > 0.0 && g.normal > 0.0 {
        lines.push((
            format!(
                "At full that is {} of normal (standing, unbuffed).",
                pct(g.peak / g.normal)
            ),
            if g.peak > g.normal * 1.05 {
                "good"
            } else {
                "quiet"
            },
        ));
    }

    // Why: the state first, then every part with its number.
    if g.in_combat {
        lines.push((
            "In a fight: only combat recovery, far slower than at rest.".into(),
            "quiet",
        ));
    } else if g.sitting {
        lines.push((format!("Sitting: recovery {faster} faster."), "good"));
    } else if !full {
        lines.push((format!("Sit to recover {faster} faster."), "quiet"));
    }
    if g.curve < 0.98 && !full {
        lines.push((
            format!(
                "{what} at {}: it comes back at {} of its full speed. The fuller it is, the faster it refills.",
                pct(g.current / g.max.max(1e-6)),
                pct(g.curve)
            ),
            if g.curve < 0.5 { "bad" } else { "quiet" },
        ));
    }
    for p in &g.parts {
        let tone = if p.per_second < 0.0 {
            "bad"
        } else {
            "text_body"
        };
        lines.push((format!("{}  {}", name(&p.source), rate(p.per_second)), tone));
    }
    for b in &g.boosts {
        let n = name(&RecoverySource::Status(b.clone(), SELF));
        lines.push((format!("Boosted by {n}"), "good"));
    }
    if let Some(seconds) = g.seconds_to_empty.filter(|_| {
        g.parts.iter().any(|p| matches!(p.source, RecoverySource::Pets { .. }))
    }) {
        lines.push((format!("At this rate you lose control in about {}. Newest pet goes first.", duration(seconds)), "bad"));
    }
    if !full {
        let end = match g.seconds_to_full {
            Some(s) => format!("Full in {}.", duration(s)),
            None if g.per_second < 0.0 => "It will not fill while this drains it.".into(),
            None => "It will not fill at this rate.".into(),
        };
        lines.push((end, "quiet"));
    }
    GaugeView {
        level,
        per_second: g.per_second,
        normal,
        idle: full && g.per_second >= 0.0,
        boosted: g.sitting,
        title: format!("{what} recovery"),
        lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::fight::RecoveryPart;

    fn gauge(current: f32, per_second: f32) -> Gauge {
        Gauge {
            resource: Resource::Mana,
            current,
            max: 100.0,
            per_second,
            normal: 2.0,
            peak: 2.0,
            curve: 0.2,
            in_combat: false,
            sitting: false,
            sit_mult: 1.5,
            boosts: vec![],
            parts: vec![RecoveryPart {
                source: RecoverySource::Natural,
                per_second,
            }],
            seconds_to_empty: None,
            seconds_to_full: Some(95.0),
        }
    }

    #[test]
    fn a_full_but_draining_pool_warns_about_pet_loss() {
        let mut g = gauge(100., -0.5);
        g.current = g.max;
        g.seconds_to_empty = Some(25.);
        g.parts[0].source = RecoverySource::Pets { major: 1, minor: 2 };
        let view = gauge_view(&g, &|_| "Followers".into());
        assert!(!view.idle);
        assert!(view.lines.iter().any(|(s, tone)| s.contains("Newest pet") && *tone == "bad"));
        assert_eq!(rate(0.), "0/s");
        assert_eq!(rate(2.5), "+2.5/s");
        assert!(rate(-0.02).contains("0.05"));
    }

    #[test]
    fn low_mana_explains_the_curve_and_the_time_to_full() {
        let v = gauge_view(&gauge(30.0, 0.4), &|_| "Natural recovery".into());
        // A fifth of the best rate: a fifth of the stack.
        assert!((v.level - 0.2 * CHEVRONS as f32).abs() < 1e-5);
        assert!(!v.idle);
        let text: Vec<&str> = v.lines.iter().map(|l| l.0.as_str()).collect();
        assert!(text[0].starts_with("+0.4/s: 20 % of the best"), "{text:?}");
        assert!(text.iter().any(|t| t.contains("Mana at 30 %")), "{text:?}");
        assert!(text.iter().any(|t| t.starts_with("Sit to")));
        assert_eq!(*text.last().unwrap(), "Full in 1 min 35 s.");
    }

    #[test]
    fn a_full_pool_dims_and_a_drain_says_so() {
        let full = gauge_view(&gauge(100.0, 2.0), &|_| String::new());
        assert!(full.idle);
        assert_eq!(full.level, CHEVRONS as f32);
        assert_eq!(full.lines[0].0, "Mana is full.");
        let mut g = gauge(50.0, -1.5);
        g.seconds_to_full = None;
        let drain = gauge_view(&g, &|_| String::new());
        assert!(drain.level == -1.0 && !drain.idle);
        assert!(drain.lines[0].0.starts_with("Draining"));
        assert_eq!(
            drain.lines.last().unwrap().0,
            "It will not fill while this drains it."
        );
    }
}
