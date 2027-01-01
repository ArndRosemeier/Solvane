//! The same approach, passages and chambers as the Warren. The yard
//! arrangement turns with the entry. Wall groups follow the actual cut rock
//! and stay clear of crossings, creatures, lights and one another.
use super::{bad, webs, Dress, Dressing, DungeonLooks, Lights, PropLook};
use crate::encounters::Camp;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::{
    dungeon::{PieceKind, Warren},
    noise::Rng,
};
use solvane_base::flat::{self, Frame};
use std::collections::BTreeMap;
use std::path::Path;

pub(super) fn prop_path(key: &str) -> EngineResult<&'static str> {
    crate::habitat_pockets::HABITAT_PROP_FILES
        .iter()
        .chain(crate::pockets::POCKET_PROP_FILES)
        .find_map(|&(name, rel)| (name == key).then_some(rel))
        .ok_or_else(|| bad(format!("unknown pocket prop {key:?}")))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipe {
    lights: Lights,
    eye_brighter_stops: f32,
    #[serde(default)]
    eye_compensation_stops: f32,
    gloom: super::gloom::Gloom,
    /// Places in metres relative to the yard centre, +Z into the hill.
    dressing: Dressing,
    /// Small groups in metres, +Z facing into the room.
    clusters: Vec<Vec<Dress>>,
    /// The last chamber's signature group.
    heart: Vec<Dress>,
}

/// What one hollow burns and how its air looks, where it differs from its
/// theme's (`hollow_lights.json`, by hollow): no two of a theme are lit alike.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnLight {
    lights: Lights,
    #[serde(default)]
    eye_compensation_stops: f32,
    gloom: super::gloom::Gloom,
    /// Its standing light by the walls and the big one of a room, for the
    /// theme's.
    #[serde(default)]
    torch: Option<PropLook>,
    #[serde(default)]
    brazier: Option<PropLook>,
}

impl DungeonLooks {
    /// Resolve a dungeon's authored or recipe dressing before loading props.
    pub fn for_warren(dir: &Path, w: &Warren) -> EngineResult<Self> {
        let mut looks = Self::dressed(dir, w)?;
        looks.stone = Some(crate::cave_litter::Stones::load(dir, w)?);
        let feet: BTreeMap<String, [f32; 3]> =
            solvane_base::files::read_json(&dir.join("feet.json")).map_err(bad)?;
        let gives = super::things::load(dir)?;
        for (name, look) in &mut looks.dressing.props {
            let file = if look.file.is_empty() { prop_path(name)? } else { &look.file };
            let foot = feet
                .get(file)
                .ok_or_else(|| bad(format!("feet.json has no {file}: run python3 tools/prop_feet.py")))?;
            look.foot_m = Some(*foot);
            look.gives = gives.get(file).cloned();
        }
        Ok(looks)
    }

    fn dressed(dir: &Path, w: &Warren) -> EngineResult<Self> {
        // A cave with a file of its own keeps its theme's look until it has one.
        let of_theme = w.rolled() || !dir.join(format!("{}.json", w.id())).exists();
        if let Some(h) = w.hollow().filter(|_| of_theme) {
            let mut themes: BTreeMap<String, Recipe> =
                solvane_base::files::read_json(&dir.join("hollows.json")).map_err(bad)?;
            let recipe = themes
                .remove(&h.theme)
                .ok_or_else(|| bad(format!("{}: no dressing for {}", w.id(), h.theme)))?;
            return recipe.with_own_light(dir, w.id())?.arrange(w, h.yaw_deg);
        }
        if let Some(d) = w.delve().filter(|_| of_theme) {
            return Recipe::delve(dir, &d.theme)?.arrange(w, d.yaw_deg);
        }
        let mut looks = Self::load(dir, w.id())?;
        if !looks.dressing.clusters.is_empty() {
            let camps = crate::encounters::EncountersFile::place(&dir.join("../.."), w.id())
                .map_err(|e| bad(e.to_string()))?;
            along_walls(w, &mut looks, &camps)?;
        }
        if w.id() == super::underways::ID {
            super::underways::deep::dress(w, &mut looks.dressing);
        }
        Ok(looks)
    }
}

#[cfg(test)]
pub(super) fn delve_props(dir: &Path, theme: &str) -> EngineResult<Dressing> {
    let recipe = Recipe::delve(dir, theme)?;
    recipe.validate(theme)?;
    Ok(recipe.dressing)
}

