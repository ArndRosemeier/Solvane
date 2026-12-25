//! The Good Aunt's serving hatch. Keep the log in front of the shutters.
//! The stove and the shelf stand on the deck behind the serving board.
use super::*;
use crate::title::{lathe, torus, Facing};

pub(super) const BOOK: Vec3 = Vec3::new(0.9, 1.17, 0.936);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(super) fn build(art: &mut Art, at: Place, pages: &[String; 2]) -> EngineResult<()> {
    logbook(art, at, pages)?;
    shutters(art, at)?;
    art.animate(kitchen()?, at, Motion::Galley(Detail::Serving));
    art.animate(spoon()?, at, Motion::Galley(Detail::Spoon));
    art.animate(receipt()?, at, Motion::Galley(Detail::Wages));
    Ok(())
}

fn logbook(art: &mut Art, at: Place, pages: &[String; 2]) -> EngineResult<()> {
    let mut m = Mesh::new();
    let pitch = -37_f32;
    let frame = Mat4::from_translation(BOOK) * Mat4::from_rotation_x(pitch.to_radians());
    let paper = rgb(253, 229, 174);
    let leather = rgb(97, 40, 26);
    for (i, text) in pages.iter().enumerate() {
        let side = 2. * i as f32 - 1.;
        let x = 0.165 * side;
        // A folding rest, hide covers and the gilded edges of the leaves.
        beam(
            &mut m,
            v(x + BOOK.x, 1.036, 0.842),
            v(x + BOOK.x, 1.188, 0.862),
            0.032,
            leather,
        )?;
        for (z, w, h, d, c) in [
            (-0.042, 0.33, 0.274, 0.021, leather),
            (-0.022, 0.312, 0.25, 0.024, rgb(203, 149, 79)),
            (-0.006, 0.314, 0.247, 0.009, paper),
        ] {
            add_box(
                &mut m,
                &(frame * Mat4::from_translation(v(x, -h * 0.5, z))),
                v(w, h, d),
                c,
            )?;
        }
        let page = Inscription::new(SignFont::Calligraphy, 0.301, 0.235)
            .paragraph()
            .painted(text, rgb(55, 24, 12), paper)?;
        let position = (at.to_matrix() * frame).transform_point3(v(x, 0., 0.004));
        art.levels(
            vec![(page, 9.)],
            Place { position, ..at }.with_pitch_deg(pitch),
        );
    }
    // A ribbon runs down the gutter and over the counter's front edge.
    let red = rgb(167, 34, 24);
    let lip = v(BOOK.x, 1.045, 1.02);
    beam(
        &mut m,
        frame.transform_point3(v(0., 0.12, -0.009)),
        lip,
        0.016,
        red,
    )?;
    beam(&mut m, lip, v(0.87, 0.87, 1.024), 0.018, red)?;
    drum(&mut m, v(0.87, 0.871, 1.024), Vec3::Z, 0.02, 0.025, brass())?;
    // Ink and the short brass nib always stay with the book.
    for (y, r, h, c) in [
        (1.072, 0.05, 0.084, rgb(37, 53, 70)),
        (1.12, 0.034, 0.021, brass()),
    ] {
        drum(&mut m, v(1.32, y, 0.893), Vec3::Y, r, h, c)?;
    }
    beam(
        &mut m,
        v(1.32, 1.12, 0.893),
        v(1.38, 1.31, 0.95),
        0.016,
        copper(),
    )?;
    art.add(m, at);
    Ok(())
}

