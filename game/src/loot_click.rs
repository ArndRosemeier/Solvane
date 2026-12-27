//! Looting by hand: a click on a corpse, or opening a chest, shows its loot
//! to pick from; corpses that hold loot for the player glint in the colour
//! of their best thing, and whatever the player takes shows as a toast.
//!
//! The loot itself lives on the host ([`crate::host_items`] for corpses,
//! `host_cache` for chests and reliquaries); this is the client's side:
//! which loot window is open, what a click answers when there is nothing to
//! open, the glints and the toasts. The corpse click comes from the world
//! pick in `main.rs` (a dead unit under the cursor); a chest opens through
//! [`LootClick::fixture`], from the Talk key or a click on its body.

use solvane_base::flat;
use std::collections::BTreeMap;

use engine::prelude::*;
use solvane_rules::data::Rarity;
use solvane_rules::fight::{FightEvent, UnitId};
use solvane_rules::inventory::{coin_text, ItemId};

use crate::host::{Event, Host, Refused, Stamped, LOOT_RANGE_M, TICK_HZ};
use crate::intent::{Intent, PlayerId};
use crate::item_view::rarity_rgb;

/// The window stays open this much past the loot range, so a step back
/// does not shut it.
const KEEP_OPEN_M: f32 = 1.5;

/// How long a loot toast shows, seconds.
pub const TOAST_S: f32 = 4.0;

/// Where an open loot window takes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LootFrom {
    /// A dead mob's body (its unit id).
    Corpse(UnitId),
    /// A chest or reliquary (its fixture id).
    Cache(String),
    /// All of this player's loose stacks within reach.
    Ground,
}

impl LootFrom {
    /// A stable number for the window's widget ids.
    pub fn key(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        match self {
            LootFrom::Corpse(u) => *u as u64,
            LootFrom::Ground => 1 << 62,
            LootFrom::Cache(id) => {
                let mut h = DefaultHasher::new();
                id.hash(&mut h);
                h.finish() | 1 << 63
            }
        }
    }

    /// Take by corpse or cache index, by ground item ID, or all with `None`.
    pub fn take(&self, place: Option<u64>) -> Intent {
        match self {
            LootFrom::Ground => Intent::PickUp { id: place.map(ItemId) },
            LootFrom::Corpse(u) => Intent::Loot {
                corpse: *u as u32,
                index: place.map(|i| i as u32),
            },
            LootFrom::Cache(id) => Intent::LootCache {
                id: id.clone(),
                index: place.map(|i| i as u32),
            },
        }
    }
}

/// What working a fixture came to on this side.
#[derive(Clone, Debug, PartialEq)]
pub enum Fixture {
    /// Not a cache: send this to the host.
    Send(Intent),
    /// A cache: its loot window opened, or a line says why not.
    Window(Clicked),
}

/// What a click on a corpse did.
#[derive(Clone, Debug, PartialEq)]
pub enum Clicked {
    /// Its loot window is open now.
    Opened,
    /// Nothing opened; a line for the log says why.
    Said(String),
}

/// The player's loot window and the glints on their corpses.
#[derive(Default)]
pub struct LootClick {
    open: Option<LootFrom>,
    // Newest last; a toast's time is set when it is first drawn.
    toasts: Vec<(String, String, Option<f32>)>,
    // Mutate only via LootClick::on_event. A receipt belongs to one player and one death.
    receipts: BTreeMap<UnitId, Receipt>,
    glints: BTreeMap<Glint, (EmitterId, Vec3, Option<Rarity>)>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Glint {
    Body(UnitId),
    Ground([u32; 3]),
}

struct Receipt {
    recipient: PlayerId,
    dead_since: f32,
    coin: u64,
}

/// How far `who` stands from the body of `corpse`.
fn distance(host: &Host, who: PlayerId, corpse: UnitId) -> Option<f32> {
    Some(flat::dist(host.player(who)?.feet, host.mob(corpse)?.feet))
}

impl LootClick {
    /// The host pays coin at death. Taking items or receiving quest goods
    /// later also emits Looted, with zero coin. Neither erases a payment.
    pub fn on_event(&mut self, e: &Stamped, who: PlayerId) {
        match &e.event {
            Event::Looted {
                who: recipient,
                corpse,
                coin,
                ..
            } if *recipient == who && *coin > 0 => {
                self.receipts.insert(
                    *corpse,
                    Receipt {
                        recipient: who,
                        dead_since: e.tick as f32 / TICK_HZ,
                        coin: *coin,
                    },
                );
            }
            Event::MobSpawned { unit }
            | Event::MobGone { unit }
            | Event::Fight(FightEvent::Died { unit, .. }) => {
                self.receipts.remove(unit);
            }
            Event::Joined { who: seat, .. } if *seat == who => self.receipts.clear(),
            _ => {}
        }
    }

