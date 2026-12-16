//! The same approach, passages and chambers as the Warren. The yard
//! arrangement turns with the entry. Wall groups follow the actual cut rock
//! and stay clear of crossings, creatures, lights and one another.
use super::{bad, Dress, Dressing, DungeonLooks, Lights};
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::{
    dungeon::{PieceKind, Warren},
    noise::Rng,
};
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
    /// Places in metres relative to the yard centre, +Z into the hill.
    dressing: Dressing,
    /// Small groups in metres, +Z facing into the room.
    clusters: Vec<Vec<Dress>>,
    /// The last chamber's signature group.
    heart: Vec<Dress>,
}

impl DungeonLooks {
    /// Resolve a dungeon's authored or recipe dressing before loading props.
    pub fn for_warren(dir: &Path, w: &Warren) -> EngineResult<Self> {
        if let Some(h) = w.hollow() {
            let mut themes: BTreeMap<String, Recipe> =
                crate::data_file::read_json(&dir.join("hollows.json")).map_err(bad)?;
            let recipe = themes
                .remove(&h.theme)
                .ok_or_else(|| bad(format!("{}: no dressing for {}", w.id(), h.theme)))?;
            return recipe.arrange(w, h.yaw_deg);
        }
        if let Some(d) = w.delve() {
            let mut themes: BTreeMap<String, Recipe> =
                crate::data_file::read_json(&dir.join("delves.json")).map_err(bad)?;
            let recipe = themes
                .remove(&d.theme)
                .ok_or_else(|| bad(format!("{}: no delve dressing for {}", w.id(), d.theme)))?;
            return recipe.arrange(w, d.yaw_deg);
        }
        Self::load(dir, w.id())
    }
}

/// A recipe's props as (name, file), without arranging them in a warren:
/// fails when a group names a prop the dressing lacks. `file` is the looks
/// file (`hollows.json` or `delves.json`) and `theme` its entry.
#[cfg(test)]
pub(crate) fn recipe_prop_files(
    dir: &Path,
    file: &str,
    theme: &str,
) -> EngineResult<Vec<(String, String)>> {
    let mut themes: BTreeMap<String, Recipe> =
        crate::data_file::read_json(&dir.join(file)).map_err(bad)?;
    let recipe = themes
        .remove(theme)
        .ok_or_else(|| bad(format!("no dressing for {theme}")))?;
    recipe.dressing.validate()?;
    for item in recipe.clusters.iter().flatten().chain(&recipe.heart) {
        if !recipe.dressing.props.contains_key(&item.prop) {
            return Err(bad(format!("{theme}: missing prop {:?}", item.prop)));
        }
    }
    recipe
        .dressing
        .props
        .iter()
        .map(|(name, look)| {
            let rel = if look.file.is_empty() {
                prop_path(name)?.to_owned()
            } else {
                look.file.clone()
            };
            Ok((name.clone(), rel))
        })
        .collect()
}

impl Recipe {
    fn arrange(mut self, w: &Warren, yaw: f32) -> EngineResult<DungeonLooks> {
        let d = &mut self.dressing;
        d.validate()?;
        if self.clusters.is_empty()
            || self.clusters.iter().any(Vec::is_empty)
            || self.heart.is_empty()
        {
            return Err(bad(format!("{}: empty prop group", w.id())));
        }
        for item in self.clusters.iter().flatten().chain(&self.heart) {
            if !d.props.contains_key(&item.prop) {
                return Err(bad(format!("{}: missing prop {:?}", w.id(), item.prop)));
            }
        }
        let [x, _, z] = w.file().site.yard.at;
        let (sin, cos) = yaw.to_radians().sin_cos();
        for p in &mut d.places {
            let [u, v] = p.at;
            p.at = [x + u * cos + v * sin, z - u * sin + v * cos];
            p.yaw_deg += yaw;
        }
        let mut rng = Rng::new(w.file().seed ^ 0x4011_0abc);
        let mut index = rng.next_u64() as usize % self.clusters.len();
        let mut occupied: Vec<_> = w.light_spots().into_iter().map(|s| s.at).collect();
        if let Some(delve) = w.delve() {
            for fx in &delve.fixtures {
                occupied.push(fx.at);
            }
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
                        wall_group(w, id, size, set, start + angle, &occupied)
                    {
                        d.places.extend(group);
                        occupied.push(at);
                        break;
                    }
                }
            }
        }
        Ok(DungeonLooks {
            note: w.file().name.clone(),
            views: BTreeMap::new(),
            lights: self.lights,
            eye_brighter_stops: self.eye_brighter_stops,
            dressing: self.dressing,
        })
    }
}

/// A group faces inward from a point on the chamber's ellipse. A blocked
/// group moves as one so the cocoons stay together and the wagons keep
/// their cargo. Its centre also reserves space towards the other groups.
fn wall_group(
    w: &Warren,
    id: &str,
    size: [f32; 3],
    set: &[Dress],
    yaw: f32,
    occupied: &[[f32; 3]],
) -> Option<(Vec<Dress>, [f32; 3])> {
    let (sin, cos) = yaw.to_radians().sin_cos();
    // Back off from the wall a little at a time; where the wall is crowded
    // (lights, crossings) the group keeps its old place further in.
    let reach = wall_reach(w, id, [-sin, -cos]);
    (0..4)
        .filter_map(|k| reach.map(|r| r - k as f32 * 0.07))
        .chain([0.69])
        .find_map(|r| place_group(w, id, size, set, yaw, r, occupied))
}

fn place_group(
    w: &Warren,
    id: &str,
    size: [f32; 3],
    set: &[Dress],
    yaw: f32,
    reach: f32,
    occupied: &[[f32; 3]],
) -> Option<(Vec<Dress>, [f32; 3])> {
    let (sin, cos) = yaw.to_radians().sin_cos();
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
                .any(|q| (q[1] - y).abs() < 4. && (q[0] - x).hypot(q[2] - z) < 1.85)
            || in_route(w, [x, y, z])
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
    let (s, c) = yaw.to_radians().sin_cos();
    let open_at = |r: f32| {
        let (lx, lz) = (dir[0] * r * size[0], dir[1] * r * size[2]);
        w.open([mid[0] + lx * c + lz * s, floor + 0.6, mid[2] - lx * s + lz * c]) >= CLEAR_M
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
        PieceKind::Chamber { at, .. } => {
            (at[1] - y).abs() < 4. && (x - at[0]).hypot(z - at[2]) < 3.2
        }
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
        let game = Path::new(env!("CARGO_MANIFEST_DIR"));
        let themes: BTreeMap<String, Recipe> =
            crate::data_file::read_json(&game.join("../data/looks/dungeons/hollows.json")).unwrap();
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
}
