//! The dungeonometer: while one of a party carries it, the pictures in the
//! Grand Athenaeum wake for whoever comes near, and who walks up to the
//! canvas walks into the picture: into a dungeon down in the cellars, and
//! (nobody tells the player) into any painting of the hall above. One way.
//! Where the pictures hang is `solvane_areas::cellars`; the ways into the
//! dungeons are the Gate's (`crate::gate::Land::entrance`). How it looks:
//! `portals/step_in.rs`.
use super::*;
use engine::flat::{self, Turn};
use solvane_areas::cellars::{Cellars, Gallery, Painting};
use solvane_rules::quests::{fixtures::DARK_COMPASS, Keepsake};
use crate::intent::Intent;

/// The spot before a picture from which it is measured (metres off the wall).
const OFF_WALL_M: f32 = 1.45;
/// How far aside of a canvas's middle one still walks into it.
const ASIDE_M: f32 = 2.9;
/// A canvas's middle: metres over the floor, and off the wall it hangs on.
const CANVAS_UP_M: f32 = 2.88;
const CANVAS_OFF_M: f32 = 0.18;

/// The last picture blows cold for a while when somebody sets the needles.
const LAST_PICTURE: &str = "athenaeum/last_picture";
const STIRS_S: f32 = 9.;

/// A Way-Spire while a Loom-Key is forged in it, before the spire's id; as
/// long as its look (`game/assets/fx/spire_voice.json`).
const SPIRE_SINGS: &str = "loom_key/spire/";
const SPIRE_SINGS_S: f32 = 14.;

/// One picture, the floor before it (looking out of the picture) and the
/// place one comes out at.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureGate {
    /// The dungeon's id, or the painting's.
    pub id: String,
    /// Its files under `assets/props/athenaeum`.
    pub art: String,
    pub name: String,
    pub near: DoorEnd,
    pub far: DoorEnd,
}

impl PictureGate {
    /// The middle of the canvas.
    pub fn canvas(&self) -> [f32; 3] {
        let [x, y, z] = self.near.at;
        let [sin, cos] = flat::toward(self.near.yaw_deg);
        let back = OFF_WALL_M - CANVAS_OFF_M;
        [x - sin * back, y + CANVAS_UP_M, z - cos * back]
    }

    /// Metres aside of the canvas's middle and off its wall.
    fn before(&self, feet: [f32; 3]) -> [f32; 2] {
        let [dx, _, dz] = std::array::from_fn(|i| feet[i] - self.near.at[i]);
        let [aside, out] = Turn::deg(self.near.yaw_deg).to_own([dx, dz]);
        [aside, out + OFF_WALL_M]
    }
}