fn shutters(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut wood = Mesh::new();
    let mut lock = Mesh::new();
    let dyes = [
        rgb(222, 183, 144),
        rgb(137, 181, 173),
        rgb(187, 157, 129),
        rgb(88, 158, 155),
        rgb(214, 192, 161),
        rgb(175, 153, 132),
    ];
    for side in [-1., 1.] {
        block(
            &mut wood,
            v(0.70 * side, 1.03, 0.718),
            v(1.391, 1.27, 0.05),
            rgb(73, 57, 51),
        )?;
        for i in 0..7 {
            let x = (0.1 + 0.2 * i as f32) * side;
            let dye = dyes[(i * 5 + usize::from(side > 0.)) % dyes.len()];
            block(
                &mut wood,
                v(x, 1.03, 0.758),
                v(0.192, 1.27, 0.057 + 0.004 * (i % 3) as f32),
                dye,
            )?;
        }
        for y in [1.357, 2.035] {
            block(
                &mut lock,
                v(0.981 * side, y, 0.799),
                v(0.866, 0.078, 0.034),
                iron(),
            )?;
            drum(
                &mut lock,
                v(1.41 * side, y + 0.04, 0.772),
                Vec3::Y,
                0.049,
                0.17,
                copper(),
            )?;
            for x in [0.59, 0.82, 1.06, 1.28] {
                drum(
                    &mut lock,
                    v(x * side, y + 0.039, 0.82),
                    Vec3::Z,
                    0.016,
                    0.019,
                    brass(),
                )?;
            }
        }
        block(
            &mut lock,
            v(0.169 * side, 1.59, 0.803),
            v(0.322, 0.12, 0.042),
            iron(),
        )?;
        block(
            &mut lock,
            v(0.103 * side, 1.577, 0.84),
            v(0.038, 0.146, 0.069),
            brass(),
        )?;
        drum(
            &mut lock,
            v(0.28 * side, 1.65, 0.83),
            Vec3::Z,
            0.021,
            0.024,
            copper(),
        )?;
        drum(
            &mut lock,
            v(0.049 * side, 1.58, 0.884),
            Vec3::Y,
            0.014,
            0.146,
            iron(),
        )?;
    }
    wood.set_surface_material(SurfaceMaterial {
        roughness: 1.,
        ..SurfaceMaterial::DEFAULT
    });
    texture_layer(MedievalLayer::Oak).apply_triplanar(&mut wood)?;
    art.animate(wood, at, Motion::Galley(Detail::Auction));
    drum(
        &mut lock,
        v(0., 1.65, 0.851),
        Vec3::X,
        0.027,
        0.498,
        copper(),
    )?;
    drum(&mut lock, v(0., 1.645, 0.88), Vec3::X, 0.016, 0.114, iron())?;
    block(
        &mut lock,
        v(0., 1.395, 0.883),
        v(0.175, 0.142, 0.076),
        brass(),
    )?;
    drum(
        &mut lock,
        v(0., 1.476, 0.923),
        Vec3::Z,
        0.021,
        0.012,
        iron(),
    )?;
    block(
        &mut lock,
        v(0., 1.424, 0.925),
        v(0.021, 0.05, 0.009),
        iron(),
    )?;
    metal(&mut lock);
    // The seal closes the bolt. The sale writ hangs from the crab sign.
    let mut wax = Mesh::new();
    drum(
        &mut wax,
        v(-0.2, 1.65, 0.878),
        Vec3::Z,
        0.049,
        0.03,
        rgb(182, 29, 17),
    )?;
    drum(
        &mut wax,
        v(-0.2, 1.65, 0.895),
        Vec3::Z,
        0.03,
        0.01,
        rgb(122, 21, 14),
    )?;
    lock.append_translated(&wax, Vec3::ZERO)?;
    art.animate(lock, at, Motion::Galley(Detail::Auction));
    Ok(())
}

fn turn(
    m: &mut Mesh,
    p: Vec3,
    profile: &[(f32, f32)],
    c: Color,
    facing: Facing,
) -> EngineResult<()> {
    m.append_translated(&lathe(profile, 16, c, facing, &|_, _| true)?, p)
}

fn kitchen() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    stove(&mut m)?;
    dishes(&mut m)?;
    necklace(&mut m)?;
    // The auctioneer counted two pots and six hooks. The smaller pot
    // hangs by its bail from the rail on the back of the cabin.
    block(
        &mut m,
        v(-0.83, 2.127, -0.595),
        v(1.16, 0.076, 0.11),
        iron(),
    )?;
    for i in 0..6 {
        let x = -1.33 + i as f32 * 0.2;
        beam(
            &mut m,
            v(x, 2.162, -0.562),
            v(x, 2.076, -0.474),
            0.025,
            brass(),
        )?;
        beam(
            &mut m,
            v(x, 2.076, -0.474),
            v(x, 2.119, -0.456),
            0.022,
            copper(),
        )?;
    }
    let pot = v(-1.13, 1.732, -0.478);
    for side in [-1., 1.] {
        let ear = pot + v(side * 0.13, 0.127, 0.);
        drum(&mut m, ear, Vec3::X, 0.022, 0.036, brass())?;
        beam(&mut m, ear, pot + Vec3::Y * 0.362, 0.016, iron())?;
    }
    turn(
        &mut m,
        pot,
        &[(0.074, 0.), (0.13, 0.048), (0.128, 0.16)],
        copper(),
        Facing::Out,
    )?;
    drum(&mut m, pot, Vec3::Y, 0.08, 0.023, iron())?;
    drum(&mut m, pot + Vec3::Y * 0.159, Vec3::Y, 0.138, 0.02, brass())?;
    Ok(m)
}

