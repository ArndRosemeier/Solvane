//! War fronts in the running world (`solvane_areas::fronts`): where the line
//! stands now, the soldiers who stand to it, and who fights for whom.
//!
//! Each side is an ordinary sleepy camp whose first mobs keep a lane
//! ([`FrontPost`]). [`Host::front_tick`] moves the line, and with it their
//! homes: the feud between their factions does the fighting, and a soldier
//! who fell comes back at the gate with the next wave and marches up again.
//!
//! Each side has its own idea of whom it takes ([`Side::takes`], by the
//! player's standing). It lets those walk through, and comes to their aid once
//! they strike the other side, which then hunts them until `sworn_s` have
//! passed without a blow, on every stretch of the war. Everybody else it meets as its faction does
//! anywhere, and a blow for it wins them nothing here.
//!
//! [`Side::takes`]: solvane_areas::fronts::Side::takes

use super::{Event, Host, Mob, PlayerId};
use crate::encounters::Camp;
use solvane_areas::fronts::{Front, Lane, Work, WorkKind};
use solvane_base::flat;
use solvane_rules::society::Guards;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::UnitId;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Which front and side a camp fights for, and its soldiers' lanes: mob `i`
/// keeps lane `i`; those after the lanes keep the camp. A work out in the
/// country has them only where two bands clash.
#[derive(Clone, Debug, PartialEq)]
pub struct FrontPost {
    pub front: usize,
    pub side: usize,
    pub lanes: Vec<Lane>,
    /// Whether the last of them is the side's champion.
    pub leads: bool,
    /// How long a fallen soldier is away at the least (s).
    pub wave_s: f32,
}

/// Heights are taken at this many points of a lane.
const SAMPLES: usize = 33;

/// The soldiers dress their ranks again once the line has moved this far (m).
const DRESS_M: f32 = 2.0;

/// A soldier this near its place (m) walks there; one farther off runs.
const WALK_WITHIN_M: f32 = 5.0;
const WALK_MPS: f32 = 1.6;

/// Every blow would renew the oath; it is written anew only this often (s).
const OATH_STEP_S: f32 = 30.0;

/// How far beyond the front's ground its news is heard (m).
const HEARD_M: f32 = 150.0;

/// What happened at a front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FrontNews {
    /// This player struck the other side and fights for this one now.
    Joined,
    /// This side no longer counts on this player.
    Parted,
    /// This player struck this side, and the other does not take them.
    Hunted,
    /// This side no longer looks for this player.
    Forgotten,
    /// This side's champion fell: no fresh soldiers for a while.
    Broken,
    /// This side sends soldiers again.
    Rallied,
}

/// How one front stands. Mutate only via `host_front.rs`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct State {
    /// Where the line is, and where it was when the ranks were last dressed.
    line: f32,
    dressed: f32,
    /// What players won for side 0 (negative: for side 1).
    push: f32,
    /// The side whose champion fell, and until when it sends nobody.
    broken: Option<(usize, f32)>,
    /// The side each player struck a blow for, and until when it counts.
    /// Whether that side wants them is another matter ([`Host::front_takes`]).
    /// Kept for the whole war by its first stretch.
    sworn: BTreeMap<PlayerId, (usize, f32)>,
}

impl Default for State {
    fn default() -> Self {
        State {
            line: 0.5,
            dressed: 0.5,
            push: 0.0,
            broken: None,
            sworn: BTreeMap::new(),
        }
    }
}

/// A front as guests hear of it: the line in hundredths, so it is sent only
/// every few seconds.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FrontNet {
    line: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    broken: Option<(u8, f32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    sworn: Vec<(PlayerId, u8, f32)>,
}

/// A front as the HUD, the map and the scenery see it.
#[derive(Clone, Copy, Debug)]
pub struct FrontView<'a> {
    pub front: &'a Front,
    /// Where the line is (0: side 0's gate, 1: side 1's).
    pub line: f32,
    /// The side whose champion lies slain.
    pub broken: Option<usize>,
}

/// Everyone who fights for front number `n`, for the world's camps: its two
/// camps, then its works.
pub fn camps(n: usize, front: &Front) -> Vec<Camp> {
    let works = front.works.iter().enumerate();
    main_camps(n, front)
        .into_iter()
        .chain(works.flat_map(|(i, w)| work_camps(n, front, i, w)))
        .collect()
}

