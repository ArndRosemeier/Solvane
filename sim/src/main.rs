//! combat-sim: fast 1-on-1 fights from the data files.
//!
//! ```text
//! combat-sim --class warrior --level 10                 # 200 fights vs an even Standard humanoid
//! combat-sim --class wizard --level 30 --mob-level 34 --rank boss --runs 500
//! combat-sim --class rogue --level 12 --log             # one fight, every event
//! combat-sim --matrix --level 20 --rank standard        # every class, mob level -2..+5
//! ```
//!
//! Options: --data DIR, --class, --race, --level, --ilvl (default = level),
//! --gear common|uncommon|rare|exquisite|mythic, --mob FAMILY, --rank,
//! --mob-level, --distance METRES, --room METRES (walls; default open ground),
//! --difficulty, --runs, --seed, --log, --sheet, --aspect ID (repeatable: item
//! aspects from loot.json the player wears), --augment ABILITY=AUG[,AUG]
//! (repeatable: ability augments from augments.json; a repeat is a rank), --mastery ID (the class's active
//! Mastery Path; its tiers unlock at Lv 20/35/50), --boss ID (a named boss from
//! bestiary.json; with --matrix column d puts the player d levels below it),
//! --add SECONDS (a Standard of the same family and level joins this long after the pull),
//! --matrix, --deltas a..b, --json.
//!
//! Groups (played by somebody who reacts late and errs, `data/simulation.json`):
//!
//! ```text
//! combat-sim --class rogue --level 8 --foes 2           # one against two at once
//! combat-sim --matrix --level 8 --foes 1..4             # every class against one to four
//! combat-sim --class warrior --with cleric,wizard --foes 5 --every 6
//! combat-sim --dungeon cinderwick_under_vaults          # every group of a place against every class alone
//! combat-sim --region cinderwick                        # the groups that live in a region of the open land, the same way
//! combat-sim --matrix --level 8 --foes 2 --run 0.4      # does running away work?
//! combat-sim --trades --level 8                         # every class against each trade beside a plain fighter
//! ```
//!
//! --foes N or A..B, --every SECONDS (they come one after another), --with CLASS[,CLASS]
//! (friends of the same level), --hands perfect|steady|clumsy, --focus weakest|nearest|helpers|strongest,
//! --creature ID (repeatable: these creatures of bestiary.json instead of a family),
//! --trade ID[,ID] (the first enemies have these trades of mob_trades.json, the others none),
//! --dungeon ID (a place of data/encounters or a small cave), --region ID (a region of the open land; a group's strongest enemy sets the player's level
//! unless --level does), --run SHARE (they run below it).
//! Groups meet in the room of `simulation.json`; `--room 0` is open ground.

mod dungeon;
mod groups;
mod region;

use solvane_rules::sheet::{parse_rank, parse_rarity};
use solvane_rules::{duel, DuelResult, DuelSpec, GearSpec, Rules};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

struct Args {
    data: PathBuf,
    spec: DuelSpec,
    ilvl: Option<u32>,
    /// `spec.level`, when the command line gives one.
    level: Option<u32>,
    /// `spec.distance`, when the command line gives one.
    distance: Option<f32>,
    runs: u32,
    matrix: bool,
    deltas: (i32, i32),
    json: bool,
    sheet: bool,
    group: groups::Options,
}

