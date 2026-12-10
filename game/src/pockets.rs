//! Data-driven micro-recipes (`pockets`), causal frontier spillover vignettes,
//! diegetic road wayfinding (signposts & Concord milestones), local atmosphere
//! blending, positional audio registration, and inspectable lore clues in Engine.
//!
//! Pure layout & terrain shaping live in [`solvane_areas::pockets`]; this module
//! spawns grounded PBR meshes, water pools, bounded low-lux lamps, subtle
//! particles, colliders, and lightweight proximity-culled animations.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use engine::egui::{pos2, vec2, Align2, Rect};
use engine::glam::Mat4;
use engine::particles::{ParticleBlend, ParticleShape, ParticleSilhouette, SizeOverLife};
use engine::prelude::*;
use solvane_areas::noise::Rng;
use solvane_areas::pockets::{
    Milestone, PlannedPocket, PocketAir, PocketKind, PocketPlan, Signpost,
};

use crate::look::Air;
use crate::nav::WalkMap;
use crate::world_map::MapPlace;

/// Max distance (m) from the camera at which levitating pocket pieces animate.
const ANIMATE_REACH_M: f32 = 150.0;
/// Reach (m) within which a player can inspect a pocket anchor, signpost, or milestone.
const INSPECT_REACH_M: f32 = 4.6;
/// Distance (m) past which an open inspection note closes automatically.
const INSPECT_CLOSE_M: f32 = 7.0;

/// One diegetic inspectable clue in the world (pocket anchor, signpost, or milestone).
#[derive(Clone, Debug, PartialEq)]
pub struct Inspectable {
    pub id: String,
    pub at: [f32; 2],
    pub prompt_label: String,
    pub title: String,
    pub subtitle: String,
    pub body: String,
}

/// An animated floating element (orbiting crater stone or bobbing sheared marble drum).
#[derive(Clone, Debug)]
struct Floater {
    entity: EntityId,
    pocket_center: Vec3,
    kind: FloaterKind,
}

#[derive(Clone, Debug)]
enum FloaterKind {
    Orbit {
        orbit_r: f32,
        base_y: f32,
        speed: f32,
        phase: f32,
        bob_amp: f32,
        spin_speed: f32,
        scale: Vec3,
    },
    Bob {
        base_pos: Vec3,
        base_yaw: f32,
        phase: f32,
        bob_amp: f32,
        bob_speed: f32,
        sway_deg: f32,
    },
}

/// Pale Crown / Silver Concord anomaly site that subtly resonates on Star-Ash nights.
struct AnomalySite {
    center: Vec3,
    lamp: Option<(LampId, Vec3, Color, f32, f32)>,
    seam_lines: Vec<(engine::fx_lines::FxLineId, Color, f32)>,
    resonance_pos: Vec3,
    resonance_spread: Vec3,
    resonance_emitter: Option<EmitterId>,
    last_boost: f32,
}

/// All pocket & wayfinding runtime state spawned into Engine.
pub struct PocketWorld {
    plan: Arc<PocketPlan>,
    floaters: Vec<Floater>,
    anomalies: Vec<AnomalySite>,
    inspectables: Vec<Inspectable>,
    /// Positional audio emitters `(sounds.json emitter kind, world pos)`.
    pub audio_emitters: Vec<(String, Vec3)>,
    time: f32,
    pub animated_last_frame: usize,
}

impl PocketWorld {
    /// Build and spawn every pocket, vignette, signpost, and milestone into `world`.
    pub fn spawn(
        world: &mut World,
        plan: Arc<PocketPlan>,
        height: &dyn Fn(f32, f32) -> f32,
    ) -> EngineResult<Self> {
        let mut floaters = Vec::new();
        let mut anomalies = Vec::new();
        let mut inspectables = Vec::new();
        let mut audio_emitters = Vec::new();

        for p in &plan.pockets {
            spawn_pocket(world, p, height, &mut floaters, &mut anomalies)?;
            if let Some(audio) = &p.spec.audio {
                let y = height(p.spec.at[0], p.spec.at[1]) + 1.2;
                audio_emitters.push((audio.clone(), Vec3::new(p.spec.at[0], y, p.spec.at[1])));
            }
            if let Some(lore) = &p.spec.lore {
                let anchor = p.anchor_xz();
                inspectables.push(Inspectable {
                    id: p.spec.id.clone(),
                    at: anchor,
                    prompt_label: lore.anchor_label.clone(),
                    title: lore.title.clone(),
                    subtitle: if p.spec.discoverable {
                        "Field Note".into()
                    } else {
                        "Wayfarer Sign".into()
                    },
                    body: lore.body.clone(),
                });
            }
        }

        for sp in &plan.wayfinding.signposts {
            spawn_signpost(world, sp, height)?;
            inspectables.push(signpost_inspectable(sp));
        }

        for ms in &plan.wayfinding.milestones {
            spawn_milestone(world, ms, height)?;
            inspectables.push(milestone_inspectable(ms));
        }

        Ok(PocketWorld {
            plan,
            floaters,
            anomalies,
            inspectables,
            audio_emitters,
            time: 0.0,
            animated_last_frame: 0,
        })
    }

    /// Lightweight per-frame animation update, proximity-culled to `150 m` of `eye`.
    /// On Star-Ash nights (`star_ash_intensity > 0`), Pale Crown (`crown_scar`) and
    /// Silver Concord (`updraft_monoliths`) anomalies subtly brighten their cool
    /// silver-blue sheen and motes within the strict `<= 1.8×` HDR budget.
    pub fn update(
        &mut self,
        world: &mut World,
        eye: Vec3,
        _hour: f32,
        star_ash_intensity: f32,
        dt: f32,
    ) -> EngineResult<()> {
        self.time += dt;
        let reach2 = ANIMATE_REACH_M * ANIMATE_REACH_M;
        let t = self.time;
        let mut count = 0usize;
        for f in &self.floaters {
            let d2 = (eye.x - f.pocket_center.x).powi(2) + (eye.z - f.pocket_center.z).powi(2);
            if d2 > reach2 {
                continue;
            }
            count += 1;
            match &f.kind {
                FloaterKind::Orbit {
                    orbit_r,
                    base_y,
                    speed,
                    phase,
                    bob_amp,
                    spin_speed,
                    scale,
                } => {
                    let a = phase + t * speed;
                    let x = f.pocket_center.x + a.cos() * orbit_r;
                    let z = f.pocket_center.z + a.sin() * orbit_r;
                    let y = base_y + (t * 0.9 + phase * 1.7).sin() * bob_amp;
                    let yaw = (a.to_degrees() + t * spin_speed).rem_euclid(360.0);
                    let pitch = (t * 0.55 + phase).sin() * 14.0;
                    let roll = (t * 0.42 + phase * 1.3).cos() * 11.0;
                    world.set_place(
                        f.entity,
                        Place::new(x, y, z)
                            .with_yaw_deg(yaw)
                            .with_pitch_deg(pitch)
                            .with_roll_deg(roll)
                            .with_stretch(*scale),
                    )?;
                }
                FloaterKind::Bob {
                    base_pos,
                    base_yaw,
                    phase,
                    bob_amp,
                    bob_speed,
                    sway_deg,
                } => {
                    let dy = (t * bob_speed + phase).sin() * bob_amp;
                    let yaw = base_yaw + (t * 0.25 + phase).sin() * sway_deg;
                    let roll = (t * 0.35 + phase * 0.8).cos() * 1.4;
                    world.set_place(
                        f.entity,
                        Place::new(base_pos.x, base_pos.y + dy, base_pos.z)
                            .with_yaw_deg(yaw)
                            .with_roll_deg(roll),
                    )?;
                }
            }
        }

        // Subtle Star-Ash resonance on Pale Crown & Silver Concord anomalies (strictly <= 1.8x HDR).
        let ash = star_ash_intensity.clamp(0.0, 1.0);
        let silver = rgb(220, 228, 242);
        for site in &mut self.anomalies {
            let d2 = (eye.x - site.center.x).powi(2) + (eye.z - site.center.z).powi(2);
            let near = d2 <= reach2;
            let want = if near { ash } else { 0.0 };
            if (want - site.last_boost).abs() > 0.03 {
                site.last_boost = want;
                let mult = (1.0 + 0.55 * want).min(crate::weather::MAX_HDR_GLOW);
                if let Some((lamp_id, pos, base_col, base_int, base_range)) = site.lamp {
                    let col = blend_color(base_col, silver, want * 0.35);
                    let _ = world.set_lamp(
                        lamp_id,
                        Lamp::point(pos, col, base_int * mult, base_range * (1.0 + 0.14 * want)),
                    );
                }
                for &(line_id, base_col, base_glow) in &site.seam_lines {
                    if let Some(line) = world.fx_lines_mut().get_mut(line_id) {
                        line.glow = (base_glow * (1.0 + 0.26 * want)).min(crate::weather::MAX_HDR_GLOW);
                        line.color = blend_color(base_col, silver, want * 0.40);
                    }
                }
            }
            if want > 0.15 {
                let running = site
                    .resonance_emitter
                    .is_some_and(|id| world.particles_mut().is_running(id));
                if !running {
                    let res = ParticleEmitter::new(site.resonance_pos)
                        .with_rate(5.5)
                        .with_shape(ParticleShape::Sphere)
                        .with_spread(site.resonance_spread)
                        .with_velocity(Vec3::new(0.0, 0.28, 0.0))
                        .with_velocity_jitter(Vec3::new(0.09, 0.09, 0.09))
                        .with_silhouette(ParticleSilhouette::SoftOrb)
                        .with_blend(ParticleBlend::Additive)
                        .with_color(Color::rgba(220, 228, 242, 160))
                        .with_secondary_color(Color::rgba(184, 206, 238, 45))
                        .with_size(0.042)
                        .with_size_variation(0.45)
                        .with_size_over_life(SizeOverLife::FadeInOut)
                        .with_lifetime(4.8)
                        .with_drag(0.25)
                        .with_emissive_intensity(1.50);
                    site.resonance_emitter = Some(world.particles_mut().start(res)?);
                }
            } else if let Some(id) = site.resonance_emitter.take() {
                if world.particles_mut().is_running(id) {
                    let _ = world.particles_mut().stop(id);
                }
            }
        }

        self.animated_last_frame = count;
        Ok(())
    }

    /// Nearest inspectable clue (pocket anchor, signpost, or milestone) within reach.
    pub fn inspect_near(&self, feet_xz: [f32; 2]) -> Option<&Inspectable> {
        self.inspectables
            .iter()
            .filter_map(|item| {
                let d = (item.at[0] - feet_xz[0]).hypot(item.at[1] - feet_xz[1]);
                (d <= INSPECT_REACH_M).then_some((d, item))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, item)| item)
    }

    /// Look up an inspectable by id.
    pub fn inspectable(&self, id: &str) -> Option<&Inspectable> {
        self.inspectables.iter().find(|i| i.id == id)
    }

    /// Blend local pocket atmosphere smoothly onto `base` at `eye`.
    pub fn pocket_air_blend(&self, base: &Air, eye: Vec3) -> Air {
        blend_air(&self.plan, base, eye.x, eye.z)
    }

    pub fn plan(&self) -> &PocketPlan {
        &self.plan
    }
}

// ------------------------------------------------------------ pure helpers

/// Convert discoverable Hero Pockets into [`MapPlace`] entries for [`crate::world_map::Charting`].
pub fn pocket_map_places(plan: &PocketPlan) -> Vec<MapPlace> {
    plan.pockets
        .iter()
        .filter(|p| p.spec.discoverable)
        .map(|p| MapPlace {
            id: p.spec.id.clone(),
            name: p.spec.name.clone(),
            kind: "pocket".into(),
            size: None,
            at: p.spec.at,
            footprint_m: p.spec.radius_m.max(25.0),
        })
        .collect()
}

