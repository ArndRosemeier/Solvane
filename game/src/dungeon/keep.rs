//! Duskhollow's first circuit. All dimensions in metres around the map pin.
//! Local +Z leads from Fen Road through the gate and into the yard.
use crate::host::{BuiltCover, Host, Mechanism};
use engine::masonry::{Architecture, Masonry};
use engine::prelude::*;
use engine::settlement::solids::SolidBox;
use solvane_areas::continent::Continent;

pub mod crypt;
mod stone;
use stone::Builder;

pub const SITE: &str = "duskhollow_keep";
const GATE: &str = "duskhollow_keep/portcullis";
const TOWER: Vec3 = Vec3::new(-15., 0., 13.5);
const ENTRY: Vec3 = Vec3::new(0., 0., -10.);
const LEVER: Vec3 = Vec3::new(3., 0., -4.25);
const SPAN: f32 = 4.;
const BAR_HEIGHT: f32 = 3.2;
const SPRING: f32 = 3.;
const PASSAGE: f32 = 5.;

#[derive(Clone, Copy)]
pub(crate) struct Site(Vec3);

impl Site {
    pub(crate) fn find(land: &Continent) -> Option<Self> {
        let [x, z] = land.map.places.iter().find(|p| p.id == SITE)?.at;
        Some(Self(Vec3::new(x, land.height(x, z), z)))
    }

    /// The road splits in front of the bars and rejoins in the yard. Paint
    /// and grass both use this footprint, including the path to the postern.
    pub(crate) fn paving(self, x: f32, z: f32) -> f32 {
        let p = Vec2::new(x - self.0.x, z - self.0.z);
        if p.x.abs() > 21. || !(-34. ..=18.).contains(&p.y) {
            return 0.;
        }
        let lane = |cx: f32, cz: f32, rx: f32, rz: f32| {
            let d = (p - Vec2::new(cx, cz)).abs() - Vec2::new(rx, rz);
            (1. - d.max_element()).clamp(0., 1.)
        };
        let axis = lane((p.y / 11.).min(0.), -9., 2.15, 23.);
        let branch = lane(-6., -15., 7., 1.45).max(lane(-12., -7.5, 1.35, 7.5));
        let yard = lane(0., 4., 14., 6.);
        // The grass pass samples the original surface, even over an excavation.
        let stairwell = lane(crypt::ENTRY_X, 3., 3., 12.);
        axis.max(branch).max(yard * 0.86).max(stairwell)
    }

    pub(crate) fn clear(self, x: f32, z: f32) -> bool {
        (x - self.0.x).abs() < 22. && (-16. ..23.).contains(&(z - self.0.z))
    }
}

/// Mutate only via Plan::prepare, then share the cover with every host.
pub struct Plan {
    at: Vec3,
    pieces: Vec<(PreparedMesh, Place)>,
    solids: Vec<(Place, Vec3)>,
    openings: Vec<[Vec3; 4]>,
    gate: PreparedMesh,
    lever: PreparedMesh,
    fittings: PreparedMesh,
    fires: Vec<(Vec3, bool)>,
    stair_doors: Vec<[Vec3; 4]>,
    rules: SiteRules,
}

#[derive(Clone)]
pub struct SiteRules {
    at: Vec3,
    cover: BuiltCover,
}

impl SiteRules {
    pub(crate) fn wonder_frame(&self) -> (Vec3, BuiltCover) {
        (self.at, self.cover.clone())
    }

    pub fn install(&self, host: &mut Host) -> Result<(), String> {
        host.install_built_cover(self.cover.clone());
        host.install_mechanism(Mechanism::barred(
            GATE,
            (self.at + ENTRY).to_array(),
            0.,
            SPAN,
            BAR_HEIGHT,
            (self.at + LEVER).to_array(),
        ))?;
        Ok(())
    }
}

