//! Crew directions on boards of their own, each on two posts in a dry floor
//! close to a wall. Nothing is hung from the wall itself: it is drawn from
//! broken rock or old timber and never lies where a bracket would need it.
use super::{bad, place, sluice::brass, PieceKind, Warren, Y, Z};
use crate::{
    host::{interaction_distance, Avatar},
    pockets::Inspectable,
};
use engine::prelude::*;
use solvane_areas::dungeon::WallMount;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Notice {
    piece: String,
    title: String,
    body: String,
}

struct Plate<T> {
    floor: [f32; 3],
    normal: Vec3,
    page: Inspectable,
    face: T,
}

pub(super) struct Plan(Vec<Plate<(PreparedMesh, Place)>>);
pub(super) struct Scene(Vec<Plate<EntityId>>);

fn mount(w: &Warren, id: &str, solids: &[(Place, Vec3)]) -> EngineResult<WallMount> {
    let Some(PieceKind::Chamber { at, size, .. }) =
        w.file().pieces.iter().find(|p| p.id == id).map(|p| &p.kind)
    else {
        return Err(bad(format!("Missing notice chamber {id}")));
    };
    let max = size[0].max(size[2]) + 1.5;
    for i in 0..32 {
        // Rotate through the four quadrants first, then try the gaps.
        let (x, z) = (std::f32::consts::TAU * ((i * 9) % 32) as f32 / 32. + 0.7).sin_cos();
        let Some(m) = w.wall_mount(*at, [x, z], EYE_M, 0.87, max) else {
            continue;
        };
        let face = Vec3::from_array(m.at);
        let at = face - Vec3::new(x, 0., z) * 1.5;
        let clear = w
            .dry_floor_below((at + Y * 1.6).to_array(), 2.)
            .is_some_and(|h| (h - at.y).abs() < 0.45);
        if clear
            && !solids.iter().any(|(s, h)| {
                if s.position.distance_squared(at) > (h.length() + 4.).powi(2) {
                    return false;
                }
                let local = s.to_matrix().inverse();
                [face, at].iter().any(|&p| {
                    (local.transform_point3(p + Y * 1.25).abs() - *h).max_element() < 0.82
                })
            })
        {
            return Ok(m);
        }
    }
    Err(bad(format!("No dry approach to the sign at {id}")))
}

/// Middle of the lettering above the floor.
const EYE_M: f32 = 1.53;

/// Where the posts and the board stop a walker: middle, from the middle of
/// the lettering, and half size.
fn stand() -> (Vec3, Vec3) {
    (Vec3::new(0., -0.5 * (EYE_M - 0.4), -0.09), Vec3::new(0.74, 0.5 * (EYE_M + 0.4), 0.1))
}

/// A stout notice board: three planks across two posts that go down into the
/// floor, strapped with iron, the title in raised letters. Its lettering
/// faces +Z in the plane of the origin.
fn board(title: &str) -> EngineResult<Mesh> {
    let v = Vec3::new;
    let mut face = Mesh::new();
    for (i, tint) in [rgb(116, 84, 55), rgb(104, 76, 51), rgb(122, 91, 62)].into_iter().enumerate() {
        // The planks shrank apart and no two are of one thickness.
        let k = i as f32 - 1.;
        let thick = 0.05 + 0.004 * k;
        face.add_box(v(0.012 * k, k * 0.2, -0.5 * thick), v(1.5 - 0.03 * k.abs(), 0.19, thick), tint)?;
    }
    for side in [-1., 1.] {
        let post = rgb(88, 65, 44);
        let (top, foot) = (0.4, -EYE_M - 0.4);
        face.add_box(v(side * 0.58, 0.5 * (top + foot), -0.108), v(0.115, top - foot, 0.115), post)?;
        // A sleeper across each foot, half in the ground.
        face.add_box(v(side * 0.58, -EYE_M, -0.1), v(0.15, 0.13, 0.56), rgb(80, 60, 42))?;
    }
    super::weather::wood().apply_triplanar(&mut face)?;
    let mut iron = Mesh::new();
    for side in [-1., 1.] {
        iron.add_box(v(side * 0.67, 0., -0.02), v(0.055, 0.56, 0.054), rgb(74, 80, 83))?;
        for y in [-0.2, 0., 0.2] {
            iron.add_box(v(side * 0.67, y, 0.006), v(0.03, 0.03, 0.016), brass())?;
        }
    }
    super::weather::metal().apply_triplanar(&mut iron)?;
    face.append_translated(&iron, Vec3::ZERO)?;
    let title = Inscription::new(SignFont::Stencil, 1.16, 0.3).raised(title, 0.017, rgb(222, 203, 160))?;
    face.append_translated(&title, -Z * 0.006)?;
    Ok(face)
}

