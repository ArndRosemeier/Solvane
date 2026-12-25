//! The inside of a wrecked ship: frames, deck beams, wales and gun ports laid
//! against the walls a room really has, whatever its plan; her bow in the cave
//! mouth, her fallen mast and her keel overhead. All in the room's own metres:
//! x across the ship, y up from the floor, z along her.
use super::super::weather;
use super::forms::dimmed;
use super::room::Room;
use super::*;
use solvane_areas::dungeon::Warren;
use solvane_areas::noise::{fbm2, smoothstep, Rng};

fn oak() -> Color {
    rgb(186, 152, 118)
}
fn tarred() -> Color {
    rgb(128, 108, 92)
}
fn hemp() -> Color {
    rgb(150, 122, 84)
}
/// The night sky in the rock at `p`, `deep` in from its ragged edge.
fn night(p: Vec3, deep: f32) -> Color {
    let cloud = fbm2(71, p.x * 0.11 + p.y * 0.05, p.z * 0.11 + p.y * 0.1, 5) + 0.5;
    let knot = (fbm2(73, p.x * 0.3 + p.y * 0.2, p.z * 0.3 - p.y * 0.2, 4) * 2.).clamp(0., 1.);
    // Dark from the edge in, or the ragged fields end in steps.
    rgb(9, 7, 24)
        .lerp(rgb(32, 19, 80), (cloud * 1.7 - 0.5).clamp(0., 1.))
        .lerp(rgb(80, 66, 128), knot * cloud.clamp(0., 1.))
        .lerp(rgb(4, 3, 9), 1. - smoothstep(0., 0.75, deep))
}
/// Daylight that came through sea water.
fn sea() -> Color {
    rgb(96, 226, 178)
}

impl Room<'_> {
    /// One frame of the ship at `z`: from the floor on one side over the
    /// head to the other. `None` where a way opens in the wall.
    fn frame(&self, z: f32) -> [Option<Vec3>; FRAME] {
        let eye = Vec3::new(0., self.size.y * 0.4, z);
        let across = self.size.x + 1.2;
        std::array::from_fn(|i| {
            let a = (i as f32 / (FRAME - 1) as f32) * (PI + 2. * LOW) - LOW;
            let dir = X * a.cos() + Y * a.sin();
            self.wall(eye, dir, self.size.y + across)
                .filter(|p| p.x.abs() < across && p.y < self.size.y + 1.)
        })
    }
}

/// Points on one frame, and how far below level its line of sight starts.
const FRAME: usize = 15;
const LOW: f32 = 0.5;

pub(super) fn build(
    w: &Warren,
    s: &Setting,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    let room = Room::of(w, &s.chamber)?;
    let mut m = Casting::default();
    let mut canvas = Mesh::new();
    match s.form {
        Form::ShipFrames => m.ship_frames(&room, false)?,
        Form::ShipGuns => {
            m.ship_frames(&room, true)?;
            m.hung_canvas(&room, &mut canvas)?;
        }
        Form::ShipBow => m.ship_bow(&room)?,
        Form::ShipMast => m.fallen_mast(&room, &mut canvas)?,
        Form::ShipKeel => {
            m.keel_overhead(&room)?;
            m.night_in_the_rock(&room)?;
            m.stern_castle(&room)?
        }
        Form::ShipSlings => m.slings(&room, s.at)?,
        Form::ShipWindows => m.stern_windows(&room)?,
        Form::StarPool => m.drowned_stars(&room, s.at)?,
        Form::BathRing => m.bath_ring(&room)?,
        other => return Err(bad(format!("{other:?} is no part of a ship"))),
    }
    let at = room.place();
    if canvas.face_count() > 0 {
        canvas.set_surface_material(SurfaceMaterial {
            roughness: 0.95,
            ..Default::default()
        });
        weather::canvas().apply_uv(&mut canvas)?;
        batches.push((canvas.prepare(), vec![at]));
    }
    if m.enamel.face_count() > 0 {
        weather::wood().apply_scaled(&mut m.enamel, 2.1)?;
    }
    if s.form == Form::BathRing {
        weather::ruin().apply_scaled(&mut m.stone, 2.6)?;
    }
    if m.bronze.face_count() > 0 {
        weather::metal().apply_scaled(&mut m.bronze, 1.9)?;
        m.bronze.set_surface_material(SurfaceMaterial {
            metallic: 0.3,
            roughness: 0.88,
            ..Default::default()
        });
    }
    m.publish(vec![at], batches, lamps, solids)
}

/// A ragged cloth hung between `a` and `b`: it sags, its lower edge is torn.
pub(super) fn rag(canvas: &mut Mesh, a: Vec3, b: Vec3, drop: f32, seed: u64) -> EngineResult<()> {
    const ACROSS: usize = 18;
    const DOWN: usize = 7;
    let side = (b - a).cross(Y).normalize_or_zero();
    let spot = |i: usize, j: usize| {
        let (u, v) = (i as f32 / ACROSS as f32, j as f32 / DOWN as f32);
        let sag = (u * PI).sin() * drop * 0.35;
        let torn = 1. - 0.55 * fbm2(seed, u * 7., 3.1, 2).abs() * 2.;
        let fold = side * (0.22 * (u * 19. + v * 2.).sin() * (0.3 + v));
        a.lerp(b, u) - Y * (sag + drop * v * torn.clamp(0.2, 1.)) + fold
    };
    for back in [false, true] {
        let mut ids = Vec::with_capacity((ACROSS + 1) * (DOWN + 1));
        for j in 0..=DOWN {
            for i in 0..=ACROSS {
                let id = canvas.add_point(spot(i, j))?;
                let dirt = fbm2(seed ^ 77, i as f32 * 0.4, j as f32 * 0.5, 3) + j as f32 * 0.05;
                let c = rgb(158, 146, 120).lerp(rgb(74, 78, 62), (0.35 + dirt).clamp(0., 0.9));
                canvas.set_point_color(id, c)?;
                canvas.set_point_uv(id, [i as f32 * 0.17, j as f32 * 0.2])?;
                ids.push(id);
            }
        }
        for j in 0..DOWN {
            for i in 0..ACROSS {
                // Holes where it rotted through.
                if j > 1 && fbm2(seed ^ 5, i as f32 * 0.6, j as f32 * 0.8, 2) > 0.24 {
                    continue;
                }
                let k = j * (ACROSS + 1) + i;
                let quad = [ids[k], ids[k + 1], ids[k + ACROSS + 2], ids[k + ACROSS + 1]];
                let [p, q, r, s] = quad;
                if back {
                    // Halved along the same line as the front, or the two
                    // sides of a deep fold stand apart.
                    canvas.add_quad(p, s, r, q)?;
                } else {
                    canvas.add_quad(p, q, r, s)?;
                }
            }
        }
    }
    Ok(())
}

