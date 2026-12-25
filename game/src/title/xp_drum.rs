//! The XP drum on its little stand, left of the density lever: a brass
//! counting drum with the five experience rates engraved on its moon-glass
//! faces, seen through the window of its case. It is rolled by dragging it, with the wheel over it, or by a
//! click on the face above (faster) or below (slower): it gathers speed, drops
//! into its detent with a click and rocks once. Small and off to the side on
//! purpose (Arnd, 2026-12-24). Only the projected hit area uses screen space.
use super::population::{block, clunk_gain, cylinder, gold, iron, quad, Swing};
use super::*;
use solvane_rules::XpRate;

/// Where the case stands, on its stand, and how far it is turned to the eye.
/// Far enough in from the side to be on screen at 4:3 too.
const AT: Vec3 = Vec3::new(-1.3, 0.74, 3.2);
const YAW: f32 = 21.0;
/// The drum's axle above the case's foot.
const AXLE_Y: f32 = 0.175;
/// The drum: an eight-sided roller, so one face is an eighth of a turn.
const SIDES: usize = 8;
const STEP: f32 = 360.0 / SIDES as f32;
/// From the axle to the middle of a face, and half the drum's length.
const FACE_R: f32 = 0.1;
const HALF_W: f32 = 0.105;
/// The face in the window looks up at the eye by this much.
const TILT: f32 = 16.0;
/// A plate of moon-glass on a face.
const PLATE: (f32, f32) = (0.194, 0.0647);
/// The case's cheeks: how far out, and their round top.
const CHEEK_X: f32 = 0.13;
const CHEEK_R: f32 = 0.135;
/// How far a drum with no face left to show gives before it falls back.
const GIVE: f32 = 7.0;
/// The hit box, in the case's own metres: half width, height, half depth.
const BOX: Vec3 = Vec3::new(0.2, 0.36, 0.14);
/// A pointer that moved less than this between press and release clicked.
const CLICK_PX: f32 = 5.0;

/// Old brass, handled for years: tarnish in blotches, fine scratches, and the
/// bright metal rubbed bare between them.
const OLD_BRASS_WGSL: &str = r#"
fn h3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn vn(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(h3(i), h3(i + vec3<f32>(1.0, 0.0, 0.0)), u.x),
                   mix(h3(i + vec3<f32>(0.0, 1.0, 0.0)), h3(i + vec3<f32>(1.0, 1.0, 0.0)), u.x), u.y),
               mix(mix(h3(i + vec3<f32>(0.0, 0.0, 1.0)), h3(i + vec3<f32>(1.0, 0.0, 1.0)), u.x),
                   mix(h3(i + vec3<f32>(0.0, 1.0, 1.0)), h3(i + vec3<f32>(1.0, 1.0, 1.0)), u.x), u.y), u.z);
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let p = m.object_pos;
    let blotch = vn(p * 26.0) * 0.55 + vn(p * 61.0) * 0.3 + vn(p * 150.0) * 0.15;
    let tarnish = smoothstep(0.42, 0.68, blotch);
    let grain = vn(p * vec3<f32>(420.0, 60.0, 420.0));
    let scratch = smoothstep(0.93, 0.99, vn(p * vec3<f32>(35.0, 700.0, 35.0) + vec3<f32>(p.y * 90.0, 0.0, 0.0)));
    var col = base.color.rgb * (0.82 + 0.3 * grain);
    col = mix(col, col * vec3<f32>(0.42, 0.40, 0.36), tarnish);
    col = mix(col, vec3<f32>(0.95, 0.74, 0.40), scratch * 0.6);
    o.color = vec4<f32>(col, 1.0);
    o.metallic = mix(0.95, 0.6, tarnish);
    o.roughness = clamp(0.30 + 0.32 * tarnish + 0.12 * grain - 0.1 * scratch, 0.2, 0.9);
    return o;
}
"#;

fn aged() -> Color {
    rgb(142, 98, 46)
}

#[derive(Default)]
pub(super) struct Drum {
    case: Option<EntityId>,
    roller: Option<EntityId>,
    faces: Vec<CustomMaterialId>,
    value: XpRate,
    /// The roller's turn: a face is in the window at [`rest`].
    swing: Swing,
    /// 1 at a knock, fading: the face flashes.
    knock: f32,
    /// It has knocked since it last left its detent.
    rang: bool,
    /// Where the pointer went down on it, the turn it had then, and whether
    /// the pointer has moved since.
    grabbed: Option<(f32, f32, bool)>,
    /// The wheel's turn not yet spent on a face.
    wheel: f32,
    changed: bool,
    clicks: u32,
    /// Scripted steps for a verify run: (title age, up or down).
    steps: Vec<(f32, i8)>,
}

