//! Gusts: wind over open ground that carries players along on its beat
//! (`Fitting::Vent` with `of: gust`). It hurts nobody. Whoever runs against it
//! holds their ground; whoever stands still is carried off, over an edge if there is one.
use super::*;
use crate::host::Avatar;

impl Host {
    /// What the wind adds to the way of `who`, x and z in m/s. Companions hold
    /// on to something, and so does whoever swims or climbs.
    pub(in crate::host) fn wind_on(&self, who: PlayerId) -> [f32; 2] {
        let still = [0.; 2];
        let Some(p) = self.players.get(&who) else { return still };
        if p.sheltered_from_wind() || self.companions.contains(&who) {
            return still;
        }
        let now = self.time_s();
        let zones = self.mechanisms.hazard_sites.iter().flat_map(|s| &s.zones);
        let keepers = self.keepers();
        let zones = zones.filter(|z| keepers.source(&z.spec, None).is_some());
        zones.map(|z| z.spec.carries(p.feet, now)).find(|v| *v != still).unwrap_or(still)
    }
}

impl Avatar {
    fn sheltered_from_wind(&self) -> bool {
        self.dead_since.is_some() || self.swim.swimming || self.climb.holding()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{OpenGround, TICK_HZ};

    fn gust() -> HazardZone {
        HazardZone {
            id: "shelf/gust".into(),
            site: "shelf".into(),
            kind: HazardKind::Gust,
            room: 0,
            center: [0.; 3],
            radius_m: 5.,
            height_m: 4.,
            period_s: 14.,
            warn_frac: 0.25,
            active_frac: 0.23,
            damage_per_tick: 0.,
            foes_per_tick: None,
            push: Some([0., -4.]),
            flies: None,
            escape_at: [8., 0., 0.],
            swims: vec![],
            keeper: None,
        }
    }

    #[test]
    fn a_gust_carries_whoever_stands_in_it_and_hurts_nobody() {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Shelf", vec![]);
        let who = h.join("Ava", [0., 0., 0.], 0.);
        let out = h.join("Bo", [7., 0., 0.], 0.);
        h.install_hazard_site("shelf", [0.; 3], 40., vec![gust()]).unwrap();
        let whole = h.fight.unit(h.player(who).unwrap().unit).hp();
        let (mut carried, mut calm, mut warned) = (0f32, 0, false);
        for _ in 0..(14. * TICK_HZ) as usize {
            h.tick();
            let blows = matches!(h.hazard_phase("shelf/gust"), Some(HazardPhase::Active(_)));
            warned |= matches!(h.hazard_phase("shelf/gust"), Some(HazardPhase::Warning(_)));
            let v = h.move_order(who).unwrap().velocity;
            assert!(blows || v == [0.; 3], "no wind before the warning is over");
            assert!(v[2] >= -4. && v[0] == 0.);
            carried += -v[2] / TICK_HZ;
            calm += usize::from(!blows);
            assert_eq!(h.move_order(out).unwrap().velocity, [0.; 3], "out of the wind");
        }
        assert!(warned && calm as f32 > 9. * TICK_HZ, "{calm}");
        assert!((8. ..13.).contains(&carried), "carried {carried} m");
        assert_eq!(h.fight.unit(h.player(who).unwrap().unit).hp(), whole);
        // Slower than a run: whoever runs against it still gets on.
        assert!(h.speeds.run_mps > 4.6, "{}", h.speeds.run_mps);
    }
}
