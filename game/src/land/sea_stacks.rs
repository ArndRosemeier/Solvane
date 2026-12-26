//! Sea stacks of black basalt in the lagoons (`lagoons.json`, `stacks`):
//! bundles of standing columns, broken off at different heights, each cut
//! across into drums that sit a little out of true. Green grows on their
//! ledges and hangs over the rims. The picture they follow is
//! `calibration/seabed/concept/views/coral-gardens-lagoon.webp`.

use super::wet_rock::{IVY, TURF};
use super::*;
use crate::dungeon::landmarks::hewn;
use solvane_areas::continent::lagoon::{StackForm, StackSpec};
use solvane_areas::noise::{fbm2, hash3, unit, Rng};
use std::collections::HashMap;

/// A column's width from corner to corner, m.
const WIDE: f32 = 1.5;
/// The columns go this deep under the sea.
const FOOT: f32 = -7.;
/// Up to how far each level of detail is drawn, m, and how long its drums are.
const LEVELS: [(f32, [f32; 2]); 3] = [(75., [0.7, 1.9]), (260., [2.2, 4.6]), (1500., [60., 61.])];

fn name(form: StackForm) -> &'static str {
    match form {
        StackForm::Arch => "sea_stack_arch",
        StackForm::Needle => "sea_stack_needle",
        StackForm::Broad => "sea_stack_broad",
    }
}

/// How high each form is drawn, m; a stack in the world is scaled from it.
fn own_height(form: StackForm) -> f32 {
    match form {
        StackForm::Arch => 19.,
        StackForm::Needle => 27.,
        StackForm::Broad => 16.,
    }
}

/// One standing column: its place in the hexagonal lattice, its middle and
/// between which heights it stands.
#[derive(Clone, Copy, Debug)]
struct Column {
    cell: (i32, i32),
    at: Vec2,
    from: f32,
    top: f32,
}

/// The middle of a cell of the lattice.
fn middle((i, j): (i32, i32)) -> Vec2 {
    let r = WIDE * 0.5;
    Vec2::new(3f32.sqrt() * r * (i as f32 + 0.5 * j as f32), 1.5 * r * j as f32)
}

const BESIDE: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

/// Bends the lattice, so that no two columns have the same cut and all of
/// them still touch.
fn bent(p: Vec2) -> Vec2 {
    p + 0.55 * Vec2::new(fbm2(0x57AC, p.x / 2.6, p.y / 2.6, 2), fbm2(0x57AD, p.x / 2.6, p.y / 2.6, 2))
}

/// Between which heights the rock stands at a point of a form.
fn rock_at(form: StackForm, p: Vec2) -> Option<[f32; 2]> {
    let ellipse = |x: f32, z: f32, a: f32, b: f32| Vec2::new((p.x - x) / a, (p.y - z) / b).length();
    let ragged = 0.16 * fbm2(0x57AE, p.x / 3.4, p.y / 3.4, 2);
    let mut top = f32::MIN;
    let mut raise = |d: f32, to: f32| {
        if d + ragged < 1. {
            top = top.max(to);
        }
    };
    match form {
        StackForm::Arch => {
            // A low shoulder over the gate, and the main block beside it.
            let d = ellipse(-4.9, 0., 7., 2.7);
            raise(d, 14. - 3. * d);
            let d = ellipse(4.6, 0., 5.2, 4.1);
            raise(d, 19. - 4.5 * d * d);
            raise(ellipse(5.6, 0.4, 6.4, 5.), 11.);
            raise(ellipse(7.4, 1.2, 6.2, 5.8), 5.4);
            raise(ellipse(-9.8, 0.4, 3., 3.8), 6.4);
            raise(ellipse(6., 0.5, 10., 7.4), 1.6);
            // The gate the sea has cut under the shoulder.
            let gate = 1. - ((p.x + 4.9) / 3.5).powi(2);
            if gate > 0. {
                let crown = 3. + 5.2 * gate.sqrt();
                return (top > crown + 0.8).then_some([crown, top]);
            }
        }
        StackForm::Needle => {
            let d = ellipse(-0.4, 0., 3.7, 3.1);
            raise(d, 27. - 9. * d.powf(1.5));
            let d = ellipse(-1., 0.3, 4.9, 4.1);
            raise(d, 13.5 - 1.5 * d);
            raise(ellipse(-0.6, 0.2, 5.8, 4.8), 10.);
            raise(ellipse(0.6, 0.4, 7.6, 5.9), 6.2);
            // A thin one that stands by itself.
            let d = ellipse(5.4, 1.2, 1.5, 1.4);
            raise(d, 17.5 - 6.5 * d);
            raise(ellipse(1.6, 1., 10.4, 8.2), 2.2);
        }
        StackForm::Broad => {
            let d = ellipse(0., 0., 5.8, 4.6);
            raise(d, 16. - 5. * d * d);
            raise(ellipse(1.6, 0.7, 6.6, 5.1), 10.6);
            raise(ellipse(-1.8, 0.8, 6.8, 5.6), 6.2);
            raise(ellipse(0.6, 0.4, 9.6, 7.8), 1.8);
        }
    }
    (top > f32::MIN).then_some([FOOT, top])
}