/// One-time exploration discovery XP authored for `pocket_id` (0 if none / not a pocket).
pub fn discovery_xp_for(plan: &PocketPlan, pocket_id: &str) -> f32 {
    plan.find(pocket_id)
        .filter(|p| p.spec.discoverable)
        .and_then(|p| p.spec.lore.as_ref())
        .map_or(0.0, |l| l.discovery_xp.max(0.0))
}

/// Blend a pocket's [`PocketAir`] cleanly into the regional [`Air`] at `(x, z)`.
pub fn blend_air(plan: &PocketPlan, base: &Air, x: f32, z: f32) -> Air {
    let Some((pa, w)) = plan.air_at(x, z) else {
        return base.clone();
    };
    let target = pocket_air_to_air(pa);
    Air::mix([(base, (1.0 - w).max(0.0)), (&target, w)]).unwrap_or_else(|| base.clone())
}

fn pocket_air_to_air(pa: &PocketAir) -> Air {
    Air {
        haze: pa.haze,
        haze_height_m: pa.haze_height_m,
        distance_scale: pa.distance_scale,
        ground: pa.ground,
    }
}

/// Block solid pocket anchors, column bases, signposts, and milestones on `WalkMap`.
pub fn block(walk: &mut WalkMap, plan: &PocketPlan) {
    for p in &plan.pockets {
        let anchor = p.anchor_xz();
        walk.block_box(anchor, [0.8, 0.8], p.spec.yaw_deg);
        match p.spec.kind {
            PocketKind::CrownScar => {
                walk.block_box(p.spec.at, [3.2, 3.2], p.spec.yaw_deg);
            }
            PocketKind::UpdraftMonoliths => {
                for i in 0..8 {
                    let a = i as f32 * TAU / 8.0 + PI / 8.0;
                    let pt = p.world_xz(a.cos() * 8.4, a.sin() * 8.4);
                    walk.block_box(pt, [1.0, 1.0], 0.0);
                }
            }
            PocketKind::BurnedCart => {
                walk.block_box(p.spec.at, [1.9, 1.3], p.spec.yaw_deg);
            }
            PocketKind::FelledBarricade => {
                walk.block_box(p.spec.at, [3.8, 1.2], p.spec.yaw_deg);
            }
            _ => {}
        }
    }
    for sp in &plan.wayfinding.signposts {
        walk.block_box(sp.at, [0.65, 0.65], 0.0);
    }
    for ms in &plan.wayfinding.milestones {
        walk.block_box(ms.at, [0.65, 0.65], ms.yaw_deg);
    }
}

/// Compass direction in Veridia's coordinate frame (`+X` east, `+Z` south).
pub fn cardinal_name(yaw_deg: f32) -> &'static str {
    // Engine yaw: 0 faces +Z (south), 90 faces +X (east), 180 faces -Z (north), 270 faces -X (west).
    let a = yaw_deg.rem_euclid(360.0);
    let idx = ((a + 22.5) / 45.0).floor() as usize % 8;
    [
        "south",
        "southeast",
        "east",
        "northeast",
        "north",
        "northwest",
        "west",
        "southwest",
    ][idx]
}

/// Human-scale road distance in paces (`< 450 m`) or leagues (`1 league = 1200 m`).
pub fn format_distance(meters: f32) -> String {
    if meters < 450.0 {
        let paces = ((meters / 0.8).round() as u32).max(20);
        format!("{paces} paces")
    } else {
        let leagues = (meters / 1200.0).max(0.2);
        format!("{leagues:.1} leagues")
    }
}

/// Format an inspectable clue for a wooden road signpost.
pub fn signpost_inspectable(sp: &Signpost) -> Inspectable {
    let mut lines = Vec::with_capacity(sp.arms.len());
    for arm in &sp.arms {
        lines.push(format!(
            "{} — {} ({})",
            arm.label,
            format_distance(arm.distance_m),
            cardinal_name(arm.yaw_deg)
        ));
    }
    Inspectable {
        id: sp.id.clone(),
        at: sp.at,
        prompt_label: "Road Signpost".into(),
        title: "Crossroads Signpost".into(),
        subtitle: "Carved Cedar Boards".into(),
        body: lines.join("\n"),
    }
}

/// Format an inspectable clue for a Silver Concord stone milestone.
pub fn milestone_inspectable(ms: &Milestone) -> Inspectable {
    let roman = roman_numeral(ms.index);
    let road_name = ms
        .road_id
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), c.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    Inspectable {
        id: ms.id.clone(),
        at: ms.at,
        prompt_label: "Concord Milestone".into(),
        title: format!("Concord Milestone {roman}"),
        subtitle: road_name,
        body: format!(
            "Weathered Age II chisel-work marks {} to {}. Silver-inlaid notches along the plinth once counted imperial wagon stages.",
            format_distance(ms.distance_m),
            ms.near_place
        ),
    }
}

fn roman_numeral(n: u32) -> String {
    let mut v = n.max(1);
    let mut out = String::new();
    for (num, sym) in [
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while v >= num {
            out.push_str(sym);
            v -= num;
        }
    }
    out
}

// ---------------------------------------------------- diegetic inspect UI

/// Lightweight living-ink parchment reader for inspecting pocket anchors,
/// signposts, and milestones (no floating world markers).
pub struct PocketInspectUi {
    skin: Arc<UiSkin>,
    open: Option<(Inspectable, f32)>,
}

impl PocketInspectUi {
    pub fn new(ui_dir: &std::path::Path) -> EngineResult<Self> {
        Ok(Self {
            skin: Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            open: None,
        })
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    /// Handle E (or Talk key when no NPC is near) & Escape, and close when walking away.
    pub fn update(
        &mut self,
        input: &Input,
        ctx: &engine::egui::Context,
        feet_xz: [f32; 2],
        near: Option<&Inspectable>,
        npc_near: bool,
        talk_key: Key,
        now: f32,
    ) -> Option<String> {
        if ctx.input(|i| i.key_pressed(engine::egui::Key::Escape)) {
            self.open = None;
            return None;
        }
        if let Some((item, _)) = &self.open {
            let d = (item.at[0] - feet_xz[0]).hypot(item.at[1] - feet_xz[1]);
            if d > INSPECT_CLOSE_M {
                self.open = None;
            }
        }
        let pressed = input.pressed(Key::E) || (!npc_near && input.pressed(talk_key));
        if pressed {
            if self.open.is_some() {
                self.open = None;
                return None;
            }
            if let Some(item) = near {
                let title = item.title.clone();
                self.open = Some((item.clone(), now));
                return Some(title);
            }
        }
        None
    }

    /// Draw the quiet bottom-center interact hint or the open parchment clue note.
    pub fn draw(&mut self, frame: &Frame, near: Option<&Inspectable>, npc_near: bool) {
        let now = frame.time;
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, now).design_height(900.0);
        let size = ui.size();
        if self.open.is_none() && !npc_near {
            if let Some(item) = near {
                ui.label(
                    pos2(size.x * 0.5, size.y - 190.0),
                    Align2::CENTER_CENTER,
                    &format!("E  Inspect {}", item.prompt_label),
                    "tip",
                );
            }
        }
        if let Some((item, since)) = &self.open {
            let rect = Rect::from_min_size(pos2(size.x - 620.0, 120.0), vec2(540.0, 265.0));
            ui.block("pocket_inspect", rect.expand(14.0));
            let page = ui.book(
                ("pocket_inspect", item.id.as_str(), (*since * 100.0) as i64),
                rect,
                false,
            );
            let l = rect.min + vec2(40.0, 36.0);
            let w = rect.width() - 80.0;
            ui.ink_label(&page, l, Align2::LEFT_TOP, &item.title, "ink_title", 0.0, 0.0);
            if !item.subtitle.is_empty() {
                ui.ink_label(
                    &page,
                    l + vec2(0.0, 34.0),
                    Align2::LEFT_TOP,
                    &item.subtitle,
                    "ink_quiet",
                    0.0,
                    0.0,
                );
            }
            let body_y = if item.subtitle.is_empty() { 42.0 } else { 66.0 };
            for (li, line) in wrap_lines(&item.body, 54).iter().enumerate() {
                ui.ink_label(
                    &page,
                    l + vec2(0.0, body_y + li as f32 * 22.0),
                    Align2::LEFT_TOP,
                    line,
                    "ink",
                    0.0,
                    0.0,
                );
            }
            ui.ink_label(
                &page,
                pos2(l.x + w, rect.max.y - 34.0),
                Align2::RIGHT_BOTTOM,
                "E or Esc to close",
                "ink_quiet",
                0.0,
                0.0,
            );
        }
    }
}

fn wrap_lines(text: &str, max_chars: usize) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if !cur.is_empty() && cur.len() + 1 + word.len() > max_chars {
                out.push(cur);
                cur = String::new();
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            out.push(cur);
        }
    }
    out
}

// --------------------------------------------------- 3D pocket builders

fn mat(roughness: f32, metallic: f32, emission: f32) -> SurfaceMaterial {
    SurfaceMaterial {
        roughness,
        metallic,
        emission,
        ..SurfaceMaterial::DEFAULT
    }
}

fn add_tapered_prism(
    mesh: &mut Mesh,
    base: Vec3,
    r0: f32,
    r1: f32,
    h: f32,
    sides: usize,
    color_bot: Color,
    color_top: Color,
) -> EngineResult<()> {
    let mut bot = Vec::with_capacity(sides);
    let mut top = Vec::with_capacity(sides);
    for i in 0..sides {
        let a = i as f32 * TAU / sides as f32;
        let (s, c) = a.sin_cos();
        let pb = mesh.add_point(base + Vec3::new(c * r0, 0.0, s * r0))?;
        mesh.set_point_color(pb, color_bot)?;
        bot.push(pb);
        let pt = mesh.add_point(base + Vec3::new(c * r1, h, s * r1))?;
        mesh.set_point_color(pt, color_top)?;
        top.push(pt);
    }
    let tc = mesh.add_point(base + Vec3::new(0.0, h, 0.0))?;
    mesh.set_point_color(tc, color_top)?;
    for i in 0..sides {
        let j = (i + 1) % sides;
        // Outward CCW winding
        mesh.add_quad(bot[i], top[i], top[j], bot[j])?;
        if r1 > 1e-4 {
            mesh.add_triangle(top[i], tc, top[j])?;
        }
    }
    Ok(())
}

/// Build a sloped fallen trunk from `a` to `b` grounded cleanly on `height`.
fn spawn_fallen_trunk(
    world: &mut World,
    a: [f32; 2],
    b: [f32; 2],
    radius: f32,
    color: Color,
    roughness: f32,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let ya = height(a[0], a[1]) + radius * 0.45;
    let yb = height(b[0], b[1]) + radius * 0.45;
    let pa = Vec3::new(a[0], ya, a[1]);
    let pb = Vec3::new(b[0], yb, b[1]);
    let mid = (pa + pb) * 0.5;
    let d = pb - pa;
    let len = d.length().max(0.5);
    let horiz = d.x.hypot(d.z).max(1e-3);
    let yaw = d.x.atan2(d.z).to_degrees();
    let pitch = (-d.y).atan2(horiz).to_degrees();
    let mut m = Shape::cylinder((0.0, 0.0, 0.0), Vec3::Z, radius, len, 8, color)?;
    m.set_surface_material(mat(roughness, 0.0, 0.0));
    world.place(
        m,
        Place::new(mid.x, mid.y, mid.z)
            .with_yaw_deg(yaw)
            .with_pitch_deg(pitch),
    )?;
    Ok(())
}

fn blend_color(a: Color, b: Color, t: f32) -> Color {
    let k = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * k,
        g: a.g + (b.g - a.g) * k,
        b: a.b + (b.b - a.b) * k,
        a: a.a + (b.a - a.a) * k,
    }
}