impl Casting {
    /// Frames every few metres, wales between them, and deck beams on knees,
    /// some of them broken. `guns`: a port with the sea behind it between
    /// every second pair.
    fn ship_frames(&mut self, room: &Room, guns: bool) -> EngineResult<()> {
        const EVERY: f32 = 3.2;
        let mut rng = Rng::new(602 ^ room.size.z.to_bits() as u64);
        let count = ((room.size.z * 2. - 3.) / EVERY).floor() as usize;
        let start = -EVERY * count as f32 * 0.5;
        let frames: Vec<_> = (0..=count)
            .map(|i| room.frame(start + EVERY * i as f32))
            .collect();
        for (i, frame) in frames.iter().enumerate() {
            let tone = tarred().lerp(oak(), rng.range([0.1, 0.7]));
            self.one_frame(frame, tone)?;
            if i % 3 == 1 {
                self.watch_lantern(room, start + EVERY * i as f32, i % 2 == 0)?;
            }
            if i % 2 == 0 {
                self.deck_beam(room, start + EVERY * i as f32, &mut rng)?;
            }
        }
        // Wales run along her sides and carry the knees.
        for (i, pair) in frames.windows(2).enumerate() {
            for k in [2, 4, FRAME - 5, FRAME - 3] {
                if let [Some(a), Some(b)] = [pair[0][k], pair[1][k]] {
                    let inward = X * -a.x.signum() * 0.09;
                    beam(&mut self.enamel, a + inward, b + inward, 0.3, tarred())?;
                }
            }
            if guns && i % 2 == 1 {
                for side in BOTH {
                    self.gun_port(room, start + EVERY * (i as f32 + 0.5), side)?;
                }
            }
        }
        Ok(())
    }

    fn one_frame(&mut self, frame: &[Option<Vec3>; FRAME], tone: Color) -> EngineResult<()> {
        for pair in frame[1..FRAME - 1].windows(2) {
            let [Some(a), Some(b)] = [pair[0], pair[1]] else {
                continue;
            };
            // A way cut through the wall leaves a gap, not a bar across it.
            if a.distance(b) < 6. {
                beam(&mut self.enamel, a, b, 0.52, tone)?;
            }
        }
        // Down to the deck: the lowest point sighted hangs over a slanting foot.
        for foot in [frame[1], frame[FRAME - 2]].into_iter().flatten() {
            if foot.y < 2.6 {
                beam(
                    &mut self.enamel,
                    foot + Y * 0.2,
                    foot.with_y(-0.35),
                    0.56,
                    tone,
                )?;
                self.stops
                    .push((foot.with_y(1.3), Vec3::new(0.3, 1.3, 0.28)));
            }
        }
        Ok(())
    }

    /// The way in: two of her frames stood up on their heads in the mouth of
    /// the cave, what planking they kept, and her name board across them.
    pub(super) fn hull_arch(&mut self) -> EngineResult<()> {
        const PARTS: usize = 9;
        let mut rng = Rng::new(3405);
        // From the foot over the turn of the bilge up to the keel.
        let spot = |s: f32, t: f32, z: f32| {
            let a = t * PI * 0.5;
            Vec3::new(
                s * 5.3 * a.cos().max(0.).powf(0.62),
                8.6 * a.sin().powf(0.9),
                z,
            )
        };
        for (z, whole, thick) in [(0.9, 1., 0.62), (-1.1, 1., 0.52), (-2.7, 0.72, 0.46)] {
            for s in BOTH {
                // The last frame broke off on one side.
                let n = if s > 0. {
                    PARTS
                } else {
                    (PARTS as f32 * whole) as usize
                };
                for i in 0..n {
                    let [a, b] = [i, i + 1].map(|k| spot(s, k as f32 / PARTS as f32, z));
                    beam(&mut self.enamel, a - Y * 0.2, b - Y * 0.2, thick, oak())?;
                    // Where two timbers meet they are doubled and bolted.
                    if i % 3 == 1 {
                        let m = a.lerp(b, 0.5) - Y * 0.2 + Z * thick * 0.4;
                        let half = (b - a) * 0.42;
                        beam(&mut self.enamel, m - half, m + half, thick * 0.7, tarred())?;
                        boss(&mut self.bronze, m + Z * thick * 0.36, 0.1, iron())?;
                    }
                }
                let foot = spot(s, 0., z);
                self.stops
                    .push((foot.with_y(1.4), Vec3::new(0.36, 1.4, 0.34)));
            }
        }
        // The planks that still hold, sprung at one end.
        for s in BOTH {
            for k in 0..15 {
                if rng.f32() < 0.36 {
                    continue;
                }
                let t = 0.05 + k as f32 * 0.06;
                let out = |z: f32| spot(s, t, z) + (spot(s, t, z) - Y * 2.).normalize() * 0.36;
                let (near, far) = (1.3 + rng.range([-0.3, 0.5]), -2.9 + rng.range([-0.9, 1.6]));
                let sprung = X * s * rng.range([0., 0.35]);
                let tone = tarred().lerp(oak(), rng.f32());
                beam(&mut self.enamel, out(near) + sprung, out(far), 0.27, tone)?;
            }
        }
        // Her keel along the crown.
        let crown = Y * 8.62;
        beam(
            &mut self.enamel,
            crown + Z * 2.3,
            crown - Z * 4.2,
            0.6,
            tarred(),
        )?;
        // The board, hung from the frame on two ropes.
        let board = Vec3::new(0., 5.75, 1.42);
        let half = Vec3::new(3.0, 0.46, 0.08);
        add_turned_box(&mut self.enamel, board, [X, Y, Z], half, rgb(58, 62, 84))?;
        for s in BOTH {
            let end = board + X * s * 2.6;
            let hold = Vec3::new(end.x * 0.9, 7.6, 1.2);
            beam(&mut self.enamel, end + Y * 0.4, hold, 0.07, hemp())?;
            let rim = board + Y * s * 0.46 + Z * 0.05;
            beam(
                &mut self.bronze,
                rim - X * 3.02,
                rim + X * 3.02,
                0.09,
                gold(),
            )?;
            let hook = Vec3::new(s * 3.6, 4.5, 1.9);
            let post = spot(s, 0.32, 0.9);
            beam(&mut self.bronze, post, hook, 0.1, iron())?;
            self.dock_lantern(hook - Y * 0.52, warm())?;
        }
        let name = Inscription::new(SignFont::Noble, 5.5, 0.56).raised(
            "Silver Sovereign",
            0.03,
            gold(),
        )?;
        self.bronze.append_translated(&name, board + Z * 0.085)?;
        self.foremast()?;
        weather::wood().apply_scaled(&mut self.enamel, 2.1)
    }

