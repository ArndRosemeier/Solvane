//! Into a picture of the Grand Athenaeum and out in the place it shows. The
//! camera glides up to the canvas until its frame slides off the screen, the
//! same paint goes on over the whole screen and the flight runs on into its
//! depth while the host moves the party. At the far end the strokes lift one
//! by one off a world that is painted itself, in the picture's colours, and
//! then that paint goes too.
use super::journey::Flight;
use super::*;
use crate::host::{Host, PictureGate};
use crate::pictures::{Canvas, CANVAS_M};
use engine::ease::{s_curve, smoothstep};
use engine::parallel::Job;
use engine::{egui, Painted};
use std::time::Instant;

/// From here a picture is made ready (metres on the floor).
const NEAR_M: f32 = 10.;
/// Who stays so near to one for so long may well go in: its place begins to
/// load behind it, as behind an open doorway. Not for who only walks past.
const STAYS_M: f32 = 4.5;
const STAYS_S: f32 = 1.2;
const GLIDE_S: f32 = 1.35;
/// The paint comes over the screen in the last share of the glide.
const COVER_FROM: f32 = 0.72;
/// How deep the flight goes behind the canvas while the far side loads.
const DEEP_M: f32 = 1.7;
/// How far it wanders there: aside, up and down, and back towards the canvas.
const WANDER_M: [f32; 3] = [1.3, 0.45, 1.1];
/// How long the strokes take to lift, and then the painted world.
const LIFT_S: f32 = 1.4;
const FADE_S: f32 = 1.9;
/// How much of the picture's tone lies on the world at first.
const WASH: f32 = 0.45;

/// The picture one is near, read from the disk on a worker.
struct Ready {
    id: String,
    job: Option<Job<EngineResult<Canvas>>>,
    made: Option<(UiPicture, [f32; 3])>,
}

/// The middle of a canvas and the axes of its picture: x right, y up, z in.
#[derive(Clone, Copy)]
struct Frame3 {
    middle: Vec3,
    right: Vec3,
    inward: Vec3,
}

impl Frame3 {
    fn of(gate: &PictureGate) -> Self {
        let [sin, cos] = flat::toward(gate.near.yaw_deg);
        Self {
            middle: Vec3::from_array(gate.canvas()),
            right: Vec3::new(cos, 0., -sin),
            inward: Vec3::new(-sin, 0., -cos),
        }
    }

    fn own(&self, v: Vec3) -> Vec3 {
        Vec3::new(v.dot(self.right), v.y, v.dot(self.inward))
    }

    fn world(&self, v: Vec3) -> Vec3 {
        self.right * v.x + Vec3::Y * v.y + self.inward * v.z
    }
}

/// A camera in the picture's own axes, its lens in `right` and `up`.
#[derive(Clone, Copy, Debug)]
struct Eye {
    at: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
}

impl Eye {
    fn looking(at: Vec3, forward: Vec3, fov_y_deg: f32, aspect: f32) -> Self {
        let lens = (0.5 * fov_y_deg.to_radians()).tan();
        let forward = forward.normalize_or(Vec3::Z);
        // (The picture's axes are left-handed: x right, y up, z in.)
        let right = Vec3::Y.cross(forward).normalize_or(Vec3::X);
        let up = forward.cross(right);
        Self { at, right: right * lens * aspect, up: up * lens, forward }
    }

    fn paint(&self, shader: &UiShader, picture: &UiPicture, ctx: &egui::Context, clock: f32, cover: f32, gone: f32) {
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("into the picture"));
        let mut p = [[0.; 4]; 8];
        p[0] = self.at.extend(clock).to_array();
        p[1] = self.right.extend(cover).to_array();
        p[2] = self.up.extend(gone).to_array();
        p[3] = self.forward.extend(0.).to_array();
        shader.paint_picture(&ctx.layer_painter(layer), ctx.screen_rect(), p, picture);
    }
}

enum Phase {
    /// The camera glides up to the canvas, for so long already.
    Glide(f32),
    /// The host has been asked, at this moment.
    Asked(Instant),
    /// Put down on the far side, under the paint that closed at this moment.
    There(Instant),
    /// The far side lies open, painted, for so long already.
    Fading(f32),
}

struct Going {
    id: String,
    yaw_deg: f32,
    axes: Frame3,
    /// Where the camera and its look were, in the picture's axes.
    from: (Vec3, Vec3),
    picture: UiPicture,
    tone: [f32; 3],
    phase: Phase,
}