/// The columns of a form.
fn columns(form: StackForm) -> Vec<Column> {
    let mut out = vec![];
    for j in -14..=14 {
        for i in -20..=20 {
            let at = middle((i, j));
            let Some([from, top]) = rock_at(form, at) else { continue };
            let roll = |k: i64| unit(hash3(0x57AC + form as u64, (i as i64) << 8 | k, j as i64));
            // The outermost, at the water, lie broken: many are gone.
            if top < 2. && roll(1) < 0.42 {
                continue;
            }
            // Broken off in steps, not along a slope.
            let step = 0.9;
            let ragged = top + 3.4 * (roll(2) - 0.66) - if roll(3) < 0.12 { 1.8 } else { 0. };
            let top = (ragged / step).round() * step + 0.35 * roll(4);
            let from = if from > FOOT { from + 1.1 * roll(5) } else { from };
            if top > from + 0.4 {
                out.push(Column { cell: (i, j), at, from, top });
            }
        }
    }
    out
}

/// Black rock, paler where barnacles sit at the tide's height, dark and
/// green below it.
fn dye(y: f32, shade: f32) -> Color {
    let dry = rgb(206, 204, 210).lerp(rgb(255, 250, 240), shade);
    let tide = rgb(232, 232, 212);
    let wet = rgb(112, 128, 104);
    match y {
        y if y < 0.3 => wet,
        y if y < 1.1 => tide.lerp(wet, 0.55 - 0.4 * shade),
        y if y < 2. => dry.lerp(wet, 0.4),
        _ => dry,
    }
}

/// A drum between two heights: its six corners, a little out of true.
fn drum(m: &mut Mesh, col: &Column, [low, high]: [f32; 2], rng: &mut Rng, last: bool) -> EngineResult<()> {
    let r = WIDE * 0.5;
    // Now and then a drum has lost its edges, or half slid out.
    let slid = if rng.chance(0.12) { 0.17 } else { 0.06 };
    let shift = Vec2::new(rng.range([-slid, slid]), rng.range([-slid, slid]));
    let wide = if rng.chance(0.2) { rng.range([0.76, 0.9]) } else { rng.range([0.92, 1.02]) };
    let tilt = Vec2::new(rng.range([-0.12, 0.12]), rng.range([-0.12, 0.12]));
    let shade = rng.f32();
    let corner = |k: usize, up: bool| {
        // (Lattice cells stand on a corner: 30 degrees, 90, ...)
        let out = Vec2::from_angle((k as f32 + 0.5) * std::f32::consts::FRAC_PI_3) * r;
        let p = bent(col.at + out).lerp(bent(col.at), 1. - wide) + shift;
        // A broken top leans; the joints between lie flat.
        let lean = if up && last { tilt.dot(out) * 2.2 } else { 0. };
        Vec3::new(p.x, if up { high } else { low } + lean, p.y)
    };
    let mut face = |points: &[Vec3], shade: f32| -> EngineResult<()> {
        let ids = points
            .iter()
            .map(|p| {
                let id = m.add_point(*p)?;
                m.set_point_color(id, dye(p.y, shade))?;
                Ok(id)
            })
            .collect::<EngineResult<Vec<_>>>()?;
        m.add_face(&ids)
    };
    for k in 0..6 {
        let n = (k + 1) % 6;
        face(&[corner(k, false), corner(k, true), corner(n, true), corner(n, false)], shade * 0.7 + 0.05 * k as f32)?;
    }
    let ring = |up: bool| (0..6).map(|k| corner(if up { 5 - k } else { k }, up)).collect::<Vec<_>>();
    for (up, shade) in [(true, 0.5 + 0.5 * shade), (false, 0.)] {
        let ring = ring(up);
        face(&ring[..4], shade)?;
        face(&[ring[0], ring[3], ring[4], ring[5]], shade)?;
    }
    Ok(())
}

