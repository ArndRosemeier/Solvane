//! The cheat menu's Library (Arnd 2026-12-11: "a library tab ... Items:
//! listing all non procedural named items with stats, Mobs: List all mobs,
//! Abilities: List all abilities and spells with their stat row").
//!
//! Every table is built from the loaded rules (`data/*.json`) when the game
//! starts, so it is always what the game itself plays with: nothing to keep
//! up to date by hand. Engine-free (the window is `cheat_ui.rs`).

use crate::item_view::{rarity_name, slot_kind, stat_line};
use solvane_rules::data::{Ability, Amount, Effects, Periodic, Rank, TargetKind, Who};
use solvane_rules::Rules;

/// A table: column titles with their widths (design units) and rows of
/// cells, one per column.
#[derive(Clone, Debug, Default)]
pub struct Table {
    pub columns: Vec<(&'static str, f32)>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    fn new(columns: &[(&'static str, f32)]) -> Table {
        Table {
            columns: columns.to_vec(),
            rows: vec![],
        }
    }

    fn push(&mut self, row: Vec<String>) {
        debug_assert_eq!(row.len(), self.columns.len());
        self.rows.push(row);
    }

    /// Total width of the columns.
    pub fn width(&self) -> f32 {
        self.columns.iter().map(|c| c.1).sum()
    }

    /// Rows whose cells contain `filter` (any case); all rows when empty.
    pub fn matching(&self, filter: &str) -> Vec<usize> {
        let f = filter.trim().to_lowercase();
        (0..self.rows.len())
            .filter(|i| f.is_empty() || self.rows[*i].iter().any(|c| c.to_lowercase().contains(&f)))
            .collect()
    }
}

/// The three tables.
pub struct Library {
    pub items: Table,
    pub mobs: Table,
    pub abilities: Table,
}

impl Library {
    pub fn build(rules: &Rules) -> Library {
        Library {
            items: items(rules),
            mobs: mobs(rules),
            abilities: abilities(rules),
        }
    }
}

fn num(v: f32) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

fn rank_name(r: Rank) -> String {
    format!("{r:?}")
}

/// The named (seeded) items: boss drops and relic stages with a fixed name
/// and fixed lines. Their few procedural affixes are listed as "random".
pub fn items(rules: &Rules) -> Table {
    let mut t = Table::new(&[
        ("Name", 300.0),
        ("Slot", 120.0),
        ("Rarity", 100.0),
        ("iLvl", 50.0),
        ("Req", 50.0),
        ("Weapon", 210.0),
        ("Armor", 70.0),
        ("Fixed stats", 460.0),
        ("Random", 150.0),
        ("Material", 200.0),
        ("Signature", 220.0),
        ("From", 220.0),
    ]);
    for sd in &rules.loot.seeded_items {
        let source =
            (rules.boss(&sd.source).map(|b| b.name.clone())).unwrap_or_else(|_| sd.source.clone());
        let random = match (sd.prefixes, sd.suffixes) {
            (0, 0) => "none".to_string(),
            (p, s) => format!("{p} prefix, {s} suffix"),
        };
        let named = solvane_rules::LootSource::Seeded { id: &sd.id };
        match rules.loot(&named, 1).and_then(|d| d.one()) {
            Ok(item) => {
                let fixed: Vec<String> = (item.lines.iter())
                    .filter(|l| matches!(l.source.as_str(), "implicit" | "minor" | "locked"))
                    .flat_map(|l| l.stats.iter().map(|(s, v)| stat_line(rules, *s, *v)))
                    .collect();
                let weapon = item.weapon.as_ref().map_or(String::new(), |w| {
                    format!("{} dps, {:.1} s, {:?}", num(w.dps), w.delay, w.damage_type)
                });
                t.push(vec![
                    sd.name.clone(),
                    slot_kind(item.slot).to_string(),
                    rarity_name(sd.rarity).to_string(),
                    sd.ilvl.to_string(),
                    item.required_level.to_string(),
                    weapon,
                    if item.armor > 0.0 {
                        num(item.armor)
                    } else {
                        String::new()
                    },
                    fixed.join(", "),
                    random,
                    sd.material.clone(),
                    sd.signature.clone(),
                    source,
                ]);
            }
            Err(e) => {
                let mut row = vec![String::new(); t.columns.len()];
                row[0] = sd.name.clone();
                row[7] = format!("cannot be made: {e}");
                row[11] = source;
                t.push(row);
            }
        }
    }
    t
}