/// The soldiers at a work: one camp for each side that has some there.
fn work_camps<'a>(
    n: usize,
    front: &'a Front,
    i: usize,
    work: &'a Work,
) -> impl Iterator<Item = Camp> + 'a {
    [0, 1]
        .into_iter()
        .filter(|side| !work.posts(*side).is_empty())
        .map(move |side| {
            let stands = work.frame(side);
            let mob = |(post, at): &(solvane_areas::fronts::Post, [f32; 2])| {
                let soldier = front.sides[side].at(*post);
                crate::encounters::CampMob {
                    creature: soldier.creature.clone(),
                    level: soldier.level,
                    at: stands.turn.to_world(*at),
                    yaw_deg: work.yaw
                        + if work.side.is_none() && side == 1 {
                            180.0
                        } else {
                            0.0
                        },
                    role: "folk".into(),
                    perch_y: None,
                }
            };
            Camp {
                id: work_camp(front, i, side),
                name: front.name.clone(),
                at: work.at,
                mobs: work.posts(side).iter().map(mob).collect(),
                front: Some(FrontPost {
                    front: n,
                    side,
                    lanes: work.lanes(side),
                    leads: false,
                    wave_s: front.ways.wave_s,
                }),
                ..Camp::empty()
            }
        })
}

/// The camp of `side` at work number `i` of a front.
fn work_camp(front: &Front, i: usize, side: usize) -> String {
    format!("front_{}_work_{i}_{side}", front.id)
}

fn main_camps(n: usize, front: &Front) -> [Camp; 2] {
    [0, 1].map(|side| {
        let s = &front.sides[side];
        let lanes = front.lanes(side);
        let at = front.at[side];
        let ahead = flat::yaw_to(front.at[side], front.at[1 - side]);
        let gate = flat::Frame::new(at, ahead);
        let mob = |soldier: &solvane_areas::fronts::Soldier, stands: [f32; 2]| {
            crate::encounters::CampMob {
                creature: soldier.creature.clone(),
                level: soldier.level,
                at: [stands[0] - at[0], stands[1] - at[1]],
                yaw_deg: ahead,
                role: "folk".into(),
                perch_y: None,
            }
        };
        let mut mobs: Vec<_> = (s.first.iter().chain(&s.second))
            .zip(&lanes)
            .map(|(soldier, lane)| mob(soldier, lane.point(lane.share(side, 0.5))))
            .collect();
        // The guards flank the gate; the champion stands behind it.
        for (i, soldier) in s.guards.iter().enumerate() {
            let across = if i % 2 == 0 { -1.0 } else { 1.0 } * (4.0 + (i / 2) as f32 * 2.5);
            mobs.push(mob(
                soldier,
                gate.to_world([across, front.ways.gate_m + 1.0]),
            ));
        }
        mobs.push(mob(
            &s.champion,
            gate.to_world([0.0, front.ways.gate_m - 8.0]),
        ));
        Camp {
            id: format!("front_{}_{side}", front.id),
            name: front.name.clone(),
            at,
            mobs,
            front: Some(FrontPost {
                front: n,
                side,
                lanes,
                leads: true,
                wave_s: front.ways.wave_s,
            }),
            ..Camp::empty()
        }
    })
}

/// The heights of the ground along each lane, for [`place`].
pub(super) fn marches(
    lanes: &[Lane],
    floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
) -> Result<Vec<Vec<f32>>, String> {
    (lanes.iter())
        .map(|lane| {
            (0..SAMPLES)
                .map(|i| {
                    let [x, z] = lane.point(i as f32 / (SAMPLES - 1) as f32);
                    floor(x, z, None)
                })
                .collect()
        })
        .collect()
}

/// The point `share` along a lane, on the ground.
fn place(lane: &Lane, heights: &[f32], share: f32) -> [f32; 3] {
    let [x, z] = lane.point(share);
    let at = share.clamp(0.0, 1.0) * (heights.len() - 1) as f32;
    let i = (at as usize).min(heights.len() - 2);
    let t = at - i as f32;
    [x, heights[i] + (heights[i + 1] - heights[i]) * t, z]
}

/// The next wave a soldier fallen on `post` comes with, at `now` or later;
/// `None` for those who keep the camp.
pub(super) fn wave(
    fronts: &[Front],
    states: &[State],
    post: &FrontPost,
    variant: usize,
    now: f32,
) -> Option<f32> {
    let (front, state) = (fronts.get(post.front)?, states.get(post.front)?);
    if variant >= post.lanes.len() {
        return None;
    }
    let after = match state.broken {
        Some((side, until)) if side == post.side => until.max(now),
        _ => now,
    };
    Some(front.next_wave(post.side, after))
}

/// Whether a soldier who is due stays away: nobody marches for a side whose
/// champion lies slain.
pub(super) fn held_back(states: &[State], post: &FrontPost, variant: usize, now: f32) -> bool {
    let broken = states.get(post.front).and_then(|s| s.broken);
    post.leads
        && variant < post.lanes.len()
        && broken.is_some_and(|(side, until)| side == post.side && now < until)
}

