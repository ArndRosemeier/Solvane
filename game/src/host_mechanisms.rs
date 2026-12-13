//! Dungeon fixtures. Permanent in the host's world, never in the guest's character.
//! A latch is a one-way transition. A fresh world resets it, so a live leaf
//! cannot descend onto an occupant or strand the other half of a party.

use super::{interaction_distance, Event, Host, PlayerId, Pos, Refused, Space};
use crate::{
    nav::WalkMap,
    space::{eye, TownCover},
};
use engine::{glam::Vec3, settlement::solids::SolidBox};
use solvane_rules::inventory::{Inventory, ItemOp, Loc, Thing};
use std::{collections::BTreeMap, sync::Arc};

/// Static wall index and walk raster. Prepare on the same worker as the geometry.
#[derive(Clone)]
pub struct BuiltCover {
    walls: Arc<TownCover>,
    walk: Arc<WalkMap>,
    floor: f32,
}

impl BuiltCover {
    /// Segment in world coordinates, shared by combat and discovery sight.
    pub(crate) fn blocks(&self, a: Vec3, b: Vec3) -> bool {
        self.walls.blocks(a, b)
    }

    /// Only accept points within this site's footprint. Outside it the
    /// absence of walls says nothing about an unrelated cave's bedrock.
    pub(crate) fn air_at(&self, p: Vec3, margin: f32) -> bool {
        p.y > self.floor + margin
            && self.walk.inside(p.x, p.z)
            && !self.blocks(p - Vec3::Y * margin, p + Vec3::Y * margin)
    }

    pub fn new(solids: Vec<SolidBox>, floor_y: f32) -> Self {
        let walk = WalkMap::town(&solids, |_, _| floor_y);
        Self {
            walls: Arc::new(TownCover::new(solids)),
            walk: Arc::new(walk),
            floor: floor_y,
        }
    }
}

struct Leaf {
    at: Pos,
    yaw: f32,
    width: f32,
    height: f32,
}

impl Leaf {
    fn bounds(&self) -> SolidBox {
        let [x, y, z] = self.at;
        SolidBox {
            center: [x as f64, (y + self.height * 0.5) as f64, z as f64],
            half: [
                self.width as f64 * 0.5,
                self.height as f64 * 0.5,
                Mechanism::HALF_DEPTH as f64,
            ],
            yaw_deg: self.yaw as f64,
            pitch_deg: 0.,
        }
    }

    fn side(&self, p: Pos) -> f32 {
        let (s, c) = self.yaw.to_radians().sin_cos();
        (p[0] - self.at[0]) * s + (p[2] - self.at[2]) * c
    }
}

enum Action {
    /// A remote lever, reachable only on the inside (+Z after yaw).
    Raise(Leaf),
    Unlock(Leaf, String),
    Cache {
        label: &'static str,
        reward: Box<Thing>,
    },
}

/// Host-installed data. Clients send only the stable site/object id.
pub struct Mechanism {
    id: String,
    at: Pos,
    action: Action,
}

impl Mechanism {
    /// Half the leaf thickness in metres for the body, route raster and reach checks.
    pub const HALF_DEPTH: f32 = 0.1;

    /// Centred on the opening, y at floor level. Place the handle on the inside.
    pub fn barred(id: &str, at: Pos, yaw_deg: f32, width: f32, height: f32, lever: Pos) -> Self {
        Self {
            id: id.into(),
            at: lever,
            action: Action::Raise(Leaf {
                at,
                yaw: yaw_deg,
                width,
                height,
            }),
        }
    }

    /// The keyhole may face either side. Use the same coordinates for the handle
    /// and prompt. Key IDs are ordinary goods, spent from carried stacks only.
    pub fn keyed(id: &str, at: Pos, yaw_deg: f32, width: f32, height: f32, key: &str) -> Self {
        Self {
            id: id.into(),
            at,
            action: Action::Unlock(
                Leaf {
                    at,
                    yaw: yaw_deg,
                    width,
                    height,
                },
                key.into(),
            ),
        }
    }

    pub fn chest(id: &str, at: Pos, reward: Thing) -> Self {
        Self {
            id: id.into(),
            at,
            action: Action::Cache {
                label: "Open chest",
                reward: Box::new(reward),
            },
        }
    }

