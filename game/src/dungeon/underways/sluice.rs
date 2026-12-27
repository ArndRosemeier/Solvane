//! The dry ledge beside the settling pool leads to the brass valve. The
//! float rings as the valve releases the grille. Leave the water at its
//! surveyed level and the high walk open, even on a fresh world.
use super::{bad, place, weather, ID, Y, Z};
use crate::dungeon::{add_turned_box, hoist};
use crate::host::{Host, Mechanism};
use engine::prelude::*;
use solvane_areas::dungeon::{PieceKind, Warren};
use solvane_base::flat;

#[cfg(test)]
mod tests;

pub const VALVE: &str = "underways/sluice";
pub const GRILLE: &str = "underways/grille";
const NAME: &str = "brass sluice valve";

#[derive(Clone, Copy, engine_shelf::Keep)]
struct Site {
    wheel: Vec3,
    float: Vec3,
    sill: Vec3,
    yaw: f32,
    half: Vec3,
}

impl Site {
    fn locate(w: &Warren) -> EngineResult<Self> {
        let piece = |id: &str| w.file().pieces.iter().find(|p| p.id == id).map(|p| &p.kind);
        let Some(PieceKind::Chamber { at, .. }) = piece("sluices") else {
            return Err(bad("missing sluice chamber"));
        };
        let pool = w
            .file()
            .pools
            .iter()
            .find(|p| p.id == "settling_water")
            .ok_or_else(|| bad("missing settling pool"))?;
        let Some(PieceKind::Tunnel {
            points,
            width_m,
            height_m,
            ..
        }) = piece("shelf")
        else {
            return Err(bad("missing sluice shelf"));
        };
        let [_, bend, exit, ..] = points.as_slice() else {
            return Err(bad("missing bend in the sluice shelf"));
        };
        // Face the chamber from the narrow passage beyond its bend.
        // Cut the leaf into the jambs and floor to cover the rock relief.
        let (a, b) = (Vec3::from_array(*bend), Vec3::from_array(*exit));
        let facing = a - b;
        let mut foot = Vec3::from_array(*at) + Vec3::new(2.9, 0., 2.9);
        foot.y = w
            .dry_floor_below((foot + Y).to_array(), 2.)
            .ok_or_else(|| bad("the brass valve needs a dry landing"))?;
        Ok(Self {
            wheel: foot + Y * 1.05,
            float: Vec3::new(pool.at[0] - 1.5, pool.level, pool.at[1]),
            sill: a.lerp(b, 0.2) - Y * 0.45,
            yaw: flat::yaw_of(facing),
            half: Vec3::new(
                width_m * 0.5 + 0.85,
                height_m * 0.5 + 0.6,
                Mechanism::HALF_DEPTH,
            ),
        })
    }

    fn gate(self, lift: f32) -> Place {
        place(self.sill + Y * (self.half.y + 4.5 * lift)).with_yaw_deg(self.yaw)
    }

    fn wheel_pose(self, turn: f32) -> Place {
        // Seat the hub in the pipe but let the rim clear its brass collars.
        place(self.wheel - Z * 0.1).with_roll_deg(270. * turn)
    }
}

/// A guest can operate either handle for the party. From the cooper's
/// loft the return latch works even if nobody has yet touched the valve.
pub fn install(host: &mut Host, w: &Warren) -> Result<(), String> {
    if w.id() != ID {
        return Ok(());
    }
    let s = Site::locate(w).map_err(|e| e.to_string())?;
    host.install_mechanism(
        Mechanism::key_source(
            VALVE,
            s.wheel.to_array(),
            "Turn the brass sluice valve",
            NAME,
        )
        .pulled(),
    )?;
    host.install_mechanism(
        Mechanism::progress_door(
            GRILLE,
            s.sill.to_array(),
            s.yaw,
            s.half.x * 2.,
            s.half.y * 2.,
            VALVE,
            NAME,
        )
        .opened_by_lever(NAME)
        .opens_from_behind(),
    )
}

