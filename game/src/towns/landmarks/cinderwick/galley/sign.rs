//! The Good Aunt's ladle hangs clear of the sail on two chains.
//! Only the writ and its cord come away after the auction.
use super::*;
use crate::towns::architecture::{rib, sheet};

const RIM: Vec3 = Vec3::new(2.30, 2.19, 0.68);
const ARM: f32 = 2.96;

pub(super) fn build(art: &mut Art, at: Place) -> EngineResult<()> {
    art.add(hanging_sign()?, at);
    art.animate(writ()?, at, Motion::Galley(Detail::Auction));
    Ok(())
}

fn hanging_sign() -> EngineResult<Mesh> {
    let mut sign = Mesh::new();
    bracket(&mut sign)?;
    ladle(&mut sign)?;
    crab(&mut sign)?;
    metal(&mut sign);
    Ok(sign)
}

fn bracket(m: &mut Mesh) -> EngineResult<()> {
    let p = |x, y| Vec3::new(x, y, RIM.z);
    drum(m, p(2.11, ARM), Vec3::X, 0.033, 1.16, iron())?;
    beam(m, p(1.53, 2.58), p(1.91, ARM), 0.041, copper())?;
    for x in [1.65, 1.91, 2.68] {
        drum(m, p(x, ARM), Vec3::X, 0.046, 0.034, brass())?;
    }
    rib(
        m,
        [
            (p(2.65, ARM), 0.033),
            (p(2.73, ARM), 0.037),
            (p(2.78, 2.92), 0.034),
            (p(2.77, 2.86), 0.028),
            (p(2.72, 2.84), 0.023),
            (p(2.69, 2.88), 0.018),
        ],
        copper(),
    )?;

    for x in [RIM.x - 0.305, RIM.x + 0.305] {
        drum(m, p(x, ARM), Vec3::X, 0.045, 0.036, brass())?;
        drum(m, p(x, RIM.y), Vec3::Z, 0.031, 0.074, copper())?;
        // The narrow edges of the alternate links show through the open faces.
        for i in 0..8 {
            let at = p(x, ARM - 0.057 - i as f32 * (ARM - RIM.y - 0.114) / 7.);
            let across = if i % 2 == 0 { Vec3::X } else { Vec3::Z };
            let link: [_; 9] = std::array::from_fn(|j| {
                let (s, c) = (TAU * j as f32 / 8.).sin_cos();
                (at + Vec3::Y * (0.057 * c) + across * (0.03 * s), 0.01)
            });
            rib(m, link, iron())?;
        }
    }
    Ok(())
}

// Both shells are beaten over an oval form, tipped towards the visitor.
// Follow the brass all the way around the rolled lip and back to the inside.
fn shell(m: &mut Mesh, profile: &[(f32, f32, Color)]) -> EngineResult<()> {
    const N: usize = 20;
    let mut prev = Vec::new();
    for &(r, y, shade) in profile {
        let mut row = Vec::with_capacity(N);
        let count = if r == 0. { 1 } else { N };
        for i in 0..count {
            let (s, c) = (TAU * i as f32 / N as f32).sin_cos();
            let z = 0.68 * r * c;
            let id = m.add_point(RIM + Vec3::new(r * s, y - z * 0.16, z))?;
            m.set_point_color(id, shade.lerp(copper(), 0.08 * (s * 9.).sin().abs()))?;
            row.push(id);
        }
        if !prev.is_empty() {
            for i in 0..N {
                let j = (i + 1) % N;
                if prev.len() == 1 {
                    m.add_triangle(prev[0], row[j], row[i])?;
                } else if row.len() == 1 {
                    m.add_triangle(prev[i], prev[j], row[0])?;
                } else {
                    m.add_quad(prev[i], prev[j], row[j], row[i])?;
                }
            }
        }
        prev = row;
    }
    Ok(())
}

fn ladle(m: &mut Mesh) -> EngineResult<()> {
    let gold = rgb(255, 202, 91);
    shell(
        m,
        &[
            (0., -0.194, copper()),
            (0.12, -0.18, brass()),
            (0.21, -0.145, brass()),
            (0.279, -0.09, brass()),
            (0.302, -0.037, brass()),
            (0.305, -0.021, patina()),
            (0.32, -0.014, brass()),
            (0.323, 0.002, gold),
            (0.305, 0.012, gold),
            (0.288, -0.012, copper()),
            (0.245, -0.098, copper()),
            (0., -0.162, iron()),
        ],
    )?;
    let p = |x, y| RIM + Vec3::new(x, y, 0.);
    rib(
        m,
        [
            (p(0.253, -0.108), 0.036),
            (p(0.316, -0.024), 0.044),
            (p(0.36, 0.084), 0.032),
            (p(0.407, 0.279), 0.029),
            (p(0.448, 0.368), 0.039),
            (p(0.503, 0.407), 0.044),
            (p(0.552, 0.39), 0.034),
            (p(0.562, 0.345), 0.028),
            (p(0.536, 0.324), 0.02),
            (p(0.51, 0.341), 0.016),
        ],
        brass(),
    )
}