    /// Her foremast, driven up through the crag over the way in: one sees on
    /// the beach that there is a ship in this rock.
    fn foremast(&mut self) -> EngineResult<()> {
        let (foot, head) = (Vec3::new(-7., 9., -9.), Vec3::new(-2.5, 31., 5.));
        let along = (head - foot).normalize();
        let side = along.cross(Z).normalize();
        rib(
            &mut self.enamel,
            [(foot, 0.62), (foot.lerp(head, 0.5), 0.56), (head, 0.4)],
            oak(),
        )?;
        // Splinters where the topmast went.
        for i in 0..7 {
            let a = TAU * i as f32 / 7.;
            let at = head + (side * a.cos() + along.cross(side) * a.sin()) * 0.24;
            let long = 0.7 + 1.3 * (i as f32 * 2.3).sin().abs();
            beam(
                &mut self.enamel,
                at - along * 0.4,
                at + along * long,
                0.17,
                rgb(170, 142, 108),
            )?;
        }
        for d in [0.3, 0.44, 0.58, 0.74, 0.9] {
            let p = foot.lerp(head, d);
            hoop(
                &mut self.bronze,
                p,
                side,
                along.cross(side),
                0.62,
                0.12,
                iron(),
            )?;
        }
        for (d, r, tilt) in [(0.56, 7.5, 0.24), (0.84, 5.2, -0.3)] {
            let at = foot.lerp(head, d) + Z * 0.55;
            let arm = (X + Y * tilt).normalize();
            let (a, b) = (at - arm * r * 0.8, at + arm * r);
            beam(&mut self.enamel, a, b, 0.32, tarred())?;
            let seed = (d * 100.) as u64;
            rag(
                &mut self.cloth,
                a.lerp(at, 0.1),
                at - arm * 0.5,
                r * 0.62,
                seed,
            )?;
            rag(
                &mut self.cloth,
                at + arm * 0.7,
                b.lerp(at, 0.12),
                r * 0.4,
                seed + 7,
            )?;
            for (end, hold) in [(a, Vec3::new(-6.2, 6., 0.6)), (b, Vec3::new(5.6, 6.4, 0.6))] {
                beam(&mut self.enamel, end, hold, 0.07, hemp())?;
            }
        }
        Ok(())
    }

    /// A lantern on an arm from her side, over head height.
    fn watch_lantern(&mut self, room: &Room, z: f32, left: bool) -> EngineResult<()> {
        let out = if left { -X } else { X };
        let Some(side) = room.wall(Vec3::new(0., 3.6, z), out, room.size.x + 1.5) else {
            return Ok(());
        };
        let hook = side.with_y(3.9) - out * 1.35;
        beam(&mut self.bronze, side + out * 0.4, hook, 0.1, iron())?;
        self.dock_lantern(hook - Y * 0.45, warm())
    }

    /// Two ropes from a hammock's ends to the deck over it.
    fn slings(&mut self, room: &Room, at: [f32; 2]) -> EngineResult<()> {
        let mid = Vec3::new(at[0] * room.size.x, 1.88, at[1] * room.size.z);
        for s in BOTH {
            let end = mid + Z * s * 1.17;
            let up = (Y + Z * s * 0.3).normalize();
            let Some(top) = room.wall(end, up, room.size.y * 2.) else {
                continue;
            };
            beam(&mut self.enamel, end, top + up * 0.4, 0.045, hemp())?;
        }
        Ok(())
    }

    fn deck_beam(&mut self, room: &Room, z: f32, rng: &mut Rng) -> EngineResult<()> {
        let y = (room.size.y * 0.72).clamp(5.2, 9.5);
        let mid = Vec3::new(0., y, z);
        let reach = room.size.x + 1.5;
        let ends = BOTH.map(|s| room.wall(mid, X * s, reach));
        let [Some(a), Some(b)] = ends else {
            return Ok(());
        };
        // What is left of it to hang things on.
        let mut held = vec![[a, b]];
        let snapped = rng.f32();
        if snapped < 0.35 {
            // The middle fell out: two stubs, one of them sagging.
            let (p, q) = (
                a.lerp(b, rng.range([0.2, 0.38])),
                b.lerp(a, rng.range([0.15, 0.3])),
            );
            let low = p - Y * rng.range([0.3, 0.9]);
            beam(&mut self.enamel, a, low, 0.44, oak())?;
            beam(&mut self.enamel, b, q, 0.44, oak())?;
            held = vec![[a, low], [b, q]];
            for (end, way) in [(p - Y * 0.5, X), (q, -X)] {
                for k in 0..3 {
                    let side = Vec3::new(0., rng.range([-0.12, 0.12]), rng.range([-0.14, 0.14]));
                    beam(
                        &mut self.enamel,
                        end + side - way * 0.3,
                        end + side * 1.7 + way * (0.3 + 0.16 * k as f32),
                        0.12,
                        rgb(176, 142, 104),
                    )?;
                }
            }
        } else {
            beam(&mut self.enamel, a, b, 0.44, oak())?;
        }
        for (end, s) in [(a, 1.), (b, -1.)] {
            let below = room
                .wall(end + X * s * 0.4 - Y * 1.5, -X * s, 3.)
                .unwrap_or(end - Y * 1.5);
            beam(
                &mut self.enamel,
                below,
                end + X * s * 1.5 - Y * 0.12,
                0.3,
                tarred(),
            )?;
            self.bronze
                .add_box(end + X * s * 0.8, Vec3::new(0.16, 0.5, 0.5), iron())?;
        }
        // Rope and weed hang from it.
        for k in 0..3 {
            let [from, to] = held[k % held.len()];
            let top = from.lerp(to, rng.range([0.1, 0.9])) - Y * 0.15;
            let len = rng.range([0.5, 1.9]);
            let tip = top - Y * len + X * rng.range([-0.12, 0.12]);
            beam(
                &mut self.enamel,
                top,
                tip,
                0.05,
                if rng.f32() < 0.5 {
                    hemp()
                } else {
                    rgb(62, 86, 58)
                },
            )?;
        }
        Ok(())
    }

    /// A port in her side with its lid hauled up, the sea's light behind it.
    fn gun_port(&mut self, room: &Room, z: f32, side: f32) -> EngineResult<()> {
        let Some(at) = room.wall(Vec3::new(0., 1.7, z), X * side, room.size.x + 1.) else {
            return Ok(());
        };
        let inner = at - X * side * 0.16;
        self.sea_pane(at - X * side * 0.05, -side, [0.55, 0.68])?;
        for k in BOTH {
            self.enamel
                .add_box(inner + Z * k * 0.78, Vec3::new(0.42, 1.5, 0.26), tarred())?;
            self.enamel
                .add_box(inner + Y * k * 0.66, Vec3::new(0.4, 0.27, 1.8), oak())?;
        }
        let hinge = inner + Y * 0.72 - X * side * 0.2;
        beam(
            &mut self.enamel,
            hinge,
            hinge + Y * 0.75 - X * side * 0.85,
            0.16,
            oak(),
        )?;
        self.bronze
            .add_box(hinge, Vec3::new(0.12, 0.12, 1.1), iron())?;
        self.lamps.push((inner - X * side * 1.1, sea(), 1.6, 7.5));
        Ok(())
    }

