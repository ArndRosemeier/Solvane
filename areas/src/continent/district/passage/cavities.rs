//! Erosion at the scale of a bed, a chamber and a whole run of joints.
//! Compile the outline once. The rock, floor and collision read the same cuts.
use super::{Formation::*, *};
use solvane_base::flat;

impl Opening {
    pub(super) fn natural_roof(&self) -> f32 {
        // Keep the walk clear while letting one shoulder come down much
        // earlier. Bedding breaks into shelves, fissures into a tilted slot.
        let t = (self.off / (self.half_m + WALL_M)).min(1.);
        let u = (self.side * t + 0.24).abs();
        let scale = match self.formation {
            Some(Fracture) => 1. - 0.62 * u.min(1.),
            Some(Collapse | Shelter) => {
                0.90 + 0.10 * self.side * t - 0.25 * smoothstep(0.65, 0.85, u)
            }
            Some(DryRiver) => {
                1. - 0.21 * smoothstep(0.35, 0.55, u) - 0.27 * smoothstep(0.8, 0.95, u)
            }
            _ => 1. - 0.54 * u.powi(2).min(1.),
        };
        (self.height_m * scale).max(3.1)
    }

    pub(in crate::continent::district) fn bank(&self) -> f32 {
        if self.formation != Some(DryRiver) || self.over > 0. {
            return 0.;
        }
        let bench = if self.side > 0. { 1.2 } else { 0.35 };
        bench * smoothstep(1.8, 4.5, self.off) * smoothstep(0., 1., -self.over)
    }
}

impl Run {
    pub(super) fn natural(&self, seed: u64, form: Formation) -> Passage {
        let span = self.out_m - self.in_m;
        let focus = self.in_m + span * (0.32 + self.lot(50) * 0.36);
        let turn = if self.lot(51) < 0.5 { -1. } else { 1. };
        let len = self.len();
        let n = (len / STEP_M).ceil() as usize;
        let mut line = Vec::with_capacity(n + 1);
        for k in 0..=n {
            let s = len * k as f32 / n as f32;
            let (p, dir) = self.along(s);
            let wave = |id, size| noise2(seed ^ self.lot ^ id, s / size, 0.37);
            let seam = smoothstep(focus - 9., focus + 9., s);
            let bowl = (-((s - focus) / 17.).powi(2)).exp();
            let lip = (-((s - self.in_m) / 15.).powi(2)).exp();
            let bend = wave(1, 38.);
            let shape = 0.5 + 0.5 * wave(2, 17.);
            let r = 1.7 + 4. * shape.powi(2);
            let h = 5.2 + 1.6 * wave(3, 24.);
            let (offset, half, high) = match form {
                Fracture => (
                    12. * seam + 2. * bend,
                    1.8 + shape + 4. * bowl,
                    10. + 5. * bend + 6. * bowl,
                ),
                Collapse => (
                    13. * seam + 5. * bend,
                    r + 8. * bowl + 3. * lip,
                    h + 8. * bowl,
                ),
                DryRiver => (
                    9. * seam + 13. * bend,
                    r + 4. * lip + 5. * bowl,
                    h + 2. * bowl,
                ),
                Shelter => (
                    10. * seam + 6. * bend,
                    r + 11. * lip + 4. * bowl,
                    h + 1.5 * lip,
                ),
                Sinkhole => (14. * seam + 7. * bend, r + 11. * bowl, h + 13. * bowl),
                Solution => (
                    11. * seam + 10. * bend,
                    r + 7. * bowl + 3. * lip,
                    h + 10. * bowl,
                ),
            };
            // Carry the ledges out into the scree. Let the outlet pinch
            // independently of the entrance.
            let weight = smoothstep(0., self.in_m.max(1.), s)
                * smoothstep(0., (len - self.out_m).max(1.), len - s);
            let shift = turn * offset * weight;
            let at = unbend(seed, [p[0] - dir[1] * shift, p[1] + dir[0] * shift]);
            line.push(Station {
                at,
                half_m: (3.4 + 1.6 * bend) * (1. - weight) + half * weight,
                height_m: high.max(3.5),
            });
        }
        let hub = ((focus / len * n as f32).round() as usize).clamp(1, n - 1);
        let mut shafts = vec![];
        if matches!(form, Sinkhole | Collapse) {
            let at = line[hub].at;
            let r = if form == Sinkhole { 6. } else { 3.5 };
            shafts.push(([at[0] + turn * r * 0.6, at[1] - r * 0.35], r));
        }
        let rooms = self.bays(&line, hub, form, turn);
        let mut p = Passage::new(Kind::Natural, line, rooms, shafts);
        p.formation = Some(form);
        p
    }

    /// The same overlapping sweeps as a Hollow Sun side gallery. A river
    /// leaves an oxbow, a cross-joint a short straight blind branch, a
    /// collapse a second bay behind a rib of stone.
    fn bays(&self, line: &[Station], hub: usize, form: Formation, turn: f32) -> Vec<[Station; 2]> {
        let mut rooms = vec![];
        let neck = line[hub];
        let a = line[hub - 1].at;
        let b = line[hub + 1].at;
        let len = flat::dist(b, a).max(0.1);
        let dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let (reach, bend, radius) = match form {
            Fracture => (19., 1., 4.2),
            Collapse => (28., 8., 7.),
            Shelter => (15., 4., 7.),
            DryRiver => (34., 14., 5.),
            Solution | Sinkhole => (31., 10., 5. + 3. * self.lot(61)),
        };
        let side = reach * turn;
        let along = if form == DryRiver {
            22.
        } else {
            9. * self.lot(63)
        };
        let end = [
            along * dir[0] - side * dir[1],
            along * dir[1] + side * dir[0],
        ];
        let mut prev = Station {
            at: neck.at,
            half_m: 2.,
            height_m: 4.5,
        };
        for cut in crate::excavation::sweep(end, turn * bend, radius, neck.height_m, radius * 1.35)
        {
            let next = Station {
                at: [neck.at[0] + cut.at[0], neck.at[1] + cut.at[1]],
                half_m: cut.radius,
                height_m: cut.height,
            };
            rooms.push([prev, next]);
            prev = next;
        }
        rooms
    }
}
