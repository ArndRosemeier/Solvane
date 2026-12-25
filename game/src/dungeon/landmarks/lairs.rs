//! What lies in the small dungeons of the red steppe: burrows with roots in
//! their roofs, shed husks and a heap of mica sand under a hole in the roof;
//! travertine clefts with flowstone on their walls round a blue spring.
use super::super::{tide, weather};
use super::hewn::{axes, block, petrified, stone_of, SPLIT};
use super::room::Room;
use super::*;
use solvane_areas::noise::{fbm2, smoothstep, Rng};

const SAND_TILE_M: f32 = 4.;
/// The pale stone the water still lays, against the older walls.
const FLOW: &str = "travertine_floor";
const FLOW_TILE_M: f32 = 3.;

/// Shed skin: dry amber.
fn husk() -> Color {
    rgb(236, 176, 104)
}
fn rootlet() -> Color {
    rgb(236, 206, 172)
}
fn point(m: &mut Mesh, p: Vec3, color: Color) -> EngineResult<PointId> {
    let id = m.add_point(p)?;
    m.set_point_color(id, color)?;
    Ok(id)
}
fn round(a: f32) -> Vec3 {
    X * a.sin() + Z * a.cos()
}

pub(super) fn build(
    w: &Warren,
    s: &Setting,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    let room = Room::of(w, &s.chamber)?;
    let seed = (s.chamber.bytes()).fold(w.file().seed ^ s.form as u64, |a, b| {
        a.wrapping_mul(131).wrapping_add(b as u64)
    });
    let mut rng = Rng::new(seed);
    let mut m = Casting::default();
    match s.form {
        Form::Burrow => {
            let mut sand = Mesh::new();
            m.burrow(&room, &mut sand, &mut rng)?;
            stone_of("burrow_sand", SAND_TILE_M, &mut m.stone)?;
            if sand.face_count() > 0 {
                stone_of("mica_sand", SAND_TILE_M, &mut sand)?;
                batches.push((sand.prepare(), vec![room.place()]));
            }
        }
        Form::Brood => {
            m.brood(&room, batches, &mut rng)?;
            if m.stone.face_count() > 0 {
                finish::old_bone()?.apply_triplanar(&mut m.stone)?;
            }
        }
        Form::SandWell => {
            m.sand_well(s.at, &room, &mut rng)?;
            stone_of("mica_sand", SAND_TILE_M, &mut m.stone)?;
        }
        Form::Flowstone => {
            m.flowstone(&room, &mut rng)?;
            stone_of(FLOW, FLOW_TILE_M, &mut m.stone)?;
        }
        Form::SpringRim => {
            m.spring_rim(&room, &mut rng)?;
            stone_of(FLOW, FLOW_TILE_M, &mut m.stone)?;
        }
        Form::RimPools => {
            m.rim_pools(&room, &format!("{}_pool", s.chamber), &mut rng)?;
            stone_of(FLOW, FLOW_TILE_M, &mut m.stone)?;
        }
        Form::SevenRiders => {
            let mut painted = Mesh::new();
            picture(&mut painted, &room, [9.6, 5.2], 1.)?;
            crate::material_assets::layer(crate::land::textures_dir().join("seven_riders"), 1.)?
                .apply_uv(&mut painted)?;
            batches.push((painted.prepare(), vec![room.place()]));
        }
        Form::Awnings => {
            let mut canvas = Mesh::new();
            m.awnings(&room, &mut canvas, &mut rng)?;
            weather::wood().apply_scaled(&mut m.enamel, 1.4)?;
            weather::canvas().apply_uv(&mut canvas)?;
            batches.push((canvas.prepare(), vec![room.place()]));
        }
        other => return Err(bad(format!("{other:?} is no part of a lair"))),
    }
    m.publish(vec![room.place()], batches, lamps, solids)
}