/// The canvas fills the whole screen from here (metres before it).
fn fills(fov_y_deg: f32, aspect: f32) -> f32 {
    let lens = (0.5 * fov_y_deg.to_radians()).tan();
    let [w, h] = CANVAS_M.map(|m| 0.5 * m / lens);
    0.9 * h.min(w / aspect)
}

/// The glide's eye and look `t` seconds on: slow at first, fast at the end.
fn glide(from: (Vec3, Vec3), to_m: f32, t: f32) -> (Vec3, Vec3) {
    let s = (t / GLIDE_S).clamp(0., 1.);
    let aim = s_curve(s);
    let at = from.0.lerp(Vec3::new(0., 0., -to_m), s * s);
    (at, from.1.lerp(Vec3::Z, aim).normalize_or(Vec3::Z))
}

/// The flight behind the canvas goes on as fast as the glide came, slows and
/// then wanders through the painted land for as long as the far side needs;
/// `gone` 0 to 1 carries it on into there.
fn flight(speed: f32, to_m: f32, t: f32, gone: f32) -> (Vec3, Vec3) {
    let way = DEEP_M + to_m;
    let z = -to_m + way * (1. - (-speed * t / way).exp());
    let slow = 1. - (-t * 0.5).exp();
    let wave = |pace: f32, size: f32| (t * pace).sin() * size * slow;
    let (x, y) = (wave(0.23, WANDER_M[0]), wave(0.31, WANDER_M[1]));
    let back = (0.5 - 0.5 * (t * 0.19).cos()) * WANDER_M[2] * slow;
    (Vec3::new(x, y, z - back + 1.6 * gone * gone), Vec3::new(-0.10 * x, -0.12 * y, 1.))
}

/// How much of the far side is still paint, `t` seconds after it lies open.
fn still_painted(t: f32) -> f32 {
    1. - smoothstep(0.6 * LIFT_S, 0.6 * LIFT_S + FADE_S, t)
}

#[derive(Default)]
pub(super) struct StepIn {
    ready: Option<Ready>,
    going: Option<Going>,
    /// Turned away from this picture: not again before one steps back.
    refused: bool,
    /// The picture one stands before, for how long, and the eye beyond it.
    before: Option<(String, f32, Vec3)>,
}

impl StepIn {
    /// Where to load ahead: beyond the picture one stands before.
    pub(super) fn ahead(&self) -> Option<Vec3> {
        self.before.as_ref().filter(|(_, stood, _)| *stood >= STAYS_S).map(|(_, _, eye)| *eye)
    }

    fn stand_before(&mut self, gate: Option<&PictureGate>, dt: f32) {
        self.before = gate.map(|g| match self.before.take() {
            Some((id, stood, eye)) if id == g.id => (id, stood + dt, eye),
            _ => (g.id.clone(), 0., Portals::far_eye(&g.far)),
        });
    }

    fn make_ready(&mut self, near: Option<&PictureGate>) -> EngineResult<()> {
        let Some(gate) = near else {
            self.ready = None;
            return Ok(());
        };
        if self.ready.as_ref().is_none_or(|r| r.id != gate.id) {
            let art = gate.art.clone();
            let job = Job::start("picture", move || Canvas::load(&art))?;
            self.ready = Some(Ready { id: gate.id.clone(), job: Some(job), made: None });
        }
        let Some(ready) = &mut self.ready else { return Ok(()) };
        if let Some(done) = ready.job.as_ref().and_then(|j| j.poll()) {
            let canvas = done.map_err(EngineError::InvalidValue)??;
            let [w, h] = canvas.size;
            ready.made = Some((UiPicture::new(w, h, canvas.texels)?, canvas.tone));
            ready.job = None;
        }
        Ok(())
    }
}

impl Portals {
    /// On the way through a canvas, before the paint covers the screen: the
    /// player no longer steers.
    pub fn stepping_in(&self) -> bool {
        self.step.going.as_ref().is_some_and(|g| matches!(g.phase, Phase::Glide(_)))
    }