fn stove(m: &mut Mesh) -> EngineResult<()> {
    let p = v(-0.627, 1.228, 0.31);
    // Hearth on the deck. Four trivets leave the glow visible below the pot.
    let mut hot = Mesh::new();
    drum(m, p - Vec3::Y * 0.215, Vec3::Y, 0.28, 0.166, iron())?;
    drum(m, p - Vec3::Y * 0.127, Vec3::Y, 0.303, 0.026, copper())?;
    drum(
        &mut hot,
        p - Vec3::Y * 0.082,
        Vec3::Y,
        0.246,
        0.06,
        rgb(253, 88, 14),
    )?;
    for i in 0..11 {
        let (s, c) = (TAU * i as f32 / 11.).sin_cos();
        block(
            &mut hot,
            p + v(s * 0.197, -0.076, c * 0.197),
            v(0.074, 0.057, 0.065),
            rgb(255, 176, 49),
        )?;
    }
    for side in [-1., 1.] {
        for z in [-0.188, 0.188] {
            block(
                m,
                p + v(side * 0.188, -0.133, z),
                v(0.06, 0.161, 0.06),
                iron(),
            )?;
        }
        let lug = |dx, y| p + v(dx * side, y, 0.);
        drum(m, lug(0.293, 0.222), Vec3::X, 0.058, 0.05, brass())?;
        for y in [0.2, 0.245] {
            beam(m, lug(0.31, y), lug(0.424, y + 0.026), 0.018, brass())?;
        }
        drum(m, lug(0.424, 0.247), Vec3::Y, 0.018, 0.079, iron())?;
    }
    turn(
        m,
        p,
        &[
            (0.242, 0.),
            (0.278, 0.024),
            (0.302, 0.101),
            (0.29, 0.267),
            (0.301, 0.328),
        ],
        rgb(198, 95, 47),
        Facing::Out,
    )?;
    drum(m, p + Vec3::Y * 0.014, Vec3::Y, 0.272, 0.034, iron())?;
    m.append_translated(&torus(0.295, 0.018, 20, 6, brass())?, p + Vec3::Y * 0.325)?;
    turn(m, p, &[(0.289, 0.25), (0.286, 0.327)], copper(), Facing::In)?;
    for i in 0..9 {
        let (s, c) = (TAU * i as f32 / 9.).sin_cos();
        drum(
            m,
            p + v(0.29 * s, 0.266, 0.29 * c),
            v(s, 0., c),
            0.012,
            0.017,
            brass(),
        )?;
    }
    drum(
        m,
        p + Vec3::Y * 0.276,
        Vec3::Y,
        0.288,
        0.019,
        rgb(187, 79, 20),
    )?;
    beam(
        m,
        p + v(0.157, 0.262, 0.),
        p + v(0.31, 0.565, 0.),
        0.029,
        brass(),
    )?;
    metal(m);
    hot.set_surface_material(SurfaceMaterial {
        emission: 1.15,
        ..SurfaceMaterial::DEFAULT
    });
    m.append_translated(&hot, Vec3::ZERO)
}

