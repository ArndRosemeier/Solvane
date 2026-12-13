//! Duskhollow's first circuit. All dimensions in metres around the map pin.
//! Local +Z leads from Fen Road through the gate and into the yard.
use crate::host::{BuiltCover, Host, Mechanism};
use engine::masonry::{Architecture, Masonry};
use engine::prelude::*;
use engine::settlement::solids::SolidBox;
use solvane_areas::continent::Continent;

mod stone;
use stone::Builder;

pub const SITE: &str = "duskhollow_keep";
const GATE: &str = "duskhollow_keep/portcullis";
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
    fires: Vec<Vec3>,
    rules: SiteRules,
}

#[derive(Clone)]
pub struct SiteRules {
    at: Vec3,
    cover: BuiltCover,
}

impl SiteRules {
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
        let mut b = Builder::new(at);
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
            rules: SiteRules { at, cover },
        })
    }

    pub fn rules(&self) -> SiteRules {
        self.rules.clone()
    }

    pub fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Gatehouse> {
        for (mesh, place) in self.pieces {
            world.place_prepared(mesh, place)?;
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
                    (corners[0] + corners[2]) * 0.5,
                    into,
                    Vec2::new(SPAN, SPRING),
                )
                .strength(0.35),
            )?;
        }
        let fittings = world.place_prepared(self.fittings, Place::new(at.x, at.y, at.z))?;
        world.set_room(fittings, Some(room))?;
        for fire in self.fires {
            world.add_lamp(Lamp::fire(fire + Vec3::Y * 0.4).range(10.).intensity(2.3))?;
            world
                .particles_mut()
                .start(ParticleEmitter::flames(fire, 0.86))?;
        }
        let open = host.mechanism_open(GATE);
        let gate = world.place_prepared(self.gate, gate_pose(at, open))?;
        world.add_body(
            gate,
            Body::kinematic().shape(BodyShape::Box(Vec3::new(SPAN * 0.5, BAR_HEIGHT * 0.5, 0.1))),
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