    /// Each frame, after the camera is placed: starts and moves the way into
    /// a picture. Gives the picture to ask the host for on the frame its
    /// paint covers the screen, or why it lets nobody in.
    pub fn pictures(&mut self, world: &mut World, frame: &Frame, host: &Host, me: PlayerId, velocity: [f32; 3]) -> EngineResult<Option<Result<String, String>>> {
        self.fade_painted(world, frame.dt)?;
        if let Some(asked) = self.glide_on(world, frame)? {
            return Ok(Some(Ok(asked)));
        }
        if self.travelling() || self.stepping_in() {
            return Ok(None);
        }
        let near = host.picture_near(me, NEAR_M).filter(|_| host.pictures_wake());
        self.step.make_ready(near)?;
        self.step.stand_before(host.picture_near(me, STAYS_M).filter(|_| near.is_some()), frame.dt);
        self.set_far_views(world)?;
        let Some(gate) = host.picture_ahead(me, velocity) else {
            self.step.refused &= near.is_some() && velocity != [0.; 3] && host.picture_near(me, 3.).is_some();
            return Ok(None);
        };
        if self.step.refused {
            return Ok(None);
        }
        if let Err(why) = host.picture_bars(me) {
            self.step.refused = true;
            return Ok(Some(Err(why)));
        }
        // Still being read: with the next stride, then.
        let ready = self.step.ready.as_ref().and_then(|r| r.made.clone());
        if let Some((picture, tone)) = ready {
            let (axes, camera) = (Frame3::of(gate), world.camera());
            let look = (camera.target() - camera.eye()).normalize_or_zero();
            self.step.going = Some(Going {
                id: gate.id.clone(),
                yaw_deg: gate.far.yaw_deg,
                axes,
                from: (axes.own(camera.eye() - axes.middle), axes.own(look)),
                picture,
                tone,
                phase: Phase::Glide(0.),
            });
        }
        Ok(None)
    }

    fn glide_on(&mut self, world: &mut World, frame: &Frame) -> EngineResult<Option<String>> {
        let Some(going) = &mut self.step.going else { return Ok(None) };
        let Phase::Glide(t) = &mut going.phase else { return Ok(None) };
        *t += frame.dt;
        let (t, fov) = (*t, world.camera().fov_y_degrees());
        let ctx = frame.ui.ctx();
        let aspect = ctx.screen_rect().aspect_ratio();
        let to_m = fills(fov, aspect);
        let (at, look) = glide(going.from, to_m, t);
        let eye = going.axes.middle + going.axes.world(at);
        world.look_at_up(eye, eye + going.axes.world(look), Vec3::Y);
        let cover = ((t / GLIDE_S - COVER_FROM) / (1. - COVER_FROM)).clamp(0., 1.);
        if cover > 0. {
            let eye = Eye::looking(at, look, fov, aspect);
            eye.paint(&self.step_shader, &going.picture, ctx, frame.time, cover, 0.);
        }
        if t < GLIDE_S {
            return Ok(None);
        }
        going.phase = Phase::Asked(Instant::now());
        let speed = 2. * going.from.0.distance(Vec3::new(0., 0., -to_m)) / GLIDE_S;
        let (shader, picture) = (self.step_shader.clone(), going.picture.clone());
        let start = std::sync::OnceLock::new();
        let screen = LoadingScreen::new(move |ui, f| {
            let t = (f.time - *start.get_or_init(|| f.time)).max(0.);
            let gone = 1. - f.alpha;
            let (at, look) = flight(speed, to_m, t, gone);
            let aspect = ui.ctx().screen_rect().aspect_ratio();
            Eye::looking(at, look, fov, aspect).paint(&shader, &picture, ui.ctx(), f.time, 1., gone);
        });
        let id = going.id.clone();
        self.flight.start(world, screen, LIFT_S);
        Ok(Some(id))
    }

    /// The host has put the player down: behind a canvas, if that is where
    /// they went. The way they look there.
    pub fn out_of_picture(&mut self) -> Option<f32> {
        let going = self.step.going.as_mut()?;
        let Phase::Asked(since) = going.phase else { return None };
        going.phase = Phase::There(since);
        Some(going.yaw_deg)
    }

    /// Still under the paint, waiting for the host's answer.
    pub(super) fn picture_asked(&self) -> bool {
        self.step.going.as_ref().is_some_and(|g| matches!(g.phase, Phase::Asked(_)))
    }

    /// The host said no after all: the paint lifts off the hall again.
    pub(super) fn picture_refused(&mut self) {
        self.step.going = None;
        self.step.refused = true;
    }

