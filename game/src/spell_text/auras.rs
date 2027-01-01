//! What a buff or debuff does to whoever has it, now: the lines of its tooltip on the HUD.

use super::*;
use solvane_rules::fight::{Aura, Fight, TickKind, UnitId};

/// What status `id` on `holder` does right now, one line each, with the numbers it really has
/// (stacks, the giver's power, the holder's defence, what a shield has left). `mine`: the
/// holder is who reads it, so it also says which of their abilities it helps.
/// Empty when it is not on them.
pub fn aura_lines(rules: &Rules, fight: &Fight<'_>, holder: UnitId, id: &str, mine: bool) -> Vec<String> {
    let Some(a) = fight.aura(holder, id) else { return vec![] };
    let sheet = fight.unit(holder).sheet();
    // What it sets off, its holder does: with the holder's numbers.
    let cx = Ctx { rules, caster: Some(sheet), names: names(rules), cost_level: sheet.level, brief: true };
    let mut out = vec![];
    cx.held(&a, &mut out);
    if mine {
        out.extend(sheet.abilities.iter().filter_map(|ab| helped(ab, a.def)));
    }
    if out.is_empty() || a.def.pastime.is_some() {
        // What the fight does not count (another people's face, a costume): its ability says it.
        let giver = fight.unit(a.source).sheet().abilities.iter()
            .find(|ab| ab.effects.statuses.iter().any(|s| s.id == id));
        out.splice(0..0, giver.map(|ab| ab.description.clone()).filter(|d| !d.is_empty()));
    }
    out
}

pub(super) fn is(s: &StatusDef, tag: &str) -> bool {
    s.id == tag || s.tags.iter().any(|t| t == tag)
}

/// `c` holds only while its user has `s`.
fn asks_for(c: &Condition, s: &StatusDef) -> bool {
    match c {
        Condition::SelfHas { tag } => is(s, tag),
        Condition::All { of } => of.iter().any(|c| asks_for(c, s)),
        Condition::Any { of } => of.iter().any(|c| asks_for(c, s)),
        _ => false,
    }
}

/// What having `s` does for the holder's own ability `ab`.
fn helped(ab: &Ability, s: &StatusDef) -> Option<String> {
    if ab.requires.iter().any(|c| asks_for(c, s)) {
        return Some(format!("Lets you use {}", ab.name));
    }
    let b = ab.effects.damage.as_ref()?.bonus.iter().find(|b| asks_for(&b.when, s))?;
    let more = (b.mult > 1.0).then(|| format!("deals {} more damage", pct(b.mult - 1.0)));
    let crit = b.crit.then(|| "always hits critically".to_string());
    let what: Vec<String> = more.into_iter().chain(crit).collect();
    (!what.is_empty()).then(|| format!("{} {}", ab.name, what.join(" and ")))
}

/// A number of points: whole, with a decimal where it is small.
fn points(v: f32) -> String {
    if v.abs() < 10.0 { num((v * 10.0).round() / 10.0) } else { num(v.round()) }
}

fn held_by(c: Cc) -> &'static str {
    match c {
        Cc::Stun => "Stunned: cannot act or move",
        Cc::Root => "Rooted: cannot move, can still act",
        Cc::Mez => "Mesmerized: cannot act or move until hurt",
        Cc::Fear => "Afraid: runs away and does not act",
        Cc::Silence => "Silenced: cannot cast spells",
        Cc::Charm => "Charmed: fights for its charmer",
        Cc::Turn => "Turned: fights the nearest of its friends",
    }
}