fn spawn_pocket(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    floaters: &mut Vec<Floater>,
    anomalies: &mut Vec<AnomalySite>,
) -> EngineResult<()> {
    match p.spec.kind {
        PocketKind::CrownScar => spawn_crown_scar(world, p, height, floaters, anomalies),
        PocketKind::SteamingTerraces => spawn_steaming_terraces(world, p, height),
        PocketKind::PaleRotGrove => spawn_pale_rot_grove(world, p, height),
        PocketKind::UpdraftMonoliths => {
            spawn_updraft_monoliths(world, p, height, floaters, anomalies)
        }
        PocketKind::GlassOrchard => spawn_glass_orchard(world, p, height),
        PocketKind::WildfireScar => spawn_wildfire_scar(world, p, height),
        PocketKind::BurnedCart => spawn_burned_cart(world, p, height),
        PocketKind::FelledBarricade => spawn_felled_barricade(world, p, height),
        PocketKind::RedjawWarning => spawn_redjaw_warning(world, p, height),
        PocketKind::LumberStack => spawn_lumber_stack(world, p, height),
        PocketKind::ColdCamp => spawn_cold_camp(world, p, height),
        PocketKind::ConcordDrum => spawn_concord_drum(world, p, height),
    }
}

/// 1. The Crown-Scar: meteoric crater pond, Pale Crown silver-ivory shard,
/// orbiting rock chunks, radially outward-felled dead pines, moonlight mist,
/// and foreground timber warning post.
fn spawn_crown_scar(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    floaters: &mut Vec<Floater>,
    anomalies: &mut Vec<AnomalySite>,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let [cx, cz] = p.spec.at;
    let r = p.spec.radius_m;
    let floor_y = height(cx, cz);
    let water_y = p.center_y - 1.35;

    // 1. Dark-teal crater pond (banks naturally clip the outer edge).
    let pond_r = r * 0.62;
    let cell = 1.0f32;
    let n = (pond_r / cell).ceil() as i32;
    let side = (2 * n + 1) as usize;
    let mut pond = Mesh::new();
    let mut ids: Vec<Option<PointId>> = vec![None; side * side];
    for j in -n..=n {
        for i in -n..=n {
            let (lx, lz) = (i as f32 * cell, j as f32 * cell);
            let d = lx.hypot(lz);
            if d > pond_r {
                continue;
            }
            let gh = height(cx + lx, cz + lz);
            if gh > water_y + 1.8 {
                continue;
            }
            let depth = (water_y - gh).max(0.0);
            let k = (depth / 2.4).clamp(0.0, 1.0);
            let mix = |a: f32, b: f32| (a + (b - a) * k).round() as u8;
            let id = pond.add_point(Vec3::new(lx, 0.0, lz))?;
            pond.set_point_color(
                id,
                Color::rgb(mix(44.0, 16.0), mix(68.0, 44.0), mix(68.0, 50.0)),
            )?;
            ids[(j + n) as usize * side + (i + n) as usize] = Some(id);
        }
    }
    let at_id = |i: i32, j: i32| ids[(j + n) as usize * side + (i + n) as usize];
    for j in -n..n {
        for i in -n..n {
            if let (Some(a), Some(b), Some(c), Some(d)) =
                (at_id(i, j), at_id(i, j + 1), at_id(i + 1, j + 1), at_id(i + 1, j))
            {
                pond.add_quad(a, b, c, d)?;
            }
        }
    }
    pond.set_surface_material(mat(0.04, 0.08, 0.0));
    world.place(pond, Place::new(cx, water_y, cz))?;

    // 2. Central Pale Crown silver-ivory crystalline shard + two basal spurs.
    let mut shard = Mesh::new();
    let bot_col = rgb(118, 152, 184);
    let top_col = rgb(206, 218, 234);
    add_tapered_prism(&mut shard, Vec3::new(0.0, -1.6, 0.0), 1.75, 0.28, 6.2, 6, bot_col, top_col)?;
    add_tapered_prism(&mut shard, Vec3::new(-1.35, -1.3, 0.7), 0.95, 0.16, 3.6, 5, bot_col, top_col)?;
    add_tapered_prism(&mut shard, Vec3::new(1.15, -1.2, -0.55), 0.85, 0.14, 3.2, 5, bot_col, top_col)?;
    shard.set_surface_material(mat(0.18, 0.22, 0.45));
    world.place(
        shard,
        Place::new(cx, water_y, cz)
            .with_yaw_deg(p.spec.yaw_deg + 14.0)
            .with_pitch_deg(11.0),
    )?;
    world.add_collider_box(Place::new(cx, water_y + 1.5, cz), Vec3::new(1.8, 2.5, 1.8))?;

    // Subtle moonlight-blue lamp at shard (05 §2.3 cool silver-blue, low-lux).
    let lamp_pos = Vec3::new(cx, water_y + 2.4, cz);
    let lamp_col = rgb(184, 204, 230);
    let lamp_id = world.add_lamp(Lamp::point(lamp_pos, lamp_col, 2.2, 15.0))?;
    anomalies.push(AnomalySite {
        center: Vec3::new(cx, floor_y, cz),
        lamp: Some((lamp_id, lamp_pos, lamp_col, 2.2, 15.0)),
        seam_lines: Vec::new(),
        resonance_pos: Vec3::new(cx, water_y + 1.8, cz),
        resonance_spread: Vec3::new(5.0, 2.6, 5.0),
        resonance_emitter: None,
        last_boost: 0.0,
    });

    // Pale silver dust motes rising gently from the shard.
    let motes = ParticleEmitter::new(Vec3::new(cx, water_y + 1.4, cz))
        .with_rate(7.0)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(4.2, 2.2, 4.2))
        .with_velocity(Vec3::new(0.0, 0.22, 0.0))
        .with_velocity_jitter(Vec3::new(0.08, 0.08, 0.08))
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Additive)
        .with_color(Color::rgba(195, 214, 236, 155))
        .with_secondary_color(Color::rgba(165, 190, 220, 90))
        .with_size(0.045)
        .with_size_variation(0.5)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_lifetime(5.5)
        .with_drag(0.25)
        .with_emissive_intensity(1.2);
    world.particles_mut().start(motes)?;

    // 3. 7 lazily orbiting fractured limestone chunks around the shard.
    let center3 = Vec3::new(cx, floor_y, cz);
    for i in 0..7 {
        let mut chunk = Mesh::new();
        add_tapered_prism(
            &mut chunk,
            Vec3::new(0.0, -0.35, 0.0),
            0.48,
            0.34,
            0.78,
            5,
            rgb(112, 114, 116),
            rgb(162, 166, 170),
        )?;
        chunk.set_surface_material(mat(0.74, 0.0, 0.0));
        let orbit_r = 3.6 + (i as f32) * 0.58;
        let phase = i as f32 * TAU / 7.0 + 0.4;
        let base_y = water_y + 1.6 + (i % 3) as f32 * 0.95;
        let sx = 0.75 + (i % 3) as f32 * 0.28;
        let sy = 0.9 + ((i + 1) % 3) as f32 * 0.3;
        let scale = Vec3::new(sx, sy, sx * 0.85);
        let init = Place::new(
            cx + phase.cos() * orbit_r,
            base_y,
            cz + phase.sin() * orbit_r,
        )
        .with_stretch(scale);
        let entity = world.place(chunk, init)?;
        floaters.push(Floater {
            entity,
            pocket_center: center3,
            kind: FloaterKind::Orbit {
                orbit_r,
                base_y,
                speed: 0.14 + (i % 3) as f32 * 0.035,
                phase,
                bob_amp: 0.28 + (i % 2) as f32 * 0.14,
                spin_speed: 8.0 + (i as f32) * 2.5,
                scale,
            },
        });
    }

    // 4. Radially outward-felled dead pine trunks along inner & outer rim slopes.
    for i in 0..15 {
        let a = i as f32 * TAU / 15.0 + rng.range([-0.12, 0.12]);
        let r0 = r * rng.range([0.46, 0.58]);
        let r1 = r0 + rng.range([5.8, 9.2]);
        let a_pt = [cx + a.cos() * r0, cz + a.sin() * r0];
        let b_pt = [cx + a.cos() * r1, cz + a.sin() * r1];
        spawn_fallen_trunk(
            world,
            a_pt,
            b_pt,
            rng.range([0.16, 0.24]),
            rgb(76, 62, 50),
            0.88,
            height,
        )?;
    }

    // 4 weathered rim snags standing around the outer lip.
    for i in 0..5 {
        let a = i as f32 * TAU / 5.0 + 0.55;
        let dist_r = r * rng.range([0.74, 0.88]);
        let x = cx + a.cos() * dist_r;
        let z = cz + a.sin() * dist_r;
        let y = height(x, z);
        let h_snag = rng.range([5.2, 8.4]);
        let mut snag = Mesh::new();
        add_tapered_prism(
            &mut snag,
            Vec3::new(0.0, -0.3, 0.0),
            0.26,
            0.09,
            h_snag,
            7,
            rgb(72, 60, 48),
            rgb(92, 82, 72),
        )?;
        snag.set_surface_material(mat(0.88, 0.0, 0.0));
        world.place(
            snag,
            Place::new(x, y, z)
                .with_yaw_deg(a.to_degrees())
                .with_roll_deg(rng.range([-6.0, 6.0])),
        )?;
    }

    // 5. Foreground human-scale anchor: rope-bound weathered carved timber warning post + rim boulder.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    let mut post = Mesh::new();
    post.add_box(Vec3::new(0.0, 0.72, 0.0), Vec3::new(0.24, 1.65, 0.24), rgb(118, 94, 68))?;
    // Rope binding collars top & bottom
    for ry in [0.38, 1.28] {
        let band = Shape::cylinder((0.0, ry, 0.0), Vec3::Y, 0.16, 0.14, 10, rgb(148, 126, 92))?;
        post.append_translated(&band, Vec3::ZERO)?;
    }
    post.set_surface_material(mat(0.86, 0.0, 0.0));
    world.place(
        post,
        Place::new(anchor[0], ay - 0.12, anchor[1]).with_yaw_deg(p.spec.yaw_deg),
    )?;
    world.add_collider_box(Place::new(anchor[0], ay + 0.7, anchor[1]), Vec3::new(0.22, 0.85, 0.22))?;

    // Flanking mossy rim stones near the post
    let rock_pt = [anchor[0] + 1.1, anchor[1] - 0.5];
    let mut stone = Mesh::new();
    add_tapered_prism(
        &mut stone,
        Vec3::new(0.0, -0.35, 0.0),
        0.95,
        0.65,
        0.85,
        6,
        rgb(104, 100, 92),
        rgb(126, 122, 114),
    )?;
    stone.set_surface_material(mat(0.84, 0.0, 0.0));
    world.place(stone, Place::new(rock_pt[0], height(rock_pt[0], rock_pt[1]), rock_pt[1]))?;
    Ok(())
}

