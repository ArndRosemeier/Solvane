//! The dungeonometer: used before a picture in the Grand Athenaeum, it opens
//! a doorway to what the picture shows: a dungeon down in the cellars, and
//! (nobody tells the player) any painting of the hall above. Where the
//! pictures hang is `solvane_areas::cellars`; the ways into the dungeons are
//! the Gate's (`crate::gate::Land::entrance`).
use super::*;
use crate::intent::Intent;
use solvane_areas::cellars::{Cellars, Gallery, Painting};
use solvane_rules::quests::{fixtures::DARK_COMPASS, Keepsake};

/// How far before the picture its doorway stands (metres off the wall): clear
/// of the bench under it, near enough that one steps into the picture.
const OFF_WALL_M: f32 = 1.45;

/// The last picture blows cold for a while when somebody sets the needles.
const LAST_PICTURE: &str = "athenaeum/last_picture";
const STIRS_S: f32 = 9.;

/// A Way-Spire while a Loom-Key is forged in it, before the spire's id; as
/// long as its look (`game/assets/fx/spire_voice.json`).
const SPIRE_SINGS: &str = "loom_key/spire/";
const SPIRE_SINGS_S: f32 = 14.;

/// One picture and where its doorway leads.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureGate {
    /// The dungeon's id, or the painting's.
    pub id: String,
    pub name: String,
    pub near: DoorEnd,
    pub far: DoorEnd,
}

/// Every picture's doorway, worked out while the world loads.
pub fn picture_gates(
    hall: &Cellars,
    gallery: &Gallery,
    paintings: &[Painting],
    land: &crate::gate::Land,
) -> Result<Vec<PictureGate>, String> {
    let stand = |spot| match land.stand(spot)? {
        crate::gate::Stand::At(end) => Ok(end),
        _ => Err("its exit is no fixed spot".to_string()),
    };
    let near = |before: [f32; 3]| {
        let at = hall.to_world(before);
        DoorEnd {
            at,
            yaw_deg: flat::yaw_to(at, hall.centre).rem_euclid(360.),
        }
    };
    let consulates = solvane_areas::embassies::stations(&land.continent);
    let consulate = |city: &str| {
        let s = consulates.iter().find(|s| !s.hub && s.city == city);
        s.map(beside_consulate)
            .ok_or_else(|| "no consulate".to_string())
    };
    let below = gallery.pictures.iter().map(|p| {
        let far = p
            .exit
            .as_ref()
            .map_or_else(|| land.entrance(&p.dungeon, None), stand);
        (&p.dungeon, &p.name, p.before(OFF_WALL_M), far)
    });
    let above = paintings.iter().map(|p| {
        let far = p.exit.as_ref().map_or_else(|| consulate(&p.id), stand);
        (&p.id, &p.title, p.before(OFF_WALL_M), far)
    });
    let (mut gates, mut lost) = (vec![], vec![]);
    for (id, name, before, far) in below.chain(above) {
        match far {
            Ok(far) => gates.push(PictureGate {
                id: id.clone(),
                name: name.clone(),
                near: near(before),
                far,
            }),
            Err(e) => lost.push(format!("the picture of {id}: {e}")),
        }
    }
    if lost.is_empty() {
        Ok(gates)
    } else {
        Err(lost.join("; "))
    }
}

/// On the forecourt of a city's consulate, clear of the lane to its gate,
/// looking the way that gate looks.
pub(crate) fn beside_consulate(s: &solvane_areas::embassies::Station) -> DoorEnd {
    const BEFORE_M: f32 = 8.;
    const ASIDE_M: f32 = 5.;
    let [x, y, z] = s.feet;
    let [sin, cos] = flat::toward(s.yaw);
    let at = [
        x + sin * BEFORE_M + cos * ASIDE_M,
        y,
        z + cos * BEFORE_M - sin * ASIDE_M,
    ];
    DoorEnd { at, yaw_deg: s.yaw }
}

/// The `to` of a doorway the dungeonometer opened.
fn way_into(id: &str) -> String {
    format!("picture:{id}")
}

impl Host {
    /// The pictures of the Athenaeum, and the brass compass under them that
    /// a new dungeonometer is set by.
    pub fn install_pictures(
        &mut self,
        gates: &[PictureGate],
        compass: [f32; 3],
    ) -> Result<(), String> {
        self.portals.pictures = gates.to_vec();
        self.install_mechanism(super::super::Mechanism::key_source(
            DARK_COMPASS,
            compass,
            "Set a needle by the Dark Compass",
            "The needle has swung to every way down",
        ))
    }

    /// Somebody's needles are set: everyone sees the last picture breathe.
    pub(in crate::host) fn stir_picture(&mut self) {
        self.begin(LAST_PICTURE, STIRS_S);
    }

    /// Seconds since the needles stirred the last picture, while it blows.
    pub fn picture_stirs(&self) -> Option<f32> {
        self.since_begun(LAST_PICTURE, STIRS_S)
    }

