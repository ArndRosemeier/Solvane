//! A gatehouse owns its opening, the host owns the crossing. A normal motion
//! report supplies a short step through the sill, never a choice of exit.

use crate::host::perception::Quarry;
use super::{upward, DoorEnd, DoorLook, Doorway, Event, Host, PlayerId, Refused};
use crate::embassies::{watch_faction, Station, HUB};
use crate::host::{interaction_distance, Motion, Stance};
use crate::townsfolk::FolkSpec;
use engine::glam::{Mat4, Quat, Vec3};
use engine::portal::{segment_crosses_opening, PortalPlane};
use solvane_base::flat::{self, Turn};
use solvane_rules::society::Guards;
use std::collections::BTreeMap;
use engine::walk_surface::standing;

const EXIT_M: f32 = 2.;
const MAX_STEP_M: f32 = 3.;

impl DoorEnd {
    fn from_station(station: &Station) -> Self {
        Self {
            at: station.feet,
            yaw_deg: station.yaw,
        }
    }

    fn landing(self) -> [f32; 3] {
        let [x, y, z] = self.at;
        let [sin, cos] = flat::toward(self.yaw_deg);
        [x + sin * EXIT_M, y, z + cos * EXIT_M]
    }

    // Give a walker time to read before the last stride. Stay quiet at the
    // writing desks, behind the wall, and while walking away after a crossing.
    fn approaching(self, feet: [f32; 3], yaw: f32, width: f32) -> bool {
        let [dx, dy, dz] = (Vec3::from_array(feet) - Vec3::from_array(self.at)).to_array();
        if dy.abs() > 0.6 || dx * dx + dz * dz > 10. * 10. {
            return false;
        }
        let [across, ahead] = Turn::deg(self.yaw_deg).to_own([dx, dz]);
        ahead >= 0. && across.abs() <= width && (yaw - self.yaw_deg).to_radians().cos() < -0.5
    }

    fn crossed(self, from: [f32; 3], to: [f32; 3], width: f32) -> bool {
        if interaction_distance(from, self.at) > MAX_STEP_M
            || interaction_distance(to, self.at) > MAX_STEP_M
            || (from[1] - self.at[1]).abs() > 0.6
            || (to[1] - self.at[1]).abs() > 0.6
        {
            return false;
        }
        let frame = Mat4::from_translation(Vec3::from_array(self.at))
            * Mat4::from_rotation_y(self.yaw_deg.to_radians());
        let plane = PortalPlane::from_transform(frame, width * 0.5, 0.6);
        let mut next = Vec3::from_array(to);
        // Guest reports are rounded to centimetres. Count an exact hit on
        // the plane now or neither adjacent step would cross it.
        if plane.signed_distance(next) == 0. {
            next -= plane.normal * 0.01;
        }
        segment_crosses_opening(Vec3::from_array(from), next, plane)
    }
}

impl Doorway {
    /// Identify the direction of an Engine crossing from its two endpoint
    /// reports. Room for a stride and for guest quantisation at each sill.
    pub fn spell_step(&self, from: [f32; 3], to: [f32; 3]) -> Option<bool> {
        if !matches!(self.look, DoorLook::Ley | DoorLook::Grove) {
            return None;
        }
        self.directions()
            .into_iter()
            .enumerate()
            .find_map(|(i, (a, b))| {
                (interaction_distance(from, a.at) < 5.
                    && interaction_distance(to, b.at) < 5.
                    && interaction_distance(from, a.at) < interaction_distance(from, b.at)
                    && interaction_distance(to, b.at) < interaction_distance(to, a.at))
                .then_some(i == 1)
            })
    }

    /// How the near and the far end stand: +Y up out of the sill, +Z out of
    /// the front.
    pub fn stands(&self) -> [Quat; 2] {
        [(self.near_up.into(), self.near), (Vec3::Y, self.far)].map(|(up, end)| standing(up, end.yaw_deg))
    }

    fn directions(&self) -> [(DoorEnd, DoorEnd); 2] {
        [(self.near, self.far), (self.far, self.near)]
    }
}