impl Plan {
    pub fn prepare(land: &Continent) -> EngineResult<Self> {
        let at = Site::find(land)
            .ok_or_else(|| EngineError::InvalidValue("missing Duskhollow site".into()))?
            .0;
        let mut b = Builder::new(at)?;
        b.court()?;
        let cover = BuiltCover::new(
            b.solids
                .iter()
                .map(|(p, h)| SolidBox {
                    center: p.position.to_array().map(f64::from),
                    half: h.to_array().map(f64::from),
                    yaw_deg: p.yaw_degrees.into(),
                    pitch_deg: -f64::from(p.pitch_degrees),
                })
                .collect(),
            at.y,
        );
        Ok(Self {
            at,
            pieces: b.pieces,
            solids: b.solids,
            openings: b.openings,
            gate: stone::bars()?.prepare(),
            lever: stone::lever()?.prepare(),
            fittings: b.fittings.prepare(),
            fires: b.fires,
            stair_doors: b.stair_doors,
            rules: SiteRules { at, cover },
        })
    }

    pub fn fires(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.fires.iter().map(|f| f.0)
    }

    pub fn rules(&self) -> SiteRules {
        self.rules.clone()
    }

    pub fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Gatehouse> {
        for (mesh, place) in self.pieces {
            let lod = world.spawn_lod_prepared(vec![(mesh, 520.)])?;
            world.set_lod_places(lod, &[place])?;
        }
        for (place, half) in self.solids {
            world.add_collider_box(place, half)?;
        }
        let at = self.at;
        let room = world.add_room(Room::new(
            at + ENTRY + Vec3::new(0., 2.85, PASSAGE * 0.5),
            Vec3::new(2.4, 2.95, PASSAGE * 0.5),
        ))?;
        for corners in self.openings {
            world.add_opening(Opening::door(room, None, corners), true)?;
            let into = if corners[0].z < at.z + ENTRY.z + PASSAGE * 0.5 {
                Vec3::Z
            } else {
                -Vec3::Z
            };
            world.add_rain_breach(
                RainBreach::new(
                    (corners[0] + corners[1]) * 0.5 + Vec3::Y * (SPRING * 0.5),
                    into,
                    Vec2::new(SPAN, SPRING),
                )
                .strength(0.35),
            )?;
        }
        let fittings = world.place_prepared(self.fittings, Place::new(at.x, at.y, at.z))?;
        world.set_room(fittings, Some(room))?;
        world.add_lamp(Lamp::point(
            at + TOWER + Vec3::Y * 16.4,
            rgb(119, 181, 255),
            20.,
            9.,
        ))?;
        let stair = world.add_room(Room::new(
            at + Vec3::new(crypt::ENTRY_X, -1.7, 3.2),
            Vec3::new(2.1, 9.45, 11.15),
        ))?;
        for corners in self.stair_doors {
            world.add_opening(Opening::door(stair, None, corners), true)?;
            if corners[0].z > at.z {
                world.add_rain_breach(
                    RainBreach::new(
                        (corners[0] + corners[1]) * 0.5 + Vec3::Y * 1.35,
                        -Vec3::Z,
                        Vec2::new(3.7, 2.7),
                    )
                    .strength(0.35),
                )?;
            }
        }
        world.add_lamp(
            Lamp::point(
                at + Vec3::new(crypt::ENTRY_X, crypt::DEPTH + 2., crypt::CELL - 3.),
                rgb(154, 133, 248),
                12.,
                8.,
            )
            .shadows(false),
        )?;
        for (fire, shadow) in self.fires {
            // The high wall sconces only light the handles and immediate
            // path. Reserve shadow maps for the pair of approach braziers.
            let flame = Lamp::fire(fire + Vec3::Y * 0.4);
            world.add_lamp(if !shadow {
                flame.range(5.).intensity(7.).shadows(false)
            } else {
                flame.range(12.).intensity(13.)
            })?;
            world
                .particles_mut()
                .start(ParticleEmitter::flames(fire, 0.86))?;
        }
        let open = host.mechanism_open(GATE);
        let gate = world.place_prepared(self.gate, gate_pose(at, open))?;
        world.add_body(
            gate,
            Body::kinematic().shape(BodyShape::Box(Vec3::new(
                SPAN * 0.5,
                BAR_HEIGHT * 0.5,
                Mechanism::HALF_DEPTH,
            ))),
        )?;
        let lever = world.place_prepared(self.lever, lever_pose(at, open))?;
        Ok(Gatehouse {
            at,
            gate,
            lever,
            open,
        })
    }
}