impl Drum {
    pub(super) fn dragging(&self) -> bool {
        self.grabbed.is_some()
    }

    /// One face on (or back). With none left it gives a little and falls back.
    fn step(&mut self, by: i8) -> XpRate {
        let next = stepped(self.value, by);
        if next == self.value {
            self.swing.deg += GIVE * by.signum() as f32;
        }
        next
    }
}

/// The roller's turn with `value` in the window.
fn rest(value: XpRate) -> f32 {
    (value as u8 as f32 - 2.0) * STEP
}

fn stepped(value: XpRate, by: i8) -> XpRate {
    let last = XpRate::ALL.len() as i8 - 1;
    XpRate::ALL[(value as i8 + by).clamp(0, last) as usize]
}

fn nearest(deg: f32) -> XpRate {
    stepped(XpRate::Normal, (deg / STEP).round() as i8)
}

fn roller_place(deg: f32) -> Place {
    Place::new(0.0, AXLE_Y, 0.0).with_pitch_deg(deg - TILT)
}

/// The direction `deg` above the front, seen from the axle.
fn spoke(deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec3::new(0.0, s, c)
}

/// The roller about its axle (along X): eight bronze faces with brass edges,
/// a flange at each end and the knurled wheel on the right. The three faces
/// without a rate carry brass ribs.
fn roller() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let half = (STEP * 0.5).to_radians();
    let edge = FACE_R / half.cos();
    for k in 0..SIDES {
        let mid = (k as f32 - 2.0) * STEP;
        let (n, lo, hi) = (
            spoke(mid),
            spoke(mid - STEP * 0.5) * edge,
            spoke(mid + STEP * 0.5) * edge,
        );
        let x = Vec3::X * HALF_W;
        quad(&mut m, [lo - x, lo + x, hi + x, hi - x], n, aged())?;
        cylinder(&mut m, hi, Vec3::X, 0.006, HALF_W * 2.0, gold())?;
        if k >= XpRate::ALL.len() {
            for i in -4..=4 {
                cylinder(
                    &mut m,
                    n * FACE_R + Vec3::X * i as f32 * 0.021,
                    spoke(mid + 90.0),
                    0.004,
                    0.06,
                    gold(),
                )?;
            }
        }
    }
    for side in [-1.0f32, 1.0] {
        cylinder(
            &mut m,
            Vec3::X * side * (HALF_W + 0.003),
            Vec3::X,
            edge + 0.008,
            0.008,
            gold(),
        )?;
    }
    // The axle through both cheeks, a cap on the left, the wheel on the right.
    cylinder(&mut m, Vec3::ZERO, Vec3::X, 0.016, 0.33, brass_colour())?;
    cylinder(&mut m, Vec3::X * -0.152, Vec3::X, 0.03, 0.014, gold())?;
    let wheel = Vec3::X * 0.172;
    cylinder(&mut m, wheel, Vec3::X, 0.061, 0.03, aged())?;
    cylinder(&mut m, wheel, Vec3::X, 0.05, 0.036, gold())?;
    cylinder(&mut m, wheel, Vec3::X, 0.02, 0.046, brass_colour())?;
    for k in 0..36 {
        cylinder(
            &mut m,
            wheel + spoke(k as f32 * 10.0) * 0.061,
            Vec3::X,
            0.0035,
            0.028,
            gold(),
        )?;
    }
    Ok(m)
}

/// A cheek of the case: a plate with a round top, `t` thick about `x`.
fn cheek(m: &mut Mesh, x: f32, r: f32, t: f32, color: Color) -> EngineResult<()> {
    let axle = Vec3::Y * AXLE_Y;
    // Up the front, over the top, down the back and closed at the foot.
    let mut rim = vec![Vec3::new(0.0, 0.03, r)];
    rim.extend((0..=24).map(|k| axle + spoke(k as f32 * 7.5) * r));
    rim.push(Vec3::new(0.0, 0.03, -r));
    rim.push(rim[0]);
    for pair in rim.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for side in [-1.0f32, 1.0] {
            let out = Vec3::X * (x + side * t * 0.5);
            let pts = [axle * 0.6 + out, a + out, b + out];
            let mut ids = Vec::with_capacity(3);
            for p in pts {
                let id = m.add_point(p)?;
                m.set_point_color(id, color)?;
                m.set_point_normal(id, Vec3::X * side)?;
                ids.push(id);
            }
            if side > 0.0 {
                ids.swap(1, 2);
            }
            m.add_triangle(ids[0], ids[1], ids[2])?;
        }
        let normal = Vec3::X.cross(b - a).normalize();
        let (l, r) = (Vec3::X * (x - t * 0.5), Vec3::X * (x + t * 0.5));
        quad(m, [a + l, a + r, b + r, b + l], normal, color)?;
    }
    Ok(())
}

