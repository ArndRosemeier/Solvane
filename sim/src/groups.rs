//! `combat-sim --foes`: one player or a party against a group.

use crate::Args;
use solvane_rules::fight::person::Focus;
use solvane_rules::{skirmish, Foe, FoeKind, Hero, Outcome, Rules, Simulation, Skirmish, SkirmishResult};
use std::time::Instant;

#[derive(Debug, Default)]
pub struct Options {
    foes: Option<(u32, u32)>,
    every: f32,
    with: Vec<String>,
    hands: Option<String>,
    focus: Focus,
    creatures: Vec<String>,
    /// The first enemies have these trades, the others none.
    trades: Vec<String>,
    /// The table of all trades.
    each_trade: bool,
    run: Option<f32>,
    dungeon: Option<String>,
    region: Option<String>,
}

const NAMES: [&str; 10] = ["--foes", "--every", "--with", "--hands", "--focus", "--creature", "--trade", "--run", "--dungeon", "--region"];

impl Options {
    pub fn takes(&self, name: &str) -> bool {
        NAMES.contains(&name)
    }

    /// Whether the command line asked for a group.
    pub fn asked(&self) -> bool {
        self.foes.is_some() || !self.creatures.is_empty() || !self.trades.is_empty() || self.each_trade || self.dungeon.is_some() || self.region.is_some()
    }

    pub fn ask_each_trade(&mut self) {
        self.each_trade = true;
    }

    pub fn set(&mut self, name: &str, v: &str) -> Result<(), String> {
        let bad = |what: &str| format!("{name} wants {what}, not `{v}`");
        match name {
            "--foes" => {
                let (a, b) = v.split_once("..").unwrap_or((v, v));
                let n = |s: &str| s.parse::<u32>().ok().filter(|n| (1..=20).contains(n));
                self.foes = Some(n(a).zip(n(b)).filter(|(a, b)| a <= b).ok_or_else(|| bad("1 to 20, or a range like 1..4"))?);
            }
            "--every" => self.every = v.parse().map_err(|_| bad("seconds"))?,
            "--with" => self.with = v.split(',').map(str::to_string).collect(),
            "--hands" => self.hands = Some(v.into()),
            "--focus" => {
                self.focus = match v {
                    "weakest" => Focus::Weakest,
                    "nearest" => Focus::Nearest,
                    "helpers" => Focus::Helpers,
                    "strongest" => Focus::Strongest,
                    _ => return Err(bad("weakest, nearest, helpers or strongest")),
                }
            }
            "--creature" => self.creatures.push(v.into()),
            "--trade" => self.trades = v.split(',').map(str::to_string).collect(),
            "--dungeon" => self.dungeon = Some(v.into()),
            "--region" => self.region = Some(v.into()),
            "--run" => self.run = Some(v.parse().ok().filter(|s| (0.0..=1.0).contains(s)).ok_or_else(|| bad("a share from 0 to 1"))?),
            _ => unreachable!("`takes` knows the names"),
        }
        Ok(())
    }
}

/// Averages over many fights of one kind.
#[derive(Default, Clone, Copy)]
pub struct Tally {
    pub fights: u32,
    pub won: u32,
    pub escaped: u32,
    pub undecided: u32,
    pub seconds: f64,
    /// Of the fights that were won.
    pub health: f64,
    pub killed: f64,
    pub friends_lost: f64,
    /// Fights in which the first of the party turned to run, and of those the
    /// ones it got away from, with metres and seconds until it was safe.
    pub ran: u32,
    pub got_away: u32,
    pub ran_m: f64,
    pub ran_s: f64,
}