/// Every mob of the bestiary: creatures (with their level range) and named
/// bosses. Health is the Standard difficulty's at the lowest and highest level.
pub fn mobs(rules: &Rules) -> Table {
    let mut t = Table::new(&[
        ("Name", 260.0),
        ("Id", 230.0),
        ("Kind", 70.0),
        ("Family", 160.0),
        ("Rank", 90.0),
        ("Level", 70.0),
        ("Health", 120.0),
        ("Weapon dps", 110.0),
        ("Faction", 160.0),
        ("Where", 400.0),
    ]);
    let sheet =
        |family: &str, rank: Rank, level: u32| rules.mob_sheet(family, rank, level, "normal").ok();
    for c in &rules.bestiary.creatures {
        let (lo, hi) = (
            sheet(&c.family, c.rank, c.levels[0]),
            sheet(&c.family, c.rank, c.levels[1]),
        );
        let range = |f: &dyn Fn(&solvane_rules::sheet::Sheet) -> f32| match (&lo, &hi) {
            (Some(a), Some(b)) if c.levels[0] != c.levels[1] => {
                format!("{}-{}", num(f(a)), num(f(b)))
            }
            (Some(a), _) => num(f(a)),
            _ => "?".into(),
        };
        let mut wher = c.r#where.join(", ");
        if c.night_only {
            wher.push_str(" (night)");
        }
        t.push(vec![
            c.name.clone(),
            c.id.clone(),
            "creature".into(),
            family_name(rules, &c.family),
            rank_name(c.rank),
            if c.levels[0] == c.levels[1] {
                c.levels[0].to_string()
            } else {
                format!("{}-{}", c.levels[0], c.levels[1])
            },
            range(&|s| s.max_hp),
            range(&|s| s.weapon_dps),
            c.faction.clone().unwrap_or_default(),
            wher,
        ]);
    }
    for b in &rules.bestiary.bosses {
        let s = rules.boss_sheet(&b.id, "normal").ok();
        let wher = [b.dungeon.clone(), b.zone.clone(), Some(b.place.clone())]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");
        t.push(vec![
            b.name.clone(),
            b.id.clone(),
            "boss".into(),
            family_name(rules, &b.family),
            rank_name(b.rank),
            b.level.to_string(),
            s.as_ref().map_or("?".into(), |s| num(s.max_hp)),
            s.as_ref().map_or("?".into(), |s| num(s.weapon_dps)),
            b.faction.clone().unwrap_or_default(),
            wher,
        ]);
    }
    t
}

fn family_name(rules: &Rules, id: &str) -> String {
    (rules.mobs.families.iter())
        .find(|f| f.id == id)
        .map_or_else(|| id.to_string(), |f| f.name.clone())
}