fn mesh(form: StackForm, length: [f32; 2]) -> EngineResult<Mesh> {
    let all = columns(form);
    let of: HashMap<_, _> = all.iter().map(|c| (c.cell, *c)).collect();
    let mut m = Mesh::new();
    for col in &all {
        // What its neighbours hide of it on every side is left out.
        let open = BESIDE
            .iter()
            .map(|(i, j)| match of.get(&(col.cell.0 + i, col.cell.1 + j)) {
                Some(n) if n.from <= col.from + 0.1 => n.top,
                _ => f32::MIN,
            })
            .fold(f32::MAX, f32::min);
        let from = col.from.max(open - 1.);
        let mut rng = Rng::new(hash3(0x57AF, col.cell.0 as i64, col.cell.1 as i64));
        let mut y = from;
        while y < col.top {
            let next = y + rng.range(length);
            // No thin wafer at the end.
            let next = if col.top - next < 0.35 { col.top } else { next };
            drum(&mut m, col, [y, next], &mut rng, next >= col.top)?;
            y = next;
        }
    }
    hewn::stone_of("basalt_columns", 3.6, &mut m)?;
    m.set_surface_material(SurfaceMaterial::STONE.with_seed(311.));
    m.set_growth(Growth { moss: 0.16, lichen: 0.42, stains: 0.6 })?;
    Ok(m)
}

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    for form in [StackForm::Arch, StackForm::Needle, StackForm::Broad] {
        let levels = LEVELS.map(|(until, length)| Ok(LodLevel::new(mesh(form, length)?, until)));
        let levels = levels.into_iter().collect::<EngineResult<Vec<_>>>()?;
        out.push((name(form).into(), false, vec![(levels, Footing::None)]));
    }
    Ok(())
}

/// What grows on a form: the kind, its place in the form's own metres.
fn greens(form: StackForm) -> Vec<(&'static str, Place)> {
    let all = columns(form);
    let of: HashMap<_, _> = all.iter().map(|c| (c.cell, c.top)).collect();
    let mut rng = Rng::new(0x6EE2 + form as u64);
    let mut out = vec![];
    let highest = all.iter().map(|c| c.top).fold(f32::MIN, f32::max);
    let mut palms = 0;
    for col in all.iter().filter(|c| c.top > 3.4) {
        let at = bent(col.at);
        let put = |size: f32, sunk: f32, yaw: f32| Place::new(at.x, col.top - sunk, at.y).with_yaw_deg(yaw).with_scale(size);
        let yaw = rng.range([-180., 180.]);
        // More grows on the crown and on broad ledges than on the steps.
        let level = BESIDE
            .iter()
            .filter(|(i, j)| of.get(&(col.cell.0 + i, col.cell.1 + j)).is_some_and(|t| (t - col.top).abs() < 1.6))
            .count();
        let much = 0.1 + 0.11 * level as f32;
        if level >= 3 && col.top > highest - 6. && palms < 4 && rng.chance(0.3) {
            palms += 1;
            out.push(("palm", put(rng.range([0.34, 0.56]), 0.3, yaw)));
        } else if rng.f32() < much {
            out.push(("shrub", put(rng.range([0.6, 1.25]), 0.12, yaw)));
        }
        if rng.f32() < much {
            out.push(("fern", put(rng.range([0.9, 1.6]), 0.05, rng.range([-180., 180.]))));
        }
        // Over the open rims hang ivy and moss.
        for (n, (i, j)) in BESIDE.iter().enumerate() {
            let falls = col.top - of.get(&(col.cell.0 + i, col.cell.1 + j)).copied().unwrap_or(f32::MIN);
            if falls < 2.4 || !rng.chance(0.1) {
                continue;
            }
            let away = Vec2::from_angle(n as f32 * std::f32::consts::FRAC_PI_3);
            let rim = at + away * WIDE * 0.42;
            let yaw = solvane_base::flat::yaw_of(away);
            for (kind, size) in [(IVY, rng.range([0.5, 1.])), (TURF, rng.range([0.45, 0.6]))] {
                out.push((kind, Place::new(rim.x, col.top, rim.y).with_yaw_deg(yaw).with_scale(size)));
            }
        }
    }
    out
}

