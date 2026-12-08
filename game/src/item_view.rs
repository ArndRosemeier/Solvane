//! The view model of the inventory screen, the character sheet, the loot
//! window and item tooltips, built from the host's state (the UI reads,
//! never writes; it answers with `Intent::Item` and `Intent::Loot`).
//!
//! Engine-free: a co-op guest builds the same view from snapshots.

use crate::host::{Host, LOOT_RANGE_M};
use crate::intent::PlayerId;
use solvane_rules::data::{Attr, Rarity};
use solvane_rules::fight::UnitId;
use solvane_rules::inventory::{coin_text, ItemId, Loc, Stack, Thing, PAPERDOLL};
use solvane_rules::items::{ItemStat, Slot};
use solvane_rules::loot::Item;
use solvane_rules::quests::{Wanted, QUEST_KIND};
use solvane_rules::Rules;

/// Chapter 06 nameplate colours (sRGB) by rarity.
pub fn rarity_rgb(r: Rarity) -> [u8; 3] {
    match r {
        Rarity::Common => [0xD8, 0xD4, 0xCC],
        Rarity::Uncommon => [0x6F, 0xB5, 0x6E],
        Rarity::Rare => [0x5D, 0x9C, 0xEC],
        Rarity::Exquisite => [0xB3, 0x7F, 0xEB],
        Rarity::Mythic => [0xE6, 0xA8, 0x32],
    }
}

pub fn rarity_name(r: Rarity) -> &'static str {
    match r {
        Rarity::Common => "Common",
        Rarity::Uncommon => "Uncommon",
        Rarity::Rare => "Rare",
        Rarity::Exquisite => "Exquisite",
        Rarity::Mythic => "Mythic",
    }
}

/// The paperdoll's labels, by paperdoll index.
pub fn slot_label(i: usize) -> &'static str {
    match PAPERDOLL.get(i) {
        Some(Slot::MainHand) => "Main hand",
        Some(Slot::OffHand) => "Off hand",
        Some(Slot::Ranged) => "Ranged",
        Some(Slot::Head) => "Head",
        Some(Slot::Shoulders) => "Shoulders",
        Some(Slot::Chest) => "Chest",
        Some(Slot::Wrists) => "Wrists",
        Some(Slot::Hands) => "Hands",
        Some(Slot::Waist) => "Waist",
        Some(Slot::Legs) => "Legs",
        Some(Slot::Feet) => "Feet",
        Some(Slot::Neck) => "Neck",
        Some(Slot::Ring) => "Ring",
        Some(Slot::Trinket) => "Trinket",
        Some(Slot::Cloak) => "Cloak",
        Some(Slot::LightSource) => "Light",
        Some(Slot::ClassFocus) => "Focus",
        Some(Slot::MountTack) => "Tack",
        _ => "",
    }
}

fn slot_kind(s: Slot) -> &'static str {
    match s {
        Slot::TwoHand => "Two hands",
        Slot::Ring => "Finger",
        other => slot_label(PAPERDOLL.iter().position(|p| *p == other).unwrap_or(99)),
    }
}

/// One line of a tooltip and its palette style (`tip`, `quiet`, `good`, `bad`).
pub type Line = (String, &'static str);

/// A thing as the screens show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub id: ItemId,
    pub name: String,
    /// Item base (its icon is named after it), or the goods id.
    pub icon: String,
    pub rarity: Option<Rarity>,
    pub count: u32,
    /// The tooltip, compared with what is worn in its slot.
    pub lines: Vec<Line>,
    /// Better than what is worn and usable now.
    pub upgrade: bool,
    /// Where it can be worn (a paperdoll index), for highlighting slots while dragged.
    pub wear: Vec<u8>,
    pub broken: bool,
    /// A quest takes it (one under way, or one not taken yet): marked, so
    /// the player thinks of its giver before selling it.
    pub quest: bool,
}

/// The inventory screen.
#[derive(Clone, Debug, PartialEq)]
pub struct InventoryView {
    pub name: String,
    pub subtitle: String,
    /// Paperdoll index -> what is worn there.
    pub worn: Vec<Option<Card>>,
    /// Carrying cells in order (satchel, then bags).
    pub cells: Vec<(Loc, Option<Card>)>,
    pub coin: String,
    /// The character sheet: (name, value) pairs, in order.
    pub stats: Vec<(String, String)>,
    /// Loot within reach.
    pub loot: Option<LootView>,
}

/// The loot window of one corpse.
#[derive(Clone, Debug, PartialEq)]
pub struct LootView {
    pub corpse: u32,
    pub title: String,
    pub things: Vec<Card>,
}

fn pct_name(name: &str) -> (bool, &str) {
    match name.strip_suffix(" %") {
        Some(n) => (true, n),
        None => (false, name),
    }
}