/// Every ability and spell: the classes', the GM's, the mob families', the
/// bosses' and the pets', one stat row each.
pub fn abilities(rules: &Rules) -> Table {
    let mut t = Table::new(&[
        ("Who", 140.0),
        ("Name", 250.0),
        ("Lvl", 45.0),
        ("Kind", 70.0),
        ("Cast", 60.0),
        ("Cooldown", 135.0),
        ("Cost at unlock", 160.0),
        ("Range", 70.0),
        ("Target", 105.0),
        ("Area", 120.0),
        ("Effects", 900.0),
        ("Id", 240.0),
    ]);
    let mut add = |who: &str, a: &Ability| {
        let cost: Vec<String> = (a.costs.iter())
            .map(|c| {
                let c = rules.combat.cost_at(a, c, a.level);
                let mut s = String::new();
                if c.amount != 0.0 {
                    s.push_str(&num(c.amount));
                }
                if c.pct_of_max != 0.0 {
                    if !s.is_empty() {
                        s.push_str(" + ");
                    }
                    s.push_str(&format!("{}%", num(c.pct_of_max * 100.0)));
                }
                format!("{s} {:?}", c.resource)
            })
            .collect();
        let area = a.aoe.as_ref().map_or(String::new(), |x| {
            if x.targets > 0 {
                format!("{} m, {} targets", num(x.radius), x.targets)
            } else {
                format!("{} m", num(x.radius))
            }
        });
        let shared = a.effects.cooldowns.iter().any(|cd| cd.reduce < 0.);
        let mut effects = effects_text(&a.effects);
        if a.requires_pet() {
            effects = format!("Requires a living pet. {effects}");
        } else if a.effects.summon.is_some() && !a.description.is_empty() {
            effects = format!("{effects}. {}", a.description);
        }
        t.push(vec![
            who.to_string(),
            a.name.clone(),
            a.level.to_string(),
            if a.spell { "spell" } else { "skill" }.into(),
            if a.cast > 0.0 {
                format!("{} s", num(a.cast))
            } else {
                "instant".into()
            },
            if shared {
                format!("{} s shared", num(a.cooldown))
            } else if a.cooldown > 0.0 {
                format!("{} s", num(a.cooldown))
            } else {
                String::new()
            },
            cost.join(", "),
            if a.range > 0.0 {
                format!("{} m", num(a.range))
            } else {
                String::new()
            },
            match a.target {
                TargetKind::Enemy => "enemy",
                TargetKind::Ally => "friend or self",
                TargetKind::Caster if a.requires_pet() => {
                    if a.effects.statuses.iter().any(|s| s.on == Who::Caster) {
                        "self + pet"
                    } else {
                        "pet"
                    }
                }
                TargetKind::Caster => "self",
            }
            .into(),
            area,
            effects,
            a.id.clone(),
        ]);
    };
    for c in rules.classes.values() {
        for a in &c.abilities {
            add(&c.name, a);
        }
    }
    for a in &rules.gm.abilities {
        add("GM", a);
    }
    for f in &rules.mobs.families {
        for a in &f.abilities {
            add(&format!("{} (mob)", f.name), a);
        }
    }
    for b in &rules.bestiary.bosses {
        for a in &b.abilities {
            add(&format!("{} (boss)", b.name), a);
        }
    }
    for p in &rules.mobs.pets {
        for a in &p.abilities {
            add(&format!("{} (pet)", p.name), a);
        }
    }
    t
}

fn amount(a: &Amount) -> String {
    let mut parts = vec![];
    if a.weapon != 0.0 {
        parts.push(format!("{}% weapon", num(a.weapon * 100.0)));
    }
    if a.spell != 0.0 {
        parts.push(format!("{} x spell", num_2(a.spell)));
    }
    if a.max_hp_pct != 0.0 {
        parts.push(format!("{}% max hp", num(a.max_hp_pct * 100.0)));
    }
    if a.flat != 0.0 {
        parts.push(num(a.flat));
    }
    if parts.is_empty() {
        "0".into()
    } else {
        parts.join(" + ")
    }
}