    /// A look out into the water: light from above that dies downwards, with
    /// weed and drifting murk in it. It faces along x to `side`.
    fn sea_pane(&mut self, mid: Vec3, side: f32, half: [f32; 2]) -> EngineResult<()> {
        const N: usize = 12;
        let mut ids = Vec::with_capacity((N + 1) * (N + 1));
        for j in 0..=N {
            for i in 0..=N {
                let [v, u] = [j, i].map(|k| k as f32 / N as f32 * 2. - 1.);
                let p = mid + Y * (v * half[0]) + Z * (u * half[1]);
                let murk = fbm2(1777, p.z * 1.9 + mid.x, p.y * 0.9 + mid.z, 4);
                let weed = smoothstep(
                    0.1,
                    0.3,
                    fbm2(31, p.z * 5.2 + mid.x, p.y * 0.6, 3) - v * 0.25,
                );
                let day = ((v + 1.) * 0.5 + murk * 0.9).clamp(0., 1.);
                let c = rgb(5, 24, 27)
                    .lerp(rgb(62, 158, 128), day * day)
                    .lerp(rgb(4, 16, 14), weed * 0.85);
                let id = self.light.add_point(p)?;
                self.light.set_point_color(id, c)?;
                ids.push(id);
            }
        }
        for j in 0..N {
            for i in 0..N {
                let k = j * (N + 1) + i;
                let [a, b, c, d] = [ids[k], ids[k + 1], ids[k + N + 2], ids[k + N + 1]];
                if side > 0. {
                    self.light.add_quad(d, c, b, a)?;
                } else {
                    self.light.add_quad(a, b, c, d)?;
                }
            }
        }
        Ok(())
    }

    /// Torn canvas between the deck beams.
    fn hung_canvas(&mut self, room: &Room, canvas: &mut Mesh) -> EngineResult<()> {
        let y = (room.size.y * 0.72).clamp(5.2, 9.5) - 0.25;
        for (i, (z, x)) in [(-14.4, -1.), (-1.6, 1.), (11.2, -1.)]
            .into_iter()
            .enumerate()
        {
            let a = Vec3::new(x * room.size.x * 0.72, y, z);
            let b = Vec3::new(x * room.size.x * 0.1, y - 0.1, z + 6.4);
            rag(canvas, a, b, 2.3, 41 + i as u64)?;
            for end in [a, b] {
                if let Some(roof) = room.wall(end, Y, room.size.y) {
                    beam(
                        &mut self.enamel,
                        end - Y * 0.1,
                        roof + Y * 0.4,
                        0.06,
                        hemp(),
                    )?;
                }
            }
        }
        Ok(())
    }

    /// Her bow stands out of the cave's back wall and rides over the way in:
    /// the forefoot is stove in, and one walks through the hole.
    fn ship_bow(&mut self, room: &Room) -> EngineResult<()> {
        const LONG: f32 = 17.;
        let back = room.size.z + 1.5;
        let high = (room.size.y * 0.72).min(13.5);
        // `u` runs aft from the stem, `t` down from the rail.
        let skin = |u: f32, t: f32, s: f32| {
            let wide = 9.2 * (1. - (1. - u).powf(2.3)) * (1. - 0.62 * t.powf(1.7));
            let rake = (1. - t) * 3.4 * (1. - u);
            let sheer = 1.5 * (1. - u).powi(2);
            Vec3::new(
                s * wide,
                (high + sheer) * (1. - t) - 0.6 * t,
                back - LONG * (1. - u) - rake,
            )
        };
        // The hole: a ragged pear round the way in.
        let gone = |p: Vec3| {
            let q = Vec2::new(p.x / 4.5, (p.y - 1.) / 6.2);
            q.length() + 0.5 * fbm2(1602, p.z * 0.5 + p.x * 0.3, p.y * 0.5, 3) < 1.
        };
        const ROWS: usize = 17;
        const COLS: usize = 20;
        for s in BOTH {
            for j in 0..ROWS {
                let (t0, t1) = (j as f32 / ROWS as f32, (j + 1) as f32 / ROWS as f32);
                for i in 0..COLS {
                    let (u0, u1) = (i as f32 / COLS as f32, (i + 1) as f32 / COLS as f32);
                    let mid = skin((u0 + u1) * 0.5, (t0 + t1) * 0.5, s);
                    if gone(mid) {
                        continue;
                    }
                    self.strake(
                        [
                            skin(u0, t0, s),
                            skin(u1, t0, s),
                            skin(u1, t1, s),
                            skin(u0, t1, s),
                        ],
                        j,
                        s,
                    )?;
                }
                // Three wales, silvered where the paint holds.
                if [2, 5, 9].contains(&j) {
                    for i in 0..COLS {
                        let [a, b] = [i, i + 1].map(|k| skin(k as f32 / COLS as f32, t0, s));
                        if !gone(a) && !gone(b) {
                            beam(&mut self.enamel, a, b, 0.34, rgb(152, 150, 142))?;
                        }
                    }
                }
            }
            self.bow_ribs(&skin, &gone, s)?;
            // What is left of the forefoot stops walkers on either side of the way.
            for (z, x) in [(back - 9., 5.6), (back - 5., 6.4), (back - 1.5, 6.8)] {
                self.stops
                    .push((Vec3::new(s * x, 2.2, z), Vec3::new(1.1, 2.2, 2.)));
            }
        }
        self.stem_and_sprit(&skin)?;
        Ok(())
    }

    /// One plank's length of her side, with its weed, salt and tar.
    fn strake(&mut self, quad: [Vec3; 4], row: usize, s: f32) -> EngineResult<()> {
        let p = quad[0];
        let wet = 1. - smoothstep(2.4, 5.2, p.y + fbm2(625, p.z * 0.6, s * 3., 3) * 2.);
        let grain = fbm2(88 + row as u64, p.z * 0.35, s, 2);
        let base = match row {
            3 | 4 => rgb(116, 122, 134),
            _ if row % 2 == 0 => oak(),
            _ => rgb(118, 94, 74),
        };
        let c = base
            .lerp(tarred(), (0.3 + grain).clamp(0., 0.75))
            .lerp(rgb(62, 84, 66), wet * 0.8);
        // Every other strake laps over its neighbour.
        let lap = X * s * if row % 2 == 0 { 0.05 } else { 0. };
        sheet(&mut self.enamel, quad.map(|v| v + lap), c)
    }

