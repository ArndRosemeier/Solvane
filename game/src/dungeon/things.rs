//! Ordinary things one can try: a torch turns on its foot, a barrel gives a little, a shelf creaks
//! (`data/looks/dungeons/things.json`). Every one of a model does, in every dungeon, because here
//! and there one opens a false wall (`opened_by` in the dungeon's file, `Host::try_thing`), and
//! whatever only moved there would give it away.
use super::*;
use engine::ease;
use solvane_areas::dungeon::Thing;
use std::sync::Arc;

/// How far past its own shape a click still means a thing (m).
const SLACK_M: f32 = 0.12;
/// A click works a thing this near one's feet (m): the host's own reach, from its edge.
const REACH_M: f32 = 3.;
/// The part of its time a thing takes to give, and the part after which it goes back.
const GIVES: f32 = 0.3;
const HOLDS: f32 = 0.45;

/// How one sort of thing gives.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Gives {
    pub thing: Thing,
    label: String,
    turn_deg: f32,
    tip_deg: f32,
    seconds: f32,
    models: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(rename = "note")]
    _note: String,
    kinds: Vec<Arc<Gives>>,
}

/// Every sort of thing, by the model's file.
pub(super) fn load(dir: &Path) -> EngineResult<BTreeMap<String, Arc<Gives>>> {
    let file: File = solvane_base::files::read_json(&dir.join("things.json")).map_err(bad)?;
    let mut by_model = BTreeMap::new();
    for kind in file.kinds {
        if kind.seconds <= 0. || kind.label.trim().is_empty() {
            return Err(bad(format!("things.json: {:?} takes no time or has no label", kind.thing)));
        }
        for model in &kind.models {
            if by_model.insert(model.clone(), kind.clone()).is_some() {
                return Err(bad(format!("things.json names {model} twice")));
            }
        }
    }
    Ok(by_model)
}

/// All things of one model in one dungeon, as they stand in the world.
pub struct Row {
    pub(super) gives: Arc<Gives>,
    /// Half as wide as it is to the sides, and how tall, before the place's own scale (m).
    pub(super) foot: [f32; 3],
    pub(super) places: Vec<Place>,
    /// What draws them, all at these places.
    pub(super) drawn: Vec<LodId>,
}

impl Row {
    /// Where the ray meets the thing at `place`, as a distance along it.
    fn met(&self, place: &Place, eye: Vec3, ray: Vec3) -> Option<f32> {
        let [x, z, tall] = self.foot.map(|m| m * place.scale);
        let turn = Quat::from_rotation_y(-place.yaw_degrees.to_radians());
        let (from, along) = (turn * (eye - place.position), turn * ray);
        let (low, high) = (Vec3::new(-x, 0., -z) - SLACK_M, Vec3::new(x, tall, z) + SLACK_M);
        let (a, b) = ((low - from) / along, (high - from) / along);
        let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
        (near <= far && far > 0.).then_some(near.max(0.))
    }
}

struct Stirred {
    row: usize,
    at: usize,
    since_s: f32,
}

/// The things of every dungeon that stands.
#[derive(Default)]
pub struct Things {
    rows: Vec<Row>,
    stirred: Vec<Stirred>,
}

/// A thing under the pointer, in reach.
pub struct Meant<'a> {
    pub thing: Thing,
    pub at: [f32; 3],
    pub label: &'a str,
}

impl Things {
    pub fn add(&mut self, rows: Vec<Row>) {
        self.rows.extend(rows);
    }

