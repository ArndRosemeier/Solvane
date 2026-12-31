//! The view model: what the screens show, built from the host's state.
//!
//! The UI reads, never writes. Each screen draws from one view value and
//! answers with intents. A co-op guest rebuilds the same view from
//! snapshots, so nothing on screen may read the world directly.
//!
//! Engine-free.

use crate::host::front::FrontNews;
use crate::host::{hiding, Event, Hiding, Host, TICK_HZ};
use crate::intent::PlayerId;
use solvane_areas::dungeon::HazardKind;
use solvane_areas::SiteKind;
use solvane_base::flat;
use solvane_base::words::{capital, spaced, title};

impl crate::host::Mob {
    /// The bestiary family shown in the HUD and used to select the mob's voice.
    pub fn family<'a>(&self, rules: &'a solvane_rules::Rules) -> Option<&'a str> {
        if self.boss {
            Some(&rules.boss(&self.creature).ok()?.family)
        } else {
            Some(&rules.creature(&self.creature).ok()?.family)
        }
    }

    /// What the target frame calls its kind: the family, or for a veteran
    /// (whose name is its own) the creature it is a veteran of.
    pub fn kind<'a>(&self, rules: &'a solvane_rules::Rules) -> Option<&'a str> {
        if self.veteran.is_some() {
            return Some(&rules.creature(&self.creature).ok()?.name);
        }
        self.family(rules)
    }

    /// How much bigger than its model its body is drawn (a veteran's).
    pub fn body_scale(&self, rules: &solvane_rules::Rules) -> f32 {
        if self.veteran.is_some() {
            rules.veterans.size
        } else {
            1.0
        }
    }
}

/// How long a place name stays on screen, seconds (with its fades).
pub const BANNER_S: f32 = 5.0;

