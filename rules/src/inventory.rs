//! A character's things: what they wear, their satchel and bags, and coin.
//!
//! Every change goes through [`Inventory::apply`] with one [`ItemOp`] (move,
//! split, equip, unequip, take loot, coin, buy, sell, destroy, repair, death
//! wear); it either does all of it or refuses with a [`Refusal`] and changes
//! nothing. Nothing else edits item lists. The sheet a character fights with
//! is built from what is worn ([`Inventory::worn`] and [`Rules::worn_gear`]).
//!
//! Sizes and stack limits come from `economy.json` → `inventory`, durability
//! from `items.json` → `durability`. Serialisable as it is, for saves and for
//! co-op guests (an item carries its full roll).

use crate::data::Rarity;
use crate::gear::Worn;
use crate::items::Slot;
use crate::load::{LoadError, Rules};
use crate::loot::{Item, LootSource};
use serde::{Deserialize, Serialize};

/// The paperdoll: 19 places to wear things. A two-hander sits in the main hand and keeps
/// the off hand empty; a dual-wielder may put a one-hand weapon in the off hand.
pub const PAPERDOLL: [Slot; 19] = [
    Slot::MainHand,
    Slot::OffHand,
    Slot::Ranged,
    Slot::Head,
    Slot::Shoulders,
    Slot::Chest,
    Slot::Wrists,
    Slot::Hands,
    Slot::Waist,
    Slot::Legs,
    Slot::Feet,
    Slot::Neck,
    Slot::Ring,
    Slot::Ring,
    Slot::Trinket,
    Slot::Cloak,
    Slot::LightSource,
    Slot::ClassFocus,
    Slot::MountTack,
];

/// Paperdoll index of the main hand and the off hand.
pub const MAIN_HAND: u8 = 0;
pub const OFF_HAND: u8 = 1;

/// The paperdoll index for a slot (the first ring for rings; the main hand for two-handers).
pub fn paperdoll_index(slot: Slot) -> u8 {
    let s = if slot == Slot::TwoHand {
        Slot::MainHand
    } else {
        slot
    };
    PAPERDOLL.iter().position(|p| *p == s).unwrap_or(0) as u8
}

/// A thing's id, stable for its life (saves, co-op, drag and drop).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub u64);

/// Stackable goods: trophies (pelts, fangs, scrap), potions, materials.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct Goods {
    /// What it is (`trophy_gnoll`). Goods that behave the same stack, whatever they are worth
    /// (`Goods::stacks_with`).
    pub id: String,
    pub name: String,
    /// Stack class (`economy.json` → `inventory.stack`: trophy, consumable, material, ammo,
    /// quest). A `quest` thing exists only for its quest and no vendor takes it.
    pub kind: String,
    /// Copper a vendor charges for one.
    pub value: u64,
    /// Stone, for one.
    pub weight: f32,
}

/// The mob family of a trophy id: `trophy_<family>` (`Rules::trophy`), or the older
/// `trophy_<family>_<value>` that saves made before 0.592 still hold.
pub fn trophy_family(id: &str) -> Option<&str> {
    let rest = id.strip_prefix("trophy_")?;
    let family = match rest.rsplit_once('_') {
        Some((f, v)) if !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()) => f,
        _ => rest,
    };
    (!family.is_empty()).then_some(family)
}

impl Goods {
    /// The family of a kill trophy; `None` for other goods.
    pub fn trophy_family(&self) -> Option<&str> {
        (self.kind == "trophy")
            .then(|| trophy_family(&self.id))
            .flatten()
    }

    /// What the thing is, without what it is worth: its id with a trailing `_<value>` taken
    /// off. A rune's id names its worth (`augment_rare2:searing_57`, so that a rune set into an
    /// ability comes back the same), and trophies from saves before 0.592 did too.
    fn what(&self) -> &str {
        (self.id.strip_suffix(&self.value.to_string()))
            .and_then(|r| r.strip_suffix('_'))
            .filter(|r| !r.is_empty())
            .unwrap_or(&self.id)
    }

    /// Whether `other` goes onto the same stack: goods that behave the same stack, whatever
    /// they are worth (Arnd, 2026-12-18). A level-3 wolf's pelt and a level-9 wolf's pelt are
    /// both a Pelt; two Searing runes of one grade and rune level do the same, whatever
    /// each is worth. One family's trophies stack under their old ids too.
    pub fn stacks_with(&self, other: &Goods) -> bool {
        self.kind == other.kind
            && match (self.trophy_family(), other.trophy_family()) {
                (Some(a), Some(b)) => a == b,
                _ => self.what() == other.what(),
            }
    }

    /// Adds `n` of `other` to the `count` already here: the value for one becomes the mean of
    /// the two, so the stack is worth what its pieces were worth, and an id that names the
    /// value names the new one.
    fn absorb(&mut self, count: u32, other: &Goods, n: u32) {
        if self.value == other.value {
            return;
        }
        let total = self.value as u128 * count as u128 + other.value as u128 * n as u128;
        let pieces = (count + n).max(1) as u128;
        let value = ((total + pieces / 2) / pieces) as u64;
        if self.what() != self.id {
            self.id = format!("{}_{value}", self.what());
        }
        self.value = value;
    }
}

/// A bag: worn in a bag slot it adds cells.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct BagDef {
    pub name: String,
    pub slots: u32,
    pub rarity: Option<Rarity>,
    pub value: u64,
    pub weight: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, engine_shelf::Keep)]
pub enum Thing {
    Gear(Box<Item>),
    Goods(Goods),
    Bag(BagDef),
}