impl Host {
    /// Install matching stations as one permanent door per city, in stable
    /// order. A draft can have no stations. A partial pair is an error.
    pub fn install_embassies(
        &mut self,
        stations: &[Station],
        size: [f32; 2],
    ) -> Result<(), String> {
        if self.is_mirror()
            || self.embassy_doors().next().is_some()
            || !size.iter().all(|v| v.is_finite() && *v > 0.)
        {
            return Err("Invalid embassy gate installation".into());
        }
        let mut pairs = BTreeMap::new();
        for station in stations {
            let pair = pairs.entry(station.city).or_insert([None, None]);
            if !station.yaw.is_finite()
                || !station.feet.iter().all(|v| v.is_finite())
                || pair[usize::from(!station.hub)]
                    .replace(DoorEnd::from_station(station))
                    .is_some()
            {
                return Err(format!("Invalid or duplicate gate for {}", station.city));
            }
        }
        for (city, pair) in &pairs {
            let [Some(a), Some(b)] = pair else {
                return Err(format!("Unpaired gate for {city}"));
            };
            if flat::dist(a.at, b.at) <= super::super::TELEPORT_M {
                return Err(format!("Overlapping gatehouses for {city}"));
            }
        }
        for (city, [near, far]) in pairs {
            self.register_door(Doorway {
                id: 0,
                near_up: upward(),
                look: DoorLook::Embassy,
                near: near.unwrap(),
                far: far.unwrap(),
                by: None,
                to: Some(city.to_owned()),
                until: None,
                size: Some(size),
            });
        }
        Ok(())
    }

    fn embassy_doors(&self) -> impl Iterator<Item = &Doorway> {
        self.doorways()
            .iter()
            .filter(|d| d.look == DoorLook::Embassy)
    }

    /// Advice for the current traveller, never a travel check. This describes
    /// the town watch only. Other dangers on the road can change at any time.
    pub fn embassy_hint(&self, who: PlayerId, folk: &FolkSpec) -> Option<String> {
        let p = self.player(who)?;
        if p.dead_since.is_some() || self.fight.unit(p.unit).engaged() {
            return None;
        }
        let town = self.embassy_doors().find_map(|door| {
            let width = door.size?[0];
            if door.near.approaching(p.feet, p.yaw_deg, width) {
                door.to.as_deref()
            } else if door.far.approaching(p.feet, p.yaw_deg, width) {
                Some(HUB)
            } else {
                None
            }
        })?;
        let place = self
            .world_map
            .as_ref()?
            .places
            .iter()
            .find(|p| p.id == town)?;
        let guards = watch_faction(self.rules, folk, town)
            .map(|f| self.rules.tier_of(self.standing_of(who, f)).guards);
        let warning = match guards {
            Some(Guards::Attack) => " · Guards attack on sight",
            Some(Guards::Warn) => " · Guards warn, then attack",
            _ => "",
        };
        Some(format!(
            "{}{warning} · Same gate back · Bind unchanged",
            place.name
        ))
    }

    /// The host sends the ordinary PutAt for both local and remote walkers.
    /// On that order only, face the road and turn the camera with the player.
    pub fn embassy_facing(&self, to: [f32; 3]) -> Option<f32> {
        let (door, returning) = self.embassy_arrival(to)?;
        Some(if returning { door.near } else { door.far }.yaw_deg)
    }

    pub fn embassy_arrival(&self, to: [f32; 3]) -> Option<(&Doorway, bool)> {
        self.embassy_doors().find_map(|d| {
            [d.far, d.near].into_iter().enumerate().find_map(|(i, e)| {
                (interaction_distance(e.landing(), to) < 0.02).then_some((d, i == 1))
            })
        })
    }

    /// Old reports in flight must not undo the host's PutAt. Nor can a
    /// client jump straight to a gate instead of passing the sill. Existing
    /// Engine-travelled doors may still open and be used inside a gatehouse.
    fn jumps_gate(&self, from: [f32; 3], to: [f32; 3]) -> bool {
        const ROOM_M: f32 = 8.;
        self.embassy_doors().any(|d| {
            [d.near, d.far].iter().any(|end| {
                interaction_distance(to, end.at) <= ROOM_M
                    || interaction_distance(from, end.at) <= ROOM_M
            })
        }) && !self
            .doorways()
            .iter()
            .filter(|d| d.look != DoorLook::Embassy)
            .any(|d| {
                d.directions().iter().any(|(a, b)| {
                    interaction_distance(from, a.at) < ROOM_M
                        && interaction_distance(to, b.at) < ROOM_M
                })
            })
    }

