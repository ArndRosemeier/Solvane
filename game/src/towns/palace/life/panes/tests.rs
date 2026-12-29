use super::*;

/// The glass on the left of who goes towards +X, 2.65 m from the middle, and
/// the wall of a room round the corner.
fn glass() -> Vec<Run> {
    let run = |a: Vec3, inward: Vec3, len: f32| Run {
        a,
        along: Y.cross(inward),
        inward,
        len,
        bays: (len / 5.5).ceil() as usize,
        place: "bridge".into(),
    };
    vec![run(Vec3::new(0., 0., -2.65), Z, 40.), run(Vec3::new(56., 0., -2.65), -X, 15.)]
}

/// Walks from `a` to `b` at `pace`, and tells what Ada does in every frame.
fn go(ada: &mut Ada, a: Vec3, b: Vec3, pace: f32, seconds: f32, mut see: impl FnMut(&Ada)) {
    let runs = glass();
    for i in 0..(seconds * 60.) as usize {
        let feet = a + (b - a).clamp_length_max(i as f32 / 60. * pace);
        // The camera behind them, as they look where they go, then at the glass.
        let look = if feet.distance(b) > 0.1 { (b - a).normalize() } else { -Z };
        ada.step(&runs, 1. / 60., Some(feet), feet - look * 4. + Y * 2.);
        see(ada);
    }
}

#[test]
fn the_figures_shader_is_valid() {
    ghost().check().unwrap();
}

#[test]
fn ada_keeps_beside_who_walks_and_runs_and_lays_her_hand_on_the_glass() {
    let mut ada = Ada::default();
    let (a, b) = (Vec3::new(3., 0., -1.), Vec3::new(36., 0., -1.));
    // A stroll up and down, until she is no longer shy.
    go(&mut ada, a, b, 1.4, 24., |_| ());
    let mut last = ada.s;
    let mut turned = false;
    go(&mut ada, b, a, 1.4, 20., |ada| {
        assert!((ada.s - last).abs() < 0.2 || ada.there < 0.1, "she jumps from {last} to {}", ada.s);
        last = ada.s;
        turned |= ada.width() < -0.9;
    });
    assert!(turned && ada.run == Some(0) && ada.to == Pose::Walk);
    assert!((ada.s - (b.x - 28.)).abs() < 1.6, "she is at {}", ada.s);
    // Then they run, and she lifts her skirt.
    let mut hurried = 0;
    go(&mut ada, a, b, 5., 6., |ada| hurried += usize::from(ada.to == Pose::Hurry));
    assert!(hurried > 180);
    // They stop and look at her: her palm before them, and frost under it.
    let mut touched = 0;
    go(&mut ada, b, b, 1., 14., |ada| touched += usize::from(ada.touched));
    assert_eq!((touched, ada.to), (1, Pose::Hand));
    assert!(ada.frost.grown > 0.9 && (ada.frost.s - b.x).abs() < 0.25);
}

#[test]
fn she_is_never_seen_outside_the_glass() {
    let runs = glass();
    let mut ada = Ada::default();
    let mut seen = [false; 2];
    let mut look = |ada: &Ada| {
        let Some(k) = ada.run.filter(|_| ada.there > 0.05) else { return };
        let [low, high] = ada.seen(&runs[k]);
        assert!(low >= 0. && high <= runs[k].len && low < high);
        // Out of sight or in the glass: never out by more than her own width.
        assert!((-1. ..runs[k].len + 1.).contains(&ada.s), "{}", ada.s);
        seen[k] = true;
    };
    let corner = Vec3::new(53., 0., 0.);
    for _ in 0..3 {
        go(&mut ada, Vec3::new(2., 0., 0.), corner, 5., 14., &mut look);
        go(&mut ada, corner, corner + Z * 9., 5., 8., &mut look);
        go(&mut ada, corner + Z * 9., Vec3::new(2., 0., 0.), 5., 14., &mut look);
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn the_footman_gets_past_the_lady_and_the_couple_goes_round() {
    let len = 51.;
    let mut met = 0;
    for i in 0..6000 {
        let now = 7e5 + f64::from(i) * 0.1;
        let (a, b) = (pacing(now, 0.85, len, STRIDE_MAN), pacing(now + 0.1, 0.85, len, STRIDE_MAN));
        assert!((a.s - b.s).abs() < 0.09 && (1.3..len - 1.3).contains(&a.s) && a.width.abs() <= 1.);
        met += usize::from((a.s - pacing(now + 31., 0.5, len, STRIDE_WALK).s).abs() < 0.05);
        let pair = waltz(now, [0., 36.]);
        assert!((0. ..=1.).contains(&pair.drawn[2]) && pair.width > 0.6);
        assert!(cat(now)[0] >= 11.);
    }
    assert!(met > 2, "they never meet");
}

/// The walls named here are there, and hers keep out of the fights and out of
/// the crown.
#[test]
#[ignore = "slow: the whole continent"]
fn every_wall_of_theirs_is_in_the_house() {
    let root = solvane_base::repo::data();
    let land = crate::land::game_continent(root, crate::land::game_area().unwrap(), 8.).unwrap();
    let house = Palace::survey(&land).unwrap();
    let panes = Panes::prepare(&house).unwrap();
    assert!(panes.runs.len() > 40 && panes.runs.iter().all(|r| !NOT_HERS.contains(&r.place.as_str())));
    assert!(panes.runs.iter().any(|r| r.place == SERVICE) && panes.service.len > 45.);
    for (key, ..) in &house.source.encounters {
        assert!(NOT_HERS.contains(&key.as_str()), "a fight in {key}");
    }
    let (s, off) = panes.supper.of(house.decks["crown"].center + SUPPER);
    assert!(s > 3. && s < panes.supper.len - 3. && off > 10.);
}
