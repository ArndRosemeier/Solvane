//! loot-sim: roll drops from the data files and read what comes out.
//!
//! ```text
//! loot-sim --level 20 --kills 10000                     # rarity mix, coin, wage per hour
//! loot-sim --level 29 --region ironspine --show 8       # print eight drops
//! loot-sim --level 30 --class warrior --rank boss --dungeon --show 5
//! loot-sim --item plate_head --rarity rare --ilvl 29 --region ironspine --seed 7
//! loot-sim --seeded torvald_crown --seed 3
//! loot-sim --wage                                        # wage curve vs. what loot pays
//! ```
//!
//! Options: --data DIR, --level, --rank, --mob FAMILY, --region, --lineage,
//! --dungeon, --class, --kills, --show N, --seed, --json, --item BASE
//! --rarity R --craft C --ilvl N, --seeded ID, --wage.

use solvane_rules::data::Rank;
use solvane_rules::items::ItemStat;
use solvane_rules::loot::rarity_name;
use solvane_rules::sheet::{parse_rank, parse_rarity};
use solvane_rules::{DropContext, Item, ItemSpec, Rules};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

fn stat_label(rules: &Rules, s: ItemStat) -> String {
    rules
        .items
        .stats
        .get(&s)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| format!("{s:?}"))
}

fn print_item(rules: &Rules, it: &Item) {
    let mut head = format!(
        "[{}] {}  (iLvl {}, req {}, {:?}",
        rarity_name(it.rarity),
        it.name,
        it.ilvl,
        it.required_level,
        it.slot
    );
    if it.armor > 0.0 {
        head += &format!(", {} AC", it.armor);
    }
    if it.block > 0.0 {
        head += &format!(", {:.0}% block", it.block * 100.0);
    }
    if let Some(w) = &it.weapon {
        head += &format!(
            ", {:.1} DPS, {:.1}s, {}-{} {:?}",
            w.dps, w.delay, w.min, w.max, w.damage_type
        );
    }
    if it.light_radius > 0.0 {
        head += &format!(", light {:.0} m", it.light_radius);
    }
    head += &format!(", {} stone, {} c", it.weight, it.value);
    if it.magic {
        head += ", Magic";
    }
    println!("{head})");
    let stats: Vec<String> = it
        .stats
        .iter()
        .map(|(k, v)| format!("+{v} {}", stat_label(rules, *k)))
        .collect();
    if !stats.is_empty() {
        println!("    {}", stats.join(", "));
    }
    if let Some(a) = &it.aspect {
        let name = rules
            .loot
            .aspects
            .iter()
            .find(|x| &x.id == a)
            .map(|x| x.name.as_str())
            .unwrap_or(a);
        println!(
            "    aspect: {name}{}",
            if it.socket { " + open Loom-Socket" } else { "" }
        );
    }
}

/// The wage curve against what loot pays per hour.
fn print_wage(rules: &Rules) {
    println!("level  wage c/h (curve)  loot pays c/h  diff");
    for l in [1, 5, 10, 20, 30, 40, 50, 60] {
        let paid = rules.expected_income_per_kill(l, Rank::Standard, "humanoid")
            * rules.economy.kills_per_hour as f64;
        let w = rules.wage(l);
        println!(
            "{l:5}  {w:16.0}  {paid:13.0}  {:+5.1}%",
            (w / paid - 1.0) * 100.0
        );
    }
}

fn make(rules: &Rules, source: &solvane_rules::LootSource, seed: u64) -> Result<Item, String> {
    rules.loot(source, seed).and_then(|d| d.one()).map_err(|e| e.to_string())
}