fn num_2(v: f32) -> String {
    format!("{v:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

fn who(w: &Who) -> String {
    match w {
        Who::Target => String::new(),
        other => format!(" on {}", format!("{other:?}").to_lowercase()),
    }
}

/// One line for what an ability does.
pub fn effects_text(e: &Effects) -> String {
    let mut out = vec![];
    if let Some(d) = &e.damage {
        let hits = if d.hits > 1 {
            format!(" x{}", d.hits)
        } else {
            String::new()
        };
        if d.use_pet_damage_type {
            out.push(format!(
                "{} damage{hits} matching the pet ({:?} without one)",
                amount(&d.amount),
                d.dtype
            ));
        } else {
            out.push(format!("{} {:?} damage{hits}", amount(&d.amount), d.dtype));
        }
    }
    if let Some(h) = &e.heal {
        let threat = if h.no_threat { ", no threat" } else { "" };
        out.push(format!("heal {}{}{threat}", amount(&h.amount), who(&h.on)));
    }
    for s in &e.statuses {
        let mut p = vec![];
        if s.toggle {
            p.push("toggle".to_string());
        } else if s.duration > 0.0 {
            p.push(format!("{} s", num(s.duration)));
        }
        if let Some(cc) = &s.cc {
            p.push(format!("{cc:?}").to_lowercase());
        }
        for m in &s.mods {
            p.push(format!("{:?} {:+}", m.stat, m.value));
        }
        match &s.periodic {
            Some(Periodic::Damage { total, dtype, .. }) => {
                p.push(format!("{} {dtype:?} over time", amount(total)))
            }
            Some(Periodic::Heal { total, .. }) => {
                p.push(format!("heal {} over time", amount(total)))
            }
            Some(other) => p.push(format!("{other:?}").chars().take(40).collect()),
            None => {}
        }
        if let Some(a) = &s.absorb {
            p.push(format!("absorb {}", amount(a)));
        }
        out.push(format!("{}{} ({})", s.id, who(&s.on), p.join(", ")));
    }
    for r in &e.resources {
        out.push(format!("{:+} {:?}{}", r.amount, r.resource, who(&r.on)));
    }
    if e.threat.is_some() {
        out.push("threat".into());
    }
    if e.interrupt {
        out.push("interrupt".into());
    }
    if e.movement.is_some() {
        out.push("movement".into());
    }
    if let Some(c) = &e.cleanse {
        let count = c.limit.map_or(String::new(), |n| format!("{n} "));
        out.push(format!("cleanse {count}{}", c.tags.join("/")));
    }
    if let Some(s) = &e.summon {
        out.push(format!("summon {s}"));
    }
    if e.cooldowns.iter().any(|cd| cd.reduce > 0.) {
        out.push("cooldowns".into());
    }
    if let Some(p) = &e.portal {
        out.push(format!("portal ({:?})", p.network).to_lowercase());
    }
    if e.switch {
        out.push("on/off".into());
    }
    out.join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    #[test]
    fn library_explains_summon_cost_and_pet_requirements() {
        let t = abilities(rules());
        let cells = |id: &str| {
            t.rows
                .iter()
                .find(|cells| cells.last().is_some_and(|s| s == id))
                .unwrap()
        };
        let water = cells("summon_water_elemental");
        assert_eq!(water[4], "3 s");
        assert!(water[5].is_empty());
        assert_eq!(water[6], "65 Mana");
        assert!(!water[10].contains("cooldown"));
        let row = |id: &str| cells(id).join(" ");
        assert!(row("mend_elemental").contains("Requires a living pet"));
        assert!(row("alacrity").contains("friend or self"), "an ally's haste, or the pet's");
        assert!(row("elemental_bastion").contains("self + pet"));
        assert!(row("elemental_bolt").contains("matching the pet (Fire without one)"));
    }

    /// The Library lists what the rules hold, every row complete.
    #[test]
    fn the_library_lists_every_named_item_mob_and_ability() {
        let r = rules();
        let lib = Library::build(r);
        assert_eq!(lib.items.rows.len(), r.loot.seeded_items.len());
        assert_eq!(
            lib.mobs.rows.len(),
            r.bestiary.creatures.len() + r.bestiary.bosses.len()
        );
        let class_abilities: usize = r.classes.values().map(|c| c.abilities.len()).sum();
        assert!(lib.abilities.rows.len() > class_abilities);
        for t in [&lib.items, &lib.mobs, &lib.abilities] {
            assert!(t.rows.iter().all(|row| row.len() == t.columns.len()));
        }
        assert!(
            lib.items
                .rows
                .iter()
                .all(|row| !row[7].starts_with("cannot")),
            "every named item can be made"
        );
        assert!(
            !lib.abilities.matching("fireball").is_empty()
                || !lib.abilities.matching("bolt").is_empty()
        );
    }
}
