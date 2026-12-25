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

/// A step to one side, up to `m` metres.
fn round_off(rng: &mut Rng, m: f32) -> Vec3 {
    v(rng.range([-m, m]), 0., rng.range([-m, m]))
}

/// A room under construction: `m` holds rock in its stone and old ice in its
/// enamel, `gold` the hoard.
struct Room<'a> {
    w: &'a Warren,
    /// Where the room's own middle lies in the world.
    at: Vec3,
    m: Casting,
    gold: Mesh,
    husk: Mesh,
    bones: Mesh,
    snow: Mesh,
    rng: Rng,
}

pub(in crate::dungeon) fn prepare(
    w: &Warren,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<Vec<super::Bed>> {
    let (rock, frozen, skin, bone) = (
        finish::carved()?,
        finish::old_ice()?,
        finish::shed_skin()?,
        finish::old_bone()?,
    );
    let coins =
        crate::material_assets::layer(crate::land::textures_dir().join("hoard_floor"), 2.6)?;
    let drifted =
        crate::material_assets::layer(crate::land::textures_dir().join("roost_floor"), 4.)?;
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
        let mut r = Room {
            w,
            at: p,
            m: Casting::default(),
            gold: Mesh::new(),
            husk: Mesh::new(),
            bones: Mesh::new(),
            snow: Mesh::new(),
            rng: Rng::new(w.file().seed ^ i as u64),
        };
        make(&mut r, w, p)?;
        if let Some(size) = room_size(w, id).filter(|_| id != "crown_rim") {
            r.skirt(w, p, size)?;
        }
        let Room {
            m: mut casting,
            mut gold,
            mut husk,
            mut bones,
            mut snow,
            ..
        } = r;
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
            gold.set_surface_material(SurfaceMaterial {
                metallic: 0.55,
                roughness: 0.42,
                ..Default::default()
            });
            batches.push((gold.prepare(), vec![at]));
        }
        if husk.face_count() > 0 {
            skin.apply_triplanar(&mut husk)?;
            batches.push((husk.prepare(), vec![at]));
        }
        if snow.face_count() > 0 {
            drifted.apply_triplanar(&mut snow)?;
            batches.push((snow.prepare(), vec![at]));
        }
        if bones.face_count() > 0 {
            bone.apply_triplanar(&mut bones)?;
            batches.push((bones.prepare(), vec![at]));
        }
        casting.publish(vec![at], batches, lamps, solids)?;
    }
    Ok(beds)
}

/// A chamber's half extents over the floor.
fn room_size(w: &Warren, id: &str) -> Option<Vec2> {
    w.file()
        .pieces
        .iter()
        .find(|p| p.id == id)
        .and_then(|p| match &p.kind {
            PieceKind::Chamber { size, .. } => Some(Vec2::new(size[0], size[2])),
            _ => None,
        })
}