fn run() -> Result<(), String> {
    let mut data = solvane_base::repo::data().to_path_buf();
    let mut ctx = DropContext::new(20, Rank::Standard, "humanoid");
    let (mut kills, mut show, mut seed, mut json, mut wage) = (2000u32, 0usize, 1u64, false, false);
    let (mut item, mut rarity, mut craft, mut ilvl, mut seeded) = (None, None, None, None, None);
    let mut level_set = false;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("{a} needs a value"));
        let num = |s: String| {
            s.parse::<f64>()
                .map_err(|_| format!("`{s}` is not a number"))
        };
        match a.as_str() {
            "--data" => data = PathBuf::from(val()?),
            "--level" => {
                ctx.mob_level = num(val()?)? as u32;
                level_set = true;
            }
            "--rank" => ctx.rank = parse_rank(&val()?).map_err(|e| e.to_string())?,
            "--mob" => ctx.family = val()?,
            "--region" => ctx.region = Some(val()?),
            "--lineage" => ctx.lineage = Some(val()?),
            "--dungeon" => ctx.dungeon = true,
            "--class" => ctx.looter_class = Some(val()?),
            "--kills" => kills = num(val()?)? as u32,
            "--show" => show = num(val()?)? as usize,
            "--seed" => seed = num(val()?)? as u64,
            "--json" => json = true,
            "--item" => item = Some(val()?),
            "--rarity" => rarity = Some(parse_rarity(&val()?).map_err(|e| e.to_string())?),
            "--craft" => craft = Some(serde_json::from_value(val()?.into()).map_err(|e| e.to_string())?),
            "--ilvl" => ilvl = Some(num(val()?)? as u32),
            "--seeded" => seeded = Some(val()?),
            "--wage" => wage = true,
            "--help" | "-h" => {
                println!("see the comment at the top of sim/src/loot.rs");
                return Ok(());
            }
            _ => return Err(format!("unknown option `{a}`")),
        }
    }
    let rules = Rules::load(&data).map_err(|e| e.to_string())?;

    let one = |i: Item| {
        if json {
            println!("{}", serde_json::to_string_pretty(&i).unwrap_or_default());
        } else {
            print_item(&rules, &i);
        }
    };
    if let Some(id) = seeded {
        one(make(&rules, &solvane_rules::LootSource::Seeded { id: &id }, seed)?);
        return Ok(());
    }
    if let Some(base) = item {
        let spec = ItemSpec {
            base,
            craft,
            rarity: rarity.unwrap_or(solvane_rules::data::Rarity::Uncommon),
            ilvl: ilvl.unwrap_or(if level_set { ctx.mob_level } else { 20 }),
            region: ctx.region.clone(),
            lineage: ctx.lineage.clone(),
            quality: None,
            crafted: false,
            class: ctx.looter_class.clone(),
        };
        one(make(&rules, &solvane_rules::LootSource::Exact(&spec), seed)?);
        return Ok(());
    }
    if wage {
        print_wage(&rules);
        return Ok(());
    }

    let mut coin = 0u64;
    let mut trophy = 0u64;
    let mut items = 0u32;
    let mut sell = 0u64;
    let mut by_rarity: BTreeMap<&str, u32> = BTreeMap::new();
    let mut aspects = 0u32;
    let mut shown = 0usize;
    let mut drops = vec![];
    for k in 0..kills {
        let d = rules
            .loot(
                &solvane_rules::LootSource::Kill(&ctx),
                seed.wrapping_mul(1_000_003).wrapping_add(k as u64),
            )
            .map_err(|e| e.to_string())?;
        coin += d.coin;
        trophy += d.trophies.iter().sum::<u64>();
        for i in &d.items {
            items += 1;
            sell += (i.value as f64 * rules.economy.sell_ratio as f64) as u64;
            *by_rarity.entry(rarity_name(i.rarity)).or_insert(0) += 1;
            aspects += i.aspect.is_some() as u32;
            if shown < show && !json {
                print_item(&rules, i);
                shown += 1;
            }
        }
        if json && drops.len() < show {
            drops.push(d);
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&drops).unwrap_or_default()
        );
        return Ok(());
    }
    let kf = kills.max(1) as f64;
    let per_kill =
        (coin as f64 + trophy as f64 * rules.economy.sell_ratio as f64 + sell as f64) / kf;
    println!(
        "\n{kills} kills of L{} {:?} {}{}{}",
        ctx.mob_level,
        ctx.rank,
        ctx.family,
        ctx.region
            .as_ref()
            .map(|r| format!(" in {r}"))
            .unwrap_or_default(),
        if ctx.dungeon { " (dungeon)" } else { "" }
    );
    println!(
        "items {:.3}/kill ({} total), aspects {}, coin {:.0} c/kill, trophies {:.0} c/kill, sold items {:.0} c/kill",
        items as f64 / kf,
        items,
        aspects,
        coin as f64 / kf,
        trophy as f64 / kf,
        sell as f64 / kf
    );
    let mix: Vec<String> = by_rarity
        .iter()
        .map(|(r, n)| format!("{r} {:.1}%", 100.0 * *n as f64 / items.max(1) as f64))
        .collect();
    println!("rarity: {}", mix.join(", "));
    println!(
        "income {:.0} c/kill, {:.0} c/hour at {} kills/hour (wage curve {:.0})",
        per_kill,
        per_kill * rules.economy.kills_per_hour as f64,
        rules.economy.kills_per_hour,
        rules.wage(ctx.mob_level)
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