    fn bow_ribs(
        &mut self,
        skin: &impl Fn(f32, f32, f32) -> Vec3,
        gone: &impl Fn(Vec3) -> bool,
        s: f32,
    ) -> EngineResult<()> {
        for i in 1..9 {
            let u = i as f32 / 9.;
            let inside = |t: f32| skin(u, t, s) - X * s * 0.24;
            // The frames outlast the planks: they reach a little into the hole.
            let mut broke = 0;
            for j in 0..14 {
                let (a, b) = (inside(j as f32 / 14.), inside((j + 1) as f32 / 14.));
                broke = if gone(b) { broke + 1 } else { 0 };
                let bent = if broke == 2 {
                    Y * 0.3 - X * s * 0.5
                } else {
                    Vec3::ZERO
                };
                if broke <= 2 && b.x.abs() > 2.9 {
                    beam(&mut self.enamel, a, b + bent, 0.4, tarred())?;
                }
            }
        }
        // Planks sprung loose round the hole, each its own way.
        let mut rng = Rng::new(9 + (s > 0.) as u64);
        for _ in 0..9 {
            let a = rng.range([0.15, 1.35]);
            let edge = Vec3::new(s * 4.4 * a.cos(), 1. + 6.1 * a.sin(), 0.);
            let z = (0..=40)
                .map(|k| skin(k as f32 / 40., (1. - edge.y / 14.).clamp(0., 1.), s))
                .find(|p| p.x.abs() >= edge.x.abs())
                .map_or(8., |p| p.z);
            let from = edge.with_z(z);
            let tip = from
                + Vec3::new(
                    -s * rng.range([0.1, 0.9]),
                    rng.range([-0.7, 0.3]),
                    -rng.range([0.6, 1.6]),
                );
            beam(
                &mut self.enamel,
                from + (from - tip) * 0.7,
                tip,
                0.17,
                rgb(168, 138, 104),
            )?;
        }
        Ok(())
    }

    /// The stem post up to the figurehead, the bowsprit over it with its
    /// stays, and the two bow lanterns.
    fn stem_and_sprit(&mut self, skin: &impl Fn(f32, f32, f32) -> Vec3) -> EngineResult<()> {
        for j in 0..8 {
            let [a, b] = [j, j + 1].map(|k| skin(0., k as f32 / 17., 1.) - Z * 0.12);
            beam(&mut self.enamel, a, b, 0.62, tarred())?;
        }
        let root = skin(0., 0., 1.) + Z * 3.5 - Y * 0.4;
        let tip = root + Vec3::new(0.5, 3.6, -13.);
        let along = (tip - root).normalize();
        let snap = root + along * 10.;
        rib(
            &mut self.enamel,
            [(root, 0.42), (root.lerp(snap, 0.5), 0.37), (snap, 0.3)],
            oak(),
        )?;
        for d in [0.18, 0.5, 0.82] {
            let p = root.lerp(snap, d);
            hoop(&mut self.bronze, p, X, X.cross(along), 0.42, 0.09, iron())?;
        }
        // Day from the cave mouth strikes her stem; someone keeps her bow lanterns lit.
        self.lamps.push((
            skin(0., 0.2, 1.) - Z * 9. + Y * 2.5,
            rgb(178, 208, 216),
            34.,
            26.,
        ));
        for s in BOTH {
            let head = skin(0.3, 0.02, s);
            let out = head + Vec3::new(s * 1.7, 0.5, -0.6);
            beam(
                &mut self.enamel,
                head - (out - head) * 0.6,
                out,
                0.34,
                oak(),
            )?;
            self.dock_lantern(out - Y * 0.66, warm())?;
            self.lamps.push((out - Y * 1.2 - Z * 0.8, warm(), 9., 13.));
            let rail = skin(0.42, 0., s);
            beam(&mut self.enamel, snap, rail, 0.07, hemp())?;
            beam(
                &mut self.enamel,
                root.lerp(snap, 0.6),
                skin(0.2, 0.3, s),
                0.07,
                hemp(),
            )?;
            for k in 1..6 {
                let q = snap.lerp(rail, k as f32 / 6.);
                beam(
                    &mut self.enamel,
                    q,
                    q - Y * (0.4 + 0.5 * ((k * 7) as f32).sin().abs()),
                    0.05,
                    rgb(64, 88, 60),
                )?;
            }
        }
        Ok(())
    }

    /// The mainmast came down through her deck and stands in the hold.
    fn fallen_mast(&mut self, room: &Room, canvas: &mut Mesh) -> EngineResult<()> {
        let foot = Vec3::new(2.2, -0.4, 7.);
        let head = Vec3::new(-2.4, room.size.y + 0.6, -9.);
        rib(
            &mut self.enamel,
            [(foot, 0.62), (foot.lerp(head, 0.45), 0.66), (head, 0.74)],
            oak(),
        )?;
        let along = (head - foot).normalize();
        let side = along.cross(Z).normalize();
        for d in [0.12, 0.28, 0.5, 0.68, 0.86] {
            hoop(
                &mut self.bronze,
                foot.lerp(head, d),
                side,
                along.cross(side),
                0.68,
                0.13,
                iron(),
            )?;
        }
        self.stops
            .push((foot + Y * 1.4 - Z * 0.4, Vec3::new(0.7, 1.6, 1.2)));
        // Yards still lashed to it, and what is left of the sails.
        for (d, r, tilt) in [(0.42, 6.4, 0.28), (0.74, 8., -0.2)] {
            let at = foot.lerp(head, d) + side * 0.3;
            let arm = (X + Y * tilt + Z * 0.25).normalize();
            let (a, b) = (at - arm * r, at + arm * r * 0.72);
            beam(&mut self.enamel, a, b, 0.3, tarred())?;
            rag(
                canvas,
                a.lerp(at, 0.12),
                at - arm * 0.6,
                r * 0.75,
                (d * 100.) as u64,
            )?;
            rag(
                canvas,
                at + arm * 0.8,
                b.lerp(at, 0.1),
                r * 0.5,
                (d * 131.) as u64,
            )?;
            for k in 0..4 {
                let p = a.lerp(b, 0.15 + 0.22 * k as f32);
                beam(
                    &mut self.enamel,
                    p,
                    p - Y * (2.2 + k as f32 * 0.7),
                    0.06,
                    hemp(),
                )?;
            }
        }
        // Splintered deck planks round the hole it made; cold light falls in.
        for i in 0..18 {
            let a = i as f32 * TAU / 18.;
            let rim = head + Vec3::new(a.cos() * 3.2, -0.6, a.sin() * 3.6);
            let bow = Vec3::new(
                -a.cos() * 0.9,
                -0.7 - 0.6 * (i as f32 * 2.7).sin().abs(),
                -a.sin() * 0.9,
            );
            beam(
                &mut self.enamel,
                rim - bow * 0.5,
                rim + bow * 1.4,
                0.2,
                rgb(150, 124, 96),
            )?;
        }
        self.lamps
            .push((head - Y * 3. + X * 1.8, rgb(176, 214, 236), 90., 32.));
        self.lamps.push((
            foot + Vec3::new(1.5, 4.5, -2.5),
            rgb(150, 200, 226),
            20.,
            17.,
        ));
        Ok(())
    }