    /// The picture whose doorway `door` is.
    pub fn picture_of(&self, door: &Doorway) -> Option<&PictureGate> {
        let to = door.to.as_deref()?.strip_prefix("picture:")?;
        self.portals.pictures.iter().find(|p| p.id == to)
    }

    /// The picture `who` stands before, near enough for the dungeonometer.
    pub fn picture_before(&self, who: PlayerId) -> Option<&PictureGate> {
        let feet = self.players.get(&who)?.feet;
        let reach = self.rules.world.dungeonometer.reach_m;
        let far = |g: &PictureGate| flat::dist(feet, g.near.at);
        (self.portals.pictures.iter())
            .filter(|g| solvane_rules::fight::same_floor(feet, g.near.at) && far(g) <= reach)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Opens the way into the dungeon in the picture, or says why not.
    fn use_dungeonometer(&mut self, who: PlayerId) -> Result<(), String> {
        if self.is_mirror() {
            return Err("Only the host can open a doorway".into());
        }
        let p = self
            .players
            .get(&who)
            .ok_or(Refused::UnknownPlayer.message())?;
        if !p.inventory.has_dungeonometer() {
            return Err("You have no dungeonometer".into());
        }
        self.free_to_open(who)?;
        let Some(picture) = self.picture_before(who).cloned() else {
            return Err("The needle hangs still. Stand before a picture of a dungeon, under the Grand Athenaeum".into());
        };
        let to = way_into(&picture.id);
        if self.portals.live.iter().any(|d| d.to.as_ref() == Some(&to)) {
            return Err(format!("The way to {} is open already", picture.name));
        }
        // The needle holds one way open at a time.
        let mine = |d: &Doorway| {
            d.by == Some(who) && d.to.as_deref().is_some_and(|t| t.starts_with("picture:"))
        };
        let old: Vec<u32> = self
            .portals
            .live
            .iter()
            .filter(|d| mine(d))
            .map(|d| d.id)
            .collect();
        for id in old {
            self.shut_door(id);
        }
        let open_s = self.rules.world.dungeonometer.open_s;
        self.register_door(Doorway {
            id: 0,
            look: DoorLook::Ley,
            near: picture.near,
            far: picture.far,
            by: Some(who),
            to: Some(to),
            until: Some(self.time_s() + open_s),
            size: None,
        });
        Ok(())
    }

    /// Uses what has a slot of its own beside the bags.
    pub(in crate::host) fn use_kept(&mut self, who: PlayerId, what: &Intent) {
        match what {
            Intent::HomeStone => self.try_home_stone(who),
            _ => self.try_dungeonometer(who),
        }
    }

    fn try_dungeonometer(&mut self, who: PlayerId) {
        if let Err(why) = self.use_dungeonometer(who) {
            self.emit(Event::DungeonometerRefused { who, why });
        }
    }

    /// What a paid quest leaves its hero with for good.
    pub(in crate::host) fn give_keepsake(&mut self, who: PlayerId, keepsake: Keepsake) {
        if self
            .players
            .get_mut(&who)
            .is_some_and(|p| p.inventory.grant(keepsake))
        {
            self.emit(Event::KeepsakeGiven { who, keepsake });
            if keepsake == Keepsake::LoomKey {
                self.light_spire(who);
            }
        }
    }

    /// The four pieces become one: the Way-Spire nearest `who` sings, and
    /// everyone sees it.
    fn light_spire(&mut self, who: PlayerId) {
        let Some(feet) = self.players.get(&who).map(|p| p.feet) else {
            return;
        };
        let spires = self
            .portals
            .nodes
            .iter()
            .filter(|n| n.network == TravelNetwork::WaySpires);
        let far = |n: &&TravelNode| flat::dist(feet, n.at);
        let nearest = spires
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|n| n.id.clone());
        if let Some(id) = nearest {
            self.begin(&format!("{SPIRE_SINGS}{id}"), SPIRE_SINGS_S);
        }
    }

    /// The middle of the Way-Spire in which a Loom-Key is being forged.
    pub fn spire_sings(&self) -> Option<[f32; 2]> {
        let sings = |n: &&TravelNode| self.pyre_remaining(&format!("{SPIRE_SINGS}{}", n.id)) > 0.;
        let spires = self
            .portals
            .nodes
            .iter()
            .filter(|n| n.network == TravelNetwork::WaySpires);
        spires.clone().find(sings).map(|n| n.at)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Kit, OpenGround};
    use super::*;

    fn end(x: f32, z: f32, yaw_deg: f32) -> DoorEnd {
        DoorEnd {
            at: [x, 0., z],
            yaw_deg,
        }
    }

    fn gallery() -> (Host, PlayerId) {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
        let gate = |id: &str, near: DoorEnd, far: DoorEnd| PictureGate {
            id: id.into(),
            name: id.into(),
            near,
            far,
        };
        let gates = [
            gate("barrow_hill", end(0., 10., 180.), end(900., 0., 90.)),
            gate("the_mill_race", end(12., 10., 180.), end(0., 900., 0.)),
        ];
        h.install_pictures(&gates, [0., 0., 0.]).unwrap();
        let me = h
            .join_as("Ava", Kit::new("ranger", "elf", 3), [0., 0., 6.], 0.)
            .unwrap();
        h.take_events();
        (h, me)
    }