fn parse() -> Result<Args, String> {
    let mut data = solvane_base::repo::data().to_path_buf();
    let mut spec = DuelSpec {
        class: "warrior".into(),
        race: "human".into(),
        level: 10,
        gear: GearSpec {
            ilvl: 10,
            rarity: solvane_rules::data::Rarity::Uncommon,
        },
        family: "humanoid".into(),
        rank: solvane_rules::data::Rank::Standard,
        mob_level: 0,
        distance: 20.0,
        difficulty: "normal".into(),
        room: None,
        seed: 1,
        log: false,
        aspects: vec![],
        mastery: None,
        boss: None,
        add_after: None,
        augments: Default::default(),
    };
    let (mut ilvl, mut runs, mut matrix, mut deltas, mut json, mut sheet) =
        (None, 200, false, (-2, 5), false, false);
    let mut group = groups::Options::default();
    let mut distance = None;
    let mut level = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("{a} needs a value"));
        let num = |s: String| {
            s.parse::<f64>()
                .map_err(|_| format!("`{s}` is not a number"))
        };
        match a.as_str() {
            "--data" => data = PathBuf::from(val()?),
            "--class" => spec.class = val()?,
            "--race" => spec.race = val()?,
            "--level" => {
                spec.level = num(val()?)? as u32;
                level = Some(spec.level);
            }
            "--ilvl" => ilvl = Some(num(val()?)? as u32),
            "--gear" => spec.gear.rarity = parse_rarity(&val()?).map_err(|e| e.to_string())?,
            "--mob" => spec.family = val()?,
            "--rank" => spec.rank = parse_rank(&val()?).map_err(|e| e.to_string())?,
            "--mob-level" => spec.mob_level = num(val()?)? as u32,
            "--distance" => distance = Some(num(val()?)? as f32),
            "--difficulty" => spec.difficulty = val()?,
            "--room" => spec.room = Some(num(val()?)? as f32),
            "--runs" => runs = num(val()?)? as u32,
            "--seed" => spec.seed = num(val()?)? as u64,
            "--log" => spec.log = true,
            "--aspect" => spec.aspects.push(val()?),
            "--mastery" => spec.mastery = Some(val()?),
            "--augment" => {
                let v = val()?;
                let (ab, aug) = v
                    .split_once('=')
                    .ok_or("--augment wants ABILITY=AUGMENT[,AUGMENT...]")?;
                let picks = spec.augments.entry(ab.to_string()).or_default();
                picks.extend(aug.split(',').map(str::to_string));
            }
            "--boss" => spec.boss = Some(val()?),
            "--add" => spec.add_after = Some(num(val()?)? as f32),
            "--matrix" => matrix = true,
            "--trades" => group.ask_each_trade(),
            "--sheet" => sheet = true,
            "--json" => json = true,
            "--deltas" => {
                let v = val()?;
                let (a, b) = v
                    .split_once("..")
                    .ok_or("--deltas wants a..b, like -2..5")?;
                deltas = (
                    a.parse().map_err(|_| "bad --deltas")?,
                    b.parse().map_err(|_| "bad --deltas")?,
                );
            }
            "-h" | "--help" => {
                return Err(include_str!("main.rs")
                    .lines()
                    .take_while(|l| l.starts_with("//!"))
                    .map(|l| l.trim_start_matches("//!"))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            other if group.takes(other) => group.set(other, &val()?)?,
            other => return Err(format!("unknown option `{other}` (try --help)")),
        }
    }
    if spec.level == 0 || spec.level > 60 {
        return Err("--level must be 1..=60".into());
    }
    if spec.mob_level == 0 {
        spec.mob_level = spec.level;
    }
    spec.distance = distance.unwrap_or(spec.distance);
    if spec.log {
        runs = 1;
    }
    Ok(Args {
        data,
        spec,
        ilvl,
        level,
        distance,
        runs,
        matrix,
        deltas,
        json,
        sheet,
        group,
    })
}

/// Averages over many seeds.
#[derive(Default, Debug)]
struct Summary {
    runs: u32,
    wins: u32,
    stalemates: u32,
    duration: f64,
    hp_left: f64,
    dps: f64,
    rest: f64,
    xp: f64,
    /// Seconds spent per fight including rest and the pull.
    cycle: f64,
    uses: BTreeMap<String, f64>,
    refused: BTreeMap<String, f64>,
    procs: BTreeMap<String, f64>,
}

impl Summary {
    fn add(&mut self, r: &DuelResult) {
        self.runs += 1;
        self.wins += r.won as u32;
        self.stalemates += r.stalemate as u32;
        self.duration += r.duration as f64;
        self.dps += r.dps();
        self.xp += r.xp as f64;
        if r.won {
            self.hp_left += (r.player_hp_left / r.player_max_hp) as f64;
            self.rest += r.rest as f64;
        }
        for (k, v) in &r.player.uses {
            *self.uses.entry(k.clone()).or_default() += *v as f64;
        }
        for (k, v) in &r.player.refused {
            *self.refused.entry(k.clone()).or_default() += *v as f64;
        }
        for (k, v) in &r.player.procs {
            *self.procs.entry(k.clone()).or_default() += *v as f64;
        }
    }
    fn win_rate(&self) -> f64 {
        self.wins as f64 / self.runs.max(1) as f64
    }
    fn avg(&self, v: f64) -> f64 {
        v / self.runs.max(1) as f64
    }
    fn avg_won(&self, v: f64) -> f64 {
        v / self.wins.max(1) as f64
    }
}

