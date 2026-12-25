//! The monster-density lever beneath the orrery: a cast-iron throw lever
//! with a brass ball grip, swung through a notched quadrant to one of three
//! moon-glass tabs (one, two or three beast heads). It is dragged by its
//! grip, or a tab is clicked and the lever throws itself there: a slow
//! start, a hard knock into the notch, a small bounce and the latch drops.
//! Only the projected hit area uses screen space.
use super::*;
use solvane_areas::overland_cells::Population;

/// Where the stand sits, in front of the band.
const Z: f32 = HEART.z + BAND_R + 0.065;
/// The lever's pivot, low in the lever frame (a signal-box lever comes up
/// out of its frame).
const HUB_Y: f32 = 0.02;
/// The top of the lever frame.
const FRAME_Y: f32 = 0.30;
/// The middle of the title plate on the frame's front.
const TITLE_Y: f32 = 0.225;
/// How far the lever leans for Low and High, in degrees.
const STOP: f32 = 40.0;
/// How far the quadrant runs either side of upright.
const SPAN: f32 = STOP + 12.0;
/// The quadrant's iron plate and its notched brass rim, from the pivot.
const PLATE: (f32, f32) = (0.22, 0.74);
const RIM: (f32, f32) = (0.48, 0.56);
/// Half the width of a notch, in degrees.
const NOTCH: f32 = 3.2;
/// The tabs' middles from the pivot, and their size.
const TAB_R: f32 = 0.79;
const TAB: (f32, f32) = (0.46, 0.18);
/// The grip's middle from the pivot.
const GRIP_R: f32 = 0.62;
/// The lever's front, ahead of the quadrant.
const LEVER_Z: f32 = 0.07;
/// The latch block's middle when seated, and how far it lifts.
const LATCH_R: f32 = 0.52;
const LATCH_LIFT: f32 = 0.08;
/// A thrown lever falls towards its notch like this (degrees/s²) ...
const THROW_ACCEL: f32 = 1500.0;
/// ... no faster than this (degrees/s) ...
const THROW_TOP: f32 = 330.0;
/// ... and comes back off the stop with this share of its speed.
const BOUNCE: f32 = 0.24;

#[derive(Default)]
pub(super) struct Slide {
    case: Option<EntityId>,
    lever: Option<EntityId>,
    latch: Option<EntityId>,
    plates: Vec<CustomMaterialId>,
    value: Population,
    swing: Swing,
    /// 0 seated in its notch .. 1 lifted clear of the rim.
    lift: f32,
    /// 1 at a knock, fading: the tab flashes and the stand jolts.
    knock: f32,
    /// The lever has knocked since it last moved off its notch: a bounce
    /// after that sounds only if it is a real one.
    rang: bool,
    pub(super) dragging: bool,
    changed: bool,
    /// Scripted throws for a verify run: (title age, value).
    throws: Vec<(f32, Population)>,
}

/// The lever's lean (degrees, + to the right, towards High) and its speed.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Swing {
    pub(super) deg: f32,
    pub(super) speed: f32,
}

impl Swing {
    /// A free lever falls into the notch at `target`: it gathers speed, hits
    /// the stop hard, bounces back a little and falls in again. Returns the
    /// speed of a knock this step (0 without one).
    pub(super) fn fall(&mut self, target: f32, dt: f32) -> f32 {
        let off = target - self.deg;
        if off.abs() < 0.05 && self.speed.abs() < 8.0 {
            *self = Swing {
                deg: target,
                speed: 0.0,
            };
            return 0.0;
        }
        self.speed = (self.speed + off.signum() * THROW_ACCEL * dt).clamp(-THROW_TOP, THROW_TOP);
        let next = self.deg + self.speed * dt;
        if (target - next).signum() != off.signum() {
            let hit = self.speed.abs();
            self.deg = target;
            self.speed = -self.speed * BOUNCE;
            if self.speed.abs() < 8.0 {
                self.speed = 0.0;
            }
            return hit;
        }
        self.deg = next;
        0.0
    }

