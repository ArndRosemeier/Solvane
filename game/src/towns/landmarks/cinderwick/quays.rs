//! Shared-time performances on the Brass Quays. Nothing moves a keeper,
//! changes collision or requires being online at the start of the show.
//! An ivory paper and red seal stay at every site between performances.
use super::super::Motion;
use super::*;
use crate::{
    host::{interaction_distance, Avatar},
    pockets::Inspectable,
    weather::{self, WeatherFile, WeatherKind},
};
use engine::settlement::town::FixtureKind;
use serde::Deserialize;
use solvane_rules::quests::QuestLog;

mod cargo;
mod props;
pub(in crate::towns) use props::Part;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Catch,
    Shade,
    Trial,
    Shift,
    Landing,
    Wrack,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bill {
    kind: Kind,
    hours: Option<[u8; 2]>,
    after_squall_hours: Option<u8>,
    prompt: String,
    title: String,
    trace: String,
    live: Vec<Scene>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    after: Option<String>,
    say: String,
    body: String,
}

#[derive(engine_shelf::Keep)]
struct Reading {
    after: Option<String>,
    say: String,
    note: Inspectable,
}

#[derive(engine_shelf::Keep)]
struct Stand {
    kind: Kind,
    hours: Option<[u8; 2]>,
    after_squall_hours: Option<u8>,
    at: Place,
    trace: Inspectable,
    cast: Vec<Reading>,
    // A day number, or for the strand, the last squall's sample time.
    heard: Option<i64>,
    live: Option<usize>,
    #[keep(anew)]
    props: Vec<props::Piece>,
    wrack: Option<(i64, Option<i64>)>,
}

impl Stand {
    fn new(bill: Bill, at: Place) -> EngineResult<Self> {
        let good_time = match (bill.kind, bill.hours, bill.after_squall_hours) {
            (Kind::Wrack, None, Some(1..=12)) => true,
            (Kind::Wrack, _, _) => false,
            (_, Some([a, b]), None) => a < 24 && b < 24 && a != b,
            _ => false,
        };
        if !good_time
            || !matches!(bill.live.first(), Some(Scene { after: None, .. }))
            || bill.live.iter().skip(1).any(|s| s.after.is_none())
        {
            return Err(EngineError::InvalidValue(format!(
                "Bad quay round {:?}",
                bill.kind
            )));
        }
        let trace = Inspectable {
            id: format!("quays/{:?}", bill.kind),
            at: [at.position.x, at.position.z],
            prompt_label: bill.prompt,
            title: bill.title,
            subtitle: "Left behind".into(),
            body: bill.trace,
        };
        let cast = bill
            .live
            .into_iter()
            .map(|s| Reading {
                after: s.after,
                say: s.say,
                note: Inspectable {
                    body: s.body,
                    subtitle: "Happening now".into(),
                    ..trace.clone()
                },
            })
            .collect();
        Ok(Self {
            kind: bill.kind,
            hours: bill.hours,
            after_squall_hours: bill.after_squall_hours,
            at,
            trace,
            cast,
            heard: None,
            live: None,
            props: Vec::new(),
            wrack: None,
        })
    }

    fn performance(&mut self, time: f32, wet: impl Fn(f32) -> bool) -> Option<i64> {
        if let Some([a, b]) = self.hours {
            let since = time - a as f32;
            let duration = (24 + b - a) % 24;
            return (since.rem_euclid(24.) < duration as f32)
                .then_some((since / 24.).floor() as i64);
        }
        // Sample the weather at the beach, never the player's camera.
        // Look back after an inn rest, a stream-in or joining a party.
        let now = (time * 6.).floor() as i64;
        if let Some((tick, stamp)) = self.wrack {
            if tick == now {
                return stamp;
            }
        }
        let lookback = i64::from(self.after_squall_hours?) * 6;
        let stamp = ((now - lookback).max(0)..=now)
            .rev()
            .find(|&i| wet(i as f32 / 6.))
            .filter(|&i| i != now);
        self.wrack = Some((now, stamp));
        stamp
    }

    fn page(&self, quests: Option<&QuestLog>) -> usize {
        self.cast
            .iter()
            .rposition(|r| {
                r.after
                    .as_ref()
                    .is_some_and(|id| quests.is_some_and(|log| log.done.contains(id)))
            })
            .unwrap_or(0)
    }

    fn call(&mut self, stamp: i64, feet: [f32; 3], page: usize) -> Option<&str> {
        let here = self.at.position;
        if self.heard == Some(stamp)
            || (feet[1] - here.y).abs() > 3.5
            || flat::dist(feet, here) > 14.
        {
            return None;
        }
        self.heard = Some(stamp);
        Some(&self.cast[page].say)
    }
}

/// All pieces are prepared by the town worker. Their IDs are owned and
/// removed by the ordinary town eviction list.
#[derive(engine_shelf::Keep)]
pub(in crate::towns) struct Rounds(Vec<Stand>);

