//! The page `solvane --region-walk` prints: the walks that break a principle
//! of docs/overland/PRINCIPLES.md first, then every walk in a line, then whom
//! one meets.

use super::walker::{Group, Walk};
use super::{Numbers, Wants};
use solvane_base::words;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// A group or a trap that hides and that the walker came this near to is a hidden threat, m.
const HIDDEN_M: f32 = 25.0;

impl Walk {
    fn name(&self) -> String {
        let how = if self.turn.mounted { "mounted, " } else { "" };
        let when = if self.turn.night { "night" } else { "day" };
        let fog = if self.fog { ", fog" } else { "" };
        format!("{} ({how}{when} {}{fog}, level {})", self.route, self.turn.day + 1, self.turn.level)
    }

    /// The groups of enemies the walker saw or passed, by who they are and where they belong.
    fn foes(&self) -> impl Iterator<Item = (&String, &Group)> {
        self.groups.iter().filter(|(_, g)| g.hostile)
    }

    fn fights(&self) -> usize {
        self.troubles.iter().filter(|t| t.fought).count()
    }

    fn at_once(&self) -> usize {
        self.troubles.iter().map(|t| t.most).max().unwrap_or(0)
    }

    fn hidden(&self) -> usize {
        let traps = self.dangers.values().filter(|d| d.hides && d.nearest_m < HIDDEN_M).count();
        self.foes().filter(|(_, g)| g.hides && g.nearest_m < HIDDEN_M).count() + traps
    }

    /// Times enemies in plain sight came before the walker had noticed one of them.
    fn unseen(&self) -> usize {
        let hides = |id: &String| self.groups.get(id).is_some_and(|g| g.hides);
        self.troubles.iter().filter(|t| t.unseen && !t.groups.iter().any(hides)).count()
    }

    /// From how far the walker noticed the groups, the middle one, m.
    fn seen_from(&self) -> Option<f32> {
        let mut m: Vec<f32> = self.foes().filter_map(|(_, g)| g.seen_m).collect();
        m.sort_by(f32::total_cmp);
        m.get(m.len() / 2).copied()
    }

    fn per_ten_minutes(&self) -> f32 {
        self.foes().count() as f32 * 10.0 / self.minutes.max(0.1)
    }
}

/// The share of the groups on `later` that were not there on `before`.
fn new_share(before: &Walk, later: &Walk) -> Option<f32> {
    let of = |w: &Walk| w.foes().map(|(id, g)| (id.clone(), g.who.clone())).collect::<BTreeSet<_>>();
    let (a, b) = (of(before), of(later));
    (!b.is_empty()).then(|| b.difference(&a).count() as f32 / b.len() as f32)
}

/// The same walk a day earlier.
fn day_before<'a>(walks: &'a [Walk], w: &Walk) -> Option<&'a Walk> {
    let day = w.turn.day.checked_sub(1)?;
    walks.iter().find(|b| b.route == w.route && b.line_from == w.line_from && b.turn.day == day && b.turn.night == w.turn.night && b.turn.mounted == w.turn.mounted)
}

fn who(of: &BTreeMap<String, usize>) -> String {
    of.iter().map(|(c, n)| format!("{n} {}", words::spaced(c))).collect::<Vec<_>>().join(", ")
}

/// What is wrong with a walk: which principle, and what happened.
fn faults(w: &Walk, before: Option<&Walk>, wants: &Wants) -> Vec<(&'static str, String)> {
    let mut out = vec![];
    let fights = if w.road { wants.road_fights } else { wants.wild_fights };
    if w.fights() > fights {
        out.push(("fights one cannot avoid", format!("{} (at most {fights})", w.fights())));
    }
    for t in w.troubles.iter().filter(|t| t.most > wants.at_once) {
        let of: Vec<String> = t.groups.iter().filter_map(|id| w.groups.get(id)).map(|g| who(&g.who)).collect();
        out.push(("too many at once", format!("{} at {:.0} {:.0}: {}", t.most, t.at[0], t.at[1], of.join(" and "))));
    }
    for t in w.troubles.iter().filter(|t| t.most > 1 && t.most <= wants.at_once && t.groups.iter().any(|id| w.groups.get(id).is_some_and(|g| g.starter))) {
        out.push(("more than one at once in the starters' ring", format!("{} at {:.0} {:.0}", t.most, t.at[0], t.at[1])));
    }
    if let Some([from, to]) = w.lost {
        out.push(("the walker lost the way, a fault of the game or of the walk", format!("from {:.0} {:.0} to {:.0} {:.0}", from[0], from[1], to[0], to[1])));
    }
    if w.hidden() > wants.hidden {
        out.push(("hidden threats", format!("{} (at most {})", w.hidden(), wants.hidden)));
    }
    if w.unseen() > wants.unseen {
        out.push(("somebody in plain sight came before one had noticed them", format!("{} times", w.unseen())));
    }
    if !w.road && w.per_ten_minutes() < wants.wild_groups {
        out.push(("dull, few enemies", format!("{:.0} groups in ten minutes (at least {:.0})", w.per_ten_minutes(), wants.wild_groups)));
    }
    if !w.road && w.alone_s > wants.alone_s {
        out.push(("dull, long alone", format!("{:.0} s without an enemy in sight (at most {:.0})", w.alone_s, wants.alone_s)));
    }
    if let Some(share) = before.and_then(|b| new_share(b, w)).filter(|s| *s < wants.new_next_day) {
        out.push(("the same as the day before", format!("{:.0}% new (at least {:.0})", share * 100.0, wants.new_next_day * 100.0)));
    }
    out
}