    /// A lever held by the grip trails the hand: it is heavy.
    fn drag(&mut self, to: f32, dt: f32) {
        glide(
            &mut self.deg,
            &mut self.speed,
            to.clamp(-STOP - 7.0, STOP + 7.0),
            90.0,
            dt,
        );
    }
}

/// How loud the clunk of a knock at `speed` (degrees a second) plays, if at
/// all (Arnd: "a not so loud clunk"). The first knock of a fall always sounds,
/// so a lever let go beside its notch still clicks in; a bounce sounds only
/// if it is a real one, and far softer.
pub(super) fn clunk_gain(speed: f32, first: bool) -> Option<f32> {
    if speed <= 0. || (!first && speed < 30.) {
        return None;
    }
    let gain = (speed / THROW_TOP).min(1.).powf(0.75);
    Some(if first { gain.max(0.3) } else { gain })
}

fn stop(value: Population) -> f32 {
    (value as u8 as f32 - 1.) * STOP
}

fn nearest(deg: f32) -> Population {
    Population::ALL
        .into_iter()
        .min_by(|&a, &b| (stop(a) - deg).abs().total_cmp(&(stop(b) - deg).abs()))
        .unwrap_or_default()
}

/// A point `r` from the pivot, leaning `deg` to the right.
fn on_arc(deg: f32, r: f32) -> Vec2 {
    let a = deg.to_radians();
    Vec2::new(a.sin() * r, HUB_Y + a.cos() * r)
}

pub(super) fn cylinder(
    m: &mut Mesh,
    p: Vec3,
    axis: Vec3,
    radius: f32,
    len: f32,
    color: Color,
) -> EngineResult<()> {
    m.append_translated(
        &Shape::cylinder(p, axis, radius, len, 24, color)?,
        Vec3::ZERO,
    )
}

/// A box with flat faces of its own (sharp edges), turned `roll` degrees
/// about Z: half sizes `half`, middle `at`.
pub(super) fn block(
    m: &mut Mesh,
    at: Vec3,
    half: Vec3,
    roll: f32,
    color: Color,
) -> EngineResult<()> {
    let q = Quat::from_rotation_z(-roll.to_radians());
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    for (i, &n) in axes.iter().enumerate() {
        let (u, v) = (axes[(i + 1) % 3], axes[(i + 2) % 3]);
        let (hu, hv, hn) = (half[(i + 1) % 3], half[(i + 2) % 3], half[i]);
        for s in [1.0f32, -1.0] {
            let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
            let mut ids = Vec::with_capacity(4);
            for (a, b) in corners {
                let local = n * hn * s + u * hu * a * s + v * hv * b;
                let id = m.add_point(at + q * local)?;
                m.set_point_color(id, color)?;
                m.set_point_normal(id, q * n * s)?;
                ids.push(id);
            }
            m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        }
    }
    Ok(())
}

/// A block along the arc from `r0` to `r1` at `deg`, `w` wide and `d` deep.
fn spoke(
    m: &mut Mesh,
    deg: f32,
    (r0, r1): (f32, f32),
    w: f32,
    d: f32,
    z: f32,
    color: Color,
) -> EngineResult<()> {
    let mid = on_arc(deg, (r0 + r1) * 0.5);
    block(
        m,
        mid.extend(z),
        Vec3::new(w * 0.5, (r1 - r0) * 0.5, d * 0.5),
        deg,
        color,
    )
}

/// A flat face of four corners with its own normal.
pub(super) fn quad(m: &mut Mesh, pts: [Vec3; 4], normal: Vec3, color: Color) -> EngineResult<()> {
    let mut ids = Vec::with_capacity(4);
    for p in pts {
        let id = m.add_point(p)?;
        m.set_point_color(id, color)?;
        m.set_point_normal(id, normal)?;
        ids.push(id);
    }
    face(m, &ids, &pts, normal)
}

