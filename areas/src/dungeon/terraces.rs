//! An earthwork with concentric steps. The terrain itself supports players,
//! cover queries, weather and wandering monsters on the open upper floors.
use super::{PieceKind, WarrenError, WarrenFile, MAX_FLOOR_GRADE};
use crate::noise::smoothstep;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Terraces {
    /// Centre of the top platform, in map metres.
    pub summit: [f32; 3],
    pub half_m: f32,
    pub tread_m: f32,
    pub rise_m: f32,
    pub steps: u8,
    /// Ground at the foot of the outer wall.
    pub foot_y: f32,
    /// Compass directions of the straight climbs, expressed as map axes.
    pub climbs: Vec<[i8; 2]>,
    pub open: Vec<String>,
    /// Galleries that emerge through an outside wall.
    pub exits: Vec<String>,
}

impl Terraces {
    pub fn radius(&self) -> f32 {
        self.half_m + self.steps as f32 * self.tread_m
    }
    pub fn run(&self) -> f32 {
        self.radius() - self.tread_m * 0.5 - self.half_m
    }
    pub fn lowest(&self) -> f32 {
        self.summit[1] - self.steps as f32 * self.rise_m
    }
    pub(super) fn check(&self, file: &WarrenFile) -> Result<(), WarrenError> {
        if !(1..=12).contains(&self.steps)
            || self.half_m < 10.
            || self.rise_m <= 0.
            || self.tread_m < 10.
            || self.foot_y >= self.lowest()
            || self.rise_m * self.steps as f32 > self.run() * MAX_FLOOR_GRADE
            || self
                .climbs
                .iter()
                .any(|a| a[0].unsigned_abs() as u16 + a[1].unsigned_abs() as u16 != 1)
        {
            return Err(WarrenError(format!(
                "{}: invalid terrace dimensions or climb",
                file.id
            )));
        }
        for id in self.open.iter().chain(&self.exits) {
            if !file.pieces.iter().any(|p| {
                &p.id == id
                    && (matches!(p.kind, PieceKind::Tunnel { .. })
                        || (self.open.contains(id) && matches!(p.kind, PieceKind::Chamber { .. })))
            }) {
                return Err(WarrenError(format!(
                    "{}: invalid terrace route {id}",
                    file.id
                )));
            }
        }
        Ok(())
    }
    pub(super) fn distance(&self, x: f32, z: f32) -> f32 {
        (x - self.summit[0]).abs().max((z - self.summit[2]).abs()) - self.radius()
    }
    pub fn height(&self, x: f32, z: f32, ground: f32) -> f32 {
        let d = self.distance(x, z);
        if d >= 68. {
            return ground;
        }
        if d > 0. {
            let foot = self.foot_y + (ground - self.foot_y) * smoothstep(34., 68., d);
            return foot + (self.lowest() - foot) * (1. - smoothstep(0., 3.5, d));
        }
        let [cx, top, cz] = self.summit;
        let r = (x - cx).abs().max((z - cz).abs());
        let step = ((r - self.half_m) / self.tread_m).max(0.);
        let mut y =
            top - self.rise_m * (step.floor() + smoothstep(0., 2.2, step.fract() * self.tread_m));
        for &[dx, dz] in &self.climbs {
            let along = (x - cx) * dx as f32 + (z - cz) * dz as f32;
            let across = ((x - cx) * dz as f32 - (z - cz) * dx as f32).abs();
            if across < 10. && along >= self.half_m {
                let ramp =
                    top - (top - self.lowest()) * ((along - self.half_m) / self.run()).min(1.);
                y += (ramp - y) * (1. - smoothstep(6., 10., across));
            }
        }
        y
    }
}