/// 2. Ochre Springs: stepped travertine basins, milky-turquoise hot mineral pools,
/// rust-ochre wet rims, soft white steam plumes, emerald ferns, plank footbridge,
/// and stone cairn lantern post.
fn spawn_steaming_terraces(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    // 5 stepped travertine basins cascading downslope along local +Z.
    let basins: [(f32, f32, f32, f32, bool); 5] = [
        (-2.5, -10.0, 5.2, 4.0, true),
        (3.8, -5.5, 4.8, 3.8, true),
        (-1.2, -1.0, 5.8, 4.4, true),
        (3.4, 4.5, 4.6, 3.6, true),
        (-2.0, 8.2, 4.2, 3.4, false),
    ];

    for (bi, &(lx, lz, rx, rz, has_steam)) in basins.iter().enumerate() {
        let pos = p.world_xz(lx, lz);
        let gy = height(pos[0], pos[1]);
        // Outer scalloped travertine rim with deep skirt so it never floats on slopes.
        let mut rim = Mesh::new();
        let segs = 16usize;
        let skirt_bot = -2.2f32;
        let rim_top = 0.52f32;
        let cream = rgb(222, 214, 196);
        let cream_lower = rgb(196, 184, 162);
        let ochre = rgb(166, 98, 52);
        let mut outer_b = Vec::with_capacity(segs);
        let mut outer_t = Vec::with_capacity(segs);
        let mut inner_t = Vec::with_capacity(segs);
        for i in 0..segs {
            let a = i as f32 * TAU / segs as f32;
            let scallop = 1.0 + 0.08 * (a * 3.0 + bi as f32).sin();
            let ox = a.cos() * rx * scallop;
            let oz = a.sin() * rz * scallop;
            let ix = ox * 0.84;
            let iz = oz * 0.84;
            // Cream travertine wall with warm rust-ochre mineral spillover accents
            let spill = (a * 2.0 + bi as f32 * 1.1).sin() > 0.55;
            let ob = rim.add_point(Vec3::new(ox * 1.08, skirt_bot, oz * 1.08))?;
            rim.set_point_color(ob, if spill { ochre } else { cream_lower })?;
            let ot = rim.add_point(Vec3::new(ox, rim_top, oz))?;
            rim.set_point_color(ot, if spill { ochre } else { cream })?;
            let it = rim.add_point(Vec3::new(ix, rim_top - 0.05, iz))?;
            rim.set_point_color(it, ochre)?;
            outer_b.push(ob);
            outer_t.push(ot);
            inner_t.push(it);
        }
        for i in 0..segs {
            let j = (i + 1) % segs;
            rim.add_quad(outer_b[i], outer_t[i], outer_t[j], outer_b[j])?;
            rim.add_quad(outer_t[i], inner_t[i], inner_t[j], outer_t[j])?;
        }
        rim.set_surface_material(mat(0.62, 0.0, 0.0));
        world.place(
            rim,
            Place::new(pos[0], gy, pos[1]).with_yaw_deg(p.spec.yaw_deg),
        )?;

        // Milky-turquoise hot mineral water surface tucked cleanly inside the rim.
        let mut pool = Mesh::new();
        let center_id = pool.add_point(Vec3::new(0.0, rim_top - 0.08, 0.0))?;
        pool.set_point_color(center_id, rgb(104, 174, 172))?;
        let mut edge = Vec::with_capacity(segs);
        for i in 0..segs {
            let a = i as f32 * TAU / segs as f32;
            let scallop = 1.0 + 0.08 * (a * 3.0 + bi as f32).sin();
            let ix = a.cos() * rx * scallop * 0.86;
            let iz = a.sin() * rz * scallop * 0.86;
            let id = pool.add_point(Vec3::new(ix, rim_top - 0.08, iz))?;
            pool.set_point_color(id, rgb(142, 198, 188))?;
            edge.push(id);
        }
        for i in 0..segs {
            let j = (i + 1) % segs;
            pool.add_triangle(center_id, edge[j], edge[i])?;
        }
        pool.set_surface_material(mat(0.06, 0.04, 0.0));
        world.place(
            pool,
            Place::new(pos[0], gy, pos[1]).with_yaw_deg(p.spec.yaw_deg),
        )?;

        // Soft white rising geothermal steam plume.
        if has_steam {
            let steam = ParticleEmitter::new(Vec3::new(pos[0], gy + rim_top + 1.0, pos[1]))
                .with_rate(12.0)
                .with_shape(ParticleShape::Sphere)
                .with_spread(Vec3::new(rx * 0.45, 1.1, rz * 0.45))
                .with_velocity(Vec3::new(0.14, 0.85, 0.08))
                .with_velocity_jitter(Vec3::new(0.25, 0.25, 0.25))
                .with_silhouette(ParticleSilhouette::SoftOrb)
                .with_blend(ParticleBlend::Alpha)
                .with_color(Color::rgba(238, 240, 242, 118))
                .with_secondary_color(Color::rgba(222, 228, 232, 16))
                .with_size(1.35)
                .with_size_variation(0.45)
                .with_size_over_life(SizeOverLife::FadeInOut)
                .with_lifetime(4.2)
                .with_drag(0.32);
            world.particles_mut().start(steam)?;
        }
    }

    // Lush emerald fern clusters hugging damp travertine margins.
    let mut fern_mesh = build_fern_clump(rgb(54, 102, 46), rgb(78, 128, 58))?;
    fern_mesh.set_surface_material(mat(0.82, 0.0, 0.0));
    let mut fern_places = Vec::new();
    for i in 0..26 {
        let a = i as f32 * TAU / 26.0 + rng.range([-0.15, 0.15]);
        let rad = rng.range([6.5, 16.0]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad * 1.15);
        let y = height(pt[0], pt[1]);
        fern_places.push(
            Place::new(pt[0], y - 0.05, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.75, 1.35])),
        );
    }
    world.spawn_lod_at(vec![LodLevel::new(fern_mesh, 140.0)], &fern_places)?;

    // Foreground human-scale anchor: weathered plank footbridge + stone cairn + lantern post.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    // Cairn + wooden lantern post
    let mut cairn = Mesh::new();
    for k in 0..6 {
        let r_slab = 0.42 - k as f32 * 0.055;
        let slab = Shape::cylinder(
            (0.0, 0.08 + k as f32 * 0.15, 0.0),
            Vec3::Y,
            r_slab,
            0.14,
            8,
            rgb(138, 130, 118),
        )?;
        cairn.append_translated(&slab, Vec3::ZERO)?;
    }
    cairn.set_surface_material(mat(0.86, 0.0, 0.0));
    world.place(cairn, Place::new(anchor[0], ay - 0.06, anchor[1]))?;

    let post_pt = [anchor[0] - 0.85, anchor[1] - 0.3];
    let py = height(post_pt[0], post_pt[1]);
    spawn_lantern_post(world, Vec3::new(post_pt[0], py, post_pt[1]), p.spec.yaw_deg, true)?;

    // Weathered plank footbridge beside the cairn
    let br_pt = p.world_xz(-p.spec.radius_m * 0.14, p.spec.radius_m * 0.56);
    let by = height(br_pt[0], br_pt[1]);
    let mut bridge = Mesh::new();
    for sx in [-0.6, 0.6] {
        bridge.add_box(Vec3::new(sx, 0.08, 0.0), Vec3::new(0.16, 0.18, 3.6), rgb(86, 68, 50))?;
    }
    for k in 0..9 {
        let pz = -1.6 + k as f32 * 0.4;
        bridge.add_box(Vec3::new(0.0, 0.21, pz), Vec3::new(1.55, 0.08, 0.34), rgb(116, 94, 70))?;
    }
    bridge.set_surface_material(mat(0.88, 0.0, 0.0));
    world.place(
        bridge,
        Place::new(br_pt[0], by - 0.04, br_pt[1]).with_yaw_deg(p.spec.yaw_deg + 28.0),
    )?;
    world.add_collider_box(Place::new(anchor[0], ay + 0.5, anchor[1]), Vec3::new(0.55, 0.6, 0.55))?;
    Ok(())
}

/// 3. The Pale-Rot Hollow: tall chalk-white bleached snag pines with amber &
/// dusky-violet shelf fungi, fallen mossy deadfall logs, toadstools, low cool
/// ground mist, 2 tiny low-lux root glows, and an abandoned mossy forester's cart.
fn spawn_pale_rot_grove(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let [cx, cz] = p.spec.at;
    let r = p.spec.radius_m;

    // 1. Shallow murky puddle at hollow floor.
    let cy = height(cx, cz);
    let mut puddle = Shape::cylinder((0.0, 0.0, 0.0), Vec3::Y, 5.2, 0.06, 16, rgb(52, 62, 56))?;
    puddle.set_surface_material(mat(0.08, 0.05, 0.0));
    world.place(puddle, Place::new(cx, cy + 0.16, cz))?;

    // 2. 8 tall chalk-white bleached snag pines ringed with amber & dusky-violet shelf fungi.
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + 0.22;
        let dist_r = r * rng.range([0.42, 0.72]);
        let pt = p.world_xz(a.cos() * dist_r, a.sin() * dist_r);
        let y = height(pt[0], pt[1]);
        let h_tree = rng.range([9.5, 14.0]);
        let mut snag = Mesh::new();
        add_tapered_prism(
            &mut snag,
            Vec3::new(0.0, -0.5, 0.0),
            0.52,
            0.18,
            h_tree,
            8,
            rgb(122, 118, 108),
            rgb(204, 198, 186),
        )?;
        // Tapered organic root buttresses gripping the hollow slopes
        for k in 0..5 {
            let ra = k as f32 * TAU / 5.0 + i as f32 * 0.7;
            add_tapered_prism(
                &mut snag,
                Vec3::new(ra.cos() * 0.48, -0.45, ra.sin() * 0.48),
                0.30,
                0.08,
                1.25,
                5,
                rgb(78, 82, 62),
                rgb(122, 118, 106),
            )?;
        }
        // Angled broken upper snag limbs (never rigid horizontal T-bars)
        for k in 0..3 {
            let ly = h_tree * (0.48 + k as f32 * 0.16);
            let ba = (i * 3 + k) as f32 * 2.1;
            let rot = Mat4::from_translation(Vec3::new(0.0, ly, 0.0))
                * Mat4::from_rotation_y(ba)
                * Mat4::from_rotation_z(0.68);
            let limb = Shape::cylinder((0.0, 0.75, 0.0), Vec3::Y, 0.09, 1.5, 5, rgb(188, 182, 170))?;
            // Append rotated limb points cleanly
            let base_p = Vec3::new(ba.cos() * 0.2, ly, ba.sin() * 0.2);
            let tip_p = rot.transform_point3(Vec3::new(0.0, 1.4, 0.0));
            let _ = limb;
            add_tapered_prism(
                &mut snag,
                base_p,
                0.11,
                0.03,
                (tip_p.y - base_p.y).max(0.6),
                5,
                rgb(186, 180, 168),
                rgb(172, 166, 154),
            )?;
            snag.add_box(
                (base_p + tip_p) * 0.5,
                Vec3::new(
                    (tip_p.x - base_p.x).abs().max(0.12),
                    0.12,
                    (tip_p.z - base_p.z).abs().max(0.12),
                ),
                rgb(184, 178, 166),
            )?;
        }
        // Tiered amber & dusky-violet shelf fungi hugging the white bark!
        for k in 0..7 {
            let fy = 1.0 + k as f32 * 0.62;
            let fa = (i as f32 * 1.7 + k as f32 * 1.25) % TAU;
            let col = if k % 3 == 0 {
                rgb(112, 84, 108) // dusky violet shelf
            } else {
                rgb(184, 126, 56) // warm ochre-amber shelf
            };
            let shelf = Shape::cylinder(
                (fa.cos() * 0.42, fy, fa.sin() * 0.42),
                Vec3::Y,
                0.28 + (k % 2) as f32 * 0.08,
                0.08,
                7,
                col,
            )?;
            snag.append_translated(&shelf, Vec3::ZERO)?;
        }
        snag.set_surface_material(mat(0.86, 0.0, 0.0));
        world.place(snag, Place::new(pt[0], y, pt[1]).with_yaw_deg(a.to_degrees()))?;
        world.add_collider_box(Place::new(pt[0], y + 2.5, pt[1]), Vec3::new(0.55, 2.5, 0.55))?;
    }

    // 3. 6 fallen mossy deadfall logs criss-crossing the hollow slopes.
    for i in 0..6 {
        let a = i as f32 * TAU / 6.0 + 0.5;
        let mid_pt = p.world_xz(a.cos() * r * 0.42, a.sin() * r * 0.42);
        let dir = a + 1.15;
        let half = rng.range([2.8, 4.4]);
        spawn_fallen_trunk(
            world,
            [mid_pt[0] - dir.cos() * half, mid_pt[1] - dir.sin() * half],
            [mid_pt[0] + dir.cos() * half, mid_pt[1] + dir.sin() * half],
            rng.range([0.2, 0.3]),
            rgb(84, 88, 66),
            0.9,
            height,
        )?;
    }

    // 4. Dense clusters of pale toadstools around roots and logs.
    let mut shroom = Mesh::new();
    for &(ox, oz, sh, cr) in &[
        (0.0, 0.0, 0.24, 0.16),
        (0.24, 0.14, 0.18, 0.12),
        (-0.2, 0.18, 0.15, 0.10),
        (0.1, -0.22, 0.21, 0.13),
    ] {
        let stem = Shape::cylinder((ox, sh * 0.5, oz), Vec3::Y, cr * 0.28, sh, 6, rgb(186, 180, 166))?;
        shroom.append_translated(&stem, Vec3::ZERO)?;
        add_tapered_prism(
            &mut shroom,
            Vec3::new(ox, sh, oz),
            cr,
            cr * 0.25,
            cr * 0.55,
            7,
            rgb(198, 192, 176),
            rgb(214, 208, 192),
        )?;
    }
    shroom.set_surface_material(mat(0.76, 0.0, 0.0));
    let mut shroom_places = Vec::new();
    for i in 0..32 {
        let a = i as f32 * TAU / 32.0 + rng.range([-0.2, 0.2]);
        let rad = rng.range([4.2, r * 0.78]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        shroom_places.push(
            Place::new(pt[0], height(pt[0], pt[1]) - 0.03, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.8, 1.4])),
        );
    }
    world.spawn_lod_at(vec![LodLevel::new(shroom, 90.0)], &shroom_places)?;

    // 5. Low greenish-grey ground mist drifting across the hollow floor.
    let mist = ParticleEmitter::new(Vec3::new(cx, cy + 0.55, cz))
        .with_rate(11.0)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(9.0, 0.65, 9.0))
        .with_velocity(Vec3::new(0.15, 0.06, 0.1))
        .with_velocity_jitter(Vec3::new(0.18, 0.06, 0.18))
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Alpha)
        .with_color(Color::rgba(154, 172, 158, 74))
        .with_secondary_color(Color::rgba(130, 148, 138, 12))
        .with_size(2.3)
        .with_size_variation(0.4)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_lifetime(7.0)
        .with_drag(0.45);
    world.particles_mut().start(mist)?;

    // 6. Two tiny low-lux bioluminescent root hollows (05 §2.3: teal & spore-amber).
    for (lx, lz, col, emissive, intensity, range) in [
        (-4.5, -5.8, rgb(58, 168, 160), 1.35, 1.8, 7.0),
        (4.8, -4.6, rgb(201, 140, 62), 1.25, 1.6, 6.5),
    ] {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        // Organic dark mossy root mounds sheltering the undercut hollow
        let mut mound = Mesh::new();
        add_tapered_prism(&mut mound, Vec3::new(-0.85, -0.25, -0.2), 0.72, 0.25, 1.35, 6, rgb(48, 44, 34), rgb(64, 72, 46))?;
        add_tapered_prism(&mut mound, Vec3::new(0.85, -0.25, -0.2), 0.68, 0.24, 1.25, 6, rgb(48, 44, 34), rgb(64, 72, 46))?;
        add_tapered_prism(&mut mound, Vec3::new(0.0, 0.85, -0.35), 1.25, 0.55, 0.65, 7, rgb(56, 66, 42), rgb(68, 82, 48))?;
        mound.set_surface_material(mat(0.92, 0.0, 0.0));
        world.place(mound, Place::new(pt[0], y, pt[1]).with_yaw_deg(p.spec.yaw_deg))?;

        let mut cluster = Mesh::new();
        for &(ox, oy, oz, rad) in &[
            (0.0, 0.25, 0.0, 0.16),
            (-0.24, 0.18, 0.12, 0.11),
            (0.22, 0.2, -0.1, 0.12),
        ] {
            let orb = Shape::ball((ox, oy, oz), rad, col)?;
            cluster.append_translated(&orb, Vec3::ZERO)?;
        }
        cluster.set_surface_material(mat(0.45, 0.0, emissive));
        world.place(cluster, Place::new(pt[0], y, pt[1]))?;
        world.add_lamp(Lamp::point(Vec3::new(pt[0], y + 0.5, pt[1]), col, intensity, range))?;
    }

    // 7. Human-scale foreground anchor: abandoned mossy wooden forester's cart at the rim.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    let mut cart = build_wooden_cart(rgb(92, 80, 62), rgb(74, 88, 52))?;
    cart.set_surface_material(mat(0.9, 0.0, 0.0));
    world.place(
        cart,
        Place::new(anchor[0], ay - 0.05, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg - 42.0)
            .with_pitch_deg(4.0),
    )?;
    world.add_collider_box(Place::new(anchor[0], ay + 0.7, anchor[1]), Vec3::new(1.3, 0.8, 1.0))?;
    Ok(())
}