    /// Her stern lies keel up over the cave: the keel along the roof, ribs
    /// down both sides, planking where it held.
    fn keel_overhead(&mut self, room: &Room) -> EngineResult<()> {
        let (from, to) = (-room.size.z * 0.86, room.size.z * 0.42);
        let top = room.size.y * 0.76;
        let hull = |z: f32, k: f32, s: f32| {
            let q = (z - from) / (to - from);
            let wide = 13.5 * (1. - (q * 1.05 - 0.35).powi(2) * 1.5).clamp(0.25, 1.);
            let drop = 10.5 * k.powf(1.9);
            Vec3::new(s * wide * k.powf(0.72), top - drop + 1.2 * q, z)
        };
        beam(
            &mut self.enamel,
            hull(from - 2., 0., 1.) + Y * 0.4,
            hull(to + 2., 0., 1.) + Y * 0.4,
            1.25,
            tarred(),
        )?;
        const BAYS: usize = 13;
        const ROWS: usize = 11;
        let z_at = |i: usize| from + (to - from) * i as f32 / BAYS as f32;
        for s in BOTH {
            for i in 0..=BAYS {
                // Ribs end where they broke, no two at one height.
                let end = 0.72 + 0.28 * (0.5 + 0.5 * (i as f32 * 2.3 + s).sin());
                for j in 0..9 {
                    let [a, b] = [j, j + 1].map(|k| hull(z_at(i), end * k as f32 / 9., s));
                    beam(&mut self.enamel, a, b, 0.5, oak().lerp(tarred(), 0.5))?;
                }
            }
            for i in 0..BAYS {
                for j in 0..ROWS {
                    let hole = fbm2(4, i as f32 * 0.55 + s * 9., j as f32 * 0.5, 3);
                    if hole + (j as f32 / ROWS as f32 - 0.55) * 0.7 > 0.1 {
                        continue;
                    }
                    let (k0, k1) = (
                        0.72 * j as f32 / ROWS as f32,
                        0.72 * (j + 1) as f32 / ROWS as f32,
                    );
                    let up = Y * 0.3;
                    let quad = [
                        hull(z_at(i), k0, s),
                        hull(z_at(i + 1), k0, s),
                        hull(z_at(i + 1), k1, s),
                        hull(z_at(i), k1, s),
                    ];
                    self.strake(quad.map(|v| v + up), j + 6, s)?;
                }
            }
        }
        // Cold daylight sinks through the reef and in by the holes.
        self.lamps
            .push((Vec3::new(6., top + 2., -4.), rgb(150, 186, 255), 90., 34.));
        Ok(())
    }

    /// Where star-ash soaked the reef the rock itself has become a night sky:
    /// two ragged fields of it on the far walls, and one on the pool's bed.
    fn night_in_the_rock(&mut self, room: &Room) -> EngineResult<()> {
        const WIDE: usize = 84;
        const TALL: usize = 34;
        let mut rng = Rng::new(0xA57);
        let eye = Y * room.size.y * 0.16;
        let reach = room.size.x * 1.7;
        for (seed, from, to) in [(61, 0.24, 1.22), (67, -1.36, -0.3)] {
            let spot = |i: usize, j: usize| {
                let [u, v] = [i as f32 / WIDE as f32, j as f32 / TALL as f32];
                let (a, up) = (from + (to - from) * u, -0.12 + 0.78 * v);
                let dir = X * a.sin() * up.cos() + Z * a.cos() * up.cos() + Y * up.sin();
                let p = room.wall(eye, dir, reach)? - dir * 0.3;
                // Ragged at the edge, whole in the middle.
                let inside = 1. - (u * 2. - 1.).powi(4) - (v * 1.9 - 0.8).powi(4).min(1.);
                Some((p, inside + fbm2(seed, u * 9., v * 5., 4) * 1.5 - 0.32))
            };
            let grid: Vec<_> = (0..=WIDE)
                .map(|i| (0..=TALL).map(|j| spot(i, j)).collect::<Vec<_>>())
                .collect();
            for i in 0..WIDE {
                for j in 0..TALL {
                    let four = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                    let Some(q) = four
                        .map(|(i, j)| grid[i][j])
                        .into_iter()
                        .collect::<Option<Vec<_>>>()
                    else {
                        continue;
                    };
                    let torn = q[0].0.distance(q[2].0) > 4.5;
                    if torn || q.iter().any(|(_, deep)| *deep < 0.) {
                        continue;
                    }
                    let ids = [0, 3, 2, 1].map(|k| {
                        let (p, deep) = q[k];
                        let id = self.light.add_point(p)?;
                        self.light.set_point_color(id, night(p, deep))?;
                        Ok::<_, EngineError>(id)
                    });
                    let [a, b, c, d] = ids;
                    self.light.add_quad(a?, b?, c?, d?)?;
                    if q[0].1 > 0.2 && rng.f32() < 0.42 {
                        let at = q[0].0.lerp(q[2].0, rng.f32());
                        let toward = (eye - at).normalize();
                        let u = toward.cross(Y).normalize();
                        let r = 0.03 + 0.34 * rng.f32().powi(8);
                        self.spark(
                            at + toward * 0.12,
                            u,
                            u.cross(toward),
                            r,
                            rgb(226, 220, 255),
                        )?;
                    }
                }
            }
            let a = (from + to) * 0.5;
            let out = X * a.sin() + Z * a.cos();
            self.lamps.push((
                out * room.size.x * 0.62 + Y * 6.,
                rgb(128, 96, 255),
                95.,
                30.,
            ));
        }
        Ok(())
    }

    /// A flat four-pointed spark across `u` and `v`.
    fn spark(&mut self, at: Vec3, u: Vec3, v: Vec3, long: f32, c: Color) -> EngineResult<()> {
        for [a, b] in [[u, v], [v, -u], [-u, -v], [-v, u]] {
            let waist = |a: Vec3, b: Vec3| at + (a + b) * long * 0.11;
            sheet(
                &mut self.light,
                [at, waist(b, a), at + a * long, waist(a, -b)],
                c,
            )?;
        }
        Ok(())
    }