fn stat_line(rules: &Rules, s: ItemStat, v: f32) -> String {
    let def = &rules.items.stats[&s];
    let (pct, name) = pct_name(&def.name);
    let num = if def.decimals == 0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    };
    if pct {
        format!("+{num}% {name}")
    } else {
        format!("+{num} {name}")
    }
}

/// Tooltip lines of `item` for a wearer of `class` at `level`, compared with `worn`.
pub fn item_lines(
    rules: &Rules,
    item: &Item,
    durability: f32,
    class: &str,
    level: u32,
    worn: Option<&Item>,
) -> Vec<Line> {
    let mut out: Vec<Line> = vec![];
    let base = rules.base(&item.base).ok();
    let mut head = format!("{} · {}", rarity_name(item.rarity), slot_kind(item.slot));
    if let Some(b) = base {
        if let Some(w) = b.armor_weight {
            head += &format!(" · {w:?}");
        } else if b.weapon.is_some() || b.shield.is_some() {
            head += &format!(" · {}", capital(&b.kind));
        }
    }
    out.push((head, "quiet"));
    if let Some(w) = &item.weapon {
        out.push((
            format!("{:.0}–{:.0} damage · {:.1} s", w.min, w.max, w.delay),
            "tip",
        ));
        out.push((format!("{:.1} damage per second", w.dps), "tip"));
    }
    if item.armor > 0.0 {
        out.push((format!("{:.0} armour", item.armor), "tip"));
    }
    // A shield's size: how often it blocks next to a kite shield (said only when it differs).
    let size = item.block / 0.18 - 1.0;
    if item.block > 0.0 && size.abs() >= 0.05 {
        let (pct, how) = (size.abs() * 100.0, if size > 0.0 { "more" } else { "less" });
        out.push((
            format!("Blocks {pct:.0}% {how} often than a kite shield"),
            "quiet",
        ));
    }
    for (s, v) in &item.stats {
        out.push((stat_line(rules, *s, *v), "tip"));
        // An attribute is worth something different to every class: say what, for this one.
        if let Some(w) = worth_text(rules, class, level, *s, *v) {
            out.push((w, "quiet"));
        }
    }
    // A weapon the class is less practised with hits weaker (fixed class skills).
    if let Some(b) = base.filter(|b| b.weapon.is_some()) {
        if let Some(sk) = rules.progression.skills.weapon_skill(Some(&b.kind)) {
            let v = rules
                .class(class)
                .ok()
                .and_then(|c| c.skills.get(sk).copied());
            if let Some(v) = v.filter(|v| *v > 0.0 && *v < 1.0) {
                let name = rules
                    .progression
                    .skills
                    .list
                    .iter()
                    .find(|x| x.id == sk)
                    .map_or(sk, |x| x.name.as_str());
                out.push((format!("Your skill: {name} ×{v:.2}"), "quiet"));
            }
        }
    }
    if let Some(a) = &item.aspect {
        let name = rules
            .loot
            .aspects
            .iter()
            .find(|x| &x.id == a)
            .map_or(a.as_str(), |x| x.name.as_str());
        out.push((format!("Aspect: {name}"), "good"));
    }
    if item.magic {
        out.push(("Silvered: bites spirits and outsiders".into(), "quiet"));
    }
    let max = rules.items.durability.max;
    if durability < max {
        let st = if durability <= rules.items.durability.broken_at {
            "bad"
        } else {
            "quiet"
        };
        out.push((format!("Durability {durability:.0} / {max:.0}"), st));
    }
    if let Some(b) = base {
        if !rules.can_use(class, b).unwrap_or(false) {
            out.push(("Your class cannot use this".into(), "bad"));
        }
    }
    if item.required_level > 1 {
        let st = if item.required_level > level {
            "bad"
        } else {
            "quiet"
        };
        out.push((format!("Requires level {}", item.required_level), st));
    }
    let sells = (item.value as f32 * rules.economy.sell_ratio).round() as u64;
    out.push((format!("Sells for {}", coin_text(sells.max(1))), "quiet"));
    if let Some(w) = worn {
        if w != item {
            out.push(("Compared with what you wear:".into(), "quiet"));
            let mut diffs: Vec<(String, f32, bool)> = vec![];
            let dps = |i: &Item| i.weapon.as_ref().map_or(0.0, |w| w.dps);
            diffs.push(("damage per second".into(), dps(item) - dps(w), true));
            diffs.push(("armour".into(), item.armor - w.armor, false));
            let mut keys: Vec<ItemStat> =
                item.stats.keys().chain(w.stats.keys()).copied().collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                let d = item.stats.get(&k).copied().unwrap_or(0.0)
                    - w.stats.get(&k).copied().unwrap_or(0.0);
                let (_, name) = pct_name(&rules.items.stats[&k].name);
                diffs.push((name.to_string(), d, rules.items.stats[&k].decimals > 0));
            }
            for (name, d, frac) in diffs {
                if d.abs() < 0.05 {
                    continue;
                }
                let n = if frac {
                    format!("{:+.1}", d)
                } else {
                    format!("{:+.0}", d)
                };
                if n == "+0" || n == "-0" {
                    continue;
                }
                out.push((format!("{n} {name}"), if d > 0.0 { "good" } else { "bad" }));
            }
        }
    }
    out
}

