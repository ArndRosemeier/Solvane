//! From the turquoise caps to the two copper lungs of the flood engine.
//! Every district has one local casting, assembled on the land worker.
//! The table also reserves the rooms from automatic fire bowls.
use super::{anchor, bad, glow, place, weather, PieceKind, Warren, Y, Z};
use crate::towns::{
    architecture::{rib, sheet},
    landmarks::beam,
};
use engine::prelude::*;
use solvane_areas::dungeon::TownEntry;
use std::f32::consts::TAU;

mod city;
mod entries;
mod machines;
mod scatter;
mod shores;
pub(crate) use city::warder;
pub(crate) use entries::piers;
pub(crate) use scatter::dress;

pub(crate) const DEEP_ROOMS: [&str; 7] = [
    "lanterncap",
    "drive",
    "night_market",
    "net_pier",
    "anchors",
    "procession",
    "heart",
];

const X: Vec3 = Vec3::X;
const BOTH: [f32; 2] = [-1., 1.];
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn cream() -> Color {
    rgb(245, 224, 190)
}
fn marble() -> Color {
    rgb(229, 219, 206)
}
fn iron() -> Color {
    rgb(72, 62, 62)
}
fn gold() -> Color {
    rgb(243, 175, 71)
}
fn bronze() -> Color {
    rgb(184, 103, 54)
}
fn amber() -> Color {
    rgb(255, 176, 62)
}
fn blue() -> Color {
    rgb(55, 228, 213)
}
fn oak() -> Color {
    rgb(199, 148, 104)
}

fn drum(
    m: &mut Mesh,
    p: Vec3,
    axis: Vec3,
    radius: f32,
    length: f32,
    dye: Color,
) -> EngineResult<()> {
    m.append_translated(
        &Mesh::cylinder(p, axis, radius, length, 12, dye)?,
        Vec3::ZERO,
    )
}

fn radial(i: usize, count: usize) -> Vec3 {
    let (s, c) = (TAU * i as f32 / count as f32).sin_cos();
    X * c + Z * s
}

#[derive(engine_shelf::Keep)]
struct Group<T> {
    at: Place,
    outside: bool,
    items: Vec<T>,
}

impl<T> Group<T> {
    fn visible(&self, eye: Vec3) -> bool {
        let d = eye - self.at.position;
        if self.outside {
            d.y > -12. && d.length_squared() < 195. * 195.
        } else {
            eye.y < -10. && d.y.abs() < 32. && d.length_squared() < 110. * 110.
        }
    }
}

#[derive(Default, engine_shelf::Keep)]
pub(super) struct Plan {
    groups: Vec<Group<PreparedMesh>>,
    lights: Vec<Lamp>,
}

pub(super) struct Scene(Vec<Group<EntityId>>);

impl Plan {
    pub(super) fn prepare(w: &Warren, solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        let mut plan = Self::default();
        for id in DEEP_ROOMS {
            let Some(PieceKind::Chamber { at, yaw_deg, .. }) =
                w.file().pieces.iter().find(|p| p.id == id).map(|p| &p.kind)
            else {
                return Err(bad(format!("Missing Underways chamber {id}")));
            };
            let mut r = Room {
                at: place(Vec3::from_array(*at)).with_yaw_deg(*yaw_deg),
                ..Room::default()
            };
            match id {
                "lanterncap" => shores::forest(&mut r, w)?,
                "drive" => machines::drive(&mut r, w)?,
                "night_market" => shores::market(&mut r, w)?,
                "net_pier" => shores::pier(&mut r, w)?,
                "anchors" => city::towers(&mut r, w)?,
                "procession" => city::boulevard(&mut r, w)?,
                "heart" => machines::heart(&mut r, w)?,
                _ => unreachable!(),
            }
            solids.append(&mut r.stops);
            plan.add(r, false)?;
        }
        for e in w.town_entries() {
            if let Some(room) = entries::build(e)? {
                solids.extend(piers(e));
                plan.add(room, true)?;
            }
        }
        Ok(plan)
    }