pub fn page(region: &str, walker: &str, numbers: &Numbers, walks: &[Walk]) -> String {
    let mut out = format!("{region}: {} walks of up to {:.0} minutes, {walker}\n", walks.len(), numbers.minutes);
    let mut write = |line: String| writeln!(out, "{line}").expect("a String takes every line");
    write("\nWHAT BREAKS A PRINCIPLE (docs/overland/PRINCIPLES.md; limits: data/region_walk.json)".into());
    broken(walks, &numbers.wants).into_iter().for_each(&mut write);
    write(format!("  {} of {} walks break none.", clean(walks, &numbers.wants), walks.len()));
    write("\nTHE WALKS".into());
    write("  min  groups  seen from  came  fights  at once  hidden  ran m  alone s  new  way".into());
    for w in walks {
        let new = day_before(walks, w).and_then(|b| new_share(b, w)).map_or("-".into(), |s| format!("{:.0}%", s * 100.0));
        let seen = w.seen_from().map_or("-".into(), |m| format!("{m:.0} m"));
        let ran = w.troubles.iter().fold(0.0, |m, t| m + t.ran_m);
        write(format!(
            "{:5.1}{:8}{seen:>11}{:6}{:8}{:9}{:8}{ran:7.0}{:9.0}{new:>5}  {}",
            w.minutes, w.foes().count(), w.troubles.len(), w.fights(), w.at_once(), w.hidden(), w.alone_s, w.name()
        ));
    }
    write("  groups: of enemies, seen or within 60 m. came: how often somebody went for the walker. fights: how often they did not let go. new: not there the day before.".into());
    write("\nWHOM ONE MEETS (walks they were on, of all; from how far one noticed them; how often they came)".into());
    for line in whom(walks) {
        write(line);
    }
    let on_the_way = lies(walks);
    if !on_the_way.is_empty() {
        write("\nWHAT LIES ON THE WAY (walks it was on, within 25 m; from how far one noticed it)".into());
        on_the_way.into_iter().for_each(&mut write);
    }
    out
}

/// Pits, snares and vents, each by its name, and how often the walker stepped into one.
fn lies(walks: &[Walk]) -> Vec<String> {
    let mut all: BTreeMap<(&str, &str), (usize, Vec<f32>)> = BTreeMap::new();
    for (id, d) in walks.iter().flat_map(|w| &w.dangers) {
        let (n, seen_m) = all.entry((d.what, id)).or_default();
        *n += 1;
        seen_m.extend(d.seen_m);
    }
    let line = |((what, id), (n, mut seen_m)): ((&str, &str), (usize, Vec<f32>))| {
        seen_m.sort_by(f32::total_cmp);
        let seen = seen_m.get(seen_m.len() / 2).map_or("never seen".into(), |m| format!("{m:.0} m"));
        format!("{n:5}  {seen:>10}  {what} {id}")
    };
    let mut out: Vec<String> = all.into_iter().map(line).collect();
    let caught: usize = walks.iter().map(|w| w.caught).sum();
    if caught > 0 {
        out.push(format!("  The walker stepped into {caught} of them unawares."));
    }
    out
}