/// The play screen's HUD.
#[derive(Clone, Debug, PartialEq)]
pub struct HudView {
    pub name: String,
    pub region: String,
    /// The named place the player stands at.
    pub site: Option<String>,
    /// Which way the player faces, in Engine's yaw (0 faces +Z = south;
    /// turning right lowers it, so west is 270).
    pub heading_deg: f32,
    pub pace: Pace,
    /// A place name fading in and out as the player arrives.
    pub banner: Option<Banner>,
    /// The last refusal or slip, for a short line ("You are in the air").
    pub refusal: Option<(std::borrow::Cow<'static, str>, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    Standing,
    Walking,
    Running,
    AutoRun,
    InTheAir,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Banner {
    pub title: String,
    pub subtitle: Option<String>,
    /// Seconds since it appeared.
    pub age_s: f32,
}

impl Banner {
    /// 0..1: fades in over half a second, out over the last second.
    pub fn alpha(&self) -> f32 {
        let fade_in = (self.age_s / 0.5).clamp(0.0, 1.0);
        let fade_out = ((BANNER_S - self.age_s) / 1.0).clamp(0.0, 1.0);
        fade_in.min(fade_out)
    }
}

/// The HUD for `who`, or `None` before they joined.
pub fn hud(host: &Host, who: PlayerId) -> Option<HudView> {
    let p = host.player(who)?;
    let pace = if !p.grounded {
        Pace::InTheAir
    } else if p.speed_mps < 0.3 {
        Pace::Standing
    } else if p.auto_run {
        Pace::AutoRun
    } else if p.walk {
        Pace::Walking
    } else {
        Pace::Running
    };
    let now = host.tick_count();
    let age = |tick: u64| (now - tick.min(now)) as f32 / TICK_HZ;
    // The newest arrival (or the region, when nothing else) that is still showing.
    let mut banner = None;
    let mut refusal = None;
    for e in host.recent_events().iter().rev() {
        let a = age(e.tick);
        if a > BANNER_S {
            break;
        }
        match &e.event {
            Event::Arrived { who: w, site, kind }
                if *w == who && banner.is_none() && *kind != SiteKind::Poi =>
            {
                banner = Some(Banner {
                    title: site.clone(),
                    // A realm is a region of its own: its name is not said twice.
                    subtitle: Some(host.region_of(who).to_string()).filter(|r| r != site),
                    age_s: a,
                });
            }
            Event::EnteredRegion { who: w, region } if *w == who && banner.is_none() => {
                banner = Some(Banner {
                    title: region.clone(),
                    subtitle: host.continent().map(str::to_string),
                    age_s: a,
                });
            }
            Event::Refused { who: w, why } if *w == who && refusal.is_none() && a < 2.0 => {
                refusal = Some((why.message().into(), a));
            }
            Event::DoorShut { who: w, words } if *w == who && refusal.is_none() && a < 3.5 => {
                refusal = Some((words.clone().into(), a));
            }
            Event::Slipped { who: w } if *w == who && refusal.is_none() && a < 2.0 => {
                refusal = Some(("You lose your grip!".into(), a));
            }
            _ => {}
        }
    }
    Some(HudView {
        name: p.name.clone(),
        region: host.region_of(who).to_string(),
        site: p.site.clone(),
        heading_deg: p.yaw_deg.rem_euclid(360.0),
        pace,
        banner,
        refusal,
    })
}

// ---------------------------------------------------------------------------
// Combat (M1): the player's frame, the target, the ability arc, the log
// ---------------------------------------------------------------------------

use solvane_rules::data::Resource;
use solvane_rules::fight::{Cause, FightEvent, MissKind};
use solvane_rules::UnitId;

/// What the combat HUD shows.
#[derive(Clone, Debug, PartialEq)]
pub struct CombatView {
    /// The player's own unit (a click on the portrait targets it).
    pub unit: UnitId,
    pub name: String,
    pub class: String,
    pub level: u32,
    /// 0..1.
    pub health: f32,
    pub hp: (f32, f32),
    /// Living summon, kept separate from the four party seats.
    pub pet: Option<(String, f32)>,
    /// None when the player has no reserves, otherwise the host's toggle state.
    pub meditation: Option<bool>,
    /// The main pool (mana, endurance) 0..1, if the class has one.
    pub power: Option<f32>,
    /// The class's second pool (zeal, edge, focus): (name, have, max).
    /// Small ones show as pips, big ones (Ranger Focus, 100) as a bar.
    pub pips: Option<(String, f32, f32)>,
    pub in_combat: bool,
    pub auto_attack: bool,
    pub dead: bool,
    /// The player's own cast: ability name and 0..1.
    pub cast: Option<(String, f32)>,
    pub slots: Vec<SlotView>,
    pub buffs: Vec<BuffView>,
    pub target: Option<TargetView>,
    /// Foes with the player as their target.
    pub threatened: bool,
    /// Where the player stands on the XP curve.
    pub xp: XpView,
    /// Breath left (0..1) while it is not full: under water, or just up.
    pub breath: Option<f32>,
    /// How fast health and the main pool come back, and why.
    pub recovery: crate::recovery_view::RecoveryView,
}

/// The XP bar: the level, how far into it, and the Ashen XP Debt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XpView {
    pub level: u32,
    /// XP into the level and XP the level needs (0 at the cap).
    pub xp: f32,
    pub need: f32,
    /// Debt still owed, in XP.
    pub debt: f32,
}

impl XpView {
    /// 0..1 along the bar (full at the cap).
    pub fn fill(&self) -> f32 {
        if self.need <= 0.0 {
            1.0
        } else {
            (self.xp / self.need).clamp(0.0, 1.0)
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlotView {
    pub ability: String,
    pub name: String,
    pub cooldown_left: f32,
    pub cooldown_total: f32,
    pub cast_s: f32,
    pub range_m: f32,
    pub recipient: Option<UnitId>,
    pub usable: bool,
    /// An on/off power that is on now (a song, a form): using it turns it off.
    pub active: bool,
    pub description: String,
    /// It hides whom it is cast on: the tooltip says what ends that.
    pub hiding: Option<Hiding>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BuffView {
    pub status: String,
    /// What the player reads: the ability's name, else the status's.
    pub name: String,
    /// `(class, ability)` of the class ability that puts it on: its icon.
    pub ability: Option<(String, String)>,
    /// Who put it on, when it was somebody else.
    pub from: Option<String>,
    pub left: Option<f32>,
    pub total: f32,
    /// From a friend or oneself, not a foe.
    pub good: bool,
    /// A click on it ends it.
    pub can_end: bool,
    /// It hides the player: the tooltip says what ends that.
    pub hiding: Option<Hiding>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TargetView {
    pub unit: UnitId,
    pub name: String,
    pub level: u32,
    /// Difficulty relative to this viewer.
    pub con: crate::bodies::Con,
    /// A mob's rank on its name (`ui.json` `rank_names`); plain for players.
    pub look: engine::prelude::NameLook,
    /// The rank said in the subtitle ("" for none and for players).
    pub rank_word: String,
    pub health: f32,
    pub cast: Option<(String, f32)>,
    pub target_of_target: Option<String>,
    pub dead: bool,
    pub distance_m: f32,
    pub foe: bool,
    /// Its portrait: a mob's creature and which of its models it wears, or
    /// a player's people (`races.json` id).
    pub creature: Option<(String, usize)>,
    pub people: Option<String>,
    /// Which way to turn to face it: degrees clockwise from the way the
    /// viewer faces (0 ahead, 90 to the right, 180 behind); `None` when it
    /// stands on the viewer (oneself). The pointer on its portrait's rim.
    pub toward_deg: Option<f32>,
    /// Debuffs and damage over time on it, the viewer's own first
    /// (`data/ui.json` `target_debuffs`).
    pub debuffs: Vec<TargetStatus>,
}

/// One debuff or damage over time on the target.
#[derive(Clone, Debug, PartialEq)]
pub struct TargetStatus {
    pub status: String,
    /// `(class, ability)` of the class ability that put it on: its icon.
    pub ability: Option<(String, String)>,
    /// The `status` icon its tags pick, for the rest.
    pub status_icon: String,
    /// The ability that put it on, else the status.
    pub name: String,
    pub caster: String,
    /// Put on by the viewer or the viewer's pet.
    pub mine: bool,
    /// Damage over time.
    pub dot: bool,
    pub stacks: u32,
    pub left: Option<f32>,
    pub total: f32,
}

/// Statuses the other side put on `target`, the viewer's own first, at most
/// `ui.json` `target_debuffs.max`.
pub fn target_debuffs(host: &Host, viewer: UnitId, target: UnitId) -> Vec<TargetStatus> {
    use solvane_rules::data::Periodic;
    let f = host.fight();
    let rules = host.rules();
    let cfg = &rules.ui.target_debuffs;
    let u = f.unit(target);
    let pet = f.pet_of(viewer);
    let mut out: Vec<TargetStatus> = u
        .statuses(f.time())
        .filter(|(def, ..)| def.shows_on_buff_bar())
        .filter(|(.., src)| f.unit(*src).side() != u.side())
        .map(|(def, left, stacks, src)| {
            let (name, ability) = given_by(host, src, &def.id);
            TargetStatus {
                status: def.id.clone(),
                ability,
                status_icon: cfg.icon_for(&def.tags).to_string(),
                name,
                caster: f.unit(src).sheet().name.clone(),
                mine: src == viewer || Some(src) == pet,
                dot: matches!(def.periodic, Some(Periodic::Damage { .. })),
                stacks,
                left: left.is_finite().then_some(left.max(0.0)),
                total: def.duration,
            }
        })
        .collect();
    // Stable: the viewer's own first, otherwise in the order they landed.
    out.sort_by_key(|s| !s.mine);
    out.truncate(cfg.max as usize);
    out
}

/// What the player reads for status `id` from `src` (the ability that puts it on, else the
/// status) and the `(class, ability)` whose icon it has.
fn given_by(host: &Host, src: UnitId, id: &str) -> (String, Option<(String, String)>) {
    let f = host.fight();
    let Some(a) = f.unit(src).sheet().abilities.iter().find(|a| puts_on(&a.effects, id)) else {
        return (capital(&spaced(id)), None);
    };
    // Several classes share an ability's id: the giver's own class first.
    let rules = host.rules();
    let own = host.player_of(src).and_then(|w| host.player(w)).map(|p| p.kit.class.as_str());
    let class = own.into_iter().chain(rules.classes.keys().map(String::as_str))
        .find(|c| rules.class_spells(c).any(|b| b.id == a.id));
    (a.name.clone(), class.map(|c| (c.to_string(), a.id.clone())))
}

/// `fx` puts status `id` on somebody: at once, by the pulses of a song or when something sets it off.
fn puts_on(fx: &solvane_rules::data::Effects, id: &str) -> bool {
    use solvane_rules::data::Periodic;
    fx.statuses.iter().any(|s| {
        s.id == id
            || matches!(&s.periodic, Some(Periodic::Pulse { effects, .. }) if puts_on(effects, id))
            || s.procs.iter().flat_map(|p| &p.effects).any(|e| puts_on(e, id))
    })
}

/// Another player of the group, for the party frames.
#[derive(Clone, Debug, PartialEq)]
pub struct PartyView {
    pub unit: UnitId,
    pub name: String,
    /// "Cleric 14".
    pub subtitle: String,
    pub people: String,
    pub hp: (f32, f32),
    pub power: Option<PoolView>,
    /// A mob is on them.
    pub threatened: bool,
    pub dead: bool,
    /// A local companion: its frame offers orders and parting.
    pub companion: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoolView {
    pub kind: Resource,
    pub current: f32,
    pub max: f32,
}

impl PoolView {
    pub fn fraction(self) -> f32 {
        (self.current / self.max.max(1.)).clamp(0., 1.)
    }
}

// Class data puts the primary pool first. Use the same gauge for the
// local player, group mates and mirrored guests, including Monk Ki.
fn primary_pool(unit: &solvane_rules::fight::Unit) -> Option<PoolView> {
    let sheet = unit.sheet();
    let kind = sheet.pools.first()?.resource;
    Some(PoolView {
        kind,
        current: unit.pool(kind),
        max: *sheet.pool_max.get(&kind)?,
    })
}

/// The combat HUD for `who`.
pub fn combat(host: &Host, who: PlayerId) -> Option<CombatView> {
    let p = host.player(who)?;
    let f = host.fight();
    let me = f.unit(p.unit);
    let now = f.time();
    let sheet = me.sheet();
    let max = f.max_hp(p.unit);
    let power = primary_pool(me).map(|p| p.fraction());
    let pips = sheet
        .pools
        .iter()
        .skip(1)
        .find(|x| x.resource != Resource::Hp)
        .map(|x| {
            let m = sheet.pool_max.get(&x.resource).copied().unwrap_or(0.0);
            (format!("{:?}", x.resource), me.pool(x.resource), m)
        });
    let target_unit = me.target();
    let slots = f
        .ability_states(p.unit)
        .map(|(a, state)| SlotView {
            ability: a.id.clone(),
            name: a.name.clone(),
            cooldown_left: me.cooldown_left(&a.id, now),
            cooldown_total: a.cooldown,
            cast_s: a.cast,
            range_m: if a.range > 0.0 { a.range } else { sheet.reach },
            recipient: state.recipient,
            usable: state.usable,
            active: state.active,
            description: if state.requires_pet {
                format!("Requires a living pet. {}", a.description)
            } else {
                a.description.clone()
            },
            hiding: a.effects.statuses.iter().find_map(hiding),
        })
        .collect();
    let buffs = me
        .statuses(now)
        .filter(|(def, ..)| def.shows_on_buff_bar())
        .filter_map(|(def, left, _, src)| {
            // A trait against a crowd shows only while it works.
            let (left, total) = match def.outnumbered {
                s if s > 0. => (f.outnumbered(p.unit, s)?, s),
                _ => (left, def.duration),
            };
            let (name, ability) = given_by(host, src, &def.id);
            Some((def, left, total, src, name, ability))
        })
        .map(|(def, left, total, src, name, ability)| {
            BuffView {
                status: def.id.clone(),
                name,
                ability,
                from: (src != p.unit).then(|| f.unit(src).sheet().name.clone()),
                left: left.is_finite().then_some(left.max(0.0)),
                total,
                good: f.unit(src).side() == me.side(),
                can_end: f.can_cancel(p.unit, &def.id),
                hiding: hiding(def),
            }
        })
        .collect();
    let target = target_unit.map(|t| {
        let u = f.unit(t);
        TargetView {
            unit: t,
            name: u.sheet().name.clone(),
            level: u.sheet().level,
            con: crate::bodies::Con::seen(host, who, p.kit.level, t),
            look: host.mob(t).map_or(engine::prelude::NameLook::PLAIN, |m| {
                crate::bodies::rank_look(host.rules(), m.rank)
            }),
            rank_word: host.mob(t).map_or_else(String::new, |m| {
                host.rules().ui.rank_names.of(m.rank).word.clone()
            }),
            health: (u.hp() / f.max_hp(t)).clamp(0.0, 1.0),
            cast: u
                .cast_bar(now)
                .map(|(a, _, done, all)| (a.name.clone(), (done / all.max(1e-3)).clamp(0.0, 1.0))),
            target_of_target: u
                .target()
                .filter(|_| u.alive() && u.engaged())
                .map(|tt| f.unit(tt).sheet().name.clone()),
            dead: !u.alive(),
            distance_m: f.distance(p.unit, t),
            foe: u.side() != me.side(),
            creature: host.mob(t).map(|m| (m.creature.clone(), m.variant)),
            people: host
                .player_of(t)
                .and_then(|w| host.player(w))
                .map(|o| o.kit.race.clone()),
            toward_deg: toward_deg(f.unit(p.unit).pos(), p.yaw_deg, u.pos()),
            debuffs: target_debuffs(host, p.unit, t),
        }
    });
    let threatened = host.mobs().any(|m| {
        let u = f.unit(m.unit);
        u.alive() && u.engaged() && u.target() == Some(p.unit)
    });
    Some(CombatView {
        unit: p.unit,
        name: p.name.clone(),
        class: host
            .rules()
            .class(&p.kit.class)
            .map_or(p.kit.class.clone(), |c| c.name.clone()),
        level: p.kit.level,
        health: (me.hp() / max).clamp(0.0, 1.0),
        hp: (me.hp().max(0.0), max),
        meditation: me.uses_reserves().then(|| me.meditating()),
        pet: f.pet_of(p.unit).map(|id| {
            let pet = f.unit(id);
            (
                pet.sheet().name.clone(),
                (pet.hp() / f.max_hp(id)).clamp(0.0, 1.0),
            )
        }),
        power,
        pips,
        in_combat: me.engaged(),
        auto_attack: me.auto_attacking(),
        dead: !me.alive(),
        cast: me
            .cast_bar(now)
            .map(|(a, _, done, all)| (a.name.clone(), (done / all.max(1e-3)).clamp(0.0, 1.0))),
        slots,
        buffs,
        target,
        threatened,
        xp: XpView {
            level: p.kit.level,
            xp: p.kit.xp,
            need: host.rules().xp_to_next(p.kit.level),
            debt: p.kit.debt,
        },
        breath: {
            let left = crate::host::breath_left(host.rules(), p.swim.breath_used_s);
            (left < 0.999).then_some(left)
        },
        recovery: crate::recovery_view::recovery(f, p.unit),
    })
}

/// Which way `to` lies from `from` for a viewer facing `heading_deg`
/// (Engine yaw: 0 faces +Z, turning right lowers it), in degrees clockwise
/// from straight ahead, -180..180; `None` closer than a hand's breadth.
pub fn toward_deg(from: [f32; 3], heading_deg: f32, to: [f32; 3]) -> Option<f32> {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let bearing = flat::yaw_of([dx, dz]);
    (dx.hypot(dz) > 0.1).then(|| -crate::bot::angle_diff(bearing, heading_deg))
}

/// The rest of the group: every other player at the host, in join order.
pub fn party(host: &Host, who: PlayerId) -> Vec<PartyView> {
    let f = host.fight();
    host.players()
        .filter(|(w, _)| *w != who)
        .map(|(id, p)| {
            let u = f.unit(p.unit);
            let power = primary_pool(u);
            let max_hp = f.max_hp(p.unit);
            let class = host
                .rules()
                .class(&p.kit.class)
                .map_or(p.kit.class.clone(), |c| c.name.clone());
            PartyView {
                unit: p.unit,
                name: p.name.clone(),
                subtitle: format!("{class} {}", p.kit.level),
                people: p.kit.race.clone(),
                hp: (u.hp().max(0.), max_hp),
                power,
                threatened: host.mobs().any(|m| {
                    let mu = f.unit(m.unit);
                    mu.alive() && mu.engaged() && mu.target() == Some(p.unit)
                }),
                dead: !u.alive(),
                companion: host.is_companion(id),
            }
        })
        .collect()
}

pub(crate) fn guard_reaction(guards: solvane_rules::society::Guards) -> &'static str {
    use solvane_rules::society::Guards;
    match guards {
        Guards::Aid => "Their guards will help you against their enemies.",
        Guards::Ignore => "Their guards will let you pass.",
        Guards::Watch => "Their guards watch you closely but let you pass.",
        Guards::Warn => "Their guards warn you away. Stay close and they will attack.",
        Guards::Attack => "Their guards attack on sight.",
    }
}

pub(crate) fn standing_score(value: f32) -> String {
    if value == 0. {
        "0".into()
    } else if value.fract() == 0. {
        format!("{value:+.0}")
    } else {
        format!("{value:+.1}")
    }
}

/// How a line of the log reads. The log takes nothing else, so no line can ask
/// the skin for a colour it does not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// The player hurts a foe.
    Dealt,
    /// The player is hurt.
    Taken,
    Heal,
    Quiet,
    Notice,
    /// XP and other rewards.
    Reward,
    /// Something that did not work, or needs looking after.
    Trouble,
}

impl Tone {
    pub const ALL: [Tone; 7] =
        [Tone::Dealt, Tone::Taken, Tone::Heal, Tone::Quiet, Tone::Notice, Tone::Reward, Tone::Trouble];

    /// Its colour, a name of the skin's palette (not a text style).
    pub fn colour(self) -> &'static str {
        match self {
            Tone::Dealt => "text",
            Tone::Taken => "bad",
            Tone::Heal => "good",
            Tone::Quiet => "text_quiet",
            Tone::Notice => "gold",
            Tone::Reward => "good",
            Tone::Trouble => "bad",
        }
    }
}

/// How near a mob must be for a player to hear of its chase or its death
/// when it fought someone else (m).
const LOG_NEAR_M: f32 = 100.0;

/// What one reads when an alarm bell rings.
fn bell_text(host: &Host, bell: UnitId) -> Option<String> {
    let rings = host.rules().mobs.sources.kinds.get(&host.mob(bell)?.creature)?.rings.as_ref()?;
    Some(format!("{} {rings}", host.unit_name(bell)))
}

/// What one reads when somebody lays a hand on a great anvil that was about to ring.
fn held_text(host: &Host, anvil: UnitId) -> Option<String> {
    let held = host.rules().mobs.sources.kinds.get(&host.mob(anvil)?.creature)?.held.as_ref()?;
    Some(format!("{} {}", host.unit_name(anvil), held.says))
}

fn rite_text(host: &Host, bowl: UnitId) -> Option<String> {
    let done = host.rules().mobs.sources.kinds.get(&host.mob(bowl)?.creature)?.rite.as_ref()?;
    Some(format!("{} {done}", host.unit_name(bowl)))
}

fn near_me(host: &Host, who: PlayerId, unit: UnitId) -> bool {
    match (host.player(who), host.mob(unit)) {
        (Some(p), Some(m)) => {
            flat::dist(p.feet, m.feet) < LOG_NEAR_M
                || host.fight().unit(unit).target() == Some(p.unit)
        }
        _ => true,
    }
}

/// One line of the combat log for an event, as `who` reads it (None: not
/// worth a line).
pub fn log_line(host: &Host, who: PlayerId, e: &Event) -> Option<(String, Tone)> {
    let me = host.player(who)?.unit;
    let name = |u: UnitId| {
        if u == me {
            "You".to_string()
        } else {
            host.unit_name(u).to_string()
        }
    };
    let what = |c: &Cause| match c {
        Cause::Swing => None,
        Cause::Ability(id) | Cause::Status(id) => Some(ability_or_status_name(host, id)),
    };
    let ev = match e {
        Event::Fight(fe) => fe,
        _ => return progress_line(host, who, e),
    };
    let involves = |a: UnitId, b: UnitId| a == me || b == me;
    match ev {
        FightEvent::Hit {
            user,
            target,
            amount,
            crit,
            cause,
            resisted,
            ..
        } if involves(*user, *target) => {
            let amount = amount.round() as i64;
            // What resistance took off it, or a weakness added.
            let crit = match (*crit, resisted.round() as i64) {
                (true, 0) => " (critical)".to_string(),
                (false, 0) => String::new(),
                (c, r) => format!(
                    " ({}{})",
                    if c { "critical, " } else { "" },
                    if r > 0 {
                        format!("{r} resisted")
                    } else {
                        format!("+{} vulnerable", -r)
                    }
                ),
            };
            let line = match what(cause) {
                // Lava, a fall, drowning: nobody struck.
                Some(w) if user == target => {
                    return Some((format!("{w} hurts you for {amount}{crit}"), Tone::Taken))
                }
                Some(w) if *user == me => {
                    format!("Your {w} hits {} for {amount}{crit}", name(*target))
                }
                Some(w) => format!(
                    "{}'s {w} hits {} for {amount}{crit}",
                    name(*user),
                    name(*target).to_lowercase()
                ),
                None if *user == me => format!("You hit {} for {amount}{crit}", name(*target)),
                None => format!("{} hits you for {amount}{crit}", name(*user)),
            };
            Some((
                line,
                if *user == me {
                    Tone::Dealt
                } else {
                    Tone::Taken
                },
            ))
        }
        FightEvent::Missed {
            user, target, kind, ..
        } if involves(*user, *target) => {
            Some(miss_line(host, me, *user, *target, *kind))
        }
        FightEvent::Healed {
            user,
            target,
            amount,
            crit,
            cause,
        } if involves(*user, *target) && *amount >= 1.0 => {
            let w = what(cause).unwrap_or_else(|| "healing".into());
            let crit = if *crit { " (critical)" } else { "" };
            Some((
                format!(
                    "{w} heals {} for {}{crit}",
                    name(*target).to_lowercase(),
                    amount.round() as i64
                ),
                Tone::Heal,
            ))
        }
        FightEvent::CastStarted { unit, ability, .. }
            if *unit != me && host.fight().unit(*unit).target() == Some(me) =>
        {
            Some((
                format!(
                    "{} begins to cast {}",
                    name(*unit),
                    ability_or_status_name(host, ability)
                ),
                Tone::Notice,
            ))
        }
        FightEvent::Interrupted { unit, by, ability, .. }
            if involves(*unit, *by) || host.fight().unit(*unit).target() == Some(me)
                || host.fight().unit(*by).owner() == Some(me) =>
        {
            let caster = if *unit == me { "your".into() } else { format!("{}'s", name(*unit)) };
            let verb = if *by == me { "interrupt" } else { "interrupts" };
            let spell = ability_or_status_name(host, ability);
            Some((format!("{} {verb} {caster} {spell}", name(*by)), Tone::Notice))
        }
        FightEvent::CastStopped { unit, ability, reason } if *unit == me => {
            let why = stopped_reason(*reason)?;
            Some((format!("{} stopped — {why}", ability_or_status_name(host, ability)), Tone::Notice))
        }
        FightEvent::Died { unit, killer } if *unit == me => {
            // Unattributed harm uses the victim's own id.
            let line = match host.unit_identity(*killer) {
                Some((foe, _)) if *killer != me => format!("You have been slain by {foe}"),
                _ => "You have fallen".into(),
            };
            Some((line, Tone::Taken))
        }
        FightEvent::Died { unit, killer }
            if *killer == me || (host.mob(*unit).is_some() && near_me(host, who, *unit)) =>
        {
            Some((
                format!("{} has been slain", host.unit_name(*unit)),
                Tone::Notice,
            ))
        }
        FightEvent::StatusOn { unit, status, from } if *unit == me && *from != me => Some((
            format!(
                "You are afflicted by {}",
                ability_or_status_name(host, status)
            ),
            Tone::Taken,
        )),
        FightEvent::Revived { unit } if *unit == me => {
            Some(("You rise again".into(), Tone::Notice))
        }
        _ => None,
    }
}

fn miss_line(host: &Host, me: UnitId, user: UnitId, target: UnitId, kind: MissKind) -> (String, Tone) {
    let how = match kind {
        MissKind::Miss => "misses",
        MissKind::Dodge => "is dodged by",
        MissKind::Parry => "is parried by",
        MissKind::Resist => "is resisted by",
        MissKind::Immune => "does nothing to",
        MissKind::PassesThrough => "passes through",
        MissKind::InterruptHardened => {
            let caster = if target == me {
                "You are".into()
            } else {
                format!("{} is", host.unit_name(target))
            };
            return (format!("{caster} hardened against interrupts for now"), Tone::Notice);
        }
    };
    let line = if user == me {
        format!("Your attack {how} {}", host.unit_name(target))
    } else {
        format!("{}'s attack {how} you", host.unit_name(user))
    };
    (line, Tone::Quiet)
}

fn stopped_reason(reason: solvane_rules::fight::CastStop) -> Option<&'static str> {
    use solvane_rules::fight::CastStop::*;
    Some(match reason {
        Movement => "you moved",
        PetLost => "your pet is gone",
        TargetDead => "your target died",
        InvalidTarget => "you can no longer attack that target",
        OutOfRange => "target out of range",
        OutOfSight => "target out of sight",
        OutOfPower => "not enough power left",
        TurnedAway => "your target turned round",
        Unknown | Cancelled | Death | Disengaged => return None,
    })
}

/// What this thing smokes with, if it is a censer.
fn smokes(host: &Host, unit: UnitId) -> Option<&solvane_rules::data::Smoke> {
    host.rules().mobs.sources.kinds.get(&host.mob(unit)?.creature)?.smoke.as_ref()
}

/// A line for the player's own progress: slips, leashed mobs, XP, levels, training, scrolls,
/// scribing and cheats.
fn progress_line(host: &Host, who: PlayerId, e: &Event) -> Option<(String, Tone)> {
    match e {
        Event::Slipped { who: w } if *w == who => {
            return Some(("You lose your grip and fall".into(), Tone::Taken));
        }
        // (A fight between factions far off is none of the player's.)
        Event::MobLeashed { unit } if !near_me(host, who, *unit) => return None,
        Event::AlarmRaised { by, .. } => {
            let mine = host.player(who).is_some_and(|p| p.unit == *by);
            return match host.mob(*by) {
                Some(_) if near_me(host, who, *by) => {
                    Some((format!("{} calls the others", host.unit_name(*by)), Tone::Taken))
                }
                None if mine => Some(("Somebody has heard that".into(), Tone::Taken)),
                _ => None,
            };
        }
        Event::CrewSays { by, .. } if !near_me(host, who, *by) => return None,
        Event::CrewSays { word: crate::host::crew::CrewWord::Strains, .. } => return None,
        Event::CrewSays { by, word: crate::host::crew::CrewWord::Stirs } => {
            let source = host.rules().mobs.sources.kinds.get(&host.mob(*by)?.creature)?;
            return Some((format!("{} {}", host.unit_name(*by), source.stirs), Tone::Taken));
        }
        Event::CrewSays { by, word: crate::host::crew::CrewWord::Hatches } if smokes(host, *by).is_some() => {
            return Some((format!("{} {}", host.unit_name(*by), smokes(host, *by)?.falls), Tone::Quiet));
        }
        Event::CrewSays { by, word: crate::host::crew::CrewWord::Hatches } if bell_text(host, *by).is_some() => {
            return bell_text(host, *by).map(|says| (says, Tone::Taken));
        }
        Event::CrewSays { by, word: crate::host::crew::CrewWord::CalmsDown } if held_text(host, *by).is_some() => {
            return held_text(host, *by).map(|says| (says, Tone::Notice));
        }
        Event::CrewSays { by, word: crate::host::crew::CrewWord::Hatches } if rite_text(host, *by).is_some() => {
            return rite_text(host, *by).map(|says| (says, Tone::Taken));
        }
        Event::CrewSays { by, word } => {
            use crate::host::crew::CrewWord::*;
            let tone = match word {
                RunsHome | FindsBody | Hunts | CarriesOff | Hatches | GetsUp | Calls | Scents | Drops | Wakes | Springs | Pipes | FliesOn | ComesOut | HearsThem | Rings => Tone::Taken,
                Searches | CalmsDown | Leaves | Feeds | Slackens | Stirs | Strains | Listens | Pounds | BreaksLoose => Tone::Quiet,
            };
            let rules = host.rules();
            let family = host.mob(*by).and_then(|m| rules.family(m.family(rules)?).ok());
            let does = rules.ai.crew.says(family.map_or(&[], |f| &f.tags), word.key())?;
            return Some((format!("{} {does}", host.unit_name(*by)), tone));
        }
        Event::TrapSprung { unit, .. } if !near_me(host, who, *unit) => return None,
        Event::TrapSprung { unit, is, .. } => {
            use solvane_areas::dungeon::Hides;
            let mine = host.player(who).is_some_and(|p| p.unit == *unit);
            let name = || host.unit_name(*unit);
            let says = match (mine, is) {
                (true, Hides::Snare) => "A loop closes round your foot".into(),
                (true, Hides::Web) => "You hang in a web".into(),
                (true, _) => "The ground gives way: a pit".into(),
                (false, Hides::Snare) => format!("{} has a foot in a snare", name()),
                (false, Hides::Web) => format!("{} hangs in a web", name()),
                (false, _) => format!("{} falls into a pit", name()),
            };
            return Some((says, if mine { Tone::Taken } else { Tone::Notice }));
        }
        Event::MobLeashed { unit } => {
            return Some((
                format!("{} gives up the chase", host.unit_name(*unit)),
                Tone::Quiet,
            ))
        }
        Event::Xp {
            who: w,
            earned,
            paid,
            from,
        } if *w == who => {
            let (earned, paid) = (earned.round() as i64, paid.round() as i64);
            let what = match from {
                crate::host::XpFrom::Discovery { site } => format!("You discover {site}. "),
                _ => String::new(),
            };
            let line = if paid > 0 {
                format!("{what}You gain {earned} experience ({paid} pays off your Ashen debt)")
            } else {
                format!("{what}You gain {earned} experience")
            };
            return Some((line, Tone::Reward));
        }
        Event::LevelUp {
            who: w,
            level,
            learned,
            to_train,
            hp_gain,
        } if *w == who => {
            let mut line = format!("You have reached level {level}!");
            if hp_gain.round() > 0. {
                line.push_str(&format!(" +{hp_gain:.0} max health."));
            }
            if host.player(who).is_some_and(|p| host.rules().augment_levels(&p.kit.class, *level)
                .is_ok_and(|levels| levels.contains(level))) {
                line.push_str(" You earned an augment point.");
            }
            for id in learned {
                line.push_str(&format!(
                    " You learned {}.",
                    ability_or_status_name(host, id)
                ));
            }
            lesson_directions(&mut line, host, who, to_train);
            return Some((line, Tone::Notice));
        }
        Event::Trained {
            who: w,
            ability,
            paid,
        } if *w == who => {
            let name = ability_or_status_name(host, ability);
            let line = if *paid == 0 {
                format!("You learned {name}.")
            } else {
                format!("You learned {name} ({})", solvane_rules::inventory::coin_text(*paid))
            };
            return Some((line, Tone::Reward));
        }
        Event::ScrollBought {
            who: w,
            ability,
            paid,
        } if *w == who => {
            let (name, level) = class_ability(host, who, ability);
            return Some((
                format!(
                    "You bought the scroll of {name} ({}): scribe it from your bags at level {level}",
                    solvane_rules::inventory::coin_text(*paid)
                ),
                Tone::Reward,
            ));
        }
        Event::Scribed { who: w, ability } if *w == who => {
            let (name, _) = class_ability(host, who, ability);
            return Some((format!("You scribed {name}: you know it now"), Tone::Reward));
        }
        Event::Cheated { who: w, said } if *w == who => {
            return Some((format!("Cheat: {said}"), Tone::Notice));
        }
        _ => death_and_magic_line(host, who, e),
    }
}

/// Shared by the combat log and the death panel. Only list effects
/// that apply to this purse and the gear still in working order.
pub(crate) fn grave_effects(host: &Host, p: &crate::host::Avatar, coin: u64) -> Vec<String> {
    let rules = host.rules();
    let mut lines = vec![];
    if coin > 0 {
        lines.push(format!(
            "Recover your gravestone to reclaim {}.",
            solvane_rules::inventory::coin_text(coin)
        ));
    }
    let penalty = rules.death.echo_penalty * 100.;
    if penalty > 0.0
        && p.inventory
            .worn_iter()
            .any(|w| w.intact(rules).is_some())
    {
        lines.push(format!(
            "Gear bonuses are reduced by {penalty:.0}% until you recover your gravestone."
        ));
    }
    lines
}

/// A line for falls, release and raising, calls, conjured things, illusions, sending home,
/// summoned remains, picked locks and recovery.
fn death_and_magic_line(host: &Host, who: PlayerId, e: &Event) -> Option<(String, Tone)> {
    match e {
        Event::Fell {
            who: w,
            coin,
            merged,
            ..
        } if *w == who => {
            let mut lines = grave_effects(host, host.player(who)?, *coin);
            if *merged {
                lines.push("Your old gravestone has merged with the new one.".into());
            } else if lines.is_empty() {
                lines.push("A gravestone marks where you fell.".into());
            }
            return Some((lines.join(" "), Tone::Taken));
        }
        Event::Released { who: w } if *w == who => {
            let mut line = "You wake at your bind point.".to_string();
            if host.player(who)?.kit.gravestone.is_some() {
                line.push_str(" Recover your gravestone by walking back for free, renting an inn room or paying a grave-keeper. A passage wizard at a Way-Spire opens a gate to it, on credit if need be.");
            }
            return Some((line, Tone::Notice));
        }
        Event::Unstuck { who: w } if *w == who => {
            return Some(("You are free, in the market of Cinderwick.".into(), Tone::Notice));
        }
        Event::Raised { who: w, by } if *w == who => {
            let name = host
                .player(*by)
                .map_or("Someone".into(), |p| p.name.clone());
            return Some((format!("{name} raises you from death"), Tone::Reward));
        }
        Event::Called { who: w, by } if *w == who => {
            let name = host.player(*by).map_or("Someone".into(), |p| p.name.clone());
            return Some((format!("{name} calls you to their side"), Tone::Reward));
        }
        Event::Called { who: w, by } if *by == who => {
            let name = host.player(*w).map_or("them".into(), |p| p.name.clone());
            return Some((format!("You call {name} to your side"), Tone::Reward));
        }
        Event::Conjured { who: w, by, item } if *w == who && *by == who => {
            return Some((format!("You conjure a {item}. It fades when you leave the world"), Tone::Reward));
        }
        Event::Conjured { who: w, by, item } if *w == who => {
            let name = host.player(*by).map_or("Someone".into(), |p| p.name.clone());
            return Some((format!("{name} conjures you a {item}. It fades when you leave the world"), Tone::Reward));
        }
        Event::Conjured { who: w, by, item } if *by == who => {
            let name = host.player(*w).map_or("them".into(), |p| p.name.clone());
            return Some((format!("You conjure {name} a {item}"), Tone::Reward));
        }
        Event::Illusion { who: w, people } if *w == who => {
            return Some(match people {
                Some(p) => {
                    let name = host.rules().race(p).map_or(p.clone(), |r| r.name.clone());
                    (format!("You take on the look of the {name}"), Tone::Reward)
                }
                None => ("Your illusion fades".into(), Tone::Notice),
            });
        }
        Event::SentHome { who: w, by } if *w == who && *by == who => {
            return Some(("You step home to your bind point".into(), Tone::Reward));
        }
        Event::SentHome { who: w, by } if *w == who => {
            let name = host.player(*by).map_or("Someone".into(), |p| p.name.clone());
            return Some((format!("{name} sends you home to your bind point"), Tone::Reward));
        }
        Event::SentHome { who: w, by } if *by == who => {
            let name = host.player(*w).map_or("them".into(), |p| p.name.clone());
            return Some((format!("You send {name} home"), Tone::Reward));
        }
        Event::RemainsSummoned { who: w, by, .. } if *w == who && *by != who => {
            let name = host.player(*by).map_or("Someone".into(), |p| p.name.clone());
            return Some((format!("{name} brings your gravestone to them"), Tone::Reward));
        }
        Event::RemainsSummoned { who: w, by, .. } if *by == who => {
            let whose = if *w == who {
                "your".into()
            } else {
                host.player(*w).map_or("their".into(), |p| format!("{}'s", p.name))
            };
            return Some((format!("You bring {whose} gravestone to your feet"), Tone::Reward));
        }
        Event::LockPicked { who: w } if *w == who => {
            return Some(("You pick the lock".into(), Tone::Reward));
        }
        Event::Raised { who: w, by } if *by == who => {
            let name = host.player(*w).map_or("them".into(), |p| p.name.clone());
            return Some((format!("You raise {name}"), Tone::Reward));
        }
        Event::Recovered {
            who: w,
            how,
            coin,
            debt_off,
        } if *w == who => {
            let mut line = how.line().to_string();
            if *coin > 0 {
                line.push_str(&format!(
                    ", with {}",
                    solvane_rules::inventory::coin_text(*coin)
                ));
            }
            if *debt_off >= 1.0 {
                line.push_str(&format!(
                    ". {} of your Ashen debt is lifted",
                    debt_off.round() as i64
                ));
            }
            return Some((line, Tone::Reward));
        }
        _ => service_line(host, who, e),
    }
}

/// A line for services, refusals, debt, loot, caches and progress keys.
fn service_line(host: &Host, who: PlayerId, e: &Event) -> Option<(String, Tone)> {
    match e {
        Event::Served {
            who: w,
            person,
            offer,
            paid,
            owed,
            morning,
        } if *w == who => {
            use solvane_rules::services::Offer;
            let name = (host.quests().and_then(|b| b.person(person)))
                .map_or(person.clone(), |p| p.name.clone());
            let what = match offer {
                Offer::Bind => format!("{name} writes your name in the book: you are bound here"),
                Offer::Room if *morning => {
                    "You sleep the night through and wake rested".to_string()
                }
                Offer::Room => "You rest a while and rise refreshed".to_string(),
                Offer::Meal => "A hot meal by the fire: you are Well-Fed".to_string(),
                Offer::Recall => format!("{name} says the rites over your gravestone"),
                Offer::GraveGate => format!("{name} opens a gate to your grave"),
                Offer::SettleGate => format!("You owe {name} nothing more"),
                // The doorway has a line of its own.
                Offer::Bank | Offer::Train | Offer::Passage => return None,
            };
            let paid = if *owed > 0 {
                format!(" on credit: you owe {}", solvane_rules::inventory::coin_text(*owed))
            } else if *paid > 0 {
                format!(" ({})", solvane_rules::inventory::coin_text(*paid))
            } else {
                String::new()
            };
            return Some((format!("{what}{paid}"), Tone::Reward));
        }
        Event::WarmBun { who: w } if *w == who => {
            return Some(("A bun, still warm from the cupboard: you are Well-Fed".into(), Tone::Reward));
        }
        Event::ServiceRefused { who: w, why } if *w == who => {
            return Some((why.clone(), Tone::Quiet));
        }
        Event::Debt { who: w, added } if *w == who => {
            let owed = host.player(who).map_or(*added, |p| p.kit.debt.max(*added));
            return Some((
                format!(
                    "Death leaves an Ashen debt: {} experience to work off",
                    owed.round() as i64
                ),
                Tone::Taken,
            ));
        }
        Event::LootReady { who: w, corpse, .. } if *w == who => {
            return Some((
                format!(
                    "{} left loot: click the body to take it",
                    host.unit_name(*corpse)
                ),
                Tone::Reward,
            ));
        }
        Event::SealEarned { who: w, name } if *w == who => {
            return Some((format!("You earned the {name}"), Tone::Reward));
        }
        Event::CacheLooted { who: w, name, .. } if *w == who => {
            return Some((format!("You loot {name}"), Tone::Reward));
        }
        Event::DoorGave { words, bites, .. } if !words.is_empty() => {
            return Some((words.clone(), if *bites { Tone::Notice } else { Tone::Reward }));
        }
        Event::ProgressKeyFound {
            who: w,
            finder,
            key_name,
            pulled,
            fixture_id,
        } => {
            use crate::dungeon::underways::{cheese::{KING, WHEEL}, fixtures::{procession::{ONE, TWO, THREE}, FLUMES, GROWERS, SHUTTER}};
            let text = match (*w == who, *pulled, fixture_id.as_str()) {
                (_, true, TWO) => "One brass catch seats. The first plinth glows.".into(),
                (_, true, THREE) => "A second catch seats. One plinth remains dark.".into(),
                (_, true, ONE) => "Three catches hold. The strongroom is unlatched.".into(),
                (_, true, SHUTTER) => "The shutter strikes twice. Far above, Cinderwick’s market bell answers.".into(),
                (_, true, FLUMES) => "The flumes take the pressure. Above the silent market bell, a brass gear rises.".into(),
                (_, true, GROWERS) => "Water spills into the growers’ beds. A green cap rises above the silent market bell.".into(),
                (true, false, id) if id.starts_with("coast/") => {
                    let f = solvane_rules::quests::dives::find(id)?;
                    if matches!(id, "coast/bell" | "coast/signal") && host.mechanism_open(SHUTTER) {
                        "Two notes ring across Lower Copper Street. A fresh brass bolt carries Pella’s mark. Tell Tivik at the archive.".into()
                    } else { f.text.clone() }
                }
                (false, false, id) if id.starts_with("coast/") => return None,
                (false, false, solvane_rules::quests::fixtures::WATERPROOF_BOOK) => format!("{finder} copied the brass cover."),
                (true, false, solvane_rules::quests::fixtures::WATERPROOF_BOOK) =>
                    "You copy the marks pressed into the brass. Rise for air, then ask Rissa Brass at Cinderwick market about the book.".into(),
                (true, false, KING) => "The ring slides onto the spoon as if it had been made for it. You take the royal seal from the cushion.".into(),
                (true, false, WHEEL) => "The wheel comes free. One last drop falls. A bell is stamped in the rind.".into(),
                (true, false, _) => format!("You found the {key_name} (shared with your party)"),
                (false, false, _) => format!("{finder} found the {key_name}"),
                (true, true, _) => format!("You pulled the {key_name} (for your whole party)"),
                (false, true, _) => format!("{finder} pulled the {key_name}"),
            };
            return Some((text, Tone::Reward));
        }
        _ => world_event_line(host, who, e),
    }
}

/// What one reads when a danger on the ground is about to begin.
fn hazard_cue(kind: Option<HazardKind>) -> &'static str {
    match kind {
        Some(HazardKind::Steam) => "It hisses! Step back from the steam.",
        Some(HazardKind::Gas) => "It stinks, and the crack begins to breathe! Step back from it.",
        Some(HazardKind::Dust) => "The puffball swells! Step back, or it blinds you.",
        Some(HazardKind::Gust) => "The grass lies down. A gust is coming: lean into it, or get off the grass.",
        Some(HazardKind::Current) => "The cables spit! Get out of the water.",
        Some(HazardKind::Censer) => "The censer lifts its lid! Step back from it.",
        Some(HazardKind::Lurker) => "The water swells! Step back from the edge.",
        Some(HazardKind::Swoop) => "A shadow comes down on you! Get off the rime before the frost does.",
        _ => "Heat surges from the thermal fissure — step onto the dry rim!",
    }
}

/// A line for hazards, loot, warnings, standing, attunement, doors and home stones.
fn world_event_line(host: &Host, who: PlayerId, e: &Event) -> Option<(String, Tone)> {
    match e {
        Event::HazardWarning {
            who: w, hazard_id, ..
        } if *w == who && host.pyre_duration(hazard_id) > 0. => {
            return Some((
                "The pyre is fading! Leave the ash circle.".into(),
                Tone::Notice,
            ));
        }
        Event::HazardWarning {
            who: w, hazard_id, ..
        } if *w == who && Host::GLASSHOUSE_BEDS.contains(&hazard_id.as_str()) => {
            return Some((
                "The bright blooms are swelling! Move to the dark bed.".into(),
                Tone::Notice,
            ));
        }
        Event::HazardWarning {
            who: w, hazard_id, ..
        } if *w == who && Host::PRAYER_RINGS.contains(&hazard_id.as_str()) => {
            let cue = if hazard_id == Host::PRAYER_RINGS[0] {
                "The sun is breaking! Move out to the aisle."
            } else {
                "The aisle is breaking! Move inside the sun."
            };
            return Some((cue.into(), Tone::Notice));
        }
        Event::HazardWarning { who: w, hazard_id, .. } if *w == who => {
            return Some((hazard_cue(host.hazard_kind(hazard_id)).into(), Tone::Notice));
        }
        Event::Looted {
            who: w,
            coin,
            things,
            ..
        } if *w == who => {
            let mut got: Vec<String> = things.clone();
            if *coin > 0 {
                got.insert(0, solvane_rules::inventory::coin_text(*coin));
            }
            if got.is_empty() {
                return None;
            }
            return Some((format!("You loot {}", got.join(", ")), Tone::Reward));
        }
        Event::Front { who: w, front, side, news } if *w == who => {
            let f = host.front_views().nth(*front)?.front;
            let name = &host.rules().faction(&f.sides[*side].faction).ok()?.name;
            return Some(match news {
                FrontNews::Joined => (format!("You fight for {name} on {}", f.name), Tone::Notice),
                FrontNews::Parted => (format!("{name} no longer count on your blade"), Tone::Notice),
                FrontNews::Hunted => (format!("{name} hunt you, and their enemies want no help from you"), Tone::Notice),
                FrontNews::Forgotten => (format!("{name} have stopped looking for you"), Tone::Notice),
                FrontNews::Broken => (format!("The champion of {name} has fallen. Their line breaks!"), Tone::Reward),
                FrontNews::Rallied => (format!("{name} have a new champion and march again"), Tone::Notice),
            });
        }
        Event::LightTurns { who: w, says, dark } if *w == who => {
            return Some((says.clone(), if *dark { Tone::Notice } else { Tone::Quiet }));
        }
        Event::WaterTurns { who: w, says, rises } if *w == who => {
            return Some((says.clone(), if *rises { Tone::Notice } else { Tone::Quiet }));
        }
        Event::Sides { who: w, news } if *w == who => {
            use crate::host::sides::SideNews;
            return Some(match news {
                SideNews::Calm(name) => (format!("{} let you be, now that you fight their enemies", capital(name)), Tone::Notice),
                SideNews::Hated([a, b]) => (format!("You have killed on both sides. {} and {b} hate you alike", capital(a)), Tone::Notice),
            });
        }
        Event::Warned { unit, who: w } if *w == who => {
            return Some((
                format!("{} warns you off: come no closer", host.unit_name(*unit)),
                Tone::Notice,
            ));
        }
        Event::Standing {
            who: w,
            faction,
            by,
        } if *w == who => {
            let name = host
                .rules()
                .faction(faction)
                .map_or(faction.as_str(), |f| f.name.as_str());
            let tone = if *by > 0.0 { Tone::Reward } else { Tone::Taken };
            return Some((format!("{}  {name}", standing_score(*by)), tone));
        }
        Event::Attuned { who: w, node } if *w == who => {
            return Some((
                format!("You attune to {}", node_name(host, node)),
                Tone::Notice,
            ));
        }
        // (The wizard's own line tells of a gate to a grave.)
        Event::DoorOpened(d) if d.by == Some(who) && d.to.as_deref() != Some(crate::host::TO_GRAVE) => {
            // Only the home stone opens a doorway with no node behind it.
            let line = match d.to.as_deref() {
                Some(n) => format!("A doorway opens to {}", node_name(host, n)),
                None => "Your home stone opens a doorway to your bind point".to_string(),
            };
            return Some((line, Tone::Notice));
        }
        Event::HomeStoneGiven { who: w } if *w == who => {
            return Some((
                "A home stone now rests in your inventory: use it to open a doorway home".into(),
                Tone::Reward,
            ));
        }
        Event::KeepsakeGiven { who: w, keepsake } if *w == who => {
            return Some((
                format!("{}: it has a slot of its own in your inventory", keepsake.name()),
                Tone::Reward,
            ));
        }
        Event::PictureRefused { who: w, why } if *w == who => {
            return Some((why.clone(), Tone::Quiet));
        }
        Event::HomeStoneRefused { who: w, why } if *w == who => {
            return Some((why.clone(), Tone::Quiet));
        }
        _ => None,
    }
}

/// A readable name for an ability or status id ("sun_lance_smite" ->
/// "Sun-Lance Smite" from the class data, else the id in words).
/// Whether `who` carries the scroll of their class ability `id`.
pub(crate) fn carries_scroll(host: &Host, who: PlayerId, id: &str) -> bool {
    let (Some(p), Some(inv)) = (host.player(who), host.inventory(who)) else {
        return false;
    };
    let Ok(scroll) = host.rules().scroll(&p.kit.class, id) else {
        return false;
    };
    inv.cells().into_iter().any(|(_, s)| {
        matches!(s.map(|s| &s.thing),
            Some(solvane_rules::inventory::Thing::Goods(g)) if g.id == scroll.id)
    })
}

fn lesson_directions(line: &mut String, host: &Host, who: PlayerId, to_train: &[String]) {
    let mut hall = Vec::new();
    let mut bags = Vec::new();
    for id in to_train {
        let (name, _) = class_ability(host, who, id);
        if let Some(hint) = host.player(who).and_then(|p| host.field_lesson_hint(&p.kit.class, id)) {
            line.push_str(&format!(" {hint} to learn {name}."));
        } else if carries_scroll(host, who, id) {
            bags.push(name);
        } else {
            hall.push(name);
        }
    }
    if !hall.is_empty() {
        line.push_str(&format!(" New at your hall master: {}.", hall.join(", ")));
    }
    if !bags.is_empty() {
        line.push_str(&format!(" Scribe from your bags: {}.", bags.join(", ")));
    }
}

/// The name and level of `who`'s class ability `id` (its id if unknown).
fn class_ability(host: &Host, who: PlayerId, id: &str) -> (String, u32) {
    (host.player(who))
        .and_then(|p| host.rules().class_ability(&p.kit.class, id).ok())
        .map_or((id.to_string(), 0), |a| (a.name.clone(), a.level))
}

pub fn ability_or_status_name(host: &Host, id: &str) -> String {
    for u in host.fight().units() {
        if let Some(a) = u.sheet().abilities.iter().find(|a| a.id == id) {
            return a.name.clone();
        }
    }
    title(id)
}

/// A travel node's name (its id if the map has none).
fn node_name(host: &Host, id: &str) -> String {
    host.travel_nodes()
        .iter()
        .find(|n| n.id == id)
        .map_or_else(|| id.to_string(), |n| n.name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::OpenGround;
    
    
    

    use solvane_rules::test_rules as rules;

    #[test]
    fn a_death_names_only_a_known_attacker() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ash", [0.; 3], 0.);
        let blank = h.join(" ", [1., 0., 0.], 0.);
        let other = h.join("Reed", [2., 0., 0.], 0.);
        let unit = h.player(me).unwrap().unit;
        let line = |killer| {
            let event = Event::Fight(FightEvent::Died { unit, killer });
            log_line(&h, me, &event).unwrap().0
        };
        for killer in [unit, h.player(blank).unwrap().unit, usize::MAX] {
            assert_eq!(line(killer), "You have fallen");
        }
        assert_eq!(line(h.player(other).unwrap().unit), "You have been slain by Reed");
    }

    #[test]
    fn harm_from_the_world_is_no_blow_of_ones_own() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ash", [0.; 3], 0.);
        let unit = h.player(me).unwrap().unit;
        h.take_events();
        h.fight_mut_for_test().harm(unit, 3., Cause::Status("lava".into()));
        h.tick();
        let events = h.take_events();
        let read: Vec<_> = events.iter().filter_map(|e| log_line(&h, me, &e.event)).map(|l| l.0).collect();
        assert!(read.contains(&"Lava hurts you for 3".to_string()), "{read:?}");
    }