impl Ctx<'_> {
    fn held(&self, a: &Aura<'_>, out: &mut Vec<String>) {
        let s = a.def;
        if let Some(c) = s.cc {
            out.push(held_by(c).into());
            if s.break_chance_on_hit > 0.0 {
                out.push(format!("Each hit has a {} chance to break it", pct(s.break_chance_on_hit)));
            }
        }
        if let Some(t) = &a.tick {
            let every = secs(t.every_s);
            let left = t.to_come.map_or(String::new(), |n| format!(", {} still to come", points(t.amount * n as f32)));
            out.push(match t.kind {
                TickKind::Damage(d) => format!("{} {} damage every {every}{left}", points(t.amount), damage_name(d)),
                TickKind::Heal => format!("Heals {} every {every}{left}", points(t.amount)),
                TickKind::Pool(r) => {
                    let verb = if t.amount < 0.0 { "Drains" } else { "Restores" };
                    format!("{verb} {} {} every {every}", points(t.amount.abs()), resource_name(r))
                }
            });
        }
        if a.absorb_left > 0.0 {
            out.push(format!("Absorbs the next {} damage", a.absorb_left.ceil()));
        }
        for m in &s.mods {
            let (name, flat) = self.stat_name(m.stat);
            let v = (m.value + m.per_level * (a.source_level.max(1) - 1) as f32) * a.stacks as f32;
            // A tooltip needs no hundredths of a percent.
            let v = if flat || v.abs() < 0.1 { v } else { (v * 100.0).round() / 100.0 };
            out.push(format!("{} {}", capital(&name), signed(v, flat)));
        }
        if let Some(Periodic::Pulse { effects, tick }) = &s.periodic {
            let mut inner = vec![];
            self.effects(effects, &mut inner);
            let inner: Vec<String> = inner.iter().map(|l| lower_first(l)).collect();
            out.push(format!("Every {}: {}", secs(*tick), inner.join("; ")));
        }
        out.extend(s.procs.iter().map(|p| self.triggered(p)));
        if let Some(h) = hiding(s) {
            out.push(if h.from_dead_only { "The undead do not notice you" } else { "Enemies do not notice you" }.into());
        }
        if is(s, "pacified") {
            out.push("Calm: rarely calls its kin into a fight, or answers their call".into());
        }
        if is(s, "deathless") {
            out.push("No blow can take the last point of health".into());
        }
        if is(s, "duel") {
            out.push("Only the enemy of the duel can do harm".into());
        }
        if is(s, "duel_foe") {
            out.push("Bound to a duel".into());
        }
        if is(s, "unmovable") {
            out.push("Cannot be knocked back".into());
        }
        if let Some((r, v)) = a.upkeep.filter(|(_, v)| *v > 0.0) {
            out.push(format!("Costs {} {} every second", points(v), resource_name(r)));
        }
        if s.max_stacks > 1 {
            out.push(format!("{} of up to {} stacks", a.stacks, s.max_stacks));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::host::{Host, Kit, OpenGround};
    use crate::intent::Intent;
    use solvane_rules::data::{StatusDef, Who};
    use solvane_rules::test_rules as rules;

    fn lines(h: &Host, unit: usize, id: &str) -> Vec<String> {
        super::aura_lines(h.rules(), h.fight(), unit, id, true)
    }

    #[test]
    fn a_buffs_tooltip_says_what_it_does_now() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join_as("Ava", Kit::new("rogue", "human", 20), [0.; 3], 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        let give = |h: &mut Host, json: &str| {
            let def: StatusDef = serde_json::from_str(json).unwrap();
            h.fight_mut_for_test().give_status(unit, &def);
        };
        give(&mut h, r#"{"id":"venom","duration":12,"max_stacks":3,"mods":[{"stat":"move_speed_pct","value":-0.1}]}"#);
        give(&mut h, r#"{"id":"venom","duration":12,"max_stacks":3,"mods":[{"stat":"move_speed_pct","value":-0.1}]}"#);
        assert_eq!(lines(&h, unit, "venom"), ["Run speed −20%", "2 of up to 3 stacks"], "stacks count");
        give(&mut h, r#"{"id":"ward","duration":12,"absorb":{"flat":80}}"#);
        assert!(lines(&h, unit, "ward")[0].starts_with("Absorbs the next "));
        assert!(lines(&h, unit, "nothing").is_empty());
        h.apply_intent(me, Intent::UseAbility("hide".into()));
        h.tick();
        let hide = lines(&h, unit, "stealth");
        assert!(hide.contains(&"Enemies do not notice you".to_string()), "{hide:?}");
        assert!(hide.iter().any(|l| l.contains("Backstab")), "what it is good for: {hide:?}");
    }

    /// `AURA_TEXT_DUMP=1` prints them all.
    #[test]
    fn every_status_of_every_class_says_what_it_does() {
        let r = rules();
        let mut silent = vec![];
        for class in r.classes.keys() {
            let mut h = Host::new(r, OpenGround, "Downs", vec![]);
            let me = h.join_as("Ava", Kit::new(class, "human", 60), [0.; 3], 0.).unwrap();
            let unit = h.player(me).unwrap().unit;
            for ab in r.class_spells(class) {
                for s in &ab.effects.statuses {
                    if s.on == Who::Pet || s.cc.is_some() {
                        continue;
                    }
                    h.fight_mut_for_test().give_status(unit, s);
                    let told = lines(&h, unit, &s.id);
                    if engine::env::flag("AURA_TEXT_DUMP", false) {
                        println!("{class} / {} / {}: {told:#?}", ab.name, s.id);
                    }
                    if told.is_empty() && h.fight().aura(unit, &s.id).is_some() {
                        silent.push(format!("{class}/{}", s.id));
                    }
                }
            }
        }
        assert!(silent.is_empty(), "these say nothing: {silent:?}");
    }
}
