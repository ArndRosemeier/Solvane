//! The ability sweep's findings: one record per ability with its checks
//! and shots, written as `report.json` and a page to look through
//! (`report.html`, pictures beside each ability).

use serde::Serialize;
use solvane_rules::data::Ability;
use std::path::Path;

/// How a check or an ability came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Pass,
    Fail,
    /// Nothing on the bench can show it (a lock to pick, a pool already full).
    Unchecked,
}

/// One thing the ability should have done, and what it did.
#[derive(Clone, Debug, Serialize)]
pub struct Check {
    pub what: String,
    pub expected: String,
    pub seen: String,
    pub verdict: Verdict,
    /// It failed by a roll (a miss, a resist): worth another try.
    #[serde(skip)]
    pub chance: bool,
}

/// One ability of one class.
#[derive(Clone, Debug, Serialize)]
pub struct TrialResult {
    pub class: String,
    pub ability: String,
    pub name: String,
    pub level: u32,
    pub target: String,
    pub aimed: Vec<String>,
    pub scene: Vec<String>,
    pub tries: u32,
    pub refused: Option<String>,
    pub went_off: bool,
    pub checks: Vec<Check>,
    pub shots: Vec<String>,
    pub verdict: Verdict,
}

/// The record of one ability: failed if any check failed or it was refused,
/// passed if any check passed, else unchecked.
#[allow(clippy::too_many_arguments)]
pub fn result(
    class: &str,
    ab: &Ability,
    aimed: Vec<String>,
    scene: Vec<String>,
    tries: u32,
    refused: Option<String>,
    went_off: bool,
    checks: Vec<Check>,
    shots: Vec<String>,
) -> TrialResult {
    let verdict =
        if refused.is_some() || !went_off || checks.iter().any(|c| c.verdict == Verdict::Fail) {
            Verdict::Fail
        } else if checks.iter().any(|c| c.verdict == Verdict::Pass) {
            Verdict::Pass
        } else {
            Verdict::Unchecked
        };
    TrialResult {
        class: class.to_string(),
        ability: ab.id.clone(),
        name: ab.name.clone(),
        level: ab.level,
        target: format!("{:?}", ab.target).to_lowercase(),
        aimed,
        scene,
        tries,
        refused,
        went_off,
        checks,
        shots,
        verdict,
    }
}

#[derive(Serialize)]
struct Missing<'a> {
    class: &'a str,
    ability: &'a str,
}

#[derive(Serialize)]
struct Report<'a> {
    abilities: usize,
    passed: usize,
    failed: usize,
    unchecked: usize,
    results: &'a [TrialResult],
    /// Class abilities that never reached the level 60 sheet.
    not_on_sheet: Vec<Missing<'a>>,
}

/// Writes `report.json` and `report.html` into `out`.
pub fn write(
    out: &Path,
    results: &[TrialResult],
    missing: &[(String, String)],
) -> std::io::Result<()> {
    std::fs::create_dir_all(out)?;
    let count = |v: Verdict| results.iter().filter(|r| r.verdict == v).count();
    let report = Report {
        abilities: results.len(),
        passed: count(Verdict::Pass),
        failed: count(Verdict::Fail),
        unchecked: count(Verdict::Unchecked),
        results,
        not_on_sheet: (missing.iter())
            .map(|(c, a)| Missing {
                class: c,
                ability: a,
            })
            .collect(),
    };
    let json = serde_json::to_string_pretty(&report).map_err(std::io::Error::other)?;
    std::fs::write(out.join("report.json"), json)?;
    std::fs::write(out.join("report.html"), page(results, missing))
}

/// Escapes text for the page.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn badge(v: Verdict) -> &'static str {
    match v {
        Verdict::Pass => "<b class=pass>as expected</b>",
        Verdict::Fail => "<b class=fail>not as expected</b>",
        Verdict::Unchecked => "<b class=unk>not measurable here</b>",
    }
}

/// The page: a summary per class, then every ability with its checks and shots.
fn page(results: &[TrialResult], missing: &[(String, String)]) -> String {
    let mut h = String::from(
        "<!DOCTYPE html><meta charset=utf-8><title>Solvane ability sweep</title><style>\
         body{font:14px system-ui;margin:24px;background:#16171b;color:#ddd}\
         h2{margin-top:32px;border-bottom:1px solid #444}table{border-collapse:collapse}\
         td,th{padding:2px 8px;text-align:left;vertical-align:top}\
         .pass{color:#7c6}.fail{color:#f66}.unk{color:#bb8}\
         .ab{margin:14px 0;padding:10px;background:#202228;border-radius:6px}\
         .shots img{height:180px;margin:4px 4px 0 0;border:1px solid #333}\
         small{color:#999}</style><h1>Solvane ability sweep</h1>",
    );
    let mut classes: Vec<&str> = results.iter().map(|r| r.class.as_str()).collect();
    classes.dedup();
    h += "<table><tr><th>Class<th>Abilities<th class=pass>As expected<th class=fail>Not<th class=unk>Not measurable";
    for c in &classes {
        let of: Vec<&TrialResult> = results.iter().filter(|r| r.class == *c).collect();
        let n = |v: Verdict| of.iter().filter(|r| r.verdict == v).count();
        h += &format!(
            "<tr><td><a href='#{c}'>{c}</a><td>{}<td>{}<td>{}<td>{}",
            of.len(),
            n(Verdict::Pass),
            n(Verdict::Fail),
            n(Verdict::Unchecked)
        );
    }
    h += "</table>";
    if !missing.is_empty() {
        h += "<p><b class=fail>Not on the level 60 sheet:</b> ";
        let list: Vec<String> = missing
            .iter()
            .map(|(c, a)| format!("{c}: {}", esc(a)))
            .collect();
        h += &list.join(", ");
    }
    for c in classes {
        h += &format!("<h2 id='{c}'>{c}</h2>");
        for r in results.iter().filter(|r| r.class == c) {
            h += &ability_block(r);
        }
    }
    h
}

fn ability_block(r: &TrialResult) -> String {
    let mut h = format!(
        "<div class=ab><b>{}</b> <small>{} · level {} · aimed at {} · {} · try {}</small> {}",
        esc(&r.name),
        esc(&r.ability),
        r.level,
        esc(&r.aimed.join(", ")),
        r.target,
        r.tries,
        badge(r.verdict)
    );
    if !r.scene.is_empty() {
        h += &format!("<br><small>Scene: {}</small>", esc(&r.scene.join("; ")));
    }
    if let Some(why) = &r.refused {
        h += &format!("<br><span class=fail>Refused: {}</span>", esc(why));
    } else if !r.went_off {
        h += "<br><span class=fail>Never went off</span>";
    }
    if !r.checks.is_empty() {
        h += "<table>";
        for c in &r.checks {
            let class = match c.verdict {
                Verdict::Pass => "pass",
                Verdict::Fail => "fail",
                Verdict::Unchecked => "unk",
            };
            h += &format!(
                "<tr><td class={class}>●<td>{}<td><small>expected</small> {}<td><small>seen</small> {}",
                esc(&c.what),
                esc(&c.expected),
                esc(&c.seen)
            );
        }
        h += "</table>";
    }
    if !r.shots.is_empty() {
        h += "<div class=shots>";
        for s in &r.shots {
            h += &format!(
                "<a href='{0}'><img loading=lazy src='{0}' title='{0}'></a>",
                esc(s)
            );
        }
        h += "</div>";
    }
    h + "</div>"
}