    #[test]
    fn interrupt_log_names_the_actor_even_if_the_caster_targets_someone_else() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let a = h.join("Ash", [0.; 3], 0.);
        let b = h.join("Reed", [1., 0., 0.], 0.);
        let event = Event::Fight(FightEvent::Interrupted {
            unit: h.player(b).unwrap().unit,
            by: h.player(a).unwrap().unit,
            ability: "test_spell".into(),
            cause: None,
            status: None,
        });
        assert_eq!(log_line(&h, a, &event).unwrap().0, "You interrupt Reed's Test Spell");
        assert_eq!(log_line(&h, b, &event).unwrap().0, "Ash interrupts your Test Spell");
    }

    #[test]
    fn con_tracks_both_sides_of_each_band_as_the_viewer_levels() {
        use crate::bodies::Con;
        let bands = [
            (0, 3, [164, 170, 179]),
            (4, 6, [72, 228, 99]),
            (7, 8, [91, 225, 255]),
            (9, 9, [83, 132, 255]),
            (10, 10, [255, 255, 255]),
            (11, 12, [255, 230, 57]),
            (13, 14, [255, 144, 45]),
            (15, 60, [255, 68, 61]),
        ];
        for (lo, hi, color) in bands {
            for target in [lo, hi] {
                assert_eq!(Con::between(rules(), 10, target).srgb(), color);
            }
        }
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ash", [0.; 3], 0.);
        let u = h.spawn_mob("redjaw_scout", 9, [0., 0., 4.], 0., 0, 0).unwrap();
        h.apply_intent(me, crate::intent::Intent::Target(Some(u as u32)));
        for level in [8, 9, 10, 12, 16] {
            h.player_mut_for_test(me).kit.level = level;
            let name = combat(&h, me).unwrap().target.unwrap().con;
            assert_eq!(name, Con::between(rules(), level, 9));
        }
    }

