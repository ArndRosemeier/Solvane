//! Laying out a camp: every stage and station says where its things stand in
//! the camp's own metres (+Z ahead, +X across), and this puts them on the
//! ground, turned with the camp, with their footprints and lights.

use super::{CampFire, CampPlan, CampProp};
use engine::prelude::*;
use engine::settlement::camp::{CampSolid, CampSpot, CampSpotKind};
use solvane_base::flat::{self, Frame};

/// How deep a thing stands in the ground unless its camp says otherwise (m).
const SINK_M: f32 = 0.04;

/// A camp being laid out.
pub(super) struct Layout<'a> {
    at: [f32; 2],
    yaw: f32,
    h_at: &'a dyn Fn(f32, f32) -> f32,
    plan: CampPlan,
    cold: bool,
}

/// Where a thing was put: its foot on the ground.
#[derive(Clone, Copy, Debug)]
pub(super) struct Foot {
    pub x: f32,
    pub ground: f32,
    pub z: f32,
}

impl Foot {
    /// The point `up` metres over it.
    pub(super) fn over(self, up: f32) -> Vec3 {
        Vec3::new(self.x, self.ground + up, self.z)
    }
}

/// A light that burns: how big its flame and its smoke are, how bright it is
/// and how far it reaches (m).
#[derive(Clone, Copy, Debug)]
pub(super) struct Burn {
    pub flame: f32,
    pub smoke: f32,
    pub intensity: f32,
    pub range: f32,
}

impl<'a> Layout<'a> {
    pub(super) fn new(at: [f32; 2], yaw: f32, h_at: &'a dyn Fn(f32, f32) -> f32) -> Self {
        Self {
            at,
            yaw,
            h_at,
            plan: CampPlan {
                centre: at.map(f64::from),
                radius: 0.0,
                own_radius: 0.0,
                spots: vec![],
                trodden: vec![],
                mud: 0.0,
                bog: false,
                fires: vec![],
                solids: vec![],
                props: vec![],
                bivouac: None,
            },
            cold: false,
        }
    }

    /// The camp's own (x, z) in the world. Only here, so that a stage can
    /// place things in no other way than through this layout.
    fn world(&self, lx: f32, lz: f32) -> (f32, f32) {
        Frame::new(self.at, self.yaw).to_world([lx, lz]).into()
    }

    /// The ground at the camp's own (x, z).
    pub(super) fn foot(&self, lx: f32, lz: f32) -> Foot {
        let (x, z) = self.world(lx, lz);
        Foot {
            x,
            ground: (self.h_at)(x, z),
            z,
        }
    }

    /// The ground (`dx`, `dz`) metres from `foot` in the world.
    pub(super) fn beside(&self, foot: Foot, dx: f32, dz: f32) -> Foot {
        let (x, z) = (foot.x + dx, foot.z + dz);
        Foot {
            x,
            ground: (self.h_at)(x, z),
            z,
        }
    }

    /// Puts a thing at the camp's own (x, z), turned `turn` degrees from the
    /// camp; `fit` finishes its place (a size, a lean, a tint).
    pub(super) fn put(
        &mut self,
        key: &'static str,
        lx: f32,
        lz: f32,
        turn: f32,
        fit: impl FnOnce(Place) -> Place,
    ) -> Foot {
        self.put_sunk(key, [lx, lz], turn, SINK_M, fit)
    }

    /// The same, `sink` metres deep in the ground.
    pub(super) fn put_sunk(
        &mut self,
        key: &'static str,
        [lx, lz]: [f32; 2],
        turn: f32,
        sink: f32,
        fit: impl FnOnce(Place) -> Place,
    ) -> Foot {
        let foot = self.foot(lx, lz);
        self.put_on(key, foot, foot.ground - sink, turn, fit)
    }

    /// The same on the lowest ground within `room` metres, so no corner of a
    /// wide thing floats.
    pub(super) fn put_low(
        &mut self,
        key: &'static str,
        [lx, lz]: [f32; 2],
        turn: f32,
        room: f32,
        sink: f32,
        fit: impl FnOnce(Place) -> Place,
    ) -> Foot {
        let foot = self.foot(lx, lz);
        let low = [(room, 0.0), (-room, 0.0), (0.0, room), (0.0, -room)]
            .iter()
            .map(|(dx, dz)| (self.h_at)(foot.x + dx, foot.z + dz))
            .fold(foot.ground, f32::min);
        self.put_on(key, foot, low - sink, turn, fit)
    }