/// The region's trails, each by its name and what is said of it, and how many walks crossed them.
pub fn tracks(walks: &[Walk], trails: &[(String, String)]) -> Vec<String> {
    let mut out = vec![format!("TRACKS OF THE REGION: {} (principle 8 asks for five, for low, middle and high cunning)", trails.len())];
    out.extend(trails.iter().map(|(id, what)| {
        let on: Vec<bool> = walks.iter().filter_map(|w| w.tracks.get(id).copied()).collect();
        let seen = on.iter().filter(|s| **s).count();
        format!("{:5}  {what}{}", on.len(), if on.is_empty() { String::new() } else { format!("; seen on {seen} of these walks") })
    }));
    if !trails.is_empty() {
        out.push("  (the number in front: walks that crossed it while it lay there)".into());
    }
    out.push(String::new());
    out
}

fn clean(walks: &[Walk], wants: &Wants) -> usize {
    walks.iter().filter(|w| faults(w, day_before(walks, w), wants).is_empty()).count()
}

/// Way by way what is wrong there, each principle once with the walks it happened on.
fn broken(walks: &[Walk], wants: &Wants) -> Vec<String> {
    let mut out = vec![];
    let mut ways: Vec<Vec<&Walk>> = vec![];
    for w in walks {
        match ways.iter_mut().find(|of| of[0].route == w.route && of[0].line_from == w.line_from) {
            Some(of) => of.push(w),
            None => ways.push(vec![w]),
        }
    }
    for of in ways {
        let mut kinds: BTreeMap<&str, (usize, Vec<String>)> = BTreeMap::new();
        for w in &of {
            let mut on: BTreeMap<&str, Vec<String>> = BTreeMap::new();
            for (kind, what) in faults(w, day_before(walks, w), wants) {
                on.entry(kind).or_default().push(what);
            }
            for (kind, what) in on {
                // The first walk it happened on tells where; the others are much the same.
                kinds.entry(kind).or_insert((0, what)).0 += 1;
            }
        }
        if !kinds.is_empty() {
            out.push(format!("  {} (level {})", of[0].route, of[0].turn.level));
            out.extend(kinds.into_iter().map(|(kind, (n, what))| format!("    - {kind}, on {n} of {} walks: {}", of.len(), what.join("; "))));
        }
    }
    out
}

/// What the columns of [`line`] are.
pub const HEAD: &str = "region                                level   walks  clean  groups/10min  forced fights  at once  hidden  alone s  new next day
                                                              road   wild   road    wild   (most)  (most)   (most)";

/// A region in one line.
pub fn line(region: &str, levels: [u32; 2], wants: &Wants, walks: &[Walk]) -> String {
    let on_foot = |road: bool| walks.iter().filter(move |w| w.road == road && !w.turn.mounted);
    let mean = |of: Vec<f32>| if of.is_empty() { "-".to_string() } else { format!("{:.1}", of.iter().sum::<f32>() / of.len() as f32) };
    let groups = |road| mean(on_foot(road).map(Walk::per_ten_minutes).collect());
    let fights = |road| mean(on_foot(road).map(|w| w.fights() as f32).collect());
    let most = |of: fn(&Walk) -> usize| walks.iter().map(of).max().unwrap_or(0);
    let alone = walks.iter().map(|w| w.alone_s).fold(0.0, f32::max);
    let new = mean(walks.iter().filter_map(|w| new_share(day_before(walks, w)?, w)).map(|s| s * 100.0).collect());
    format!(
        "{:36}{:>7}{:8}{:7}{:>9}{:>7}{:>7}{:>8}{:9}{:8}{alone:9.0}{new:>13}%",
        region, format!("{}-{}", levels[0], levels[1]), walks.len(), clean(walks, wants),
        groups(true), groups(false), fights(true), fights(false), most(Walk::at_once), most(Walk::hidden)
    )
}