    /// Her quarterdeck came down whole behind the wheel: the cabin's front
    /// with its lamps still lit, a rail and three stern lanterns over it.
    fn stern_castle(&mut self, room: &Room) -> EngineResult<()> {
        const HIGH: f32 = 5.6;
        const PLANKS: usize = 16;
        let (z, wide) = (room.size.z * 0.79, 7.2);
        let mut rng = Rng::new(0x57E2);
        let facing = [X, Y, Z];
        for k in 0..PLANKS {
            let h = HIGH / PLANKS as f32;
            let y = (k as f32 + 0.5) * h;
            // The far corner tore away as she fell.
            let right = wide - (k as f32 - 9.).max(0.) * 0.42 - rng.range([0., 0.25]);
            let left = -wide + rng.range([0., 0.2]);
            let half = Vec3::new((right - left) * 0.5, h * 0.5 - 0.015, 0.16);
            let tone = oak().lerp(tarred(), rng.range([0.25, 0.9]));
            let at = Vec3::new((left + right) * 0.5, y - 0.1, z + rng.range([-0.05, 0.05]));
            add_turned_box(&mut self.enamel, at, facing, half, tone)?;
        }
        self.stops.push((
            Vec3::new(0., HIGH * 0.5, z),
            Vec3::new(wide, HIGH * 0.5, 0.35),
        ));
        for i in 0..5 {
            let x = -wide + 1.55 + i as f32 * 2.7;
            let lit = i != 3;
            let glass = if lit {
                rgb(255, 176, 92)
            } else {
                rgb(30, 34, 52)
            };
            if x > wide - 2.2 {
                // The door between the last frames stands open on the dark.
                break;
            }
            for (a, b) in [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)] {
                let at = Vec3::new(x - 0.38 + 0.76 * a as f32, 1.75 + 0.72 * b as f32, z - 0.2);
                let pane = Vec3::new(0.33, 0.31, 0.03);
                let m = if lit { &mut self.light } else { &mut self.lens };
                add_turned_box(m, at, facing, pane, dimmed(glass, rng.range([0.5, 1.])))?;
            }
            for s in BOTH {
                let jamb = Vec3::new(x + s * 0.92, 2.5, z - 0.24);
                add_turned_box(
                    &mut self.enamel,
                    jamb,
                    facing,
                    Vec3::new(0.13, 1.32, 0.16),
                    oak(),
                )?;
                let bar = Vec3::new(x, 2.5 + s * 1.24, z - 0.3);
                add_turned_box(
                    &mut self.enamel,
                    bar,
                    facing,
                    Vec3::new(1.12, 0.13, 0.22),
                    oak(),
                )?;
                boss(
                    &mut self.bronze,
                    bar + X * s * 1.02 - Z * 0.24,
                    0.12,
                    gold(),
                )?;
            }
        }
        self.lamps
            .push((Vec3::new(-1.5, 2.6, z - 2.4), warm(), 34., 15.));
        // Pilasters, a cornice and the taffrail with its turned posts.
        for i in 0..4 {
            let x = -wide + 0.2 + i as f32 * 2.7;
            let at = Vec3::new(x, HIGH * 0.46, z - 0.22);
            add_turned_box(
                &mut self.enamel,
                at,
                facing,
                Vec3::new(0.2, HIGH * 0.46, 0.2),
                tarred(),
            )?;
        }
        let rail = |x: f32| HIGH + 1.1 + 0.06 * x;
        beam(
            &mut self.enamel,
            Vec3::new(-wide - 0.3, HIGH - 0.1, z - 0.1),
            Vec3::new(wide - 3.4, HIGH - 0.1, z - 0.1),
            0.5,
            oak(),
        )?;
        beam(
            &mut self.enamel,
            Vec3::new(-wide - 0.2, rail(-wide), z - 0.1),
            Vec3::new(wide - 5.2, rail(wide - 5.2), z - 0.1),
            0.26,
            oak(),
        )?;
        for i in 0..13 {
            let x = -wide + 0.2 + i as f32 * 0.72;
            let post = [
                (0., 0.13, 0.),
                (0.18, 0.13, 0.),
                (0.3, 0.07, 0.),
                (0.6, 0.12, 0.),
                (0.9, 0.06, 0.),
                (1.0, 0.1, 0.),
            ];
            turned(
                &mut self.enamel,
                Vec3::new(x, HIGH + 0.1, z - 0.1),
                post,
                8,
                oak(),
            )?;
        }
        for (x, y) in [(-wide + 0.3, 7.7), (-wide * 0.5, 8.4), (0.2, 7.9)] {
            let at = Vec3::new(x, y, z - 0.1);
            beam(
                &mut self.bronze,
                at.with_y(rail(x)),
                at - Y * 0.4,
                0.14,
                gold(),
            )?;
            self.dock_lantern(at, warm())?;
        }
        Ok(())
    }

    /// The great cabin's windows, green with the sea behind them. The cabin
    /// lies on its head, and so do they: the arches point down.
    fn stern_windows(&mut self, room: &Room) -> EngineResult<()> {
        let y = room.size.y * 0.42;
        for z in [-7.4, -4.1, 4.1, 7.4, 10.4] {
            for s in BOTH {
                let Some(at) = room.wall(Vec3::new(0., y, z), X * s, room.size.x + 1.) else {
                    continue;
                };
                let face = at - X * s * 0.12;
                self.sea_pane(at - X * s * 0.03, -s, [1.38, 0.9])?;
                for i in -2..=2 {
                    let bar = face + Z * i as f32 * 0.44;
                    self.bronze
                        .add_box(bar, Vec3::new(0.12, 2.9, 0.07), gold())?;
                }
                for i in -3..=3 {
                    self.bronze.add_box(
                        face + Y * i as f32 * 0.43,
                        Vec3::new(0.1, 0.06, 1.8),
                        gold(),
                    )?;
                }
                for k in BOTH {
                    self.enamel
                        .add_box(face + Z * k * 1.06, Vec3::new(0.5, 3.5, 0.34), oak())?;
                    turned(
                        &mut self.enamel,
                        face + Z * k * 1.06 - X * s * 0.32 - Y * 1.7,
                        [
                            (0., 0.2, 0.),
                            (0.3, 0.12, 0.),
                            (1.7, 0.17, 0.),
                            (3.1, 0.12, 0.),
                            (3.4, 0.2, 0.),
                        ],
                        10,
                        rgb(170, 138, 84),
                    )?;
                }
                self.enamel
                    .add_box(face + Y * 1.62, Vec3::new(0.56, 0.36, 2.6), tarred())?;
                // The arch, upside down.
                for i in 0..9 {
                    let a = PI * (i as f32 + 0.5) / 9.;
                    let p = face - Y * (1.15 + 0.62 * a.sin()) + Z * (0.98 * a.cos());
                    self.enamel
                        .add_box(p, Vec3::new(0.46, 0.34, 0.36), rgb(150, 122, 80))?;
                }
                self.lamps.push((face - X * s * 1.4, sea(), 2.6, 9.));
            }
        }
        // The old deck head is the floor now, its beams low bars across it.
        for z in [-12.2, -9., 0.4, 6., 9.2, 12.6] {
            let mid = Vec3::new(0., 0.9, z);
            if let [Some(a), Some(b)] = BOTH.map(|s| room.wall(mid, X * s, room.size.x + 1.)) {
                beam(
                    &mut self.enamel,
                    a.with_y(0.02),
                    b.with_y(0.02),
                    0.3,
                    tarred(),
                )?;
            }
        }
        Ok(())
    }

    /// Stars that shine in still water and nowhere above it: a band of them
    /// across the pool, thick in the middle. `skew` turns the band.
    fn drowned_stars(&mut self, room: &Room, skew: [f32; 2]) -> EngineResult<()> {
        let mut rng = Rng::new(0x5EC0);
        let turn = Vec2::new(1., skew[0] + 0.45).normalize();
        let tints = [
            rgb(150, 110, 255),
            rgb(196, 180, 255),
            rgb(236, 240, 255),
            rgb(110, 150, 255),
            rgb(255, 214, 170),
        ];
        let count = (room.size.x * room.size.z * 0.42) as usize;
        for i in 0..count {
            let along = rng.range([-1., 1.]);
            let off = (rng.f32() + rng.f32() + rng.f32() - 1.5) * 0.62;
            let q = turn * along + turn.perp() * off;
            let p = Vec3::new(q.x * room.size.x * 0.93, 0., q.y * room.size.z * 0.93);
            let depth = room.air(p + Y * 0.6);
            if depth < 0.4 {
                continue;
            }
            let big = rng.f32().powi(5);
            let r = 0.022 + 0.06 * big;
            let c = tints[(rng.f32() * tints.len() as f32) as usize % tints.len()];
            let at = p + Y * STAR_M;
            // A flat four-pointed spark, just under the surface.
            let long = r * if i % 3 == 0 { 3.6 } else { 2.2 };
            let turn = Quat::from_rotation_y(rng.range([0., PI]));
            let [u, v] = [turn * X, turn * Z];
            self.spark(at, u, v, long, c)?;
        }
        // They light what stands over them, brightest along the band.
        for (k, c) in [
            (-0.62, tints[0]),
            (-0.2, tints[3]),
            (0.2, tints[1]),
            (0.62, tints[0]),
        ] {
            let q = turn * k;
            self.lamps.push((
                Vec3::new(q.x * room.size.x, 2.2, q.y * room.size.z),
                c,
                room.size.x * 0.9,
                room.size.x * 0.75,
            ));
        }
        Ok(())
    }

    /// The bath's colonnade: fluted columns in a ring, most of them whole,
    /// a broken ring beam on their heads, and the Sirens' arch at the back.
    fn bath_ring(&mut self, room: &Room) -> EngineResult<()> {
        const COLUMNS: usize = 14;
        let ring = Vec2::new(room.size.x * 0.62, room.size.z * 0.62);
        let marble = rgb(206, 208, 196);
        let spot = |i: usize| {
            // Turned so that the three ways in pass between two columns.
            let a = TAU * (i as f32 + 0.9) / COLUMNS as f32;
            Vec3::new(a.cos() * ring.x, 0., a.sin() * ring.y)
        };
        let whole = |i: usize| ![3, 4, 9].contains(&(i % COLUMNS));
        for i in 0..COLUMNS {
            let h = if whole(i) {
                9.2
            } else {
                [2.4, 5.1, 3.6][i % 3]
            };
            self.column(spot(i), h, whole(i), marble)?;
            if i % 3 == 1 {
                // The water lights them from below.
                self.lamps
                    .push((spot(i) * 0.86 + Y * 1.4, rgb(92, 224, 206), 9., 12.));
            }
        }
        // Day falls through the eye of the dome.
        self.lamps.push((Y * 13., rgb(190, 238, 226), 80., 30.));
        for i in 0..COLUMNS {
            if !(whole(i) && whole(i + 1)) || i == 7 {
                continue;
            }
            let (a, b) = (spot(i) + Y * 9.75, spot(i + 1) + Y * 9.75);
            let z = (b - a).normalize();
            let half = a.distance(b) * 0.5 + 0.35;
            add_turned_box(
                &mut self.stone,
                (a + b) * 0.5,
                [z.cross(Y), Y, z],
                Vec3::new(0.62, 0.5, half),
                marble,
            )?;
            add_turned_box(
                &mut self.stone,
                (a + b) * 0.5 + Y * 0.62,
                [z.cross(Y), Y, z],
                Vec3::new(0.8, 0.14, half + 0.12),
                rgb(182, 188, 176),
            )?;
        }
        Ok(())
    }

    fn column(&mut self, at: Vec3, h: f32, whole: bool, c: Color) -> EngineResult<()> {
        let r = 0.78;
        self.stops
            .push((at + Y * h * 0.5, Vec3::new(r, h * 0.5, r)));
        self.stone
            .add_box(at + Y * 0.02, Vec3::new(2.3, 0.75, 2.3), rgb(172, 180, 168))?;
        let wet = rgb(120, 150, 132);
        turned(
            &mut self.stone,
            at,
            [
                (0.3, 1.02, 0.),
                (0.55, 1.06, 0.),
                (0.72, 0.9, 0.),
                (0.85, 0.84, 0.05),
                (1.5, 0.83, 0.07),
            ],
            28,
            wet,
        )?;
        if whole {
            turned(
                &mut self.stone,
                at,
                [
                    (1.49, 0.82, 0.07),
                    (h * 0.5, 0.81, 0.07),
                    (h - 0.95, 0.7, 0.06),
                    (h - 0.9, 0.78, 0.),
                    (h - 0.72, 0.8, 0.),
                    (h - 0.4, 1.02, 0.),
                    (h - 0.3, 1.04, 0.),
                ],
                28,
                c,
            )?;
            self.stone
                .add_box(at + Y * (h - 0.1), Vec3::new(2.2, 0.42, 2.2), c)?;
        } else {
            turned(
                &mut self.stone,
                at,
                [(1.49, 0.82, 0.07), (h - 0.5, 0.78, 0.06)],
                28,
                c,
            )?;
            // Snapped, not sawn: wedges of stone stand up on the break.
            for k in 0..5 {
                let d = Vec2::from_angle(k as f32 * 1.3) * 0.36;
                let foot = at + Vec3::new(d.x, h - 0.7, d.y);
                spike(
                    &mut self.stone,
                    &[
                        (foot, 0.4),
                        (
                            foot + Vec3::new(d.x * 0.5, 0.5 + 0.13 * k as f32, d.y * 0.5),
                            0.12,
                        ),
                    ],
                    k as u64 + 3,
                    c,
                )?;
            }
        }
        Ok(())
    }
}

/// How high over the rock floor the stars lie: a finger under the water.
const STAR_M: f32 = 0.36;