    /// The thing that a ray from the eye means, for whoever stands at `feet`. `before`: how far along
    /// it something else is met (m).
    pub fn meant(&self, eye: Vec3, ray: Vec3, feet: Vec3, before: f32) -> Option<Meant<'_>> {
        let in_reach = |r: &Row, p: &Place| {
            let wide = r.foot[0].max(r.foot[1]) * p.scale;
            p.position.distance(feet) <= (REACH_M + wide).min(crate::host::LOOT_RANGE_M + 1.)
        };
        let all = self.rows.iter().flat_map(|r| r.places.iter().filter(move |p| in_reach(r, p)).map(move |p| (r, p)));
        // (What stops the ray may be the thing's own body, behind the front of this box.)
        let met = all.filter_map(|(r, p)| r.met(p, eye, ray).filter(|d| *d <= before + SLACK_M).map(|d| (d, r, p)));
        let (_, r, p) = met.min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some(Meant { thing: r.gives.thing, at: p.position.to_array(), label: &r.gives.label })
    }

    /// Somebody tried the `thing` at `at`.
    pub fn stir(&mut self, thing: Thing, at: [f32; 3]) {
        let at = Vec3::from_array(at);
        let all = self.rows.iter().enumerate().filter(|(_, r)| r.gives.thing == thing);
        let places = all.flat_map(|(row, r)| r.places.iter().enumerate().map(move |(at, p)| (row, at, p.position)));
        let near = places.map(|(row, k, p)| (p.distance(at), row, k)).min_by(|a, b| a.0.total_cmp(&b.0));
        // (A guest may be far away, where that dungeon does not stand.)
        let Some((_, row, at)) = near.filter(|n| n.0 < 0.5) else { return };
        if !self.stirred.iter().any(|s| (s.row, s.at) == (row, at)) {
            self.stirred.push(Stirred { row, at, since_s: 0. });
        }
    }

    /// Every frame.
    pub fn update(&mut self, world: &mut World, dt: f32) -> EngineResult<()> {
        for s in &mut self.stirred {
            s.since_s += dt;
        }
        let moved: BTreeSet<usize> = self.stirred.iter().map(|s| s.row).collect();
        for row in moved {
            let r = &self.rows[row];
            let mut places = r.places.clone();
            for s in self.stirred.iter().filter(|s| s.row == row) {
                places[s.at] = given(&r.gives, r.places[s.at], s.since_s);
            }
            for id in &r.drawn {
                world.set_lod_places(*id, &places)?;
            }
        }
        let rows = &self.rows;
        self.stirred.retain(|s| s.since_s < rows[s.row].gives.seconds);
        Ok(())
    }
}