impl Recipe {
    fn with_own_light(mut self, dir: &Path, id: &str) -> EngineResult<Self> {
        let mut all: BTreeMap<String, OwnLight> =
            solvane_base::files::read_json(&dir.join("hollow_lights.json")).map_err(bad)?;
        let own = all
            .remove(id)
            .ok_or_else(|| bad(format!("hollow_lights.json: no light for {id}")))?;
        self.lights = own.lights;
        self.gloom = own.gloom;
        self.eye_compensation_stops = own.eye_compensation_stops;
        let d = &mut self.dressing;
        for (key, look) in [(&d.torch, own.torch), (&d.brazier, own.brazier)] {
            if let Some(look) = look {
                d.props.insert(key.clone(), look);
            }
        }
        Ok(self)
    }

    fn delve(dir: &Path, theme: &str) -> EngineResult<Self> {
        let mut themes: BTreeMap<String, Self> =
            solvane_base::files::read_json(&dir.join("delves.json")).map_err(bad)?;
        themes
            .remove(theme)
            .ok_or_else(|| bad(format!("no delve dressing for {theme}")))
    }

    fn validate(&self, id: &str) -> EngineResult<()> {
        let d = &self.dressing;
        d.validate()?;
        if self.clusters.is_empty()
            || self.clusters.iter().any(Vec::is_empty)
            || self.heart.is_empty()
        {
            return Err(bad(format!("{id}: empty prop group")));
        }
        for item in self.clusters.iter().flatten().chain(&self.heart) {
            if !d.props.contains_key(&item.prop) {
                return Err(bad(format!("{id}: missing prop {:?}", item.prop)));
            }
        }
        Ok(())
    }

    fn arrange(mut self, w: &Warren, yaw: f32) -> EngineResult<DungeonLooks> {
        self.validate(w.id())?;
        let d = &mut self.dressing;
        let [x, _, z] = w.file().site.yard.at;
        let yard = Frame::new([x, z], yaw);
        for p in &mut d.places {
            p.at = yard.to_world(p.at);
            p.yaw_deg += yaw;
        }
        let mut rng = Rng::new(w.file().seed ^ 0x4011_0abc);
        let mut index = rng.next_u64() as usize % self.clusters.len();
        let mut occupied = lit(w);
        if let Some(delve) = w.delve() {
            occupied.extend(delve.fixtures.iter().map(|fx| (fx.at, BERTH_M)));
        }
        let mut rooms = w
            .file()
            .pieces
            .iter()
            .filter_map(|p| match &p.kind {
                PieceKind::Chamber { size, .. } => Some((&p.id, *size)),
                _ => None,
            })
            .peekable();
        while let Some((id, size)) = rooms.next() {
            // Different landmarks on opposite sides. Try the special group
            // first while there is still space in the final chamber.
            let phase = rng.range([0., 360.]);
            for side in 0..2 {
                let set = if side == 0 && rooms.peek().is_none() {
                    &self.heart
                } else {
                    let set = &self.clusters[index];
                    index = (index + 1) % self.clusters.len();
                    set
                };
                let start = phase + 180. * side as f32;
                for angle in [
                    0., 30., -30., 60., -60., 90., -90., 120., -120., 150., -150., 180.,
                ] {
                    if let Some((group, at)) =
                        wall_group(w, id, size, set, start + angle, &occupied, &d.props)
                    {
                        d.places.extend(group);
                        occupied.push((at, BERTH_M));
                        break;
                    }
                }
            }
        }
        Ok(DungeonLooks {
            hoist: None,
            tide_mill: None,
            entrance_style: Default::default(),
            note: w.file().name.clone(),
            views: BTreeMap::new(),
            landmarks: Vec::new(),
            lights: self.lights,
            eye_brighter_stops: self.eye_brighter_stops,
            eye_compensation_stops: self.eye_compensation_stops,
            gloom: self.gloom,
            mists: vec![],
            dressing: self.dressing,
            stone: None,
        })
    }
}

/// How far a group keeps from lights, fixtures and other groups, m.
pub(super) const BERTH_M: f32 = 1.85;
/// How far a prop keeps from where a creature stands or walks its round.
const STAND_M: f32 = 2.2;
/// And from the middle of a set piece.
const SET_PIECE_M: f32 = 6.5;
/// One group to about so much wall, and never more of them in one hall.
const WALL_EACH_M: f32 = 17.;
const MOST_GROUPS: usize = 6;

pub(super) fn lit(w: &Warren) -> Vec<([f32; 3], f32)> {
    w.light_spots()
        .into_iter()
        .map(|s| (s.at, BERTH_M))
        .collect()
}