impl Room<'_> {
    /// What gathers at the foot of an ice wall: slabs that have come off it,
    /// and snow blown in behind them. Doorways and chests stay clear.
    fn skirt(&mut self, w: &Warren, at: Vec3, size: Vec2) -> EngineResult<()> {
        let round = TAU * (size.x + size.y) * 0.5;
        let n = (round / 2.6) as usize;
        for k in 0..n {
            let a = TAU * (k as f32 + self.rng.range([-0.35, 0.35])) / n as f32;
            let d = Vec2::from_angle(a);
            // Out to where the wall really is, two paces over the floor.
            let open = |s: f32| {
                w.open([at.x + d.x * size.x * s, at.y + 1.8, at.z + d.y * size.y * s]) > 0.
            };
            let Some(wall) = (0..32).map(|i| 0.5 + 0.02 * i as f32).find(|&s| !open(s)) else {
                continue;
            };
            let foot = v(d.x * size.x * wall, 0., d.y * size.y * wall);
            if w.fittings
                .fixtures
                .iter()
                .any(|f| flat::dist(f.at, at + foot) < 3.4)
            {
                continue;
            }
            let seed = self.rng.range([0., 1e6]) as u64;
            if self.rng.f32() < 0.6 {
                let r = self.rng.range([1.5, 3.2]);
                heap(
                    &mut self.snow,
                    foot * 0.98 - Y * 0.1,
                    r,
                    r * self.rng.range([0.24, 0.42]),
                    seed,
                    rgb(238, 242, 250),
                )?;
            }
            for _ in 0..(self.rng.f32() * 3.4) as usize {
                let half = v(
                    self.rng.range([0.25, 1.1]),
                    self.rng.range([0.12, 0.4]),
                    self.rng.range([0.2, 0.75]),
                );
                let c = foot * self.rng.range([0.86, 0.97])
                    + round_off(&mut self.rng, 0.8)
                    + Y * half.y * 0.6;
                let turn = Vec2::from_angle(self.rng.range([0., TAU]));
                let along = v(turn.x, self.rng.range([-0.45, 0.45]), turn.y).normalize();
                let out = along.cross(Y).normalize();
                block(
                    &mut self.m.enamel,
                    c,
                    [along, out.cross(along), out],
                    half,
                    0.16,
                    &mut self.rng,
                    ice(),
                )?;
            }
        }
        Ok(())
    }

    /// Gold lying in dunes over a floor of half extents `size`: `drifts` are
    /// (x, z, how far out, how high). It banks up against the wall wherever
    /// `banked` says; where it lies deep nobody walks through it.
    fn dunes(
        &mut self,
        size: Vec2,
        drifts: &[[f32; 4]],
        banked: &dyn Fn(Vec2) -> f32,
    ) -> EngineResult<()> {
        let seed = self.rng.range([0., 1e6]) as u64;
        let deep = |x: f32, z: f32| {
            let own: f32 = drifts
                .iter()
                .map(|&[cx, cz, r, h]| {
                    let t = 1. - flat::dist([x, z], [cx, cz]) / r;
                    // Angle of rest, its foot run out flat.
                    if t > 0. {
                        h * t * t * (1.7 - 0.7 * t)
                    } else {
                        0.
                    }
                })
                .sum();
            let ripple = fbm2(seed, x * 0.21, z * 0.21, 3) * 0.55
                + fbm2(seed ^ 9, x * 0.9, z * 0.9, 2) * 0.12;
            own * (1. + ripple * 0.5) + banked(Vec2::new(x, z)) + ripple * 0.3 - 0.22
        };
        const CELL: f32 = 0.7;
        let (nx, nz) = ((size.x / CELL) as i32, (size.y / CELL) as i32);
        let mut ids = std::collections::BTreeMap::new();
        for i in -nx..=nx {
            for j in -nz..=nz {
                let (x, z) = (i as f32 * CELL, j as f32 * CELL);
                let y = deep(x, z);
                let id = self.gold.add_point(v(x, y, z))?;
                self.gold.set_point_color(
                    id,
                    forms::dimmed(rgb(255, 236, 200), 0.82 + 0.1 * y.clamp(0., 2.)),
                )?;
                ids.insert((i, j), (id, y));
            }
        }
        for i in -nx..nx {
            for j in -nz..nz {
                let q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|k| ids[&k]);
                if q.iter().any(|(_, y)| *y > -0.12) {
                    self.gold.add_quad(q[0].0, q[1].0, q[2].0, q[3].0)?;
                }
            }
        }
        // Deep gold stops a walker, in steps of two metres.
        for i in 0..(size.x as i32) {
            for j in 0..(size.y as i32) {
                let (x, z) = (2. * i as f32 + 1. - size.x, 2. * j as f32 + 1. - size.y);
                let y = deep(x, z);
                if y > 1. {
                    self.m.stops.push((v(x, y * 0.42, z), v(1., y * 0.42, 1.)));
                }
            }
        }
        Ok(())
    }

    /// Ice hanging from the roof over or under `near`, `h` long.
    fn icicle(&mut self, near: Vec3, h: f32, r: f32) -> EngineResult<()> {
        let open = |y: f32| {
            self.w
                .drawn_open((self.at + v(near.x, y, near.z)).to_array())
                > 0.
        };
        let up = open(near.y);
        let step = if up { 0.25 } else { -0.25 };
        let roof = (0..80)
            .map(|i| near.y + step * i as f32)
            .find(|&y| open(y) != up);
        let roof = roof.ok_or_else(|| bad(format!("no roof over an icicle at {near}")))?;
        self.hanging_ice(v(near.x, roof, near.z), h, r)
    }

    fn hanging_ice(&mut self, top: Vec3, h: f32, r: f32) -> EngineResult<()> {
        let sway = v(
            self.rng.range([-0.06, 0.06]),
            0.,
            self.rng.range([-0.06, 0.06]),
        ) * h;
        let seed = self.rng.range([0., 1e6]) as u64;
        spike(
            &mut self.m.enamel,
            &[
                (top + Y * 0.8, r * 1.25),
                (top - Y * h * 0.3, r * 0.72),
                (top - Y * h * 0.72 + sway * 0.5, r * 0.34),
                (top - Y * h + sway, 0.02),
            ],
            seed,
            ice(),
        )
    }

    /// Ice grown up from the floor, broken in flat faces, that stops walkers.
    fn ice_fang(&mut self, foot: Vec3, h: f32, r: f32, lean: Vec3) -> EngineResult<()> {
        let seed = self.rng.range([0., 1e6]) as u64;
        spike(
            &mut self.m.enamel,
            &[
                (foot - Y * 0.9, r * 1.15),
                (foot + Y * h * 0.35 + lean * 0.25, r * 0.86),
                (foot + Y * h * 0.75 + lean * 0.7, r * 0.45),
                (foot + Y * h + lean, 0.05),
            ],
            seed,
            ice(),
        )?;
        self.m
            .stops
            .push((foot + Y * h * 0.25, v(r * 0.8, h * 0.27, r * 0.8)));
        Ok(())
    }

    /// One rib of something enormous: out of the floor at `foot`, up and over
    /// towards `over`.
    fn rib_bone(&mut self, foot: Vec3, h: f32, over: Vec3, r: f32) -> EngineResult<()> {
        let out = -over * 0.22;
        root(
            &mut self.bones,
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
        self.m.stops.push((
            foot + Y * h * 0.22 + out * 0.6,
            v(r * 1.1, h * 0.24, r * 1.1),
        ));
        Ok(())
    }
}