/// The place of a thing `since_s` after somebody tried it: it gives, and goes back.
fn given(g: &Gives, at: Place, since_s: f32) -> Place {
    let t = since_s / g.seconds;
    let out = ease::smoothstep(0., GIVES, t) * (1. - ease::smoothstep(HOLDS, 1., t));
    at.with_yaw_deg(at.yaw_degrees + g.turn_deg * out).with_pitch_deg(at.pitch_degrees + g.tip_deg * out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn torches() -> Things {
        let gives = Gives { thing: Thing::Light, label: "Turn it".into(), turn_deg: 20., tip_deg: 0., seconds: 1., models: vec![] };
        let places = vec![Place::new(0., 0., 3.), Place::new(0., 0., 9.)];
        Things { rows: vec![Row { gives: gives.into(), foot: [0.2, 0.2, 2.2], places, drawn: vec![] }], stirred: vec![] }
    }

    #[test]
    fn the_pointer_means_the_thing_in_reach_that_nothing_hides() {
        let all = torches();
        let eye = Vec3::Y * 1.7;
        let at = |feet: Vec3, ray: Vec3, before: f32| all.meant(eye, ray, feet, before).map(|m| m.at);
        assert_eq!(at(Vec3::Z, Vec3::Z, 50.), Some([0., 0., 3.]));
        assert_eq!(at(Vec3::Z, Vec3::Z, 2.), None, "a wall before it");
        assert_eq!(at(Vec3::NEG_Z * 3., Vec3::Z, 50.), None, "out of reach");
        assert_eq!(at(Vec3::Z, Vec3::new(0.3, 0., 1.).normalize(), 50.), None, "beside it");
        assert_eq!(at(Vec3::Z * 8., Vec3::Z, 50.), Some([0., 0., 9.]), "past one that is out of reach");
    }

    #[test]
    fn a_thing_gives_and_stands_again_as_it_stood() {
        let mut all = torches();
        all.stir(Thing::Barrel, [0., 0., 3.]);
        all.stir(Thing::Light, [0., 0., 30.]);
        assert!(all.stirred.is_empty());
        all.stir(Thing::Light, [0., 0., 3.]);
        all.stir(Thing::Light, [0., 0., 3.]);
        assert_eq!(all.stirred.len(), 1);
        let (g, p) = (&all.rows[0].gives, all.rows[0].places[0]);
        assert_eq!(given(g, p, 0.35).yaw_degrees, 20.);
        let leaning = Gives { tip_deg: 5., ..(**g).clone() };
        assert!(given(&leaning, p, 0.35).to_matrix().transform_point3(Vec3::Y).z > p.position.z, "to its front");
        assert_eq!(given(g, p, 1.).yaw_degrees, 0.);
    }

    #[test]
    fn every_thing_of_the_list_is_a_model_of_the_game() {
        let dir = solvane_base::repo::data().join("looks/dungeons");
        for model in load(&dir).unwrap().keys() {
            assert!(solvane_base::repo::game().join("assets/props").join(model).exists(), "{model}");
        }
    }

    /// What `opened_by` names stands there, in sight of its wall: whoever tries it sees the wall go.
    /// With `-- --nocapture` it prints what else stands in sight of each wall, for whoever wants to
    /// give one an opener. `DUNGEON=<id>` takes one place.
    #[test]
    #[ignore = "slow: dresses every dungeon of the game"]
    fn what_opens_a_wall_stands_in_sight_of_it() {
        let only = crate::faults::Only::whole("DUNGEON");
        let data = solvane_base::repo::data();
        let land = crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let (mut openers, mut wrong) = (0, vec![]);
        for w in land.dungeons.iter().filter(|w| only.wants(w.id())) {
            let looks = DungeonLooks::for_warren(&data.join("looks/dungeons"), w).unwrap();
            let cave = PreparedCave::prepare(w, &looks, &|x, z| land.drawn_height(x, z), &Default::default()).unwrap();
            let things: Vec<_> = (cave.stands.iter())
                .filter_map(|(name, places)| Some((name, looks.dressing.props[name].gives.as_ref()?.thing, places)))
                .flat_map(|(name, thing, places)| places.iter().map(move |p| (name, thing, p.position)))
                .collect();
            for s in w.false_walls() {
                let out = s.rock_m.into_iter().fold(0.3, f32::max) + 0.4;
                let [x, z] = solvane_base::flat::Frame::new(s.at, s.yaw_deg).to_world([0., out]);
                let wall = Vec3::new(x, s.at[1] + 1.4, z);
                let seen = |at: Vec3| {
                    let (to, steps) = (at + Vec3::Y * 1.3, 40);
                    at.distance(wall) < 16. && (at.y - s.at[1]).abs() < 4.
                        && (0..steps).map(|i| wall.lerp(to, i as f32 / steps as f32))
                            .filter(|p| p.distance(to) > 0.7)
                            .all(|p| w.open_shut(p.to_array()) > 0.)
                };
                let near: Vec<_> = things.iter().filter(|(_, _, at)| seen(*at)).collect();
                if let Some(o) = s.opened_by {
                    openers += 1;
                    let meant = near.iter().filter(|(_, thing, at)| o.is(*thing, at.to_array())).count();
                    if meant != 1 {
                        wrong.push(format!("{} {}: {meant} things in sight of it at {:?}", w.id(), s.id, o.at));
                    }
                }
                for (name, thing, at) in near {
                    println!("NEAR|{}|{}|{thing:?}|{name}|{:.2}|{:.2}|{:.2}|{:.1}", w.id(), s.id, at.x, at.y, at.z, at.distance(wall));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        println!("{openers} walls have an opener");
    }
}