impl Rounds {
    pub(in crate::towns) fn register(
        &mut self,
        world: &mut World,
        id: EntityId,
        at: Place,
        index: usize,
        part: Part,
    ) -> EngineResult<()> {
        world.set_unseen(id, true)?;
        self.0[index].props.push(props::Piece::new(id, at, part));
        Ok(())
    }

    pub(in crate::towns) fn tick(
        &mut self,
        world: &mut World,
        time: f32,
        weather: &WeatherFile,
        land: &Continent,
        observer: Option<&Avatar>,
    ) -> EngineResult<Option<String>> {
        let mut call = None;
        let eye = world.camera().eye();
        for stand in &mut self.0 {
            let p = stand.at.position;
            let stamp = stand.performance(time, |hour| {
                weather::evaluate_at(weather, hour, land, p.x, p.z, None, false).kind
                    == WeatherKind::Squall
            });
            let page = stand.page(observer.map(|p| &p.kit.quests));
            stand.live = stamp.map(|_| page);
            let visible = p.distance_squared(eye) < 100. * 100.;
            for piece in &mut stand.props {
                piece.sync(world, visible.then_some(stand.live).flatten(), time)?;
            }
            if let (Some(stamp), Some(player), None) =
                (stamp, observer.filter(|p| p.dead_since.is_none()), &call)
            {
                call = stand.call(stamp, player.feet, page).map(String::from);
            }
        }
        Ok(call)
    }

    pub(in crate::towns) fn near(&self, feet: [f32; 3]) -> Option<&Inspectable> {
        self.0
            .iter()
            .find(|s| interaction_distance(feet, s.at.position.to_array()) <= 3.)
            .map(|s| s.live.map_or(&s.trace, |i| &s.cast[i].note))
    }
}

fn anchor(kind: Kind, plan: &TownPlan, land: &Continent, winch: Option<Place>) -> Option<Place> {
    let surface = |x, z| Place::new(x, land.height(x, z), z);
    let pin = |name| land.map.places.iter().find(|p| p.id == name).map(|p| p.at);
    match kind {
        Kind::Catch => {
            let pier = plan.harbour.as_ref()?.piers.first()?;
            let yaw = flat::yaw_to([pier.x0, pier.z0], [pier.x1, pier.z1]) as f32;
            let p =
                Place::new(pier.x1 as f32, pier.deck_y as f32, pier.z1 as f32).with_yaw_deg(yaw);
            Some(offset(p, Vec3::new(pier.half as f32 - 0.18, 0., -2.6)))
        }
        Kind::Shade => {
            let f = plan
                .fixtures
                .iter()
                .filter(|f| f.kind == FixtureKind::Stall)
                .min_by(|a, b| {
                    flat::dist([a.x, a.z], plan.centre)
                        .total_cmp(&flat::dist([b.x, b.z], plan.centre))
                })?;
            // Stall +X faces customers. Place the rule beside its front edge.
            let p = Place::new(f.x as f32, 0., f.z as f32)
                .with_yaw_deg(90. - (f.yaw as f32).to_degrees());
            let mut r = offset(p, Vec3::new(0., 0., 1.26));
            r.position.y = land.height(r.position.x, r.position.z);
            Some(r)
        }
        Kind::Trial => Some(offset(winch?, Vec3::new(3.18, 0., 1.17))),
        Kind::Shift => {
            let door = crate::towns::way_in(plan, BuildingKind::Inn, 1.9)?;
            let [x, y, z] = door.start;
            let mut r = offset(
                Place::new(x, y, z).with_yaw_deg(door.yaw_deg + 180.),
                Vec3::X * 2.35,
            );
            r.position.y = land.height(r.position.x, r.position.z);
            Some(r)
        }
        Kind::Landing => {
            let [x, z] = pin("contraband_cove")?;
            Some(surface(x + 3.2, z - 2.82))
        }
        Kind::Wrack => {
            let [x, z] = pin("salvage_beach")?;
            Some(surface(x - 4.1, z + 2.25).with_yaw_deg(118.))
        }
    }
}

fn offset(mut at: Place, v: Vec3) -> Place {
    at.position = at.to_matrix().transform_point3(v);
    at
}

pub(super) fn build(
    plan: &TownPlan,
    land: &Continent,
    art: &mut Art,
    winch: Option<Place>,
) -> EngineResult<()> {
    let path = crate::game_root().join("../data/world/veridia/quay_rounds.json");
    let bills: Vec<Bill> =
        solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)?;
    let mut stands = Vec::new();
    for bill in bills {
        let Some(at) = anchor(bill.kind, plan, land, winch) else {
            continue;
        };
        let stand = Stand::new(bill, at)?;
        props::place(art, &stand, stands.len())?;
        stands.push(stand);
    }
    let mut keep: Vec<Vec3> = stands.iter().map(|s| s.at.position).collect();
    keep.extend(winch.map(|w| w.position));
    cargo::build(plan, art, &keep)?;
    art.rounds = Some(Box::new(Rounds(stands)));
    Ok(())
}

#[cfg(test)]
mod tests;