impl Thing {
    /// One of the keepsakes that chests held before save format 11.
    pub(crate) fn keepsake(&self) -> bool {
        matches!(self, Thing::Goods(g) if g.kind == "relic")
    }

    /// Made by a spell (Conjure Armaments): it never leaves its holder.
    pub fn conjured(&self) -> bool {
        matches!(self, Thing::Gear(i) if i.conjured)
    }

    pub fn name(&self) -> &str {
        match self {
            Thing::Gear(i) => &i.name,
            Thing::Goods(g) => &g.name,
            Thing::Bag(b) => &b.name,
        }
    }
    pub fn weight(&self) -> f32 {
        match self {
            Thing::Gear(i) => i.weight,
            Thing::Goods(g) => g.weight,
            Thing::Bag(b) => b.weight,
        }
    }
    /// Copper a vendor charges for one.
    pub fn value(&self) -> u64 {
        match self {
            Thing::Gear(i) => i.value,
            Thing::Goods(g) => g.value,
            Thing::Bag(b) => b.value,
        }
    }
    pub fn gear(&self) -> Option<&Item> {
        match self {
            Thing::Gear(i) => Some(i),
            _ => None,
        }
    }
    fn stacks_with(&self, other: &Thing) -> bool {
        matches!((self, other), (Thing::Goods(a), Thing::Goods(b)) if a.stacks_with(b))
    }
}

impl Stack {
    /// Puts `n` of `thing` (which stacks with this) onto this stack.
    fn absorb(&mut self, thing: &Thing, n: u32) {
        if let (Thing::Goods(mine), Thing::Goods(theirs)) = (&mut self.thing, thing) {
            mine.absorb(self.count, theirs, n);
        }
        self.count += n;
    }
}

/// One cell's content.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Stack {
    pub id: ItemId,
    pub thing: Thing,
    pub count: u32,
    /// Gear only: 0 (broken) to `items.json` → `durability.max`.
    pub durability: f32,
}

/// Where a stack is.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Loc {
    /// Paperdoll index ([`PAPERDOLL`]).
    Worn(u8),
    /// Satchel (backpack) cell.
    Pack(u8),
    /// A cell of the bag in bag slot `bag`.
    Bag { bag: u8, cell: u8 },
    /// A bag slot: holds a bag.
    BagSlot(u8),
    /// A cell of the character's bank vault (`economy.json` bank: `slots`,
    /// then the inner sanctum's). Only at a banker (the host checks).
    Vault(u8),
    /// A cell of the Heirloom Chest, shared by every character on one
    /// machine; never saved with a character (`SaveDir::heirloom`).
    Heirloom(u8),
}

impl Loc {
    /// In the bank (the vault or the Heirloom Chest): reached only at a banker.
    pub fn banked(self) -> bool {
        matches!(self, Loc::Vault(_) | Loc::Heirloom(_))
    }
}

/// Every change to an inventory.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum ItemOp {
    /// Drag and drop: onto an empty place, onto equal goods (stacks), or swap.
    Move {
        from: Loc,
        to: Loc,
    },
    /// Take `count` off a stack into the empty place `to`.
    Split {
        from: Loc,
        count: u32,
        to: Loc,
    },
    /// Wear it in its own slot (rings: a free ring first).
    Equip {
        from: Loc,
    },
    /// Take off into the first free cell.
    Unequip {
        slot: u8,
    },
    /// Loot or a gift: into free cells, stacking goods.
    Take {
        thing: Thing,
        count: u32,
    },
    /// Copper looted or given.
    Coin(u64),
    /// Copper handed over (to another player in an exchange); refused
    /// without enough in the purse.
    Pay(u64),
    /// From a vendor: `price` copper for all of them.
    Buy {
        thing: Thing,
        count: u32,
        price: u64,
    },
    /// To a vendor: `count` of the stack for `price` copper in all.
    Sell {
        from: Loc,
        count: u32,
        price: u64,
    },
    Destroy {
        from: Loc,
    },
    /// Handed over for a quest: `count` off the stack, for nothing in return
    /// (the quest pays).
    Give {
        from: Loc,
        count: u32,
    },
    /// Repair one worn or carried item for its cost ([`Inventory::repair_cost`]).
    Repair {
        at: Loc,
    },
    /// Repair everything worn.
    RepairAll,
    /// Death: every worn item loses `durability.loss_per_death`.
    DeathWear,
    /// Host only. A stack lifted from the ground keeps its identity and wear.
    Recover(Stack),
}

/// Why an op was turned down. Each has one short line for the player.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Empty,
    NoRoom,
    WrongSlot,
    CannotUse,
    NeedsLevel(u32),
    NoDualWield,
    NotEnough,
    NoCoin(u64),
    BagNotEmpty,
    BagInsideItself,
    NothingToRepair,
    SamePlace,
    QuestThing,
    /// Conjured things are not sold, banked or kept in the Heirloom Chest.
    Conjured,
    /// A quest thing cannot go to the Heirloom Chest (another character's).
    QuestBound,
}

impl Refusal {
    pub fn message(self) -> String {
        match self {
            Refusal::Empty => "There is nothing there".into(),
            Refusal::NoRoom => "Your bags are full".into(),
            Refusal::WrongSlot => "It does not go there".into(),
            Refusal::CannotUse => "Your class cannot use that".into(),
            Refusal::NeedsLevel(l) => format!("You must be level {l} to use that"),
            Refusal::NoDualWield => "You cannot fight with two weapons".into(),
            Refusal::NotEnough => "There are not that many".into(),
            Refusal::NoCoin(c) => format!("You need {} more", coin_text(c)),
            Refusal::BagNotEmpty => "Empty the bag first".into(),
            Refusal::BagInsideItself => "A bag cannot hold itself".into(),
            Refusal::NothingToRepair => "Nothing needs repair".into(),
            Refusal::SamePlace => "It is already there".into(),
            Refusal::QuestThing => "Nobody buys that: it is for a quest".into(),
            Refusal::Conjured => "A conjured thing fades if it leaves your hands".into(),
            Refusal::QuestBound => "It belongs to this character's quest".into(),
        }
    }
}