#[derive(engine_shelf::Keep)]
pub struct Prepared {
    site: Site,
    stand: PreparedMesh,
    wheel: PreparedMesh,
    float: PreparedMesh,
    gate: PreparedMesh,
    clang: Sound,
}

impl Prepared {
    pub fn prepare(w: &Warren) -> EngineResult<Option<Self>> {
        if w.id() != ID {
            return Ok(None);
        }
        let site = Site::locate(w)?;
        Ok(Some(Self {
            site,
            stand: stand(site.float - site.wheel)?,
            wheel: wheel()?,
            float: float()?,
            gate: grille(site.half, true)?,
            clang: hoist::strike(246., 0.16)?,
        }))
    }

    pub fn spawn(self, world: &mut World, entities: &mut Vec<EntityId>) -> EngineResult<Grille> {
        let s = self.site;
        let stand = world.place_prepared(self.stand, place(s.wheel + Z * 0.3))?;
        world.add_body(
            stand,
            Body::fixed().shape(BodyShape::Box(Vec3::new(0.39, 1.07, 0.32))),
        )?;
        let wheel = world.place_prepared(self.wheel, s.wheel_pose(0.))?;
        let float = world.place_prepared(self.float, place(s.float))?;
        let gate = world.place_prepared(self.gate, s.gate(0.))?;
        world.add_body(gate, Body::kinematic().shape(BodyShape::Box(s.half)))?;
        entities.extend([stand, wheel, float, gate]);
        Ok(Grille {
            site: s,
            wheel,
            float,
            gate,
            clang: self.clang,
            synced: false,
            turn: 0.,
            lift: 0.,
        })
    }
}

pub struct Grille {
    site: Site,
    wheel: EntityId,
    float: EntityId,
    gate: EntityId,
    clang: Sound,
    synced: bool,
    turn: f32,
    lift: f32,
}

impl Grille {
    pub fn sync(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        // Load saved/replicated openings in place. Only play out changes
        // witnessed locally. Neither animation ever closes on a walker.
        let advance = |id, was: f32| {
            if !host.mechanism_open(id) {
                0.
            } else if self.synced {
                (was + dt * 1.25).min(1.)
            } else {
                1.
            }
        };
        let turn = advance(VALVE, self.turn);
        let lift = advance(GRILLE, self.lift);
        if turn != self.turn {
            world.set_place(self.wheel, self.site.wheel_pose(turn))?;
            world.set_place(self.float, place(self.site.float + Y * turn * 1.12))?;
            if self.synced && (turn * 3.).floor() > (self.turn * 3.).floor() {
                world.play_sound_at(&self.clang, self.site.float + Y);
            }
            self.turn = turn;
        }
        if lift != self.lift {
            world.set_place(self.gate, self.site.gate(lift))?;
            if self.synced && lift == 1. {
                world.play_sound_at(&self.clang, self.site.sill + Y * 3.);
            }
            self.lift = lift;
        }
        self.synced = true;
        Ok(())
    }
}

pub(super) fn casting(mut mesh: Mesh) -> EngineResult<PreparedMesh> {
    mesh.set_material_maps(weather::metal().material_maps())?;
    mesh.set_surface_material(SurfaceMaterial {
        metallic: 0.49,
        roughness: 0.52,
        ..Default::default()
    });
    Ok(mesh.prepare())
}

pub(super) fn brass() -> Color {
    rgb(246, 173, 73)
}
pub(super) fn bronze() -> Color {
    rgb(170, 95, 48)
}
pub(super) fn patina() -> Color {
    rgb(50, 93, 92)
}

