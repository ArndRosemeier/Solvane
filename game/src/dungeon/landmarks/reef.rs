//! A reef that grew where star-ash settled out of the tide: staghorn, fans,
//! tables, sponges and brain corals round the edge of a flooded cave and up
//! its walls, some of them with light in their tips.
use super::forms::dimmed;
use super::room::Room;
use super::*;
use solvane_areas::dungeon::Warren;
use solvane_areas::noise::Rng;

/// Colours of living coral, the last ones where the ash lies thickest.
fn tint(rng: &mut Rng) -> Color {
    let tones = [
        rgb(190, 118, 92),
        rgb(206, 158, 158),
        rgb(196, 170, 116),
        rgb(142, 86, 104),
        rgb(134, 122, 172),
        rgb(120, 150, 148),
    ];
    let c = tones[(rng.f32() * tones.len() as f32) as usize % tones.len()];
    dimmed(c, rng.range([0.72, 1.05]))
}

pub(super) fn build(
    w: &Warren,
    s: &Setting,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<()> {
    const BEDS: usize = 90;
    const WALLS: usize = 44;
    let room = Room::of(w, &s.chamber)?;
    let mut m = Casting::default();
    let mut rng = Rng::new(0x7EEF);
    for _ in 0..BEDS {
        let p = Vec3::new(rng.range([-1., 1.]), 0., rng.range([-1., 1.])) * room.size;
        let p = p.with_y(0.);
        // Off the way through: only where a wall is near.
        if !(0.5..2.9).contains(&room.air(p + Y * 0.7)) || room.on_a_way(p, 2.4) {
            continue;
        }
        m.colony(p - Y * 0.1, Y, rng.range([0.7, 1.7]), &mut rng)?;
    }
    for _ in 0..WALLS {
        let a = rng.range([0., TAU]);
        let up = rng.range([-0.25, 0.75]);
        let dir = (X * a.sin() + Z * a.cos() + Y * up).normalize();
        let eye = Y * room.size.y * 0.3;
        if let Some(hit) = room.wall(eye, dir, room.size.x * 1.6) {
            let grow = (Y * 0.7 - dir).normalize();
            m.colony(hit + dir * 0.12, grow, rng.range([0.5, 1.1]), &mut rng)?;
        }
    }
    finish::coral()?.apply_triplanar(&mut m.enamel)?;
    m.publish(vec![room.place()], batches, lamps, solids)
}

impl Casting {
    /// One colony growing from `foot` along `up`, about `size` metres high.
    fn colony(&mut self, foot: Vec3, up: Vec3, size: f32, rng: &mut Rng) -> EngineResult<()> {
        let c = tint(rng);
        let kind = rng.f32();
        // Only what grows upright on the floor can be a table or a boulder.
        if up.y < 0.95 || kind < 0.34 {
            let lit = rng.f32() < 0.3;
            let fan = kind > 0.7;
            self.staghorn(foot, up, size, fan, lit, c, rng)?;
            if lit {
                self.lamps
                    .push((foot + up * size * 1.2, rgb(150, 120, 255), 3.2, 4.5));
            }
            return Ok(());
        }
        if kind < 0.55 {
            // Sponges: open tubes of uneven height.
            for _ in 0..4 + (rng.f32() * 5.) as usize {
                let at =
                    foot + Vec3::new(rng.range([-0.4, 0.4]), 0., rng.range([-0.4, 0.4])) * size;
                let (h, r) = (
                    size * rng.range([0.35, 0.95]),
                    rng.range([0.09, 0.17]) * size,
                );
                let tube = [
                    (0., r * 0.7, 0.),
                    (h * 0.5, r * 0.9, r * 0.1),
                    (h, r, r * 0.12),
                    (h + r * 0.2, r * 0.82, 0.),
                    (h - r * 0.9, r * 0.6, 0.),
                ];
                turned(
                    &mut self.enamel,
                    at,
                    tube,
                    12,
                    dimmed(c, rng.range([0.8, 1.1])),
                )?;
            }
        } else if kind < 0.78 {
            // Tables, one over the other.
            for k in 0..2 + (rng.f32() * 2.) as usize {
                let at =
                    foot + Vec3::new(rng.range([-0.5, 0.5]), 0., rng.range([-0.5, 0.5])) * size;
                let (h, r) = (
                    size * (0.25 + 0.28 * k as f32),
                    size * rng.range([0.4, 0.8]),
                );
                let table = [
                    (0., 0.14 * size, 0.),
                    (h * 0.8, 0.1 * size, 0.),
                    (h * 0.97, r * 0.75, 0.03),
                    (h + 0.02, r, 0.06),
                    (h + 0.07, r * 0.96, 0.05),
                    (h + 0.03, r * 0.3, 0.),
                ];
                turned(
                    &mut self.enamel,
                    at,
                    table,
                    26,
                    dimmed(c, rng.range([0.8, 1.1])),
                )?;
            }
        } else {
            // Brain corals, round and close together.
            for k in 0..3 {
                let r = size * rng.range([0.22, 0.52]) / (1. + 0.4 * k as f32);
                let at =
                    foot + Vec3::new(rng.range([-0.6, 0.6]), 0., rng.range([-0.6, 0.6])) * size;
                boss(
                    &mut self.enamel,
                    at + Y * r * 0.35,
                    r,
                    dimmed(c, rng.range([0.75, 1.])),
                )?;
                if r > 0.5 {
                    self.stops.push((at + Y * r * 0.4, Vec3::splat(r * 0.75)));
                }
            }
        }
        Ok(())
    }

    /// Branches that fork twice; a `fan` keeps them all in one plane.
    #[allow(clippy::too_many_arguments)]
    fn staghorn(
        &mut self,
        foot: Vec3,
        up: Vec3,
        size: f32,
        fan: bool,
        lit: bool,
        c: Color,
        rng: &mut Rng,
    ) -> EngineResult<()> {
        let side = up.any_orthogonal_vector().normalize();
        let side = Quat::from_axis_angle(up, rng.range([0., TAU])) * side;
        let depth = up.cross(side) * if fan { 0.08 } else { 1. };
        let mut ends = vec![(foot, up, size * 0.075)];
        for step in 0..3 {
            let long = size * [0.42, 0.36, 0.28][step];
            let mut next = vec![];
            for (p, way, r) in ends {
                let forks = if step == 0 { 5 } else { 2 };
                for i in 0..forks {
                    let lean = if forks > 2 {
                        i as f32 / 2. - 1.
                    } else {
                        i as f32 * 1.1 - 0.55
                    };
                    let turn = side * (lean * 0.9 + rng.range([-0.25, 0.25]))
                        + depth * rng.range([-0.75, 0.75]);
                    let to = (way + turn * if step == 0 { 1. } else { 0.75 }).normalize();
                    let q = p + to * long * rng.range([0.7, 1.15]);
                    let pale = c.lerp(rgb(250, 226, 214), 0.16 * (step + 1) as f32);
                    let mid = p.lerp(q, 0.5) + up * long * 0.06;
                    root(
                        &mut self.enamel,
                        [(p, r), (mid, r * 0.86), (q, r * 0.62)],
                        0.,
                        pale,
                    )?;
                    next.push((q, to, r * 0.66));
                }
            }
            ends = next;
        }
        if lit {
            for (i, (p, _, r)) in ends.into_iter().enumerate() {
                if i % 2 == 0 {
                    boss(&mut self.light, p, r * 1.5, rgb(150, 116, 236))?;
                }
            }
        }
        Ok(())
    }
}