impl Plan {
    pub(super) fn prepare(w: &Warren, solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        let path = crate::game_root().join("../data/world/veridia/underways_signs.json");
        let text: Vec<Notice> =
            solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)?;
        let mut plates = Vec::new();
        for n in text {
            let m = mount(w, &n.piece, solids)?;
            let floor = Vec3::from_array(m.at);
            let at = place(floor + Y * EYE_M).with_yaw_deg(m.yaw_deg);
            let normal = at.to_matrix().transform_vector3(Z);
            let face = board(&n.title)?;
            let (post, half) = stand();
            solids.push((Place { position: at.position + post, ..at }, half));
            plates.push(Plate {
                floor: m.at,
                normal,
                page: Inspectable {
                    id: format!("underways/notice/{}", n.piece),
                    at: [floor.x, floor.z],
                    prompt_label: "the notice".into(),
                    title: n.title,
                    subtitle: w
                        .wing_label((floor + normal * 1.5 + Y).to_array())
                        .ok_or_else(|| bad(format!("No district at notice {}", n.piece)))?
                        .into(),
                    body: n.body,
                },
                face: (face.prepare(), at),
            });
        }
        Ok(Self(plates))
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        entities: &mut Vec<EntityId>,
    ) -> EngineResult<Scene> {
        let mut plates = Vec::new();
        for p in self.0 {
            let id = world.place_prepared(p.face.0, p.face.1)?;
            entities.push(id);
            world.set_unseen(id, true)?;
            plates.push(Plate {
                face: id,
                floor: p.floor,
                normal: p.normal,
                page: p.page,
            });
        }
        Ok(Scene(plates))
    }
}

impl<T> Plate<T> {
    fn readable(&self, feet: [f32; 3]) -> bool {
        interaction_distance(self.floor, feet) <= 3.
            && self
                .normal
                .dot(Vec3::from_array(feet) - Vec3::from_array(self.floor))
                > 0.
    }
}

impl Scene {
    pub(super) fn sync(&self, world: &mut World) -> EngineResult<()> {
        let eye = world.camera().eye();
        for p in &self.0 {
            let distant = eye.distance_squared(p.floor.into()) > 42. * 42.;
            if world.is_unseen(p.face) != distant {
                world.set_unseen(p.face, distant)?;
            }
        }
        Ok(())
    }

    pub(super) fn near(&self, observer: Option<&Avatar>) -> Option<&Inspectable> {
        let player = observer.filter(|p| p.dead_since.is_none())?;
        self.0
            .iter()
            .find(|p| p.readable(player.feet))
            .map(|p| &p.page)
    }
}

#[test]
fn a_board_is_closed_and_stands_on_its_posts() {
    let mesh = board("Tess Reed’s Chart").unwrap();
    assert!(engine::inside_out::find(&mesh.build()).is_empty());
    let (at, half) = stand();
    assert!((at.y - half.y + EYE_M).abs() < 0.01, "the collider ends at the floor");
}

#[test]
#[ignore = "slow: mount every notice on the real terrain"]
fn read_directions_from_the_floor_in_front_of_each_sign() {
    let w = Warren::load(&crate::game_root().join("../data/dungeons"), super::ID).unwrap();
    let mut solids = Vec::new();
    let prep = super::Prepared::prepare(&w, &mut solids).unwrap().unwrap();
    let mut unique = std::collections::BTreeSet::new();
    for p in prep.notices.0 {
        let here = Vec3::from_array(p.floor) + p.normal * 1.5;
        assert!(p.readable(here.to_array()));
        assert!(!p.readable((here + Y * 3.).to_array()));
        assert!(!p.readable((here - p.normal * 2.).to_array()));
        assert!(unique.insert(p.page.id));
    }
    assert!(unique.len() >= 21);
}

#[test]
fn the_marble_street_notice_follows_the_first_turn_of_the_white_stair() {
    let dir = crate::game_root().join("../data");
    let text: Vec<Notice> =
        solvane_base::files::read_json(&dir.join("world/veridia/underways_signs.json")).unwrap();
    let notice = text.iter().find(|n| n.piece == "marble_street").unwrap();
    let w = Warren::load(&dir.join("dungeons"), super::ID).unwrap();
    let piece = |id: &str| &w.file().pieces.iter().find(|p| p.id == id).unwrap().kind;
    let PieceKind::Chamber { at, .. } = piece("marble_street") else {
        panic!()
    };
    let PieceKind::Tunnel { points, .. } = piece("white_stair") else {
        panic!()
    };
    let mut path = points.iter().rev();
    assert_eq!(path.next(), Some(at));
    let west = path.next().unwrap();
    assert!(west[0] < at[0] && west[2] == at[2]);
    assert!(path.find(|p| p[2] != at[2]).unwrap()[2] < at[2]);
    assert!(notice
        .body
        .contains("west, then north to the courts and ferry"));
}