    fn add(&mut self, mut r: Room, outside: bool) -> EngineResult<()> {
        self.lights.extend(r.lamps);
        let mut items = Vec::new();
        for (mut m, layer, scale) in [
            (r.stone, weather::ruin(), 2.75),
            (r.oak, weather::wood(), 2.45),
            (r.metal, weather::metal(), 1.94),
        ] {
            if m.face_count() > 0 {
                layer.apply_scaled(&mut m, scale)?;
                items.push(m.prepare());
            }
        }
        if r.light.face_count() > 0 {
            r.light.set_surface_material(glow(1.26));
            items.push(r.light.prepare());
        }
        self.groups.push(Group {
            at: r.at,
            outside,
            items,
        });
        Ok(())
    }

    pub(super) fn lamps(&self) -> impl Iterator<Item = Lamp> + '_ {
        self.lights.iter().copied()
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        entities: &mut Vec<EntityId>,
    ) -> EngineResult<Scene> {
        let mut groups = Vec::new();
        for Group {
            at,
            outside,
            items: meshes,
        } in self.groups
        {
            let mut items = Vec::new();
            for mesh in meshes {
                let id = world.place_prepared(mesh, at)?;
                world.set_unseen(id, true)?;
                world.set_casts_shadow(id, outside)?;
                entities.push(id);
                items.push(id);
            }
            groups.push(Group { at, outside, items });
        }
        Ok(Scene(groups))
    }
}

impl Scene {
    pub(super) fn sync(&self, world: &mut World) -> EngineResult<()> {
        let eye = world.camera().eye();
        for group in &self.0 {
            let show = group.visible(eye);
            if world.is_unseen(group.items[0]) == show {
                for &id in &group.items {
                    world.set_unseen(id, !show)?;
                }
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Room {
    at: Place,
    stone: Mesh,
    oak: Mesh,
    metal: Mesh,
    light: Mesh,
    stops: Vec<(Place, Vec3)>,
    lamps: Vec<Lamp>,
}

impl Room {
    fn world(&self, p: Vec3) -> Vec3 {
        self.at.to_matrix().transform_point3(p)
    }

    fn floor(&self, w: &Warren, x: f32, z: f32) -> EngineResult<Vec3> {
        let q = self.world(v(x, 2., z));
        let y = w
            .dry_floor_below(q.to_array(), 4.)
            .ok_or_else(|| bad(format!("No dry district footing below {q:?}")))?;
        Ok(v(x, y - self.at.position.y, z))
    }

    fn roof(&self, w: &Warren, p: Vec3) -> EngineResult<Vec3> {
        let from = self.world(p);
        Ok(p + Y * (anchor(w, from, from + Y * 32.)?.y - from.y))
    }

    fn solid(&mut self, centre: Vec3, size: Vec3) {
        self.stops.push((
            Place {
                position: self.world(centre),
                ..self.at
            },
            size * 0.5,
        ));
    }

    fn shine(&mut self, p: Vec3, dye: Color, power: f32, range: f32) {
        self.lamps
            .push(Lamp::point(self.world(p), dye, power, range));
    }

    // Only the larger lights need an actual lamp. The glints in between
    // are cheap pieces of the same emissive mesh, even in the market.
    fn lantern(&mut self, p: Vec3, dye: Color, r: f32) -> EngineResult<()> {
        lantern(&mut self.metal, &mut self.light, p, dye, r)
    }
}

fn lantern(metal: &mut Mesh, light: &mut Mesh, p: Vec3, dye: Color, r: f32) -> EngineResult<()> {
    drum(light, p, Y, r, 2.4 * r, dye)?;
    for s in BOTH {
        drum(metal, p + Y * s * 1.25 * r, Y, r * 1.25, 0.28 * r, gold())?;
    }
    for i in 0..4 {
        let a = p + radial(i, 4) * r;
        beam(metal, a - Y * r * 1.2, a + Y * r * 1.2, r * 0.14, iron())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