/// A solid ring sector about the pivot: radii `r`, leans `deg` (degrees),
/// from `z.0` back to `z.1` front.
fn arc_plate(
    m: &mut Mesh,
    r: (f32, f32),
    deg: (f32, f32),
    z: (f32, f32),
    color: Color,
) -> EngineResult<()> {
    let n = ((deg.1 - deg.0) / 2.0).ceil().max(1.0) as usize;
    let at = |k: usize, r: f32, z: f32| {
        on_arc(deg.0 + (deg.1 - deg.0) * k as f32 / n as f32, r).extend(z)
    };
    for k in 0..n {
        let (i0, i1, o0, o1) = (
            at(k, r.0, z.1),
            at(k + 1, r.0, z.1),
            at(k, r.1, z.1),
            at(k + 1, r.1, z.1),
        );
        quad(m, [i0, i1, o1, o0], Vec3::Z, color)?;
        let out = (at(k, 1.0, 0.) + at(k + 1, 1.0, 0.) - Vec3::Y * HUB_Y * 2.).normalize();
        let back = |p: Vec3| Vec3::new(p.x, p.y, z.0);
        quad(m, [o0, o1, back(o1), back(o0)], out, color)?;
        quad(m, [i0, i1, back(i1), back(i0)], -out, color)?;
    }
    for (k, side) in [(0, -1.0), (n, 1.0)] {
        let a = (if k == 0 { deg.0 } else { deg.1 }).to_radians();
        let normal = Vec3::new(a.cos(), -a.sin(), 0.) * side;
        let (i, o) = (at(k, r.0, z.1), at(k, r.1, z.1));
        quad(
            m,
            [i, o, Vec3::new(o.x, o.y, z.0), Vec3::new(i.x, i.y, z.0)],
            normal,
            color,
        )?;
    }
    Ok(())
}

pub(super) fn gold() -> Color {
    rgb(227, 174, 85)
}

fn bronze() -> Color {
    rgb(126, 67, 33)
}

pub(super) fn iron() -> Color {
    rgb(29, 34, 45)
}