/// Gold, silver and copper of an amount of copper (100 copper a silver, 100 silver a gold).
pub fn coins(copper: u64) -> [u64; 3] {
    [copper / 10_000, copper / 100 % 100, copper % 100]
}

/// Copper from gold, silver and copper; `None` past what a purse can hold.
pub fn from_coins([gold, silver, copper]: [u64; 3]) -> Option<u64> {
    let silver = gold.checked_mul(100)?.checked_add(silver)?;
    silver.checked_mul(100)?.checked_add(copper)
}

/// Copper as "3 gold · 41 silver · 12 copper" (`economy.json` → `currency`: 100 copper a
/// silver, 100 silver a gold).
pub fn coin_text(copper: u64) -> String {
    let [g, s, c] = coins(copper);
    let mut parts = vec![];
    if g > 0 {
        parts.push(format!("{g} gold"));
    }
    if s > 0 {
        parts.push(format!("{s} silver"));
    }
    if c > 0 || parts.is_empty() {
        parts.push(format!("{c} copper"));
    }
    parts.join(" · ")
}

/// What an applied op changed, for the sheet, events and the UI.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Done {
    /// Something worn changed: rebuild the sheet and the character's look.
    pub worn_changed: bool,
    /// The stack that took the thing (Take, Buy).
    pub added: Option<ItemId>,
    /// Copper gained (+) or spent (-).
    pub coin: i64,
}

/// Who wears it: the class and level the equip checks use.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Owner {
    pub class: String,
    pub level: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Inventory {
    pub owner: Owner,
    worn: Vec<Option<Stack>>,
    pack: Vec<Option<Stack>>,
    bags: Vec<Option<Stack>>,
    bag_cells: Vec<Vec<Option<Stack>>>,
    coin: u64,
    /// The bank vault (older saves have none: it is made on first use).
    #[serde(default)]
    vault: Vec<Option<Stack>>,
    /// The Heirloom Chest, filled from the machine's own file
    /// ([`Inventory::set_heirloom`]); never part of a save or sent to a host.
    #[serde(skip)]
    heirloom: Vec<Option<Stack>>,
    /// The home stone, in its own reserved slot (`world.json` bind.home_stone).
    /// It is no [`Loc`], so no [`ItemOp`] reaches it: it is never moved, sold,
    /// banked, given away or destroyed. Saves from before it have none
    /// ([`Inventory::grant_home_stone`] gives it when they load).
    #[serde(default)]
    home_stone: bool,
    /// The dungeonometer beside it, once its quest is paid
    /// ([`Inventory::grant`]). It is as little a [`Loc`] as the stone.
    #[serde(default)]
    dungeonometer: bool,
    /// The Loom-Key left of that, once it is forged. Kept in the same way.
    #[serde(default)]
    loom_key: bool,
    /// Ids are `id_base + n` (co-op gives each player its own base).
    id_base: u64,
    next: u64,
}

impl Inventory {
    /// An empty inventory for `owner`, sized by `economy.json`.
    pub fn new(rules: &Rules, owner: Owner, id_base: u64) -> Self {
        let inv = &rules.economy.inventory;
        Inventory {
            owner,
            worn: vec![None; PAPERDOLL.len()],
            pack: vec![None; inv.backpack_slots as usize],
            bags: vec![None; inv.bag_slots as usize],
            bag_cells: vec![vec![]; inv.bag_slots as usize],
            coin: 0,
            vault: vec![],
            heirloom: vec![],
            home_stone: true,
            dungeonometer: false,
            loom_key: false,
            id_base,
            next: 0,
        }
    }

    /// Whether the home stone is in its slot.
    pub fn has_home_stone(&self) -> bool {
        self.home_stone
    }

    /// Puts the home stone in its slot (a character made before it had
    /// none). True if it was not there yet.
    pub fn grant_home_stone(&mut self) -> bool {
        !std::mem::replace(&mut self.home_stone, true)
    }

    /// Whether the dungeonometer is in its slot.
    pub fn has_dungeonometer(&self) -> bool {
        self.dungeonometer
    }

    /// Whether the forged Loom-Key is in its slot.
    pub fn has_loom_key(&self) -> bool {
        self.loom_key
    }

    /// Puts a quest's keepsake in the slot that is its own. True if it was
    /// not there yet.
    pub fn grant(&mut self, keepsake: crate::quests::Keepsake) -> bool {
        let slot = match keepsake {
            crate::quests::Keepsake::Dungeonometer => &mut self.dungeonometer,
            crate::quests::Keepsake::LoomKey => &mut self.loom_key,
        };
        !std::mem::replace(slot, true)
    }

    /// Gives every piece of gear the required level the current rules give
    /// its item level, so a rule change reaches things made before it.
    pub fn refresh_requirements(&mut self, rules: &Rules) {
        let lists = [&mut self.worn, &mut self.pack, &mut self.bags, &mut self.vault, &mut self.heirloom]
            .into_iter()
            .chain(self.bag_cells.iter_mut());
        for cell in lists.flatten().flatten() {
            if let Thing::Gear(item) = &mut cell.thing {
                item.required_level = rules.required_level(item.ilvl);
            }
        }
    }