/// 4. The Sheared Ring: sunken stepped pale limestone circular terrace, wide
/// entry stairs, 8 fluted Age II Silver Concord marble columns sheared cleanly
/// at diagonal angles with upper drums floating overhead, hairline silver-cobalt
/// fracture seams, and a cast-iron waypost lantern on the entrance pier.
fn spawn_updraft_monoliths(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    floaters: &mut Vec<Floater>,
    anomalies: &mut Vec<AnomalySite>,
) -> EngineResult<()> {
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    let stone_light = rgb(198, 190, 174);
    let stone_mid = rgb(172, 164, 150);
    let stone_dark = rgb(138, 132, 122);

    // 1. Sunken stepped pale limestone circular terrace (3 concentric bench rings
    //    with front & rear entry stair gaps).
    let mut terrace = Mesh::new();
    let segs = 32usize;
    for (tier, &(r_in, r_out, y_top)) in [
        (10.8f32, 12.0f32, 0.42f32),
        (12.0f32, 13.2f32, 0.84f32),
        (13.2f32, 14.3f32, 1.24f32),
    ]
    .iter()
    .enumerate()
    {
        let col = [stone_light, stone_mid, stone_dark][tier];
        for i in 0..segs {
            let a0 = i as f32 * TAU / segs as f32;
            let a1 = (i + 1) as f32 * TAU / segs as f32;
            let amid = (a0 + a1) * 0.5;
            // Leave wide entry openings at local +Z (amid ~ PI/2) and -Z (amid ~ 3*PI/2).
            let dx = amid.cos();
            let dz = amid.sin();
            if dx.abs() < 0.28 && dz.abs() > 0.88 {
                continue;
            }
            let p00 = Vec3::new(a0.cos() * r_in, -0.45, a0.sin() * r_in);
            let p01 = Vec3::new(a1.cos() * r_in, -0.45, a1.sin() * r_in);
            let p10 = Vec3::new(a0.cos() * r_in, y_top, a0.sin() * r_in);
            let p11 = Vec3::new(a1.cos() * r_in, y_top, a1.sin() * r_in);
            let q00 = Vec3::new(a0.cos() * r_out, -0.45, a0.sin() * r_out);
            let q01 = Vec3::new(a1.cos() * r_out, -0.45, a1.sin() * r_out);
            let q10 = Vec3::new(a0.cos() * r_out, y_top, a0.sin() * r_out);
            let q11 = Vec3::new(a1.cos() * r_out, y_top, a1.sin() * r_out);
            let add_q = |m: &mut Mesh, pts: [Vec3; 4], c: Color| -> EngineResult<()> {
                let ids = [
                    m.add_point(pts[0])?,
                    m.add_point(pts[1])?,
                    m.add_point(pts[2])?,
                    m.add_point(pts[3])?,
                ];
                for id in ids {
                    m.set_point_color(id, c)?;
                }
                m.add_quad(ids[0], ids[1], ids[2], ids[3])
            };
            // Top tread (CCW seen from +Y), inner face, outer face
            add_q(&mut terrace, [p10, p11, q11, q10], col)?;
            add_q(&mut terrace, [p00, p01, p11, p10], stone_mid)?;
            add_q(&mut terrace, [q01, q00, q10, q11], stone_dark)?;
        }
    }
    // Entry stairway treads at local +Z and -Z
    for dir in [-1.0f32, 1.0f32] {
        for step in 0..3 {
            let z = dir * (11.2 + step as f32 * 0.95);
            let h_step = 0.28 + step as f32 * 0.28;
            terrace.add_box(Vec3::new(0.0, h_step * 0.5 - 0.1, z), Vec3::new(4.4, h_step + 0.2, 0.95), stone_light)?;
        }
        // Low stone entry piers flanking the stairs
        for sx in [-2.6, 2.6] {
            terrace.add_box(Vec3::new(sx, 0.5, dir * 13.8), Vec3::new(1.05, 1.3, 1.05), stone_light)?;
        }
    }
    // Inlaid stone rings in the swept gravel center
    for &ring_r in &[2.6f32, 4.8f32, 8.4f32] {
        for i in 0..24 {
            let a = i as f32 * TAU / 24.0;
            terrace.add_box(
                Vec3::new(a.cos() * ring_r, 0.04, a.sin() * ring_r),
                Vec3::new(0.55, 0.1, 0.55),
                stone_light,
            )?;
        }
    }
    terrace.set_surface_material(mat(0.76, 0.0, 0.0));
    world.place(terrace, Place::new(cx, cy, cz).with_yaw_deg(p.spec.yaw_deg))?;

    // 2. 8 fluted Age II Silver Concord marble columns sheared cleanly at a diagonal
    //    angle with their shattered upper 2-drum segments suspended overhead!
    let center3 = Vec3::new(cx, cy, cz);
    let col_r = 8.4f32;
    let marble_col = rgb(206, 200, 188);
    let marble_flute = rgb(178, 172, 160);
    let seam_col = rgb(139, 184, 240);
    let mut seam_lines = Vec::with_capacity(8);

    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + PI / 8.0;
        let pt = p.world_xz(a.cos() * col_r, a.sin() * col_r);
        let gy = height(pt[0], pt[1]);
        let col_yaw = (a.to_degrees() + p.spec.yaw_deg).rem_euclid(360.0);
        let lower_h = 3.5 + (i % 3) as f32 * 0.45;
        let shear_slope = 0.65f32;
        let gap = 2.4 + ((i + 1) % 3) as f32 * 0.65;
        let upper_h = 3.1 + (i % 2) as f32 * 0.55;

        // Lower column (plinth + base + fluted sheared shaft)
        let mut lower = build_sheared_column_lower(0.52, lower_h, shear_slope, marble_col, marble_flute)?;
        lower.set_surface_material(mat(0.68, 0.0, 0.0));
        world.place(lower, Place::new(pt[0], gy - 0.08, pt[1]).with_yaw_deg(col_yaw))?;
        world.add_collider_box(
            Place::new(pt[0], gy + lower_h * 0.5, pt[1]),
            Vec3::new(0.75, lower_h * 0.5, 0.75),
        )?;

        // Subtle hairline silver-cobalt fracture glow along the sheared diagonal lip
        let (sy, cyw) = col_yaw.to_radians().sin_cos();
        let ring_pts: Vec<Vec3> = (0..12)
            .map(|k| {
                let ka = k as f32 * TAU / 12.0;
                let lx = ka.cos() * 0.53;
                let lz = ka.sin() * 0.53;
                let ly = lower_h + lx * shear_slope;
                Vec3::new(
                    pt[0] + lx * cyw + lz * sy,
                    gy - 0.08 + ly,
                    pt[1] - lx * sy + lz * cyw,
                )
            })
            .collect();
        let seam_id = world
            .fx_lines_mut()
            .spawn(FxLine::closed(ring_pts, seam_col).width(0.025).glow(1.4))?;
        seam_lines.push((seam_id, seam_col, 1.4));

        // Floating upper 2-drum segment (exact matching diagonal shear at base!)
        let mut upper = build_sheared_column_upper(0.50, upper_h, shear_slope, marble_col, marble_flute)?;
        upper.set_surface_material(mat(0.64, 0.0, 0.0));
        let base_pos = Vec3::new(pt[0], gy + lower_h + gap, pt[1]);
        let entity = world.place(
            upper,
            Place::new(base_pos.x, base_pos.y, base_pos.z).with_yaw_deg(col_yaw),
        )?;
        floaters.push(Floater {
            entity,
            pocket_center: center3,
            kind: FloaterKind::Bob {
                base_pos,
                base_yaw: col_yaw,
                phase: i as f32 * 0.9,
                bob_amp: 0.22 + (i % 2) as f32 * 0.08,
                bob_speed: 0.65 + (i % 3) as f32 * 0.12,
                sway_deg: 2.2,
            },
        });
    }

    anomalies.push(AnomalySite {
        center: center3,
        lamp: None,
        seam_lines,
        resonance_pos: Vec3::new(cx, cy + 2.5, cz),
        resonance_spread: Vec3::new(8.0, 2.8, 8.0),
        resonance_emitter: None,
        last_boost: 0.0,
    });

    // Subtle rising silver-dust motes inside the ring.
    let motes = ParticleEmitter::new(Vec3::new(cx, cy + 2.2, cz))
        .with_rate(6.0)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(7.5, 2.5, 7.5))
        .with_velocity(Vec3::new(0.0, 0.25, 0.0))
        .with_velocity_jitter(Vec3::new(0.06, 0.08, 0.06))
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Additive)
        .with_color(Color::rgba(180, 206, 240, 140))
        .with_secondary_color(Color::rgba(150, 180, 224, 60))
        .with_size(0.04)
        .with_size_variation(0.5)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_lifetime(5.0)
        .with_drag(0.2)
        .with_emissive_intensity(1.25);
    world.particles_mut().start(motes)?;

    // 3. Human-scale foreground anchor: cast-iron Concord waypost lantern standing
    //    cleanly atop the entrance pier.
    let pier_pt = p.world_xz(2.6, 13.8);
    spawn_lantern_post(world, Vec3::new(pier_pt[0], cy + 1.15, pier_pt[1]), p.spec.yaw_deg, false)?;
    Ok(())
}