/// Schools of small fish that go round in the blue spring.
pub(super) fn schools(w: &Warren) -> EngineResult<Vec<tide::Wheel>> {
    let room = Room::of(w, "spring_deep")?;
    let spring = w.file().pools.iter().find(|p| p.id == "the_blue_spring");
    let water = spring
        .ok_or_else(|| bad("the blue spring has no water"))?
        .level
        - room.mid.y;
    let mut out = vec![];
    for (school, (r, y, period, n)) in [
        (4.2, 0.62, 74., 13),
        (6.4, 0.74, -118., 17),
        (2.6, 0.4, -61., 7),
    ]
    .into_iter()
    .enumerate()
    {
        let mut m = Mesh::new();
        let mut rng = Rng::new(594 + school as u64);
        let turn: f32 = if period > 0. { 1. } else { -1. };
        for _ in 0..n {
            let a = rng.range([0., 2.1]) + school as f32 * 1.9;
            let r = r + rng.range([-0.9, 0.9]);
            let at = round(a) * r + Y * (water * y + rng.range([-0.35, 0.25]));
            let along = round(a + turn * PI * 0.5);
            let s = rng.range([0.22, 0.4]);
            let part = crate::shallows::a_fish(school, (rng.f32() * 7.9) as usize)?;
            let c = [rgb(255, 172, 92), rgb(226, 240, 255), rgb(255, 214, 104)][school];
            let part = part.build_smooth();
            let turn_in = |v: Vec3| Y.cross(along) * v.x + Y * v.y + along * v.z;
            let ids = (part.positions.iter().zip(&part.normals))
                .map(|(p, n)| {
                    let id = point(&mut m, at + turn_in(*p) * s, c)?;
                    m.set_point_normal(id, turn_in(*n))?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            for t in part.indices.chunks_exact(3) {
                m.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
            }
        }
        out.push(tide::Wheel::turning(
            m.prepare(),
            Place::new(room.mid.x, room.mid.y, room.mid.z),
            period,
        ));
    }
    Ok(out)
}

/// A painted wall at the far end (+z), its picture `size` m, `up` over the floor.
fn picture(m: &mut Mesh, room: &Room, size: [f32; 2], up: f32) -> EngineResult<()> {
    const N: [usize; 2] = [28, 16];
    let mut ids = vec![];
    for j in 0..=N[1] {
        for i in 0..=N[0] {
            let (u, v) = (i as f32 / N[0] as f32, j as f32 / N[1] as f32);
            let eye = Vec3::new((0.5 - u) * size[0], up + v * size[1], 0.);
            let hit = room
                .wall(eye, Z, room.size.z * 1.6)
                .ok_or_else(|| bad("a painted wall needs a wall"))?;
            // Its edge runs out into the rock.
            let edge = (u.min(1. - u) * size[0]).min(v.min(1. - v) * size[1]);
            let id = m.add_point(hit - Z * (smoothstep(0., 0.5, edge) * 0.8 - 0.35))?;
            m.set_point_uv(id, [u, 1. - v])?;
            m.set_point_color(id, rgb(255, 255, 255))?;
            ids.push(id);
        }
    }
    let wide = N[0] + 1;
    for j in 0..N[1] {
        for i in 0..N[0] {
            let k = j * wide + i;
            m.add_quad(ids[k], ids[k + 1], ids[k + wide + 1], ids[k + wide])?;
        }
    }
    Ok(())
}

/// A lap of sheet between corners `p` that sags in its middle, seen from
/// both sides.
fn awning(m: &mut Mesh, p: [Vec3; 4], sag: f32, dyes: [Color; 2], seed: u64) -> EngineResult<()> {
    const N: usize = 14;
    for back in [false, true] {
        let mut ids = vec![];
        for j in 0..=N {
            for i in 0..=N {
                let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
                let flat = p[0].lerp(p[1], u).lerp(p[3].lerp(p[2], u), v);
                let low = sag * ((u * PI).sin() * 0.6 + (v * PI).sin() * 0.7)
                    + 0.12 * fbm2(seed, u * 5., v * 5., 3);
                let id = m.add_point(flat - Y * (low + if back { 0.012 } else { 0. }))?;
                let dye = dyes[i / 2 % 2];
                let dirt = 0.62 + 0.5 * fbm2(seed ^ 9, u * 6., v * 6., 3);
                m.set_point_color(id, dimmed_to(dye, dirt))?;
                m.set_point_uv(id, [u * 2.2, v * 2.2])?;
                ids.push(id);
            }
        }
        for j in 0..N {
            for i in 0..N {
                let k = j * (N + 1) + i;
                // Its hem is torn.
                if j == N - 1 && fbm2(seed ^ 3, i as f32 * 0.9, 0.3, 2) > 0.05 {
                    continue;
                }
                let q = [ids[k], ids[k + 1], ids[k + N + 2], ids[k + N + 1]];
                if back {
                    m.add_quad(q[0], q[1], q[2], q[3])?;
                } else {
                    m.add_quad(q[3], q[2], q[1], q[0])?;
                }
            }
        }
    }
    Ok(())
}
fn dimmed_to(c: Color, by: f32) -> Color {
    forms::dimmed(c, by.clamp(0.25, 1.))
}

/// A heap of loose sand `high` m over a foot `reach` m wide each way.
fn heap(m: &mut Mesh, mid: Vec3, reach: f32, high: f32, rng: &mut Rng) -> EngineResult<()> {
    const RINGS: usize = 14;
    const SIDES: usize = 72;
    let seed = (rng.f32() * 9e6) as u64;
    let mut rings: Vec<Vec<PointId>> = vec![];
    for j in 0..=RINGS {
        let t = j as f32 / RINGS as f32;
        let ring = (0..SIDES)
            .map(|i| {
                let d = round(TAU * i as f32 / SIDES as f32);
                let lobe = 1. + 0.2 * fbm2(seed, d.x * 1.6 + 3., d.z * 1.6, 3);
                let r = reach * t * lobe;
                // Slides of its own weight: straight sides, a soft foot.
                let run =
                    fbm2(seed ^ 5, d.x * r * 0.9, d.z * r * 0.9, 3) * 0.016 * high * (t * PI).sin();
                let y = high * (1. - t).powf(1.18) + run - 0.12 * smoothstep(0.86, 1., t);
                let c = rgb(255, 244, 230).lerp(rgb(255, 224, 200), t);
                point(m, mid + d * r + Y * y, c)
            })
            .collect::<EngineResult<Vec<_>>>()?;
        if let Some(last) = rings.last() {
            for i in 0..SIDES {
                let k = (i + 1) % SIDES;
                m.add_quad(last[i], ring[i], ring[k], last[k])?;
            }
        }
        rings.push(ring);
    }
    Ok(())
}

impl Casting {
    /// Rootlets out of the roof, hard beds that stand out of the walls, sand
    /// drifted against their feet, and crusts that have come off them.
    fn burrow(&mut self, room: &Room, sand: &mut Mesh, rng: &mut Rng) -> EngineResult<()> {
        let half = room.size;
        let area = half.x * half.z;
        for _ in 0..(area * 0.42) as usize {
            let at = Vec3::new(
                rng.range([-0.9, 0.9]) * half.x,
                1.4,
                rng.range([-0.9, 0.9]) * half.z,
            );
            let Some(roof) = room.wall(at, Y, half.y * 1.5) else {
                continue;
            };
            let long = rng.range([0.6, 2.6]).min((roof.y - 2.5).max(0.35));
            let strands = 3 + (rng.f32() * 6.) as usize;
            for _ in 0..strands {
                let lean = round(rng.range([0., TAU]));
                let l = long * rng.range([0.45, 1.]);
                let r = rng.range([0.014, 0.045]);
                let top = roof + Y * 0.25 + lean * 0.05;
                root(
                    &mut self.enamel,
                    [
                        (top, r * 1.6),
                        (roof - Y * l * 0.35 + lean * l * 0.16, r),
                        (roof - Y * l * 0.7 + lean * l * 0.05, r * 0.7),
                        (roof - Y * l + lean * l * 0.24, r * 0.25),
                    ],
                    0.,
                    rootlet().lerp(rgb(186, 140, 108), rng.f32()),
                )?;
            }
        }
        let reach = half.x.max(half.z) * 1.5;
        for i in 0..((half.x + half.z) * 0.6) as usize {
            let out = round(i as f32 * 2.399 + rng.range([-0.3, 0.3]));
            let Some(foot) = room.wall(Y * 0.5, out, reach) else {
                continue;
            };
            let foot = foot - Y * 0.5;
            let r = rng.range([1.8, 3.2]);
            if room.on_a_way(foot, r + 1.6) {
                continue;
            }
            let high = r * rng.range([0.42, 0.66]);
            heap(sand, foot + out * r * 0.42, r, high, rng)?;
            self.stops.push((
                foot + out * r * 0.42 + Y * high * 0.3,
                Vec3::new(r * 0.4, high * 0.3, r * 0.4),
            ));
        }
        self.gouges(room, rng)?;
        for i in 0..((half.x + half.z) * 0.4) as usize {
            let out = round(i as f32 * 2.399 + 1.1);
            let up = rng.range([1.1, 0.62 * half.y]);
            let Some(wall) = room.wall(Y * up, out, reach) else {
                continue;
            };
            if room.on_a_way(wall - Y * up, 4.4) {
                continue;
            }
            // A bed of harder earth, broken into a few lengths.
            let side = Y.cross(out);
            let mut along = -rng.range([1., 2.4]);
            let end = -along;
            let thick = rng.range([0.24, 0.62]);
            while along < end {
                let long = rng.range([0.7, 1.7]);
                let eye = side * (along + long * 0.5) + Y * up;
                if let Some(hit) = room.wall(eye, out, reach) {
                    let deep = rng.range([1.1, 1.8]);
                    let lift = Y * rng.range([-0.05, 0.05]);
                    let c = rgb(255, 255, 255).lerp(rgb(248, 232, 220), rng.f32());
                    let size = Vec3::new(long, thick * rng.range([0.7, 1.1]), deep);
                    let turned = [side, Y, side.cross(Y)];
                    block(
                        &mut self.stone,
                        hit + out * (deep * 0.5 - rng.range([0.3, 0.85])) + lift,
                        turned,
                        size * 0.5,
                        c,
                        SPLIT,
                        rng,
                    )?;
                }
                along += long + 0.03;
            }
        }
        for _ in 0..(half.x + half.z) as usize {
            let out = round(rng.range([0., TAU]));
            let Some(foot) = room.wall(Y * 0.5, out, half.x.max(half.z) * 1.5) else {
                continue;
            };
            let foot = foot - out * rng.range([0.1, 0.7]) - Y * 0.5;
            if room.on_a_way(foot, 3.6) {
                continue;
            }
            let [x, y, z] = axes(rng.range([0., 360.]));
            let tip = rng.range([-0.35, 0.35]);
            let h = Vec3::new(
                rng.range([0.25, 0.8]),
                rng.range([0.1, 0.28]),
                rng.range([0.2, 0.6]),
            );
            let up = (y + x * tip).normalize();
            let turned = [(x - y * tip).normalize(), up, z];
            block(
                &mut self.stone,
                foot + Y * h.y * 0.5,
                turned,
                h,
                rgb(255, 250, 244),
                SPLIT,
                rng,
            )?;
        }
        Ok(())
    }

    /// Where claws have raked the walls: long ribs of harder earth left
    /// standing, one over the other, each following the wall as it bends.
    fn gouges(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        const ALONG: usize = 26;
        let reach = room.size.x.max(room.size.z) * 1.6;
        let spots = ((room.size.x + room.size.z) * 0.3) as usize;
        for i in 0..spots {
            let mid = TAU * (i as f32 + rng.range([-0.25, 0.25])) / spots as f32;
            let turn = rng.range([2., 3.6]) / room.size.x.min(room.size.z);
            let tilt = rng.range([-0.5, 0.5]);
            let seed = (rng.f32() * 1e6) as u64;
            let ribs = 4 + (rng.f32() * 3.) as usize;
            let mut y = rng.range([0.5, 1.]);
            for rib in 0..ribs {
                let high = rng.range([0.26, 0.46]);
                let deep = rng.range([0.4, 0.85]);
                let short = rng.range([0.45, 1.1]);
                let mid = mid + rng.range([-0.35, 0.35]) * turn;
                let mut rows: Vec<[PointId; 5]> = vec![];
                for k in 0..=ALONG {
                    let t = k as f32 / ALONG as f32 * 2. - 1.;
                    let out = round(mid + t * turn * short);
                    let up = y + tilt * t + 0.26 * fbm2(seed ^ rib as u64, t * 2.2, 0.5, 3);
                    let hit = if up > 0.2 {
                        room.wall(Y * up, out, reach)
                    } else {
                        None
                    };
                    let Some(hit) = hit.filter(|h| !room.on_a_way(Vec3::new(h.x, 0., h.z), 3.6))
                    else {
                        self.rib(&rows)?;
                        rows.clear();
                        continue;
                    };
                    // It dies away at both ends, and flakes have broken off it.
                    let rim = (1. - t * t).max(0.).powf(1.3);
                    let flake = fbm2(seed ^ 77, t * 7. + rib as f32 * 9., 0.2, 3);
                    let stands = deep * rim * (0.75 + 0.7 * flake) - 0.06;
                    let shade = rgb(255, 255, 255).lerp(rgb(236, 220, 210), 0.5 + flake);
                    let high = high * (0.35 + 0.9 * rim);
                    let at = |h: f32, d: f32| hit + Y * (h * high) - out * d;
                    rows.push([
                        point(&mut self.stone, at(-0.62, -0.5), shade)?,
                        point(
                            &mut self.stone,
                            at(-0.34, stands * 0.42),
                            dimmed_to(shade, 0.7),
                        )?,
                        point(&mut self.stone, at(-0.1, stands), shade)?,
                        point(&mut self.stone, at(0.2, stands * 0.86), shade)?,
                        point(&mut self.stone, at(0.5, -0.5), shade)?,
                    ]);
                }
                self.rib(&rows)?;
                y += high * rng.range([1.15, 1.6]);
                if y > room.size.y * 0.62 {
                    break;
                }
            }
        }
        Ok(())
    }

    fn rib(&mut self, rows: &[[PointId; 5]]) -> EngineResult<()> {
        for pair in rows.windows(2) {
            for k in 0..4 {
                self.stone
                    .add_quad(pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k])?;
            }
        }
        Ok(())
    }

    /// Eggs in the hollows by the wall, and the husks their mothers left.
    fn brood(&mut self, room: &Room, batches: &mut Batch, rng: &mut Rng) -> EngineResult<()> {
        let reach = room.size.x.max(room.size.z) * 1.5;
        let mut nests = 0;
        for i in 0..24 {
            let out = round(i as f32 * 2.399);
            let Some(wall) = room.wall(Y * 0.6, out, reach) else {
                continue;
            };
            let foot = wall - out * 1.3 - Y * 0.6;
            if nests == 8 || room.on_a_way(foot, 3.) {
                continue;
            }
            nests += 1;
            if nests % 2 == 0 {
                let mut skin = petrified("creature_canyon_scorpion", "Attack", 0.4, 1.7, husk())?;
                finish::shed_skin()?.apply_triplanar(&mut skin)?;
                let yaw = flat::yaw_of([-out.x, -out.z]) + rng.range([-50., 50.]);
                let lies = room.place().to_matrix().transform_point3(foot - Y * 0.04);
                let at =
                    Place::new(lies.x, lies.y, lies.z).with_yaw_deg(room.place().yaw_degrees + yaw);
                batches.push((skin.prepare(), vec![at]));
                continue;
            }
            for _ in 0..14 {
                let r = rng.range([0.16, 0.36]);
                let p = foot + round(rng.range([0., TAU])) * rng.range([0., 1.1]);
                let c = rgb(255, 232, 196).lerp(rgb(224, 150, 106), rng.f32());
                boss(&mut self.stone, p + Y * r * 0.55, r, c)?;
            }
            self.stops.push((foot + Y * 0.2, Vec3::new(0.7, 0.2, 0.7)));
        }
        Ok(())
    }

    /// The heap the desert has poured through the roof, and the thread of
    /// sand still falling on it.
    fn sand_well(&mut self, at: [f32; 2], room: &Room, rng: &mut Rng) -> EngineResult<()> {
        const TOP: f32 = 4.6;
        let mid = Vec3::new(at[0] * room.size.x, 0., at[1] * room.size.z);
        heap(&mut self.stone, mid, 6.6, TOP, rng)?;
        for (y, r) in [(0.6, 3.9), (1.8, 2.5), (3., 1.2)] {
            self.stops
                .push((mid + Y * y, Vec3::new(r * 0.8, 0.6, r * 0.8)));
        }
        let Some(roof) = room.wall(mid + Y * 4., Y, room.size.y * 1.4) else {
            return Err(bad("a sand well needs a roof to fall from"));
        };
        // Threads no thicker than a straw, and close: apart they would lay
        // stripes of shade over the heap.
        for _ in 0..12 {
            let off = round(rng.range([0., TAU])) * rng.f32().sqrt();
            let r = rng.range([0.003, 0.008]);
            let top = roof.y - TOP + 0.4;
            let low = 0.;
            let c = rgb(255, 224, 176);
            turned(
                &mut self.light,
                mid + off * 0.035 + Y * (TOP - 0.15),
                [
                    (low, r * 1.4, 0.),
                    ((low + top) * 0.5, r, 0.),
                    (top, r * 0.6, 0.),
                ],
                4,
                forms::dimmed(c, rng.range([0.05, 0.16])),
            )?;
        }
        Ok(())
    }

    /// Curtains of travertine down the walls, and what hangs over them.
    fn flowstone(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        let around = (room.size.x + room.size.z) * 0.38;
        let n = around.max(5.) as usize;
        for i in 0..n {
            let a = TAU * (i as f32 + rng.range([-0.3, 0.3])) / n as f32;
            self.curtain(room, a, rng.range([1.1, 2.4]), rng)?;
        }
        for _ in 0..(room.size.x * room.size.z * 0.3) as usize {
            let at = Vec3::new(
                rng.range([-0.85, 0.85]) * room.size.x,
                2.,
                rng.range([-0.85, 0.85]) * room.size.z,
            );
            let Some(roof) = room.wall(at, Y, room.size.y * 1.5) else {
                continue;
            };
            let long = rng.range([0.3, 1.]).powi(2) * (roof.y - 3.4).max(0.5) * 0.7;
            let r = 0.07 + long * 0.085;
            let c = rgb(255, 252, 244).lerp(rgb(255, 226, 190), rng.f32());
            spike(
                &mut self.stone,
                &[
                    (roof + Y * 0.5, r * 1.5),
                    (roof - Y * long * 0.4, r * 0.7),
                    (roof - Y * long, 0.02),
                ],
                (rng.f32() * 1e6) as u64,
                c,
            )?;
        }
        Ok(())
    }

    /// One curtain `half` m to each side of the wall at angle `a`.
    fn curtain(&mut self, room: &Room, a: f32, half: f32, rng: &mut Rng) -> EngineResult<()> {
        const N: [usize; 2] = [34, 18];
        let reach = room.size.x.max(room.size.z) * 1.5;
        let out = round(a);
        let side = Y.cross(out);
        let Some(foot) = room.wall(Y * 1.2, out, reach) else {
            return Ok(());
        };
        let foot = foot - Y * 1.2;
        let near = foot - out * 1.2;
        if [-half, 0., half]
            .iter()
            .any(|s| room.on_a_way(near + side * *s, 3.8))
        {
            return Ok(());
        }
        // Hung from where the roof has come half way in over the floor.
        let inner = foot * 0.62;
        let Some(roof) = room.wall(inner + Y * 1.5, Y, room.size.y * 1.4) else {
            return Ok(());
        };
        let tall = roof.y * rng.range([0.66, 0.94]);
        let deep = rng.range([0.55, 1.15]);
        let seed = (rng.f32() * 1e6) as u64;
        let folds = rng.range([1.1, 1.7]) / half.max(1.);
        let mut ids = vec![];
        for j in 0..=N[1] {
            let v = j as f32 / N[1] as f32;
            for i in 0..=N[0] {
                let u = i as f32 / N[0] as f32 * 2. - 1.;
                // Wider at its foot, where the water spreads.
                let s = u * half * (1.18 - 0.3 * v);
                let eye = inner + side * s * 0.8 + Y * (v * tall).max(0.15);
                let Some(hit) = room.wall(eye, out, reach) else {
                    return Ok(());
                };
                let round_off = (1. - u * u).max(0.).sqrt();
                let ripple = (s * folds * TAU + 1.6 * fbm2(seed, s, v * 3., 2)).sin();
                let swell = 0.1 * (v * 9. + 2. * fbm2(seed ^ 1, u * 2., 0.4, 2)).sin();
                let hit = hit + side * (s - (hit - foot).dot(side));
                let stand = deep * round_off * (1. + 0.26 * ripple + swell) * (1.12 - 0.35 * v)
                    - 0.35 * (1. - round_off)
                    - 0.5 * smoothstep(0.9, 1., v);
                let stain =
                    (0.3 - 0.35 * ripple + 0.4 * fbm2(seed ^ 7, s, v * 2., 2)).clamp(0., 1.);
                let c = rgb(255, 252, 244).lerp(rgb(255, 220, 178), stain);
                ids.push(point(
                    &mut self.stone,
                    Vec3::new(hit.x, v * tall - 0.1, hit.z) - out * stand,
                    c,
                )?);
            }
        }
        let wide = N[0] + 1;
        for j in 0..N[1] {
            for i in 0..N[0] {
                let k = j * wide + i;
                self.stone
                    .add_quad(ids[k + 1], ids[k], ids[k + wide], ids[k + wide + 1])?;
            }
        }
        let yaw = flat::yaw_of([out.x, out.z]);
        self.turned.push((
            Place::new(foot.x, tall * 0.4, foot.z).with_yaw_deg(yaw),
            Vec3::new(half * 0.8, tall * 0.4, deep * 0.8),
        ));
        Ok(())
    }

    /// The scalloped lip that holds the spring, lesser lips outside it, and
    /// the palms' roots that have come down through the roof to drink.
    fn spring_rim(&mut self, room: &Room, rng: &mut Rng) -> EngineResult<()> {
        let basin = Room::of(room.warren(), "spring_shallow")?;
        let mid = basin.mid - room.mid;
        let seed = 5940;
        for (grow, high, wide) in [(0.3, 0.42, 0.8), (1.9, 0.24, 0.62), (3.3, 0.15, 0.5)] {
            self.lip(
                room,
                mid,
                [basin.size.x + grow, basin.size.z + grow * 0.8],
                [high, wide],
                seed,
            )?;
        }
        // Daylight that the clear water has spread below its surface.
        for a in [0.6, 2.7, 4.8] {
            let at = mid + round(a) * basin.size.z * 0.55 - Y * 1.2;
            self.lamps.push((at, rgb(76, 172, 255), 5., 13.));
        }
        let eye = Vec3::new(0., 6., 0.36 * room.size.z);
        for i in 0..26 {
            let a = TAU * i as f32 / 26. + rng.range([-0.1, 0.1]);
            let from = eye + round(a) * rng.range([3.6, 7.5]);
            let Some(roof) = room.wall(from, Y, room.size.y * 1.4) else {
                continue;
            };
            let l = rng.range([3., 11.]).min(roof.y - 3.5);
            let r = rng.range([0.05, 0.16]);
            let lean = round(a + rng.range([-1., 1.]));
            root(
                &mut self.enamel,
                [
                    (roof + Y * 0.6 + lean * 0.4, r * 1.5),
                    (roof - Y * l * 0.25 + lean * 0.35, r),
                    (roof - Y * l * 0.6 - lean * 0.2, r * 0.7),
                    (roof - Y * l * 0.85 + lean * 0.15, r * 0.4),
                    (roof - Y * l, r * 0.14),
                ],
                0.5,
                rgb(168, 140, 104).lerp(rgb(112, 120, 70), rng.f32()),
            )?;
        }
        self.flowstone(room, rng)
    }

    /// A low bank of travertine round `mid`, in scallops as a slow spring
    /// lays it; open where a way comes over it.
    fn lip(
        &mut self,
        room: &Room,
        mid: Vec3,
        half: [f32; 2],
        [high, wide]: [f32; 2],
        seed: u64,
    ) -> EngineResult<()> {
        const N: usize = 150;
        const SECTION: [(f32, f32); 6] = [
            (-1., -0.5),
            (-0.8, 0.7),
            (-0.2, 1.),
            (0.35, 0.9),
            (0.8, 0.35),
            (1.15, -0.5),
        ];
        let ring = |i: usize| {
            let a = TAU * i as f32 / N as f32;
            let d = round(a);
            let scallop = 0.42
                * (a * 11. + 2. * fbm2(seed, d.x * 2., d.z * 2., 2))
                    .sin()
                    .abs();
            let r = 1. / ((d.x / half[0]).powi(2) + (d.z / half[1]).powi(2)).sqrt();
            (
                d,
                mid + d * (r + scallop + 0.5 * fbm2(seed ^ 3, d.x * 3., d.z * 3., 2)),
            )
        };
        let mut last: Option<Vec<PointId>> = None;
        for i in 0..=N {
            let (d, p) = ring(i % N);
            let p = Vec3::new(p.x, 0., p.z);
            if room.air(p + Y * 0.8) < 0.3 {
                last = None;
                continue;
            }
            let worn = 1. + 0.3 * fbm2(seed ^ 8, d.x * 9., d.z * 9., 2);
            let row = SECTION
                .iter()
                .map(|&(u, v)| {
                    let c = rgb(255, 250, 236).lerp(rgb(255, 232, 200), (1. - v).clamp(0., 1.));
                    point(&mut self.stone, p + d * u * wide + Y * (v * high * worn), c)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            if let Some(last) = &last {
                for k in 0..SECTION.len() - 1 {
                    self.stone
                        .add_quad(last[k], row[k], row[k + 1], last[k + 1])?;
                }
            }
            last = Some(row);
        }
        Ok(())
    }

    /// Rims round the room's sunk `basin` of water, and dry basins in steps
    /// against the walls.
    fn rim_pools(&mut self, room: &Room, basin: &str, rng: &mut Rng) -> EngineResult<()> {
        let pool = Room::of(room.warren(), basin)?;
        for (grow, high, wide) in [(0.2, 0.34, 0.55), (1.2, 0.18, 0.42)] {
            let half = [pool.size.x + grow, pool.size.z + grow];
            self.lip(room, pool.mid - room.mid, half, [high, wide], 77)?;
        }
        /// Out from the wall as a share of its reach, up as a share of its height.
        const STEPS: [(f32, f32); 13] = [
            (0., 0.88),
            (0.2, 0.86),
            (0.27, 1.),
            (0.33, 0.97),
            (0.4, 0.6),
            (0.44, 0.55),
            (0.58, 0.54),
            (0.64, 0.68),
            (0.69, 0.64),
            (0.75, 0.26),
            (0.88, 0.25),
            (0.93, 0.36),
            (1., -0.1),
        ];
        const SIDES: usize = 64;
        let mut laid: Vec<Vec3> = vec![];
        for i in 0..20 {
            let out = round(i as f32 * 2.399);
            let reach = rng.range([2., 3.]);
            let Some(wall) = room.wall(Y * 0.5, out, room.size.x.max(room.size.z) * 1.5) else {
                continue;
            };
            let foot = wall - Y * 0.5 + out * 0.4;
            let apart = laid.iter().all(|p| p.distance(foot) > 5.);
            if laid.len() == 4 || !apart || room.on_a_way(foot, reach + 2.) {
                continue;
            }
            laid.push(foot);
            let high = rng.range([0.8, 1.3]);
            let seed = (rng.f32() * 1e6) as u64;
            let mut rings: Vec<Vec<PointId>> = vec![];
            for (k, (r, h)) in STEPS.into_iter().enumerate() {
                let step = (k as u64 + 1) / 4;
                let ring = (0..SIDES)
                    .map(|i| {
                        let a = TAU * i as f32 / SIDES as f32;
                        let d = round(a);
                        let scallop = 0.09 * (a * (3.5 + step as f32) + step as f32).sin().abs();
                        let wide =
                            r * (1. + scallop + 0.35 * fbm2(seed ^ step, d.x * 1.4, d.z * 1.4, 3));
                        let lie =
                            high * h * (1. + 0.08 * fbm2(seed ^ 6, d.x * 4. + r, d.z * 4., 2));
                        let c = rgb(255, 250, 236)
                            .lerp(rgb(255, 226, 184), (1.1 - h).clamp(0., 1.) * 0.8);
                        point(&mut self.stone, foot + d * wide * reach + Y * lie, c)
                    })
                    .collect::<EngineResult<Vec<_>>>()?;
                if let Some(last) = rings.last() {
                    for i in 0..SIDES {
                        let n = (i + 1) % SIDES;
                        self.stone.add_quad(last[i], ring[i], ring[n], last[n])?;
                    }
                }
                rings.push(ring);
            }
            for (r, h) in [(0.95, 0.25), (0.66, 0.6), (0.33, 0.95)] {
                let half = Vec3::new(r * reach * 0.8, high * h * 0.5, r * reach * 0.8);
                self.stops.push((foot + Y * half.y, half));
            }
        }
        Ok(())
    }

    /// Hides and striped cloth on spears, hung out from the walls.
    fn awnings(&mut self, room: &Room, canvas: &mut Mesh, rng: &mut Rng) -> EngineResult<()> {
        let dyes = [
            [rgb(150, 52, 40), rgb(206, 170, 120)],
            [rgb(92, 60, 48), rgb(176, 116, 64)],
            [rgb(186, 148, 98), rgb(122, 40, 34)],
        ];
        let mut hung = 0;
        for i in 0..18 {
            let out = round(i as f32 * 2.399 + 0.7);
            let side = Y.cross(out);
            let reach = room.size.x.max(room.size.z) * 1.5;
            let Some(wall) = room.wall(Y * 2.6, out, reach) else {
                continue;
            };
            let foot = wall - Y * 2.6;
            let front = foot - out * 3.;
            if hung == 3
                || [-1.7, 0., 1.7]
                    .iter()
                    .any(|s| room.on_a_way(front + side * *s, 3.))
            {
                continue;
            }
            let half = rng.range([1.5, 2.]);
            let poles = [-half, half].map(|s| front + side * s);
            if poles
                .iter()
                .any(|p| room.air(*p + Y * 0.6) < 0.4 || room.air(*p + Y * 3.) < 0.2)
            {
                continue;
            }
            hung += 1;
            for p in poles {
                let tip = p + Y * 3.2 + out * 0.1;
                beam(&mut self.enamel, p - Y * 0.2, tip, 0.11, rgb(150, 118, 84))?;
                spike(
                    &mut self.bronze,
                    &[
                        (tip - Y * 0.05, 0.08),
                        (tip + Y * 0.12, 0.1),
                        (tip + Y * 0.5, 0.01),
                    ],
                    7,
                    iron(),
                )?;
                self.stops.push((p + Y * 1.4, Vec3::new(0.12, 1.4, 0.12)));
            }
            let back =
                [-half, half].map(|s| foot + side * s + out * 0.5 + Y * rng.range([3.2, 3.7]));
            let head = poles.map(|p| p + Y * 2.95 - out * 0.35);
            awning(
                canvas,
                [back[0], back[1], head[1], head[0]],
                0.32,
                dyes[hung % 3],
                i as u64,
            )?;
        }
        Ok(())
    }
}