/// The lever frame, the notched quadrant and the crown with the tabs' frames. All fixed parts share a mesh.
fn stand() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    // The lever frame: an iron block between a brass foot and a brass cap,
    // with the slot the lever comes up through.
    let mid = FRAME_Y * 0.5;
    block(
        &mut m,
        Vec3::new(0., mid, 0.),
        Vec3::new(0.76, mid, 0.17),
        0.,
        iron(),
    )?;
    block(
        &mut m,
        Vec3::new(0., 0.015, 0.),
        Vec3::new(0.79, 0.015, 0.19),
        0.,
        bronze(),
    )?;
    block(
        &mut m,
        Vec3::new(0., FRAME_Y + 0.012, 0.),
        Vec3::new(0.78, 0.012, 0.185),
        0.,
        gold(),
    )?;
    block(
        &mut m,
        Vec3::new(0., FRAME_Y + 0.025, LEVER_Z),
        Vec3::new(0.3, 0.002, 0.03),
        0.,
        rgb(8, 9, 12),
    )?;
    // The title plate's frame on the front.
    block(
        &mut m,
        Vec3::new(0., TITLE_Y, 0.172),
        Vec3::new(0.505, 0.072, 0.005),
        0.,
        bronze(),
    )?;
    for x in [-0.72, 0.72] {
        for z in [-0.14, 0.14] {
            m.append_translated(
                &Shape::ball(Vec3::ZERO, 0.02, gold())?,
                Vec3::new(x, FRAME_Y + 0.026, z),
            )?;
        }
        for y in [0.09, FRAME_Y - 0.06] {
            m.append_translated(
                &Shape::ball(Vec3::ZERO, 0.018, gold())?,
                Vec3::new(x, y, 0.172),
            )?;
        }
    }
    // The quadrant: an iron plate, and a brass rim cut by three notches.
    arc_plate(
        &mut m,
        PLATE,
        (-SPAN, SPAN),
        (-0.07, -0.035),
        rgb(50, 52, 58),
    )?;
    let mut edges = vec![-SPAN];
    for v in Population::ALL {
        edges.extend([stop(v) - NOTCH, stop(v) + NOTCH]);
    }
    edges.push(SPAN);
    for pair in edges.chunks(2) {
        arc_plate(&mut m, RIM, (pair[0], pair[1]), (-0.035, 0.0), gold())?;
    }
    // End stops: iron bosses at both ends of the rim.
    for deg in [-SPAN, SPAN] {
        spoke(
            &mut m,
            deg,
            (RIM.0 - 0.02, RIM.1 + 0.02),
            0.06,
            0.07,
            -0.01,
            iron(),
        )?;
    }
    // The crown above: a bronze arch carrying the three tabs in brass frames.
    let half = (TAB.0 * 0.5 / TAB_R).atan().to_degrees();
    let crown = (TAB_R - TAB.1 * 0.5 - 0.022, TAB_R + TAB.1 * 0.5 + 0.022);
    arc_plate(
        &mut m,
        crown,
        (-STOP - half - 3., STOP + half + 3.),
        (-0.06, -0.02),
        bronze(),
    )?;
    for v in Population::ALL {
        let at = on_arc(stop(v), TAB_R).extend(-0.016);
        block(
            &mut m,
            at,
            Vec3::new(TAB.0 * 0.5 + 0.014, TAB.1 * 0.5 + 0.014, 0.008),
            stop(v),
            gold(),
        )?;
        let q = Quat::from_rotation_z(-stop(v).to_radians());
        for (sx, sy) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let corner = Vec3::new(sx * (TAB.0 * 0.5 + 0.005), sy * (TAB.1 * 0.5 + 0.005), 0.0);
            m.append_translated(
                &Shape::ball(Vec3::ZERO, 0.011, bronze())?,
                at + q * corner + Vec3::Z * 0.008,
            )?;
        }
    }
    // Rivets along the crown and ribs cast on the rim.
    let mut deg = -STOP - half;
    while deg <= STOP + half + 0.01 {
        for r in [crown.0 + 0.01, crown.1 - 0.01] {
            m.append_translated(
                &Shape::ball(Vec3::ZERO, 0.009, gold())?,
                on_arc(deg, r).extend(-0.02),
            )?;
        }
        deg += 4.0;
    }
    let mut deg = -SPAN + 2.0;
    while deg < SPAN - 1.0 {
        if Population::ALL
            .into_iter()
            .all(|v| (deg - stop(v)).abs() > NOTCH + 1.5)
        {
            spoke(
                &mut m,
                deg,
                (RIM.0 + 0.012, RIM.1 - 0.012),
                0.012,
                0.008,
                0.002,
                bronze(),
            )?;
        }
        deg += 5.0;
    }
    Ok(m)
}