fn crab(m: &mut Mesh) -> EngineResult<()> {
    let red = rgb(206, 61, 19);
    let orange = rgb(250, 105, 31);
    shell(
        m,
        &[
            (0., -0.04, copper()),
            (0.139, 0.013, red),
            (0.164, 0.066, orange),
            (0.136, 0.122, red),
            (0.075, 0.15, orange),
            (0., 0.156, orange),
        ],
    )?;
    for side in [-1., 1.] {
        let p = |x: f32, y, z| RIM + Vec3::new(side * x, y, z);
        // Four bent legs fan out over the lip on either side.
        for i in 0..4 {
            let a = 0.36 + i as f32 * 0.31;
            let leg = |r: f32, y| p(a.sin() * r, y, a.cos() * r * 0.68);
            rib(
                m,
                [
                    (leg(0.115, 0.047), 0.022),
                    (leg(0.203, 0.074), 0.019),
                    (leg(0.28, 0.058), 0.015),
                    (leg(0.324, -0.047), 0.006),
                ],
                orange,
            )?;
        }
        rib(
            m,
            [
                (p(0.055, 0.106, 0.036), 0.018),
                (p(0.069, 0.17, 0.059), 0.014),
            ],
            red,
        )?;
        drum(m, p(0.069, 0.173, 0.06), Vec3::Z, 0.024, 0.035, brass())?;
        drum(
            m,
            p(0.069, 0.173, 0.081),
            Vec3::Z,
            0.016,
            0.012,
            rgb(41, 28, 21),
        )?;
        // A broad wrist splits into two tapered jaws with daylight between.
        rib(
            m,
            [
                (p(0.105, 0.071, 0.), 0.029),
                (p(0.203, 0.114, -0.026), 0.024),
                (p(0.235, 0.159, -0.019), 0.031),
                (p(0.225, 0.229, 0.), 0.026),
            ],
            red,
        )?;
        rib(
            m,
            [
                (p(0.228, 0.203, 0.), 0.032),
                (p(0.202, 0.261, 0.012), 0.054),
                (p(0.152, 0.299, 0.025), 0.039),
                (p(0.098, 0.312, 0.031), 0.021),
                (p(0.048, 0.295, 0.034), 0.005),
            ],
            orange,
        )?;
        rib(
            m,
            [
                (p(0.2, 0.246, 0.02), 0.032),
                (p(0.145, 0.236, 0.039), 0.02),
                (p(0.069, 0.253, 0.047), 0.005),
            ],
            red,
        )?;
    }
    Ok(())
}

fn writ() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let eye = Vec3::new(2.035, 1.879, 0.928);
    let p = |x: f32, y: f32, z| eye + Vec3::new(x - 0.17 * y, y + 0.17 * x, z);
    let knot = RIM + Vec3::new(-0.2, -0.03, 0.17);
    for side in [-1., 1.] {
        beam(
            &mut m,
            knot,
            p(0., 0., 0.018 * side),
            0.013,
            rgb(125, 70, 32),
        )?;
    }
    let paper = rgb(242, 206, 149);
    sheet(
        &mut m,
        [
            p(-0.1, 0.052, 0.),
            p(0.1, 0.052, 0.),
            p(0.1, -0.256, 0.),
            p(-0.1, -0.26, 0.),
        ],
        paper,
    )?;
    drum(&mut m, eye, Vec3::Z, 0.026, 0.009, brass())?;
    drum(&mut m, eye, Vec3::Z, 0.012, 0.012, iron())?;
    for (i, w) in [0.074, 0.058, 0.069].into_iter().enumerate() {
        let y = -0.044 - i as f32 * 0.019;
        beam(&mut m, p(-0.071, y, 0.002), p(w, y, 0.002), 0.006, copper())?;
    }
    let wax = rgb(177, 32, 19);
    for side in [-1., 1.] {
        sheet(
            &mut m,
            [
                p(0., -0.153, 0.005),
                p(0.024 * side, -0.153, 0.005),
                p(0.051 * side, -0.24, 0.007),
                p(0.022 * side, -0.231, 0.007),
            ],
            wax,
        )?;
    }
    drum(&mut m, p(0., -0.145, 0.011), Vec3::Z, 0.049, 0.025, wax)?;
    drum(
        &mut m,
        p(0., -0.145, 0.025),
        Vec3::Z,
        0.035,
        0.008,
        rgb(122, 21, 14),
    )?;
    drum(&mut m, p(0., -0.145, 0.03), Vec3::Z, 0.022, 0.008, wax)?;
    Ok(m)
}

#[test]
fn only_the_auction_tag_hangs_below_headroom() -> EngineResult<()> {
    let sign = hanging_sign()?;
    let tag = writ()?;
    let (low, high) = sign.bounds().unwrap();
    assert!(low.y >= 1.95 && high.x <= 2.90 && high.z <= 1.);
    let (low, high) = tag.bounds().unwrap();
    assert!(low.y < 1.95 && high.x <= 2.2 && high.z <= 1.);
    assert!(sign.prepare().triangle_count() + tag.prepare().triangle_count() < 3500);
    Ok(())
}