    fn no_pile(
        &self,
        who: PlayerId,
        unit: UnitId,
        dead_since: Option<f32>,
        name: &str,
        claimed: bool,
    ) -> Clicked {
        // A fresh snapshot can skip the respawn events for a reused unit.
        if let Some(r) = self
            .receipts
            .get(&unit)
            .filter(|r| r.recipient == who && Some(r.dead_since) == dead_since)
        {
            return Clicked::Said(format!(
                "You automatically collected {} from {name}",
                coin_text(r.coin)
            ));
        }
        if claimed {
            return Clicked::Said(Refused::NotYours.message().into());
        }
        Clicked::Said(format!("There is nothing left to loot on {name}"))
    }

    /// Whose loot window is open.
    pub fn open(&self) -> Option<&LootFrom> {
        self.open.as_ref()
    }

    /// The corpse whose loot window is open.
    pub fn corpse_open(&self) -> Option<UnitId> {
        match self.open {
            Some(LootFrom::Corpse(u)) => Some(u),
            _ => None,
        }
    }

    /// Shuts the loot window.
    pub fn close(&mut self) {
        self.open = None;
    }

    pub fn ground(&mut self, host: &Host, who: PlayerId) {
        if host.ground_loot(who, true).next().is_some() {
            self.open = Some(LootFrom::Ground);
        }
    }

    /// `who` clicked the dead `unit`: opens its loot when it holds some for
    /// them and they stand within reach, or says why not.
    pub fn corpse(&mut self, host: &Host, who: PlayerId, unit: UnitId) -> Clicked {
        let mut piles = host.corpses().filter(|(u, _)| *u == unit).peekable();
        let claimed = piles.peek().is_some();
        if !piles.any(|(_, c)| c.owner == who) {
            return self.no_pile(
                who,
                unit,
                host.mob(unit).and_then(|m| m.dead_since),
                host.unit_name(unit),
                claimed,
            );
        }
        if distance(host, who, unit).is_none_or(|d| d > LOOT_RANGE_M) {
            return Clicked::Said("You are too far away to loot that".into());
        }
        self.open = Some(LootFrom::Corpse(unit));
        Clicked::Opened
    }

    /// `who` works a fixture: a chest or reliquary opens its loot window
    /// (like a corpse) instead of handing its things over; anything else
    /// goes to the host as it is.
    pub fn fixture(&mut self, host: &Host, who: PlayerId, intent: Intent) -> Fixture {
        let Intent::Interact(id) = &intent else {
            return Fixture::Send(intent);
        };
        // An emptied cache goes to the host, which says there is nothing to loot.
        if host.cache_noun(id).is_none() || host.cache_pile(id).is_none() {
            return Fixture::Send(intent);
        }
        if let Err(why) = host.cache_reach(who, id) {
            return Fixture::Window(Clicked::Said(why.message().into()));
        }
        self.open = Some(LootFrom::Cache(id.clone()));
        Fixture::Window(Clicked::Opened)
    }