    /// A character's kit (`LootSource::Kit` at its level and `rarity`), worn.
    pub fn starting(
        rules: &Rules,
        owner: Owner,
        id_base: u64,
        rarity: Rarity,
        seed: u64,
    ) -> Result<Self, LoadError> {
        let mut inv = Inventory::new(rules, owner, id_base);
        let (class, ilvl) = (inv.owner.class.clone(), inv.owner.level);
        let kit = rules.loot(&LootSource::Kit { class: &class, ilvl, rarity }, seed)?;
        inv.wear_new(rules, kit.items);
        Ok(inv)
    }

    /// A new character's things (`LootSource::NewCharacter`: its plain starting
    /// weapon, and a ranger's blade beside its bow), worn.
    pub fn new_character(
        rules: &Rules,
        owner: Owner,
        id_base: u64,
        seed: u64,
    ) -> Result<Self, LoadError> {
        let mut inv = Inventory::new(rules, owner, id_base);
        let class = inv.owner.class.clone();
        let kit = rules.loot(&LootSource::NewCharacter { class: &class }, seed)?;
        inv.wear_new(rules, kit.items);
        Ok(inv)
    }

    /// Puts fresh gear on an empty paperdoll, each piece in its own slot: a second
    /// one-hand weapon in the off hand, a second ring on the other hand. A piece
    /// with no free slot left is not worn.
    pub fn wear_new(&mut self, rules: &Rules, items: Vec<Item>) {
        for item in items {
            let own = paperdoll_index(item.slot);
            let second = match item.slot {
                Slot::MainHand => Some(OFF_HAND),
                Slot::Ring => Some(own + 1),
                _ => None,
            };
            let Some(i) = std::iter::once(own)
                .chain(second)
                .find(|i| self.worn[*i as usize].is_none())
            else {
                continue;
            };
            let id = self.new_id();
            self.worn[i as usize] = Some(Stack {
                id,
                thing: Thing::Gear(Box::new(item)),
                count: 1,
                durability: rules.items.durability.max,
            });
        }
    }

    fn new_id(&mut self) -> ItemId {
        self.next += 1;
        ItemId(self.id_base + self.next)
    }

    /// Sets the durability of gear at `at` (a thing bought back comes back
    /// as worn as it went), within `0..=max`.
    pub fn set_durability(&mut self, at: Loc, durability: f32) {
        if let Ok(Some(s)) = self.place(at) {
            if s.thing.gear().is_some() {
                s.durability = durability.max(0.0);
            }
        }
    }

    pub fn coin(&self) -> u64 {
        self.coin
    }

    /// What is worn at paperdoll index `i`.
    pub fn worn_at(&self, i: u8) -> Option<&Stack> {
        self.worn.get(i as usize).and_then(|s| s.as_ref())
    }

    /// The destination of a normal Equip action. A second ring fills the free finger.
    fn equip_slot(&self, slot: Slot) -> u8 {
        let i = paperdoll_index(slot);
        if slot == Slot::Ring && self.worn_at(i).is_some() && self.worn_at(i + 1).is_none() {
            i + 1
        } else {
            i
        }
    }

    /// Pieces displaced by equipping a carried item in its default slot.
    /// A hand swap can also send a second piece back to the bags.
    pub fn replaced_by(&self, slot: Slot) -> [Option<&Stack>; 2] {
        let i = self.equip_slot(slot);
        let other = match slot {
            Slot::TwoHand => self.worn_at(OFF_HAND),
            Slot::OffHand if self.two_handed() => self.worn_at(MAIN_HAND),
            _ => None,
        };
        [self.worn_at(i), other]
    }

    fn two_handed(&self) -> bool {
        self.worn_at(MAIN_HAND)
            .and_then(|s| s.thing.gear())
            .is_some_and(|i| i.slot == Slot::TwoHand)
    }

    /// One upgrade test for the quest reward, the bag marker and the demo bot.
    /// Keep the current hand style. Either ring can be the weaker one.
    pub fn is_upgrade(&self, rules: &Rules, item: &Item) -> bool {
        let Ok(base) = rules.base(&item.base) else {
            return false;
        };
        if item.required_level > self.owner.level
            || !rules.can_use(&self.owner.class, base).unwrap_or(false)
        {
            return false;
        }
        let index = paperdoll_index(item.slot);
        let worn = |i| self.worn_at(i).and_then(|s| s.thing.gear());
        worn(index).is_none_or(|old| old.slot == item.slot)
            && PAPERDOLL.iter().enumerate().any(|(i, slot)| {
                *slot == PAPERDOLL[index as usize]
                    && rules.item_worth(item) > 1.02 * worn(i as u8).map_or(0.0, |old| rules.item_worth(old))
            })
    }