/// The stand: a round top on a turned column with three swept feet, its foot
/// at the floor.
fn stand() -> EngineResult<Mesh> {
    let all = |_: f32, _: f32| true;
    let h = AT.y;
    let top = [
        (0.225, h),
        (0.235, h - 0.008),
        (0.235, h - 0.02),
        (0.215, h - 0.03),
        (0.06, h - 0.04),
    ];
    let mut m = lathe(&[(0.0, h), (0.225, h)], 40, aged(), Facing::Up, &all)?;
    m.append_translated(&lathe(&top, 40, gold(), Facing::Out, &all)?, Vec3::ZERO)?;
    let column = [
        (0.06, h - 0.04),
        (0.034, h - 0.07),
        (0.028, h - 0.1),
        (0.044, h - 0.115),
        (0.044, h - 0.13),
        (0.026, h - 0.15),
        (0.022, 0.42),
        (0.03, 0.34),
        (0.05, 0.27),
        (0.054, 0.24),
        (0.04, 0.2),
        (0.03, 0.18),
        (0.05, 0.165),
        (0.05, 0.12),
        (0.0, 0.09),
    ];
    m.append_translated(&lathe(&column, 28, aged(), Facing::Out, &all)?, Vec3::ZERO)?;
    for y in [h - 0.122, 0.142] {
        m.append_translated(&torus(0.047, 0.006, 28, 8, gold())?, Vec3::Y * y)?;
    }
    for k in 0..3 {
        // Each foot swings out and down in short lengths to a ball.
        let out = Quat::from_rotation_y((60.0 + 120.0 * k as f32).to_radians()) * Vec3::Z;
        let at = |s: f32| out * (0.03 + 0.2 * s) + Vec3::Y * (0.145 * (1.0 - s).powf(1.7) + 0.02);
        for j in 0..8 {
            let (a, b) = (at(j as f32 / 8.0), at((j + 1) as f32 / 8.0));
            let r = 0.017 - 0.0009 * j as f32;
            cylinder(
                &mut m,
                (a + b) * 0.5,
                b - a,
                r,
                a.distance(b) + 0.004,
                aged(),
            )?;
        }
        m.append_translated(&Shape::ball(Vec3::ZERO, 0.02, gold())?, at(1.0))?;
    }
    Ok(m)
}