    /// Every frame: the window shuts when its loot is gone or the player
    /// walked off.
    pub fn tick(&mut self, host: &Host, who: PlayerId) {
        let keep = match &self.open {
            None => return,
            Some(LootFrom::Ground) => host.ground_loot(who, true).next().is_some(),
            Some(LootFrom::Corpse(unit)) => {
                let unit = *unit;
                host.corpses().any(|(u, c)| u == unit && c.owner == who)
                    && distance(host, who, unit).is_some_and(|d| d <= LOOT_RANGE_M + KEEP_OPEN_M)
            }
            Some(LootFrom::Cache(id)) => {
                host.cache_pile(id).is_some()
                    && host.cache_distance(who, id).is_some_and(|d| d <= LOOT_RANGE_M + KEEP_OPEN_M)
            }
        };
        if !keep {
            self.open = None;
        }
    }

    /// A toast for each thing `who` takes from a body or a cache (coin paid
    /// at a kill goes to the purse and the log without one).
    pub fn toast_event(&mut self, host: &Host, e: &Event, who: PlayerId) {
        let toast = match e {
            Event::Looted {
                who: w,
                corpse,
                things,
                ..
            } if *w == who && !things.is_empty() => {
                (things.join(", "), format!("from {}", host.unit_name(*corpse)))
            }
            Event::CacheLooted {
                who: w,
                name,
                fixture,
            } if *w == who => {
                let noun = host.cache_noun(fixture).unwrap_or("chest");
                (name.clone(), format!("from the {noun}"))
            }
            _ => return,
        };
        self.toasts.push((toast.0, toast.1, None));
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
    }

    /// The toasts still showing at `now`, oldest first: title, line under
    /// it and age in seconds.
    pub fn toasts(&mut self, now: f32) -> Vec<(&str, &str, f32)> {
        self.toasts.retain(|(_, _, at)| at.is_none_or(|at| now - at < TOAST_S));
        (self.toasts.iter_mut())
            .map(|(title, detail, at)| {
                let at = *at.get_or_insert(now);
                (title.as_str(), detail.as_str(), now - at)
            })
            .collect()
    }

    /// One glint per body or drop position in the rarest item's colour.
    pub fn glints(&mut self, world: &mut World, host: &Host, who: PlayerId) -> EngineResult<()> {
        let mut mine: BTreeMap<Glint, (Vec3, Option<Rarity>)> = host
            .corpses()
            .filter(|(_, c)| c.owner == who)
            .filter_map(|(u, c)| {
                let f = host.mob(u)?.feet;
                let best = c
                    .things
                    .iter()
                    .filter_map(|(t, _)| t.gear().map(|g| g.rarity))
                    .max();
                Some((Glint::Body(u), (Vec3::from(f), best)))
            })
            .collect();
        for (stack, at) in host.ground_loot(who, false) {
            let key = Glint::Ground(at.map(f32::to_bits));
            let (_, best) = mine.entry(key).or_insert((Vec3::from(at), None));
            *best = (*best).max(stack.thing.gear().map(|g| g.rarity));
        }
        let gone: Vec<Glint> = self
            .glints
            .iter()
            .filter(|(u, (_, at, best))| mine.get(u) != Some(&(*at, *best)))
            .map(|(u, _)| *u)
            .collect();
        for u in gone {
            if let Some((id, ..)) = self.glints.remove(&u) {
                let _ = world.particles_mut().stop(id);
            }
        }
        for (u, (feet, best)) in mine {
            if !self.glints.contains_key(&u) {
                let id = world.particles_mut().start(glint(feet, best))?;
                self.glints.insert(u, (id, feet, best));
            }
        }
        Ok(())
    }