/// Where the creatures of a camp stand, and the round its patrol walks.
fn lived_in(camp: &Camp, occupied: &mut Vec<([f32; 3], f32)>) {
    let at = |p: [f32; 2], y: f32| [camp.at[0] + p[0], y, camp.at[1] + p[1]];
    if let Some(y) = camp.y {
        occupied.extend(camp.mobs.iter().map(|m| (at(m.at, y), STAND_M)));
    }
    let Some((walk, floors)) = camp
        .patrol
        .as_ref()
        .and_then(|p| Some((p, p.floors.as_ref()?)))
    else {
        return;
    };
    let points: Vec<_> = walk
        .route
        .iter()
        .zip(floors)
        .map(|(q, y)| Vec3::from_array(at(*q, *y)))
        .collect();
    for leg in points.windows(2) {
        let steps = (leg[0].distance(leg[1]) / STAND_M).ceil().max(1.) as usize;
        occupied.extend((0..=steps).map(|i| {
            (
                leg[0].lerp(leg[1], i as f32 / steps as f32).to_array(),
                STAND_M,
            )
        }));
    }
}

/// Kept free of dressing round a bridge, past the width of its lava.
const BRIDGE_CLEAR_M: f32 = 12.;

/// An authored dungeon's groups along the walls of its chambers: what its
/// people stored, broke or left there. The hand-placed pieces, the set
/// pieces, the gates, the ways through and whoever lives here stay clear.
fn along_walls(w: &Warren, looks: &mut DungeonLooks, camps: &[Camp]) -> EngineResult<()> {
    let clusters = std::mem::take(&mut looks.dressing.clusters);
    let file = w.file();
    let mut occupied = lit(w);
    // Altars, chests and levers.
    occupied.extend(w.fittings.fixtures.iter().map(|fx| (fx.at, BERTH_M)));
    for camp in camps {
        lived_in(camp, &mut occupied);
    }
    for s in &looks.landmarks {
        occupied.push((s.stands(w)?, SET_PIECE_M));
    }
    for d in &looks.dressing.places {
        if let Some(c) = &d.chamber {
            occupied.push((w.chamber_spot(c, d.at).map_err(bad)?.0, BERTH_M));
        }
    }
    occupied.extend(
        file.gates
            .iter()
            .flat_map(|g| [(g.outside.at, 5.), (g.inside.at, 5.)]),
    );
    // The way onto a bridge over lava, and the sight of it.
    occupied.extend(w.lava().iter().flat_map(|l| {
        (l.run.bridges.iter()).map(|b| (l.at(b.at_m).0, l.run.width_m + BRIDGE_CLEAR_M))
    }));
    let mut rng = Rng::new(file.seed ^ 0xa10e_3a11);
    let mut index = rng.next_u64() as usize % clusters.len();
    for p in &file.pieces {
        let PieceKind::Chamber { size, .. } = &p.kind else {
            continue;
        };
        if looks.dressing.bare.contains(&p.id) {
            continue;
        }
        let round = std::f32::consts::PI * (size[0] + size[2]);
        let groups = ((round / WALL_EACH_M) as usize).clamp(1, MOST_GROUPS);
        let phase = rng.range([0., 360.]);
        for k in 0..groups {
            let start = phase + (k as f32 + rng.range([-0.2, 0.2])) * 360. / groups as f32;
            let set = &clusters[index];
            for turn in [0., 14., -14., 28., -28.] {
                let props = &looks.dressing.props;
                if let Some((group, at)) =
                    wall_group(w, &p.id, *size, set, start + turn, &occupied, props)
                {
                    looks.dressing.places.extend(group);
                    occupied.push((at, BERTH_M));
                    index = (index + 1) % clusters.len();
                    break;
                }
            }
        }
    }
    Ok(())
}

/// A group faces inward from a point on the chamber's ellipse. A blocked
/// group moves as one so the cocoons stay together and the wagons keep
/// their cargo. Its centre also reserves space towards the other groups.
/// A web that finds no rock for all its ends moves its group on, too: it
/// would be left out when the room is dressed.
pub(super) fn wall_group(
    w: &Warren,
    id: &str,
    size: [f32; 3],
    set: &[Dress],
    yaw: f32,
    occupied: &[([f32; 3], f32)],
    props: &BTreeMap<String, PropLook>,
) -> Option<(Vec<Dress>, [f32; 3])> {
    let [sin, cos] = flat::toward(yaw);
    // Back off from the wall a little at a time; where the wall is crowded
    // (lights, crossings) the group keeps its old place further in.
    let reach = wall_reach(w, id, [-sin, -cos]);
    (0..4)
        .filter_map(|k| reach.map(|r| r - k as f32 * 0.07))
        .chain([0.69])
        .find_map(|r| {
            place_group(w, id, size, set, yaw, r, occupied)
                .filter(|(group, _)| group.iter().all(|d| webs::hold(w, d, props)))
        })
}