/// The case: a stepped iron foot, two cheeks, the hood over the drum's back
/// and top with a brass lip, and the apron under the window.
fn case() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    block(
        &mut m,
        Vec3::new(0.0, 0.014, 0.0),
        Vec3::new(0.172, 0.008, 0.158),
        0.0,
        gold(),
    )?;
    block(
        &mut m,
        Vec3::new(0.0, 0.03, 0.0),
        Vec3::new(0.16, 0.012, 0.147),
        0.0,
        iron(),
    )?;
    for (x, z) in [
        (-0.15, -0.135),
        (0.15, -0.135),
        (0.15, 0.135),
        (-0.15, 0.135),
    ] {
        m.append_translated(
            &Shape::ball(Vec3::ZERO, 0.014, brass_colour())?,
            Vec3::new(x, 0.012, z),
        )?;
        m.append_translated(
            &Shape::ball(Vec3::ZERO, 0.007, gold())?,
            Vec3::new(x * 1.02, 0.042, z * 1.04),
        )?;
    }
    for side in [-1.0f32, 1.0] {
        // A brass plate with a smaller bronze one proud of it on both faces.
        cheek(&mut m, side * CHEEK_X, CHEEK_R, 0.012, gold())?;
        cheek(&mut m, side * CHEEK_X, CHEEK_R - 0.014, 0.02, aged())?;
        for k in 0..7 {
            let at = Vec3::Y * AXLE_Y + spoke(k as f32 * 30.0) * (CHEEK_R - 0.026);
            m.append_translated(
                &Shape::ball(Vec3::ZERO, 0.0055, gold())?,
                at + Vec3::X * side * (CHEEK_X + 0.01),
            )?;
        }
        // A bead at each side of the window marks the face that counts.
        let bead = Vec3::Y * AXLE_Y + spoke(TILT) * (CHEEK_R + 0.004);
        m.append_translated(
            &Shape::ball(Vec3::ZERO, 0.011, gold())?,
            bead + Vec3::X * side * CHEEK_X,
        )?;
    }
    // The hood, from above the window over the top and down the back.
    let axle = Vec3::Y * AXLE_Y;
    let (from, to, n) = (68.0f32, 200.0f32, 18);
    let x = Vec3::X * (CHEEK_X - 0.006);
    let at = |k: usize| from + (to - from) * k as f32 / n as f32;
    for k in 0..n {
        let (a, b, out) = (
            spoke(at(k)),
            spoke(at(k + 1)),
            spoke((at(k) + at(k + 1)) * 0.5),
        );
        for (r, normal) in [(CHEEK_R - 0.006, out), (CHEEK_R - 0.012, -out)] {
            quad(
                &mut m,
                [
                    axle + a * r - x,
                    axle + a * r + x,
                    axle + b * r + x,
                    axle + b * r - x,
                ],
                normal,
                aged(),
            )?;
        }
    }
    for deg in [from, 90.0, 112.0] {
        cylinder(
            &mut m,
            axle + spoke(deg) * (CHEEK_R - 0.007),
            Vec3::X,
            0.008,
            CHEEK_X * 2.0,
            gold(),
        )?;
    }
    // The apron, with the frame of the name plate.
    block(
        &mut m,
        Vec3::new(0.0, 0.074, CHEEK_R - 0.012),
        Vec3::new(CHEEK_X, 0.034, 0.006),
        0.0,
        aged(),
    )?;
    block(
        &mut m,
        Vec3::new(0.0, 0.107, CHEEK_R - 0.01),
        Vec3::new(CHEEK_X, 0.005, 0.01),
        0.0,
        gold(),
    )?;
    block(
        &mut m,
        Vec3::new(0.0, 0.073, CHEEK_R - 0.006),
        Vec3::new(0.066, 0.0265, 0.005),
        0.0,
        gold(),
    )?;
    for x in [-0.1, 0.1] {
        m.append_translated(
            &Shape::ball(Vec3::ZERO, 0.0065, gold())?,
            Vec3::new(x, 0.073, CHEEK_R - 0.006),
        )?;
    }
    // The collar the moonstone sits in.
    cylinder(
        &mut m,
        axle + Vec3::Y * CHEEK_R,
        Vec3::Y,
        0.03,
        0.02,
        gold(),
    )?;
    Ok(m)
}

/// What the tooltip says a rate means.
fn meaning(rate: XpRate) -> &'static str {
    match rate {
        XpRate::Slowest => "A level takes five times as long.",
        XpRate::Slow => "A level takes two thirds longer.",
        XpRate::Normal => "The usual pace.",
        XpRate::Fast => "Levels come half again as fast.",
        XpRate::Fastest => "Levels come twice as fast.",
    }
}

impl Title {
    pub fn sync_xp_rate(&mut self, saved: XpRate) {
        if !self.drum.dragging() {
            self.drum.value = saved;
        }
    }

    pub fn take_xp_rate(&mut self) -> Option<XpRate> {
        (!self.drum.dragging() && std::mem::take(&mut self.drum.changed)).then_some(self.drum.value)
    }

    /// A verify run rolls the drum at these title ages (seconds).
    pub fn script_drum(&mut self, steps: Vec<(f32, i8)>) {
        self.drum.steps = steps;
    }