    pub fn reliquary(id: &str, at: Pos, reward: Thing) -> Self {
        Self {
            id: id.into(),
            at,
            action: Action::Cache {
                label: "Open reliquary",
                reward: Box::new(reward),
            },
        }
    }

    fn leaf(&self) -> Option<&Leaf> {
        match &self.action {
            Action::Raise(l) | Action::Unlock(l, _) => Some(l),
            Action::Cache { .. } => None,
        }
    }

    fn valid(&self) -> bool {
        !self.id.trim().is_empty()
            && self.at.into_iter().all(f32::is_finite)
            && self.leaf().is_none_or(|l| {
                l.at.into_iter().all(f32::is_finite)
                    && l.yaw.is_finite()
                    && (0.25..=64.).contains(&l.width)
                    && (0.25..=64.).contains(&l.height)
            })
            && match &self.action {
                Action::Raise(l) => l.side(self.at) > Self::HALF_DEPTH,
                Action::Unlock(_, key) => !key.trim().is_empty(),
                Action::Cache { .. } => true,
            }
    }

    fn handle(&self, feet: Pos) -> Pos {
        match &self.action {
            Action::Unlock(l, _) => {
                // Reach the handle on this side of the solid door, never its centre.
                let d = (Self::HALF_DEPTH + 0.05).copysign(l.side(feet));
                let (s, c) = l.yaw.to_radians().sin_cos();
                [l.at[0] + s * d, l.at[1], l.at[2] + c * d]
            }
            _ => self.at,
        }
    }
}

/// A cheap snapshot for the fight. Hosts and guest mirrors never share mutable latches.
#[derive(Clone)]
pub(super) struct Interior {
    base: Arc<dyn Space>,
    rooms: Vec<BuiltCover>,
    opaque: Arc<TownCover>,
}

impl Space for Interior {
    fn ground_y(&self, p: Pos) -> f32 {
        self.base.ground_y(p)
    }
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        self.base.distance(a, b)
    }
    fn sees(&self, a: Pos, b: Pos) -> bool {
        !self.opaque.blocks(eye(a), eye(b))
            && !self.rooms.iter().any(|room| room.blocks(eye(a), eye(b)))
            && self.base.sees(a, b)
    }
}

/// Mutate only via Host::interact and Host::restore_fixtures.
pub(super) struct Mechanisms {
    by_id: BTreeMap<String, Mechanism>,
    opened: Vec<String>,
    space: Interior,
    /// Reaching through bars is forbidden even where sight is clear.
    closed: TownCover,
}

impl Mechanisms {
    pub(super) fn new(base: impl Space + 'static) -> Self {
        Self {
            by_id: BTreeMap::new(),
            opened: vec![],
            closed: TownCover::default(),
            space: Interior {
                base: Arc::new(base),
                rooms: vec![],
                opaque: Arc::default(),
            },
        }
    }

    pub(super) fn space(&self) -> Interior {
        self.space.clone()
    }
}

fn carried_key(inv: &Inventory, key: &str) -> Option<Loc> {
    inv.cells().into_iter().find_map(|(loc, slot)| {
        matches!(&slot?.thing,Thing::Goods(g) if g.id == key).then_some(loc)
    })
}

impl Host {
    pub fn install_built_cover(&mut self, cover: BuiltCover) {
        self.mechanisms.space.rooms.push(cover);
        self.refresh_mechanisms();
    }

    pub fn install_mechanism(&mut self, m: Mechanism) -> Result<(), String> {
        if !m.valid() || self.mechanisms.by_id.contains_key(&m.id) {
            return Err(format!("invalid or duplicate dungeon fixture {}", m.id));
        }
        self.mechanisms.by_id.insert(m.id.clone(), m);
        self.refresh_mechanisms();
        Ok(())
    }

    pub fn mechanism_open(&self, id: &str) -> bool {
        self.opened_fixtures().iter().any(|s| s == id)
    }

    pub(super) fn opened_fixtures(&self) -> &[String] {
        &self.mechanisms.opened
    }

    pub(super) fn restore_fixtures(&mut self, ids: &[String]) {
        let mut changed = false;
        for id in ids {
            if !self.mechanism_open(id) {
                self.mechanisms.opened.push(id.clone());
                changed = true;
            }
        }
        if changed {
            self.refresh_mechanisms();
        }
    }