/// 5. The Star-Glass Thicket: pale alkali basin, 5 gnarled acacia/juniper
/// volcanic-glass silhouettes (low roughness 0.08, crisp metallic/glass sheen,
/// zero neon), jagged dark glossy fulgurite spires, and red-rock traveller cairn.
fn spawn_glass_orchard(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    // 1. 5 gnarled smoky-silver / volcanic-amethyst glass acacia/juniper trees.
    let trees: [(f32, f32, f32, f32); 5] = [
        (5.5, 3.2, 1.15, 20.0),
        (-6.2, -1.8, 1.0, 145.0),
        (1.2, -8.5, 0.92, 260.0),
        (-2.5, 6.8, 0.88, 75.0),
        (8.8, -5.2, 0.82, 310.0),
    ];
    for &(lx, lz, scale, yaw) in &trees {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        let mut tree = build_glass_tree(scale)?;
        // Crisp volcanic glass specularity, ZERO neon!
        tree.set_surface_material(mat(0.08, 0.55, 0.0));
        world.place(
            tree,
            Place::new(pt[0], y - 0.15, pt[1]).with_yaw_deg(p.spec.yaw_deg + yaw),
        )?;
        world.add_collider_box(Place::new(pt[0], y + 1.5, pt[1]), Vec3::new(0.75 * scale, 1.5, 0.75 * scale))?;
    }

    // 2. 16 jagged dark glossy fulgurite spires erupting around the tree roots.
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0 + rng.range([-0.18, 0.18]);
        let rad = rng.range([2.8, 14.5]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        let h_spire = rng.range([1.1, 2.7]);
        let mut spire = Mesh::new();
        add_tapered_prism(
            &mut spire,
            Vec3::new(0.0, -0.35, 0.0),
            rng.range([0.24, 0.44]),
            0.03,
            h_spire,
            5,
            rgb(44, 42, 50),
            rgb(96, 92, 108),
        )?;
        spire.set_surface_material(mat(0.12, 0.35, 0.0));
        world.place(
            spire,
            Place::new(pt[0], y, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_pitch_deg(rng.range([-12.0, 12.0]))
                .with_roll_deg(rng.range([-10.0, 10.0])),
        )?;
    }

    // 3. Human-scale foreground anchor: stacked red-sandstone traveller's cairn + coiled pack.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    let mut cairn = Mesh::new();
    for k in 0..7 {
        let rw = 0.52 - k as f32 * 0.062;
        let slab = Shape::cylinder(
            (0.0, 0.08 + k as f32 * 0.17, 0.0),
            Vec3::Y,
            rw,
            0.16,
            7,
            if k % 2 == 0 { rgb(156, 98, 70) } else { rgb(140, 86, 62) },
        )?;
        cairn.append_translated(&slab, Vec3::ZERO)?;
    }
    // Weathered canvas pack & coiled rope beside the cairn
    cairn.add_box(Vec3::new(0.75, 0.22, 0.15), Vec3::new(0.55, 0.36, 0.38), rgb(118, 106, 86))?;
    let coil = Shape::cylinder((0.55, 0.26, 0.42), Vec3::Z, 0.22, 0.14, 10, rgb(164, 142, 106))?;
    cairn.append_translated(&coil, Vec3::ZERO)?;
    cairn.set_surface_material(mat(0.84, 0.0, 0.0));
    world.place(
        cairn,
        Place::new(anchor[0], ay - 0.08, anchor[1]).with_yaw_deg(p.spec.yaw_deg),
    )?;
    world.add_collider_box(Place::new(anchor[0], ay + 0.6, anchor[1]), Vec3::new(0.65, 0.7, 0.65))?;
    Ok(())
}

/// 6. The Cinder Swath: elongated directional wildfire scar through pine woods,
/// standing charcoal snags, fallen charred logs, pioneer magenta fireweed &
/// golden grass blooms, and a half-charred iron-banded boundary post.
fn spawn_wildfire_scar(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let r = p.spec.radius_m;
    let long_r = r * p.spec.aspect.max(1.0);

    // 1. 11 standing charcoal-black snag trunks distributed along the swath.
    for i in 0..11 {
        let lx = rng.range([-r * 0.68, r * 0.68]);
        let lz = -long_r * 0.72 + (i as f32 / 10.0) * long_r * 1.44 + rng.range([-2.5, 2.5]);
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        let h_snag = rng.range([6.5, 12.5]);
        let mut snag = Mesh::new();
        add_tapered_prism(
            &mut snag,
            Vec3::new(0.0, -0.4, 0.0),
            0.30,
            0.08,
            h_snag,
            7,
            rgb(32, 28, 26),
            rgb(44, 40, 38),
        )?;
        for k in 0..3 {
            let ly = h_snag * (0.45 + k as f32 * 0.16);
            snag.add_box(
                Vec3::new(if k % 2 == 0 { 0.48 } else { -0.48 }, ly, 0.0),
                Vec3::new(1.1, 0.11, 0.11),
                rgb(36, 32, 30),
            )?;
        }
        snag.set_surface_material(mat(0.92, 0.0, 0.0));
        world.place(
            snag,
            Place::new(pt[0], y, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_roll_deg(rng.range([-4.0, 4.0])),
        )?;
    }

    // 2. 13 fallen charred pine logs aligned roughly along the wind direction.
    for _ in 0..13 {
        let lx = rng.range([-r * 0.65, r * 0.65]);
        let lz = rng.range([-long_r * 0.72, long_r * 0.72]);
        let half = rng.range([2.6, 4.6]);
        let ang = rng.range([-0.45, 0.45]);
        let a = p.world_xz(lx - ang.sin() * half, lz - ang.cos() * half);
        let b = p.world_xz(lx + ang.sin() * half, lz + ang.cos() * half);
        spawn_fallen_trunk(world, a, b, rng.range([0.16, 0.25]), rgb(34, 30, 28), 0.92, height)?;
    }

    // 3. Pioneer magenta-pink fireweed & golden grass clumps blooming richly along
    //    both sunlit margins of the clearing (zero emission, natural wildflower hues).
    let mut fireweed = build_fireweed_clump()?;
    fireweed.set_surface_material(mat(0.84, 0.0, 0.0));
    let mut places = Vec::new();
    for i in 0..54 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = side * rng.range([r * 0.22, r * 0.88]);
        let lz = rng.range([-long_r * 0.82, long_r * 0.82]);
        let pt = p.world_xz(lx, lz);
        places.push(
            Place::new(pt[0], height(pt[0], pt[1]) - 0.04, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.8, 1.45])),
        );
    }
    world.spawn_lod_at(vec![LodLevel::new(fireweed, 130.0)], &places)?;

    // 4. Human-scale foreground anchor: half-charred iron-banded carved boundary post.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    let mut post = Mesh::new();
    post.add_box(Vec3::new(0.0, 0.82, 0.0), Vec3::new(0.26, 1.85, 0.26), rgb(96, 80, 62))?;
    // Charred lower third
    post.add_box(Vec3::new(0.0, 0.30, 0.0), Vec3::new(0.28, 0.65, 0.28), rgb(34, 30, 28))?;
    // Forged iron bands
    for by in [0.58, 1.32] {
        post.add_box(Vec3::new(0.0, by, 0.0), Vec3::new(0.30, 0.07, 0.30), rgb(64, 66, 70))?;
    }
    post.set_surface_material(mat(0.82, 0.15, 0.0));
    world.place(
        post,
        Place::new(anchor[0], ay - 0.12, anchor[1]).with_yaw_deg(p.spec.yaw_deg),
    )?;
    world.add_collider_box(Place::new(anchor[0], ay + 0.8, anchor[1]), Vec3::new(0.25, 0.9, 0.25))?;
    Ok(())
}

// --------------------------------------------------- frontier & roadside vignettes

fn spawn_burned_cart(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    let mut cart = build_wooden_cart(rgb(44, 38, 34), rgb(30, 26, 24))?;
    cart.set_surface_material(mat(0.92, 0.0, 0.0));
    world.place(
        cart,
        Place::new(cx, cy - 0.05, cz)
            .with_yaw_deg(p.spec.yaw_deg)
            .with_roll_deg(32.0),
    )?;
    // Scattered charred barrels & broken crate
    for &(lx, lz, yaw, roll) in &[(2.2, 0.8, 35.0, 88.0), (-1.9, 1.5, 120.0, 12.0), (1.4, -1.8, 70.0, 0.0)] {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        let mut barrel = Shape::cylinder((0.0, 0.38, 0.0), Vec3::Y, 0.32, 0.78, 10, rgb(62, 48, 38))?;
        barrel.set_surface_material(mat(0.88, 0.0, 0.0));
        world.place(
            barrel,
            Place::new(pt[0], y - 0.04, pt[1])
                .with_yaw_deg(yaw)
                .with_roll_deg(roll),
        )?;
    }
    world.add_collider_box(Place::new(cx, cy + 0.65, cz), Vec3::new(1.5, 0.75, 1.1))?;
    Ok(())
}

fn spawn_felled_barricade(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    for &(lz, rad) in &[(-0.4, 0.24), (0.35, 0.22), (0.0, 0.19)] {
        let a = p.world_xz(-3.6, lz);
        let b = p.world_xz(3.6, lz + 0.3);
        spawn_fallen_trunk(world, a, b, rad, rgb(92, 72, 52), 0.88, height)?;
    }
    // Sharpened defensive stakes leaning outward
    for i in 0..7 {
        let lx = -3.0 + i as f32 * 1.0;
        let pt = p.world_xz(lx, 0.8);
        let y = height(pt[0], pt[1]);
        let mut stake = Mesh::new();
        add_tapered_prism(&mut stake, Vec3::new(0.0, -0.2, 0.0), 0.11, 0.02, 1.85, 6, rgb(98, 76, 54), rgb(144, 118, 86))?;
        stake.set_surface_material(mat(0.86, 0.0, 0.0));
        world.place(
            stake,
            Place::new(pt[0], y, pt[1])
                .with_yaw_deg(p.spec.yaw_deg)
                .with_pitch_deg(32.0),
        )?;
    }
    let [cx, cz] = p.spec.at;
    world.add_collider_box(
        Place::new(cx, height(cx, cz) + 0.6, cz).with_yaw_deg(p.spec.yaw_deg),
        Vec3::new(3.6, 0.7, 0.9),
    )?;
    Ok(())
}