fn gate_pose(at: Vec3, open: bool) -> Place {
    let p = at + ENTRY + Vec3::Y * (BAR_HEIGHT * 0.5 + if open { 3.55 } else { 0. });
    Place::new(p.x, p.y, p.z)
}
fn lever_pose(at: Vec3, open: bool) -> Place {
    let p = at + LEVER + Vec3::Y * 1.25;
    Place::new(p.x, p.y, p.z).with_pitch_deg(if open { 135. } else { 45. })
}

/// Mutate only via Gatehouse::sync after a host update.
pub struct Gatehouse {
    at: Vec3,
    gate: EntityId,
    lever: EntityId,
    open: bool,
}

impl Gatehouse {
    pub fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        let open = host.mechanism_open(GATE);
        if open != self.open {
            world.set_place(self.gate, gate_pose(self.at, open))?;
            world.set_place(self.lever, lever_pose(self.at, open))?;
            self.open = open;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_gate_body_moves_above_full_headroom() {
        let feet = Vec3::new(1., 6., 20.);
        let closed = gate_pose(feet, false).position;
        let open = gate_pose(feet, true).position;
        assert_eq!(closed - Vec3::Y * (BAR_HEIGHT / 2.), feet + ENTRY);
        assert!(open.y - closed.y > SPRING);
        assert_eq!((open.x, open.z), (closed.x, closed.z));
        assert!(LEVER.z > ENTRY.z + PASSAGE);
        // The procedural dressing cannot install its own colliders or gate state.
        let builder = include_str!("keep/stone.rs");
        for primitive in ["world.", "install_mechanism(", "add_collider_box("] {
            assert!(!builder.contains(primitive));
        }
    }

    #[test]
    #[ignore = "slow: builds Veridia, the masonry, visibility and walk maps"]
    fn fen_road_postern_and_portcullis_share_the_real_ground() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let plan = Plan::prepare(&land).unwrap();
        let at = plan.at;
        let eyes = |x, z| at + Vec3::new(x, 1.55, z);
        let cover = &plan.rules.cover;
        assert_eq!(plan.openings.len(), 2);
        assert_eq!(plan.stair_doors.len(), 2);
        assert!(cover.blocks(eyes(6., -14.), eyes(6., 0.)));
        assert!(!cover.blocks(eyes(0., -14.), eyes(0., 0.)));
        assert!(!cover.blocks(eyes(-12., -14.), eyes(-12., 0.)));
        assert!(cover.blocks(eyes(0., -7.), at + Vec3::new(0., 9., -7.)));
        assert!(!cover.blocks(eyes(0., 0.), at + Vec3::Y * 9.));
        let data_file = crate::wonders::WondersFile::load(&data).unwrap();
        crate::wonders::prepare(&data_file, &land.dungeons)
            .unwrap()
            .with_built_site(&data_file, &plan.rules)
            .unwrap();
        let route = [
            (0., -23.),
            (0., -15.),
            (-12., -15.),
            (-12., 0.),
            (0., 0.),
            (3., -3.1),
            (0., -3.1),
            (0., -15.),
        ];
        for pair in route.windows(2) {
            let a = eyes(pair[0].0, pair[0].1);
            let b = eyes(pair[1].0, pair[1].1);
            for i in 0..=50 {
                let p = a.lerp(b, i as f32 / 50.);
                let y = land.height(p.x, p.z);
                assert!((y - at.y).abs() < 0.35, "floor mismatch {p:?} at {y}");
                assert!(land.water_level(p.x, p.z).is_none_or(|h| h < y));
                assert!(
                    !cover.blocks(p - Vec3::Y * 1.1, p + Vec3::Y * 0.4),
                    "blocked at {p:?}"
                );
            }
        }
    }
}