// The elevated pipe runs over the wet side. Its last section guides
// the two hollow floats rising out of the settling pool.
fn stand(offset: Vec3) -> EngineResult<PreparedMesh> {
    let v = Vec3::new;
    let end = (offset - Z * 0.3).with_y(2.15);
    let mut m = Mesh::cylinder(Y * 0.41, Y, 0.23, 3.48, 12, patina())?;
    m.add_box(-Y * 1.04, [0.83, 0.42, 0.78], bronze())?;
    for y in [-0.8, -0.5, 0.48, 0.58, 1.92, 2.15] {
        m.append_translated(
            &Mesh::cylinder(Y * y, Y, 0.297, 0.095, 12, brass())?,
            Vec3::ZERO,
        )?;
    }
    let a = Y * end.y;
    let pipe = Mesh::cylinder(
        (a + end) * 0.5,
        end - a,
        0.15,
        end.distance(a),
        12,
        bronze(),
    )?;
    m.append_translated(&pipe, Vec3::ZERO)?;
    for point in [a, end] {
        m.append_translated(&Mesh::ball(point, 0.24, brass())?, Vec3::ZERO)?;
    }
    let stem = Mesh::cylinder(end - Y * 2., Y, 0.068, 4., 8, bronze())?;
    m.append_translated(&stem, Vec3::ZERO)?;
    for i in 0..3 {
        m.add_box(
            end - Y * (1.14 + i as f32 * 0.37),
            v(0.22, 0.09, 0.22),
            brass(),
        )?;
    }
    casting(m)
}

fn wheel() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::cylinder(Z * 0.1, Z, 0.18, 0.5, 12, bronze())?;
    for i in 0..24 {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 24.).sin_cos();
        let r = Vec3::new(c, s, 0.);
        let axes = [r, Z.cross(r), Z];
        add_turned_box(
            &mut m,
            r * 0.78,
            axes,
            Vec3::new(0.07, 0.114, 0.076),
            brass(),
        )?;
        if i % 4 == 0 {
            add_turned_box(
                &mut m,
                r * 0.43,
                axes,
                Vec3::new(0.33, 0.05, 0.054),
                bronze(),
            )?;
            m.add_box(r * 0.775 - Z * 0.08, Vec3::splat(0.094), patina())?;
        }
    }
    let crank = Mesh::cylinder(Vec3::new(0.78, 0., -0.2), Z, 0.06, 0.36, 10, bronze())?;
    m.append_translated(&crank, Vec3::ZERO)?;
    casting(m)
}

fn float() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::ball(Vec3::ZERO, 0.36, brass())?;
    for y in [0., 0.65] {
        let cup = Mesh::cylinder(Y * y, Y, 0.32, 0.42, 12, bronze())?;
        m.append_translated(&cup, Vec3::ZERO)?;
        for rim in [-0.19, 0.19] {
            let band = Mesh::cylinder(Y * (y + rim), Y, 0.36, 0.078, 12, brass())?;
            m.append_translated(&band, Vec3::ZERO)?;
        }
    }
    casting(m)
}

pub(super) fn grille(half: Vec3, opaque: bool) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let w = half.x * 2.;
    // Dark backing behind the ribs stops sight on both sides, matching
    // the host's opaque progress door. Bright straps mark its lifting edge.
    if opaque {
        // Recess all four edges behind the ribs and straps.
        m.add_box(Vec3::ZERO, [w - 0.04, half.y * 2. - 0.04, 0.06], patina())?;
    }
    let count = (w / 0.32).ceil() as usize;
    for i in 0..count {
        let x = w * ((i as f32 + 0.5) / count as f32 - 0.5);
        let color = if i % 3 == 0 { bronze() } else { brass() };
        m.add_box(Vec3::X * x, [0.115, half.y * 2., 0.15], color)?;
    }
    for y in [0.65, 1.8, 3.7, 4.65] {
        m.add_box(Y * (y - half.y), [w, 0.18, 0.2], bronze())?;
        for i in -5..=5 {
            m.add_box(
                Vec3::new(i as f32 * 0.58, y - half.y, 0.),
                [0.1, 0.1, 0.235],
                brass(),
            )?;
        }
    }
    let hub = Y * (1.8 - half.y);
    for (r, d, color) in [
        (0.56, 0.24, brass()),
        (0.44, 0.27, patina()),
        (0.19, 0.32, brass()),
    ] {
        m.append_translated(&Mesh::cylinder(hub, Z, r, d, 12, color)?, Vec3::ZERO)?;
    }
    casting(m)
}