fn spawn_redjaw_warning(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    for &(lx, lz, h_pole) in &[(0.0, 0.0, 3.2), (-2.1, 1.1, 2.5), (2.2, -0.8, 2.7)] {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        let mut totem = Mesh::new();
        add_tapered_prism(&mut totem, Vec3::new(0.0, -0.25, 0.0), 0.13, 0.07, h_pole, 6, rgb(66, 50, 38), rgb(52, 40, 32))?;
        // Crossbar + bleached bone skull & dark hide strips
        totem.add_box(Vec3::new(0.0, h_pole * 0.74, 0.0), Vec3::new(1.15, 0.10, 0.10), rgb(80, 62, 46))?;
        let skull = Shape::ball((0.0, h_pole * 0.78, 0.12), 0.18, rgb(196, 186, 166))?;
        totem.append_translated(&skull, Vec3::ZERO)?;
        totem.add_box(Vec3::new(-0.38, h_pole * 0.56, 0.0), Vec3::new(0.16, 0.55, 0.04), rgb(88, 38, 30))?;
        totem.add_box(Vec3::new(0.38, h_pole * 0.54, 0.0), Vec3::new(0.16, 0.62, 0.04), rgb(58, 44, 36))?;
        totem.set_surface_material(mat(0.88, 0.0, 0.0));
        world.place(totem, Place::new(pt[0], y, pt[1]).with_yaw_deg(p.spec.yaw_deg + lx * 14.0))?;
    }
    let [cx, cz] = p.spec.at;
    world.add_collider_box(Place::new(cx, height(cx, cz) + 1.2, cz), Vec3::new(0.35, 1.2, 0.35))?;
    Ok(())
}

fn spawn_lumber_stack(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    // Stacked peeled pine logs on timber skids
    let mut stack = Mesh::new();
    for sz in [-1.1, 1.1] {
        stack.add_box(Vec3::new(0.0, 0.08, sz), Vec3::new(2.2, 0.16, 0.2), rgb(96, 74, 52))?;
    }
    for row in 0..3 {
        let count = 4 - row;
        for i in 0..count {
            let x = (i as f32 - (count - 1) as f32 * 0.5) * 0.46;
            let y = 0.36 + row as f32 * 0.38;
            let log = Shape::cylinder((x, y, 0.0), Vec3::Z, 0.21, 3.6, 8, rgb(166, 134, 92))?;
            stack.append_translated(&log, Vec3::ZERO)?;
        }
    }
    stack.set_surface_material(mat(0.84, 0.0, 0.0));
    world.place(stack, Place::new(cx, cy - 0.04, cz).with_yaw_deg(p.spec.yaw_deg))?;
    world.add_collider_box(
        Place::new(cx, cy + 0.7, cz).with_yaw_deg(p.spec.yaw_deg),
        Vec3::new(1.1, 0.75, 1.85),
    )?;
    // Fresh-cut pine stumps & chopping block nearby
    for &(lx, lz, rad) in &[(2.6, 1.8, 0.34), (-2.8, -1.4, 0.38), (2.2, -2.2, 0.28)] {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        let mut stump = Mesh::new();
        add_tapered_prism(&mut stump, Vec3::new(0.0, -0.15, 0.0), rad * 1.18, rad, 0.68, 8, rgb(88, 66, 48), rgb(186, 156, 114))?;
        stump.set_surface_material(mat(0.86, 0.0, 0.0));
        world.place(stump, Place::new(pt[0], y, pt[1]))?;
    }
    Ok(())
}

fn spawn_cold_camp(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    let mut ring = Mesh::new();
    for i in 0..9 {
        let a = i as f32 * TAU / 9.0;
        let stone = Shape::ball((a.cos() * 0.72, 0.12, a.sin() * 0.72), 0.19, rgb(104, 100, 94))?;
        ring.append_translated(&stone, Vec3::ZERO)?;
    }
    let ash = Shape::cylinder((0.0, 0.04, 0.0), Vec3::Y, 0.56, 0.08, 10, rgb(66, 64, 62))?;
    ring.append_translated(&ash, Vec3::ZERO)?;
    // Weathered canvas pack beside the fire ring
    ring.add_box(Vec3::new(1.3, 0.2, 0.4), Vec3::new(0.55, 0.34, 0.38), rgb(120, 104, 82))?;
    ring.set_surface_material(mat(0.88, 0.0, 0.0));
    world.place(ring, Place::new(cx, cy - 0.04, cz).with_yaw_deg(p.spec.yaw_deg))?;
    // Hewn log bench
    let a = p.world_xz(-1.6, -1.2);
    let b = p.world_xz(1.2, -1.6);
    spawn_fallen_trunk(world, a, b, 0.22, rgb(96, 78, 58), 0.88, height)?;
    Ok(())
}

fn spawn_concord_drum(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    let mut drum = build_fluted_drum(0.72, 1.55, rgb(196, 190, 176), rgb(166, 160, 148))?;
    drum.set_surface_material(mat(0.74, 0.0, 0.0));
    world.place(
        drum,
        Place::new(cx, cy + 0.18, cz)
            .with_yaw_deg(p.spec.yaw_deg)
            .with_pitch_deg(78.0),
    )?;
    world.add_collider_box(Place::new(cx, cy + 0.55, cz), Vec3::new(0.95, 0.65, 0.95))?;
    Ok(())
}

// --------------------------------------------------- wayfinding builders

fn spawn_signpost(
    world: &mut World,
    sp: &Signpost,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let [x, z] = sp.at;
    let y = height(x, z);
    let mut post = Mesh::new();
    // Stone base collar so the timber post looks planted in the verge.
    let collar = Shape::cylinder((0.0, 0.14, 0.0), Vec3::Y, 0.36, 0.34, 7, rgb(132, 128, 120))?;
    post.append_translated(&collar, Vec3::ZERO)?;
    // Chamfered cedar timber post
    post.add_box(Vec3::new(0.0, 1.45, 0.0), Vec3::new(0.18, 3.0, 0.18), rgb(104, 78, 54))?;
    // Cap finial
    post.add_box(Vec3::new(0.0, 2.98, 0.0), Vec3::new(0.24, 0.10, 0.24), rgb(82, 62, 44))?;
    post.set_surface_material(mat(0.86, 0.0, 0.0));
    world.place(post, Place::new(x, y - 0.10, z))?;

    // Physical directional pointer arms aligned along each outgoing road bearing!
    for (i, arm) in sp.arms.iter().enumerate() {
        let arm_y = 2.68 - i as f32 * 0.28;
        let mut board = Mesh::new();
        // Board extends forward along +Z (Engine yaw 0 = +Z) with tapered arrow tip
        board.add_box(Vec3::new(0.0, 0.0, 0.52), Vec3::new(0.06, 0.21, 0.95), rgb(156, 126, 88))?;
        board.add_box(Vec3::new(0.0, 0.0, 1.05), Vec3::new(0.05, 0.13, 0.18), rgb(142, 112, 76))?;
        board.set_surface_material(mat(0.84, 0.0, 0.0));
        world.place(board, Place::new(x, y + arm_y, z).with_yaw_deg(arm.yaw_deg))?;
    }
    world.add_collider_box(Place::new(x, y + 1.4, z), Vec3::new(0.25, 1.45, 0.25))?;
    Ok(())
}

fn spawn_milestone(
    world: &mut World,
    ms: &Milestone,
    height: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<()> {
    let [x, z] = ms.at;
    let y = height(x, z);
    let mut stone = Mesh::new();
    // Stepped limestone plinth + weathered Concord obelisk
    stone.add_box(Vec3::new(0.0, 0.12, 0.0), Vec3::new(0.68, 0.34, 0.52), rgb(156, 150, 140))?;
    add_tapered_prism(
        &mut stone,
        Vec3::new(0.0, 0.24, 0.0),
        0.26,
        0.19,
        1.32,
        6,
        rgb(186, 180, 168),
        rgb(200, 194, 182),
    )?;
    // Recessed dark-slate numeral plaque facing +Z (the road)
    stone.add_box(Vec3::new(0.0, 1.02, 0.21), Vec3::new(0.26, 0.34, 0.04), rgb(64, 68, 74))?;
    stone.set_surface_material(mat(0.76, 0.0, 0.0));
    world.place(stone, Place::new(x, y - 0.10, z).with_yaw_deg(ms.yaw_deg))?;
    world.add_collider_box(Place::new(x, y + 0.75, z), Vec3::new(0.36, 0.8, 0.36))?;
    Ok(())
}

// --------------------------------------------------- shared prop geometry

fn spawn_lantern_post(
    world: &mut World,
    foot: Vec3,
    yaw_deg: f32,
    wooden: bool,
) -> EngineResult<()> {
    let mut post = Mesh::new();
    let col = if wooden { rgb(98, 76, 54) } else { rgb(52, 54, 58) };
    let rough = if wooden { 0.86 } else { 0.42 };
    let metal = if wooden { 0.0 } else { 0.82 };
    post.add_box(Vec3::new(0.0, 1.15, 0.0), Vec3::new(0.14, 2.45, 0.14), col)?;
    if wooden {
        post.add_box(Vec3::new(0.32, 2.18, 0.0), Vec3::new(0.74, 0.10, 0.10), col)?;
    } else {
        post.add_box(Vec3::new(0.0, 0.16, 0.0), Vec3::new(0.34, 0.32, 0.34), col)?;
        post.add_box(Vec3::new(0.0, 2.52, 0.0), Vec3::new(0.36, 0.08, 0.36), col)?;
    }
    post.set_surface_material(mat(rough, metal, 0.0));
    world.place(post, Place::new(foot.x, foot.y - 0.08, foot.z).with_yaw_deg(yaw_deg))?;

    let (sy, cy) = yaw_deg.to_radians().sin_cos();
    let local_off = if wooden { Vec3::new(0.58, 1.92, 0.0) } else { Vec3::new(0.0, 2.32, 0.0) };
    let glass_at = Vec3::new(
        foot.x + local_off.x * cy + local_off.z * sy,
        foot.y + local_off.y,
        foot.z - local_off.x * sy + local_off.z * cy,
    );
    let mut glass = Shape::box_at((0.0, 0.0, 0.0), (0.20, 0.28, 0.20), rgb(248, 184, 98))?;
    glass.set_surface_material(mat(0.25, 0.0, 1.6));
    world.place(glass, Place::new(glass_at.x, glass_at.y, glass_at.z))?;
    world.add_lamp(Lamp::fire(glass_at).intensity(3.4).range(9.5))?;
    Ok(())
}

fn build_wooden_cart(wood: Color, trim: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    // Plank bed & side rails
    m.add_box(Vec3::new(0.0, 0.72, 0.0), Vec3::new(1.35, 0.10, 2.1), wood)?;
    for sx in [-0.66, 0.66] {
        m.add_box(Vec3::new(sx, 1.02, 0.0), Vec3::new(0.08, 0.56, 2.1), wood)?;
        m.add_box(Vec3::new(sx, 1.24, 0.0), Vec3::new(0.10, 0.12, 2.1), trim)?;
    }
    m.add_box(Vec3::new(0.0, 1.02, -1.02), Vec3::new(1.35, 0.56, 0.08), wood)?;
    // Pulling shafts extending forward
    for sx in [-0.45, 0.45] {
        m.add_box(Vec3::new(sx, 0.54, 1.65), Vec3::new(0.09, 0.09, 1.5), wood)?;
    }
    // Two spoked wooden wheels
    for sx in [-0.82, 0.82] {
        let rim = Shape::cylinder((sx, 0.56, -0.1), Vec3::X, 0.56, 0.10, 12, wood)?;
        m.append_translated(&rim, Vec3::ZERO)?;
        let hub = Shape::cylinder((sx, 0.56, -0.1), Vec3::X, 0.14, 0.16, 8, trim)?;
        m.append_translated(&hub, Vec3::ZERO)?;
    }
    Ok(m)
}

fn build_fern_clump(dark: Color, bright: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..7 {
        let a = i as f32 * TAU / 7.0;
        let col = if i % 2 == 0 { dark } else { bright };
        let rot = Mat4::from_rotation_y(a) * Mat4::from_rotation_x(0.62);
        let p0 = rot.transform_point3(Vec3::new(-0.18, 0.0, 0.0));
        let p1 = rot.transform_point3(Vec3::new(0.18, 0.0, 0.0));
        let p2 = rot.transform_point3(Vec3::new(0.0, 0.82, 0.25));
        let i0 = m.add_point(p0)?;
        let i1 = m.add_point(p1)?;
        let i2 = m.add_point(p2)?;
        for id in [i0, i1, i2] {
            m.set_point_color(id, col)?;
        }
        m.add_triangle(i0, i1, i2)?;
        m.add_triangle(i2, i1, i0)?;
    }
    Ok(m)
}

fn build_fireweed_clump() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    // Golden grass base blades
    let grass_col = rgb(168, 144, 68);
    let bloom_a = rgb(186, 88, 142);
    let bloom_b = rgb(206, 114, 164);
    for i in 0..5 {
        let a = i as f32 * TAU / 5.0;
        let ox = a.cos() * 0.22;
        let oz = a.sin() * 0.22;
        add_tapered_prism(&mut m, Vec3::new(ox, 0.0, oz), 0.08, 0.02, 0.55, 4, rgb(120, 108, 52), grass_col)?;
    }
    // Tall magenta-pink fireweed flower spires
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0 + 0.4;
        let ox = a.cos() * 0.18;
        let oz = a.sin() * 0.18;
        let h_stem = 0.65 + (i % 2) as f32 * 0.28;
        add_tapered_prism(&mut m, Vec3::new(ox, 0.0, oz), 0.04, 0.03, h_stem * 0.45, 4, rgb(66, 86, 48), rgb(82, 102, 56))?;
        add_tapered_prism(
            &mut m,
            Vec3::new(ox, h_stem * 0.42, oz),
            0.09,
            0.02,
            h_stem * 0.68,
            5,
            bloom_a,
            bloom_b,
        )?;
    }
    Ok(m)
}

