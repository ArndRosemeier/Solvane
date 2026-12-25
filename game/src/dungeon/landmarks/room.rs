//! A room as it was really carved, asked in its own metres: x across, y up
//! from the floor, z along, turned with the room. What is laid against a
//! wall finds the wall here, whatever the room's plan.
use super::*;
use solvane_areas::dungeon::Warren;

pub(super) struct Room<'a> {
    warren: &'a Warren,
    pub(super) mid: Vec3,
    /// Half across, height, half along.
    pub(super) size: Vec3,
    yaw_deg: f32,
    /// The land's height, where the room lies open to the sky: over it is air.
    sky: Option<&'a dyn Fn(f32, f32) -> f32>,
}

impl<'a> Room<'a> {
    pub(super) fn of(warren: &'a Warren, id: &str) -> EngineResult<Self> {
        let piece = warren.file().pieces.iter().find(|p| p.id == id);
        let Some(PieceKind::Chamber {
            at, size, yaw_deg, ..
        }) = piece.map(|p| &p.kind)
        else {
            return Err(bad(format!("{}: {id:?} is not a chamber", warren.id())));
        };
        Ok(Self {
            warren,
            mid: Vec3::from_array(*at),
            size: Vec3::from_array(*size),
            yaw_deg: *yaw_deg,
            sky: None,
        })
    }

    pub(super) fn warren(&self) -> &'a Warren {
        self.warren
    }

    /// The same room under the open sky: its walls lean back over it, and
    /// end where the land does.
    pub(super) fn under_sky(mut self, land: &'a dyn Fn(f32, f32) -> f32) -> Self {
        self.sky = Some(land);
        self
    }

    pub(super) fn place(&self) -> Place {
        Place::new(self.mid.x, self.mid.y, self.mid.z).with_yaw_deg(self.yaw_deg)
    }

    /// The top of the raised rock over a point, over the room's floor.
    pub(super) fn crest(&self, p: Vec3) -> f32 {
        let v = self.place().to_matrix().transform_point3(p);
        self.warren.shape_height(v.x, v.z, f32::MIN) - self.mid.y
    }

    /// How deep in the carved air a point is (0 or less: in the rock).
    pub(super) fn air(&self, p: Vec3) -> f32 {
        let p = self.place().to_matrix().transform_point3(p);
        let carved = self.warren.open(p.to_array());
        self.sky
            .map_or(carved, |land| carved.max(p.y - land(p.x, p.z)))
    }

    /// `p` on the room's floor as the voxels draw it, if there is any there.
    pub(super) fn floor(&self, p: Vec3) -> Option<Vec3> {
        let v = self.place().to_matrix().transform_point3(p);
        let y = self.warren.drawn_floor(v.x, v.y, v.z)?;
        ((y - v.y).abs() < 0.3).then(|| p + Vec3::Y * (y - v.y))
    }

    /// Whether a passage's own floor runs within `room` metres of `p`: what
    /// stands there stands in the way.
    pub(super) fn on_a_way(&self, p: Vec3, room: f32) -> bool {
        let p = self.place().to_matrix().transform_point3(p);
        self.warren.file().pieces.iter().any(|piece| {
            let PieceKind::Tunnel { points, .. } = &piece.kind else {
                return false;
            };
            points.windows(2).any(|ends| {
                let [a, b] = [ends[0], ends[1]].map(Vec3::from_array);
                let run = b - a;
                let t = ((p - a).dot(run) / run.length_squared()).clamp(0., 1.);
                let near = a + run * t;
                (near.y - p.y).abs() < 2.5 && engine::flat::dist(near, p) < room
            })
        })
    }

    /// Where a line from `from` along `dir` meets the rock, if it does
    /// within `reach` metres.
    pub(super) fn wall(&self, from: Vec3, dir: Vec3, reach: f32) -> Option<Vec3> {
        const STEP: f32 = 0.5;
        if self.air(from) <= 0. {
            return None;
        }
        let mut air = 0.;
        while air < reach {
            if self.air(from + dir * (air + STEP)) <= 0. {
                let mut rock = air + STEP;
                for _ in 0..5 {
                    let half = (air + rock) * 0.5;
                    if self.air(from + dir * half) > 0. {
                        air = half;
                    } else {
                        rock = half;
                    }
                }
                return Some(from + dir * air);
            }
            air += STEP;
        }
        None
    }
}