fn dishes(m: &mut Mesh) -> EngineResult<()> {
    let mut ware = Mesh::new();
    let blue = rgb(33, 69, 125);
    let cream = rgb(245, 239, 214);
    // An enamel stack for the crew and one filled bowl set aside.
    for (x, y) in [
        (-0.157, 1.03),
        (0.206, 1.03),
        (0.206, 1.078),
        (0.206, 1.126),
    ] {
        let p = v(x, y, 0.814);
        turn(
            &mut ware,
            p,
            &[(0.07, 0.), (0.073, 0.021), (0.117, 0.05), (0.146, 0.124)],
            cream,
            Facing::Out,
        )?;
        turn(
            &mut ware,
            p,
            &[(0.067, 0.015), (0.105, 0.052), (0.135, 0.122)],
            cream,
            Facing::In,
        )?;
        drum(&mut ware, p + Vec3::Y * 0.008, Vec3::Y, 0.072, 0.016, cream)?;
        ware.append_translated(&torus(0.142, 0.009, 16, 5, blue)?, p + Vec3::Y * 0.122)?;
        if x < 0. {
            drum(
                &mut ware,
                p + Vec3::Y * 0.098,
                Vec3::Y,
                0.13,
                0.009,
                rgb(208, 115, 43),
            )?;
        }
    }
    // A small gallery of dark glass. The shelf stands on the deck.
    for x in [0.18, 1.17] {
        block(m, v(x, 0.93, 0.29), v(0.088, 0.176, 0.34), iron())?;
    }
    block(
        m,
        v(0.675, 1.096, 0.29),
        v(1.235, 0.064, 0.39),
        rgb(153, 101, 62),
    )?;
    for (x, z, h, dye) in [
        (0.25, 0.32, 0.38, rgb(92, 111, 34)),
        (0.46, 0.212, 0.26, rgb(48, 103, 71)),
        (1.135, 0.29, 0.46, rgb(44, 98, 63)),
    ] {
        let p = v(x, 1.16, z);
        turn(
            &mut ware,
            p,
            &[
                (0.079, 0.),
                (0.086, 0.023),
                (0.082, h * 0.63),
                (0.067, h * 0.72),
                (0.034, h * 0.79),
                (0.032, h),
            ],
            dye,
            Facing::Out,
        )?;
        drum(&mut ware, p + Vec3::Y * h, Vec3::Y, 0.041, 0.025, dye)?;
        drum(
            m,
            p + Vec3::Y * (h + 0.015),
            Vec3::Y,
            0.024,
            0.045,
            rgb(183, 125, 70),
        )?;
        drum(
            &mut ware,
            p + Vec3::Y * h * 0.36,
            Vec3::Y,
            0.087,
            h * 0.18,
            cream,
        )?;
    }
    ware.set_surface_material(SurfaceMaterial {
        roughness: 0.22,
        ..SurfaceMaterial::DEFAULT
    });
    m.append_translated(&ware, Vec3::ZERO)?;
    // A striped cloth drapes over the edge below the stack.
    let mut cloth = Mesh::new();
    block(
        &mut cloth,
        v(0.2, 1.033, 0.862),
        v(0.296, 0.008, 0.3),
        cream,
    )?;
    block(
        &mut cloth,
        v(0.2, 0.782, 1.007),
        v(0.296, 0.251, 0.012),
        cream,
    )?;
    for y in [0.812, 0.848] {
        block(
            &mut cloth,
            v(0.2, y, 1.014),
            v(0.297, 0.016, 0.004),
            rgb(185, 65, 41),
        )?;
    }
    m.append_translated(&cloth, Vec3::ZERO)
}

// An open mussel half, narrow at the hinge. The cook's spoon uses the
// same shallow cup with a light rolled lip and a deeper beaten back.
fn cup(m: &mut Mesh, p: Vec3, size: f32, inside: Color, rim: Color) -> EngineResult<()> {
    let point = |m: &mut Mesh, d: Vec3, c| -> EngineResult<_> {
        let id = m.add_point(p + d * size)?;
        m.set_point_color(id, c)?;
        Ok(id)
    };
    let centre = point(m, -Vec3::Z * 0.26, inside)?;
    let back = point(m, -Vec3::Z * 0.36, iron())?;
    let mut ring = Vec::new();
    for i in 0..14 {
        let (s, c) = (TAU * i as f32 / 14.).sin_cos();
        let edge = v(0.61 * c * (1. - s * 0.21), s, 0.);
        ring.push([
            point(m, edge * 0.87 - Vec3::Z * 0.033, inside.lerp(rim, 0.36))?,
            point(m, edge, rim)?,
        ]);
    }
    for i in 0..ring.len() {
        let [a, b] = ring[i];
        let [c, d] = ring[(i + 1) % ring.len()];
        m.add_triangle(centre, a, c)?;
        m.add_quad(a, b, d, c)?;
        m.add_triangle(back, d, b)?;
    }
    Ok(())
}