    /// The heavy work (static wall index and raster) is done once on a worker.
    /// Only small closed-leaf overlays change when a mechanism opens.
    pub(super) fn refresh_mechanisms(&mut self) {
        let mut closed = vec![];
        let mut opaque = vec![];
        for (id, m) in &self.mechanisms.by_id {
            if self.mechanism_open(id) {
                continue;
            }
            if let Some(l) = m.leaf() {
                closed.push(l.bounds());
                if matches!(m.action, Action::Unlock(..)) {
                    opaque.push(l.bounds());
                }
            }
        }
        let maps = self
            .mechanisms
            .space
            .rooms
            .iter()
            .map(|room| {
                let gates = closed.iter().filter_map(|b| {
                    let p = b.center.map(|v| v as f32);
                    if !room.walk.inside(p[0], p[2]) {
                        return None;
                    }
                    let s = engine::solids::Solid::cuboid(
                        p,
                        b.half.map(|v| v as f32),
                        b.yaw_deg as f32,
                    );
                    s.stops_feet_at(room.floor).then_some(s)
                });
                (room.floor, Arc::new(room.walk.with_gates(gates)))
            })
            .collect();
        self.routes.set_built(maps);
        self.mechanisms.closed = TownCover::new(closed);
        self.mechanisms.space.opaque = Arc::new(TownCover::new(opaque));
        self.fight.set_space(self.mechanisms.space());
    }

    /// Physical reach, including line of sight to the handle and the correct side.
    fn reach_fixture(&self, who: PlayerId, m: &Mechanism) -> Result<f32, Refused> {
        let p = self.players.get(&who).ok_or(Refused::UnknownPlayer)?;
        if p.dead_since.is_some() || !self.fight.unit(p.unit).alive() {
            return Err(Refused::Dead);
        }
        let at = m.handle(p.feet);
        let d = interaction_distance(p.feet, at);
        if d > super::LOOT_RANGE_M || !d.is_finite() {
            return Err(Refused::TooFar);
        }
        if self.mechanism_open(&m.id) {
            return Err(Refused::NotReady);
        }
        if matches!(&m.action, Action::Raise(l) if l.side(p.feet) <= 0.)
            || self.mechanisms.closed.blocks(eye(p.feet), eye(at))
            || !self.mechanisms.space.sees(p.feet, at)
        {
            return Err(Refused::CantSee);
        }
        Ok(d)
    }

    pub fn near_mechanism(&self, who: PlayerId) -> Option<&str> {
        self.mechanisms
            .by_id
            .values()
            .filter_map(|m| Some((self.reach_fixture(who, m).ok()?, m.id.as_str())))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    pub fn mechanism_hint(&self, who: PlayerId) -> Option<&'static str> {
        let m = &self.mechanisms.by_id[self.near_mechanism(who)?];
        Some(match &m.action {
            Action::Raise(_) => "Pull lever",
            Action::Unlock(_, key) if carried_key(&self.players[&who].inventory, key).is_none() => {
                Refused::NeedsKey.message()
            }
            Action::Unlock(..) => "Unlock door",
            Action::Cache { label, .. } => label,
        })
    }

    pub(super) fn interact(&mut self, who: PlayerId, id: &str) {
        if self.mirror {
            return;
        }
        let Some(m) = self.mechanisms.by_id.get(id) else {
            return self.emit(Event::Refused {
                who,
                why: Refused::UnknownPlace,
            });
        };
        if let Err(why) = self.reach_fixture(who, m) {
            return self.emit(Event::Refused { who, why });
        }
        let p = self.players.get_mut(&who).expect("reachable player");
        if p.exchange.is_some() {
            return self.emit(Event::Refused {
                who,
                why: Refused::CantNow,
            });
        }
        let mut took = None;
        match &m.action {
            Action::Raise(_) => (),
            Action::Unlock(_, key) => {
                let Some(from) = carried_key(&p.inventory, key) else {
                    return self.emit(Event::Refused {
                        who,
                        why: Refused::NeedsKey,
                    });
                };
                if let Err(why) = p
                    .inventory
                    .apply(self.rules, ItemOp::Give { from, count: 1 })
                {
                    return self.emit(Event::ItemRefused { who, why });
                }
            }
            Action::Cache { reward, .. } => {
                if let Err(why) =
                    super::items::take_loot(self.rules, &mut p.inventory, *reward.clone(), 1)
                {
                    return self.emit(Event::ItemRefused { who, why });
                }
                took = Some(reward.name().to_owned());
            }
        }
        self.restore_fixtures(&[id.to_owned()]);
        if let Some(name) = took {
            self.emit(Event::CacheLooted { who, name });
        }
        self.quest_items(who);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        host::{OpenGround, Publisher},
        intent::Intent,
    };
    use solvane_rules::{inventory::Goods, save::WorldSave, Rules};
    use std::{path::PathBuf, sync::OnceLock};

