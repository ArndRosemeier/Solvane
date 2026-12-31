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
    /// The way (x, z) from the middle of the room to the stretch of wall where it is seen
    /// best. Without one it takes the first free stretch, be it behind a machine.
    #[serde(default)]
    toward: Option<[f32; 2]>,
    title: String,
    body: String,
}

#[derive(engine_shelf::Keep)]
struct Plate<T> {
    floor: [f32; 3],
    normal: Vec3,
    page: Inspectable,
    face: T,
}

#[derive(engine_shelf::Keep)]
pub(super) struct Plan(Vec<Plate<([PreparedMesh; 3], Place)>>);
pub(super) struct Scene(Vec<Plate<Vec<EntityId>>>);

/// What stands at the walls and is made later than the boards: the nests of the
/// place (menders come out of a hatch in the wall) and what one reads, opens or finds.
fn taken(w: &Warren) -> EngineResult<Vec<Vec3>> {
    #[derive(serde::Deserialize)]
    struct Nests {
        nests: Vec<Nest>,
    }
    #[derive(serde::Deserialize)]
    struct Nest {
        at: [f32; 3],
    }
    let path = crate::game_root().join(format!("../data/encounters/{}.json", w.id()));
    let book: Nests = solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)?;
    let nests = book.nests.iter().map(|n| n.at);
    Ok(nests.chain(w.fittings.fixtures.iter().map(|f| f.at)).map(Vec3::from_array).collect())
}

/// So far (m) a board keeps from each of them.
const APART_M: f32 = 2.2;