fn build_fluted_drum(radius: f32, height: f32, ridge: Color, groove: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let n = 24usize;
    let mut bot = Vec::with_capacity(n);
    let mut top = Vec::with_capacity(n);
    for i in 0..n {
        let a = i as f32 * TAU / n as f32;
        let is_groove = i % 2 == 1;
        let r = if is_groove { radius * 0.93 } else { radius };
        let col = if is_groove { groove } else { ridge };
        let b = m.add_point(Vec3::new(a.cos() * r, 0.0, a.sin() * r))?;
        m.set_point_color(b, col)?;
        let t = m.add_point(Vec3::new(a.cos() * r, height, a.sin() * r))?;
        m.set_point_color(t, col)?;
        bot.push(b);
        top.push(t);
    }
    let bc = m.add_point(Vec3::ZERO)?;
    m.set_point_color(bc, ridge)?;
    let tc = m.add_point(Vec3::new(0.0, height, 0.0))?;
    m.set_point_color(tc, ridge)?;
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_quad(bot[i], top[i], top[j], bot[j])?;
        m.add_triangle(top[i], tc, top[j])?;
        m.add_triangle(bot[j], bc, bot[i])?;
    }
    Ok(m)
}

fn build_sheared_column_lower(
    radius: f32,
    height: f32,
    shear_slope: f32,
    ridge: Color,
    groove: Color,
) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    // Square plinth + moulded torus collar
    m.add_box(Vec3::new(0.0, 0.18, 0.0), Vec3::new(radius * 2.6, 0.36, radius * 2.6), ridge)?;
    let base_ring = Shape::cylinder((0.0, 0.44, 0.0), Vec3::Y, radius * 1.18, 0.20, 14, ridge)?;
    m.append_translated(&base_ring, Vec3::ZERO)?;
    // Fluted shaft sheared cleanly at `y = height + x * shear_slope`
    let n = 24usize;
    let mut bot = Vec::with_capacity(n);
    let mut top = Vec::with_capacity(n);
    for i in 0..n {
        let a = i as f32 * TAU / n as f32;
        let is_groove = i % 2 == 1;
        let r = if is_groove { radius * 0.92 } else { radius };
        let col = if is_groove { groove } else { ridge };
        let (x, z) = (a.cos() * r, a.sin() * r);
        let y_top = height + x * shear_slope;
        let b = m.add_point(Vec3::new(x, 0.52, z))?;
        m.set_point_color(b, col)?;
        let t = m.add_point(Vec3::new(x, y_top, z))?;
        m.set_point_color(t, col)?;
        bot.push(b);
        top.push(t);
    }
    let tc = m.add_point(Vec3::new(0.0, height, 0.0))?;
    m.set_point_color(tc, rgb(172, 184, 198))?;
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_quad(bot[i], top[i], top[j], bot[j])?;
        m.add_triangle(top[i], tc, top[j])?;
    }
    Ok(m)
}

fn build_sheared_column_upper(
    radius: f32,
    height: f32,
    shear_slope: f32,
    ridge: Color,
    groove: Color,
) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let n = 24usize;
    let mut bot = Vec::with_capacity(n);
    let mut top = Vec::with_capacity(n);
    for i in 0..n {
        let a = i as f32 * TAU / n as f32;
        let is_groove = i % 2 == 1;
        let r = if is_groove { radius * 0.92 } else { radius };
        let col = if is_groove { groove } else { ridge };
        let (x, z) = (a.cos() * r, a.sin() * r);
        let y_bot = x * shear_slope;
        let y_top = height + x * (shear_slope * 0.85);
        let b = m.add_point(Vec3::new(x, y_bot, z))?;
        m.set_point_color(b, col)?;
        let t = m.add_point(Vec3::new(x, y_top, z))?;
        m.set_point_color(t, col)?;
        bot.push(b);
        top.push(t);
    }
    let bc = m.add_point(Vec3::ZERO)?;
    m.set_point_color(bc, rgb(172, 184, 198))?;
    let tc = m.add_point(Vec3::new(0.0, height, 0.0))?;
    m.set_point_color(tc, ridge)?;
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_quad(bot[i], top[i], top[j], bot[j])?;
        m.add_triangle(top[i], tc, top[j])?;
        m.add_triangle(bot[j], bc, bot[i])?;
    }
    Ok(m)
}

fn build_glass_tree(scale: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let trunk_dark = rgb(116, 108, 122);
    let glass_silver = rgb(186, 184, 194);
    let glass_amethyst = rgb(146, 128, 154);

    // Flared root buttresses & gnarled trunk segments
    add_tapered_prism(&mut m, Vec3::ZERO, 0.72 * scale, 0.34 * scale, 1.9 * scale, 7, trunk_dark, glass_silver)?;
    add_tapered_prism(&mut m, Vec3::new(0.18 * scale, 1.75 * scale, 0.1 * scale), 0.34 * scale, 0.22 * scale, 1.7 * scale, 6, glass_silver, glass_amethyst)?;

    // 4 sweeping gnarled branches + broad flat crystalline acacia canopy plates
    for &(dx, dz, len, h_off, rad_plate) in &[
        (1.6, 0.9, 2.2, 3.3, 1.75),
        (-1.8, 0.7, 2.3, 3.1, 1.65),
        (0.4, -1.7, 2.0, 3.5, 1.55),
        (-0.9, -1.2, 1.8, 2.9, 1.35),
    ] {
        let tip = Vec3::new(dx * scale, h_off * scale, dz * scale);
        // Limb strut
        let mid = (Vec3::new(0.15 * scale, 2.6 * scale, 0.05 * scale) + tip) * 0.5;
        let limb = Shape::box_at(mid, (len * 0.35 * scale, 0.18 * scale, len * 0.35 * scale), glass_silver)?;
        m.append_translated(&limb, Vec3::ZERO)?;
        // Layered faceted glass foliage plate
        add_tapered_prism(
            &mut m,
            tip - Vec3::new(0.0, 0.15 * scale, 0.0),
            rad_plate * scale,
            rad_plate * 0.65 * scale,
            0.34 * scale,
            8,
            glass_amethyst,
            glass_silver,
        )?;
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Host;
    use crate::space::LandSpace;
    use crate::world_map::Charting;
    use solvane_areas::continent::Continent;
    use solvane_areas::world::WorldMap;
    use solvane_areas::Area;
    use solvane_rules::Rules;
    use std::path::PathBuf;

    fn data_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    #[test]
    fn pocket_discovery_pins_and_one_time_xp_cannot_be_farmed() {
        let data = data_dir();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let base = Continent::new(map.clone(), Some(patch.clone()), 32.0);
        let plan = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());

        let mut charting = Charting::new(&map, &data).unwrap();
        let extra = pocket_map_places(&plan);
        assert_eq!(extra.len(), 6, "6 discoverable hero pockets");
        charting.add_places(extra);

        let rules: &'static Rules = Box::leak(Box::new(Rules::load(&data).unwrap()));
        let mut host = Host::new(
            rules,
            LandSpace {
                area: patch.clone(),
                continent: None,
            },
            patch.region_name(),
            patch.sites(),
        );
        let me = host.join("TestScout", [0.0, 0.0, 0.0], 0.0);
        let xp_before = host.player(me).unwrap().kit.xp;

        let crown = plan.find("crown_scar").unwrap();
        let found = charting.update_found(&[(me.0, crown.spec.at)]);
        assert!(
            found.iter().any(|(id, _)| id == "crown_scar"),
            "walking into crown_scar charts it: {found:?}"
        );
        assert!(charting.chart.places.contains("crown_scar"));

        let reward = discovery_xp_for(&plan, "crown_scar");
        assert!(reward >= 15.0 && reward <= 45.0, "modest discovery xp: {reward}");
        assert!(host.discover_with_xp(me, "crown_scar", &crown.spec.name, reward));
        let xp_after = host.player(me).unwrap().kit.xp;
        assert!(
            xp_after > xp_before,
            "first discovery grants XP ({xp_before} -> {xp_after})"
        );

        // Second discovery attempt (revisit / reload) must award zero additional XP.
        assert!(!host.discover_with_xp(me, "crown_scar", &crown.spec.name, reward));
        assert_eq!(host.player(me).unwrap().kit.xp, xp_after);
        assert!(charting.update_found(&[(me.0, crown.spec.at)]).is_empty());
    }

    #[test]
    fn lore_inspection_and_signpost_formatting_are_grounded() {
        assert_eq!(cardinal_name(0.0), "south");
        assert_eq!(cardinal_name(90.0), "east");
        assert_eq!(cardinal_name(180.0), "north");
        assert_eq!(cardinal_name(270.0), "west");
        assert!(format_distance(240.0).contains("paces"));
        assert!(format_distance(1800.0).contains("leagues"));

        let data = data_dir();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let base = Continent::new(map, Some(patch), 32.0);
        let plan = PocketPlan::load(&data, "veridia", &base).unwrap();

        let sp = plan.wayfinding.signposts.first().expect("a road signpost");
        let clue = signpost_inspectable(sp);
        assert!(!clue.body.is_empty());
        assert!(clue.body.contains("leagues") || clue.body.contains("paces"));

        let ms = plan.wayfinding.milestones.first().expect("a Concord milestone");
        let ms_clue = milestone_inspectable(ms);
        assert!(ms_clue.title.starts_with("Concord Milestone "));
        assert!(ms_clue.body.contains(&ms.near_place));
    }

    #[test]
    fn pocket_air_blends_smoothly_near_pocket_and_is_identity_far_away() {
        let data = data_dir();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let base_c = Continent::new(map, Some(patch), 32.0);
        let plan = PocketPlan::load(&data, "veridia", &base_c).unwrap();
        let base_air = Air {
            haze: 4.0,
            haze_height_m: Some(1200.0),
            distance_scale: 10.0,
            ground: Some([120, 120, 110]),
        };
        let hollow = plan.find("pale_rot_grove").unwrap();
        let inside = blend_air(&plan, &base_air, hollow.spec.at[0], hollow.spec.at[1]);
        assert!(inside.haze > base_air.haze + 4.0);
        let far = blend_air(&plan, &base_air, 0.0, 0.0);
        assert_eq!(far, base_air);
    }
}