    fn fade_painted(&mut self, world: &mut World, dt: f32) -> EngineResult<()> {
        let revealing = matches!(self.flight, Flight::Revealing(_));
        let Some(going) = &mut self.step.going else { return Ok(()) };
        let t = match &mut going.phase {
            Phase::There(since) if revealing => {
                crate::gnote!("solvane: {:.1} s inside the picture {}", since.elapsed().as_secs_f32(), going.id);
                going.phase = Phase::Fading(0.);
                0.
            }
            Phase::There(_) => 0.,
            Phase::Fading(t) => {
                *t += dt;
                *t
            }
            _ => return Ok(()),
        };
        let amount = still_painted(t);
        world.set_painted((amount > 0.).then_some(Painted {
            amount,
            wash: going.tone,
            wash_share: WASH * amount,
            ..Painted::default()
        }))?;
        if amount <= 0. {
            self.step.going = None;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOV: f32 = 50.;
    const WIDE: f32 = 16. / 9.;

    #[test]
    fn the_camera_glides_until_the_canvas_fills_the_screen_and_flies_on_at_that_pace() {
        for aspect in [4. / 3., WIDE, 21. / 9.] {
            let to_m = fills(FOV, aspect);
            let eye = Eye::looking(Vec3::new(0., 0., -to_m), Vec3::Z, FOV, aspect);
            let edge = (eye.right + eye.up) * to_m;
            assert!(edge.x < CANVAS_M[0] * 0.5 && edge.y < CANVAS_M[1] * 0.5, "{aspect}: {edge}");
            let from = (Vec3::new(0.6, -0.4, -7.), Vec3::new(-0.1, 0.05, 1.));
            assert!(glide(from, to_m, 0.).0.distance(from.0) < 1e-5);
            let speed = 2. * from.0.distance(Vec3::new(0., 0., -to_m)) / GLIDE_S;
            let step = |a: Vec3, b: Vec3| a.distance(b) / 0.01;
            let last = step(glide(from, to_m, GLIDE_S - 0.01).0, glide(from, to_m, GLIDE_S).0);
            let first = step(flight(speed, to_m, 0., 0.).0, flight(speed, to_m, 0.01, 0.).0);
            assert!((last - first).abs() < 0.12 * last, "{last} m/s, then {first}");
            let steps = (0..600).map(|i| flight(speed, to_m, i as f32 * 0.2, 0.).0);
            assert!(steps.map(|p| p.z).fold(f32::MIN, f32::max) < DEEP_M + 1e-3);
        }
    }

    #[test]
    fn the_picture_sees_what_the_camera_sees() {
        let end = |yaw_deg| DoorEnd { at: [20., 3., -7.], yaw_deg };
        let gate = PictureGate { id: "a".into(), art: "a".into(), name: "A".into(), near: end(37.), far: end(0.) };
        let axes = Frame3::of(&gate);
        let (at, look) = (Vec3::new(1.1, -0.7, -5.), Vec3::new(-0.2, 0.1, 1.));
        let eye = axes.middle + axes.world(at);
        let camera = Camera::look_at(eye, eye + axes.world(look));
        let own = Eye::looking(at, look, camera.fov_y_degrees(), WIDE);
        for (u, v) in [(0., 0.), (0.7, 0.2), (-0.5, -0.9)] {
            let (_, ray) = camera.ray_through(800. * (1. + u), 450. * (1. - v), 1600., 900.);
            let mine = own.forward + own.right * u + own.up * v;
            assert!(axes.own(ray).normalize().distance(mine.normalize()) < 1e-3, "{u} {v}");
        }
    }

    #[test]
    fn a_place_loads_for_who_stays_before_its_picture_and_not_for_who_passes() {
        let end = |x| DoorEnd { at: [x, 0., 0.], yaw_deg: 0. };
        let gate = |id: &str, x| PictureGate { id: id.into(), art: id.into(), name: id.into(), near: end(0.), far: end(x) };
        let (a, b) = (gate("a", 100.), gate("b", 200.));
        let mut step = StepIn::default();
        for g in [&a, &b, &a] {
            (0..10).for_each(|_| step.stand_before(Some(g), 0.1));
            assert_eq!(step.ahead(), None);
        }
        (0..4).for_each(|_| step.stand_before(Some(&a), 0.1));
        assert_eq!(step.ahead(), Some(Portals::far_eye(&a.far)));
        step.stand_before(None, 0.1);
        assert_eq!(step.ahead(), None);
    }

    #[test]
    fn the_far_side_loses_its_paint_after_the_strokes_have_lifted() {
        assert_eq!(still_painted(0.), 1.);
        assert_eq!(still_painted(0.5 * LIFT_S), 1.);
        assert!(still_painted(LIFT_S) > 0.6);
        assert_eq!(still_painted(LIFT_S + FADE_S), 0.);
    }
}
