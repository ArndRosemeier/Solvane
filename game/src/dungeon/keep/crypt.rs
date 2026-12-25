//! One profile for the masonry flights, terrain excavation and save recovery.
//! Coordinates in the Keep frame, looking north from the raised east landing.
use super::*;
use solvane_areas::dungeon::{Gorge, PieceDef, PieceKind, Warren, WarrenFile, Yard};

pub const ID: &str = "duskhollow_undercroft";
pub const LANDING: f32 = 14.8;
pub const BALCONY: f32 = 2.4;
pub const CELL: f32 = -53.;
pub const COURT_X: f32 = COURT.foot.x;
pub const ENTRY_X: f32 = EAST.foot.x;
pub const DEPTH: f32 = -21.5;

#[derive(Clone, Copy)]
pub(super) struct Flight {
    pub foot: Vec3,
    pub width: f32,
    pub rise: f32,
}

pub(super) const COURT: Flight = Flight {
    foot: Vec3::new(10.2, 0., 10.),
    width: 3.,
    rise: BALCONY,
};
pub(super) const EAST: Flight = Flight {
    foot: Vec3::new(15., -10.2, -6.2),
    width: 4.2,
    rise: 12.6,
};

impl Flight {
    // A walker can touch two risers at once. Stay just under Engine's
    // 35 cm step limit even after rounding the assembled world positions.
    pub(super) fn steps(self) -> u32 {
        (self.rise / 0.174).ceil() as u32
    }

    pub fn run(self) -> f32 {
        LANDING - self.foot.z
    }
    fn height(self, p: Vec3) -> Option<f32> {
        self.height_for_run(p, self.run())
    }
    pub(super) fn height_for_run(self, p: Vec3, run: f32) -> Option<f32> {
        let q = p - self.foot;
        if q.x.abs() > self.width * 0.5 || !(0. ..run).contains(&q.z) {
            return None;
        }
        let i = (q.z / run * self.steps() as f32).floor() + 1.;
        Some(self.foot.y + self.rise * i / self.steps() as f32)
    }
}

impl Site {
    pub(crate) fn stair_floor(self, feet: [f32; 3]) -> Option<f32> {
        let p = Vec3::from_array(feet) - self.0;
        let y = if (5. ..=17.5).contains(&p.x) && (LANDING..=18.65).contains(&p.z) {
            BALCONY
        } else if let Some(y) = stone::hall::floor(p) {
            y
        } else if p.x.abs() <= 12. && (18.65..=41.).contains(&p.z) {
            0.04
        } else if let Some(y) = stone::library::floor(p) {
            y
        } else {
            COURT
                .height(p)
                .or_else(|| EAST.height(p))
                .or_else(|| vault::floor(p))?
        };
        // Loading inside the solid backing of a stair must recover to its tread.
        (p.y <= y + 3.).then_some(self.0.y + y)
    }

    pub(crate) fn crypt(self) -> EngineResult<Warren> {
        let at = |z, y| (self.0 + Vec3::new(EAST.foot.x, y, z)).to_array();
        let base = EAST.foot;
        let entry = at(LANDING, 0.);
        // Only excavate below the flight. Its solid backing must fit in the
        // cut, while the first few treads at the foot meet the tunnel floor.
        let mut pieces = vec![
            PieceDef::new(
                "east_flight",
                PieceKind::Cut {
                    points: vec![at(base.z, base.y), at(12., 0.)],
                    width_m: EAST.width + 1.25,
                },
            ),
            PieceDef::new(
                "descent",
                PieceKind::Tunnel {
                    points: vec![at(base.z, base.y), at(-39., DEPTH), at(CELL, DEPTH)],
                    width_m: 6.,
                    height_m: 4.7,
                    daylight: true,
                    widths: vec![],
                    heights: vec![],
                },
            ),
            PieceDef::new(
                "vigil",
                PieceKind::Chamber {
                    at: at(CELL, DEPTH),
                    size: [8.2, 7.2, 11.],
                    yaw_deg: 0.,
                    pillars: Some(vec![]),
                    lobes: vec![],
                },
            ),
        ];
        // Broad excavations behind the masonry. Keep the low service cut
        // inside the chapel so the entrance still meets the dry rock floor.
        for (id, a, b, width_m, height_m) in [
            ("ossuary", [0., -0.16, -7.], [0., -0.16, -44.], 25., 10.4),
            (
                "sluice_chapel",
                [14., -4., -13.],
                [28., -4., -13.],
                19.,
                11.5,
            ),
        ] {
            pieces.push(PieceDef::new(
                id,
                PieceKind::Tunnel {
                    points: [a, b]
                        .map(|p| (self.0 + vault::AT + Vec3::from_array(p)).to_array())
                        .to_vec(),
                    width_m,
                    height_m,
                    daylight: false,
                    widths: vec![],
                    heights: vec![],
                },
            ));
        }
        Warren::new(WarrenFile {
            lining: None,
            build: Default::default(),
            terraces: None,
            raises: vec![],
            pit: None,
            open_air: None,
            crossings: vec![],
            lookouts: None,
            fittings: vec![],
            id: ID.into(),
            name: "Duskhollow Keep".into(),
            place: SITE.into(),
            seed: 0x5e17,
            note: "The dry way down to the Ossuary.".into(),
            site: solvane_areas::dungeon::Site {
                gorge: Gorge {
                    from: at(LANDING + 1., 0.),
                    to: entry,
                    width_m: [2., 2.],
                    wall_steep: 3.,
                },
                yard: Yard {
                    // Cut high terrain under the feast and library slabs. Lower terrain
                    // is carried by its footings, without raising the fen.
                    at: (self.0 + Vec3::Z * 41.5).to_array(),
                    radius_m: 34.,
                    wall_steep: 3.,
                },
            },
            pieces,
            pools: vec![],
            lava: vec![],
            gates: vec![],
            wings: vec![],
            entrances: vec![],
            town_entries: vec![],
            bridges: vec![],
        })
        .map_err(crate::dungeon::bad)
    }
}