impl Tally {
    fn add(&mut self, r: &SkirmishResult) {
        self.fights += 1;
        self.won += r.won() as u32;
        self.escaped += (r.outcome == Outcome::Escaped) as u32;
        self.undecided += (r.outcome == Outcome::Undecided) as u32;
        self.seconds += r.seconds as f64;
        self.killed += r.killed as f64;
        self.friends_lost += r.party.iter().filter(|f| !f.alive).count() as f64;
        let first = &r.party[0];
        self.ran += (first.ran_s > 0.0) as u32;
        if first.ran_s > 0.0 && first.alive {
            self.got_away += 1;
            self.ran_m += first.ran_m as f64;
            self.ran_s += first.ran_s as f64;
        }
        if r.won() {
            self.health += r.health() as f64;
        }
    }
    fn per_fight(&self, v: f64) -> f64 {
        v / self.fights.max(1) as f64
    }
    /// How often somebody turned to run, how often that worked, and how far it was.
    fn running(&self) -> String {
        let away = self.got_away.max(1) as f64;
        format!(
            "ran {:.0}%  got away {:.0}% of those, after {:.0} m and {:.0} s",
            self.per_fight(self.ran as f64) * 100.0,
            self.got_away as f64 / self.ran.max(1) as f64 * 100.0,
            self.ran_m / away,
            self.ran_s / away
        )
    }
    /// One cell of a table: the fights won, or how running went.
    fn cell(&self, runs: bool) -> String {
        if runs {
            let (ran, away) = (self.per_fight(self.ran as f64), self.got_away as f64 / self.ran.max(1) as f64);
            return format!("{:3.0}% {:3.0}% {:3.0}m", ran * 100.0, away * 100.0, self.ran_m / self.got_away.max(1) as f64);
        }
        format!("{:3.0}% {:4.0}s {:3.0}%hp", self.wins() * 100.0, self.per_fight(self.seconds), self.health_left() * 100.0)
    }
    pub fn wins(&self) -> f64 {
        self.won as f64 / self.fights.max(1) as f64
    }
    pub fn health_left(&self) -> f64 {
        self.health / self.won.max(1) as f64
    }
}

pub fn tally(rules: &Rules, spec: &Skirmish, fights: u32) -> Result<Tally, String> {
    let mut t = Tally::default();
    let mut spec = spec.clone();
    let seed = spec.seed;
    for i in 0..fights {
        spec.seed = seed.wrapping_mul(1_000_003).wrapping_add(i as u64);
        t.add(&skirmish(rules, &spec).map_err(|e| e.to_string())?);
    }
    Ok(t)
}

/// The fight the command line describes, for `class` against `count` enemies.
fn spec(args: &Args, sim: &Simulation, class: &str, count: u32) -> Result<Skirmish, String> {
    let o = &args.group;
    let kind = |i: usize| {
        if o.creatures.is_empty() {
            let (family, rank) = (args.spec.family.clone(), args.spec.rank);
            FoeKind::Family { family, trade: o.trades.get(i).cloned(), rank }
        } else {
            FoeKind::Creature(o.creatures[i % o.creatures.len()].clone())
        }
    };
    let foes = (0..count as usize)
        .map(|i| Foe { kind: kind(i), level: args.spec.mob_level, after_s: o.every * i as f32 })
        .collect();
    party(args, sim, class, args.spec.level, foes)
}

/// `class` at `level`, and the friends of the command line, against `foes`.
pub fn party(args: &Args, sim: &Simulation, class: &str, level: u32, foes: Vec<Foe>) -> Result<Skirmish, String> {
    let o = &args.group;
    let hero = |class: &str| {
        let mut h = Hero { class: class.into(), level, ..args.spec.hero() };
        h.gear.ilvl = args.ilvl.unwrap_or(level);
        h
    };
    let mut party = vec![hero(class)];
    party.extend(o.with.iter().map(|c| Hero { mastery: None, augments: Default::default(), aspects: vec![], ..hero(c) }));
    Ok(Skirmish {
        party,
        foes,
        difficulty: args.spec.difficulty.clone(),
        hands: sim.hands(args.hands(sim)).map_err(|e| e.to_string())?,
        focus: o.focus,
        runs_below: o.run,
        gap_m: args.distance.unwrap_or(sim.check.gap_m),
        room_m: Some(args.spec.room.unwrap_or(sim.check.room_m)).filter(|r| *r > 0.0),
        seed: args.spec.seed,
        log: args.spec.log,
    })
}

impl Args {
    /// Who plays, by name.
    pub fn hands<'a>(&'a self, sim: &'a Simulation) -> &'a str {
        self.group.hands.as_ref().unwrap_or(&sim.check.hands)
    }
}

