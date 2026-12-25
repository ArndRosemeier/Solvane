//! What the scenes share: how they are asked, and the land under them.
use engine::prelude::*;
use solvane_areas::continent::Continent;

pub fn setting(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

pub fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

pub fn number<T: std::str::FromStr<Err: std::fmt::Display>>(name: &str, or: T) -> EngineResult<T> {
    setting(name).map_or(Ok(or), |v| v.parse().map_err(bad))
}

pub fn point(raw: &str) -> EngineResult<Vec3> {
    let n: Vec<f32> = raw
        .split(',')
        .map(|n| n.trim().parse().map_err(bad))
        .collect::<EngineResult<_>>()?;
    match n[..] {
        [x, y, z] => Ok(Vec3::new(x, y, z)),
        _ => Err(bad(format!("{raw:?}: use x,y,z"))),
    }
}

/// `eye>target;...` of a setting, each point through `over` into the world.
pub fn views(name: &str, or: &str, over: impl Fn(Vec3) -> Vec3) -> EngineResult<Vec<(Vec3, Vec3)>> {
    (setting(name).unwrap_or_else(|| or.into()).split(';'))
        .map(|v| {
            let (eye, to) = v
                .split_once('>')
                .ok_or_else(|| bad(format!("{v:?}: use eye>target")))?;
            Ok((over(point(eye)?), over(point(to)?)))
        })
        .collect()
}

/// The land within `half` metres of `mid` as one mesh, coloured by `shade`
/// (x, y, z).
pub fn ground(
    c: &Continent,
    mid: [f32; 2],
    half: f32,
    step: f32,
    shade: impl Fn(Vec3) -> Color,
) -> EngineResult<Mesh> {
    let n = (half * 2.0 / step) as usize;
    let mut m = Mesh::new();
    let mut ids = Vec::with_capacity((n + 1) * (n + 1));
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (
                mid[0] - half + i as f32 * step,
                mid[1] - half + j as f32 * step,
            );
            let p = Vec3::new(x, c.drawn_height(x, z), z);
            let id = m.add_point(p)?;
            m.set_point_color(id, shade(p))?;
            ids.push(id);
        }
    }
    for j in 0..n {
        for i in 0..n {
            let k = j * (n + 1) + i;
            m.add_quad(ids[k], ids[k + n + 1], ids[k + n + 2], ids[k + 1])?;
        }
    }
    TextureLayer::load(solvane_game::land::textures_dir().join("beach_sand"), 2.6)?
        .apply_triplanar(&mut m)?;
    Ok(m)
}