fn place_group(
    w: &Warren,
    id: &str,
    size: [f32; 3],
    set: &[Dress],
    yaw: f32,
    reach: f32,
    occupied: &[([f32; 3], f32)],
) -> Option<(Vec<Dress>, [f32; 3])> {
    let [sin, cos] = flat::toward(yaw);
    let mut group = Vec::new();
    let mut center = None;
    for d in set {
        let [u, v] = d.at;
        let point = [
            -sin * reach + (cos * u + sin * v) / size[0],
            -cos * reach + (cos * v - sin * u) / size[2],
        ];
        let ([x, y, z], _) = w.chamber_spot(id, point).ok()?;
        if w.open([x, y + 1., z]) < 0.2
            || occupied
                .iter()
                .any(|(q, berth)| (q[1] - y).abs() < 4. && flat::dist(*q, [x, y, z]) < *berth)
            || in_route(w, [x, y, z])
            || w.by_lava(x, y, z, 1.2)
        {
            return None;
        }
        center.get_or_insert([x, y, z]);
        group.push(Dress {
            at: point,
            yaw_deg: yaw + d.yaw_deg,
            chamber: Some(id.to_owned()),
            ..d.clone()
        });
    }
    Some((group, center?))
}

/// How far out along `dir` (in the chamber's own unit radii) a group's
/// back row stands: just clear of the actual cut rock, so things meant to
/// lean on a wall don't stand alone in the middle of the floor. It walks
/// out from the middle, so a bay or lobe beyond the planned outline takes
/// the group to its own far wall.
fn wall_reach(w: &Warren, id: &str, dir: [f32; 2]) -> Option<f32> {
    const CLEAR_M: f32 = 0.7;
    let (mid, size, yaw, lobes) = w.file().pieces.iter().find_map(|p| match &p.kind {
        PieceKind::Chamber {
            at,
            size,
            yaw_deg,
            lobes,
            ..
        } if p.id == id => Some((*at, *size, *yaw_deg, lobes)),
        _ => None,
    })?;
    // As far as the room reaches in plan, in unit radii (plus a margin).
    let reach_m = lobes
        .iter()
        .map(|l| l.at[0].hypot(l.at[1]) + l.size[0].max(l.size[2]))
        .fold(size[0].max(size[2]), f32::max);
    let last = reach_m / size[0].min(size[2]) + 0.3;
    // The probe height over the room's own floor: one floor search, then
    // only the cheap carved-air test along the ray.
    let ([_, floor, _], _) = w.chamber_spot(id, [0., 0.]).ok()?;
    let frame = Frame::new(mid, yaw);
    let open_at = |r: f32| {
        let [x, z] = frame.to_world([dir[0] * r * size[0], dir[1] * r * size[2]]);
        w.open([x, floor + 0.6, z]) >= CLEAR_M
    };
    // Rock thinner than a pillar is passed over: a pillar stands in the
    // room, the wall is behind it.
    const PILLAR_M: f32 = 4.0;
    let step = 0.05f32;
    let hop = (PILLAR_M / size[0].min(size[2]) / step).ceil() as usize;
    let mut r = 0.35f32;
    if !open_at(r) {
        return None;
    }
    let mut probe = r;
    while probe + step <= last {
        probe += step;
        if open_at(probe) {
            r = probe;
        } else if !(1..=hop)
            .map(|k| probe + k as f32 * step)
            .any(|q| q <= last && open_at(q))
        {
            break;
        }
    }
    Some(r)
}

