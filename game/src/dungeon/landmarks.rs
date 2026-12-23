//! Reusable dungeon landmarks. Each casting is made once on the land
//! worker. Both the colliders and the batched instances use its local frame.
use super::{add_turned_box, bad, glow};
use crate::towns::{
    architecture::{rib, sheet},
    landmarks::beam,
};
use engine::{
    prelude::*,
    texgen::{self, MedievalLayer},
};
use serde::Deserialize;
use solvane_areas::dungeon::{PieceKind, Warren};
use solvane_base::flat;
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

mod clock;
mod dock;
mod foundry;
pub(super) mod fang;
mod relics;
mod roots;
mod water_clock;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    chamber: String,
    /// As for dressing, offsets are fractions of the core half extents.
    #[serde(default)]
    at: [f32; 2],
    form: Form,
    #[serde(default)]
    yaw_deg: f32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Form {
    RootArch,
    SluiceArch,
    CountHouse,
    Aqueduct,
    Conks,
    Tangle,
    Stall,
    Turntable,
    Regulator,
    FurnaceOne,
    FurnaceTwo,
    FurnaceThree,
    FurnaceFour,
    Anvil,
    Forge,
    Prism,
    Dial,
    WaterClock,
    Rail,
    Eclipse,
    Pool,
    Sunrise,
    Watch,
    Arcade,
    Fangs,
    Rift,
    Mirrors,
    Standards,
    HighSeat,
    Spines,
    Hoard,
}

#[derive(Default)]
struct Casting {
    stone: Mesh,
    bronze: Mesh,
    enamel: Mesh,
    lens: Mesh,
    light: Mesh,
    stops: Vec<(Vec3, Vec3)>,
    /// Stops with a turn of their own, as local places: the yaw adds to the
    /// casting's, the pitch and roll are the box's own.
    turned: Vec<(Place, Vec3)>,
    lamps: Vec<(Vec3, Color, f32, f32)>,
}
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BOTH: [f32; 2] = [-1., 1.];
fn gold() -> Color {
    rgb(221, 152, 64)
}
fn iron() -> Color {
    rgb(66, 52, 47)
}
fn teal() -> Color {
    rgb(27, 139, 145)
}
fn warm() -> Color {
    rgb(255, 154, 52)
}
fn cold() -> Color {
    rgb(63, 226, 217)
}

impl Setting {
    fn pose(&self, w: &Warren) -> EngineResult<Place> {
        let (p, yaw) = w.chamber_spot(&self.chamber, self.at).map_err(bad)?;
        Ok(Place::new(p[0], p[1], p[2]).with_yaw_deg(yaw + 90. + self.yaw_deg))
    }
    pub(super) fn anvil(&self, w: &Warren) -> Option<EngineResult<Place>> {
        (self.form == Form::Anvil).then(|| self.pose(w))
    }
}

type Batch = Vec<(PreparedMesh, Vec<Place>)>;
type Stops = Vec<(Place, Vec3)>;

/// Portals belong to a place, independently of the bridges inside it.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntranceStyle {
    #[default]
    Processional,
    Root,
    Sluice,
    Serpent,
}

pub(super) fn prepare(
    w: &Warren,
    looks: &super::DungeonLooks,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    let mut groups = BTreeMap::<Form, Vec<Place>>::new();
    use solvane_areas::dungeon::SpanKind;
    for span in &w.file().crossings {
        match span.kind {
            SpanKind::HollowRoot => roots::crossing(span, batches, lamps, solids)?,
            SpanKind::Gallery => super::underways::gallery::build(span, batches, solids)?,
            SpanKind::Shelf => super::underways::gallery::shelf(span, batches, solids)?,
            SpanKind::Brig | SpanKind::Gantry => dock::crossing(w, span, batches, lamps, solids)?,
        }
    }
    for s in &looks.landmarks {
        groups.entry(s.form).or_default().push(s.pose(w)?);
    }
    for (i, m) in w.mouths().enumerate() {
        let at = Vec3::from_array(m.at);
        let form = match looks.entrance_style {
            EntranceStyle::Serpent => continue,
            EntranceStyle::Root => Form::RootArch,
            EntranceStyle::Sluice => Form::SluiceArch,
            EntranceStyle::Processional if i == 0 => Form::Sunrise,
            EntranceStyle::Processional => Form::Watch,
        };
        groups.entry(form).or_default().push(
            Place::new(at.x, at.y, at.z)
                .with_yaw_deg(m.yaw() + if form == Form::RootArch { 90. } else { 180. }),
        );
    }
    // A long, straight level approach earns a procession of ribs. Cut off
    // both ends before reaching the chamber floors.
    for p in &w.file().pieces {
        let PieceKind::Tunnel {
            points,
            width_m,
            height_m,
            ..
        } = &p.kind
        else {
            continue;
        };
        if *width_m < 12. || *height_m < 10. || points.len() < 4 {
            continue;
        }
        // The first and last spans run from a chamber's centre to
        // its lip. Arches there would cut through the room's fittings.
        for pair in points[1..points.len() - 1].windows(2) {
            let [a, b] = [pair[0], pair[1]].map(Vec3::from_array);
            let d = b - a;
            if d.length() < 32. || d.y.abs() > 0.01 {
                continue;
            }
            for j in 1..=3 {
                let v = a + d * (j as f32 * 0.25);
                groups
                    .entry(Form::Arcade)
                    .or_default()
                    .push(Place::new(v.x, v.y, v.z).with_yaw_deg(flat::yaw_of(d)));
            }
        }
    }
    for (form, places) in groups {
        Casting::make(form)?.publish(places, batches, lamps, solids)?;
    }
    Ok(())
}