/// `level`: of the player, when the command line gives one.
pub fn run(rules: &Rules, args: &Args, level: Option<u32>, started: Instant) -> Result<(), String> {
    if let Some(id) = &args.group.dungeon {
        return crate::dungeon::check(rules, args, id, crate::dungeon::fights(rules, &args.data, id)?, level, started);
    }
    if let Some(id) = &args.group.region {
        return crate::dungeon::check(rules, args, id, crate::region::fights(rules, &args.data, id)?, level, started);
    }
    let sim = Simulation::load(&args.data).map_err(|e| e.to_string())?;
    if args.group.each_trade {
        return trades(rules, args, &sim, started);
    }
    let n = args.group.creatures.len().max(args.group.trades.len()).max(1) as u32;
    let (lo, hi) = args.group.foes.unwrap_or((n, n));
    if args.matrix {
        return matrix(rules, args, &sim, (lo, hi), started);
    }
    if args.spec.log {
        let r = skirmish(rules, &spec(args, &sim, &args.spec.class, hi)?).map_err(|e| e.to_string())?;
        for line in &r.log {
            println!("{line}");
        }
        println!("\n{:?} after {:.1} s, {} killed, {:.0}% health left", r.outcome, r.seconds, r.killed, r.health() * 100.0);
        return Ok(());
    }
    for count in lo..=hi {
        let s = spec(args, &sim, &args.spec.class, count)?;
        let t = tally(rules, &s, args.runs)?;
        let party: Vec<&str> = s.party.iter().map(|h| h.class.as_str()).collect();
        println!("{} L{} against {count} x L{}, {} fights", party.join(" + "), args.spec.level, args.spec.mob_level, t.fights);
        println!(
            "  won {:.0}%  escaped {:.0}%  undecided {}   fight {:.1} s   health left when won {:.0}%   killed {:.1}   fallen {:.1}",
            t.wins() * 100.0,
            t.per_fight(t.escaped as f64) * 100.0,
            t.undecided,
            t.per_fight(t.seconds),
            t.health_left() * 100.0,
            t.per_fight(t.killed),
            t.per_fight(t.friends_lost)
        );
        if args.group.run.is_some() {
            println!("  {}", t.running());
        }
    }
    println!("({:.2} s)", started.elapsed().as_secs_f64());
    Ok(())
}

/// Every class against each number of enemies.
fn matrix(rules: &Rules, args: &Args, sim: &Simulation, (lo, hi): (u32, u32), started: Instant) -> Result<(), String> {
    let columns: Vec<String> = (lo..=hi).map(|n| n.to_string()).collect();
    table(rules, args, "enemies", &columns, started, |class| {
        (lo..=hi).map(|n| spec(args, sim, class, n)).collect()
    })
}

/// Every class against a plain pair, and against each trade beside a plain
/// fighter (`--foes`: beside more of them).
fn trades(rules: &Rules, args: &Args, sim: &Simulation, started: Instant) -> Result<(), String> {
    let (_, count) = args.group.foes.unwrap_or((2, 2));
    let ids = rules.mob_trades.trades.iter().map(|t| t.id.clone());
    let columns: Vec<String> = std::iter::once("plain".to_string()).chain(ids).collect();
    table(rules, args, &format!("{count} enemies"), &columns, started, |class| {
        let plain = spec(args, sim, class, count)?;
        Ok(columns.iter().enumerate().map(|(i, id)| {
            let mut s = plain.clone();
            if let FoeKind::Family { trade, .. } = &mut s.foes[0].kind {
                *trade = (i > 0).then(|| id.clone());
            }
            s
        }).collect())
    })
}

/// A row for every class with the fights `of` it, one to a column.
fn table(
    rules: &Rules,
    args: &Args,
    corner: &str,
    columns: &[String],
    started: Instant,
    of: impl Fn(&str) -> Result<Vec<Skirmish>, String> + Sync,
) -> Result<(), String> {
    let classes: Vec<&String> = rules.classes.keys().collect();
    let rows = each(&classes, |class| {
        of(class)?.iter().map(|s| tally(rules, s, args.runs)).collect::<Result<Vec<_>, String>>()
    });
    let runs = args.group.run.is_some();
    print!("{corner:14}");
    columns.iter().for_each(|c| print!("{c:>20}"));
    println!();
    for (class, row) in classes.iter().zip(rows) {
        print!("{class:14}");
        for t in row? {
            print!("{:>20}", t.cell(runs));
        }
        println!();
    }
    let what = if runs {
        "how often they ran, how often that saved them, how far it was"
    } else {
        "fights won, how long one took, health left of those won"
    };
    println!("({what}; {} fights each, {:.2} s)", args.runs, started.elapsed().as_secs_f64());
    Ok(())
}

/// `f` of every item, shared out over the cores, in order.
pub fn each<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut out: Vec<(usize, R)> = std::thread::scope(|sc| {
        let work = || {
            let mut mine = Vec::new();
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(item) = items.get(i) else { return mine };
                mine.push((i, f(item)));
            }
        };
        let hands: Vec<_> = (0..cores.min(items.len())).map(|_| sc.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a simulation thread panicked")).collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}
