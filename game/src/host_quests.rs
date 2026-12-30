//! Quests on the host: talking to the named people of `quests.json`, taking
//! and giving up quests, kills and places counting towards them, and the
//! rewards (XP through [`Host::grant_xp`], coin into the purse, faction
//! standing). Collecting is real: quest things drop onto bodies
//! ([`Host::quest_drops`]), collect steps count the bags after every change
//! to them ([`Host::quest_items`]), and handing in takes the things. The rules are `solvane_rules::quests`; this decides who may talk
//! to whom (near enough, alive) and tells the world ([`Event::Said`],
//! [`Event::Quest`]).

use super::{Event, Host, Refused};
use crate::host::XpFrom;
use crate::intent::PlayerId;
use solvane_base::flat;
use solvane_rules::inventory::{Goods, Inventory, ItemOp, Loc, Thing};
use solvane_rules::quests::{News, QuestBook, Reply, Speaker, Step};
use solvane_rules::{LootSource, UnitId};
use std::sync::Arc;

/// Mutate only via Host::set_quest_person.
#[derive(Default)]
pub(super) struct Posts {
    feet: std::collections::BTreeMap<String, [f32; 3]>,
    /// Who moves about, and how far from their post.
    roams: std::collections::BTreeMap<String, f32>,
    prepared: std::collections::BTreeSet<String>,
    pending: Option<std::thread::JoinHandle<Result<Vec<(String, [f32; 3])>, String>>>,
    next_check: u64,
}

/// Speech, service and trade need the same floor. A customer standing
/// under a raised shop can be within five metres of its keeper.
pub fn interaction_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    if solvane_rules::fight::same_floor(a, b) {
        flat::dist(a, b).hypot(a[1] - b[1])
    } else {
        f32::INFINITY
    }
}

/// How near (m) a player must stand to talk to someone.
pub const TALK_M: f32 = 5.0;

/// A place a quest can send players to: its map id, where and how near counts.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestPlace {
    pub id: String,
    pub at: [f32; 2],
    pub radius: f32,
}

/// The map places quests send players to, each with the ground it takes
/// (an unknown place is an error: no quest step that can never be done).
pub(super) fn quest_places(
    map: &solvane_areas::world::WorldMap,
    book: &QuestBook,
) -> Result<Vec<QuestPlace>, String> {
    book.places()
        .into_iter()
        .map(|id| {
            let p = (map.places.iter().find(|p| p.id == id))
                .ok_or_else(|| format!("quests.json: no map place {id}"))?;
            Ok(QuestPlace {
                radius: p.footprint_m.unwrap_or(40.0).max(25.0),
                at: p.at,
                id,
            })
        })
        .collect()
}

/// Where a named person is to be found by the map alone, before their town is there.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestHome {
    pub person: String,
    /// The place's name as the map writes it.
    pub place: String,
    pub at: [f32; 2],
    pub radius: f32,
}

/// The home of every named person who has a place on the map (who comes with a world event
/// or holds a realm's door has none, and who lives in a dungeon gets theirs by
/// [`Books::with_dungeons`](super::Books::with_dungeons)).
pub(super) fn quest_homes(map: &solvane_areas::world::WorldMap, book: &QuestBook) -> Result<Vec<QuestHome>, String> {
    (book.all_people().filter(|p| p.event().or(p.realm()).or(p.dungeon()).is_none()))
        .map(|person| {
            let id = person.station().unwrap_or(&person.town);
            let p = (map.places.iter().find(|p| p.id == id))
                .ok_or_else(|| format!("quests.json: {}: no map place {id}", person.id))?;
            Ok(QuestHome {
                person: person.id.clone(),
                place: p.name.clone(),
                at: p.at,
                radius: p.footprint_m.unwrap_or(40.0).max(25.0),
            })
        })
        .collect()
}

/// How many of the things the collect step `s` takes are in `inv`'s bags.
pub fn held(inv: &Inventory, s: &Step) -> u32 {
    (inv.cells().into_iter())
        .filter_map(|(_, st)| st)
        .filter(|st| matches!(&st.thing, Thing::Goods(g) if s.takes(g)))
        .map(|st| st.count)
        .sum()
}

impl Host {
    /// Dedicated hosts need these desks before any surface town streams.
    pub(crate) fn install_below_market(&mut self, w: &solvane_areas::dungeon::Warren) -> Result<(), String> {
        for (person, [x, y, z], _) in crate::townsfolk::below_market::POSTS {
            let floor = w.dry_floor_below([x, y + 1.5, z], 3.)
                .ok_or_else(|| format!("No dry post for {person} in the Underways"))?;
            self.set_quest_person(person, [x, floor, z]);
        }
        Ok(())
    }

    /// The dial is a permanent clue. Opening it helps the party, but each
    /// witness needs to stand beside it to read the lower sight.
    pub fn install_tide_dial(&mut self, at: [f32; 3]) -> Result<(), String> {
        self.install_mechanism(super::Mechanism::key_source(
            crate::towns::TIDE_DIAL,
            at,
            "Sight the drowned temple",
            "A third glimmer moves below the fork",
        ))
    }

    /// The world's quests (`data/world/<world>/quests.json`). A world takes all its
    /// [`Books`](super::Books) at once.
    pub(crate) fn set_quests(&mut self, book: Arc<QuestBook>) {
        self.quest_book = Some(book);
    }

    pub fn quests(&self) -> Option<&QuestBook> {
        self.quest_book.as_deref()
    }

    /// Where the named people stand now (the game puts them in the towns).
    pub fn set_quest_person(&mut self, id: &str, feet: [f32; 3]) {
        self.quest_people.feet.insert(id.to_string(), feet);
    }

    /// Who moves about, and how far from their post (`FolkSpec::roams`). Each screen
    /// knows where it draws them. The host only knows that they are no farther off.
    pub(super) fn set_quest_roams(&mut self, roams: std::collections::BTreeMap<String, f32>) {
        self.quest_people.roams = roams;
    }

    /// They are not to be found anywhere just now.
    pub(super) fn quest_person_gone(&mut self, id: &str) {
        self.quest_people.feet.remove(id);
    }

    /// Guests get the same authoritative desks without spawning a second
    /// town's scenery, watch, actors or sound in the host's local world.
    pub fn guest_posts(&mut self, local: PlayerId, towns: &crate::towns::NearTowns) -> Result<(), String> {
        if self.is_mirror() { return Ok(()); }
        if let Some(job) = &self.quest_people.pending {
            if !job.is_finished() { return Ok(()); }
            let job = self.quest_people.pending.take().unwrap();
            for (id, feet) in job.join().map_err(|_| "Town post worker failed")?? {
                self.set_quest_person(&id, feet);
            }
        }
        if self.players.len() <= 1 || self.tick < self.quest_people.next_check { return Ok(()); }
        self.quest_people.next_check = self.tick + 10;
        let Some(book) = self.quest_book.clone() else { return Ok(()); };
        let guests: Vec<_> = self.players().filter(|(id, _)| *id != local)
            .map(|(_, p)| p.feet.into()).collect();
        let map = towns.map();
        if let Some(id) = map.guest_town(&guests, &self.quest_people.prepared) {
            self.quest_people.prepared.insert(id.clone());
            self.quest_people.pending = Some(engine::parallel::spawn_background("town-posts", move || {
                map.service_posts(&id, &book)
            }).map_err(|e| e.to_string())?);
        }
        Ok(())
    }

    /// The places quests send players to; a player within `radius` of one
    /// has reached it.
    pub(super) fn set_quest_places(&mut self, places: Vec<QuestPlace>) {
        self.quest_places = places;
    }

    /// Use the same centre and arrival radius for guidance and quest credit.
    pub(crate) fn quest_place(&self, id: &str) -> Option<&QuestPlace> {
        self.quest_places.iter().find(|p| p.id == id)
    }

    pub(super) fn set_quest_homes(&mut self, homes: Vec<QuestHome>) {
        self.quest_homes = homes;
    }

    /// The place to look for a named person who is too far off to be in the world.
    pub fn quest_home(&self, person: &str) -> Option<&QuestHome> {
        self.quest_homes.iter().find(|h| h.person == person)
    }

    /// Where a named person stands, if they are in the world.
    pub fn quest_person(&self, id: &str) -> Option<[f32; 3]> {
        self.quest_people.feet.get(id).copied()
    }

