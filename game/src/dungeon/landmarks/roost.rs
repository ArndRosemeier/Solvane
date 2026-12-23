//! The Sky-Roost of Vaelryx: what dragons, their guests and the wind have
//! left on a mountain of ice. Every room is a casting at its own middle.
use super::*;
use blocks::{block, heap};
use solvane_areas::noise::{fbm2, Rng};

mod crown;
mod rooms;

fn ice() -> Color {
    rgb(196, 220, 236)
}
fn slate() -> Color {
    rgb(98, 102, 122)
}
fn bone() -> Color {
    rgb(218, 212, 198)
}
fn violet() -> Color {
    rgb(176, 128, 255)
}
fn rose() -> Color {
    rgb(255, 158, 196)
}
fn treasure() -> Color {
    rgb(255, 186, 88)
}
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// On the floor, `r` from the middle in direction `deg` (0 is +x, 90 is +z).
fn round(deg: f32, r: f32) -> Vec3 {
    let d = Vec2::from_angle(deg.to_radians()) * r;
    v(d.x, 0., d.y)
}

/// A room under construction: `m` holds rock in its stone and old ice in its
/// enamel, `gold` the hoard, `husk` skin and bone.
struct Room {
    m: Casting,
    gold: Mesh,
    husk: Mesh,
    rng: Rng,
}

pub(in crate::dungeon) fn prepare(
    w: &Warren,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<Vec<super::Bed>> {
    let (rock, frozen, skin) = (finish::carved()?, finish::old_ice()?, finish::cloth()?);
    let coins = crate::material_assets::layer(crate::land::textures_dir().join("hoard_floor"), 2.6)?;
    let mut beds = vec![];
    let yard = Vec3::from_array(w.file().site.yard.at);
    type Build = fn(&mut Room, &Warren, Vec3) -> EngineResult<()>;
    let rooms: [(&str, Build); 13] = [
        ("", rooms::mouth),
        ("moult_hall", rooms::moult_hall),
        ("honor_hall", rooms::honor_hall),
        ("aerie", rooms::aerie),
        ("first_crag", rooms::first_crag),
        ("second_crag", rooms::second_crag),
        ("egg_cave", rooms::egg_cave),
        ("two_drafts", rooms::two_drafts),
        ("frozen_gold", crown::hoard),
        ("fallen_titans", crown::fallen_titans),
        ("winter_eye", crown::winter_eye),
        ("crown_rim", crown::crown_rim),
        ("bridges", rooms::bridges),
    ];
    for (i, (id, make)) in rooms.into_iter().enumerate() {
        // The gate and the bridges are laid out from the yard.
        let p = match id {
            "" | "bridges" => yard,
            _ => Vec3::from_array(w.chamber_spot(id, [0., 0.]).map_err(bad)?.0),
        };
        let mut r = Room { m: Casting::default(), gold: Mesh::new(), husk: Mesh::new(), rng: Rng::new(w.file().seed ^ i as u64) };
        make(&mut r, w, p)?;
        let Room { m: mut casting, mut gold, mut husk, .. } = r;
        let at = Place::new(p.x, p.y, p.z);
        beds.extend(casting.beds.iter().map(|&(q, r)| (p + q, r)));
        if casting.stone.face_count() > 0 {
            rock.apply_triplanar(&mut casting.stone)?;
        }
        if casting.enamel.face_count() > 0 {
            frozen.apply_triplanar(&mut casting.enamel)?;
        }
        if gold.face_count() > 0 {
            coins.apply_triplanar(&mut gold)?;
            gold.set_surface_material(SurfaceMaterial { metallic: 0.55, roughness: 0.42, ..Default::default() });
            batches.push((gold.prepare(), vec![at]));
        }
        if husk.face_count() > 0 {
            skin.apply_triplanar(&mut husk)?;
            batches.push((husk.prepare(), vec![at]));
        }
        casting.publish(vec![at], batches, lamps, solids)?;
    }
    Ok(beds)
}

impl Room {
    /// Ice hanging from `top`, `h` long.
    fn icicle(&mut self, top: Vec3, h: f32, r: f32) -> EngineResult<()> {
        let sway = v(self.rng.range([-0.06, 0.06]), 0., self.rng.range([-0.06, 0.06])) * h;
        let seed = self.rng.range([0., 1e6]) as u64;
        spike(
            &mut self.m.enamel,
            &[(top + Y * 0.8, r * 1.25), (top - Y * h * 0.3, r * 0.72), (top - Y * h * 0.72 + sway * 0.5, r * 0.34), (top - Y * h + sway, 0.02)],
            seed,
            ice(),
        )
    }

    /// Ice grown up from the floor, broken in flat faces, that stops walkers.
    fn ice_fang(&mut self, foot: Vec3, h: f32, r: f32, lean: Vec3) -> EngineResult<()> {
        let seed = self.rng.range([0., 1e6]) as u64;
        spike(
            &mut self.m.enamel,
            &[(foot - Y * 0.9, r * 1.15), (foot + Y * h * 0.35 + lean * 0.25, r * 0.86), (foot + Y * h * 0.75 + lean * 0.7, r * 0.45), (foot + Y * h + lean, 0.05)],
            seed,
            ice(),
        )?;
        self.m.stops.push((foot + Y * h * 0.25, v(r * 0.8, h * 0.27, r * 0.8)));
        Ok(())
    }

    /// One rib of something enormous: out of the floor at `foot`, up and over
    /// towards `over`.
    fn rib_bone(&mut self, foot: Vec3, h: f32, over: Vec3, r: f32) -> EngineResult<()> {
        let out = -over * 0.22;
        root(
            &mut self.husk,
            [
                (foot - Y * 1.2, r),
                (foot + Y * h * 0.36 + out, r * 0.96),
                (foot + Y * h * 0.74 + out * 0.4, r * 0.74),
                (foot + Y * h * 0.98 + over * 0.42, r * 0.42),
                (foot + Y * h * 1.02 + over, 0.05),
            ],
            0.32,
            bone(),
        )?;
        self.m.stops.push((foot + Y * h * 0.22 + out * 0.6, v(r * 1.1, h * 0.24, r * 1.1)));
        Ok(())
    }

    /// A drift of the hoard, with enough of it solid that nobody walks
    /// through its middle.
    fn drift(&mut self, foot: Vec3, r: f32, h: f32) -> EngineResult<()> {
        let seed = self.rng.range([0., 1e6]) as u64;
        heap(&mut self.gold, foot, r, h, seed, rgb(255, 238, 206))?;
        self.m.stops.push((foot + Y * h * 0.3, v(r * 0.42, h * 0.32, r * 0.42)));
        Ok(())
    }
}