/// The lever about its pivot: iron bar, brass collar and ball grip, the
/// latch rod with its spring and squeeze handle.
fn lever() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let z = LEVER_Z;
    let top = GRIP_R - 0.05;
    // A cast bar, wider at the foot, with a brass ferrule under the grip.
    let steel = rgb(104, 104, 108);
    block(
        &mut m,
        Vec3::new(0., top * 0.5, z),
        Vec3::new(0.044, top * 0.5, 0.024),
        0.,
        steel,
    )?;
    block(
        &mut m,
        Vec3::new(0., 0.36, z + 0.026),
        Vec3::new(0.03, 0.04, 0.004),
        0.,
        gold(),
    )?;
    cylinder(
        &mut m,
        Vec3::new(0., GRIP_R - 0.085, z),
        Vec3::Y,
        0.05,
        0.05,
        gold(),
    )?;
    cylinder(
        &mut m,
        Vec3::new(0., GRIP_R - 0.115, z),
        Vec3::Y,
        0.056,
        0.014,
        bronze(),
    )?;
    m.append_translated(
        &Shape::ball(Vec3::ZERO, 0.075, brass_colour())?,
        Vec3::new(0., GRIP_R, z),
    )?;
    // Latch rod beside the bar, a coil spring on it, the squeeze handle.
    let x = 0.06;
    cylinder(&mut m, Vec3::new(x, 0.45, z), Vec3::Y, 0.01, 0.3, gold())?;
    for i in 0..8 {
        cylinder(
            &mut m,
            Vec3::new(x, 0.36 + i as f32 * 0.014, z),
            Vec3::Y,
            0.02,
            0.006,
            iron(),
        )?;
    }
    block(
        &mut m,
        Vec3::new(0.05, GRIP_R - 0.13, z + 0.014),
        Vec3::new(0.055, 0.012, 0.015),
        -14.,
        gold(),
    )?;
    block(
        &mut m,
        Vec3::new(x, 0.31, z - 0.01),
        Vec3::new(0.015, 0.015, 0.035),
        0.,
        iron(),
    )?;
    Ok(m)
}

/// The latch block that drops into a notch.
fn latch() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    block(
        &mut m,
        Vec3::ZERO,
        Vec3::new(0.026, 0.034, 0.048),
        0.,
        iron(),
    )?;
    block(
        &mut m,
        Vec3::new(0., 0.0, 0.05),
        Vec3::new(0.036, 0.04, 0.007),
        0.,
        gold(),
    )?;
    Ok(m)
}

fn lever_place(deg: f32) -> Place {
    Place::new(0., HUB_Y, 0.).with_roll_deg(-deg)
}

fn latch_place(lift: f32) -> Place {
    Place::new(0., LATCH_R + LATCH_LIFT * lift, 0.012)
}

impl Title {
    pub fn sync_population(&mut self, saved: Population) {
        if !self.slide.dragging {
            self.slide.value = saved;
        }
    }

    /// A verify run throws the lever at these title ages (seconds).
    pub fn script_lever(&mut self, throws: Vec<(f32, Population)>) {
        self.slide.throws = throws;
    }

    pub fn take_population(&mut self) -> Option<Population> {
        (!self.slide.dragging && std::mem::take(&mut self.slide.changed))
            .then_some(self.slide.value)
    }

    fn stand_place(&self, drop: f32) -> Place {
        let p = self.at(Vec3::new(0., -drop, Z));
        Place::new(p.x, p.y, p.z).with_yaw_deg(self.turn)
    }

    pub(super) fn build_slide(
        &mut self,
        world: &mut World,
        brass: CustomMaterialId,
    ) -> EngineResult<()> {
        let case = self.spawn(world, stand()?, Vec3::Z * Z, 0.)?;
        world.set_custom_material(case, brass)?;
        self.slide.case = Some(case);
        for (i, pic) in self.pictures.density.iter().enumerate() {
            let place = if i == 0 {
                Place::new(0., TITLE_Y, 0.178)
            } else {
                let deg = stop(Population::ALL[i - 1]);
                let at = on_arc(deg, TAB_R);
                Place::new(at.x, at.y, -0.006).with_roll_deg(-deg)
            };
            let (w, h) = if i == 0 { (0.96, 0.12) } else { TAB };
            let mat = plate_material(world, format!("title_density_{i}"), 0.1, 0.46 * i as f32)?;
            let id = world.spawn(panel(w, h, pic, 0.)?);
            world.attach(id, case, place)?;
            world.set_custom_material(id, mat)?;
            self.entities.push(id);
            if i > 0 {
                self.slide.plates.push(mat);
            }
        }
        self.slide.swing = Swing {
            deg: stop(self.slide.value),
            speed: 0.,
        };
        let id = world.spawn(lever()?);
        world.set_custom_material(id, brass)?;
        world.attach(id, case, lever_place(self.slide.swing.deg))?;
        self.entities.push(id);
        self.slide.lever = Some(id);
        let latch = world.spawn(latch()?);
        world.set_custom_material(latch, brass)?;
        world.attach(latch, id, latch_place(0.))?;
        self.entities.push(latch);
        self.slide.latch = Some(latch);
        let mat = world.add_material(
            CustomMaterial::new("title_selector", lit(MOON_WGSL)).param(0, [0.19, 0.83, 1., 0.68]),
        )?;
        let stone = world.spawn(Shape::ball(Vec3::ZERO, 0.042, rgb(115, 224, 255))?);
        world.set_custom_material(stone, mat)?;
        world.attach(stone, id, Place::new(0., GRIP_R, LEVER_Z + 0.064))?;
        self.entities.push(stone);
        Ok(())
    }