impl Casting {
    /// Stop walkers at the box round everything in `part` (laid square to
    /// the casting's axes).
    fn solid(&mut self, part: &Mesh) {
        if let Some((lo, hi)) = part.bounds() {
            self.stops.push(((lo + hi) * 0.5, (hi - lo) * 0.5));
        }
    }
    fn make(form: Form) -> EngineResult<Self> {
        let mut m = Self::default();
        match form {
            Form::Sunrise | Form::Watch | Form::Arcade => m.gate(form)?,
            Form::Eclipse => m.orrery(1.)?,
            Form::Dial => m.orrery(0.52)?,
            Form::WaterClock => m.water_clock()?,
            Form::Rail => m.rail()?,
            Form::Forge => m.balance()?,
            Form::RootArch | Form::Conks | Form::Tangle => m.grove(form)?,
            Form::SluiceArch | Form::CountHouse | Form::Aqueduct => m.quays(form)?,
            Form::Turntable => m.turntable()?,
            Form::Regulator => m.regulator()?,
            Form::FurnaceOne => m.furnace(1)?,
            Form::FurnaceTwo => m.furnace(2)?,
            Form::FurnaceThree => m.furnace(3)?,
            Form::FurnaceFour => m.furnace(4)?,
            Form::Anvil => m.anvil()?,
            Form::Stall => m.broken()?,
            Form::Prism | Form::Pool => m.crystals(form == Form::Pool)?,
            Form::Fangs | Form::Rift => m.fangs(form == Form::Rift)?,
            Form::Mirrors => m.mirrors()?,
            Form::Standards | Form::HighSeat => m.standard(form == Form::HighSeat)?,
            Form::Spines | Form::Hoard => m.spines(form == Form::Hoard)?,
        }
        Ok(m)
    }
    fn publish(
        mut self,
        places: Vec<Place>,
        batches: &mut Batch,
        lamps: &mut Vec<Lamp>,
        solids: &mut Stops,
    ) -> EngineResult<()> {
        for p in &places {
            let world = |a| p.to_matrix().transform_point3(a);
            for (v, half) in &self.stops {
                let mut at = *p;
                at.position = world(*v);
                solids.push((at, *half));
            }
            for (local, half) in &self.turned {
                let mut at = *p;
                at.position = world(local.position);
                at.yaw_degrees += local.yaw_degrees;
                at.pitch_degrees = local.pitch_degrees;
                at.roll_degrees = local.roll_degrees;
                solids.push((at, *half));
            }
            for &(v, c, power, r) in &self.lamps {
                lamps.push(Lamp::point(world(v), c, power, r));
            }
        }
        if self.stone.face_count() > 0 && self.stone.material_maps().is_none() {
            texgen::layer(MedievalLayer::Blockwork).apply_triplanar(&mut self.stone)?;
        }
        // Keep the alloy's colour. Only the hammered normal and roughness
        // come from the iron layer, shared by every casting.
        if self.bronze.face_count() > 0 && self.bronze.material_maps().is_none() {
            self.bronze
                .set_material_maps(texgen::layer(MedievalLayer::Iron).material_maps())?;
            self.bronze.set_surface_material(SurfaceMaterial {
                metallic: 0.66,
                roughness: 0.52,
                ..Default::default()
            });
        }
        self.lens.set_surface_material(SurfaceMaterial {
            metallic: 0.96,
            roughness: 0.58,
            ..Default::default()
        });
        self.light.set_surface_material(glow(1.34));
        for mesh in [self.stone, self.bronze, self.enamel, self.light, self.lens] {
            if mesh.face_count() > 0 {
                batches.push((mesh.prepare(), places.clone()));
            }
        }
        Ok(())
    }