fn necklace(m: &mut Mesh) -> EngineResult<()> {
    let cord = |i| {
        let t = i as f32 / 10.;
        v(0.412 + t * 0.926, 2.334 - 0.64 * t * (1. - t), 0.768)
    };
    for i in 0..10 {
        let p = cord(i);
        beam(m, p, cord(i + 1), 0.015, rgb(185, 137, 78))?;
        if i == 0 {
            continue;
        }
        let r = [0.076, 0.083, 0.071][i % 3];
        let shade = [rgb(47, 64, 87), rgb(35, 47, 83), rgb(68, 79, 107)][i % 3];
        beam(m, p, p - Vec3::Y * 0.045, 0.01, brass())?;
        cup(m, p - v(0., r + 0.037, 0.), r, shade, rgb(182, 190, 191))?;
    }
    for i in [0, 10] {
        drum(m, cord(i), Vec3::Z, 0.022, 0.044, brass())?;
    }
    Ok(())
}

fn spoon() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let gold = rgb(253, 202, 91);
    // The two broad rivets go through the handle and the oak crossbar.
    block(&mut m, v(0., 1.93, 0.782), v(0.086, 0.478, 0.046), brass())?;
    for y in [2.33, 2.385] {
        drum(&mut m, v(0., y, 0.783), Vec3::Z, 0.021, 0.075, iron())?;
    }
    for s in [-1., 1.] {
        beam(
            &mut m,
            v(0.014 * s, 1.94, 0.809),
            v(0.014 * s, 2.292, 0.809),
            0.009,
            gold,
        )?;
    }
    // Nine pairs of punch marks run down the handle.
    for i in 0..9 {
        for s in [-1., 1.] {
            block(
                &mut m,
                v(s * 0.03, 1.975 + 0.036 * i as f32, 0.806),
                v(0.012, 0.017, 0.004),
                iron(),
            )?;
        }
    }
    cup(&mut m, v(0., 1.795, 0.804), 0.20, copper(), gold)?;
    metal(&mut m);
    Ok(m)
}

fn receipt() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    block(
        &mut m,
        v(0., 1.884, 0.779),
        v(0.334, 0.514, 0.028),
        copper(),
    )?;
    block(&mut m, v(0., 1.898, 0.797), v(0.306, 0.48, 0.012), brass())?;
    drum(&mut m, v(0., 2.34, 0.79), Vec3::Z, 0.029, 0.078, iron())?;
    // Two columns of nine countersigns, then the crooked nineteenth stamp.
    for side in [-1., 1.] {
        for row in 0..9 {
            let y = 2.283 - 0.031 * row as f32;
            block(
                &mut m,
                v(side * 0.068, y, 0.805),
                v(0.065, 0.009, 0.006),
                copper(),
            )?;
            block(
                &mut m,
                v(side * 0.119, y, 0.805),
                v(0.015, 0.015, 0.005),
                iron(),
            )?;
        }
    }
    beam(
        &mut m,
        v(-0.113, 1.959, 0.806),
        v(0.018, 1.947, 0.806),
        0.016,
        iron(),
    )?;
    drum(
        &mut m,
        v(0.086, 1.96, 0.81),
        Vec3::Z,
        0.043,
        0.021,
        rgb(168, 42, 18),
    )?;
    metal(&mut m);
    Ok(m)
}

#[test]
fn the_meal_stays_inside_the_hull_and_both_keepsakes_clear_the_counter() -> EngineResult<()> {
    let food = kitchen()?;
    let (low, high) = food.bounds().unwrap();
    assert!(low.x > -1.44 && high.x < 1.44 && low.z >= -0.66 && high.z <= 1.03);
    assert!(low.y > 0.76 && high.y < 2.4);
    let count = food.prepare().triangle_count();
    assert!(count < 6000, "{count} triangles in the open kitchen");
    for token in [spoon()?, receipt()?] {
        let (low, high) = token.bounds().unwrap();
        assert!(low.y > 1.56 && high.y >= 2.36 && high.y <= 2.42);
        assert!(low.x >= -0.19 && high.x <= 0.19 && high.z <= 0.86);
    }
    Ok(())
}