    pub(crate) fn speaker(&self, who: PlayerId) -> Option<Speaker> {
        let p = self.players.get(&who)?;
        let people =
            (self.rules.races.get(&p.kit.race)).map_or(p.kit.race.clone(), |r| r.name.clone());
        let class =
            (self.rules.classes.get(&p.kit.class)).map_or(p.kit.class.clone(), |c| c.name.clone());
        Some(Speaker {
            name: p.name.clone(),
            class,
            people,
            level: p.kit.level,
        })
    }

    /// Whether `who` may talk to `person` now; refuses (an event) if not.
    fn may_talk(&mut self, who: PlayerId, person: &str) -> bool {
        let (Some(p), Some(at)) = (self.players.get(&who), self.quest_people.feet.get(person)) else {
            self.emit(Event::Refused {
                who,
                why: Refused::NoOne,
            });
            return false;
        };
        let roams_m = self.quest_people.roams.get(person).copied().unwrap_or(0.0);
        let why = if p.dead_since.is_some() {
            Some(Refused::Dead)
        } else if interaction_distance(p.feet, *at) > TALK_M + roams_m {
            Some(Refused::TooFar)
        } else {
            None
        };
        if let Some(why) = why {
            self.emit(Event::Refused { who, why });
            return false;
        }
        self.quest_book.is_some()
    }

    pub(super) fn talk(
        &mut self, who: PlayerId, person: &str, keyword: Option<&str>,
        choices: Option<&[(String, u32)]>,
    ) {
        if !self.may_talk(who, person) {
            return;
        }
        let (Some(book), Some(speaker)) = (self.quest_book.clone(), self.speaker(who)) else {
            return;
        };
        // What is handed in must be in the bags now.
        self.quest_items(who);
        let rules = self.rules;
        let day = self.trade_day();
        let p = self.players.get_mut(&who).expect("checked in may_talk");
        let access = p.kit.quest_access(day);
        // A hand-in commits the journal and its equipment together, even
        // when a single reply completes several quests.
        let mut next = p.kit.quests.clone();
        let r = match keyword {
            None => book.hail_for(rules, &mut next, person, &speaker, access),
            Some(k) => book.say_for(rules, &mut next, person, k, &speaker, access),
        };
        let mut reply: Reply = match r {
            Ok(r) => r,
            Err(e) => {
                crate::glog!("solvane: talking to {person}: {e}");
                self.emit(Event::Refused {
                    who,
                    why: Refused::NoOne,
                });
                return;
            }
        };
        let completed: Vec<_> = reply.news.iter().filter_map(|n| match n {
            News::Completed { quest, .. } => Some(quest.clone()),
            _ => None,
        }).collect();
        if let Some(selected) = choices {
            if !selected.iter().map(|(id, _)| id).eq(&completed) {
                let reply = Reply {
                    person: person.into(),
                    text: if completed.is_empty() { "Things have changed. Speak to me again." }
                        else { "Ready to hand in?" }.into(),
                    review: completed,
                    keyword: keyword.map(str::to_owned),
                    ..Reply::default()
                };
                self.emit(Event::Said { who, reply });
                return;
            }
        }
        if !completed.is_empty() {
            let mut inv = p.inventory.clone();
            match Self::hand_over(rules, &book, &mut inv, &completed, choices) {
                Ok(receipt) => {
                    p.inventory = inv;
                    reply.text.push_str(&receipt);
                }
                Err(text) => {
                    let reply = Reply { person: person.into(), text, ..Reply::default() };
                    self.emit(Event::Said { who, reply });
                    return;
                }
            }
        }
        p.kit.quests = next;
        let news = reply.news.clone();
        self.emit(Event::Said { who, reply });
        for n in news {
            self.quest_news(who, n);
        }
    }