    pub(super) fn build_drum(&mut self, world: &mut World) -> EngineResult<()> {
        let brass = world.add_material(CustomMaterial::new("title_old_brass", OLD_BRASS_WGSL))?;
        let stand = self.spawn(world, stand()?, Vec3::new(AT.x, 0.0, AT.z), YAW)?;
        world.set_custom_material(stand, brass)?;
        let id = self.spawn(world, case()?, AT, YAW)?;
        world.set_custom_material(id, brass)?;
        self.drum.case = Some(id);
        let name = plate_material(world, "title_xp".into(), 0.12, 0.3)?;
        let plate = world.spawn(panel(0.122, 0.0457, &self.pictures.xp[0], 0.0)?);
        world.set_custom_material(plate, name)?;
        world.attach(plate, id, Place::new(0.0, 0.073, CHEEK_R + 0.0005))?;
        self.entities.push(plate);

        self.drum.swing = Swing {
            deg: rest(self.drum.value),
            speed: 0.0,
        };
        let roller = world.spawn(roller()?);
        world.set_custom_material(roller, brass)?;
        world.attach(roller, id, roller_place(self.drum.swing.deg))?;
        self.entities.push(roller);
        self.drum.roller = Some(roller);
        for (rate, pic) in XpRate::ALL.into_iter().zip(&self.pictures.xp[1..]) {
            let mat = plate_material(
                world,
                format!("title_xp_{}", rate as u8),
                0.0,
                0.37 * rate as u8 as f32,
            )?;
            let face = world.spawn(panel(PLATE.0, PLATE.1, pic, 0.0)?);
            world.set_custom_material(face, mat)?;
            let at = spoke(rest(rate)) * (FACE_R + 0.003);
            world.attach(
                face,
                roller,
                Place::new(0.0, at.y, at.z).with_pitch_deg(-rest(rate)),
            )?;
            self.entities.push(face);
            self.drum.faces.push(mat);
        }
        let glow = world.add_material(
            CustomMaterial::new("title_xp_stone", lit(MOON_WGSL)).param(0, [0.19, 0.83, 1.0, 0.68]),
        )?;
        let stone = world.spawn(Shape::ball(Vec3::ZERO, 0.026, rgb(115, 224, 255))?);
        world.set_custom_material(stone, glow)?;
        world.attach(stone, id, Place::new(0.0, AXLE_Y + CHEEK_R + 0.02, 0.0))?;
        self.entities.push(stone);
        Ok(())
    }

    /// The case on screen: its box, and the axle's height and a face's
    /// distance from it in the same units.
    fn drum_on_screen(&self, world: &World, size: Vec2) -> EngineResult<Option<(Rect, f32, f32)>> {
        let Some(id) = self.drum.case else {
            return Ok(None);
        };
        let t = world.world_transform(id)?;
        let see = |p: Vec3| {
            world
                .screen_point(t.transform_point3(p), size.x, size.y)
                .map(|q| pos2(q.x, q.y))
        };
        let mut hit: Option<Rect> = None;
        for x in [-BOX.x, BOX.x] {
            for y in [0.0, BOX.y] {
                for z in [-BOX.z, BOX.z] {
                    let Some(q) = see(Vec3::new(x, y, z)) else {
                        return Ok(None);
                    };
                    hit = Some(hit.map_or(Rect::from_min_max(q, q), |r| {
                        r.union(Rect::from_min_max(q, q))
                    }));
                }
            }
        }
        let front = |deg: f32| see(Vec3::Y * AXLE_Y + spoke(deg) * FACE_R);
        let (Some(hit), Some(mid), Some(up)) = (hit, front(TILT), front(TILT + STEP)) else {
            return Ok(None);
        };
        Ok(Some((hit, mid.y, (mid.y - up.y).abs().max(1.0))))
    }

