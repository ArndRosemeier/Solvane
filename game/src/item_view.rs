//! The view model of the inventory screen, the character sheet, the loot
//! window and item tooltips, built from the host's state (the UI reads,
//! never writes; it answers with `Intent::Item` and `Intent::Loot`).
//!
//! Engine-free: a co-op guest builds the same view from snapshots.

use crate::host::{Host, Kit, DOOR_KEY};
use crate::intent::PlayerId;
use crate::loot_click::LootFrom;
use solvane_rules::augments::{AugmentDef, RuneMake};
use solvane_rules::data::{Ability, Attr, Rarity};
use solvane_rules::inventory::{coin_text, Goods, Inventory, ItemId, Loc, Stack, Thing, PAPERDOLL};
use solvane_rules::items::{ItemStat, Slot};
use solvane_rules::loot::{Craft, Item};
use solvane_rules::quests::Wanted;
use solvane_base::words::capital;
use solvane_rules::Rules;

/// [`rarity_rgb`] for the painter.
pub(crate) fn rarity_ink(r: Rarity) -> engine::egui::Color32 {
    let [r, g, b] = rarity_rgb(r);
    engine::egui::Color32::from_rgb(r, g, b)
}

/// Chapter 06 nameplate colours (sRGB) by rarity.
pub fn rarity_rgb(r: Rarity) -> [u8; 3] {
    match r {
        Rarity::Worn => [0xA6, 0x96, 0x84],
        Rarity::Common => [0xD8, 0xD4, 0xCC],
        Rarity::Uncommon => [0x6F, 0xB5, 0x6E],
        Rarity::Rare => [0x5D, 0x9C, 0xEC],
        Rarity::Exquisite => [0xB3, 0x7F, 0xEB],
        Rarity::Mythic => [0xE6, 0xA8, 0x32],
    }
}

pub fn rarity_name(r: Rarity) -> &'static str {
    match r {
        Rarity::Worn => "Worn",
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

pub(crate) fn slot_kind(s: Slot) -> &'static str {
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
    /// Better than what is worn or learned and usable now.
    pub upgrade: bool,
    /// Where it can be worn (a paperdoll index), for highlighting slots while dragged.
    pub wear: Vec<u8>,
    pub broken: bool,
    /// A quest takes it (one under way, or one not taken yet): marked, so
    /// the player thinks of its giver before selling it.
    pub quest: bool,
    /// An augment rune that fits an ability the player has: a click opens
    /// the augment book on it.
    pub set_rune: bool,
    /// An ability scroll the player can scribe now: a click scribes it.
    pub scribe: bool,
}

impl Card {
    pub(crate) fn is_rune(&self) -> bool {
        self.icon.starts_with(RUNE_ICON)
    }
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
    /// The bag slots, in order.
    pub bags: Vec<BagView>,
    pub coin: String,
    /// Strength, Cunning and Resonance, shown large over the sheet.
    pub attributes: Vec<AttrView>,
    /// The character sheet: (name, value) pairs, in order.
    pub stats: Vec<(String, String)>,
    /// Active equipment enchantments, with the slot each comes from.
    pub enchantments: Vec<String>,
    /// Who the class overview describes: class, people, level, difficulty.
    pub calling: (String, String, u32, solvane_rules::data::Challenge),
    /// The home stone in its reserved slot (`None`: none carried).
    pub home_stone: Option<HomeStoneView>,
    /// None until its quest is paid.
    pub dungeonometer: Option<DungeonometerView>,
    /// Whether the Loom-Key is forged.
    pub loom_key: bool,
}

/// Things in the bags the field guide has something to say about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BagNews {
    pub rune: bool,
    pub scroll: bool,
    pub upgrade: bool,
}

impl InventoryView {
    pub fn news(&self) -> BagNews {
        let mut news = BagNews::default();
        for card in self.cells.iter().filter_map(|(_, card)| card.as_ref()) {
            news.rune |= card.set_rune;
            news.scroll |= card.scribe;
            news.upgrade |= card.upgrade && !card.set_rune;
        }
        news
    }
}

/// One attribute on the character sheet: what it is now, what the
/// character has without gear, and what each point gives this class.
#[derive(Clone, Debug, PartialEq)]
pub struct AttrView {
    pub name: &'static str,
    pub value: f32,
    /// Without gear (class, people and level).
    pub natural: f32,
    /// Points count above this (`combat.json` attributes `baseline`).
    pub baseline: f32,
    /// What ten points give this class at this level ("+34 health").
    pub per_ten: Vec<String>,
}

/// The home stone's slot: how long it still rests, and its rules.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeStoneView {
    /// Seconds it still rests (0: ready).
    pub rest_s: f32,
    /// The full rest after a use and how long its doorway stays open
    /// (`world.json` bind.home_stone).
    pub rest_total_s: f32,
    pub open_s: f32,
}

/// The dungeonometer's slot: what it points at.
#[derive(Clone, Debug, PartialEq)]
pub struct DungeonometerView {
    /// What the picture shows that one stands before.
    pub before: Option<String>,
}

/// So near a picture the dungeonometer's slot says what it points at.
const NEEDLE_FEELS_M: f32 = 6.5;

/// The same of the dungeonometer.
pub const DUNGEONOMETER_ICON: &str = "icons/items/dungeonometer.webp";

pub const LOOM_KEY_ICON: &str = "icons/items/loom_key.webp";

/// The game icon of the home stone, relative to the skin folder.
pub const HOME_STONE_ICON: &str = "icons/items/home_stone.webp";

/// Columns and cell size of a grid of `n` cells that fits `w` × `h`: at
/// least `min_cols` columns, cells at most `max_cell`, as large as fit. More
/// bags make more columns of smaller cells rather than running off the window.
pub fn fit_grid(n: usize, w: f32, h: f32, gap: f32, min_cols: usize, max_cell: f32) -> (usize, f32) {
    let size = |cols: usize| {
        let rows = n.div_ceil(cols).max(1) as f32;
        ((w - gap * (cols - 1) as f32) / cols as f32)
            .min((h - gap * (rows - 1.0)) / rows)
            .min(max_cell)
    };
    let min_cols = min_cols.max(1);
    let (cols, cell) = (min_cols..=n.max(min_cols))
        .map(|c| (c, size(c)))
        .fold((min_cols, f32::MIN), |best, c| if c.1 > best.1 + 0.01 { c } else { best });
    (cols, cell.max(20.0))
}