/// "  for you: +150 health, +8 attack power" for an attribute line.
fn worth_text(rules: &Rules, class: &str, level: u32, s: ItemStat, v: f32) -> Option<String> {
    let attr = match s {
        ItemStat::Str => Attr::Str,
        ItemStat::Dex => Attr::Dex,
        ItemStat::Res => Attr::Res,
        _ => return None,
    };
    let parts: Vec<String> = rules
        .attribute_worth(class, level, attr, v)
        .ok()?
        .into_iter()
        .filter(|(_, x)| x.abs() >= 0.0005)
        .map(|(d, x)| {
            if d.is_fraction() {
                format!("+{:.1}% {}", x * 100.0, d.name())
            } else {
                format!("+{x:.0} {}", d.name())
            }
        })
        .filter(|t| !t.starts_with("+0 ") && !t.starts_with("+0.0%"))
        .collect();
    (!parts.is_empty()).then(|| format!("  for you: {}", parts.join(", ")))
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Paperdoll indices where `slot` can be worn.
pub fn wear_indices(rules: &Rules, class: &str, slot: Slot) -> Vec<u8> {
    let dual = rules
        .items
        .class_use
        .get(class)
        .is_some_and(|c| c.dual_wield);
    PAPERDOLL
        .iter()
        .enumerate()
        .filter(|(_, p)| match (slot, **p) {
            (Slot::TwoHand, Slot::MainHand) => true,
            (Slot::MainHand, Slot::OffHand) => dual,
            (a, b) => a == b,
        })
        .map(|(i, _)| i as u8)
        .collect()
}

fn card(host: &Host, who: PlayerId, s: &Stack, upgrade: bool) -> Option<Card> {
    let rules = host.rules();
    let inv = host.inventory(who)?;
    let (class, level) = (&inv.owner.class, inv.owner.level);
    Some(match &s.thing {
        Thing::Gear(item) => {
            let worn_here = wear_indices(rules, class, item.slot)
                .into_iter()
                .filter_map(|i| inv.worn_at(i))
                .find(|w| w.id != s.id)
                .and_then(|w| w.thing.gear());
            let is_worn = inv.find(s.id).is_some_and(|l| matches!(l, Loc::Worn(_)));
            Card {
                id: s.id,
                name: item.name.clone(),
                icon: item.base.clone(),
                rarity: Some(item.rarity),
                count: 1,
                lines: item_lines(
                    rules,
                    item,
                    s.durability,
                    class,
                    level,
                    if is_worn { None } else { worn_here },
                ),
                upgrade,
                wear: wear_indices(rules, class, item.slot),
                broken: s.durability <= rules.items.durability.broken_at,
                quest: false,
            }
        }
        Thing::Goods(g) => {
            let wanted = (host.quests().zip(host.player(who)))
                .and_then(|(book, p)| book.wanted(&p.kit.quests, g));
            let only_quest = g.kind == QUEST_KIND;
            let mut lines: Vec<Line> = vec![];
            if !only_quest {
                lines.push((capital(&g.kind), "quiet"));
            }
            match &wanted {
                Some(Wanted::Now { title, have, need }) => {
                    lines.push((format!("Quest item: {title} ({have}/{need})"), "gold"));
                }
                Some(Wanted::Someone) => {
                    lines.push(("Quest item: someone is asking for these".into(), "gold"));
                    lines.push(("Ask around before you sell them".into(), "quiet"));
                }
                None if only_quest => lines.push(("Quest item".into(), "gold")),
                None => {}
            }
            lines.push(if only_quest {
                ("No vendor buys this".into(), "quiet")
            } else {
                let sells = (g.value as f32 * rules.economy.sell_ratio).round() as u64;
                (format!("Sells for {}", coin_text(sells.max(1))), "quiet")
            });
            Card {
                id: s.id,
                name: g.name.clone(),
                icon: g.id.clone(),
                rarity: None,
                count: s.count,
                lines,
                upgrade: false,
                wear: vec![],
                broken: false,
                quest: wanted.is_some() || only_quest,
            }
        }
        Thing::Bag(b) => Card {
            id: s.id,
            name: b.name.clone(),
            icon: "bag".into(),
            rarity: b.rarity,
            count: 1,
            lines: vec![(format!("Bag · {} slots", b.slots), "quiet")],
            upgrade: false,
            wear: vec![],
            broken: false,
            quest: false,
        },
    })
}

/// The character sheet from the player's fight sheet (what they really fight with).
fn sheet_stats(host: &Host, who: PlayerId) -> Vec<(String, String)> {
    let Some(p) = host.player(who) else {
        return vec![];
    };
    let f = host.fight();
    let s = f.unit(p.unit).sheet();
    let c = &host.rules().combat;
    let mitigation = s.armor / (s.armor + c.armor_c + c.armor_l * s.level as f32);
    let mut out = vec![];
    for (a, n) in [
        (Attr::Str, "Strength"),
        (Attr::Dex, "Dexterity"),
        (Attr::Res, "Resonance"),
    ] {
        out.push((
            n.to_string(),
            format!("{:.0}", s.attrs.get(&a).copied().unwrap_or(0.0)),
        ));
    }
    out.push(("Health".into(), format!("{:.0}", f.max_hp(p.unit))));
    out.push((
        "Armour".into(),
        format!("{:.0} ({:.0}%)", s.armor, mitigation * 100.0),
    ));
    out.push(("Weapon DPS".into(), format!("{:.1}", s.weapon_dps)));
    if s.attack_power > 0.0 {
        out.push(("Attack power".into(), format!("{:.0}", s.attack_power)));
    }
    if s.spell_power > 0.0 {
        out.push(("Spell power".into(), format!("{:.0}", s.spell_power)));
    }
    out.push(("Critical".into(), format!("{:.1}%", s.crit * 100.0)));
    out.push(("Dodge".into(), format!("{:.1}%", s.dodge * 100.0)));
    if s.parry > 0.0 {
        out.push(("Parry".into(), format!("{:.1}%", s.parry * 100.0)));
    }
    if s.block > 0.0 {
        out.push(("Block".into(), format!("{:.1}%", s.block * 100.0)));
    }
    out
}

/// The inventory screen of `who`, with the loot window of the corpse they
/// opened (`looting`, see [`crate::loot_click`]).
pub fn inventory(host: &Host, who: PlayerId, looting: Option<UnitId>) -> Option<InventoryView> {
    let rules = host.rules();
    let p = host.player(who)?;
    let inv = host.inventory(who)?;
    let ups = crate::host::upgrades(rules, inv);
    let worn = (0..PAPERDOLL.len() as u8)
        .map(|i| inv.worn_at(i).and_then(|s| card(host, who, s, false)))
        .collect();
    let cells = inv
        .cells()
        .into_iter()
        .map(|(l, s)| (l, s.and_then(|s| card(host, who, s, ups.contains(&l)))))
        .collect();
    let class = rules
        .class(&p.kit.class)
        .map(|c| c.name.clone())
        .unwrap_or_default();
    Some(InventoryView {
        name: p.name.clone(),
        subtitle: format!("{class} · level {}", p.kit.level),
        worn,
        cells,
        coin: coin_text(inv.coin()),
        stats: sheet_stats(host, who),
        loot: looting.and_then(|c| loot(host, who, c)),
    })
}

/// The loot window of `corpse`, while it holds loot for `who`.
pub fn loot(host: &Host, who: PlayerId, corpse: UnitId) -> Option<LootView> {
    let c = host
        .corpses()
        .find(|(u, c)| *u == corpse && c.owner == who)?
        .1;
    let rules = host.rules();
    let inv = host.inventory(who)?;
    let things = c
        .things
        .iter()
        .enumerate()
        .map(|(i, (t, n))| {
            let s = Stack {
                id: ItemId(u64::MAX - i as u64),
                thing: t.clone(),
                count: *n,
                durability: rules.items.durability.max,
            };
            let mut cd = card(host, who, &s, false).expect("the player exists");
            if let Thing::Gear(item) = t {
                let worn = wear_indices(rules, &inv.owner.class, item.slot)
                    .into_iter()
                    .find_map(|i| inv.worn_at(i).and_then(|w| w.thing.gear()));
                cd.lines = item_lines(
                    rules,
                    item,
                    s.durability,
                    &inv.owner.class,
                    inv.owner.level,
                    worn,
                );
            }
            cd
        })
        .collect();
    Some(LootView {
        corpse: corpse as u32,
        title: host.unit_name(corpse).to_string(),
        things,
    })
}

/// Loot can be opened within this distance.
pub const LOOT_WINDOW_M: f32 = LOOT_RANGE_M;