fn run_many(rules: &Rules, spec: &DuelSpec, runs: u32) -> Result<Summary, String> {
    let mut s = Summary::default();
    let pull = rules.progression.pull_seconds as f64;
    for i in 0..runs {
        let mut sp = spec.clone();
        sp.seed = spec.seed.wrapping_mul(1_000_003).wrapping_add(i as u64);
        let r = duel(rules, &sp).map_err(|e| e.to_string())?;
        s.cycle += r.duration as f64 + r.rest as f64 + pull;
        s.add(&r);
    }
    Ok(s)
}

impl Summary {
    /// Experience per hour of fighting, resting (no campfire) and pulling. Deaths earn nothing.
    fn xp_per_hour(&self) -> f64 {
        self.xp / self.cycle.max(1.0) * 3600.0
    }
    /// Kills per hour at the same pace.
    fn kills_per_hour(&self) -> f64 {
        self.wins as f64 / self.cycle.max(1.0) * 3600.0
    }
}

fn main() -> ExitCode {
    match real_main() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn real_main() -> Result<(), String> {
    let mut args = parse()?;
    let rules = Rules::load(&args.data).map_err(|e| e.to_string())?;
    args.spec.gear.ilvl = args.ilvl.unwrap_or(args.spec.level);
    let started = Instant::now();

    if args.sheet {
        return print_sheets(&rules, &args.spec);
    }
    if args.group.asked() {
        return groups::run(&rules, &args, args.level, started);
    }
    if args.matrix {
        return matrix(&rules, &args, started);
    }
    let spec = &args.spec;
    if spec.log {
        let r = duel(&rules, spec).map_err(|e| e.to_string())?;
        for line in &r.log {
            println!("{line}");
        }
        println!(
            "\n{} after {:.1} s: player {:.0}/{:.0} HP, {:.1} DPS, rest {:.0} s",
            if r.won {
                "WON"
            } else if r.stalemate {
                "STALEMATE"
            } else {
                "LOST"
            },
            r.duration,
            r.player_hp_left,
            r.player_max_hp,
            r.dps(),
            r.rest
        );
        return Ok(());
    }
    let s = run_many(&rules, spec, args.runs)?;
    let secs = started.elapsed().as_secs_f64();
    if args.json {
        let v = serde_json::json!({
            "class": spec.class, "race": spec.race, "level": spec.level, "mob": spec.family,
            "rank": format!("{:?}", spec.rank).to_lowercase(), "mob_level": spec.mob_level,
            "runs": s.runs, "win_rate": s.win_rate(), "stalemates": s.stalemates,
            "duration": s.avg(s.duration), "hp_left_when_won": s.avg_won(s.hp_left),
            "dps": s.avg(s.dps), "rest_when_won": s.avg_won(s.rest), "xp_per_hour": s.xp_per_hour(),
            "kills_per_hour": s.kills_per_hour(),
            "copper_per_hour": s.kills_per_hour() * rules.expected_income_per_kill(spec.mob_level, spec.rank, &spec.family),
        });
        println!("{v}");
        return Ok(());
    }
    println!(
        "{} {} L{} ({} iLvl {}) vs {} {:?} L{} at {} m{}, {} fights in {:.2} s",
        spec.race,
        spec.class,
        spec.level,
        solvane_rules::sheet::rarity_key(spec.gear.rarity),
        spec.gear.ilvl,
        spec.family,
        spec.rank,
        spec.mob_level,
        spec.distance,
        spec.room
            .map(|r| format!(" in a {r} m room"))
            .unwrap_or_default(),
        s.runs,
        secs
    );
    println!(
        "  won {:.0}%  (stalemate {})   fight {:.1} s   HP left {:.0}%   DPS {:.1}   rest after {:.0} s",
        s.win_rate() * 100.0,
        s.stalemates,
        s.avg(s.duration),
        s.avg_won(s.hp_left) * 100.0,
        s.avg(s.dps),
        s.avg_won(s.rest)
    );
    let to_next = rules
        .progression
        .xp_to_next(spec.level, rules.delta_row(0).xp);
    println!(
        "  XP per hour {:.0} (fights, rest and {} s pulls; no campfire)   Lv {} -> {} takes {:.1} h at this rate",
        s.xp_per_hour(),
        rules.progression.pull_seconds,
        spec.level,
        spec.level + 1,
        to_next as f64 / s.xp_per_hour().max(1.0)
    );
    let income = s.kills_per_hour()
        * rules.expected_income_per_kill(spec.mob_level, spec.rank, &spec.family);
    println!(
        "  {:.0} kills per hour, {:.0} copper per hour from loot (wage curve at L{}: {:.0}; loot-sim for drops)",
        s.kills_per_hour(),
        income,
        spec.level,
        rules.wage(spec.level)
    );
    if !s.procs.is_empty() {
        println!("  procs per fight:");
        for (k, v) in &s.procs {
            println!("    {:28} {:.2}", k, s.avg(*v));
        }
    }
    println!("  uses per fight:");
    for (k, v) in &s.uses {
        println!("    {:28} {:.1}", k, s.avg(*v));
    }
    if !s.refused.is_empty() {
        println!("  refused:");
        for (k, v) in &s.refused {
            println!("    {:28} {:.1}", k, s.avg(*v));
        }
    }
    Ok(())
}

fn matrix(rules: &Rules, args: &Args, started: Instant) -> Result<(), String> {
    let (lo, hi) = args.deltas;
    print!("{:14}", "class");
    for d in lo..=hi {
        print!("  {:>13}", format!("{d:+}"));
    }
    println!();
    // One thread per class: rows are independent fights.
    let classes: Vec<&String> = rules.classes.keys().collect();
    let rows: Vec<Result<(String, u32), String>> = std::thread::scope(|sc| {
        let handles: Vec<_> = classes
            .iter()
            .map(|class| {
                sc.spawn(move || {
                    let mut line = format!("{class:14}");
                    let mut n = 0;
                    for d in lo..=hi {
                        let mut spec = args.spec.clone();
                        spec.class = (*class).clone();
                        if let Some(b) = &args.spec.boss {
                            // Column d: the boss is d levels above the player.
                            let bl = rules.boss(b).map_err(|e| e.to_string())?.level as i32;
                            let pl = bl - d;
                            if !(1..=60).contains(&pl) {
                                line += &format!("  {:>13}", "-");
                                continue;
                            }
                            spec.level = pl as u32;
                            spec.gear.ilvl = args.ilvl.unwrap_or(pl as u32);
                        } else {
                            let ml = args.spec.level as i32 + d;
                            if !(1..=65).contains(&ml) {
                                line += &format!("  {:>13}", "-");
                                continue;
                            }
                            spec.mob_level = ml as u32;
                        }
                        let s = run_many(rules, &spec, args.runs)?;
                        n += s.runs;
                        line += &format!(
                            "  {:>13}",
                            format!("{:3.0}% {:5.1}s", s.win_rate() * 100.0, s.avg(s.duration))
                        );
                    }
                    Ok((line, n))
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err("a simulation thread panicked".into()))
            })
            .collect()
    });
    let mut fights = 0;
    for r in rows {
        let (line, n) = r?;
        println!("{line}");
        fights += n;
    }
    println!(
        "(win rate and average fight length; {} fights in {:.2} s)",
        fights,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// The player's and the mob's numbers at the start of a fight.
fn print_sheets(rules: &Rules, spec: &DuelSpec) -> Result<(), String> {
    let p = rules
        .player_sheet(
            &spec.class,
            &spec.race,
            spec.level,
            spec.gear,
            &spec.difficulty,
        )
        .map_err(|e| e.to_string())?;
    let m = solvane_rules::duel::opponent_sheet(rules, spec).map_err(|e| e.to_string())?;
    let c = &rules.combat;
    for s in [&p, &m] {
        println!("{}", s.name);
        println!(
            "  HP {:.0}  armour {:.0}  weapon {:.1} DPS / {:.1} s ({:?})",
            s.max_hp, s.armor, s.weapon_dps, s.delay, s.weapon_type
        );
        println!(
            "  AP {:.0}  SP {:.0}  avg weapon hit {:.0}  spell 1.0 = {:.0}  heal 1.0 = {:.0}",
            s.attack_power,
            s.spell_power,
            (s.weapon_dps + s.attack_power / c.ap_per_dps) * s.delay,
            c.spell_reference.at(s.level as f32) * s.spell_scale + s.spell_power * c.sp_scale,
            c.heal_reference.at(s.level as f32) * s.spell_scale + s.spell_power * c.hp_scale
        );
        println!(
            "  crit {:.1}%  dodge {:.1}%  parry {:.1}%  block {:.1}%",
            s.crit * 100.0,
            s.dodge * 100.0,
            s.parry * 100.0,
            s.block * 100.0
        );
        let attrs: Vec<String> = s
            .attrs
            .iter()
            .map(|(a, v)| format!("{a:?} {v:.0}"))
            .collect();
        if !attrs.is_empty() {
            println!("  {}", attrs.join("  "));
        }
        for (r, v) in &s.pool_max {
            println!("  {r:?} max {v:.0}");
        }
    }
    Ok(())
}