/// Every picture and its far side, worked out while the world loads.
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
        DoorEnd { at, yaw_deg: flat::yaw_to(at, hall.centre).rem_euclid(360.) }
    };
    let consulates = solvane_areas::embassies::stations(&land.continent);
    let consulate = |city: &str| {
        let s = consulates.iter().find(|s| !s.hub && s.city == city);
        s.map(beside_consulate).ok_or_else(|| "no consulate".to_string())
    };
    let below = gallery.pictures.iter().map(|p| {
        let far = p.exit.as_ref().map_or_else(|| land.entrance(&p.dungeon, None), stand);
        (&p.dungeon, format!("cellars/{}", p.dungeon), &p.name, p.before(OFF_WALL_M), far)
    });
    let above = paintings.iter().map(|p| {
        let far = p.exit.as_ref().map_or_else(|| consulate(&p.id), stand);
        (&p.id, p.id.clone(), &p.title, p.before(OFF_WALL_M), far)
    });
    let (mut gates, mut lost) = (vec![], vec![]);
    for (id, art, name, before, far) in below.chain(above) {
        match far {
            Ok(far) => gates.push(PictureGate { id: id.clone(), art, name: name.clone(), near: near(before), far }),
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
    let at = [x + sin * BEFORE_M + cos * ASIDE_M, y, z + cos * BEFORE_M - sin * ASIDE_M];
    DoorEnd { at, yaw_deg: s.yaw }
}

impl Host {
    /// The pictures of the Athenaeum, and the brass compass under them that
    /// a new dungeonometer is set by.
    pub fn install_pictures(&mut self, gates: &[PictureGate], compass: [f32; 3]) -> Result<(), String> {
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

    pub fn picture(&self, id: &str) -> Option<&PictureGate> {
        self.portals.pictures.iter().find(|g| g.id == id)
    }

    /// A keepsake without its quest, for a scripted check.
    pub fn grant_for_demo(&mut self, who: PlayerId, keepsake: Keepsake) {
        self.give_keepsake(who, keepsake);
    }

    /// The picture nearest `who` on their floor, no farther than `reach_m`.
    pub fn picture_near(&self, who: PlayerId, reach_m: f32) -> Option<&PictureGate> {
        let feet = self.players.get(&who)?.feet;
        let far = |g: &PictureGate| flat::dist(feet, g.near.at);
        (self.portals.pictures.iter())
            .filter(|g| solvane_rules::fight::same_floor(feet, g.near.at) && far(g) <= reach_m)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Whether the pictures wake: somebody of the party carries a needle, so
    /// a friend can follow whoever has gone in.
    pub fn pictures_wake(&self) -> bool {
        self.players.values().any(|p| p.inventory.has_dungeonometer())
    }

    /// The picture `who` is walking into with `velocity`: right before the
    /// canvas and straight at it. Who passes along the wall, or stops to
    /// look, is not.
    pub fn picture_ahead(&self, who: PlayerId, velocity: [f32; 3]) -> Option<&PictureGate> {
        /// Slower than any walk (m/s).
        const WALKS: f32 = 0.7;
        let feet = self.players.get(&who)?.feet;
        let gate = self.picture_near(who, ASIDE_M + OFF_WALL_M)?;
        let [aside, off] = gate.before(feet);
        let [along, out] = Turn::deg(gate.near.yaw_deg).to_own([velocity[0], velocity[2]]);
        let straight = -out > WALKS && -out > along.abs();
        let at_it = aside.abs() <= ASIDE_M && off <= self.rules.world.dungeonometer.step_m;
        (self.pictures_wake() && straight && at_it).then_some(gate)
    }

    /// Why `who` cannot go into a picture just now.
    pub fn picture_bars(&self, who: PlayerId) -> Result<(), String> {
        if !self.pictures_wake() {
            return Err("It is paint. Nobody here carries a dungeonometer".into());
        }
        self.free_to_open(who)
    }

    /// Takes `who` and their companions through the canvas they stand at.
    fn step_into_picture(&mut self, who: PlayerId, id: &str) -> Result<(), String> {
        /// A guest's last report may be a stride old.
        const STRIDE_M: f32 = 1.;
        if self.is_mirror() {
            return Err("Only the host can take you into a picture".into());
        }
        self.picture_bars(who)?;
        let step_m = self.rules.world.dungeonometer.step_m;
        let at_it = |g: &&PictureGate| {
            let feet = self.players[&who].feet;
            let [aside, off] = g.before(feet);
            solvane_rules::fight::same_floor(feet, g.near.at)
                && aside.abs() <= ASIDE_M + STRIDE_M
                && off <= step_m + STRIDE_M
        };
        let gate = self.picture(id).filter(at_it);
        let gate = gate.ok_or("You are too far from the picture")?.clone();
        let party = self.party_near(who, gate.near.at);
        self.send_party(party, gate.far.at, gate.far.yaw_deg);
        Ok(())
    }

    /// A guest's report from before the picture took them must not bring
    /// them back into the hall.
    pub(super) fn jumps_out_of_picture(&self, from: [f32; 3], to: [f32; 3]) -> bool {
        const ROOM_M: f32 = 8.;
        let near = |a, b| crate::host::interaction_distance(a, b) <= ROOM_M;
        self.portals.pictures.iter().any(|g| near(from, g.far.at) && near(to, g.near.at))
    }

    /// Carries out what a thing kept beside the bags is for.
    pub(in crate::host) fn use_kept(&mut self, who: PlayerId, what: &Intent) {
        match what {
            Intent::HomeStone => self.try_home_stone(who),
            Intent::StepIntoPicture(id) => {
                if let Err(why) = self.step_into_picture(who, id) {
                    self.emit(Event::PictureRefused { who, why });
                }
            }
            _ => {}
        }
    }

    /// What a paid quest leaves its hero with for good.
    pub(in crate::host) fn give_keepsake(&mut self, who: PlayerId, keepsake: Keepsake) {
        if self.players.get_mut(&who).is_some_and(|p| p.inventory.grant(keepsake)) {
            self.emit(Event::KeepsakeGiven { who, keepsake });
            if keepsake == Keepsake::LoomKey {
                self.light_spire(who);
            }
        }
    }

    /// The four pieces become one: the Way-Spire nearest `who` sings, and
    /// everyone sees it.
    fn light_spire(&mut self, who: PlayerId) {
        let Some(feet) = self.players.get(&who).map(|p| p.feet) else { return };
        let spires = self.portals.nodes.iter().filter(|n| n.network == TravelNetwork::WaySpires);
        let far = |n: &&TravelNode| flat::dist(feet, n.at);
        let nearest = spires.min_by(|a, b| far(a).total_cmp(&far(b))).map(|n| n.id.clone());
        if let Some(id) = nearest {
            self.begin(&format!("{SPIRE_SINGS}{id}"), SPIRE_SINGS_S);
        }
    }

    /// The middle of the Way-Spire in which a Loom-Key is being forged.
    pub fn spire_sings(&self) -> Option<[f32; 2]> {
        let sings = |n: &&TravelNode| self.pyre_remaining(&format!("{SPIRE_SINGS}{}", n.id)) > 0.;
        let spires = self.portals.nodes.iter().filter(|n| n.network == TravelNetwork::WaySpires);
        spires.clone().find(sings).map(|n| n.at)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Kit, OpenGround};
    use super::*;

    fn end(x: f32, z: f32, yaw_deg: f32) -> DoorEnd {
        DoorEnd { at: [x, 0., z], yaw_deg }
    }

    fn gallery() -> (Host, PlayerId) {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
        let gate = |id: &str, near: DoorEnd, far: DoorEnd| PictureGate {
            id: id.into(),
            art: id.into(),
            name: id.into(),
            near,
            far,
        };
        let gates = [
            gate("barrow_hill", end(0., 10., 180.), end(900., 0., 90.)),
            gate("the_mill_race", end(12., 10., 180.), end(0., 900., 0.)),
        ];
        h.install_pictures(&gates, [0., 0., 0.]).unwrap();
        let me = h.join_as("Ava", Kit::new("ranger", "elf", 3), [0., 0., 6.], 0.).unwrap();
        h.take_events();
        (h, me)
    }

    /// Into the picture `id`: where one is then, or why not.
    fn step(h: &mut Host, me: PlayerId, id: &str) -> Result<[f32; 3], String> {
        h.apply_intent(me, Intent::StepIntoPicture(id.into()));
        let events = h.take_events();
        let put = events.iter().find_map(|e| match &e.event {
            Event::PictureRefused { why, .. } => Some(Err(why.clone())),
            Event::PutAt { to, .. } => Some(Ok(*to)),
            _ => None,
        });
        put.expect("an answer")
    }

    const IN: [f32; 3] = [0., 0., 4.];

    #[test]
    fn who_walks_up_to_a_picture_goes_in_and_who_passes_or_stops_does_not() {
        let (mut h, me) = gallery();
        let ahead = |h: &Host, velocity| h.picture_ahead(me, velocity).map(|g| g.id.clone());
        h.put_player(me, [0.5, 0., 10.4], 0.);
        assert_eq!(ahead(&h, IN), None, "only paint without a needle");
        h.give_keepsake(me, Keepsake::Dungeonometer);
        assert_eq!(ahead(&h, IN).as_deref(), Some("barrow_hill"));
        for (way, velocity) in [("stands", [0.; 3]), ("passes", [4., 0., 1.]), ("leaves", [0., 0., -4.])] {
            assert_eq!(ahead(&h, velocity), None, "{way}");
        }
        for (spot, at) in [("a look from 3 m", [0., 0., 8.4]), ("beside it", [3.4, 0., 10.4]), ("a floor up", [0., 6.2, 10.4])] {
            h.put_player(me, at, 0.);
            assert_eq!(ahead(&h, IN), None, "{spot}");
        }
    }

    #[test]
    fn a_picture_takes_the_party_in_one_way_and_a_friend_can_follow() {
        let (mut h, me) = gallery();
        let friend = h.join_as("Bo", Kit::new("ranger", "elf", 3), [0., 0., 10.4], 0.).unwrap();
        h.put_player(me, [0., 0., 10.4], 0.);
        assert!(step(&mut h, me, "barrow_hill").unwrap_err().contains("dungeonometer"));
        h.give_keepsake(me, Keepsake::Dungeonometer);
        assert!(step(&mut h, me, "the_mill_race").unwrap_err().contains("too far"));
        assert_eq!(step(&mut h, me, "barrow_hill"), Ok([900., 0., 0.]));
        assert_eq!(h.player(me).unwrap().feet, [900., 0., 0.]);
        assert!(h.doorways().is_empty(), "no way back");
        assert!(h.jumps_out_of_picture([900., 0., 0.], [0., 0., 10.4]), "a late report");
        assert_eq!(step(&mut h, friend, "barrow_hill"), Ok([900., 0., 0.]));
    }

    #[test]
    fn forging_the_loom_key_makes_the_nearest_spire_sing_for_a_while() {
        let (mut h, me) = gallery();
        let spire = |id: &str, x: f32, network| TravelNode {
            id: id.into(), name: id.into(), network, at: [x, 0.],
            door: [x, 0., 18.], door_yaw: 180., broken: false,
        };
        h.set_travel_nodes(vec![
            spire("far", 900., TravelNetwork::WaySpires),
            spire("near", 60., TravelNetwork::WaySpires),
            spire("circle", 20., TravelNetwork::StarCircles),
        ]).unwrap();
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
        h.install_mechanism(Mechanism::key_source(DARK_COMPASS, BY_IT, "Set the needles", "Set")).unwrap();
        let me = h.join("Ava", BY_IT, 0.);
        h.quest_places_reached();
        assert_eq!(h.picture_stirs(), None, "a look at the compass is not enough");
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
}