/// Every kind of group with how often it was met, the most frequent first.
fn whom(walks: &[Walk]) -> Vec<String> {
    #[derive(Default)]
    struct Kind {
        walks: usize,
        seen_m: Vec<f32>,
        came: usize,
        levels: [u32; 2],
        peaceful: bool,
    }
    let mut kinds: BTreeMap<String, Kind> = BTreeMap::new();
    for w in walks {
        let mut on = BTreeSet::new();
        for (id, g) in &w.groups {
            let name = who(&g.who);
            let k = kinds.entry(name.clone()).or_insert_with(|| Kind { levels: g.levels, peaceful: true, ..Default::default() });
            k.levels = [k.levels[0].min(g.levels[0]), k.levels[1].max(g.levels[1])];
            k.peaceful &= !g.hostile;
            k.seen_m.extend(g.seen_m);
            k.came += w.troubles.iter().filter(|t| t.groups.contains(id)).count();
            k.walks += usize::from(on.insert(name));
        }
    }
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by_key(|(_, k)| std::cmp::Reverse(k.walks));
    let line = |(name, mut k): (String, Kind)| {
        k.seen_m.sort_by(f32::total_cmp);
        let seen = k.seen_m.get(k.seen_m.len() / 2).map_or("never seen".into(), |m| format!("{m:.0} m"));
        let peace = if k.peaceful { ", no enemies" } else { "" };
        format!("{:5}  {seen:>10}{:5}  {name} (level {} to {}{peace})", k.walks, k.came, k.levels[0], k.levels[1])
    };
    kinds.into_iter().map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::super::walker::{Danger, Trouble};
    use super::super::Turn;
    use super::*;

    fn numbers() -> Numbers {
        solvane_base::files::read_json(&solvane_base::repo::data().join("region_walk.json")).unwrap()
    }

    fn walk(road: bool, day: u32, groups: &[&str]) -> Walk {
        let one = |id: &&str| {
            let who = BTreeMap::from([("shore_crab".to_string(), 1)]);
            (id.to_string(), Group { who, hostile: true, seen_m: Some(40.0), nearest_m: 20.0, levels: [3, 4], ..Default::default() })
        };
        Walk {
            route: "Ash Road".into(), road, line_from: [0.0; 2], turn: Turn { day, night: false, mounted: false, level: 4 }, minutes: 10.0,
            groups: groups.iter().map(one).collect(), troubles: vec![], dangers: Default::default(), caught: 0, tracks: Default::default(), alone_s: 0.0, lost: None, fog: false,
        }
    }

    fn trouble(group: &str, most: usize) -> Trouble {
        Trouble { groups: [group.to_string()].into(), most, fought: true, ..Default::default() }
    }

    fn named(w: &Walk, before: Option<&Walk>) -> Vec<&'static str> {
        faults(w, before, &numbers().wants).into_iter().map(|f| f.0).collect()
    }

    #[test]
    fn a_road_with_two_fights_and_a_walk_that_never_changes_are_named() {
        let n = numbers();
        let first = walk(true, 0, &["a", "b"]);
        let mut second = walk(true, 1, &["a", "b"]);
        assert!(named(&first, None).is_empty());
        second.troubles = vec![trouble("a", 1), trouble("b", 1)];
        assert_eq!(named(&second, Some(&first)), ["fights one cannot avoid", "the same as the day before"]);
        let walks = [first, second];
        let page = page("Shore", "human cleric", &n, &walks);
        assert!(page.contains("1 of 2 walks break none") && page.contains("1 shore crab (level 3 to 4)"), "{page}");
        assert!(page.contains("- fights one cannot avoid, on 1 of 2 walks: 2 (at most 1)"), "{page}");
        let line = line("Shore", [1, 5], &n.wants, &walks);
        assert_eq!(line.split_whitespace().collect::<Vec<_>>(), ["Shore", "1-5", "2", "1", "2.0", "-", "1.0", "-", "1", "0", "0", "0.0%"]);
    }

    #[test]
    fn an_empty_wild_three_at_once_and_somebody_unseen_are_named() {
        let mut w = walk(false, 0, &["a"]);
        w.troubles = vec![Trouble { unseen: true, ..trouble("a", 3) }];
        assert_eq!(named(&w, None), ["too many at once", "somebody in plain sight came before one had noticed them", "dull, few enemies"]);
        // Who hides is meant to come unseen, but there is at most one of them.
        w.groups.get_mut("a").unwrap().hides = true;
        assert_eq!(named(&w, None), ["too many at once", "dull, few enemies"]);
        assert_eq!(w.hidden(), 1);
        // A pit beside the way hides too; a vent is in plain sight.
        let danger = |what, hides| Danger { what, hides, nearest_m: 5.0, seen_m: Some(4.0) };
        w.dangers = [("shaft".into(), danger("pit", true)), ("hiss".into(), danger("vent", false))].into();
        w.caught = 1;
        w.tracks = [("shore/crate".into(), true)].into();
        assert_eq!(named(&w, None), ["too many at once", "hidden threats", "dull, few enemies"]);
        let trails = [("shore/crate".to_string(), "easy".to_string()), ("shore/den".to_string(), "rare".to_string())];
        assert_eq!(tracks(&[w.clone()], &trails)[1..3], ["    1  easy; seen on 1 of these walks", "    0  rare"]);
        assert_eq!(lies(&[w]), ["    1         4 m  pit shaft", "    1         4 m  vent hiss", "  The walker stepped into 1 of them unawares."]);
    }
}