/// Blocks broken off a form: some lie on its low ledges by the water (their
/// height is the ledge's), the rest in a heap on the sea floor round its foot
/// (height 0), small ones farther out. The gate of the arch stays open.
fn blocks(form: StackForm) -> Vec<Place> {
    let mut rng = Rng::new(0xB10C + form as u64);
    let mut out = vec![];
    for col in columns(form).iter().filter(|c| c.top < 4. && c.from <= FOOT) {
        if !rng.chance(0.3) {
            continue;
        }
        let from_gate = (col.at.x + 4.9).abs();
        if form == StackForm::Arch && from_gate < 5. {
            continue;
        }
        if rng.chance(0.5) && col.top > 0.5 {
            let size = rng.range([0.9, 1.9]);
            out.push(Place::new(col.at.x, col.top, col.at.y).with_yaw_deg(rng.range([-180., 180.])).with_scale(size));
            continue;
        }
        let out_by = rng.range([0.8, 5.]);
        let at = col.at + col.at.normalize_or(Vec2::X) * out_by;
        let size = rng.range([1.1, 3.4]) * (1. - 0.12 * out_by);
        out.push(Place::new(at.x, 0., at.y).with_yaw_deg(rng.range([-180., 180.])).with_scale(size));
    }
    out
}

/// A place of a form's own metres out in the world.
fn set_out(spec: &StackSpec, own: Place) -> Place {
    let size = spec.height_m / own_height(spec.form);
    let turn = Quat::from_rotation_y(spec.yaw_deg.to_radians());
    let at = Vec3::new(spec.at[0], 0., spec.at[1]) + turn * own.position * size;
    Place { position: at, yaw_degrees: own.yaw_degrees + spec.yaw_deg, scale: own.scale * size, ..own }
}

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) {
    let sea = Vec3::Y * c.map.frame.sea_level_m;
    for spec in c.map.lagoons().iter().flat_map(|l| &l.stacks) {
        if !tile.contains(spec.at[0], spec.at[1]) {
            continue;
        }
        let place = |own: Place| {
            let at = set_out(spec, own);
            Place { position: at.position + sea, ..at }
        };
        if let Some(model) = land.models.by_kind(name(spec.form), 0) {
            tile.place(model, place(Place::default()));
        }
        for (n, own) in blocks(spec.form).into_iter().enumerate() {
            let kind = fracture::foot_stone(n, Default::default());
            let at = place(own);
            let (x, z) = (at.position.x, at.position.z);
            if let Some(model) = land.models.fallen_at(c, kind, x, z, n as u64) {
                let size = land.models.fitted(model, &super::REEF, at.scale);
                let foot = if own.position.y > 0. { at.position.y } else { c.drawn_height(x, z) };
                let at = Place { position: Vec3::new(x, foot - 0.2 * size, z), scale: size, ..at };
                land.stand(tile, model, at);
            }
        }
        for (n, (kind, own)) in greens(spec.form).into_iter().enumerate() {
            if let Some(model) = land.models.by_kind(kind, n as u64) {
                tile.place(model, place(own));
            }
        }
        for col in columns(spec.form) {
            let at = bent(col.at);
            let foot = place(Place::new(at.x, col.from, at.y));
            tile.add_solid(Solid::post(foot.position, WIDE * 0.5 * foot.scale, (col.top - col.from) * foot.scale));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A boat can pass under the arch, the needle is the slimmest of them,
    /// and what grows on them stands on a column.
    #[test]
    fn the_gate_of_the_arch_is_open_and_green_grows_on_the_ledges() {
        for z in -3..=3 {
            let gate = rock_at(StackForm::Arch, Vec2::new(-4.9, z as f32));
            assert!(gate.is_none_or(|[from, _]| from > 5.), "{gate:?}");
        }
        for form in [StackForm::Arch, StackForm::Needle, StackForm::Broad] {
            let all = columns(form);
            let top = all.iter().map(|c| c.top).fold(f32::MIN, f32::max);
            assert!((top - own_height(form)).abs() < 2.5, "{form:?} ends at {top}");
            let green = greens(form);
            assert!(blocks(form).len() > 6, "{form:?} has {} blocks at its foot", blocks(form).len());
            assert!(green.len() > 25, "{form:?} is bare: {}", green.len());
            for (kind, at) in green {
                let on = all.iter().any(|c| bent(c.at).distance(at.position.xz()) < WIDE && (c.top - at.position.y).abs() < 0.4);
                assert!(on, "{kind} hangs in the air at {}", at.position);
            }
        }
    }

    #[test]
    #[ignore = "slow: builds the stacks' meshes"]
    fn every_column_looks_out() {
        for form in [StackForm::Arch, StackForm::Needle, StackForm::Broad] {
            for (until, length) in LEVELS {
                let mesh = mesh(form, length).unwrap();
                println!("{form:?} to {until} m: {} faces", mesh.face_count());
                assert!(mesh.face_count() < 16_000);
                let wrong = engine::inside_out::find(&mesh.build());
                assert!(wrong.is_empty(), "{form:?}: {} pieces inside out", wrong.len());
            }
        }
    }
}