/// One bag slot of the inventory screen.
#[derive(Clone, Debug, PartialEq)]
pub struct BagView {
    /// The bag worn there.
    pub card: Option<Card>,
    /// Its cells: indices into [`InventoryView::cells`].
    pub cells: std::ops::Range<usize>,
    /// How many of them hold something.
    pub used: usize,
}

/// The loot window of one corpse or cache.
#[derive(Clone, Debug, PartialEq)]
pub struct LootView {
    pub from: LootFrom,
    pub title: String,
    pub things: Vec<Card>,
    /// Corpse or cache index, or the stable item id for a personal ground drop.
    pub places: Vec<u64>,
}

fn pct_name(name: &str) -> (bool, &str) {
    match name.strip_suffix(" %") {
        Some(n) => (true, n),
        None => (false, name),
    }
}

pub(crate) fn stat_line(rules: &Rules, s: ItemStat, v: f32) -> String {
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

/// What a piece is called by how good it is: a plain one by how well it is made.
pub fn grade_name(rarity: Rarity, craft: Craft) -> &'static str {
    match (rarity, craft) {
        (Rarity::Common, Craft::Fine) => "Finely made",
        (Rarity::Common, Craft::Masterwork) => "Masterwork",
        _ => rarity_name(rarity),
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
    let mut head = format!("{} · {}", grade_name(item.rarity, item.craft), slot_kind(item.slot));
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
    // What the kind of thing does by itself (items.json `property`), plain items too.
    for (s, v) in &rules.item_property(item) {
        out.push((stat_line(rules, *s, *v), "tip"));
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
    if let Some(aspect) = rules.item_aspect(item) {
        out.push((format!("Enchantment: {}", aspect.name), "good"));
        out.extend(crate::spell_text::enchantment_lines(rules, aspect, level)
            .into_iter().map(|line| (line, "good")));
    }
    if item.magic {
        out.push(("Silvered: bites spirits and outsiders".into(), "quiet"));
    }
    if item.conjured {
        out.push((
            "Conjured: cannot be sold, banked or traded, and fades when you leave the world".into(),
            "quiet",
        ));
    }
    let max = rules.items.durability.max;
    if durability < max {
        let st = if !rules.items.durability.intact(durability) {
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
    let sells = rules.sell_price(item.value, 1, 0.0);
    out.push((format!("Sells for {}", coin_text(sells)), "quiet"));
    if let Some(w) = worn.filter(|w| *w != item) {
        compare(rules, item, [Some(w), None], &mut out);
    }
    out
}

/// Add up the live pieces being replaced, including an off-hand item displaced
/// by a two-hander. Show item values, before character-wide modifiers.
fn compare(rules: &Rules, item: &Item, pieces: [Option<&Item>; 2], out: &mut Vec<Line>) {
    let worn = || pieces.into_iter().flatten();
    for old in worn() {
        out.push((format!("Replacing {}", old.name), "quiet"));
    }
    let start = out.len();
    let mut delta = |name: &str, d: f32, frac: bool, pct: bool| {
        if d.abs() < if frac { 0.05 } else { 0.5 } { return; }
        let n = if frac { format!("{d:+.1}") } else { format!("{d:+.0}") };
        let suffix = if pct { "%" } else { "" };
        out.push((format!("{n}{suffix} {name}"), if d > 0.0 { "good" } else { "bad" }));
    };
    let dps = |i: &Item| i.weapon.as_ref().map_or(0.0, |w| w.dps);
    let mut weapon = dps(item);
    let mut stats = all_stats(rules, item);
    let mut block = item.block;
    for (i, old) in pieces.into_iter().enumerate() {
        let Some(old) = old else { continue };
        let scale = if i == 1 && old.slot == Slot::MainHand {
            rules.items.off_hand_weapon
        } else {
            1.
        };
        weapon -= dps(old) * scale;
        block -= old.block;
        for (k, v) in all_stats(rules, old) {
            *stats.entry(k).or_default() -= v;
        }
    }
    delta("damage per second", weapon, true, false);
    delta("base block", 100. * block, true, true);
    for (k, d) in stats {
        let def = &rules.items.stats[&k];
        let (pct, name) = pct_name(&def.name);
        delta(name, d, def.decimals > 0, pct);
    }
    let aspect = rules.item_aspect(item);
    for old in worn().filter_map(|i| rules.item_aspect(i)) {
        if aspect.is_none_or(|new| old.id != new.id) {
            out.push((format!("Lose {}", old.name), "bad"));
            if !old.description.is_empty() {
                out.push((old.description.clone(), "quiet"));
            }
        }
    }
    if let Some(new) = aspect {
        if !worn().filter_map(|i| rules.item_aspect(i)).any(|a| a.id == new.id) {
            out.push((format!("Gain {}", new.name), "good"));
        }
    }
    let silvered = pieces.into_iter().enumerate().any(|(i, old)| {
        old.is_some_and(|w| w.magic && (w.slot == Slot::TwoHand || (i == 0 && w.slot == Slot::MainHand)))
    });
    match (item.magic, silvered) {
        (true, false) => out.push(("Gain silvered attacks".into(), "good")),
        (false, true) => out.push(("Lose silvered attacks".into(), "bad")),
        _ => {}
    }
    if out.len() == start {
        out.push(("Same bonuses".into(), "quiet"));
    }
}

/// An item's rolled stats and its base's property together: everything it adds when worn.
fn all_stats(rules: &Rules, item: &Item) -> std::collections::BTreeMap<ItemStat, f32> {
    let mut all = item.stats.clone();
    *all.entry(ItemStat::Armor).or_default() += item.armor;
    for (s, v) in rules.item_property(item) {
        *all.entry(s).or_insert(0.0) += v;
    }
    all
}

/// "  for you: +150 health, +8 attack power" for an attribute line.
fn worth_text(rules: &Rules, class: &str, level: u32, s: ItemStat, v: f32) -> Option<String> {
    let attr = match s {
        ItemStat::Str => Attr::Str,
        ItemStat::Dex => Attr::Dex,
        ItemStat::Res => Attr::Res,
        _ => return None,
    };
    let parts = worth_parts(rules, class, level, attr, v);
    (!parts.is_empty()).then(|| format!("  for you: {}", parts.join(", ")))
}

/// What `points` of `attr` give `class` at `level`: "+150 health", "+0.4% dodge".
fn worth_parts(rules: &Rules, class: &str, level: u32, attr: Attr, points: f32) -> Vec<String> {
    let Ok(worth) = rules.attribute_worth(class, level, attr, points) else {
        return vec![];
    };
    worth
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
        .collect()
}

const RUNE_ICON: &str = "augment:";

/// A piece of gear's card icon, `<base>_t<metal>`: weapons and shields have a picture in every
/// metal they are made of, other gear one for its base ([`base_of_icon`]).
fn gear_icon(rules: &Rules, item: &Item) -> String {
    format!("{}_t{}", item.base, rules.tier_for(item.ilvl).tier)
}

/// The item base in a card icon of `gear_icon`; any other icon as it is.
pub fn base_of_icon(icon: &str) -> &str {
    match icon.rsplit_once("_t") {
        Some((base, tier)) if tier.parse::<u32>().is_ok() => base,
        _ => icon,
    }
}

/// The card icon of goods: what [`crate::item_icons::ItemIcons`] finds their picture by.
pub(crate) fn goods_icon(rules: &Rules, g: &Goods) -> String {
    if let Some(def) = rules.rune_augment(g) {
        return format!("{RUNE_ICON}{}", def.id);
    }
    if let Some((class, a)) = rules.scroll_ability(g) {
        return format!("scroll:{class}/{}", a.id);
    }
    // Every door's key has an id of its own.
    if g.kind == DOOR_KEY { DOOR_KEY.into() } else { g.id.clone() }
}

/// The picture of an augment rune's card icon (`augment:<id>`): its
/// augment's emblem; of an ability scroll's (`scroll:<class>/<id>`): the
/// ability's icon.
pub fn rune_icon(icon: &str) -> Option<String> {
    if let Some(a) = icon.strip_prefix("scroll:") {
        return Some(format!("icons/abilities/{a}.webp"));
    }
    icon.strip_prefix(RUNE_ICON)
        .map(|a| format!("icons/augments/{a}.webp"))
}

/// The icon of a kill trophy (`trophy_<family>`, `Rules::trophy`): its family's own
/// picture, `icons/items/trophy_<family>.webp`, so a pelt, a fang and a gear-scrap look apart.
/// `None` for an id that is not a trophy.
pub fn trophy_icon(id: &str) -> Option<String> {
    solvane_rules::inventory::trophy_family(id).map(|f| format!("icons/items/trophy_{f}.webp"))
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

/// The same scale on loose runes and the book. A binary cleanse improves
/// its surcharge, so a higher grade shows a lower number there.
pub(crate) fn rune_effect(d: &AugmentDef, (power, price): (f32, f32)) -> String {
    if d.grade_reduces_price() {
        format!("×{} surcharge", crate::spell_text::num(price))
    } else {
        format!("{}% power", crate::spell_text::num(power * 100.0))
    }
}

/// "Rune level 2 of 6". Higher foes leave higher rune levels; anybody may use any.
pub(crate) fn rune_level_line(rules: &Rules, make: RuneMake) -> String {
    format!("Rune level {} of {}", rules.rune_level(make), rules.top_rune_level())
}

pub(crate) fn rune_price(d: &AugmentDef, scale: f32) -> String {
    use crate::spell_text::num;
    let mut parts = vec![];
    if d.price.cast_s > 0.0 {
        parts.push(format!("+{} s cast", num(d.price.cast_s * scale)));
    }
    if d.price.cost_pct > 0.0 {
        parts.push(format!("+{}% cost", num(d.price.cost_pct * scale * 100.0)));
    }
    if d.price.regen_pct > 0.0 {
        parts.push(format!(
            "-{}% regen while summoned",
            num(d.price.regen_pct * scale * 100.0)
        ));
    }
    parts.join(" · ")
}

/// Which abilities of the player's class take a rune's augment: those they
/// have, those they can learn already, then those still to come with their
/// level, so a rune found early tells whether it is worth keeping. True when
/// one can take it now.
fn rune_fits(rules: &Rules, kit: &Kit, def: &AugmentDef) -> (Vec<Line>, bool) {
    let takes = rules.abilities_for(&kit.class, &def.id);
    let (reached, later): (Vec<&Ability>, Vec<&Ability>) =
        (takes.into_iter()).partition(|a| a.level <= kit.level);
    let (to_learn, now): (Vec<&Ability>, Vec<&Ability>) =
        (reached.into_iter()).partition(|a| kit.untrained.contains(&a.id));
    let names = |v: &[&Ability]| v.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ");
    let mut lines = vec![];
    if !now.is_empty() {
        lines.push((format!("Fits now: {}", names(&now)), "good"));
    }
    if !to_learn.is_empty() {
        lines.push((format!("Fits once learned: {}", names(&to_learn)), "tip"));
    }
    if !later.is_empty() {
        let v: Vec<String> = later.iter().map(|a| format!("{} {}", a.level, a.name)).collect();
        lines.push((format!("Fits later: level {}", v.join(", ")), "tip"));
    }
    (lines, !now.is_empty())
}

fn rune_card(rules: &Rules, kit: &Kit, g: &Goods, id: ItemId, count: u32) -> Option<Card> {
    let def = rules.rune_augment(g)?;
    let make = rules.rune_make(g)?;
    let grade = make.grade;
    let can = rules.usable_rune(&kit.class, g);
    let (fits, now) = rune_fits(rules, kit, def);
    let factors = rules.rune_factors(def, 1, make);
    let mut lines: Vec<Line> = vec![(
        format!("{} · {}", rarity_name(grade), rune_effect(def, factors)),
        "quiet",
    )];
    lines.push((rune_level_line(rules, make), "quiet"));
    lines.push((format!("Base effect · {}", def.text), "tip"));
    lines.push((format!("Rank I · {}", rune_price(def, factors.1)), "quiet"));
    lines.extend(fits);
    lines.push(match &can {
        Ok(_) if now => ("Click to set it into an ability (K)".into(), "gold"),
        Ok(_) => ("You have no ability for it yet".into(), "bad"),
        Err(why) => (why.clone(), "bad"),
    });
    lines.push(("One ability at a time, one point; taken out, it comes back".into(), "quiet"));
    let sells = rules.sell_price(g.value, 1, 0.0);
    lines.push((format!("Sells for {}", coin_text(sells)), "quiet"));
    Some(Card {
        id,
        name: g.name.clone(),
        icon: goods_icon(rules, g),
        rarity: Some(grade),
        count,
        lines,
        upgrade: false,
        wear: vec![],
        broken: false,
        quest: false,
        set_rune: can.is_ok() && now,
        scribe: false,
    })
}

/// A quest preview, a drop and a carried item all use this same card.
/// Only a piece already on the paperdoll omits the equip comparison.
pub(crate) fn gear_card(
    rules: &Rules,
    inv: &Inventory,
    item: &Item,
    id: ItemId,
    durability: f32,
    upgrade: bool,
    equipped: bool,
) -> Card {
    let owner = &inv.owner;
    let mut lines = item_lines(rules, item, durability, &owner.class, owner.level, None);
    if !equipped {
        let pieces = inv.replaced_by(item.slot);
        if pieces[0].is_none() {
            lines.push((format!("{} slot empty", slot_kind(item.slot)), "quiet"));
        }
        let live = pieces.map(|stack| {
            let stack = stack?;
            let old = stack.thing.gear()?;
            if !rules.items.durability.intact(stack.durability) {
                lines.push((format!("Replacing {} (broken)", old.name), "quiet"));
                None
            } else {
                Some(old)
            }
        });
        if live.iter().any(Option::is_some) {
            compare(rules, item, live, &mut lines);
        }
    }
    Card {
        id,
        name: item.name.clone(),
        icon: gear_icon(rules, item),
        rarity: Some(item.rarity),
        count: 1,
        lines,
        upgrade,
        wear: wear_indices(rules, &owner.class, item.slot),
        broken: !rules.items.durability.intact(durability),
        quest: false,
        set_rune: false,
        scribe: false,
    }
}

fn card(host: &Host, who: PlayerId, s: &Stack, upgrade: bool) -> Option<Card> {
    let rules = host.rules();
    let inv = host.inventory(who)?;
    Some(match &s.thing {
        Thing::Gear(item) => {
            let equipped = inv.find(s.id).is_some_and(|l| matches!(l, Loc::Worn(_)));
            gear_card(rules, inv, item, s.id, s.durability, upgrade, equipped)
        }
        Thing::Goods(g) if rules.rune_augment(g).is_some() => {
            rune_card(rules, &host.player(who)?.kit, g, s.id, s.count)?
        }
        Thing::Goods(g) if rules.scroll_ability(g).is_some() => {
            let (sclass, a) = rules.scroll_ability(g).expect("checked");
            let can = host.can_scribe(who, g);
            let word = (rules.scroll_name(sclass).split_whitespace().next()).unwrap_or("Scroll");
            let mut lines: Vec<Line> = vec![(
                format!("{word}: level {} {} ability", a.level, capital(sclass)),
                "quiet",
            )];
            // What it teaches, in the words of the augment book and the hall master.
            let sheet = host.player(who).map(|p| host.fight().unit(p.unit).sheet());
            let d = crate::spell_text::ability_details(rules, a, sheet);
            if d.planned {
                lines.push(("Not in the game yet: using it does nothing for now".into(), "bad"));
                lines.push((d.description.clone(), "quiet"));
            }
            for l in &d.lines {
                lines.push((format!("{l}."), "good"));
            }
            lines.push(match &can {
                Ok(()) => ("Click to scribe it: you learn it".into(), "gold"),
                Err(why) => (why.clone(), "bad"),
            });
            let sells = (g.value as f32 * rules.economy.sell_ratio).round() as u64;
            lines.push((format!("Sells for {}", coin_text(sells.max(1))), "quiet"));
            Card {
                id: s.id,
                name: g.name.clone(),
                icon: goods_icon(rules, g),
                rarity: None,
                count: s.count,
                lines,
                upgrade: false,
                wear: vec![],
                broken: false,
                quest: false,
                set_rune: false,
                scribe: can.is_ok(),
            }
        }
        Thing::Goods(g) => {
            let wanted = (host.quests().zip(host.player(who)))
                .and_then(|(book, p)| book.wanted(&p.kit.quests, g));
            let only_quest = s.thing.quest_only();
            let key = g.kind == DOOR_KEY;
            let mut lines: Vec<Line> = vec![];
            if key {
                lines.push(("Opens its door for the whole party".into(), "quiet"));
            } else if !only_quest {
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
            if only_quest {
                lines.push(("No vendor buys this".into(), "quiet"));
            } else if !key {
                let sells = rules.sell_price(g.value, 1, 0.0);
                lines.push((format!("Sells for {}", coin_text(sells)), "quiet"));
            }
            Card {
                id: s.id,
                name: g.name.clone(),
                icon: goods_icon(rules, g),
                rarity: None,
                count: s.count,
                lines,
                upgrade: false,
                wear: vec![],
                broken: false,
                quest: wanted.is_some() || only_quest,
                set_rune: false,
                scribe: false,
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
            set_rune: false,
            scribe: false,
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
    let mut lines = crate::spell_text::sheet_lines(host.rules(), s, f.max_hp(p.unit));
    // How far they notice things, against ordinary cunning for their level.
    if let Some(eyes) = host.eyes(who) {
        lines.push(("Perception".into(), format!("{:.0}%", eyes.sharp * 100.0)));
    }
    lines
}

/// The three attributes of `who`'s fight sheet, with what gear adds and
/// what each point is worth to their class.
fn attributes(host: &Host, who: PlayerId) -> Vec<AttrView> {
    let Some(p) = host.player(who) else {
        return vec![];
    };
    let rules = host.rules();
    let (class, race, level) = (&p.kit.class, &p.kit.race, p.kit.level);
    let s = host.fight().unit(p.unit).sheet();
    let natural = rules.natural_attrs(class, race, level).unwrap_or_default();
    [
        (Attr::Str, "Strength"),
        (Attr::Dex, "Cunning"),
        (Attr::Res, "Resonance"),
    ]
    .into_iter()
    .map(|(a, name)| AttrView {
        name,
        value: s.attrs.get(&a).copied().unwrap_or(0.0),
        natural: natural.get(&a).copied().unwrap_or(0.0),
        baseline: rules.combat.attributes.baseline,
        per_ten: worth_parts(rules, class, level, a, 10.0),
    })
    .collect()
}

fn equipped_enchantments(rules: &Rules, inv: &Inventory) -> Vec<String> {
    inv.worn_iter().filter_map(|w| {
        let item = w.intact(rules)?;
        let aspect = rules.item_aspect(item)?;
        Some(format!("{} · {}", slot_kind(item.slot), aspect.name))
    }).collect()
}

/// The inventory screen of `who`: a card for every thing they carry, so not
/// something to make in a frame that does not show it.
pub fn inventory(host: &Host, who: PlayerId) -> Option<InventoryView> {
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
    let free_slot = (0..inv.bag_slots() as u8).any(|b| inv.get(Loc::BagSlot(b)).is_none());
    let mut cells: Vec<(Loc, Option<Card>)> = cells;
    for (l, c) in &mut cells {
        let Some(c) = c else { continue };
        let hint = if host.drop_candidate(who, *l).is_some() {
            "Right-click to drop on the ground"
        } else {
            "This quest item cannot be dropped"
        };
        c.lines.push((hint.into(), "quiet"));
        if !c.wear.is_empty() {
            c.lines.push(("Double-click to equip".into(), "quiet"));
        } else if c.icon == "bag" {
            let tip = if free_slot {
                "Click to put it on your back"
            } else {
                "Drag it onto a bag slot to swap bags"
            };
            if !matches!(l, Loc::BagSlot(_)) {
                c.lines.push((tip.into(), "quiet"));
            }
        }
    }
    let bags = (0..inv.bag_slots() as u8)
        .map(|b| {
            let first = cells.iter().position(|(l, _)| matches!(l, Loc::Bag { bag, .. } if *bag == b));
            let n = inv.bag(b).map_or(0, |(_, n)| n as usize);
            let range = first.map_or(0..0, |f| f..f + n);
            let used = cells[range.clone()].iter().filter(|(_, c)| c.is_some()).count();
            let card = inv.get(Loc::BagSlot(b)).and_then(|s| card(host, who, s, false)).map(|mut c| {
                c.lines.push((format!("{used} of {n} in use"), "quiet"));
                c.lines.push(("Click to open it; empty it to take it off".into(), "quiet"));
                c
            });
            BagView {
                card,
                cells: range,
                used,
            }
        })
        .collect();
    Some(InventoryView {
        name: p.name.clone(),
        subtitle: format!("{class} · level {}", p.kit.level),
        worn,
        cells,
        bags,
        coin: coin_text(inv.coin()),
        attributes: attributes(host, who),
        stats: sheet_stats(host, who),
        enchantments: equipped_enchantments(rules, inv),
        calling: (
            p.kit.class.clone(),
            p.kit.race.clone(),
            p.kit.level,
            host.fight().difficulty(),
        ),
        dungeonometer: inv.has_dungeonometer().then(|| DungeonometerView {
            before: host.picture_near(who, NEEDLE_FEELS_M).map(|p| p.name.clone()),
        }),
        loom_key: inv.has_loom_key(),
        home_stone: inv.has_home_stone().then(|| {
            let stone = &rules.world.bind.home_stone;
            HomeStoneView {
                rest_s: host.home_stone_rest(who),
                rest_total_s: stone.rest_s,
                open_s: stone.open_s,
            }
        }),
    })
}

/// The loot window of `from`, while it holds loot for `who`.
pub fn loot(host: &Host, who: PlayerId, from: &LootFrom) -> Option<LootView> {
    let rules = host.rules();
    let inv = host.inventory(who)?;
    let (title, things): (String, Vec<(u64, &Thing, u32)>) = match from {
        LootFrom::Ground => {
            let mut view = LootView {
                from: from.clone(), title: "On the ground".into(),
                things: vec![], places: vec![],
            };
            for (s, _) in host.ground_loot(who, true) {
                let upgrade = s.thing.gear().is_some_and(|item| inv.is_upgrade(rules, item));
                view.things.push(card(host, who, s, upgrade)?);
                view.places.push(s.id.0);
            }
            return (!view.things.is_empty()).then_some(view);
        }
        LootFrom::Corpse(corpse) => {
            let c = host
                .corpses()
                .find(|(u, c)| u == corpse && c.owner == who)?
                .1;
            let things = (c.things.iter().enumerate())
                .map(|(i, (t, n))| (i as u64, t, *n))
                .collect();
            (host.unit_name(*corpse).to_string(), things)
        }
        LootFrom::Cache(id) => {
            let noun = host.cache_noun(id)?;
            let things = (host.cache_pile(id)?.into_iter())
                .map(|(i, t)| (i as u64, t, 1))
                .collect();
            (capital(noun), things)
        }
    };
    let cards = things
        .iter()
        .enumerate()
        .map(|(i, (_, t, n))| {
            let s = Stack {
                id: ItemId(u64::MAX - i as u64),
                thing: (*t).clone(),
                count: *n,
                durability: rules.items.durability.max,
            };
            let upgrade = t.gear().is_some_and(|item| inv.is_upgrade(rules, item));
            card(host, who, &s, upgrade).expect("the player exists")
        })
        .collect();
    Some(LootView {
        from: from.clone(),
        title,
        things: cards,
        places: things.iter().map(|(place, _, _)| *place).collect(),
    })
}

/// One row of a vendor's table or of the buy-back list.
#[derive(Clone, Debug, PartialEq)]
pub struct WareRow {
    pub horse: bool,
    pub card: Card,
    /// What it costs this player now, copper.
    pub price: u64,
    /// The player has the coin.
    pub afford: bool,
    /// The player can wear or use it (gear: class and level; others: yes).
    pub usable: bool,
    /// A Loom-Forged piece.
    pub loom_forged: bool,
}

/// A cell of the player's bags in the trading window, with what a vendor pays for it.
#[derive(Clone, Debug, PartialEq)]
pub struct SellCell {
    pub at: Loc,
    pub card: Option<Card>,
    /// What this vendor pays for the whole stack, copper (`None`: no vendor takes it).
    pub pays: Option<u64>,
}

/// The trading window with one vendor.
#[derive(Clone, Debug, PartialEq)]
pub struct TradeView {
    /// The vendor's person id.
    pub vendor: String,
    pub name: String,
    pub title: String,
    /// They also have work or topics to talk about (a Talk button).
    pub talk: bool,
    /// The trade's name ("Smith").
    pub trade: String,
    /// What they say as the player steps up (their hail, filled in).
    pub greeting: String,
    /// Their people (for the portrait).
    pub people: String,
    /// "Valenport Merchant Senate looks upon you Kindly", if they have a faction.
    pub standing: Option<String>,
    /// The price modifier now (negative: better for the player).
    pub price_mod: f32,
    pub wares: Vec<WareRow>,
    pub buyback: Vec<WareRow>,
    pub cells: Vec<SellCell>,
    pub coin: u64,
    /// Mending everything worn costs this (`None`: this vendor does not mend).
    pub repair_all: Option<u64>,
    /// Hours until the table is laid out anew.
    pub restock_in_s: f32,
}

/// Fills a hail's `{name}` and the like, and drops keyword brackets.
fn plain_words(text: &str, host: &Host, who: PlayerId) -> String {
    let p = host.player(who);
    let rules = host.rules();
    let name = p.map_or("traveller".to_string(), |p| p.name.clone());
    let class = p
        .and_then(|p| rules.classes.get(&p.kit.class))
        .map_or(String::new(), |c| c.name.clone());
    let people = p
        .and_then(|p| rules.races.get(&p.kit.race))
        .map_or(String::new(), |r| r.name.clone());
    text.replace("{name}", &name)
        .replace("{class}", &class)
        .replace("{people}", &people)
        .replace(['[', ']'], "")
}

/// The trading window of `who` with `vendor` (its table as last laid out:
/// call `Host::stall` first). `None` when they cannot trade now.
pub fn trade(host: &Host, who: PlayerId, vendor: &str) -> Option<TradeView> {
    let rules = host.rules();
    let counter = host.counter(who, vendor).ok()?;
    let person = host.quests()?.person(vendor)?;
    let inv = host.inventory(who)?;
    let level = inv.owner.level;
    let coin = inv.coin();
    let stall = host.stall_now(vendor)?;
    let usable = |t: &Thing| match t {
        Thing::Gear(i) => {
            i.required_level <= level
                && rules
                    .base(&i.base)
                    .is_ok_and(|b| rules.can_use(&inv.owner.class, b).unwrap_or(false))
        }
        _ => true,
    };
    let row = |n: usize, thing: &Thing, count: u32, price: u64, loom: bool| {
        let s = Stack {
            id: ItemId(u64::MAX - 1000 - n as u64),
            thing: thing.clone(),
            count,
            durability: rules.items.durability.max,
        };
        let mut card = card(host, who, &s, false)?;
        // The vendor's own words on what it costs, not what it sells for.
        card.lines.retain(|(l, _)| !l.starts_with("Sells for"));
        Some(WareRow {
            horse: false,
            card,
            price,
            afford: price <= coin,
            usable: usable(thing),
            loom_forged: loom,
        })
    };
    let mut wares = vec![];
    for (i, w) in stall.wares.iter().enumerate() {
        if w.left == Some(0) {
            continue;
        }
        let value = rules.ware_value(w, level).ok()?;
        let thing = match &w.thing {
            Thing::Bag(_) => Thing::Bag(rules.vendor_bag(level).ok()?),
            t => t.clone(),
        };
        let mut r = row(i, &thing, 1, rules.buy_price(value, 1, counter.m), w.loom_forged)?;
        // Which ware it is on the table (sold-out ones are skipped above).
        r.card.id = ItemId(i as u64);
        if w.loom_forged {
            r.card.lines.insert(1, ("Loom-Forged".into(), "gold"));
        }
        wares.push(r);
    }
    if let Some((horse, price)) = host.horse_offer(who, &counter) {
        let need = rules.world.mounts.from_level;
        wares.push(WareRow {
            horse: true, price, afford: price <= coin, usable: level >= need, loom_forged: false,
            card: Card {
                id: ItemId(u64::MAX), name: horse.name.clone(), icon: "saddle".into(),
                rarity: None, count: 1, upgrade: false, wear: vec![], broken: false, quest: false,
                set_rune: false, scribe: false,
                lines: vec![
                    (format!("Riding horse · Level {need}"), "gold"),
                    (format!("+{:.0}% riding speed", horse.speed * 100.0), "quiet"),
                    ("Call mount / dismount outdoors. See Controls for your key.".into(), "quiet"),
                ],
            },
        });
    }
    let buyback = (host.buyback(who).iter().enumerate())
        .filter_map(|(i, s)| {
            let mut r = row(10_000 + i, &s.thing, s.count, s.price, false)?;
            r.card.count = s.count;
            r.card.id = ItemId(i as u64);
            Some(r)
        })
        .collect();
    let ups = crate::host::upgrades(rules, inv);
    let cells = inv
        .cells()
        .into_iter()
        .map(|(at, s)| {
            let card = s.and_then(|s| card(host, who, s, ups.contains(&at)));
            let pays = s.and_then(|s| {
                let quest = s.thing.quest_only();
                (!quest).then(|| rules.sell_price(s.thing.value(), s.count, counter.m))
            });
            SellCell { at, card, pays }
        })
        .collect();
    let t = rules.trade(&counter.trade).ok()?;
    let repair_all = t.repairs.then(|| {
        (0..PAPERDOLL.len() as u8)
            .map(|i| inv.repair_cost(rules, Loc::Worn(i)))
            .sum()
    });
    Some(TradeView {
        vendor: vendor.to_string(),
        name: person.name.clone(),
        title: person.title.clone(),
        trade: t.name.clone(),
        greeting: plain_words(&person.hail, host, who),
        people: person.people.clone(),
        standing: counter.standing.map(|(_, line)| line),
        price_mod: counter.m,
        wares,
        buyback,
        cells,
        coin,
        repair_all,
        restock_in_s: host.restock_in_s() as f32,
        talk: host.quests().is_some_and(|b| b.has_talk(vendor)),
    })
}

/// One side of a trade between players, as cards.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct OfferView {
    pub things: Vec<Card>,
    pub coin: u64,
    pub accepted: bool,
}

/// A bag cell in the exchange window: whether it is on the table already,
/// and whether it may go there at all.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferCell {
    pub at: Loc,
    pub card: Option<Card>,
    /// Its place on the player's side of the table.
    pub offered: Option<u32>,
    pub tradable: bool,
}

/// The exchange window (trade_ui.rs, exchange mode).
#[derive(Clone, Debug, PartialEq)]
pub struct ExchangeView {
    pub other: PlayerId,
    pub name: String,
    pub subtitle: String,
    /// Their people, for the portrait (`None`: the default demo character).
    pub people: Option<String>,
    /// The table is open (the one asked said yes).
    pub open: bool,
    /// This player asked (and waits for the answer).
    pub asked: bool,
    pub mine: OfferView,
    pub theirs: OfferView,
    pub cells: Vec<OfferCell>,
    pub coin: u64,
}

/// The exchange `who` is in, laid out for the window.
pub fn exchange(host: &Host, who: PlayerId) -> Option<ExchangeView> {
    let rules = host.rules();
    let x = host.exchange(who)?;
    let me = x.side(who)?;
    let other = x.other(who)?;
    let them = host.player(other)?;
    let inv = host.inventory(who)?;
    let offer = |side: usize| {
        let o = &x.sides[side];
        OfferView {
            things: (o.things.iter())
                .filter_map(|t| {
                    let s = Stack {
                        id: t.id,
                        thing: t.thing.clone(),
                        count: t.count,
                        durability: t.durability,
                    };
                    let mut c = card(host, who, &s, false)?;
                    c.count = t.count;
                    // What a vendor pays is no matter between players.
                    c.lines.retain(|(l, _)| !l.starts_with("Sells for"));
                    Some(c)
                })
                .collect(),
            coin: o.coin,
            accepted: o.accepted,
        }
    };
    let cells = inv
        .cells()
        .into_iter()
        .map(|(at, s)| OfferCell {
            at,
            card: s.and_then(|s| card(host, who, s, false)),
            offered: s.and_then(|s| {
                (x.sides[me].things.iter())
                    .position(|o| o.id == s.id)
                    .map(|i| i as u32)
            }),
            tradable: s.is_some_and(
                |s| !s.thing.quest_only(),
            ),
        })
        .collect();
    let class = rules
        .class(&them.kit.class)
        .map(|c| c.name.clone())
        .unwrap_or_default();
    Some(ExchangeView {
        other,
        name: them.name.clone(),
        subtitle: format!("{class} · level {}", them.kit.level),
        people: them.look.as_ref().map(|l| l.people.clone()),
        open: x.open,
        asked: me == 0,
        mine: offer(me),
        theirs: offer(1 - me),
        cells,
        coin: inv.coin(),
    })
}

/// One cell of the bank window: the vault, the Heirloom Chest or the bags.
#[derive(Clone, Debug, PartialEq)]
pub struct BankCell {
    pub at: Loc,
    pub card: Option<Card>,
    /// An inner-sanctum cell that takes nothing now (things in it still come out).
    pub locked: bool,
}

/// The bank window at one banker.
#[derive(Clone, Debug, PartialEq)]
pub struct BankView {
    pub banker: String,
    pub name: String,
    pub title: String,
    pub people: String,
    pub greeting: String,
    pub vault: Vec<BankCell>,
    /// The vault's own cells; the rest are the inner sanctum's.
    pub vault_slots: usize,
    pub sanctum_open: bool,
    /// "...opens to those who stand Warmly with the Merchant Guild".
    pub sanctum_line: String,
    /// Empty where the chest was not laid in (a guest on another's world).
    pub heirloom: Vec<BankCell>,
    pub cells: Vec<BankCell>,
    pub coin: u64,
}

/// The bank window for `who` at `banker` (`None` if they cannot use it now).
pub fn bank(host: &Host, who: PlayerId, banker: &str) -> Option<BankView> {
    let rules = host.rules();
    let door = host.bank_counter(who, banker).ok()?;
    let person = host.quests()?.person(banker)?;
    let inv = host.inventory(who)?;
    let slots = rules.economy.bank.slots as usize;
    let cell = |(at, s): (Loc, Option<&Stack>)| {
        let locked = matches!(at, Loc::Vault(i) if i as usize >= slots) && !door.sanctum;
        BankCell {
            at,
            card: s.and_then(|s| card(host, who, s, false)),
            locked,
        }
    };
    let with = door.sanctum_with.clone().unwrap_or_else(|| "the city".into());
    Some(BankView {
        banker: banker.to_string(),
        name: person.name.clone(),
        title: person.title.clone(),
        people: person.people.clone(),
        greeting: plain_words(&person.hail, host, who),
        vault: inv.vault(rules).into_iter().map(cell).collect(),
        vault_slots: slots,
        sanctum_open: door.sanctum,
        sanctum_line: if door.sanctum {
            format!("The inner sanctum is open to you: you stand Warmly with {with}")
        } else {
            format!("The inner sanctum opens to those who stand Warmly with {with}")
        },
        heirloom: inv.heirloom().into_iter().map(cell).collect(),
        cells: inv.cells().into_iter().map(cell).collect(),
        coin: inv.coin(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rune_cards_show_their_grade_and_open_the_book_for_their_class() {
        let rules = solvane_rules::test_rules();
        let rare = rules.graded_rune("searing", 10, Rarity::Rare).unwrap();
        let show = |class: &str, g: &Goods| {
            rune_card(&rules, &Kit::new(class, "human", 10), g, ItemId(1), 1).unwrap()
        };
        let card = show("paladin", &rare);
        assert!(card.set_rune && !card.upgrade);
        assert_eq!(card.rarity, Some(Rarity::Rare));
        assert_eq!(card.lines[0].0, "Rare · 55% power");
        assert_eq!(card.lines[1].0, "Rune level 1 of 6");
        let high = rules.graded_rune("searing", 60, Rarity::Rare).unwrap();
        assert_eq!(show("paladin", &high).lines[0].0, "Rare · 110% power");
        let foreign = (rules.augments.pools.iter())
            .find(|(_, p)| !p.iter().any(|a| a == "searing"))
            .map(|(c, _)| c.clone())
            .unwrap();
        let card = show(&foreign, &rare);
        assert!(!card.set_rune);
        assert!(card.lines.iter().any(|(t, s)| *s == "bad" && t.contains("cannot use")));
        let cleanse = rules.graded_rune("purifying", 10, Rarity::Rare).unwrap();
        assert!(show("paladin", &cleanse).lines[0].0.contains("surcharge"));
    }

    /// Arnd's rune of Emboldening on a level 6 necromancer: nothing takes it
    /// yet, and the card says what will.
    #[test]
    fn a_rune_names_the_abilities_it_fits_now_and_later() {
        let rules = solvane_rules::test_rules();
        let show = |kit: &Kit, id: &str| {
            let rune = rules.graded_rune(id, 6, Rarity::Uncommon).unwrap();
            rune_card(&rules, kit, &rune, ItemId(1), 1).unwrap()
        };
        let line = |c: &Card, start: &str| {
            c.lines.iter().find(|(t, _)| t.starts_with(start)).map(|(t, _)| t.clone())
        };
        let mut kit = Kit::new("necromancer", "human", 6);
        let card = show(&kit, "emboldening");
        assert_eq!(line(&card, "Fits now"), None);
        let later = line(&card, "Fits later").unwrap();
        assert!(later.starts_with("Fits later: level 7 Grave Lantern, 12 Funeral Procession, 18 Lich Form (Dark Pact)"));
        assert!(!card.set_rune, "a click would open a book that does not offer it");
        assert!(line(&card, "You have no ability for it yet").is_some());
        kit.level = 18;
        kit.untrained.extend(["grave_lantern", "funeral_procession", "lich_form"].map(String::from));
        let card = show(&kit, "emboldening");
        assert!(!card.set_rune && line(&card, "Fits now").is_none());
        assert_eq!(line(&card, "Fits once learned").unwrap(),
            "Fits once learned: Grave Lantern, Funeral Procession, Lich Form (Dark Pact)");
        kit.untrained.remove("funeral_procession");
        let card = show(&kit, "emboldening");
        assert!(card.set_rune);
        assert_eq!(line(&card, "Fits now").unwrap(), "Fits now: Funeral Procession");
        assert_eq!(line(&card, "Fits once learned").unwrap(), "Fits once learned: Grave Lantern, Lich Form (Dark Pact)");
        assert!(line(&card, "Fits later").unwrap().contains("23 Borrowed Bones"));
        // Every rune a class may use is worth something to it at some level.
        for (class, pool) in &rules.augments.pools {
            for id in pool {
                assert!(!rules.abilities_for(class, id).is_empty(), "{class}: {id} fits nothing");
            }
        }
    }

    #[test]
    fn many_bag_cells_get_more_columns_and_still_fit() {
        // The satchel alone keeps the five big columns.
        let (cols, cell) = fit_grid(16, 400.0, 600.0, 8.0, 5, 76.0);
        assert_eq!(cols, 5);
        assert!((cell - 73.6).abs() < 0.01);
        // Four mythic bags: 80 cells, all inside the window.
        let (cols, cell) = fit_grid(80, 400.0, 600.0, 8.0, 5, 76.0);
        let rows = 80usize.div_ceil(cols) as f32;
        assert!(cols as f32 * cell + (cols - 1) as f32 * 8.0 <= 400.0 + 0.01);
        assert!(rows * cell + (rows - 1.0) * 8.0 <= 600.0 + 0.01);
        assert!(cell > 35.0, "cells stay big enough to click: {cell}");
    }

    #[test]
    fn every_mob_family_has_its_own_trophy_icon() {
        let root = solvane_base::repo::game();
        let rules = solvane_rules::test_rules();
        let gnoll = trophy_icon("trophy_gnoll_12");
        assert_eq!(gnoll.as_deref(), Some("icons/items/trophy_gnoll.webp"));
        let rabbit = trophy_icon("trophy_small_game_3");
        assert_eq!(rabbit.as_deref(), Some("icons/items/trophy_small_game.webp"));
        assert_eq!(trophy_icon("trophy_gnoll").as_deref(), gnoll.as_deref());
        assert_eq!(trophy_icon("sword_1h"), None);
        for family in rules.loot.mob_families.keys() {
            let icon = trophy_icon(&rules.trophy(family, 7).id).unwrap();
            let path = root.join("ui").join(&icon);
            assert!(path.exists(), "family `{family}`: no icon {icon}");
        }
    }
}