#[cfg(test)]
pub(crate) fn test_crypt() -> Warren {
    Site(Vec3::ZERO).crypt().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_flights_end_at_the_same_restore_height() {
        let site = Site(Vec3::new(2150., 6., 1850.));
        for f in [COURT, EAST] {
            for i in 0..f.steps() {
                let p = site.0 + f.foot + Vec3::Z * ((i as f32 + 0.5) * f.run() / f.steps() as f32);
                let height = site.stair_floor(p.to_array()).unwrap();
                assert!((height - p.y - (i + 1) as f32 * f.rise / f.steps() as f32).abs() < 0.001);
            }
            assert!((f.foot.y + f.rise - BALCONY).abs() < 0.001);
            if f.foot.x == ENTRY_X {
                assert_eq!(site.paving(site.0.x + ENTRY_X, site.0.z), 1.);
            }
        }
        assert!(site
            .stair_floor((site.0 + Vec3::Z * 6.).to_array())
            .is_none());
    }
    #[test]
    #[ignore = "slow: build Veridia and walk the profile under the keep"]
    fn eastern_descent_meets_a_dry_carved_floor() {
        let data = solvane_base::repo::data();
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let site = Site::find(&land).unwrap();
        let w = land.dungeons.iter().find(|w| w.id() == ID).unwrap();
        let faults = w.problems(|x, z| land.height(x, z));
        let plan = Plan::prepare(&land).unwrap();
        let mut last = BALCONY;
        for i in 0..=((15. - CELL) * 10.) as usize {
            let z = 15. - i as f32 * 0.1;
            let p = site.0 + Vec3::new(EAST.foot.x, last, z);
            let floor = site
                .stair_floor(p.to_array())
                .unwrap_or_else(|| crate::dungeon::ground_under(&land, p.x, p.z, p.y))
                - site.0.y;
            let q = Vec3::new(p.x, site.0.y + floor, p.z);
            assert!((last - floor).abs() < 0.28, "step {last} to {floor} at {z}");
            for x in [-0.6, 0., 0.6] {
                let a = q + Vec3::X * x;
                assert!(
                    !plan
                        .rules
                        .cover
                        .blocks(a + Vec3::Y * 0.28, a + Vec3::Y * 2.35),
                    "solid at {a:?}"
                );
                for h in [0.35, 1.5, 2.4] {
                    let b = a + Vec3::Y * h;
                    assert!(
                        w.carve(b.to_array(), land.height(b.x, b.z) - b.y) < 0.,
                        "rock at {b:?}"
                    );
                }
                assert!(
                    land.water_level(a.x, a.z).is_none_or(|h| h < a.y),
                    "wet at {a:?}"
                );
            }
            last = floor;
        }
        assert!((last - DEPTH).abs() < 0.25, "missed crypt {last}");
        assert!(faults.is_empty(), "{faults:?}");
    }
}