pub(crate) fn in_route(w: &Warren, [x, y, z]: [f32; 3]) -> bool {
    w.file().pieces.iter().any(|p| match &p.kind {
        PieceKind::Tunnel { points, .. } => points.windows(2).any(|line| {
            let [a, b, c] = line[0];
            let dx = line[1][0] - a;
            let dz = line[1][2] - c;
            let t = (((x - a) * dx + (z - c) * dz) / (dx * dx + dz * dz).max(0.001)).clamp(0., 1.);
            (y - (b + (line[1][1] - b) * t)).abs() < 4.
                && (x - a - t * dx).hypot(z - c - t * dz) < 3.2
        }),
        PieceKind::Chamber { at, .. } => (at[1] - y).abs() < 4. && flat::dist([x, z], at) < 3.2,
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hollow_dressing_respects_turns_and_the_open_path() {
        let w = Warren::new(serde_json::from_value(serde_json::json!({
            "id":"a", "name":"Test", "place":"a", "seed":17,
            "site":{
                "gorge":{"from":[-24,0,0],"to":[0,0,0],"width_m":[8,9],"wall_steep":2.5},
                "yard":{"at":[0,0,0],"radius_m":5,"wall_steep":2.5}
            },
            "pieces":[
                {"id":"mouth","kind":"tunnel","points":[[3,0,0],[36,0,0]],"width_m":8.5,"height_m":6},
                {"id":"room_0","kind":"chamber","at":[36,0,0],"size":[9,7,9],"yaw_deg":77,"pillars":[]}
            ]
        })).unwrap()).unwrap();
        let game = solvane_base::repo::game();
        let themes: BTreeMap<String, Recipe> =
            solvane_base::files::read_json(&game.join("../data/looks/dungeons/hollows.json"))
                .unwrap();
        for key in ["mine", "web", "barrow", "den"] {
            assert!(themes.contains_key(key));
        }
        for (theme, recipe) in themes {
            let heart = recipe.heart[0].prop.clone();
            let d = recipe.arrange(&w, 90.).unwrap().dressing;
            for (name, look) in &d.props {
                let file = if look.file.is_empty() {
                    prop_path(name).unwrap()
                } else {
                    &look.file
                };
                assert!(
                    game.join("assets/props").join(file).is_file(),
                    "{theme}: {name}"
                );
            }
            assert!(
                d.places
                    .iter()
                    .any(|p| p.chamber.is_some() && p.prop == heart),
                "{theme}"
            );
            for p in &d.places {
                if let Some(c) = &p.chamber {
                    let ([x, _, z], _) = w.chamber_spot(c, p.at).unwrap();
                    assert!(
                        (x - 36.).hypot(z) > 3.15 && (x > 36. || z.abs() > 3.15),
                        "{theme}: {p:?}"
                    );
                } else {
                    assert!(p.at[1].abs() > 2., "{theme}: {p:?}");
                }
            }
        }
        let game_setup = concat!(include_str!("../main.rs"), include_str!("../play_loop.rs"));
        assert!(game_setup.contains("DungeonLooks::for_warren("));
        assert!(!game_setup.contains("DungeonLooks::load("));
    }

    #[test]
    fn groups_line_a_hall_and_leave_bare_rooms_bare() {
        let room = |id: &str, x: f32| serde_json::json!({"id":id,"kind":"chamber","at":[x,0,0],"size":[16,9,16],"pillars":[]});
        let w = Warren::new(serde_json::from_value(serde_json::json!({
            "id":"a", "name":"Test", "place":"a", "seed":5,
            "site":{
                "gorge":{"from":[-24,0,0],"to":[0,0,0],"width_m":[8,9],"wall_steep":2.5},
                "yard":{"at":[0,0,0],"radius_m":5,"wall_steep":2.5}
            },
            "pieces":[
                {"id":"mouth","kind":"tunnel","points":[[3,0,0],[36,0,0]],"width_m":8.5,"height_m":6},
                {"id":"way","kind":"tunnel","points":[[36,0,0],[86,0,0]],"width_m":8.5,"height_m":6},
                room("hall", 36.), room("fight", 86.)
            ]
        })).unwrap()).unwrap();
        let dir = solvane_base::repo::game().join("../data/looks/dungeons");
        let mut looks = DungeonLooks::load(&dir, "root_maw_abyss").unwrap();
        looks.landmarks.clear();
        looks.dressing.places.clear();
        looks.dressing.bare = vec!["fight".into()];
        let camp: Camp = serde_json::from_value(serde_json::json!({
            "id": "camp", "name": "", "at": [30., 0.], "y": 0., "mobs": [{"creature": "x", "level": 1, "at": [6., 8.]}]
        }))
        .unwrap();
        along_walls(&w, &mut looks, &[camp]).unwrap();
        let d = &looks.dressing;
        assert!(d.places.len() >= 4, "{}", d.places.len());
        for p in &d.places {
            assert_eq!(p.chamber.as_deref(), Some("hall"));
            let (at, _) = w.chamber_spot("hall", p.at).unwrap();
            assert!(!in_route(&w, at), "{p:?}");
            assert!(
                flat::dist(at, [36., 0., 8.]) >= STAND_M,
                "{p:?} on a creature"
            );
        }
    }
}