    /// Rolls the drum by the pointer, the wheel, Page Up and Page Down.
    /// True while the pointer is on it, so the plates behind take no hover.
    pub(super) fn drum_input(
        &mut self,
        world: &mut World,
        frame: &Frame,
        age: f32,
    ) -> EngineResult<bool> {
        use engine::egui::{CursorIcon, Key};
        let Some(roller) = self.drum.roller else {
            return Ok(false);
        };
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = Vec2::new(ui.size().x, ui.size().y);
        let Some((hit, mid_y, face_px)) = self.drum_on_screen(world, size)? else {
            return Ok(false);
        };
        let enabled = self.listening && self.leaving.is_none() && age >= INTRO_S;
        let contact = enabled.then(|| {
            (
                ui.hit_rect("title-xp-drum", hit),
                ui.wheel_rect("title-xp-wheel", hit),
            )
        });
        let (hover, down, turned) = contact.map_or((false, false, 0.0), |(h, w)| {
            (h.hovered, h.pressed, w.wheel.y)
        });
        let pointer = ui.pointer();
        let dt = frame.dt.min(0.1);
        let drum = &mut self.drum;

        // The pointer rolls the faces with it: down brings the one above.
        let mut by = 0i8;
        if let (true, Some(q)) = (down, pointer) {
            let (y0, from, moved) = drum.grabbed.unwrap_or((q.y, drum.swing.deg, false));
            let moved = moved || (q.y - y0).abs() > CLICK_PX;
            drum.grabbed = Some((y0, from, moved));
            if moved {
                let to = from + (q.y - y0) / face_px * STEP;
                let ends = (rest(XpRate::Slowest) - GIVE, rest(XpRate::Fastest) + GIVE);
                glide(
                    &mut drum.swing.deg,
                    &mut drum.swing.speed,
                    to.clamp(ends.0, ends.1),
                    700.0,
                    dt,
                );
            }
        } else if let Some((y0, _, moved)) = drum.grabbed.take() {
            if !moved {
                by = if y0 < mid_y { 1 } else { -1 };
            }
        }
        drum.wheel = if hover { drum.wheel + turned } else { 0.0 };
        if drum.wheel.abs() >= 20.0 {
            by = drum.wheel.signum() as i8;
            drum.wheel = 0.0;
        }
        if enabled {
            by += frame
                .ui
                .ctx()
                .input(|i| i.key_pressed(Key::PageUp) as i8 - i.key_pressed(Key::PageDown) as i8);
        }
        if drum.steps.first().is_some_and(|s| age >= s.0) {
            by = drum.steps.remove(0).1;
        }

        let held = drum.grabbed.is_some_and(|g| g.2);
        let next = if held {
            nearest(drum.swing.deg)
        } else {
            drum.step(by)
        };
        let knock = if held {
            0.0
        } else {
            drum.swing.fall(rest(next), dt)
        };
        // A face rolled into the window by hand clicks past its detent.
        let passed = held && next != drum.value;
        let ring = if passed {
            Some(0.35)
        } else {
            clunk_gain(knock, !drum.rang)
        };
        drum.rang = (drum.rang || knock > 0.0) && !held && next == drum.value;
        drum.changed |= next != drum.value;
        drum.value = next;
        if knock > 40.0 || passed {
            drum.knock = 1.0;
        }
        drum.knock *= (-dt * 6.0).exp();
        world.set_place(roller, roller_place(drum.swing.deg))?;
        for (rate, &mat) in XpRate::ALL.into_iter().zip(&drum.faces) {
            let glow = if rate == next {
                0.32 + 0.35 * hover as u8 as f32 + 0.8 * drum.knock
            } else {
                0.0
            };
            world.set_material_param(mat, 0, [glow, rate as u8 as f32 * 0.37, 0.0, 0.0])?;
        }
        if hover || held {
            frame.ui.ctx().set_cursor_icon(if held {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
            let title = format!("Experience \u{00d7}{}", next.times());
            let lines = [
                (meaning(next), "body"),
                (
                    "Kills, quests and discoveries, for everyone in the worlds you host.",
                    "quiet",
                ),
            ];
            ui.tooltip(
                "title-xp-tip",
                pos2(hit.center().x - 215.0, hit.top() - 104.0),
                &engine::ui_skin::Tooltip {
                    title: &title,
                    title_color: None,
                    lines: &lines,
                    width: 270.0,
                },
            );
        }
        self.tick.poll()?;
        if let Some(gain) = ring {
            self.drum.clicks += 1;
            let tune = engine::rng::lowbias32(self.tick.plays()) as f32 / u32::MAX as f32;
            self.tick.play(world, gain, tune);
        }
        world.report("xp_drum_clicks", self.drum.clicks);
        world.report("xp_rate", next.times());
        Ok(hover || self.drum.dragging())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drum_stops_at_every_rate_and_at_both_ends() {
        let mut drum = Drum::default();
        assert_eq!(drum.value.times(), 1.0);
        let mut seen = vec![];
        for by in [-1, -1, -1, 1, 1, 1, 1, 1] {
            let next = drum.step(by);
            for _ in 0..120 {
                drum.swing.fall(rest(next), 1.0 / 60.0);
            }
            assert_eq!(
                drum.swing,
                Swing {
                    deg: rest(next),
                    speed: 0.0
                }
            );
            assert_eq!(nearest(drum.swing.deg), next);
            drum.value = next;
            seen.push(next.times());
        }
        assert_eq!(seen, [0.6, 0.2, 0.2, 0.6, 1.0, 1.5, 2.0, 2.0]);
        // Dragged past an end, it still falls back to a rate.
        assert_eq!(nearest(rest(XpRate::Fastest) + 60.0), XpRate::Fastest);
        assert_eq!(nearest(-500.0), XpRate::Slowest);
    }
}