    pub(super) fn slide_input(
        &mut self,
        world: &mut World,
        frame: &Frame,
        age: f32,
    ) -> EngineResult<bool> {
        use engine::egui::{CursorIcon, Key};
        let (Some(case), Some(lever), Some(latch)) =
            (self.slide.case, self.slide.lever, self.slide.latch)
        else {
            return Ok(false);
        };
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.);
        let size = ui.size();
        let project = |x, y, z| {
            world
                .screen_point(self.at(Vec3::new(x, y, Z + z)), size.x, size.y)
                .map(|q| pos2(q.x, q.y))
        };
        let top = HUB_Y + TAB_R + TAB.1;
        let (Some(a), Some(b), Some(hub)) = (
            project(-0.8, top, 0.),
            project(0.8, 0.1, 0.2),
            project(0., HUB_Y, LEVER_Z),
        ) else {
            return Ok(false);
        };
        let enabled = self.listening && self.leaving.is_none() && age >= INTRO_S;
        let hit = Rect::from_two_pos(a, b).expand(4.);
        let contact = enabled.then(|| ui.hit_rect("orrery-density", hit));
        let hover = contact.as_ref().is_some_and(|h| h.hovered);
        let down = contact.as_ref().is_some_and(|h| h.pressed);
        let held = down || (!self.slide.dragging && contact.is_some_and(|h| h.clicked));
        let captured = enabled && (self.slide.dragging || held);
        let delta = frame.ui.ctx().input(|i| {
            i.key_pressed(Key::Plus) as i8 + i.key_pressed(Key::Equals) as i8
                - i.key_pressed(Key::Minus) as i8
        });
        // The pointer's lean about the pivot, as the lever would point at it.
        let aimed = ui.pointer().map(|q| {
            (q.x - hub.x)
                .atan2(hub.y - q.y)
                .to_degrees()
                .clamp(-SPAN, SPAN)
        });
        if hover || captured {
            frame.ui.ctx().set_cursor_icon(if captured {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
        }
        let dt = frame.dt.min(0.1);
        let slide = &mut self.slide;
        let mut knock = 0.;
        let next = if held {
            slide.swing.drag(aimed.unwrap_or(slide.swing.deg), dt);
            nearest(slide.swing.deg)
        } else {
            let scripted = slide.throws.first().filter(|t| age >= t.0).map(|t| t.1);
            let next = if let Some(v) = scripted {
                slide.throws.remove(0);
                v
            } else if enabled && delta != 0 {
                Population::ALL[(slide.value as i8 + delta).clamp(0, 2) as usize]
            } else {
                slide.value
            };
            knock = slide.swing.fall(stop(next), dt);
            next
        };
        let ring = clunk_gain(knock, !slide.rang);
        slide.rang = (slide.rang || knock > 0.) && !held && next == slide.value;
        slide.dragging = down;
        slide.changed |= next != slide.value;
        slide.value = next;
        // The latch is lifted while the lever travels and drops at the stop.
        let seated = !held && (slide.swing.deg - stop(next)).abs() < 1.0;
        let rate = if seated { 22. } else { 12. };
        slide.lift = (slide.lift + (if seated { -1. } else { 1. }) * rate * dt).clamp(0., 1.);
        if knock > 40. {
            slide.knock = slide.knock.max((knock / THROW_TOP).min(1.));
        }
        slide.knock *= (-dt * 7.).exp();
        if slide.knock < 0.002 {
            slide.knock = 0.;
        }
        world.set_place(lever, lever_place(slide.swing.deg))?;
        world.set_place(latch, latch_place(slide.lift))?;
        let pointed = (hover && !captured).then(|| aimed.map(nearest)).flatten();
        for (value, &mat) in Population::ALL.into_iter().zip(&slide.plates) {
            let glow = if value == next {
                0.86 + 1.1 * slide.knock
            } else if Some(value) == pointed {
                0.34
            } else {
                0.
            };
            world.set_material_param(mat, 0, [glow, value as u8 as f32, 0., 0.])?;
        }
        let (deg, jolt) = (slide.swing.deg, slide.knock * 0.006);
        world.set_place(case, self.stand_place(jolt))?;
        self.clunk.poll()?;
        if let Some(gain) = ring {
            let tune = engine::rng::lowbias32(self.clunk.plays()) as f32 / u32::MAX as f32;
            self.clunk.play(world, gain, tune);
        }
        world.report("density_lever_clunks", self.clunk.plays());
        world.check("the density lever stays on its quadrant", deg.abs() <= SPAN);
        world.report("wilderness_density", next as u32);
        world.report("density_lever_deg", deg);
        Ok(captured || hover)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn throw(from: f32, to: f32) -> (Swing, Vec<f32>, f32) {
        let mut s = Swing {
            deg: from,
            speed: 0.,
        };
        let (mut knocks, mut furthest) = (vec![], 0f32);
        for _ in 0..240 {
            let k = s.fall(to, 1. / 60.);
            if k > 0. {
                knocks.push(k);
            }
            furthest =
                furthest.max((s.deg - to).abs() * (s.deg - to).signum() * (to - from).signum());
        }
        (s, knocks, furthest)
    }

    #[test]
    fn a_thrown_lever_knocks_into_its_notch_and_rests_there() {
        for (from, to) in [(-STOP, STOP), (0., -STOP), (STOP, 0.)] {
            let (s, knocks, past) = throw(from, to);
            assert_eq!(s, Swing { deg: to, speed: 0. }, "{from} -> {to}");
            // One hard knock, then smaller ones as it bounces back in.
            assert!(knocks[0] > 150., "{knocks:?}");
            assert!(knocks.windows(2).all(|w| w[1] < w[0]), "{knocks:?}");
            // It never goes through the stop.
            assert!(past < 1e-3, "{past}");
        }
    }

    #[test]
    fn a_thrown_lever_clunks_once_loud_and_once_soft() {
        let (_, knocks, _) = throw(-STOP, STOP);
        let gains: Vec<f32> = knocks
            .iter()
            .enumerate()
            .filter_map(|(i, &k)| clunk_gain(k, i == 0))
            .collect();
        assert_eq!(gains.len(), 2, "{knocks:?} -> {gains:?}");
        assert!(gains[0] > 0.8 && gains[1] < 0.5, "{gains:?}");
        // Let go beside its notch, it still clicks in, quietly.
        assert_eq!(clunk_gain(20., true), Some(0.3));
        assert_eq!(clunk_gain(0., true), None);
    }

    #[test]
    fn a_held_lever_stays_on_its_quadrant_and_falls_to_the_nearest_tab() {
        let mut s = Swing::default();
        for _ in 0..60 {
            s.drag(90., 1. / 60.);
        }
        assert!(s.deg <= SPAN && s.deg > STOP, "{s:?}");
        assert_eq!(nearest(s.deg), Population::High);
        assert_eq!(nearest(-STOP * 0.4), Population::Normal);
        assert_eq!(nearest(-STOP * 0.6), Population::Low);
    }
}