    fn pier(&mut self, p: Vec3, h: f32, r: f32) -> EngineResult<()> {
        self.stops
            .push((p + Y * h * 0.5, Vec3::new(r * 0.82, h * 0.5, r * 0.82)));
        for (u, v, lo, hi) in [
            (-0.15, 0.12, 1., 1.),
            (0.12, 0.25, 1., 0.74),
            (0.25, 0.83, 0.74, 0.58),
            (0.83, 0.94, 0.58, 0.87),
            (0.94, 1., 0.87, 0.87),
        ] {
            rib(
                &mut self.stone,
                [(p + Y * (h * u), r * lo), (p + Y * (h * v), r * hi)],
                rgb(119, 118, 116),
            )?;
        }
        for (t, w) in [(0.12, 1.02), (0.25, 0.76), (0.83, 0.63), (0.94, 0.9)] {
            let v = p + Y * (t * h);
            rib(
                &mut self.bronze,
                [(v - Y * 0.06, r * w), (v + Y * 0.06, r * w)],
                gold(),
            )?;
        }
        for i in 0..6 {
            let t = TAU * i as f32 / 6.;
            let d = X * t.cos() + Z * t.sin();
            beam(
                &mut self.bronze,
                p + Y * h * 0.25 + d * r * 0.715,
                p + Y * h * 0.83 + d * r * 0.56,
                r * 0.145,
                gold(),
            )?;
        }
        Ok(())
    }

    fn gate(&mut self, form: Form) -> EngineResult<()> {
        let inside = form == Form::Arcade;
        let r = if inside { 5.35 } else { 3.65 };
        let h = if inside { 5.35 } else { 3.15 };
        let tint = if form == Form::Watch { cold() } else { warm() };
        for k in BOTH {
            let v = X * (r * k);
            self.pier(v, h, 0.95)?;
            self.crystal(v + Z * 0.84 + Y * 1.52, 0.54, tint)?;
            if inside {
                continue;
            }
            let end = X * k * 6.9;
            self.pier(end, 3.8, 1.24)?;
            let orb = end + Y * 4.62;
            hoop(&mut self.bronze, orb, X, Y, 0.81, 0.074, gold())?;
            hoop(&mut self.bronze, orb, X, Z, 0.98, 0.067, gold())?;
            hoop(
                &mut self.bronze,
                orb,
                (X + Z * k).normalize(),
                Y,
                0.86,
                0.042,
                iron(),
            )?;
            jewel(&mut self.light, orb, 0.21, tint)?;
            self.banner(
                end + Y * 3.48 + Z,
                1.,
                0.86,
                if form == Form::Watch {
                    teal()
                } else {
                    rgb(114, 41, 26)
                },
            )?;
        }
        for i in 0..25 {
            let a = (i as f32 + 0.5) * PI / 25.;
            let d = X * a.cos() + Y * a.sin();
            let tangent = X * a.sin() - Y * a.cos();
            let p = Y * h + d * r;
            // The pale voussoirs stand 2 cm proud: neighbours overlap at
            // the joint, and two colours in one plane would flicker.
            let (col, depth) = if i % 3 == 0 {
                (rgb(144, 134, 119), 0.7)
            } else {
                (rgb(109, 108, 110), 0.68)
            };
            add_turned_box(
                &mut self.stone,
                p,
                [tangent, d, Z],
                Vec3::new(r * 0.061, 0.47, depth),
                col,
            )?;
            // Copper edging follows both faces of the voussoirs.
            for k in BOTH {
                let edge = p + Z * (k * 0.696) - d * 0.27;
                // Ends short of the stone's joints, so their caps stand clear.
                beam(
                    &mut self.bronze,
                    edge - tangent * (r * 0.055),
                    edge + tangent * (r * 0.055),
                    0.065,
                    gold(),
                )?;
                jewel(&mut self.bronze, p + Z * (k * 0.69), 0.085, gold())?;
            }
            if i % 4 == 0 {
                add_turned_box(
                    &mut self.bronze,
                    p,
                    [tangent, d, Z],
                    Vec3::new(0.15, 0.54, 0.73),
                    gold(),
                )?;
                jewel(&mut self.light, p + Z * 0.74, 0.095, tint)?;
            }
            if !inside && (3..22).contains(&i) && (i % 2 == 0 || form == Form::Sunrise) {
                let apex = p + d * if i % 2 == 0 { 1.76 } else { 1.08 };
                rib(
                    &mut self.bronze,
                    [(p + d * 0.34, 0.20), (apex, 0.015)],
                    gold(),
                )?;
            }
            let point = |i: usize| {
                let a = i as f32 * PI / 25.;
                Y * h + (X * a.cos() + Y * a.sin()) * (r - 0.44)
            };
            beam(&mut self.bronze, point(i), point(i + 1), 0.17, gold())?;
        }
        self.lamps.push((Y * 3. + Z * 2., tint, 3.8, 10.));
        Ok(())
    }
}
fn jewel(m: &mut Mesh, p: Vec3, r: f32, color: Color) -> EngineResult<()> {
    rib(m, [(p - Y * r, 0.01), (p, r), (p + Y * r, 0.01)], color)
}
fn hoop(m: &mut Mesh, p: Vec3, a: Vec3, b: Vec3, r: f32, w: f32, col: Color) -> EngineResult<()> {
    let n = if r > 3. { 56 } else { 24 };
    let point = |i| {
        let t = TAU * i as f32 / n as f32;
        p + (a * t.sin() + b * t.cos()) * r
    };
    for i in 0..n {
        beam(m, point(i), point(i + 1), w, col)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
