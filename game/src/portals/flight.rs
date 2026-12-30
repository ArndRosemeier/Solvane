//! Project the same tunnel the world material sees. The loading renderer
//! only needs the entry camera, the route and the running animation clock.
use super::journey::{Passage, Style};
use super::{DoorwaySize, SQUARENESS};
use engine::egui;
use engine::prelude::*;

pub fn flight_shader() -> EngineResult<UiShader> {
    UiShader::new(concat!(
        include_str!("tunnel.wgsl"),
        "\n",
        include_str!("flight.wgsl")
    ))
}

impl Style {
    pub(super) fn params(self, size: &DoorwaySize) -> [[f32; 4]; 4] {
        let dye = |[r, g, b]: [u8; 3], w: f32| {
            let [r, g, b] = [r, g, b].map(|v| (v as f32 / 255.).powf(2.2));
            [r, g, b, w]
        };
        // Enclose the shoulders of the superellipse at 45 degrees.
        let radius_sq = 2.0_f32.powf(1. - 2. / SQUARENESS);
        [
            dye(self.ink, self.form as u8 as f32),
            dye(self.light, self.rays as f32),
            dye(self.spark, self.twist),
            [
                self.rate,
                size.width_m / size.height_m,
                radius_sq,
                SQUARENESS,
            ],
        ]
    }
}

#[derive(Clone, Copy)]
pub(super) struct Entry {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    lens: f32,
}

impl Entry {
    pub(super) fn new(camera: &Camera, centre: Vec3, turn: Quat, width: f32) -> Self {
        let rotate = Mat4::from_quat(turn.inverse());
        let eye = rotate.transform_vector3(camera.eye() - centre) * (2. / width);
        let side = if eye.z > 0. { -1. } else { 1. };
        let local = |v| rotate.transform_vector3(v) * Vec3::new(1., 1., side);
        let forward = (camera.target() - camera.eye()).normalize_or_zero();
        let right = forward.cross(camera.up()).normalize_or_zero();
        let lens = (0.5 * camera.fov_y_degrees().to_radians()).tan();
        let view = Self {
            eye: eye * Vec3::new(1., 1., side),
            right: local(right),
            up: local(right.cross(forward)),
            forward: local(forward),
            lens,
        };
        // The player can walk backwards or with the follow camera already
        // through the gate. There is then no visible opening to push into.
        if view.forward.z < 0.2 || eye.z.abs() < 0.05 {
            Self {
                eye: Vec3::ZERO,
                right: Vec3::X,
                up: Vec3::Y,
                forward: Vec3::Z,
                lens,
            }
        } else {
            view
        }
    }
}

pub(super) struct View {
    shader: UiShader,
    entry: Entry,
    params: [[f32; 4]; 4],
    end: [[f32; 4]; 4],
}

impl View {
    pub(super) fn new(shader: &UiShader, entry: Entry, size: &DoorwaySize, p: Passage) -> Self {
        Self {
            shader: shader.clone(),
            entry,
            params: p.start.params(size),
            end: p.end.params(size),
        }
    }

    pub(super) fn screen(self) -> LoadingScreen {
        let start = std::sync::OnceLock::new();
        LoadingScreen::new(move |ui, f| {
            let elapsed = (f.time - *start.get_or_init(|| f.time)).max(0.);
            self.paint(ui, f.time, elapsed, 1. - f.alpha, 1.);
        })
    }

    pub(super) fn paint(&self, ui: &UiFrame, clock: f32, elapsed: f32, exit: f32, coverage: f32) {
        let ctx = ui.ctx();
        let rect = ctx.screen_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("journey"),
        ));
        let mut p = [[0.; 4]; 8];
        p[..4].copy_from_slice(&self.params);
        let shift = (elapsed * 0.36 + exit).clamp(0., 1.);
        for (c, end) in p[..3].iter_mut().zip(self.end) {
            for i in 0..3 {
                c[i] += (end[i] - c[i]) * shift;
            }
        }
        let v = self.entry;
        p[4] = v.eye.extend(clock).to_array();
        p[5] = (v.right * v.lens * rect.aspect_ratio())
            .extend(elapsed)
            .to_array();
        p[6] = (v.up * v.lens).extend(exit.clamp(0., 1.)).to_array();
        p[7] = v.forward.extend(coverage).to_array();
        self.shader.paint(&painter, rect, p);
    }
}

#[test]
fn first_flight_rays_match_the_doorway_from_either_face() {
    let centre = Vec3::new(1.5, 1.8, 3.);
    let yaw: f32 = 37.;
    let turn = Mat4::from_rotation_y(yaw.to_radians());
    for side in [-1., 1.] {
        let eye = centre + turn.transform_vector3(Vec3::new(0.65, 0.42, side * 3.));
        let camera = Camera::look_at(eye, centre);
        let entry = Entry::new(&camera, centre, Quat::from_mat4(&turn), 2.5);
        assert!(entry.eye.z < 0.);
        assert!(entry.right.x * side > 0.);
        for (u, v) in [(0., 0.), (0.2, 0.1), (-0.2, 0.3)] {
            let (_, dir) = camera.ray_through(800. * (1. + u), 450. * (1. - v), 1600., 900.);
            let world = turn.inverse().transform_vector3(dir);
            let d = entry.forward + (entry.right * u * 16. / 9. + entry.up * v) * entry.lens;
            let at = entry.eye - d * entry.eye.z / d.z;
            let expected = turn.inverse().transform_vector3(eye - centre);
            let projected = (expected - world * expected.z / world.z) / 1.25;
            assert!(at.distance(projected) < 0.001);
        }
    }
}