    #[test]
    fn the_targets_dots_and_debuffs_show_the_viewers_own_first() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let kit = || crate::host::Kit::new("druid", "human", 10);
        let me = h.join_as("Ava", kit(), [0.; 3], 0.).unwrap();
        let mate = h.join_as("Brannoc", kit(), [1., 0., 0.], 0.).unwrap();
        let mob = h
            .spawn_mob("redjaw_scout", 2, [0., 0., 6.], 180., 0, 0)
            .unwrap();
        let (mine, theirs) = (h.player(me).unwrap().unit, h.player(mate).unwrap().unit);
        h.apply_intent(me, crate::intent::Intent::Target(Some(mob as u32)));
        let f = h.fight_mut_for_test();
        // Spells can be resisted: cast until it lands.
        let cast = |f: &mut solvane_rules::Fight<'static>, who| {
            for _ in 0..20 {
                f.use_ability(who, "moonfire", Some(mob)).unwrap();
                if f.unit(mob).statuses(f.time()).any(|s| s.3 == who) {
                    return;
                }
            }
            panic!("moonfire never landed");
        };
        cast(f, theirs);
        // The mob's own buff on itself is no debuff.
        let ward: solvane_rules::data::StatusDef =
            serde_json::from_str(r#"{"id":"ward","duration":10,"tags":["shield"]}"#).unwrap();
        f.give_status(mob, &ward);
        let d = target_debuffs(&h, mine, mob);
        assert_eq!(d.len(), 1, "the mate's moonfire only: {d:?}");
        assert!(!d[0].mine && d[0].caster == "Brannoc");
        cast(h.fight_mut_for_test(), mine);
        let d = combat(&h, me).unwrap().target.unwrap().debuffs;
        assert!(
            d[0].mine && d[0].dot && d[0].name == "Moonfire" && d[0].caster == "Ava",
            "{d:?}"
        );
        assert_eq!(d[0].ability, Some(("druid".into(), "moonfire".into())));
        assert!(d[0].left.is_some_and(|s| s > 17.0) && d[0].total == 18.0);
    }

    #[test]
    fn a_mob_debuff_without_a_class_icon_picks_one_by_its_tags() {
        let cfg = &rules().ui.target_debuffs;
        let tags = |t: &[&str]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(cfg.icon_for(&tags(&["dot", "poison"])), "poison");
        assert_eq!(cfg.icon_for(&tags(&["bleed", "dot"])), "bleed");
        assert_eq!(cfg.icon_for(&tags(&["stun"])), "stun");
        assert_eq!(cfg.icon_for(&tags(&[])), cfg.fallback);
        let dir = solvane_base::repo::game().join("ui/icons/abilities/status");
        for id in cfg.icons.iter().map(|[_, i]| i).chain([&cfg.fallback]) {
            assert!(dir.join(format!("{id}.webp")).exists(), "status icon {id}");
        }
    }

    #[test]
    fn gear_stays_on_the_sheet_and_its_timed_effect_reaches_the_buff_bar() {
        use crate::intent::{Cheat, Intent};
        use solvane_rules::inventory::{ItemOp, Loc};
        let r = rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let me = h.join_as("Ava", crate::host::Kit::new("enchanter", "elf", 12), [0.; 3], 0.).unwrap();
        let unit = h.player(me).unwrap().unit;
        h.apply_intent(me, Intent::Cheat(Cheat::Give("sailcloth_keepsake".into())));
        h.apply_intent(me, Intent::Item(ItemOp::Equip { from: Loc::Pack(0) }));
        let inv = crate::item_view::inventory(&h, me).unwrap();
        assert_eq!(inv.enchantments.len(), 1);
        let enchantment = h.inventory(me).unwrap().worn_iter()
            .find_map(|w| r.item_aspect(w.item)).unwrap();
        assert!(inv.enchantments[0].contains(&enchantment.name));
        assert!(h.fight().aura(unit, &enchantment.status.id).is_some());
        let haste = &enchantment.status.procs[0].effects[0].statuses[0];
        h.fight_mut_for_test().give_status(unit, haste);
        let buffs = combat(&h, me).unwrap().buffs;
        assert!(!buffs.iter().any(|b| b.status == enchantment.status.id));
        assert!(buffs.iter().any(|b| b.status == haste.id && b.left.is_some()));
        assert!(inv.worn.iter().flatten().any(|c| c.lines.iter().any(|l| l.0.contains("critical hit"))));
        let slot = solvane_rules::inventory::paperdoll_index(solvane_rules::items::Slot::Neck);
        h.apply_intent(me, Intent::Item(ItemOp::Unequip { slot }));
        assert!(crate::item_view::inventory(&h, me).unwrap().enchantments.is_empty());
    }

    #[test]
    fn a_hidden_rogue_sees_the_buff_and_can_end_it_but_not_a_passive() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let shown = |h: &Host, me| combat(h, me).unwrap().buffs;
        let rogue = h.join_as("Ava", crate::host::Kit::new("rogue", "human", 20), [0.; 3], 0.).unwrap();
        h.apply_intent(rogue, crate::intent::Intent::UseAbility("hide".into()));
        h.tick();
        let hide = shown(&h, rogue).into_iter().find(|b| b.status == "stealth").expect("Hide has an icon");
        assert!(hide.good && hide.can_end);
        assert!(hide.hiding.is_some_and(|h| h.run_ends), "its tooltip says that a run ends it");
        let warrior = h.join_as("Brannoc", crate::host::Kit::new("warrior", "human", 20), [1.; 3], 0.).unwrap();
        let buffs = shown(&h, warrior);
        let iron = buffs.iter().find(|b| b.status == "iron_constitution").unwrap();
        assert!(iron.good && !iron.can_end);
    }

    #[test]
    fn a_trait_against_a_crowd_shows_only_while_it_works() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let monk = h.join_as("Ava", crate::host::Kit::new("monk", "human", 20), [0.; 3], 0.).unwrap();
        let shown = |h: &Host| combat(h, monk).unwrap().buffs.into_iter().find(|b| b.status == "river_around_stones");
        assert!(shown(&h).is_none(), "nobody fights the monk");
        let me = h.player(monk).unwrap().unit;
        for x in [2., -2.] {
            let mob = h.spawn_mob("redjaw_scout", 2, [x, 0., 2.], 180., 0, 0).unwrap();
            h.fight_mut_for_test().aggro(mob, me);
        }
        h.tick();
        let b = shown(&h).expect("two enemies fight the monk");
        assert!(b.good && !b.can_end && b.left.is_some());
    }

    #[test]
    fn the_party_frames_show_the_other_players() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        assert!(party(&h, me).is_empty(), "alone: no party frames");
        let other = h.join("Brannoc", [2.0, 0.0, 0.0], 0.0);
        let p = party(&h, me);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].name, "Brannoc");
        assert_eq!(p[0].unit, h.player(other).unwrap().unit);
        assert!(p[0].hp.0 > 0.99 * p[0].hp.1 && !p[0].dead);
        assert_eq!(p[0].people, "human");
        // The view knows its own unit, so a click on the portrait targets it.
        assert_eq!(combat(&h, me).unwrap().unit, h.player(me).unwrap().unit);
    }

    #[test]
    fn group_rows_match_each_members_own_primary_pool() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.; 3], 0.);
        for (class, kind) in [
            ("wizard", Resource::Mana),
            ("monk", Resource::Ki),
            ("warrior", Resource::Endurance),
        ] {
            let seat = h.join_as(class, crate::host::Kit::new(class, "human", 1), [2., 0., 0.], 0.).unwrap();
            let group = party(&h, me);
            let mate = group.iter().find(|m| m.unit == h.player(seat).unwrap().unit).unwrap();
            let own = combat(&h, seat).unwrap();
            let pool = mate.power.unwrap();
            assert_eq!(mate.hp, own.hp);
            assert_eq!(pool.kind, kind);
            assert_eq!(Some(pool.fraction()), own.power);
            assert!(pool.current > 0. && pool.max >= pool.current);
        }
        assert_eq!(party(&h, me).len(), 3);
    }

    #[test]
    fn the_target_pointer_says_which_way_to_turn() {
        let me = [0.0, 0.0, 0.0];
        // Facing north (-Z, yaw 180): east (+X) is to the right.
        let north = 180.0;
        let at = |p| toward_deg(me, north, p).unwrap();
        assert!(at([0.0, 0.0, -5.0]).abs() < 1e-3, "ahead");
        assert!((at([5.0, 3.0, 0.0]) - 90.0).abs() < 1e-3, "east is right");
        assert!((at([-5.0, 0.0, 0.0]) + 90.0).abs() < 1e-3, "west is left");
        assert!((at([0.0, 0.0, 5.0]).abs() - 180.0).abs() < 1e-3, "behind");
        // Facing east (yaw 90), north is to the left.
        let east = toward_deg(me, 90.0, [0.0, 0.0, -5.0]).unwrap();
        assert!((east + 90.0).abs() < 1e-3);
        assert_eq!(toward_deg(me, north, [0.05, 2.0, 0.0]), None, "on oneself");
    }
}