    /// True if the step was replaced by a host order or was already stale.
    pub(in crate::host) fn embassy_step(&mut self, who: PlayerId, motion: &Motion) -> bool {
        let Some(p) = self.player(who) else {
            return false;
        };
        let from = p.feet;
        let distance = flat::dist(from, motion.feet);
        if distance > super::super::TELEPORT_M {
            return self.jumps_gate(from, motion.feet) || self.jumps_out_of_picture(from, motion.feet);
        }
        if distance == 0. || distance > MAX_STEP_M || self.is_companion(who) {
            return false;
        }
        let crossing = self.embassy_doors().find_map(|door| {
            let width = door.size?[0];
            door.directions()
                .into_iter()
                .find(|(a, _)| a.crossed(from, motion.feet, width))
        });
        let Some((source, dest)) = crossing else {
            return false;
        };
        let party = self.party_near(who, source.at);
        let check = self.check_embassy(source, dest, &party, motion);
        if let Err(why) = check {
            self.emit(Event::Refused { who, why });
            return false;
        }
        self.send_party(party, dest.landing(), dest.yaw_deg);
        true
    }

    /// `who` and, for the host's own player, the companions near `at`.
    pub(in crate::host) fn party_near(&self, who: PlayerId, at: [f32; 3]) -> Vec<PlayerId> {
        let mut party = vec![who];
        if who == PlayerId(0) {
            party.extend(self.companions.iter().copied().filter(|id| {
                self.player(*id).is_some_and(|p| {
                    p.dead_since.is_none() && interaction_distance(p.feet, at) <= 12.
                })
            }));
        }
        party
    }

    /// Puts them down at `to` under a covered flight, protected until each
    /// has landed.
    pub(in crate::host) fn send_party(&mut self, party: Vec<PlayerId>, to: [f32; 3], yaw_deg: f32) {
        let until = self.time_s() + 1.;
        for id in party {
            self.put_player(id, to, yaw_deg);
            self.fight.set_journey(self.players[&id].unit, Some(to));
            self.portals.returning.insert(id, until);
            self.follow_pets(Some(id));
            self.emit(Event::PutAt { who: id, to });
            self.update_site(id);
        }
    }

    fn check_embassy(
        &self,
        source: DoorEnd,
        dest: DoorEnd,
        party: &[PlayerId],
        m: &Motion,
    ) -> Result<(), Refused> {
        if !m.grounded || m.swimming || m.climb.holding() {
            return Err(Refused::InTheAir);
        }
        if !self.fixture_clear(self.players[&party[0]].feet, source.at) {
            return Err(Refused::CantSee);
        }
        for &who in party {
            let p = &self.players[&who];
            if p.dead_since.is_some() || !self.fight.unit(p.unit).alive() {
                return Err(Refused::Dead);
            }
            if self.portals.returning.contains_key(&who) {
                return Err(Refused::NotReady);
            }
            let busy = |id| {
                let unit = self.fight.unit(id);
                unit.engaged() || unit.casting()
            };
            if busy(p.unit) || self.fight.pets_of(p.unit).any(busy) {
                return Err(Refused::EmbassyBusy);
            }
            // Sites are outside watch and camp ranges. Also account for
            // live patrols and mobs drawn there by another player.
            if self.awake_mobs().iter().any(|id| {
                let mob = &self.mobs[id];
                let d = interaction_distance(dest.landing(), mob.feet);
                d.is_finite()
                    && self.fight.unit(*id).alive()
                    && matches!(self.stance(*id, who), Stance::Hostile | Stance::Wary)
                    // Safety counts any player: with a light and no stealth.
                    && d <= self.notice_radius(mob, &Quarry { level: p.kit.level, lit: true, sneaking: 0.0, stealth: 0.0, sight: 1.0 })
            }) {
                return Err(Refused::EmbassyUnsafe);
            }
        }
        Ok(())
    }
}