impl Host {
    /// The world's fronts, at rest in the middle until they move (or, on a
    /// guest's copy, until the host's word, which may be here already).
    pub(super) fn set_fronts(&mut self, fronts: Arc<Vec<Front>>) {
        self.front_states.resize(fronts.len(), State::default());
        self.fronts = fronts;
    }

    /// Every front as it stands now.
    pub fn front_views(&self) -> impl Iterator<Item = FrontView<'_>> {
        (self.fronts.iter())
            .zip(&self.front_states)
            .map(|(front, s)| FrontView {
                front,
                line: s.line,
                broken: s.broken.map(|(side, _)| side),
            })
    }

    /// The side `who` struck a blow for on front number `n`.
    fn blow_for(&self, n: usize, who: PlayerId) -> Option<usize> {
        Some(
            self.front_states
                .get(self.fronts.get(n)?.first)?
                .sworn
                .get(&who)?
                .0,
        )
    }

    /// The side `who` fights for on front number `n`.
    pub fn sworn_to(&self, n: usize, who: PlayerId) -> Option<usize> {
        self.blow_for(n, who)
            .filter(|side| self.front_takes(n, *side, who))
    }

    /// The side that hunts `who` on front number `n`.
    pub fn hunted_by(&self, n: usize, who: PlayerId) -> Option<usize> {
        self.blow_for(n, who).map(|side| 1 - side)
    }

    /// Whether `side` of front number `n` takes `who` to fight beside it.
    pub fn front_takes(&self, n: usize, side: usize, who: PlayerId) -> bool {
        let Some(front) = self.fronts.get(n) else {
            return false;
        };
        let gate = &front.sides[side].takes;
        gate.lets(self.standing_of(who, &gate.faction), |tier| {
            self.rules.tier_min(tier)
        })
    }

    /// The front and side of one of `faction` standing at `feet`: read from
    /// the ground it is on, which a guest's copy knows too.
    fn front_side(&self, faction: Option<&str>, feet: [f32; 3]) -> Option<(usize, usize)> {
        let faction = faction?;
        (self.fronts.iter().enumerate())
            .filter(|(_, f)| f.holds([feet[0], feet[2]]))
            .find_map(|(n, f)| Some((n, f.side_of(faction)?)))
    }

    /// How a faction's soldier on a front meets `who`. `None` where the
    /// faction's own way counts: off the fronts, and for those it does not take.
    pub(super) fn front_guards(
        &self,
        faction: Option<&str>,
        feet: [f32; 3],
        who: PlayerId,
    ) -> Option<Guards> {
        let (n, side) = self.front_side(faction, feet)?;
        match self.blow_for(n, who) {
            Some(s) if s != side => Some(Guards::Attack),
            _ if !self.front_takes(n, side, who) => None,
            Some(_) => Some(Guards::Aid),
            None => Some(Guards::Watch),
        }
    }

    fn front_post(&self, m: &Mob) -> Option<&FrontPost> {
        self.camps.get(m.camp)?.front.as_ref()
    }

    /// The camp on the map `m` fights for on a front.
    pub(super) fn war_camp_of(&self, m: &Mob) -> Option<&str> {
        let post = self.front_post(m)?;
        Some(&self.fronts.get(post.front)?.sides[post.side].camp)
    }

    /// Whether `m` holds a front: its fights are its own neighbours' only.
    pub(super) fn at_front(&self, m: &Mob) -> bool {
        self.front_post(m).is_some()
    }

    /// The way of an idle soldier to its place in the ranks.
    pub(super) fn front_walk(&self, m: &Mob) -> Option<([f32; 3], f32)> {
        let post = self.front_post(m)?;
        let off = flat::dist(m.feet, m.home);
        if m.variant >= post.lanes.len() || off < 0.4 {
            return None;
        }
        let march = self.fronts.get(post.front)?.ways.march_mps;
        Some((m.home, if off < WALK_WITHIN_M { WALK_MPS } else { march }))
    }

    /// A blow of a player's takes the other side. Striking one's own side is
    /// a blow for the other too.
    pub(super) fn front_blow(&mut self, user: UnitId, target: UnitId) {
        let user = self.fight.unit(user).owner().unwrap_or(user);
        let Some(who) = self.player_of(user) else {
            return;
        };
        let Some(m) = self.mobs.get(&target) else {
            return;
        };
        let Some((n, struck)) = self.front_side(m.faction.as_deref(), m.feet) else {
            return;
        };
        let until = self.time_s() + self.fronts[n].ways.sworn_s;
        let sworn = &mut self.front_states[self.fronts[n].first].sworn;
        match sworn.get_mut(&who) {
            Some((side, t)) if *side != struck => {
                if until - *t >= OATH_STEP_S {
                    *t = until;
                }
            }
            _ => {
                sworn.insert(who, (1 - struck, until));
                let side = self.sworn_to(n, who);
                self.front_truce(n, who, side);
                match side {
                    Some(side) => self.front_news(n, side, who, FrontNews::Joined),
                    None => self.front_news(n, struck, who, FrontNews::Hunted),
                }
            }
        }
    }

    /// A player's blasts pass over the side they fight for.
    fn front_truce(&mut self, n: usize, who: PlayerId, with: Option<usize>) {
        let Some(unit) = self.players.get(&who).map(|p| p.unit) else {
            return;
        };
        for side in [0, 1] {
            let team = self.team_of(Some(&self.fronts[n].sides[side].faction));
            self.fight.set_truce(unit, team, with == Some(side));
        }
    }

    fn front_news(&mut self, n: usize, side: usize, who: PlayerId, news: FrontNews) {
        self.emit(Event::Front {
            who,
            front: n,
            side,
            news,
        });
    }

    /// Everyone near enough hears it.
    fn front_cry(&mut self, n: usize, side: usize, news: FrontNews) {
        let f = &self.fronts[n];
        let heard = flat::dist(f.at[0], f.at[1]) * 0.5 + HEARD_M;
        let near: Vec<PlayerId> = (self.players.iter())
            .filter(|(_, p)| flat::dist([p.feet[0], p.feet[2]], f.centre()) <= heard)
            .map(|(w, _)| *w)
            .collect();
        for who in near {
            self.front_news(n, side, who, news);
        }
    }

    /// What killing `unit` pays its killers as a share of the usual: nothing
    /// when players had too small a hand in it. If the other side takes one
    /// of them, it also moves the line. Off the fronts: all of it.
    pub(super) fn front_fall(&mut self, unit: UnitId) -> f32 {
        let Some((post, m)) = (self.mobs.get(&unit)).and_then(|m| Some((self.front_post(m)?, m)))
        else {
            return 1.0;
        };
        let (n, side, lanes, variant, camp) =
            (post.front, post.side, post.lanes.len(), m.variant, m.camp);
        let champion = post.leads && variant + 1 == self.camps[camp].mobs.len();
        let Some(front) = self.fronts.get(n).cloned() else {
            return 1.0;
        };
        let (mut all, mut ours, mut helped) = (0.0, 0.0, false);
        for (by, threat) in self.fight.unit(unit).threats() {
            all += threat;
            if self.fight.unit(by).side() == solvane_rules::Side::Players {
                ours += threat;
                let by = self.fight.unit(by).owner().unwrap_or(by);
                helped |= threat > 0.0
                    && self
                        .player_of(by)
                        .is_some_and(|who| self.front_takes(n, 1 - side, who));
            }
        }
        let earned = ours > 0.0 && ours >= all * front.ways.least_share;
        if earned && helped {
            self.front_push(
                &front,
                n,
                side,
                if champion {
                    front.ways.champion_pushes
                } else {
                    1.0
                },
            );
        }
        if champion {
            let until = self.time_s() + front.ways.broken_s;
            self.front_states[n].broken = Some((side, until));
            self.front_cry(n, side, FrontNews::Broken);
        }
        match (earned, champion) {
            (false, _) => 0.0,
            // Whoever stands at a post is not back with the next wave.
            (true, _) if variant >= lanes => 1.0,
            (true, _) => front.ways.pay,
        }
    }

    /// `side` of front number `n` lost ground worth `pushes` slain soldiers.
    /// The stretches beside it feel a share of that.
    fn front_push(&mut self, front: &Front, n: usize, side: usize, pushes: f32) {
        let won = front.ways.push * pushes * if side == 1 { 1.0 } else { -1.0 };
        let beside = front.beside.iter().map(|b| (*b, won * front.ways.lean));
        for (n, won) in beside.chain([(n, won)]) {
            let s = &mut self.front_states[n];
            // No more than the line can show, or it would stick at a gate.
            s.push = (s.push + won).clamp(-0.5, 0.5);
        }
    }

    /// Moves every line a step and has the soldiers stand to it.
    pub(super) fn front_tick(&mut self, now: f32) {
        let dt = 1.0 / super::TICK_HZ;
        for n in 0..self.fronts.len() {
            let fronts = self.fronts.clone();
            let f = &fronts[n];
            let s = &mut self.front_states[n];
            s.push *= 0.5f32.powf(dt / f.ways.push_half_s);
            let goal = match s.broken {
                Some((0, _)) => f.ways.reach,
                Some(_) => 1.0 - f.ways.reach,
                None => f.line_at(f64::from(now), s.push),
            };
            let step = f.ways.line_mps * dt / f.length_m();
            s.line += (goal - s.line).clamp(-step, step);
            let dress = (s.line - s.dressed).abs() * f.length_m() >= DRESS_M;
            if dress {
                s.dressed = s.line;
            }
            let rallied = s.broken.take_if(|(_, until)| now >= *until);
            let parted: Vec<_> = (s.sworn.iter())
                .filter(|(_, (_, until))| now >= *until)
                .map(|(who, (side, _))| (*who, *side))
                .collect();
            if let Some((side, _)) = rallied {
                self.front_cry(n, side, FrontNews::Rallied);
            }
            for (who, side) in parted {
                let counted = self.front_takes(n, side, who);
                self.front_states[n].sworn.remove(&who);
                self.front_truce(n, who, None);
                if counted {
                    self.front_news(n, side, who, FrontNews::Parted);
                } else {
                    self.front_news(n, 1 - side, who, FrontNews::Forgotten);
                }
            }
            for side in [0, 1] {
                if let Some(&c) = self.camp_ids.get(&format!("front_{}_{side}", f.id)) {
                    self.front_ranks(c, side, self.front_states[n].dressed, dress);
                }
                for (i, _) in f
                    .works
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| w.kind == WorkKind::Clash)
                {
                    if let Some(&c) = self.camp_ids.get(&work_camp(f, i, side)) {
                        self.front_ranks(c, side, 0.5, false);
                    }
                }
            }
        }
    }

    /// The soldiers of camp `c` make the line at `line` their own. One who
    /// just came back is first put down at its gate.
    fn front_ranks(&mut self, c: usize, side: usize, line: f32, dress: bool) {
        let Some(post) = self.camps[c].front.as_ref() else {
            return;
        };
        let Some(spec) = self.camp_specs.get_mut(&c) else {
            return;
        };
        let at = |i: usize, heights: &[f32]| {
            let lane = &post.lanes[i];
            place(lane, heights, lane.share(side, line))
        };
        if dress {
            // A camp that wakes finds its people where the line is now.
            for i in 0..post.lanes.len() {
                spec.homes[i] = at(i, &spec.marches[i]);
            }
        }
        for unit in self.camp_mobs.get(&c).into_iter().flatten() {
            let Some(m) = self.mobs.get_mut(unit) else {
                continue;
            };
            if m.variant >= post.lanes.len() {
                m.act = LifeAct::Watch;
            } else if m.gone() {
                m.home = place(&post.lanes[m.variant], &spec.marches[m.variant], 0.0);
            } else if !self.respawned.contains(unit) {
                m.home = spec.homes[m.variant];
            }
        }
    }

    pub(super) fn fronts_net(&self) -> Vec<FrontNet> {
        (self.front_states.iter())
            .map(|s| FrontNet {
                line: (s.line * 100.0).round() as u8,
                broken: s.broken.map(|(side, until)| (side as u8, until)),
                sworn: s
                    .sworn
                    .iter()
                    .map(|(w, (side, t))| (*w, *side as u8, *t))
                    .collect(),
            })
            .collect()
    }

    /// A guest's copy takes the host's word.
    pub(super) fn sync_fronts(&mut self, net: &[FrontNet]) {
        self.front_states = (net.iter())
            .map(|f| State {
                line: f32::from(f.line) / 100.0,
                broken: f.broken.map(|(side, until)| (side as usize, until)),
                sworn: f
                    .sworn
                    .iter()
                    .map(|&(w, side, t)| (w, (side as usize, t)))
                    .collect(),
                ..State::default()
            })
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kit, Motion, OpenGround, TICK_HZ};
    use super::*;
    use solvane_rules::test_rules as rules;

    /// The Korrath line's own numbers on flat ground: the Blood-Fang at the
    /// origin, the Iron Tusk 204 m along +x.
    fn front() -> Front {
        alone(
            veridia()
                .into_iter()
                .find(|f| f.id == "korrath_line")
                .unwrap(),
        )
    }

    fn alone(f: Front) -> Front {
        Front {
            at: [[0.0, 0.0], [204.0, 0.0]],
            first: 0,
            beside: vec![],
            works: vec![],
            ..f
        }
    }

    fn veridia() -> Vec<Front> {
        let data = solvane_base::repo::data();
        let map = solvane_areas::world::WorldMap::load(data, "veridia").unwrap();
        Front::load_all(&data.join("world/veridia"), &map).unwrap()
    }

    /// A drakeborn has no quarrel with either side: both would take one.
    fn at_war() -> (Host, PlayerId) {
        at_war_as("warrior", "drakeborn")
    }

    fn at_war_as(class: &str, people: &str) -> (Host, PlayerId) {
        at_war_on(front(), class, people)
    }

    fn at_war_on(f: Front, class: &str, people: &str) -> (Host, PlayerId) {
        let mut h = Host::new(rules(), OpenGround, "Steppe", vec![]);
        let me = h
            .join_as("Ava", Kit::new(class, people, 18), [102.0, 0.0, 60.0], 0.0)
            .unwrap();
        for mut camp in camps(0, &f) {
            camp.sleeps = true;
            let look = super::super::LifeLook {
                can: vec![],
                walk_mps: 1.4,
            };
            let looks = vec![look; camp.mobs.len()];
            h.register_sleepy_camp(camp, None, looks, |_, _, _| Ok(0.0))
                .unwrap();
        }
        h.set_fronts(Arc::new(vec![f]));
        (h, me)
    }

    fn step(h: &mut Host, me: PlayerId, feet: [f32; 3]) {
        let motion = Motion {
            feet,
            grounded: true,
            ..Default::default()
        };
        h.report_motion(me, motion);
        h.tick();
        let dt = 1.0 / TICK_HZ;
        let units: Vec<UnitId> = h.mobs.awake().iter().copied().collect();
        for u in units {
            if let Some(o) = h.mob_order(u, dt) {
                let m = h.mob(u).unwrap();
                let f = o.teleport.unwrap_or(m.feet);
                h.report_mob(
                    u,
                    [f[0] + o.velocity[0] * dt, 0.0, f[2] + o.velocity[2] * dt],
                    false,
                );
            }
        }
    }

    fn of_side(h: &Host, side: usize) -> Vec<&Mob> {
        let id = format!("front_{}_{side}", h.fronts[0].id);
        let c = h.camp_ids[&id];
        h.mobs.values().filter(|m| m.camp == c).collect()
    }

    fn blow(h: &mut Host, me: PlayerId, side: usize) {
        let target = of_side(h, side).iter().find(|m| !m.gone()).unwrap().unit;
        let user = h.players[&me].unit;
        h.front_blow(user, target);
    }

    #[test]
    fn a_stranger_is_let_be_until_a_blow_takes_a_side_and_the_oath_fades() {
        let (mut h, me) = at_war();
        step(&mut h, me, [102.0, 0.0, 60.0]);
        let guards = |h: &Host, side: usize| h.guards_toward(of_side(h, side)[0], me);
        assert_eq!(
            (guards(&h, 0), guards(&h, 1)),
            (Guards::Watch, Guards::Watch)
        );
        blow(&mut h, me, 0);
        assert_eq!(h.sworn_to(0, me), Some(1));
        assert_eq!(
            (guards(&h, 0), guards(&h, 1)),
            (Guards::Attack, Guards::Aid)
        );
        // A blow at one's own side is one for the other.
        blow(&mut h, me, 1);
        assert_eq!(
            (guards(&h, 0), guards(&h, 1)),
            (Guards::Aid, Guards::Attack)
        );
        let later = h.time_s() + h.fronts[0].ways.sworn_s + 1.0;
        h.front_tick(later);
        assert_eq!(h.sworn_to(0, me), None);
        assert_eq!(guards(&h, 1), Guards::Watch);
    }

    /// The Iron Tusk and the yeomanry take nobody they despise, the exiles
    /// and the bandits no friend of those.
    #[test]
    fn each_people_can_only_stand_with_a_side_that_takes_it() {
        let (fang, tusk, either) = ([true, false], [false, true], [true; 2]);
        let (yeomen, bandits) = (fang, tusk);
        let expected = [
            ("human", fang, yeomen),
            ("elf", fang, yeomen),
            ("dwarf", fang, yeomen),
            ("halfling", fang, yeomen),
            ("sylvan", fang, either),
            ("orc", tusk, bandits),
            ("goblin", tusk, either),
            ("drakeborn", either, bandits),
            ("giantkin", either, either),
            ("umbral", either, bandits),
        ];
        let fronts = Arc::new(veridia());
        let [korrath, downs] = ["korrath_line", "hurdle_field"]
            .map(|id| fronts.iter().position(|f| f.id == id).unwrap());
        assert_eq!(expected.len(), rules().races.len());
        for (people, on_the_steppe, on_the_downs) in expected {
            let class = rules()
                .classes_of(people)
                .unwrap()
                .iter()
                .find(|c| *c != "paladin")
                .unwrap();
            let mut h = Host::new(rules(), OpenGround, "Steppe", vec![]);
            let me = h
                .join_as("Ava", Kit::new(class, people, 3), [0.0; 3], 0.0)
                .unwrap();
            h.set_fronts(fronts.clone());
            for (n, takes) in [(korrath, on_the_steppe), (downs, on_the_downs)] {
                assert_eq!(
                    [0, 1].map(|side| h.front_takes(n, side, me)),
                    takes,
                    "{people} {class} on {}",
                    fronts[n].id
                );
            }
        }
    }

    #[test]
    fn a_side_that_does_not_take_someone_neither_helps_nor_gains_by_them() {
        let (mut h, me) = at_war_as("warrior", "orc");
        step(&mut h, me, [102.0, 0.0, 60.0]);
        let guards = |h: &Host, side: usize| h.guards_toward(of_side(h, side)[0], me);
        // An orc of the clans walks through one camp and not the other.
        assert_eq!(
            (guards(&h, 0), guards(&h, 1)),
            (Guards::Attack, Guards::Watch)
        );
        // Striking the clans makes no friends among the exiles.
        blow(&mut h, me, 1);
        assert_eq!((h.sworn_to(0, me), h.hunted_by(0, me)), (None, Some(1)));
        assert_eq!(
            (guards(&h, 0), guards(&h, 1)),
            (Guards::Attack, Guards::Attack)
        );
        Arc::make_mut(&mut h.fronts)[0].ways.least_share = 0.1;
        let soldier = of_side(&h, 1)[0].unit;
        h.fight.aggro(soldier, h.players[&me].unit);
        assert_eq!(h.front_fall(soldier), h.fronts[0].ways.pay);
        assert_eq!(
            h.front_states[0].push, 0.0,
            "the exiles gain no ground by it"
        );
        // A blow at the exiles sets it right.
        blow(&mut h, me, 0);
        assert_eq!((h.sworn_to(0, me), guards(&h, 1)), (Some(1), Guards::Aid));
    }

    #[test]
    fn helping_a_side_pushes_the_line_and_a_fallen_champion_breaks_it() {
        let (mut h, me) = at_war();
        step(&mut h, me, [102.0, 0.0, 60.0]);
        // Six enemies and the player hold one threat each here: no blow fell yet.
        Arc::make_mut(&mut h.fronts)[0].ways.least_share = 0.1;
        let mine = h.players[&me].unit;
        let (soldier, champion) = {
            let tusk = of_side(&h, 1);
            let last = tusk.iter().max_by_key(|m| m.variant).unwrap();
            (tusk[0].unit, last.unit)
        };
        assert_eq!(h.mob(champion).unwrap().creature, "iron_tusk_warchief");
        // Nobody helped: it pays nothing and moves nothing.
        assert_eq!(h.front_fall(soldier), 0.0);
        assert_eq!(h.front_states[0].push, 0.0);
        h.fight.aggro(soldier, mine);
        assert_eq!(h.front_fall(soldier), h.fronts[0].ways.pay);
        assert!(h.front_states[0].push > 0.0, "side 0 gains ground");
        h.fight.aggro(champion, mine);
        assert_eq!(h.front_fall(champion), 1.0);
        assert_eq!(h.front_views().next().unwrap().broken, Some(1));
        let post = h.camps[h.mob(soldier).unwrap().camp].front.clone().unwrap();
        let wave = |h: &Host, t: f32| wave(&h.fronts, &h.front_states, &post, 0, t).unwrap();
        let until = h.front_states[0].broken.unwrap().1;
        assert!(wave(&h, 10.0) >= until, "the broken side sends nobody");
        for s in 0..(20 * 200) {
            h.front_tick(s as f32 / TICK_HZ);
        }
        let f = &h.fronts[0];
        assert!(
            (h.front_states[0].line - (1.0 - f.ways.reach)).abs() < 0.01,
            "driven to its gate"
        );
        h.front_tick(until);
        assert_eq!(h.front_states[0].broken, None);
    }

    /// Won ground tells on the stretches beside it, and an oath holds on all
    /// of its war and on no other.
    #[test]
    fn the_stretches_of_a_war_hang_together() {
        let fronts = Arc::new(veridia());
        let at = |id: &str| fronts.iter().position(|f| f.id == id).unwrap();
        let (mut h, me) = at_war();
        h.set_fronts(fronts.clone());
        let (fold, cut, line, grave) = (
            at("goat_fold"),
            at("thorn_cut"),
            at("korrath_line"),
            at("long_grave"),
        );
        h.front_push(&fronts[cut], cut, 1, 2.0);
        let push = |n: usize| h.front_states[n].push;
        assert!(push(cut) > push(line) && push(line) > 0.0 && push(fold) == push(line));
        assert_eq!((push(grave), push(at("broken_wheel"))), (0.0, 0.0));
        let until = h.time_s() + 60.0;
        h.front_states[fronts[line].first]
            .sworn
            .insert(me, (0, until));
        assert_eq!(
            (h.sworn_to(cut, me), h.hunted_by(grave, me)),
            (Some(0), Some(1))
        );
        assert_eq!(h.sworn_to(at("hurdle_field"), me), None);
    }

    /// Two bands out in the country meet, fall and come back with the waves.
    #[test]
    #[ignore = "slow: five minutes of a clash"]
    fn a_clash_flares_up_again_and_again() {
        let mut f = front();
        f.at = [[0.0, 900.0], [204.0, 900.0]];
        f.works = vec![Work {
            kind: WorkKind::Clash,
            at: [102.0, 0.0],
            yaw: 40.0,
            side: None,
        }];
        let (mut h, me) = at_war_on(f, "warrior", "drakeborn");
        let (mut fell, mut fought) = (0, 0);
        for _ in 0..(300 * TICK_HZ as usize) {
            step(&mut h, me, [102.0, 0.0, 60.0]);
            let died =
                |e: &Event| matches!(e, Event::Fight(solvane_rules::FightEvent::Died { .. }));
            fell += h.take_events().iter().filter(|e| died(&e.event)).count();
            fought += usize::from(h.mobs.awake().iter().any(|u| h.fight.unit(*u).engaged()));
        }
        let share = fought as f32 / (300.0 * TICK_HZ);
        println!("{fell} fell, fighting {share:.2} of the time");
        assert!(
            fell > 12 && share > 0.4,
            "{fell} fell, fighting {share:.2} of the time"
        );
    }

    #[test]
    fn a_guests_copy_hears_how_the_front_stands() {
        let (mut h, me) = at_war();
        step(&mut h, me, [102.0, 0.0, 60.0]);
        blow(&mut h, me, 0);
        h.front_states[0].line = 0.62;
        h.front_states[0].broken = Some((0, 99.0));
        let net = h.fronts_net();
        let mut copy = Host::new(rules(), OpenGround, "Steppe", vec![]);
        copy.sync_fronts(&net);
        copy.set_fronts(h.fronts.clone());
        assert_eq!(copy.fronts_net(), net);
        assert_eq!(copy.hunted_by(0, me), Some(0));
    }

    /// Ten minutes of war with nobody helping: they fight, fall, come back
    /// and march up again, and neither camp is ever overrun.
    #[test]
    #[ignore = "slow: ten minutes of a war front"]
    fn the_war_never_ends_and_stays_between_the_camps() {
        for f in veridia() {
            ten_minutes_of(alone(f));
        }
    }

    fn ten_minutes_of(f: Front) {
        let id = f.id.clone();
        // Neither side of any war hunts a giantkin on sight.
        let (mut h, me) = at_war_on(f, "warrior", "giantkin");
        let (mut fell, mut back, mut quiet, mut longest) = (0, 0, 0, 0);
        for t in 0..(600 * TICK_HZ as usize) {
            step(&mut h, me, [102.0, 0.0, 60.0]);
            for e in h.take_events() {
                match e.event {
                    Event::Fight(solvane_rules::FightEvent::Died { .. }) => fell += 1,
                    Event::MobSpawned { .. } => back += 1,
                    _ => {}
                }
            }
            let fighting = h.mobs.awake().iter().any(|u| h.fight.unit(*u).engaged());
            quiet = if fighting { 0 } else { quiet + 1 };
            longest = longest.max(quiet);
            for m in h.mobs.values().filter(|m| !m.gone()) {
                assert!(
                    m.feet[2].abs() < 40.0,
                    "{} strays to {:?} at {t}",
                    m.creature,
                    m.feet
                );
            }
        }
        println!(
            "{id}: {fell} fell, {back} came, longest lull {} s",
            longest as f32 / TICK_HZ
        );
        assert!(fell > 30 && back > fell, "{id}: {fell} fell, {back} came");
        assert!(
            (longest as f32) < 90.0 * TICK_HZ,
            "{id}: a lull of {} s",
            longest as f32 / TICK_HZ
        );
        for side in [0, 1] {
            let champion = of_side(&h, side)
                .into_iter()
                .max_by_key(|m| m.variant)
                .unwrap();
            assert!(
                champion.dead_since.is_none(),
                "{id}: side {side} lost its champion alone"
            );
        }
        assert!(
            !h.fight.unit(h.players[&me].unit).engaged(),
            "{id}: the onlooker is left alone"
        );
    }
}