    /// Worn gear with durability, for [`Rules::worn_gear`].
    pub fn worn(&self) -> Vec<Worn<'_>> {
        self.worn_iter().collect()
    }

    /// Borrow equipped items without allocating a list on each frame.
    pub fn worn_iter(&self) -> impl Iterator<Item = Worn<'_>> {
        self.worn.iter().flatten().filter_map(|s| {
            s.thing.gear().map(|item| Worn {
                item,
                durability: s.durability,
            })
        })
    }

    /// The bag in bag slot `b` and how many cells it adds.
    pub fn bag(&self, b: u8) -> Option<(&Stack, u32)> {
        let s = self.bags.get(b as usize)?.as_ref()?;
        match &s.thing {
            Thing::Bag(d) => Some((s, d.slots)),
            _ => None,
        }
    }

    pub fn bag_slots(&self) -> usize {
        self.bags.len()
    }

    /// Puts the bag `id` (in a carrying cell) onto the back when a bag slot is
    /// free, so a bought or looted bag adds its cells at once. Returns the slot.
    pub fn wear_bag(&mut self, rules: &Rules, id: ItemId) -> Option<u8> {
        let from = self.find(id)?;
        if !matches!(self.get(from)?.thing, Thing::Bag(_)) || matches!(from, Loc::BagSlot(_)) {
            return None;
        }
        let b = (0..self.bags.len() as u8).find(|b| self.bags[*b as usize].is_none())?;
        self.apply(
            rules,
            ItemOp::Move {
                from,
                to: Loc::BagSlot(b),
            },
        )
        .ok()
        .map(|_| b)
    }

    /// Every carrying cell in order (satchel first, then each bag), with its content.
    /// The inventory as a character save holds it: no conjured things (they
    /// fade at logout) and no Heirloom Chest (the machine's own file). Equal
    /// to what loading the save gives back.
    pub fn to_save(&self) -> Inventory {
        let mut out = self.clone();
        out.heirloom = vec![];
        let lists = [&mut out.worn, &mut out.pack, &mut out.bags, &mut out.vault]
            .into_iter()
            .chain(out.bag_cells.iter_mut());
        for list in lists {
            for cell in list.iter_mut() {
                if cell.as_ref().is_some_and(|s| s.thing.conjured()) {
                    *cell = None;
                }
            }
        }
        out
    }

    pub fn cells(&self) -> Vec<(Loc, Option<&Stack>)> {
        let mut out: Vec<(Loc, Option<&Stack>)> = self
            .pack
            .iter()
            .enumerate()
            .map(|(i, s)| (Loc::Pack(i as u8), s.as_ref()))
            .collect();
        for (b, cells) in self.bag_cells.iter().enumerate() {
            for (c, s) in cells.iter().enumerate() {
                out.push((
                    Loc::Bag {
                        bag: b as u8,
                        cell: c as u8,
                    },
                    s.as_ref(),
                ));
            }
        }
        out
    }

    pub fn get(&self, at: Loc) -> Option<&Stack> {
        match at {
            Loc::Worn(i) => self.worn.get(i as usize)?.as_ref(),
            Loc::Pack(i) => self.pack.get(i as usize)?.as_ref(),
            Loc::Bag { bag, cell } => self
                .bag_cells
                .get(bag as usize)?
                .get(cell as usize)?
                .as_ref(),
            Loc::BagSlot(b) => self.bags.get(b as usize)?.as_ref(),
            Loc::Vault(i) => self.vault.get(i as usize)?.as_ref(),
            Loc::Heirloom(i) => self.heirloom.get(i as usize)?.as_ref(),
        }
    }

    /// The vault's cells (`slots + inner_sanctum_slots` of them), with their content.
    pub fn vault(&self, rules: &Rules) -> Vec<(Loc, Option<&Stack>)> {
        let n = Self::vault_size(rules);
        (0..n)
            .map(|i| {
                (
                    Loc::Vault(i as u8),
                    self.vault.get(i).and_then(|s| s.as_ref()),
                )
            })
            .collect()
    }

    /// The Heirloom Chest's cells, with their content (none where the
    /// machine's chest was not laid in: a guest on another's world).
    pub fn heirloom(&self) -> Vec<(Loc, Option<&Stack>)> {
        (self.heirloom.iter().enumerate())
            .map(|(i, s)| (Loc::Heirloom(i as u8), s.as_ref()))
            .collect()
    }

    fn vault_size(rules: &Rules) -> usize {
        let b = &rules.economy.bank;
        (b.slots + b.inner_sanctum_slots) as usize
    }

    /// Fills the Heirloom Chest from the machine's file; each thing gets an
    /// id of this inventory's own (the file's came from other characters).
    pub fn set_heirloom(&mut self, rules: &Rules, cells: Vec<Option<Stack>>) {
        let n = rules.economy.bank.shared_chest_slots as usize;
        self.heirloom = vec![None; n];
        for (i, s) in cells.into_iter().take(n).enumerate() {
            self.heirloom[i] = s.map(|s| Stack {
                id: self.new_id(),
                ..s
            });
        }
        // (The machine's file has no format of its own to go by.)
        self.cash_keepsakes();
        self.refresh_requirements(rules);
    }

    /// Chests held a keepsake beside their loot until save format 11: a thing of no use. Those
    /// that were taken become their worth in coin, wherever they lie.
    pub(crate) fn cash_keepsakes(&mut self) {
        let cells = (self.pack.iter_mut()).chain(self.bag_cells.iter_mut().flatten()).chain(&mut self.vault).chain(&mut self.heirloom);
        for cell in cells {
            if let Some((Thing::Goods(g), count)) = cell.as_ref().map(|s| (&s.thing, s.count)).filter(|(t, _)| t.keepsake()) {
                self.coin += g.value * u64::from(count);
                *cell = None;
            }
        }
    }

    /// The Heirloom Chest as the machine's file keeps it.
    pub fn heirloom_cells(&self) -> &[Option<Stack>] {
        &self.heirloom
    }

    /// Where the stack with `id` is.
    pub fn find(&self, id: ItemId) -> Option<Loc> {
        let mut all: Vec<(Loc, Option<&Stack>)> = self
            .worn
            .iter()
            .enumerate()
            .map(|(i, s)| (Loc::Worn(i as u8), s.as_ref()))
            .collect();
        all.extend(
            self.bags
                .iter()
                .enumerate()
                .map(|(i, s)| (Loc::BagSlot(i as u8), s.as_ref())),
        );
        all.extend(self.cells());
        all.extend((self.vault.iter().enumerate()).map(|(i, s)| (Loc::Vault(i as u8), s.as_ref())));
        all.extend(
            (self.heirloom.iter().enumerate()).map(|(i, s)| (Loc::Heirloom(i as u8), s.as_ref())),
        );
        all.into_iter()
            .find(|(_, s)| s.is_some_and(|s| s.id == id))
            .map(|(l, _)| l)
    }

    fn place(&mut self, at: Loc) -> Result<&mut Option<Stack>, Refusal> {
        let p = match at {
            Loc::Worn(i) => self.worn.get_mut(i as usize),
            Loc::Pack(i) => self.pack.get_mut(i as usize),
            Loc::Bag { bag, cell } => self
                .bag_cells
                .get_mut(bag as usize)
                .and_then(|c| c.get_mut(cell as usize)),
            Loc::BagSlot(b) => self.bags.get_mut(b as usize),
            Loc::Vault(i) => {
                if self.vault.len() <= i as usize {
                    self.vault.resize(i as usize + 1, None);
                }
                self.vault.get_mut(i as usize)
            }
            Loc::Heirloom(i) => self.heirloom.get_mut(i as usize),
        };
        p.ok_or(Refusal::WrongSlot)
    }

    /// Everything worn and carried (coin weighs nothing).
    pub fn weight(&self) -> f32 {
        let mut w = 0.0;
        for s in self
            .worn
            .iter()
            .chain(&self.pack)
            .chain(&self.bags)
            .chain(self.bag_cells.iter().flatten())
            .flatten()
        {
            w += s.thing.weight() * s.count as f32;
        }
        w
    }

    /// Copper to repair the stack at `at` to full: `repair_value_share` of its value for a
    /// fully broken item, pro rata.
    pub fn repair_cost(&self, rules: &Rules, at: Loc) -> u64 {
        let d = &rules.items.durability;
        match self.get(at) {
            Some(s) if s.thing.gear().is_some() && s.durability < d.max => {
                let missing = (d.max - s.durability) / d.max;
                (s.thing.value() as f32 * d.repair_value_share * missing).ceil() as u64
            }
            _ => 0,
        }
    }

    fn stack_max(rules: &Rules, thing: &Thing) -> u32 {
        let st = &rules.economy.inventory.stack;
        match thing {
            Thing::Goods(g) => st
                .get(&g.kind)
                .or_else(|| st.get("default"))
                .copied()
                .unwrap_or(1)
                .max(1),
            _ => 1,
        }
    }

    /// May `stack` go to `at`? (Not whether `at` is free.)
    fn fits(&self, rules: &Rules, stack: &Stack, at: Loc) -> Result<(), Refusal> {
        match at {
            Loc::Pack(i) if (i as usize) < self.pack.len() => Ok(()),
            Loc::Vault(_) | Loc::Heirloom(_) if stack.thing.conjured() => Err(Refusal::Conjured),
            Loc::Vault(_) | Loc::Heirloom(_) if stack.thing.quest_only() => {
                Err(Refusal::QuestBound)
            }
            Loc::Vault(i) if (i as usize) < Self::vault_size(rules) => Ok(()),
            // Only where the machine's chest was laid in (never a guest's on a host).
            Loc::Heirloom(i) if (i as usize) < self.heirloom.len() => Ok(()),
            Loc::Bag { bag, cell } => match self.bag(bag) {
                Some((_, n)) if (cell as u32) < n => match &stack.thing {
                    Thing::Bag(_)
                        if self
                            .get(Loc::BagSlot(bag))
                            .is_some_and(|b| b.id == stack.id) =>
                    {
                        Err(Refusal::BagInsideItself)
                    }
                    _ => Ok(()),
                },
                _ => Err(Refusal::WrongSlot),
            },
            Loc::BagSlot(b) if (b as usize) < self.bags.len() => match stack.thing {
                Thing::Bag(_) => Ok(()),
                _ => Err(Refusal::WrongSlot),
            },
            Loc::Worn(i) if (i as usize) < PAPERDOLL.len() => {
                let Thing::Gear(item) = &stack.thing else {
                    return Err(Refusal::WrongSlot);
                };
                let want = PAPERDOLL[i as usize];
                let dual = rules
                    .items
                    .class_use
                    .get(&self.owner.class)
                    .is_some_and(|c| c.dual_wield);
                let ok = match (item.slot, want) {
                    (Slot::TwoHand, Slot::MainHand) => true,
                    (Slot::MainHand, Slot::OffHand) => {
                        if !dual {
                            return Err(Refusal::NoDualWield);
                        }
                        true
                    }
                    (a, b) => a == b,
                };
                if !ok {
                    return Err(Refusal::WrongSlot);
                }
                let base = rules.base(&item.base).map_err(|_| Refusal::CannotUse)?;
                if !rules.can_use(&self.owner.class, base).unwrap_or(false) {
                    return Err(Refusal::CannotUse);
                }
                if item.required_level > self.owner.level {
                    return Err(Refusal::NeedsLevel(item.required_level));
                }
                Ok(())
            }
            _ => Err(Refusal::WrongSlot),
        }
    }

    /// The first free carrying cell, skipping `except`.
    fn free_cell(&self, except: &[Loc]) -> Option<Loc> {
        self.cells()
            .into_iter()
            .find(|(l, s)| s.is_none() && !except.contains(l))
            .map(|(l, _)| l)
    }

    fn bag_is_empty(&self, b: u8) -> bool {
        self.bag_cells
            .get(b as usize)
            .is_none_or(|c| c.iter().all(|s| s.is_none()))
    }

    /// Applies one op, all of it or nothing.
    pub fn apply(&mut self, rules: &Rules, op: ItemOp) -> Result<Done, Refusal> {
        let mut copy = self.clone();
        let done = copy.apply_inner(rules, op)?;
        *self = copy;
        Ok(done)
    }

    fn apply_inner(&mut self, rules: &Rules, op: ItemOp) -> Result<Done, Refusal> {
        let worn_touch = |l: Loc| matches!(l, Loc::Worn(_));
        match op {
            ItemOp::Move { from, to } => {
                if from == to {
                    return Err(Refusal::SamePlace);
                }
                self.move_stack(rules, from, to)?;
                Ok(Done {
                    worn_changed: worn_touch(from) || worn_touch(to),
                    ..Done::default()
                })
            }
            ItemOp::Split { from, count, to } => {
                let s = self.get(from).ok_or(Refusal::Empty)?.clone();
                if count == 0 || count >= s.count {
                    return Err(Refusal::NotEnough);
                }
                if self.get(to).is_some() || matches!(to, Loc::Worn(_) | Loc::BagSlot(_)) {
                    return Err(Refusal::WrongSlot);
                }
                let id = self.new_id();
                let part = Stack {
                    id,
                    count,
                    ..s.clone()
                };
                self.fits(rules, &part, to)?;
                self.place(from)?.as_mut().expect("checked").count -= count;
                *self.place(to)? = Some(part);
                Ok(Done::default())
            }
            ItemOp::Equip { from } => {
                let s = self.get(from).ok_or(Refusal::Empty)?;
                let item = s.thing.gear().ok_or(Refusal::WrongSlot)?;
                let i = self.equip_slot(item.slot);
                if from == Loc::Worn(i) {
                    return Err(Refusal::SamePlace);
                }
                self.move_stack(rules, from, Loc::Worn(i))?;
                Ok(Done {
                    worn_changed: true,
                    ..Done::default()
                })
            }
            ItemOp::Unequip { slot } => {
                if self.get(Loc::Worn(slot)).is_none() {
                    return Err(Refusal::Empty);
                }
                let to = self.free_cell(&[]).ok_or(Refusal::NoRoom)?;
                self.move_stack(rules, Loc::Worn(slot), to)?;
                Ok(Done {
                    worn_changed: true,
                    ..Done::default()
                })
            }
            ItemOp::Take { thing, count } => self.take(rules, thing, count, None),
            ItemOp::Recover(s) => self.take(rules, s.thing, s.count, Some((s.id, s.durability))),
            ItemOp::Coin(c) => {
                self.coin += c;
                Ok(Done {
                    coin: c as i64,
                    ..Done::default()
                })
            }
            ItemOp::Pay(c) => {
                self.pay(c)?;
                Ok(Done {
                    coin: -(c as i64),
                    ..Done::default()
                })
            }
            ItemOp::Buy {
                thing,
                count,
                price,
            } => {
                if self.coin < price {
                    return Err(Refusal::NoCoin(price - self.coin));
                }
                let mut done = self.take(rules, thing, count, None)?;
                self.coin -= price;
                done.coin = -(price as i64);
                Ok(done)
            }
            ItemOp::Sell { from, count, price } => {
                if matches!(from, Loc::Worn(_) | Loc::BagSlot(_)) {
                    return Err(Refusal::WrongSlot);
                }
                if self.get(from).is_some_and(|s| s.thing.quest_only()) {
                    return Err(Refusal::QuestThing);
                }
                if self.get(from).is_some_and(|s| s.thing.conjured()) {
                    return Err(Refusal::Conjured);
                }
                self.remove(from, count)?;
                self.coin += price;
                Ok(Done {
                    coin: price as i64,
                    ..Done::default()
                })
            }
            ItemOp::Destroy { from } => {
                let n = self.get(from).ok_or(Refusal::Empty)?.count;
                if let Loc::BagSlot(b) = from {
                    if !self.bag_is_empty(b) {
                        return Err(Refusal::BagNotEmpty);
                    }
                    self.bag_cells[b as usize].clear();
                }
                self.remove(from, n)?;
                Ok(Done {
                    worn_changed: worn_touch(from),
                    ..Done::default()
                })
            }
            ItemOp::Give { from, count } => {
                if matches!(from, Loc::Worn(_) | Loc::BagSlot(_)) {
                    return Err(Refusal::WrongSlot);
                }
                self.remove(from, count)?;
                Ok(Done::default())
            }
            ItemOp::Repair { at } => {
                let cost = self.repair_cost(rules, at);
                if cost == 0 {
                    return Err(Refusal::NothingToRepair);
                }
                self.pay(cost)?;
                self.place(at)?.as_mut().expect("has cost").durability = rules.items.durability.max;
                Ok(Done {
                    worn_changed: worn_touch(at),
                    coin: -(cost as i64),
                    ..Done::default()
                })
            }
            ItemOp::RepairAll => {
                let at: Vec<Loc> = (0..PAPERDOLL.len() as u8).map(Loc::Worn).collect();
                let cost: u64 = at.iter().map(|l| self.repair_cost(rules, *l)).sum();
                if cost == 0 {
                    return Err(Refusal::NothingToRepair);
                }
                self.pay(cost)?;
                for s in self.worn.iter_mut().flatten() {
                    s.durability = rules.items.durability.max;
                }
                Ok(Done {
                    worn_changed: true,
                    coin: -(cost as i64),
                    ..Done::default()
                })
            }
            ItemOp::DeathWear => {
                let d = &rules.items.durability;
                for s in self.worn.iter_mut().flatten() {
                    if s.thing.gear().is_some() {
                        s.durability = d.after_death(s.durability);
                    }
                }
                Ok(Done {
                    worn_changed: true,
                    ..Done::default()
                })
            }
        }
    }

    fn pay(&mut self, cost: u64) -> Result<(), Refusal> {
        if self.coin < cost {
            return Err(Refusal::NoCoin(cost - self.coin));
        }
        self.coin -= cost;
        Ok(())
    }

    fn remove(&mut self, from: Loc, count: u32) -> Result<(), Refusal> {
        let p = self.place(from)?;
        let s = p.as_mut().ok_or(Refusal::Empty)?;
        if count == 0 || count > s.count {
            return Err(Refusal::NotEnough);
        }
        s.count -= count;
        if s.count == 0 {
            *p = None;
        }
        Ok(())
    }

    /// Puts `count` of `thing` into the bags: onto equal goods first, then free cells.
    fn take(
        &mut self,
        rules: &Rules,
        thing: Thing,
        count: u32,
        mut original: Option<(ItemId, f32)>,
    ) -> Result<Done, Refusal> {
        if count == 0 {
            return Err(Refusal::NotEnough);
        }
        let max = Self::stack_max(rules, &thing);
        let mut left = count;
        let mut first = None;
        let cells: Vec<Loc> = self.cells().into_iter().map(|(l, _)| l).collect();
        for l in &cells {
            let p = self.place(*l)?;
            if let Some(s) = p {
                if s.thing.stacks_with(&thing) && s.count < max {
                    let n = left.min(max - s.count);
                    s.absorb(&thing, n);
                    left -= n;
                    first.get_or_insert(s.id);
                }
            }
            if left == 0 {
                break;
            }
        }
        let dur = rules.items.durability.max;
        for l in &cells {
            if left == 0 {
                break;
            }
            if self.get(*l).is_none() {
                let n = left.min(max);
                let (id, durability) = original.take().unwrap_or_else(|| (self.new_id(), dur));
                *self.place(*l)? = Some(Stack {
                    id,
                    thing: thing.clone(),
                    count: n,
                    durability,
                });
                left -= n;
                first.get_or_insert(id);
            }
        }
        if left > 0 {
            return Err(Refusal::NoRoom);
        }
        Ok(Done { added: first, ..Done::default() })
    }

    /// Moves, stacks or swaps the stack at `from` onto `to`, keeping the hands legal
    /// (a two-hander and an off-hand item never together).
    fn move_stack(&mut self, rules: &Rules, from: Loc, to: Loc) -> Result<(), Refusal> {
        let a = self.get(from).ok_or(Refusal::Empty)?.clone();
        let b = self.get(to).cloned();
        if let Loc::BagSlot(bs) = from {
            if !self.bag_is_empty(bs) && !matches!(to, Loc::BagSlot(_)) {
                return Err(Refusal::BagNotEmpty);
            }
        }
        self.fits(rules, &a, to)?;
        // Equal goods stack.
        if let Some(b) = &b {
            if a.thing.stacks_with(&b.thing) {
                let max = Self::stack_max(rules, &a.thing);
                let n = a.count.min(max.saturating_sub(b.count));
                if n == 0 {
                    return Err(Refusal::NoRoom);
                }
                self.place(to)?.as_mut().expect("b").absorb(&a.thing, n);
                return self.remove(from, n);
            }
        }
        if let Some(b) = &b {
            self.fits(rules, b, from)?;
            if let (Loc::BagSlot(t), false) = (to, matches!(from, Loc::BagSlot(_))) {
                if !self.bag_is_empty(t) {
                    return Err(Refusal::BagNotEmpty);
                }
            }
        }
        // Swapping bag slots swaps their contents too.
        if let (Loc::BagSlot(x), Loc::BagSlot(y)) = (from, to) {
            self.bag_cells.swap(x as usize, y as usize);
        }
        *self.place(to)? = Some(a.clone());
        *self.place(from)? = b;
        if let Loc::BagSlot(x) = to {
            let n = match &a.thing {
                Thing::Bag(d) => d.slots as usize,
                _ => 0,
            };
            self.bag_cells[x as usize].resize(n, None);
        }
        if let Loc::BagSlot(x) = from {
            let n = self.bag(x).map(|(_, n)| n as usize).unwrap_or(0);
            if !matches!(to, Loc::BagSlot(_)) {
                self.bag_cells[x as usize] = vec![None; n];
            }
        }
        self.settle_hands(from, to)
    }

    /// After a move into a hand: a two-hander pushes the off hand out, an off-hand item
    /// pushes a two-hander out (into `from` if that is a free cell, else the first free cell).
    fn settle_hands(&mut self, from: Loc, to: Loc) -> Result<(), Refusal> {
        if !self.two_handed() || self.worn[OFF_HAND as usize].is_none() {
            return Ok(());
        }
        let leaving = match (from, to) {
            (_, Loc::Worn(OFF_HAND)) | (Loc::Worn(OFF_HAND), _) => MAIN_HAND,
            _ => OFF_HAND,
        };
        let dest = if self.get(from).is_none() && matches!(from, Loc::Pack(_) | Loc::Bag { .. }) {
            from
        } else {
            self.free_cell(&[]).ok_or(Refusal::NoRoom)?
        };
        let s = self.worn[leaving as usize].take();
        *self.place(dest)? = s;
        Ok(())
    }
}

impl Rules {
    /// A kill's trophy as goods (a pelt, a fang, gear-scrap): named by the mob family
    /// (`loot.json` → `mob_families.<family>.trophy`), worth `value` copper. One family's
    /// trophies share one id, so they stack whatever they are worth.
    pub fn trophy(&self, family: &str, value: u64) -> Goods {
        let name = self
            .loot
            .mob_families
            .get(family)
            .map(|f| f.trophy.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "Trophy".into());
        Goods {
            id: format!("trophy_{family}"),
            name,
            kind: "trophy".into(),
            value,
            weight: 0.2,
        }
    }
}