    /// How many corpses glint (for checks).
    pub fn glinting(&self) -> usize {
        self.glints.keys().filter(|k| matches!(k, Glint::Body(_))).count()
    }
}

/// Slow motes of light rising off a body: pale gold for trophies and plain
/// things, the rarity's colour for better gear.
fn glint(feet: Vec3, best: Option<Rarity>) -> ParticleEmitter {
    let [r, g, b] = match best {
        None | Some(Rarity::Worn | Rarity::Common) => [0xF2, 0xD9, 0x8A],
        Some(r) => rarity_rgb(r),
    };
    let light = rgb(r, g, b);
    let pale = rgb(
        r.saturating_add(40),
        g.saturating_add(40),
        b.saturating_add(40),
    );
    ParticleEmitter::new(feet + Vec3::Y * 0.25)
        .with_rate(16.0)
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Additive)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(0.45, 0.12, 0.45))
        .with_velocity(Vec3::new(0.0, 0.55, 0.0))
        .with_velocity_jitter(Vec3::new(0.08, 0.15, 0.08))
        .with_lifetime(2.0)
        .with_size(0.085)
        .with_size_variation(0.6)
        .with_size_over_life(SizeOverLife::Shrink)
        .with_color(pale)
        .with_secondary_color(light)
        .with_emissive_intensity(7.0)
        .with_turbulence(0.6)
        .with_drag(0.3)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: PlayerId = PlayerId(0);
    const FRIEND: PlayerId = PlayerId(1);
    const BODY: UnitId = 7;

    fn looted(who: PlayerId, coin: u64) -> Stamped {
        Stamped {
            tick: 23,
            event: Event::Looted {
                who,
                corpse: BODY,
                coin,
                things: if coin == 0 {
                    vec!["Quest token".into()]
                } else {
                    vec![]
                },
            },
        }
    }

    #[test]
    fn only_the_paid_player_sees_the_coin_receipt_after_looting() {
        let mut click = LootClick::default();
        let death = Some(23. / TICK_HZ);
        let empty = Clicked::Said("There is nothing left to loot on Scout".into());
        let reply =
            |click: &LootClick, who, claimed| click.no_pile(who, BODY, death, "Scout", claimed);
        assert_eq!(reply(&click, ME, false), empty);
        click.on_event(&looted(FRIEND, 102), ME);
        click.on_event(&looted(ME, 0), ME);
        assert_eq!(reply(&click, ME, false), empty);
        assert_eq!(
            reply(&click, ME, true),
            Clicked::Said(Refused::NotYours.message().into())
        );

        click.on_event(&looted(ME, 102), ME);
        click.on_event(&looted(FRIEND, 400), ME);
        click.on_event(&looted(ME, 0), ME);
        let paid =
            Clicked::Said("You automatically collected 1 silver · 2 copper from Scout".into());
        // A friend's personal pile can outlast ours.
        assert_eq!(reply(&click, ME, true), paid);
        click.on_event(
            &Stamped {
                tick: 25,
                event: Event::LootEmpty { corpse: BODY },
            },
            ME,
        );
        assert_eq!(reply(&click, ME, false), paid);
        assert_eq!(reply(&click, FRIEND, false), empty);
    }

    #[test]
    fn a_loot_toast_shows_from_its_first_frame_for_its_time() {
        let mut click = LootClick::default();
        click.toasts.push(("Rusted Mace".into(), "from the chest".into(), None));
        assert_eq!(click.toasts(10.), [("Rusted Mace", "from the chest", 0.)]);
        assert_eq!(click.toasts(12.)[0].2, 2.);
        assert!(click.toasts(10. + TOAST_S).is_empty());
    }

    #[test]
    fn a_reused_unit_never_inherits_a_purse() {
        let mut click = LootClick::default();
        let reply = |click: &LootClick, tick: f32| {
            click.no_pile(ME, BODY, Some(tick / TICK_HZ), "Scout", false)
        };
        let empty = Clicked::Said("There is nothing left to loot on Scout".into());
        for event in [
            Event::MobGone { unit: BODY },
            Event::MobSpawned { unit: BODY },
            Event::Fight(FightEvent::Died {
                unit: BODY,
                killer: 1,
            }),
            Event::Joined {
                who: ME,
                name: "New player".into(),
            },
        ] {
            click.on_event(&looted(ME, 90), ME);
            assert_ne!(reply(&click, 23.), empty);
            // A snapshot can replace this body without any intermediate event.
            assert_eq!(reply(&click, 55.), empty);
            click.on_event(&Stamped { tick: 54, event }, ME);
            assert_eq!(reply(&click, 23.), empty);
        }
    }
}