    fn put_on(
        &mut self,
        key: &'static str,
        foot: Foot,
        y: f32,
        turn: f32,
        fit: impl FnOnce(Place) -> Place,
    ) -> Foot {
        let place = Place::new(foot.x, y, foot.z).with_yaw_deg((self.yaw + turn).rem_euclid(360.0));
        self.plan.props.push(CampProp {
            key,
            place: fit(place),
        });
        foot
    }

    /// Nobody walks through what stands at `foot`.
    pub(super) fn solid(&mut self, foot: Foot, radius: f64, height: f64) {
        self.plan.solids.push(CampSolid {
            foot: [foot.x, foot.ground, foot.z].map(f64::from),
            radius,
            height,
        });
    }

    /// A place for one of the camp's people, facing `turn` degrees from the camp.
    pub(super) fn spot(&mut self, kind: CampSpotKind, lx: f32, lz: f32, turn: f32) {
        let foot = self.foot(lx, lz);
        self.plan.spots.push(CampSpot {
            kind,
            x: foot.x as f64,
            y: foot.ground as f64,
            z: foot.z as f64,
            yaw: (self.yaw + turn).to_radians() as f64,
        });
    }

    /// Ground worn bare for `radius` metres round `foot`.
    pub(super) fn trod(&mut self, foot: Foot, radius: f64) {
        self.plan
            .trodden
            .push([foot.x as f64, foot.z as f64, radius]);
    }

    /// The camp stands in a bog: reeds grow in beds round it.
    pub(super) fn in_bog(&mut self) {
        self.plan.bog = true;
    }

    /// How much of the worn ground is mud, not dry earth (0 to 1).
    pub(super) fn muddy(&mut self, share: f32) {
        self.plan.mud = share;
    }

    /// From here on its fires burn pale and blue: a camp of the dead.
    pub(super) fn burns_cold(&mut self) {
        self.cold = true;
    }

    /// An open fire at `pos`.
    pub(super) fn fire(&mut self, pos: Vec3, burn: Burn) {
        self.light(pos, true, burn);
    }

    /// A lantern at `pos`: light without flame or smoke.
    pub(super) fn lantern(&mut self, pos: Vec3, intensity: f32, range: f32) {
        let burn = Burn {
            flame: 0.0,
            smoke: 0.0,
            intensity,
            range,
        };
        self.light(pos, false, burn);
    }

    fn light(&mut self, pos: Vec3, flames: bool, burn: Burn) {
        self.plan.fires.push(CampFire {
            pos,
            flames,
            flame_scale: burn.flame,
            smoke_scale: burn.smoke,
            intensity: burn.intensity,
            range: burn.range,
            cold: self.cold,
        });
    }

    /// Whether nothing solid so far reaches within `room` metres of the camp's own (x, z).
    pub(super) fn clear_of_things(&self, lx: f32, lz: f32, room: f32) -> bool {
        let (x, z) = self.world(lx, lz);
        let far = |s: &CampSolid| {
            flat::dist([x as f64, z as f64], [s.foot[0], s.foot[2]]) > s.radius + room as f64
        };
        self.plan.solids.iter().all(far)
    }

    /// Whether nobody's spot so far is within `room` metres of the camp's own (x, z).
    pub(super) fn clear_of_people(&self, lx: f32, lz: f32, room: f32) -> bool {
        let (x, z) = self.world(lx, lz);
        let far = |s: &CampSpot| flat::dist([x as f64, z as f64], [s.x, s.z]) > room as f64;
        self.plan.spots.iter().all(far)
    }

    /// The plan: the camp reaches `radius` metres, and wild trees and rocks
    /// keep out of `own_radius`.
    pub(super) fn done(self, radius: f64, own_radius: f64) -> CampPlan {
        CampPlan {
            radius,
            own_radius,
            ..self.plan
        }
    }
}

/// A camp's small irregularities: `jitter(span)` is within half of `span`
/// either way, the same row of numbers for the same seed.
pub(super) fn jitter(seed: u32) -> impl FnMut(f32) -> f32 {
    let mut n = seed;
    move |span| {
        n = engine::rng::lowbias32(n.wrapping_add(0x9e37_79b9));
        (n as f32 / u32::MAX as f32 - 0.5) * span
    }
}
