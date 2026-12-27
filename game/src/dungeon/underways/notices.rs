//! Crew directions bolted to a dry wall on the room's own storey.
use super::{
    bad, glow, place,
    sluice::{brass, patina},
    PieceKind, Warren, Y, Z,
};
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

#[derive(engine_shelf::Keep)]
struct Plate<T> {
    floor: [f32; 3],
    normal: Vec3,
    page: Inspectable,
    face: T,
}

#[derive(engine_shelf::Keep)]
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
        let Some(m) = w.wall_mount(*at, [x, z], 1.53, 0.87, max) else {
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

impl Plan {
    pub(super) fn prepare(w: &Warren, solids: &[(Place, Vec3)]) -> EngineResult<Self> {
        let path = crate::game_root().join("../data/world/veridia/underways_signs.json");
        let text: Vec<Notice> =
            solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)?;
        let mut plates = Vec::new();
        for n in text {
            let m = mount(w, &n.piece, solids)?;
            let floor = Vec3::from_array(m.at);
            let at = place(floor + Y * 1.53).with_yaw_deg(m.yaw_deg);
            let normal = at.to_matrix().transform_vector3(Z);
            let mut face = Inscription::new(SignFont::Stencil, 1.15, 0.29).painted(
                &n.title,
                rgb(37, 34, 25),
                rgb(250, 211, 133),
            )?;
            let back = m.gap + 0.29;
            // End the wall bracket inside the brass plate, behind the lettering.
            face.add_box(-Z * (back * 0.5 + 0.068), [0.26, 0.31, back], patina())?;
            face.add_box(-Z * 0.068, [1.44, 0.55, 0.105], brass())?;
            face.add_box(-Z * 0.033, [1.37, 0.47, 0.048], patina())?;
            let mut studs = Mesh::new();
            for s in [-1., 1.] {
                studs.add_box(Vec3::X * s * 0.632, [0.04, 0.28, 0.038], rgb(255, 191, 74))?;
            }
            studs.set_surface_material(glow(1.7));
            face.append_translated(&studs, Vec3::ZERO)?;
            plates.push(Plate {
                floor: m.at,
                normal,
                page: Inspectable {
                    id: format!("underways/notice/{}", n.piece),
                    at: [floor.x, floor.z],
                    prompt_label: "the brass notice".into(),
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
            world.set_casts_shadow(id, false)?;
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
#[ignore = "slow: mount every brass notice on the real terrain"]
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
    assert!(unique.len() >= 22);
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