fn mount(w: &Warren, Notice { piece: id, toward, .. }: &Notice, solids: &[(Place, Vec3)], taken: &[Vec3]) -> EngineResult<WallMount> {
    let Some(PieceKind::Chamber { at, size, .. }) =
        w.file().pieces.iter().find(|p| p.id == *id).map(|p| &p.kind)
    else {
        return Err(bad(format!("Missing notice chamber {id}")));
    };
    let max = size[0].max(size[2]) + 1.5;
    // Rotate through the four quadrants first, then try the gaps.
    let round = |i| (std::f32::consts::TAU * ((i * 9) % 32) as f32 / 32. + 0.7).sin_cos();
    let ways = toward.map_or_else(|| (0..32).map(round).collect(), |t| vec![Vec2::from_array(t).normalize().into()]);
    for (x, z) in ways {
        let Some(m) = w.wall_mount(*at, [x, z], EYE_M, 0.87, max) else {
            continue;
        };
        let face = Vec3::from_array(m.at);
        let at = face - Vec3::new(x, 0., z) * 1.5;
        let clear = w
            .dry_floor_below((at + Y * 1.6).to_array(), 2.)
            .is_some_and(|h| (h - at.y).abs() < 0.45);
        if clear
            && taken.iter().all(|t| t.distance(face) > APART_M)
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
    (
        Vec3::new(0., -0.5 * (EYE_M - 0.4), -0.09),
        Vec3::new(0.74, 0.5 * (EYE_M + 0.4), 0.1),
    )
}

/// A stout notice board: three planks across two posts that go down into the
/// floor, strapped with iron, the title in raised letters of pale paint. Its
/// lettering faces +Z in the plane of the origin. Wood, iron and letters come
/// apart, for a mesh has one texture: letters on the planks' own mesh wear
/// dark wood and cannot be read.
fn board(title: &str) -> EngineResult<[Mesh; 3]> {
    let mut parts = shapes(title)?;
    super::weather::wood().apply_triplanar(&mut parts[0])?;
    super::weather::metal().apply_triplanar(&mut parts[1])?;
    Ok(parts)
}

/// The wood, the iron and the letters of a board, still without a surface.
fn shapes(title: &str) -> EngineResult<[Mesh; 3]> {
    let v = Vec3::new;
    let mut wood = Mesh::new();
    for (i, tint) in [rgb(196, 148, 102), rgb(178, 136, 95), rgb(206, 159, 113)]
        .into_iter()
        .enumerate()
    {
        // The planks shrank apart and no two are of one thickness.
        let k = i as f32 - 1.;
        let thick = 0.05 + 0.004 * k;
        wood.add_box(
            v(0.012 * k, k * 0.2, -0.5 * thick),
            v(1.5 - 0.03 * k.abs(), 0.19, thick),
            tint,
        )?;
    }
    for side in [-1., 1.] {
        let post = rgb(156, 120, 84);
        let (top, foot) = (0.4, -EYE_M - 0.4);
        wood.add_box(
            v(side * 0.58, 0.5 * (top + foot), -0.108),
            v(0.115, top - foot, 0.115),
            post,
        )?;
        // A sleeper across each foot, half in the ground.
        wood.add_box(
            v(side * 0.58, -EYE_M, -0.1),
            v(0.15, 0.13, 0.56),
            rgb(146, 114, 82),
        )?;
    }
    let mut iron = Mesh::new();
    for side in [-1., 1.] {
        iron.add_box(
            v(side * 0.67, 0., -0.02),
            v(0.055, 0.56, 0.054),
            rgb(112, 119, 123),
        )?;
        for y in [-0.2, 0., 0.2] {
            iron.add_box(v(side * 0.67, y, 0.006), v(0.03, 0.03, 0.016), brass())?;
        }
    }
    let mut letters = Mesh::new();
    let title =
        Inscription::new(SignFont::Stencil, 1.16, 0.3).raised(title, 0.017, rgb(236, 220, 182))?;
    letters.append_translated(&title, -Z * 0.006)?;
    Ok([wood, iron, letters])
}

impl Plan {
    pub(super) fn prepare(w: &Warren, solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        let path = crate::game_root().join("../data/world/veridia/underways_signs.json");
        let text: Vec<Notice> =
            solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)?;
        let mut plates = Vec::new();
        let taken = taken(w)?;
        for n in text {
            let m = mount(w, &n, solids, &taken)?;
            let floor = Vec3::from_array(m.at);
            let at = place(floor + Y * EYE_M).with_yaw_deg(m.yaw_deg);
            let normal = at.to_matrix().transform_vector3(Z);
            let face = board(&n.title)?;
            let (post, half) = stand();
            solids.push((
                Place {
                    position: at.position + post,
                    ..at
                },
                half,
            ));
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
                face: (face.map(Mesh::prepare), at),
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
            let (parts, at) = p.face;
            let mut face = Vec::with_capacity(parts.len());
            for part in parts {
                let id = world.place_prepared(part, at)?;
                world.set_unseen(id, true)?;
                face.push(id);
            }
            entities.extend(&face);
            plates.push(Plate {
                face,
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
            for &part in &p.face {
                if world.is_unseen(part) != distant {
                    world.set_unseen(part, distant)?;
                }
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
    for part in shapes("Tess Reed’s Chart").unwrap() {
        assert!(engine::inside_out::find(&part.build()).is_empty());
    }
    let (at, half) = stand();
    assert!(
        (at.y - half.y + EYE_M).abs() < 0.01,
        "the collider ends at the floor"
    );
}

#[test]
#[ignore = "slow: mount every notice on the real terrain"]
fn read_directions_from_the_floor_in_front_of_each_sign() {
    let w = Warren::load(&crate::game_root().join("../data/dungeons"), super::ID).unwrap();
    let mut solids = Vec::new();
    let prep = super::Prepared::prepare(&w, &mut solids).unwrap().unwrap();
    let mut unique = std::collections::BTreeSet::new();
    let taken = taken(&w).unwrap();
    for p in prep.notices.0 {
        let here = Vec3::from_array(p.floor) + p.normal * 1.5;
        assert!(p.readable(here.to_array()));
        assert!(!p.readable((here + Y * 3.).to_array()));
        assert!(!p.readable((here - p.normal * 2.).to_array()));
        assert!(taken.iter().all(|t| t.distance(Vec3::from_array(p.floor)) > APART_M), "{}", p.page.id);
        println!("{} {:.1?}", p.page.id, p.floor);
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