    pub(super) fn accept_quest(&mut self, who: PlayerId, quest: &str) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        // Only from its giver, face to face.
        let giver = book.quest(quest).map(|q| q.giver.clone());
        if let Some(g) = &giver {
            if !self.may_talk(who, g) {
                return;
            }
        }
        let day = self.trade_day();
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        let mut next = p.kit.quests.clone();
        match book.accept(&mut next, quest, p.kit.quest_access(day)) {
            Ok(news) => {
                p.kit.quests = next;
                self.quest_news(who, news);
                // Fangs looted before the quest was taken count from the start.
                self.quest_items(who);
            }
            Err(why) => self.emit(Event::QuestRefused {
                who,
                quest: quest.to_string(),
                why,
            }),
        }
    }

    pub(super) fn dismiss_lead(&mut self, who: PlayerId, quest: &str) {
        let Some(book) = self.quest_book.clone() else { return };
        let day = self.trade_day();
        let Some(p) = self.players.get_mut(&who) else { return };
        let mut next = p.kit.quests.clone();
        if let Some(news) = book.dismiss_lead(&mut next, quest, p.kit.quest_access(day)) {
            p.kit.quests = next;
            self.quest_news(who, news);
        }
    }

    pub(super) fn abandon_quest(&mut self, who: PlayerId, quest: &str) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if let Some(news) = book.abandon(&mut p.kit.quests, quest) {
            self.quest_news(who, news);
        }
    }

    /// Demos and verify runs: `who` is on `quest` at once (no giver near),
    /// with `things` in the bags.
    pub fn demo_quest(&mut self, who: PlayerId, quest: &str, things: Vec<(Thing, u32)>) {
        let rules = self.rules;
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        for (thing, count) in things {
            let _ = p.inventory.apply(rules, ItemOp::Take { thing, count });
        }
        (p.kit.quests.active).insert(quest.to_string(), Default::default());
        self.quest_items(who);
    }

    /// A mob died: it counts for everyone who shares its XP (the party in range).
    pub(super) fn quest_kill(&mut self, credit: &super::items::KillCredit) {
        let unit = credit.unit();
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let creature = m.creature.clone();
        let war_camp = self.war_camp_of(m).map(str::to_string);
        self.seals_earned(credit, &creature);
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        // The body holds the quest things of the player whose loot it is
        // (`roll_loot`). The others who share the kill get theirs straight
        // into their bags: collect credit goes to everyone on the quest.
        let rules = self.rules;
        for &w in credit.sharers() {
            let p = self.players.get_mut(&w).expect("listed above");
            for n in book.on_kill_of(&mut p.kit.quests, &creature, war_camp.as_deref()) {
                self.quest_news(w, n);
            }
            if w == credit.owner() {
                continue;
            }
            let mut taken = vec![];
            for g in self.quest_drops(w, unit, &creature) {
                let (name, thing) = (g.name.clone(), Thing::Goods(g.clone()));
                let p = self.players.get_mut(&w).expect("listed above");
                match p.inventory.apply(rules, ItemOp::Take { thing, count: 1 }) {
                    Ok(_) => taken.push(name),
                    Err(why) => {
                        self.put_loot(unit, w, vec![(Thing::Goods(g), 1)]);
                        self.emit(Event::ItemRefused { who: w, why });
                    }
                }
            }
            if !taken.is_empty() {
                self.emit(Event::Looted {
                    who: w,
                    corpse: unit,
                    coin: 0,
                    things: taken,
                });
                self.quest_items(w);
            }
        }
    }

    /// The keepers of the Loom-Key's pieces: each sharer of the kill earns
    /// the piece once, on its quest or not.
    fn seals_earned(&mut self, credit: &super::items::KillCredit, creature: &str) {
        let book = self.quest_book.clone();
        for seal in self.rules.endgame.access.seals.iter().filter(|s| s.bosses.iter().any(|b| b == creature)) {
            for &who in credit.sharers() {
                if self.is_companion(who) {
                    continue;
                }
                let log = &mut self.players.get_mut(&who).expect("kill recipient").kit.quests;
                if log.seals.contains(&seal.id) {
                    continue;
                }
                let news = match &book {
                    Some(book) => book.on_seal(log, &seal.id),
                    None => {
                        log.seals.insert(seal.id.clone());
                        vec![]
                    }
                };
                self.emit(Event::SealEarned { who, name: seal.name.clone() });
                for n in news {
                    self.quest_news(who, n);
                }
            }
        }
    }

    /// The quest things the kill of `unit` (a `creature`) leaves on its body
    /// for `who`, whose loot it is: one for each collect step they are on
    /// that names the creature, by the step's chance. One roll per kill,
    /// player and step, from the loot seed (replays, co-op).
    pub(super) fn quest_drops(&self, who: PlayerId, unit: UnitId, creature: &str) -> Vec<Goods> {
        let (Some(book), Some(p)) = (self.quest_book.as_deref(), self.players.get(&who)) else {
            return vec![];
        };
        // What lies unlooted on their other kills counts as had: two bodies
        // never hold three fetishes for a quest that asks for two.
        let lying = |s: &Step| -> u32 {
            (self.corpses.values())
                .flatten()
                .filter(|c| c.owner == who)
                .flat_map(|c| &c.things)
                .filter(|(t, _)| matches!(t, Thing::Goods(g) if s.takes(g)))
                .map(|(_, n)| *n)
                .sum()
        };
        let roll = |salt: u64| {
            engine::rng::unit_of_u64(engine::rng::mix64(
                self.loot_seed
                    ^ (unit as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ (who.0 as u64) << 56
                    ^ salt << 40
                    ^ self.tick,
            ))
        };
        (book.drops(&p.kit.quests, creature, &|s| {
            held(&p.inventory, s) + lying(s)
        }))
        .into_iter()
        .enumerate()
        .filter(|(i, d)| roll(*i as u64) < d.chance)
        .map(|(_, d)| d.thing)
        .collect()
    }

    /// `who`'s bags changed, or they took a quest: collect steps count what
    /// the bags hold now. Called after every change to a player's things.
    pub(super) fn quest_items(&mut self, who: PlayerId) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if p.kit.quests.active.is_empty() {
            return;
        }
        let inv = &p.inventory;
        let news = book.on_items(&mut p.kit.quests, &|s| held(inv, s));
        for n in news {
            self.quest_news(who, n);
        }
    }

    /// The things of `quest`'s collect steps leave `who`'s bags: handed in
    /// (what each step asked for), or the quest given up. A quest thing has
    /// no other use, so none of it stays behind either way; trophies are
    /// ordinary loot and stay unless handed in.
    fn quest_things_leave(
        rules: &solvane_rules::Rules, book: &QuestBook, inv: &mut Inventory,
        quest: &str, handed_in: bool,
    ) -> Result<(), String> {
        for s in book.takes(quest) {
            let mut left = match (s.trophy.is_some(), handed_in) {
                (true, true) => s.count,
                (true, false) => 0,
                (false, _) => u32::MAX,
            };
            if handed_in && held(inv, s) < s.count {
                return Err("You no longer have everything I need.".into());
            }
            // Sweep old saves' banked quest goods too. Ordinary banked trophies stay.
            let mut cells = inv.cells();
            if s.trophy.is_none() {
                cells.extend(inv.vault(rules));
            }
            let stacks: Vec<(Loc, u32)> = cells.into_iter()
                .filter_map(|(l, st)| st.map(|st| (l, st)))
                .filter(|(_, st)| matches!(&st.thing, Thing::Goods(g) if s.takes(g)))
                .map(|(l, st)| (l, st.count))
                .collect();
            for (from, n) in stacks {
                let count = n.min(left);
                if count == 0 {
                    break;
                }
                inv.apply(rules, ItemOp::Give { from, count }).map_err(|why| why.message())?;
                left -= count;
            }
        }
        Ok(())
    }

    fn hand_over(
        rules: &solvane_rules::Rules, book: &QuestBook, inv: &mut Inventory,
        completed: &[String], choices: Option<&[(String, u32)]>,
    ) -> Result<String, String> {
        for id in completed {
            Self::quest_things_leave(rules, book, inv, id, true)?;
        }
        let mut receipt = String::new();
        for (i, id) in completed.iter().enumerate() {
            let q = book.quest(id).expect("completed by this book");
            if !q.equipment { continue; }
            let offer = LootSource::Quest { class: &inv.owner.class, quest: q };
            let gear = rules.loot(&offer, 0).map_err(|e| e.to_string())?.items;
            // Scripted conversations take the first upgrade, otherwise the first piece.
            let index = choices.map_or_else(
                || gear.iter().position(|g| inv.is_upgrade(rules, g)).unwrap_or(0),
                |c| c[i].1 as usize,
            );
            let item = gear.into_iter().nth(index).ok_or("Choose one of the offered items.")?;
            receipt.push_str(&format!("\n\nReceived {}.", item.name));
            let thing = Thing::Gear(Box::new(item));
            inv.apply(rules, ItemOp::Take { thing, count: 1 })
                .map_err(|why| format!("{} Make room and speak to me again.", why.message()))?;
        }
        Ok(receipt)
    }

    /// Check map visits and reachable discoveries for each active journal on the host tick.
    pub(super) fn quest_places_reached(&mut self) {
        let Some(book) = self.quest_book.clone() else {
            return;
        };
        let mut found = vec![];
        let mut studied = vec![];
        for (w, p) in &self.players {
            if p.kit.quests.active.is_empty() || p.dead_since.is_some() {
                continue;
            }
            // Shared clues require a personal visit. A diver can also bring
            // an impression back to the giver before accepting the job.
            for id in book.clues(&p.kit.quests) {
                if self.can_study(*w, id) {
                    studied.push((*w, id.to_owned()));
                }
            }
            for place in &self.quest_places {
                let d = flat::dist(p.feet, place.at);
                if d <= place.radius {
                    found.push((*w, place.id.clone()));
                }
            }
        }
        for (w, fixture) in studied {
            let p = self.players.get_mut(&w).expect("listed above");
            let news = book.on_discovery(&mut p.kit.quests, &fixture);
            if !news.is_empty() && fixture == solvane_rules::quests::fixtures::DARK_COMPASS {
                self.stir_picture();
            }
            for n in news {
                self.quest_news(w, n);
            }
        }
        for (w, place) in found {
            let p = self.players.get_mut(&w).expect("listed above");
            for n in book.on_reach(&mut p.kit.quests, &place) {
                self.quest_news(w, n);
            }
        }
    }

    /// Tells the world and pays what a quest finished brings.
    fn quest_news(&mut self, who: PlayerId, news: News) {
        if let News::Abandoned { quest } = &news {
            if let (Some(book), Some(p)) = (&self.quest_book, self.players.get_mut(&who)) {
                let left = Self::quest_things_leave(self.rules, book, &mut p.inventory, quest, false);
                if let Err(e) = left {
                    crate::glog!("solvane: {quest} was given up but its things stay: {e}");
                }
                for pile in self.corpses.values_mut().flatten().filter(|c| c.owner == who) {
                    pile.things.retain(|(t, _)| !matches!(t, Thing::Goods(g)
                        if book.takes(quest).iter().any(|s| s.trophy.is_none() && s.takes(g))));
                }
                self.corpses.retain(|_, piles| {
                    piles.retain(|c| !c.things.is_empty());
                    !piles.is_empty()
                });
            }
        }
        if let News::Completed { quest, reward } = &news {
            let (quest, reward) = (quest.clone(), reward.clone());
            if let Some(p) = self.players.get_mut(&who) {
                if reward.coin > 0 {
                    let _ = p.inventory.apply(self.rules, ItemOp::Coin(reward.coin));
                }
            }
            self.change_standing(who, &reward.standing);
            let kept = self.quest_book.as_ref().and_then(|b| b.quest(&quest)?.keepsake);
            if let Some(keepsake) = kept {
                self.give_keepsake(who, keepsake);
            }
            self.complete_field_lesson(who, &quest);
            // The note tells what the hand-in really pays in this world.
            let told = solvane_rules::quests::Reward { xp: reward.xp * self.xp_rate(), ..reward.clone() };
            self.emit(Event::Quest { who, news: News::Completed { quest: quest.clone(), reward: told } });
            self.grant_xp(who, reward.xp, XpFrom::Quest { id: quest });
            // Another quest may have counted the same things.
            self.quest_items(who);
            return;
        }
        self.emit(Event::Quest { who, news });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use solvane_areas::{Site, SiteKind};
    
    
    

    use solvane_rules::test_rules as rules;

    pub(super) fn host() -> Host {
        let book = QuestBook::load(
            solvane_base::repo::data().join("world/veridia/quests.json"),
            rules(),
        )
        .unwrap();
        let sites: Vec<Site> = vec![Site {
            name: "Barrow".into(),
            kind: SiteKind::Poi,
            at: [10.0, 0.0],
            radius_m: 5.0,
            points: vec![[10.0, 0.0]],
        }];
        let mut h = Host::new(rules(), crate::host::OpenGround, "Downs", sites);
        h.set_quests(Arc::new(book));
        h
    }

    fn events(h: &mut Host) -> Vec<Event> {
        h.take_events().into_iter().map(|e| e.event).collect()
    }

    #[test]
    fn dismissing_velas_lead_is_personal_and_cannot_drop_an_accepted_job() {
        let mut h = host();
        let id = "the_upstairs_rats";
        h.set_quest_person("vela_velvet", [0.; 3]);
        let [me, friend] = ["Ava", "Bea"].map(|name| {
            let mut kit = crate::host::Kit::new("ranger", "elf", 3);
            kit.quests.done.insert("number_twelve".into());
            h.join_as(name, kit, [0.; 3], 0.).unwrap()
        });
        let shown = |h: &Host, who| h.quests().unwrap().leads(&h.player(who).unwrap().kit.quests, 3.into())
            .iter().any(|l| l.quest.id == id);
        h.apply_intent(me, Intent::converse("vela_velvet", None));
        assert!(shown(&h, me));
        let bags = h.inventory(me).unwrap().clone();
        h.apply_intent(me, Intent::DismissLead(id.into()));
        assert!(!shown(&h, me) && shown(&h, friend));
        assert_eq!(h.inventory(me).unwrap(), &bags);
        assert!(events(&mut h).iter().any(|e| matches!(e,
            Event::Quest { who, news: News::LeadDismissed { quest } } if *who == me && quest == id)));
        h.apply_intent(me, Intent::AcceptQuest(id.into()));
        h.apply_intent(me, Intent::DismissLead(id.into()));
        assert!(h.player(me).unwrap().kit.quests.active.contains_key(id));
        h.apply_intent(me, Intent::AbandonQuest(id.into()));
        assert!(!shown(&h, me) && !h.player(me).unwrap().kit.quests.active.contains_key(id));
    }

    #[test]
    fn the_tree_house_shop_cannot_be_used_from_below() {
        let mut h = host();
        let me = h
            .join_as(
                "Ava",
                crate::host::Kit::new("ranger", "elf", 1),
                [0.; 3],
                0.,
            )
            .unwrap();
        assert!(interaction_distance([0.; 3], [0., 2., 0.]).is_finite());
        assert!(interaction_distance([0.; 3], [0., 2.01, 0.]).is_infinite());
        for module in [
            include_str!("host_bank.rs"),
            include_str!("host_trade.rs"),
            include_str!("host_services.rs"),
        ] {
            assert!(module.contains("interaction_distance(") && !module.contains(".quest_people"));
        }
        let id = "rowan_spindle";
        let hail = Intent::Hail { person: id.into() };
        h.set_quest_person(id, [0., 3.6, 0.]);
        h.apply_intent(me, hail.clone());
        assert!(events(&mut h).iter().any(|e| matches!(
            e,
            Event::Refused {
                why: Refused::TooFar,
                ..
            }
        )));
        assert!(h.counter(me, id).is_err());
        h.put_player(me, [1., 3.6, 0.], 0.);
        h.apply_intent(me, hail);
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::Said { .. })));
        assert_eq!(h.counter(me, id).unwrap().trade, "outfitter");
    }

    #[test]
    fn every_badge_choice_can_be_equipped_by_its_recipient() {
        let h = host();
        let book = h.quests().unwrap();
        let quest = book.quest("one_badge_two_owners").unwrap();
        let rules = rules();
        for class in rules.classes.keys() {
            let owner = solvane_rules::inventory::Owner {
                class: class.clone(),
                level: rules.character.start.level,
            };
            let fresh = Inventory::new_character(rules, owner, 0, 11).unwrap();
            let offer = rules.loot(&LootSource::Quest { class, quest }, 0).unwrap();
            assert_eq!(offer.items.len(), 3);
            for (index, item) in offer.items.iter().enumerate() {
                let mut inv = fresh.clone();
                let pick = [(quest.id.clone(), index as u32)];
                Host::hand_over(rules, book, &mut inv, std::slice::from_ref(&quest.id), Some(&pick))
                    .unwrap();
                let (from, _) = inv.cells().into_iter()
                    .find(|(_, s)| s.and_then(|s| s.thing.gear()) == Some(item))
                    .unwrap_or_else(|| panic!("{class} did not receive {}", item.name));
                inv.apply(rules, ItemOp::Equip { from })
                    .unwrap_or_else(|e| panic!("{class} cannot equip {}: {e:?}", item.name));
                assert!(inv.worn_iter().any(|w| w.item == item));
            }
        }
    }

    #[test]
    fn market_stories_visit_each_district_and_pay_on_return() {
        let mut h = host();
        let me = h.join("Linn", [0.; 3], 0.);
        for (quest, giver, word, trader, keeper) in [
            ("the_fourth_stroke", "orrin_bell", "hammer", "brakka", "drinn"),
            ("the_broth_song", "niva_rime", "song", "helka", "arvi"),
            ("a_fish_of_ash", "whittle_post", "fish", "sireth", "iseth"),
            ("a_light_in_the_register", "lorn_pear", "light", "ilva_prism", "sael_ink"),
            ("the_hive_that_walked", "sennel", "bees", "marrel_hive", "nemi_bark"),
        ] {
            h.set_quest_person(giver, [1., 0., 0.]);
            h.set_quest_person(trader, [1., 60., 0.]);
            h.set_quest_person(keeper, [1., 80., 0.]);
            h.apply_intent(me, Intent::Ask { person: giver.into(), keyword: word.into() });
            assert!(events(&mut h).iter().any(|e| matches!(e, Event::Said { reply, .. }
                if reply.offer.as_deref() == Some(quest))));
            h.apply_intent(me, Intent::AcceptQuest(quest.into()));
            assert!(h.counter(me, trader).is_err());
            for (id, y) in [(trader, 60.), (keeper, 80.), (giver, 0.)] {
                h.put_player(me, [0., y, 0.], 0.);
                h.apply_intent(me, Intent::Hail { person: id.into() });
            }
            assert!(h.player(me).unwrap().kit.quests.done.contains(quest), "{quest}");
        }
    }

    #[test]
    fn first_return_needs_space_and_pays_only_once() {
        let mut h = host();
        let me = h
            .join_as(
                "Ava",
                crate::host::Kit::new("paladin", "human", 1),
                [0.; 3],
                0.,
            )
            .unwrap();
        let id = "the_linnet_by_land";
        let giver = "nellis_stern";
        h.set_quest_person(giver, [1., 0., 0.]);
        h.set_quest_person("ysolde_varre", [1., 0., 0.]);
        h.apply_intent(me, Intent::AcceptQuest(id.into()));
        h.apply_intent(
            me,
            Intent::Hail {
                person: "ysolde_varre".into(),
            },
        );
        let inv = &mut h.players.get_mut(&me).unwrap().inventory;
        let fill = Thing::Gear(Box::new(rules().loot(&solvane_rules::LootSource::FirstReturn(inv), 9).map(|d| d.items.into_iter().next()).unwrap().unwrap()));
        while inv
            .apply(
                rules(),
                ItemOp::Take {
                    thing: fill.clone(),
                    count: 1,
                },
            )
            .is_ok()
        {}
        let from = inv
            .cells()
            .into_iter()
            .find(|(_, s)| s.is_some_and(|s| s.thing == fill))
            .unwrap()
            .0;
        let before = h.player(me).unwrap().kit.clone();
        let _ = events(&mut h);
        let preview = Intent::converse(giver, None);
        h.apply_intent(me, preview);
        assert!(events(&mut h).iter().any(|e| matches!(e, Event::Said { reply, .. }
            if reply.review == [id] && reply.news.is_empty())));
        assert_eq!(h.player(me).unwrap().kit, before);
        let turn_in = Intent::Converse {
            person: giver.into(), keyword: None, choices: vec![(id.into(), 2)],
        };
        h.apply_intent(me, turn_in.clone());
        assert_eq!(h.player(me).unwrap().kit, before);
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::Said { reply, .. }
            if reply.text.contains("Make room") && reply.news.is_empty())));
        h.players
            .get_mut(&me)
            .unwrap()
            .inventory
            .apply(rules(), ItemOp::Give { from, count: 1 })
            .unwrap();
        h.apply_intent(me, turn_in.clone());
        assert!(h.player(me).unwrap().kit.quests.done.contains(id));
        assert!(events(&mut h)
            .iter()
            .any(|e| matches!(e, Event::Said { reply, .. }
            if reply.text.contains("Received "))));
        let paid = h.inventory(me).unwrap().clone();
        let wanted = rules().loot(&solvane_rules::LootSource::Quest { class: "paladin", quest: h.quests().unwrap().quest(id).unwrap() }, 0).map(|d| d.items).unwrap();
        assert!(paid.cells().iter().any(|(_, cell)| cell.and_then(|s| s.thing.gear()) == Some(&wanted[2])));
        h.apply_intent(me, turn_in);
        assert_eq!(h.inventory(me).unwrap(), &paid);
        assert!(!events(&mut h).iter().any(|e| matches!(e, Event::Xp { .. })));
    }

    #[test]
    fn who_moves_about_is_talked_to_wherever_they_are_and_nobody_else() {
        let mut h = host();
        let folk = crate::townsfolk::FolkSpec::load(solvane_base::repo::game()).unwrap();
        let books = crate::host::Books::people_only(h.quest_book.clone().unwrap()).with_roams(&folk);
        h.set_books(&books);
        let me = h.join("Ava", [0.0, 0.0, 12.0], 0.0);
        for (person, answers) in [("th_accountant", true), ("maren_holt", false)] {
            h.set_quest_person(person, [0.0; 3]);
            h.apply_intent(me, Intent::Hail { person: person.into() });
            assert_eq!(events(&mut h).iter().any(|e| matches!(e, Event::Said { .. })), answers, "{person}");
        }
    }

    #[test]
    fn a_sergeant_gives_a_kill_quest_that_kills_finish_and_hand_in_pays() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        // Too far away first.
        h.set_quest_person("maren_holt", [20.0, 0.0, 0.0]);
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        assert!(events(&mut h).iter().any(|e| matches!(
            e,
            Event::Refused {
                why: Refused::TooFar,
                ..
            }
        )));
        h.set_quest_person("maren_holt", [2.0, 0.0, 0.0]);
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        let said = events(&mut h);
        let reply = said
            .iter()
            .find_map(|e| match e {
                Event::Said { reply, .. } => Some(reply.clone()),
                _ => None,
            })
            .expect("she answers");
        assert!(reply.keywords.iter().any(|k| k == "redjaws"), "{reply:?}");
        h.apply_intent(
            me,
            Intent::Ask {
                person: "maren_holt".into(),
                keyword: "redjaws".into(),
            },
        );
        let offer = events(&mut h)
            .iter()
            .find_map(|e| match e {
                Event::Said { reply, .. } => reply.offer.clone(),
                _ => None,
            })
            .expect("she offers a quest");
        assert_eq!(offer, "redjaws_by_the_road");
        h.apply_intent(me, Intent::AcceptQuest(offer.clone()));
        assert!(events(&mut h).iter().any(|e| matches!(
            e,
            Event::Quest {
                news: News::Accepted { .. },
                ..
            }
        )));
        // Four kills.
        for _ in 0..4 {
            let prey = h.spawn_test_prey(me, "redjaw_scout", 1.5).unwrap();
            h.apply_intent(me, Intent::Target(Some(prey as u32)));
            h.apply_intent(me, Intent::AutoAttack(true));
            let mut t = 0;
            while h.fight().unit(prey).alive() && t < 400 {
                h.tick();
                t += 1;
            }
            assert!(!h.fight().unit(prey).alive());
        }
        let ev = events(&mut h);
        assert!(
            ev.iter().any(|e| matches!(
                e,
                Event::Quest {
                    news: News::Advanced { .. },
                    ..
                }
            )),
            "the kills are done: {:?}",
            ev.iter()
                .filter(|e| matches!(e, Event::Quest { .. }))
                .collect::<Vec<_>>()
        );
        let coin0 = h.player(me).unwrap().inventory.coin();
        let xp0 = h.player(me).unwrap().kit.xp;
        // Just one point still fits. The event must match the actual gain.
        let yeomanry = "valenport_yeomanry";
        let cap = h.rules.factions.range.max;
        let to_edge = cap - 1.0 - h.standing_of(me, yeomanry);
        h.change_standing(me, &[(yeomanry.into(), to_edge)]);
        h.take_events();
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        let ev = events(&mut h);
        let reward = ev
            .iter()
            .find_map(|e| match e {
                Event::Quest {
                    news: News::Completed { reward, .. },
                    ..
                } => Some(reward.clone()),
                _ => None,
            })
            .expect("handed in");
        let p = h.player(me).unwrap();
        assert_eq!(p.inventory.coin(), coin0 + reward.coin);
        assert!(p.kit.xp > xp0 || p.kit.level > 10, "XP paid");
        assert!(p.kit.quests.done.contains("redjaws_by_the_road"));
        assert_eq!(h.standing_of(me, yeomanry), cap);
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Standing { who, faction, by }
                if *who == me && faction == yeomanry && *by == 1.0
        )));
    }

    /// Kills a one-hit `creature` in front of `me`; returns its unit.
    pub(super) fn kill(h: &mut Host, me: PlayerId, creature: &str) -> UnitId {
        let prey = h.spawn_test_prey(me, creature, 1.5).unwrap();
        h.apply_intent(me, Intent::Target(Some(prey as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        for _ in 0..400 {
            if !h.fight().unit(prey).alive() {
                break;
            }
            h.tick();
        }
        assert!(!h.fight().unit(prey).alive());
        prey
    }

    #[test]
    fn quest_arrows_turn_with_the_view_and_stop_on_arrival() {
        use crate::quest_ui::Compass;
        use crate::townsfolk::Giver;
        use solvane_rules::quests::Destination::*;
        let mut h = host();
        h.set_quest_places(vec![QuestPlace {
            id: "salvage_beach".into(), at: [0., 50.], radius: 25.,
        }]);
        h.install_mechanism(crate::host::Mechanism::key_source(
            "test/dial", [12., 0., 0.], "Read", "Dial",
        )).unwrap();
        let givers = [Giver {
            id: "boro_rivet".into(), name: "Boro Rivet".into(), entity: None,
            feet: [-160., 0., 0.].into(), seen: [-160., 0., 0.].into(), yaw_deg: 0., town: "cinderwick".into(),
            in_dungeon: false,
        }];
        let mut view = Compass {
            host: &h, floor: None, givers: &givers, feet: [0.; 3], yaw: 0.,
        };
        let boro = Person("boro_rivet");
        let beach = Place("salvage_beach");
        assert_eq!(view.bearing(Person("unknown")), None);
        assert_eq!(view.bearing(boro), Some(90.));
        assert_eq!(view.bearing(beach), Some(0.));
        assert_eq!(view.bearing(Fixture("test/dial")), Some(-90.));
        view.yaw = -90.;
        assert_eq!(view.bearing(boro), Some(0.));
        view.feet = [0., 0., 26.];
        assert_eq!(view.bearing(beach), None);
        view.feet = [-159., 0., 0.];
        assert_eq!(view.bearing(boro), None);
        view.feet = [0., 5., 0.];
        assert_eq!(view.bearing(Fixture("test/dial")), None);
    }

    #[test]
    fn what_leads_the_way_knows_the_very_spot_of_the_followed_errand() {
        use crate::quest_ui::{Compass, QuestUi};
        use crate::townsfolk::Giver;
        let h = host();
        let stands = |id: &str, feet: [f32; 3]| Giver {
            id: id.into(), name: id.into(), entity: None, feet: feet.into(), seen: feet.into(), yaw_deg: 0., town: "somewhere".into(),
            in_dungeon: false,
        };
        let all = [stands("darra_coil", [5., 0., 0.]), stands("th_accountant", [9., 74., 3.])];
        let near = |givers| Compass { host: &h, floor: None, givers, feet: [0.; 3], yaw: 0. };
        let book = h.quests().unwrap();
        let mut ui = QuestUi::new(&solvane_base::repo::game().join("ui"), rules(), Default::default()).unwrap();
        let mut log = solvane_rules::quests::QuestLog::default();
        // Not taken yet: to whoever gives it.
        log.done.insert("the_drawer_that_hums".into());
        ui.track("an_ear_on_the_line");
        assert_eq!(ui.followed(book, &log, 5.into(), &near(&all)), Some([5., 0., 0.]));
        // Taken: to its next stop, floors up.
        book.accept(&mut log, "th_short_way", 5).unwrap();
        ui.track("th_short_way");
        assert_eq!(ui.followed(book, &log, 5.into(), &near(&all)), Some([9., 74., 3.]));
        // Only the town is known of somebody who does not stand there yet.
        assert_eq!(ui.followed(book, &log, 5.into(), &near(&all[..1])), None);
    }

    #[test]
    fn both_shore_crabs_report_progress_before_looting() {
        let mut h = host();
        let me = h.join("Ava", [0.; 3], 0.);
        let id = "teeth_of_the_comb";
        let log = &mut h.player_mut_for_test(me).kit.quests;
        log.done.insert("the_crews_mark".into());
        h.set_quest_person("boro_rivet", [1., 0., 0.]);
        h.apply_intent(me, Intent::AcceptQuest(id.into()));
        assert!(h.player(me).unwrap().kit.quests.active.contains_key(id));
        let mut ui = crate::quest_ui::QuestUi::new(
            &solvane_base::repo::game().join("ui"), rules(), Default::default(),
        ).unwrap();
        for count in 1..=2 {
            kill(&mut h, me, "shore_crab");
            let lines: Vec<_> = events(&mut h).iter()
                .filter_map(|e| ui.on_event(e, me, h.quests().unwrap(), 0.))
                .collect();
            let log = &h.player(me).unwrap().kit.quests;
            if count == 1 {
                assert_eq!(log.active[id].have, 1);
                assert_eq!(lines.last().unwrap(), "Teeth of the Comb · Shore crab 1/2");
            } else {
                assert_eq!(h.quests().unwrap().current_contact(log, id), Some("boro_rivet"));
                assert_eq!(lines.last().unwrap(), "Teeth of the Comb · Return to Boro Rivet 2/2");
            }
        }
    }

    fn count_of(h: &Host, me: PlayerId, name: &str) -> u32 {
        (h.inventory(me).unwrap().cells().into_iter())
            .filter_map(|(_, s)| s)
            .filter(|s| s.thing.name() == name)
            .map(|s| s.count)
            .sum()
    }

    fn quest_news(ev: &[Event]) -> Vec<News> {
        (ev.iter())
            .filter_map(|e| match e {
                Event::Quest { news, .. } => Some(news.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn bone_fetishes_lie_on_the_cacklers_and_the_sergeant_takes_them() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.set_quest_person("maren_holt", [2.0, 0.0, 0.0]);
        // Without the quest a cackler carries no fetish.
        let first = kill(&mut h, me, "redjaw_bone_cackler");
        let fetish_on = |h: &Host, u: UnitId| {
            h.corpses()
                .find(|(c, _)| *c == u)
                .is_some_and(|(_, c)| c.things.iter().any(|(t, _)| t.name() == "Bone Fetish"))
        };
        assert!(!fetish_on(&h, first));
        let p = h.players.get_mut(&me).unwrap();
        p.kit.quests.done.insert("redjaws_by_the_road".into());
        h.apply_intent(me, Intent::AcceptQuest("the_cacklers_stones".into()));
        events(&mut h);
        // With it, each body holds one until two are had: kills alone count nothing.
        let a = kill(&mut h, me, "redjaw_bone_cackler");
        let b = kill(&mut h, me, "redjaw_bone_cackler");
        let c = kill(&mut h, me, "redjaw_bone_cackler");
        assert!(fetish_on(&h, a) && fetish_on(&h, b));
        assert!(!fetish_on(&h, c), "two lie unlooted already: no third");
        assert!(quest_news(&events(&mut h)).is_empty());
        // The loot window marks it as a quest item.
        let view = crate::item_view::loot(&h, me, &crate::loot_click::LootFrom::Corpse(a)).unwrap();
        let card = view
            .things
            .iter()
            .find(|c| c.name == "Bone Fetish")
            .unwrap();
        assert!(
            card.quest
                && card
                    .lines
                    .iter()
                    .any(|(l, _)| l.contains("The Cacklers' Stones"))
        );
        h.apply_intent(
            me,
            Intent::Loot {
                corpse: a as u32,
                index: None,
            },
        );
        assert!(quest_news(&events(&mut h)).contains(&News::Progress {
            quest: "the_cacklers_stones".into(),
            step: 0,
            have: 1,
            need: 2
        }));
        // Not handed in with one.
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        assert!(quest_news(&events(&mut h)).is_empty());
        h.apply_intent(
            me,
            Intent::Loot {
                corpse: b as u32,
                index: None,
            },
        );
        assert!(quest_news(&events(&mut h)).contains(&News::Advanced {
            quest: "the_cacklers_stones".into(),
            step: 1
        }));
        assert_eq!(count_of(&h, me, "Bone Fetish"), 2);
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        let news = quest_news(&events(&mut h));
        assert!(
            news.iter().any(|n| matches!(n, News::Completed { .. })),
            "{news:?}"
        );
        assert_eq!(count_of(&h, me, "Bone Fetish"), 0, "she took them");
    }

    #[test]
    fn a_friend_on_the_quest_gets_a_fetish_from_the_same_kill() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let friend = h.join("Bram", [3.0, 0.0, 0.0], 0.0);
        let far = h.join("Cade", [900.0, 0.0, 0.0], 0.0);
        for w in [me, friend, far] {
            let log = &mut h.players.get_mut(&w).unwrap().kit.quests;
            log.active
                .insert("the_cacklers_stones".into(), Default::default());
        }
        let body = kill(&mut h, me, "redjaw_bone_cackler");
        // Mine lies on the body; my friend's is in their bags and counts; far away, nothing.
        assert!(h.corpses().any(|(u, c)| u == body && c.owner == me));
        assert_eq!(count_of(&h, me, "Bone Fetish"), 0);
        assert_eq!(count_of(&h, friend, "Bone Fetish"), 1);
        assert_eq!(count_of(&h, far, "Bone Fetish"), 0);
        assert_eq!(
            h.player(friend).unwrap().kit.quests.active["the_cacklers_stones"].have,
            1
        );
    }

    #[test]
    fn full_bag_sharer_can_return_for_a_personal_drop_and_cannot_bank_it() {
        let mut h = host();
        let me = h.join("Ava", [0.;3], 0.);
        let guest = h.join("Bram", [1.,0.,0.], 0.);
        let above = h.join("Cade", [1.,9.,0.], 0.);
        for w in [guest, above] {
            h.demo_quest(w, "the_cacklers_stones", vec![]);
        }
        let inv = &mut h.players.get_mut(&guest).unwrap().inventory;
        let fill = Thing::Gear(Box::new(rules().loot(&solvane_rules::LootSource::NewCharacter { class: &inv.owner.class }, 9).unwrap().items.remove(0)));
        while inv.apply(rules(), ItemOp::Take { thing:fill.clone(), count:1 }).is_ok() {}
        let from = inv.cells().into_iter().find(|(_,s)|s.is_some_and(|s|s.thing==fill)).unwrap().0;
        let body = kill(&mut h, me, "redjaw_bone_cackler");
        assert_eq!(count_of(&h, above, "Bone Fetish"),0);
        assert_eq!(count_of(&h, guest, "Bone Fetish"),0);
        assert_eq!(h.corpses().filter(|(u,c)| *u==body && c.owner==guest).count(),1);
        let (_,pile) = h.corpses().find(|(u,c)| *u==body && c.owner==guest).unwrap();
        let i = pile.things.iter().position(|(t,_)| matches!(t,Thing::Goods(g) if g.name=="Bone Fetish")).unwrap();
        h.players.get_mut(&guest).unwrap().inventory.apply(rules(),ItemOp::Give{from,count:1}).unwrap();
        h.loot(guest,body,Some(i));
        assert_eq!(count_of(&h, guest, "Bone Fetish"),1);
        let inv=&mut h.players.get_mut(&guest).unwrap().inventory;
        let from=inv.cells().into_iter().find(|(_,s)|s.is_some_and(|s|matches!(&s.thing,Thing::Goods(g) if g.name=="Bone Fetish"))).unwrap().0;
        assert!(matches!(inv.apply(rules(), ItemOp::Move{from,to:Loc::Vault(0)}),Err(solvane_rules::inventory::Refusal::QuestBound)));
    }

    #[test]
    #[ignore = "slow: builds a distant guest's town"]
    fn guest_can_talk_without_streaming_a_town_on_the_host() {
        use crate::towns::{MapTowns, NearTowns};
        use solvane_areas::{continent::Continent, world::WorldMap};
        let mut h = host();
        let data = solvane_base::repo::data();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let keeper = "mercer_quill";
        let town = &h.quests().unwrap().person(keeper).unwrap().town;
        let [x,z] = map.places.iter().find(|p| &p.id==town).unwrap().at;
        let towns = NearTowns::new(Arc::new(MapTowns::new(Arc::new(Continent::new(map,None,16.)))));
        let me = h.join("Ava", [x+5000.,0.,z],0.);
        let guest = h.join("Bram",[x,0.,z],0.);
        h.guest_posts(me,&towns).unwrap();
        let start = std::time::Instant::now();
        while h.quest_person(keeper).is_none() {
            assert!(start.elapsed().as_secs()<30);
            std::thread::sleep(std::time::Duration::from_millis(5));
            h.tick += 10;
            h.guest_posts(me,&towns).unwrap();
        }
        let feet = h.quest_person(keeper).unwrap();
        h.put_player(guest,feet,0.);
        h.apply_intent(guest,Intent::converse(keeper,None));
        h.apply_intent(me,Intent::converse(keeper,None));
        let ev = events(&mut h);
        assert!(ev.iter().any(|e|matches!(e,Event::Said{who,..} if *who==guest)));
        assert!(ev.iter().any(|e|matches!(e,Event::Refused{who,why:Refused::TooFar} if *who==me)));
        assert_eq!(towns.drawn(),0);
    }


    #[test]
    fn collect_hand_in_frees_the_last_slot_before_awarding_equipment() {
        let mut h=host();
        let id="the_cacklers_stones";
        let mut file=h.quests().unwrap().file.clone();
        let q=file.quests.iter_mut().find(|q|q.id==id).unwrap();
        q.equipment=true;
        let fetish=Thing::Goods(q.steps[0].quest_thing().unwrap());
        h.set_quests(Arc::new(QuestBook::new(file,rules()).unwrap()));
        let guest=h.join("Ava",[0.;3],0.);
        h.set_quest_person("maren_holt",[0.;3]);
        h.demo_quest(guest,id,vec![(fetish,2)]);
        let inv=&mut h.players.get_mut(&guest).unwrap().inventory;
        let fill = Thing::Gear(Box::new(rules().loot(&solvane_rules::LootSource::NewCharacter { class: &inv.owner.class }, 9).unwrap().items.remove(0)));
        while inv.apply(rules(),ItemOp::Take{thing:fill.clone(),count:1}).is_ok() {}
        let claim=|index| Intent::Converse{person:"maren_holt".into(),keyword:None,choices:vec![(id.into(),index)]};
        h.apply_intent(guest,claim(3));
        assert_eq!(count_of(&h,guest,"Bone Fetish"),2);
        assert!(!h.player(guest).unwrap().kit.quests.done.contains(id));
        h.apply_intent(guest,claim(0));
        assert_eq!(count_of(&h,guest,"Bone Fetish"),0);
        assert!(h.player(guest).unwrap().kit.quests.done.contains(id));
    }

    #[test]
    fn fangs_in_the_bags_count_for_the_bounty_and_three_are_handed_over() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.set_quest_person("maren_holt", [2.0, 0.0, 0.0]);
        let give = |h: &mut Host, n: u32| {
            let fang = Thing::Goods(rules().trophy("gnoll", 9));
            let p = h.players.get_mut(&me).unwrap();
            (p.inventory.apply(
                rules(),
                ItemOp::Take {
                    thing: fang,
                    count: n,
                },
            ))
            .unwrap();
        };
        let fang_card = |h: &Host| {
            let v = crate::item_view::inventory(h, me).unwrap();
            (v.cells.into_iter())
                .filter_map(|(l, c)| c.map(|c| (l, c)))
                .find(|(_, c)| c.name == "Gnoll Fang")
                .unwrap()
        };
        // Two fangs looted before anyone asked: marked, so they are not sold blindly.
        give(&mut h, 2);
        let (at, card) = fang_card(&h);
        assert!(card.quest);
        assert!(
            card.lines
                .iter()
                .any(|(l, _)| l.contains("someone is asking")),
            "{:?}",
            card.lines
        );
        // Taking the bounty counts them at once.
        h.apply_intent(me, Intent::AcceptQuest("fangs_for_the_yeomanry".into()));
        assert!(quest_news(&events(&mut h)).contains(&News::Progress {
            quest: "fangs_for_the_yeomanry".into(),
            step: 0,
            have: 2,
            need: 3
        }));
        assert!(
            (fang_card(&h).1.lines.iter()).any(|(l, _)| l.contains("Fangs for the Yeomanry (2/3)"))
        );
        // Two more: done. Throwing the stack away opens the step again.
        give(&mut h, 2);
        h.quest_items(me);
        assert_eq!(
            h.player(me).unwrap().kit.quests.active["fangs_for_the_yeomanry"].step,
            1
        );
        h.apply_intent(me, Intent::Item(ItemOp::Destroy { from: at }));
        let a = h.player(me).unwrap().kit.quests.active["fangs_for_the_yeomanry"].clone();
        assert_eq!((a.step, a.have), (0, 0));
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        assert!(!quest_news(&events(&mut h))
            .iter()
            .any(|n| matches!(n, News::Completed { .. })));
        // Four in the bags: she takes three, one stays, and it is no quest item any more.
        give(&mut h, 4);
        h.quest_items(me);
        h.apply_intent(
            me,
            Intent::Hail {
                person: "maren_holt".into(),
            },
        );
        assert!(quest_news(&events(&mut h))
            .iter()
            .any(|n| matches!(n, News::Completed { .. })));
        assert_eq!(count_of(&h, me, "Gnoll Fang"), 1);
        assert!(!fang_card(&h).1.quest);
    }

    #[test]
    fn every_quest_thing_has_an_icon() {
        let h = host();
        let icons = solvane_base::repo::game().join("ui/icons/items");
        for q in &h.quests().unwrap().file.quests {
            for t in q.steps.iter().filter_map(|s| s.quest_thing()) {
                let icon = icons.join(format!("{}.webp", t.id));
                assert!(
                    icon.exists(),
                    "quest `{}`: no icon {}",
                    q.id,
                    icon.display()
                );
            }
        }
    }

    #[test]
    fn waterproof_contract_works_before_or_after_finding_the_book() {
        use solvane_rules::quests::{fixtures::WATERPROOF_BOOK, Destination};
        let mut h = host();
        let town = [0., 10., 0.];
        let clam = [30., -2.6, 0.];
        let quest = "waterproof_contract";
        let giver = "rissa_brass";
        h.install_waterproof_book(clam).unwrap();
        h.set_quest_person(giver, town);
        h.set_quest_person("boro_rivet", town);
        let kit = crate::host::Kit::new("paladin", "human", 1);
        let a = h.join_as("Ash", kit.clone(), town, 0.).unwrap();
        let b = h.join_as("Reed", kit, clam, 0.).unwrap();
        h.players.get_mut(&b).unwrap().kit.quests.done.insert("the_crews_mark".into());
        h.apply_intent(a, Intent::converse(giver, Some("book".into())));
        assert!(events(&mut h).iter().any(|e| matches!(e, Event::Said { reply, .. }
            if reply.offer.as_deref() == Some(quest))));
        h.apply_intent(a, Intent::AcceptQuest(quest.into()));
        let target = Destination::Fixture(WATERPROOF_BOOK);
        let log = &h.player(a).unwrap().kit.quests;
        assert_eq!(h.quests().unwrap().destination(log, quest), Some(target));
        let view = crate::quest_ui::Compass {
            host: &h, floor: None, givers: &[], feet: town, yaw: 0.,
        };
        assert_eq!(view.bearing(target), Some(-90.));

        // A surface swimmer, even within arm's reach, cannot inspect the cover.
        h.put_player(a, [30., -1., 0.], 0.);
        h.water_report(a, true, false);
        let inspect = Intent::Interact(WATERPROOF_BOOK.into());
        h.apply_intent(a, inspect.clone());
        assert!(!h.players[&a].kit.discovered.contains(WATERPROOF_BOOK));
        h.water_report(a, true, true);
        h.water_report(b, true, true);
        h.apply_intent(b, inspect.clone());
        h.quest_places_reached();
        assert!(!h.mechanism_open(WATERPROOF_BOOK));
        assert_eq!(h.near_mechanism(b), None);
        assert_eq!(h.near_mechanism(a), Some(WATERPROOF_BOOK));
        assert_eq!(h.players[&a].kit.quests.active[quest].step, 0);
        h.apply_intent(a, inspect);
        h.quest_places_reached();
        assert_eq!(h.players[&a].kit.quests.active[quest].step, 1);

        // Reed took the impression before signing. Neither needs another dive.
        for who in [a, b] {
            h.water_report(who, false, false);
            h.put_player(who, town, 0.);
        }
        h.apply_intent(b, Intent::AcceptQuest(quest.into()));
        h.quest_places_reached();
        for who in [a, b] {
            let log = &h.players[&who].kit.quests;
            assert_eq!(h.quests().unwrap().destination(log, quest), Some(Destination::Person(giver)));
            h.apply_intent(who, Intent::converse(giver, None));
            assert!(events(&mut h).iter().any(|e| matches!(e, Event::Said { reply, .. }
                if reply.review == [quest])));
            h.apply_intent(who, Intent::Converse {
                person: giver.into(), keyword: None, choices: vec![(quest.into(), 0)],
            });
            assert!(h.players[&who].kit.quests.done.contains(quest));
            assert!(events(&mut h).iter().any(|e| matches!(e, Event::Said { reply, .. }
                if reply.text.contains("Boro Rivet") && reply.text.contains("rubbing") == (who == b))));
            h.apply_intent(who, Intent::converse("boro_rivet", Some("valve".into())));
            assert!(events(&mut h).iter().any(|e| matches!(e, Event::Said { reply, .. }
                if reply.text.contains("Lower Copper Street"))));
        }
    }

    #[test]
    fn the_tide_dial_requires_a_personal_visit_below_the_span() {
        let mut h = host();
        let dial = [10., 3., 20.];
        let road = [10., 32., 20.];
        let quest = "a_third_glimmer";
        h.install_tide_dial(dial).unwrap();
        h.set_quest_person("irrai_gold", road);
        let mut join = |name| {
            let w = h.join_as(name, super::super::Kit::new("wizard", "drakeborn", 2), road, 0.).unwrap();
            h.apply_intent(w, Intent::AcceptQuest(quest.into()));
            w
        };
        let a = join("Ash");
        let b = join("Reed");
        let read = |h: &mut Host, w| {
            h.apply_intent(w, Intent::Interact(crate::towns::TIDE_DIAL.into()));
            h.quest_places_reached();
        };
        read(&mut h, a);
        assert!(!h.mechanism_open(crate::towns::TIDE_DIAL));
        h.put_player(a, dial, 0.);
        read(&mut h, a);
        assert_eq!(h.player(a).unwrap().kit.quests.active[quest].step, 1);
        assert_eq!(h.player(b).unwrap().kit.quests.active[quest].step, 0);
        h.put_player(b, dial, 0.);
        h.quest_places_reached();
        assert_eq!(h.player(b).unwrap().kit.quests.active[quest].step, 1);
    }

    #[test]
    fn veyn_clues_need_a_visit_but_the_cuff_choice_is_personal() {
        use crate::dungeon::veyn::{BOOK, NICHE, REGISTER, SEAL};
        use crate::host::{Kit, Mechanism};

        let mut h = host();
        let town = [0.; 3];
        let officer = "oren_vale";
        let doctor = "tessa_wynne";
        let first = "after_the_seal";
        let cuff = "the_seventh_niche";
        for id in [officer, doctor] {
            h.set_quest_person(id, town);
        }
        let sign_up = |h: &mut Host, name: &str| {
            let who = h
                .join_as(name, Kit::new("paladin", "human", 34), town, 0.)
                .unwrap();
            for id in [first, cuff] {
                h.apply_intent(who, Intent::AcceptQuest(id.into()));
            }
            who
        };
        let a = sign_up(&mut h, "Anja");
        let stops = [
            (BOOK, [11., 0., 0.]),
            (SEAL, [22., 0., 0.]),
            (REGISTER, [33., 0., 0.]),
            (NICHE, [33., -8., 0.]),
        ];
        for (id, pos) in stops {
            h.install_mechanism(Mechanism::key_source(id, pos, "Read", "Clue"))
                .unwrap();
            h.put_player(a, pos, 0.);
            h.quest_places_reached();
            assert!(h
                .quests()
                .unwrap()
                .clues(&h.player(a).unwrap().kit.quests)
                .any(|s| s == id));
            h.apply_intent(a, Intent::Interact(id.into()));
            h.quest_places_reached();
        }
        // A later visitor gets no credit at the market or through the floor.
        h.put_player(a, town, 0.);
        let b = sign_up(&mut h, "Linn");
        h.quest_places_reached();
        assert_eq!(h.player(b).unwrap().kit.quests.active[first].step, 0);
        for (_, pos) in stops {
            h.put_player(b, pos, 0.);
            h.quest_places_reached();
            h.quest_places_reached();
            if pos == stops[2].1 {
                assert_eq!(h.player(b).unwrap().kit.quests.active[cuff].step, 1);
            }
        }
        h.put_player(b, town, 0.);
        for who in [a, b] {
            for id in [officer, doctor] {
                h.apply_intent(who, Intent::Hail { person: id.into() });
            }
            let done = &h.player(who).unwrap().kit.quests.done;
            assert!(done.contains(first) && done.contains(cuff));
        }

        let publish = "a_name_in_the_ash";
        let sample = "the_colour_that_held";
        for (who, giver, choice, word, other, faction) in [
            (a, officer, publish, "publish", sample, "quarantine_wardens"),
            (
                b,
                doctor,
                sample,
                "sample",
                publish,
                "order_of_the_silver_beak",
            ),
        ] {
            let before = h.standing_of(who, faction);
            let ask = Intent::Ask {
                person: giver.into(),
                keyword: word.into(),
            };
            h.apply_intent(
                who,
                Intent::Hail {
                    person: giver.into(),
                },
            );
            assert!(events(&mut h)
                .iter()
                .any(|e| matches!(e, Event::Said { reply, .. }
                if reply.person == giver && reply.keywords.iter().any(|k| k == word))));
            h.apply_intent(who, ask.clone());
            assert!(events(&mut h)
                .iter()
                .any(|e| matches!(e, Event::Said { reply, .. }
                if reply.offer.as_deref() == Some(choice))));
            h.apply_intent(who, Intent::AcceptQuest(choice.into()));
            h.apply_intent(who, ask);
            h.apply_intent(who, Intent::AcceptQuest(other.into()));
            let log = &h.player(who).unwrap().kit.quests;
            assert!(log.done.contains(choice) && !log.active.contains_key(other));
            assert!(h.standing_of(who, faction) > before);
        }
        assert!(h.standing_of(a, "quarantine_wardens") > h.standing_of(b, "quarantine_wardens"));
        assert!(
            h.standing_of(b, "order_of_the_silver_beak")
                > h.standing_of(a, "order_of_the_silver_beak")
        );
    }

    #[test]
    fn going_to_a_place_counts_for_an_explore_quest() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.set_quest_person("tobin_marsh", [1.0, 0.0, 0.0]);
        h.set_quest_places(vec![
            QuestPlace {
                id: "broken_aqueduct".into(),
                at: [100.0, 0.0],
                radius: 30.0,
            },
            QuestPlace {
                id: "beacon_hill".into(),
                at: [300.0, 0.0],
                radius: 30.0,
            },
        ]);
        h.apply_intent(me, Intent::AcceptQuest("eyes_on_the_downs".into()));
        h.tick();
        assert!(h
            .player(me)
            .unwrap()
            .kit
            .quests
            .active
            .contains_key("eyes_on_the_downs"));
        h.players.get_mut(&me).unwrap().feet = [95.0, 0.0, 5.0];
        h.tick();
        h.players.get_mut(&me).unwrap().feet = [290.0, 0.0, 0.0];
        h.tick();
        let ev = events(&mut h);
        let steps = ev
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::Quest {
                        news: News::Advanced { .. },
                        ..
                    }
                )
            })
            .count();
        assert_eq!(steps, 2, "both places count");
    }

    #[test]
    fn the_xp_rate_scales_what_is_earned_and_what_a_quest_tells() {
        use solvane_rules::{quests::Reward, XpRate};
        let mut told = vec![];
        for rate in XpRate::ALL {
            let mut h = Host::new(rules(), crate::host::OpenGround, "Downs", vec![]);
            let me = h.join("Ava", [0.; 3], 0.);
            h.set_xp_rate(rate.times());
            h.take_events();
            let reward = Reward { xp: 20., coin: 0, standing: vec![] };
            h.quest_news(me, News::Completed { quest: "errand".into(), reward });
            let events: Vec<_> = h.take_events().into_iter().map(|e| e.event).collect();
            let note = events.iter().find_map(|e| match e {
                Event::Quest { news: News::Completed { reward, .. }, .. } => Some(reward.xp),
                _ => None,
            });
            let earned = events.iter().find_map(|e| match e {
                Event::Xp { earned, .. } => Some(*earned),
                _ => None,
            });
            assert_eq!(note, earned, "{rate:?}");
            told.push(earned.unwrap());
        }
        assert_eq!(told, [4., 12., 20., 30., 40.]);
    }
}

#[cfg(test)]
#[path = "host_quests/expedition.rs"]
mod expedition;