    fn refusal(h: &mut Host, me: PlayerId) -> Option<String> {
        h.apply_intent(me, Intent::Dungeonometer);
        h.take_events().into_iter().find_map(|e| match e.event {
            Event::DungeonometerRefused { why, .. } => Some(why),
            _ => None,
        })
    }

    #[test]
    fn the_dungeonometer_opens_the_picture_one_stands_before_and_one_way_at_a_time() {
        let (mut h, me) = gallery();
        assert!(refusal(&mut h, me).unwrap().contains("no dungeonometer"));
        h.give_keepsake(me, Keepsake::Dungeonometer);
        assert_eq!(refusal(&mut h, me), None);
        let door = h.doorways()[0].clone();
        assert_eq!((door.near.at, door.far.at), ([0., 0., 10.], [900., 0., 0.]));
        assert_eq!(h.picture_of(&door).unwrap().id, "barrow_hill");
        assert!(refusal(&mut h, me).unwrap().contains("open already"));
        // Along the wall to the next picture: the first way closes.
        h.put_player(me, [12., 0., 7.], 0.);
        assert_eq!(refusal(&mut h, me), None);
        assert_eq!(h.doorways().len(), 1);
        assert_eq!(h.picture_of(&h.doorways()[0]).unwrap().id, "the_mill_race");
        // It closes by itself.
        let late = h.time_s() + h.rules().world.dungeonometer.open_s + 1.;
        h.portal_tick(late);
        assert!(h.doorways().is_empty());
    }

    #[test]
    fn forging_the_loom_key_makes_the_nearest_spire_sing_for_a_while() {
        let (mut h, me) = gallery();
        let spire = |id: &str, x: f32, network| TravelNode {
            id: id.into(),
            name: id.into(),
            network,
            at: [x, 0.],
            door: [x, 0., 18.],
            door_yaw: 180.,
            broken: false,
        };
        h.set_travel_nodes(vec![
            spire("far", 900., TravelNetwork::WaySpires),
            spire("near", 60., TravelNetwork::WaySpires),
            spire("circle", 20., TravelNetwork::StarCircles),
        ])
        .unwrap();
        h.give_keepsake(me, Keepsake::Dungeonometer);
        assert_eq!(h.spire_sings(), None);
        h.give_keepsake(me, Keepsake::LoomKey);
        assert_eq!(h.spire_sings(), Some([60., 0.]));
        assert!(h.player(me).unwrap().inventory.has_loom_key());
        for _ in 0..(SPIRE_SINGS_S * crate::host::TICK_HZ) as u32 + 1 {
            h.tick();
        }
        assert_eq!(h.spire_sings(), None);
    }

    #[test]
    fn setting_the_needles_stirs_the_last_picture_for_everyone_and_only_with_the_quest() {
        use crate::host::Mechanism;
        use solvane_rules::quests::fixtures::DARK_COMPASS;
        const BY_IT: [f32; 3] = [4., 0., 4.];
        let rules = solvane_rules::test_rules();
        let quests = solvane_base::repo::data().join("world/veridia/quests.json");
        let book = solvane_rules::quests::QuestBook::load(quests, rules).unwrap();
        let mut h = Host::new(rules, OpenGround, "Downs", vec![]);
        let book = std::sync::Arc::new(book);
        h.set_quests(book.clone());
        h.install_mechanism(Mechanism::key_source(
            DARK_COMPASS,
            BY_IT,
            "Set the needles",
            "Set",
        ))
        .unwrap();
        let me = h.join("Ava", BY_IT, 0.);
        h.quest_places_reached();
        assert_eq!(
            h.picture_stirs(),
            None,
            "a look at the compass is not enough"
        );
        let quest = "a_needle_for_the_dark";
        let step = &book.quest(quest).unwrap().steps[0];
        let needles = solvane_rules::inventory::Thing::Goods(step.quest_thing().unwrap());
        h.demo_quest(me, quest, vec![(needles, step.count)]);
        h.apply_intent(me, Intent::Interact(DARK_COMPASS.into()));
        h.quest_places_reached();
        assert_eq!(h.picture_stirs(), Some(0.));
        h.tick += (STIRS_S * crate::host::TICK_HZ) as u64 + 1;
        h.quest_places_reached();
        assert_eq!(h.picture_stirs(), None, "once for each set of needles");
    }

    #[test]
    fn away_from_the_pictures_or_on_another_floor_the_needle_hangs_still() {
        let (mut h, me) = gallery();
        h.give_keepsake(me, Keepsake::Dungeonometer);
        for at in [[0., 0., -30.], [0., 6.2, 9.]] {
            h.put_player(me, at, 0.);
            assert!(
                refusal(&mut h, me).unwrap().contains("hangs still"),
                "{at:?}"
            );
        }
        assert!(h.doorways().is_empty());
    }
}