    fn host() -> Host {
        static RULES: OnceLock<Rules> = OnceLock::new();
        let r = RULES.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        });
        Host::new(r, OpenGround, "Keep", vec![])
    }
    const BAR: &str = "keep/portcullis";
    fn barred() -> Mechanism {
        Mechanism::barred(BAR, [0.; 3], 0., 4., 3., [0., 0., 1.])
    }
    fn panel(x: f64, y: f64, z: f64) -> SolidBox {
        SolidBox {
            center: [x, y, z],
            half: [1., 1.5, 0.1],
            yaw_deg: 0.,
            pitch_deg: 0.,
        }
    }
    #[test]
    fn drifting_lights_stay_above_the_floor_and_out_of_solids() {
        let cover = BuiltCover::new(vec![panel(0., 1.5, 0.), panel(0., 1.5, 4.)], 0.);
        assert!(cover.air_at(Vec3::new(0., 1.5, 2.), 0.35));
        assert!(!cover.air_at(Vec3::new(0., 1.5, 4.), 0.35));
        assert!(!cover.air_at(Vec3::new(0., 0.2, 2.), 0.35));
        assert!(!cover.air_at(Vec3::new(100., 1.5, 2.), 0.35));
    }

    fn goods(id: &str) -> Thing {
        Thing::Goods(Goods {
            id: id.into(),
            name: id.into(),
            kind: "quest".into(),
            value: 0,
            weight: 0.,
        })
    }

    #[test]
    fn bars_admit_sight_but_reject_reach_and_open_only_from_inside() {
        let mut h = host();
        let a = [0., 0., -1.];
        let b = [0., 0., 2.];
        let outside = h.join("Ada", a, 0.);
        let inside = h.join("Bea", b, 180.);
        let p = h.players[&outside].unit;
        let q = h.players[&inside].unit;
        h.install_mechanism(barred()).unwrap();
        assert!(h.install_mechanism(barred()).is_err());
        let cover = BuiltCover::new(
            vec![panel(-3., 1.5, 0.), panel(3., 1.5, 0.), panel(0., 5., 0.)],
            0.,
        );
        h.install_built_cover(cover);
        assert!(h.fight.sees(p, q), "bars transmit sight");
        assert_ne!(
            h.routes.steer(p, a, b, b, false),
            b,
            "barrier blocks the straight walk"
        );
        assert_eq!(h.near_mechanism(outside), None);
        h.apply_intent(outside, Intent::Interact(BAR.into()));
        assert!(!h.mechanism_open(BAR));
        assert_eq!(h.mechanism_hint(inside), Some("Pull lever"));
        h.apply_intent(inside, Intent::Interact(BAR.into()));
        assert!(h.mechanism_open(BAR));
        assert_eq!(
            h.routes.steer(p, a, b, b, false),
            b,
            "overhead masonry must not block a return"
        );
        assert_eq!(h.near_mechanism(inside), None);
        h.put_player(outside, [0.; 3], 0.);
        h.apply_intent(inside, Intent::Interact(BAR.into()));
        assert!(h.mechanism_open(BAR), "never close on the second player");
    }

    #[test]
    fn reject_hidden_remote_and_wrong_floor_handles() {
        let mut h = host();
        let a = h.join("Ava", [0., 0., 10.], 0.);
        h.install_mechanism(barred()).unwrap();
        h.install_built_cover(BuiltCover::new(vec![panel(0., 1.5, 2.)], 0.));
        for feet in [[0., 0., 10.], [0., 3., 1.], [0., 0., 3.]] {
            h.put_player(a, feet, 0.);
            assert_eq!(h.mechanism_hint(a), None);
            h.apply_intent(a, Intent::Interact(BAR.into()));
            assert!(!h.mechanism_open(BAR));
        }
        h.put_player(a, [0., 0., 1.], 0.);
        h.fight.lay_dead(h.players[&a].unit);
        h.apply_intent(a, Intent::Interact(BAR.into()));
        assert!(!h.mechanism_open(BAR));
    }

    #[test]
    fn a_full_pack_leaves_a_world_cache_unclaimed() {
        let mut h = host();
        let a = h.join("Ada", [0.; 3], 0.);
        h.install_mechanism(Mechanism::chest("box", [1., 0., 0.], goods("prism")))
            .unwrap();
        let inv = &mut h.players.get_mut(&a).unwrap().inventory;
        for i in 0..=inv.cells().len() {
            if super::super::items::take_loot(h.rules, inv, goods(&format!("filler{i}")), 1)
                .is_err()
            {
                break;
            }
        }
        let from = carried_key(inv, "filler0").expect("a spare slot");
        h.apply_intent(a, Intent::Interact("box".into()));
        assert!(!h.mechanism_open("box"));
        h.apply_intent(a, Intent::Item(ItemOp::Destroy { from }));
        h.apply_intent(a, Intent::Interact("box".into()));
        assert!(h.mechanism_open("box"));
        assert!(carried_key(&h.players[&a].inventory, "prism").is_some());
    }

    #[test]
    fn fixture_changes_stay_authoritative() {
        let mut h = host();
        let me = h.join("Ava", [1., 0., 0.], 0.);
        let other = h.join("Bea", [-1., 0., 0.], 0.);
        let keyed = || Mechanism::keyed("vault", [0.; 3], 90., 3., 3., "brass");
        h.install_mechanism(keyed()).unwrap();
        let p = h.players[&me].unit;
        let q = h.players[&other].unit;
        assert!(!h.fight.sees(p, q), "solid door");
        h.apply_intent(me, Intent::Interact("vault".into()));
        assert!(!h.mechanism_open("vault"));
        h.install_mechanism(Mechanism::chest("box", [1., 0., 1.], goods("brass")))
            .unwrap();
        h.install_mechanism(Mechanism::reliquary("urn", [1., 0., 2.], goods("pearl")))
            .unwrap();
        h.apply_intent(other, Intent::Interact("box".into()));
        assert!(!h.mechanism_open("box"), "no loot through a door");
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut mirror =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, other).unwrap();
        mirror.install_mechanism(keyed()).unwrap();
        mirror.apply_intent(other, Intent::Interact("vault".into()));
        assert!(!mirror.mechanism_open("vault"));
        h.apply_intent(me, Intent::Interact("box".into()));
        h.apply_intent(me, Intent::Interact("box".into()));
        for who in [me, other, me] {
            h.apply_intent(who, Intent::Interact("vault".into()));
            h.apply_intent(who, Intent::Interact("urn".into()));
        }
        assert!(h.fight.sees(p, q));
        assert_eq!(h.opened_fixtures(), &["box", "vault", "urn"]);
        assert!(
            carried_key(&h.players[&me].inventory, "brass").is_none(),
            "key taken only once"
        );
        assert!(carried_key(&h.players[&me].inventory, "pearl").is_some());
        assert!(carried_key(&h.players[&other].inventory, "pearl").is_none());
        let tick = net.tick(&h, &[], 0.);
        mirror.apply_tick(&tick, other).unwrap();
        assert_eq!(h.opened_fixtures(), mirror.opened_fixtures());
        assert!(mirror.fight.sees(p, q));
        assert!(net.tick(&h, &[], 0.).opened_fixtures.is_empty());
        assert!(h.leave(other));
        let snap = net.snapshot(&h, 0.);
        let late =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, me).unwrap();
        assert_eq!(h.opened_fixtures(), late.opened_fixtures());
        let world = h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test");
        let mut resumed = host();
        resumed.restore_world(&WorldSave::from_json(&world.to_json(), "test").unwrap());
        resumed.install_mechanism(keyed()).unwrap();
        assert!(resumed.mechanism_open("vault"));
        assert!(!host().mechanism_open("vault"));
        let src = include_str!("host.rs");
        assert!(src.contains("Intent::Interact(id) => self.interact(who, &id)"));
        assert!(include_str!("main.rs").contains("Intent::Interact(id)"));
        for sibling in [
            src,
            include_str!("host_net.rs"),
            include_str!("host_save.rs"),
            include_str!("main.rs"),
            include_str!("doors.rs"),
        ] {
            assert!(
                !sibling.contains(".mechanisms."),
                "a sibling reached past the fixture API"
            );
        }
    }
}
