use super::*;
use net::Where;

fn net() -> Net {
    let file = solvane_base::repo::data().join("world/veridia/thirteenth_hour.json");
    let source: PalaceSurvey = solvane_base::files::read_json(&file).unwrap();
    Net::lay(Box::leak(Box::new(source)))
}

/// A step of a light along `line` never leaps farther than over an open side.
fn unbroken(line: &Track, farthest: f32) {
    let n = (line.len() / 0.5) as usize;
    for i in 0..n {
        let (a, b) = (line.at(i as f32 * 0.5), line.at((i + 1) as f32 * 0.5));
        assert!(a.distance(b) < farthest, "{a} to {b}");
    }
}

#[test]
fn every_rail_of_the_house_is_a_closed_line() {
    let net = net();
    let loops = net.loops();
    let long: f32 = loops.iter().map(Track::len).sum();
    // Both rails of some 1.3 km of ways, and the edges of 43 decks.
    assert!((4500. ..7000.).contains(&long), "{long} m of rail");
    for line in &loops {
        assert!(line.at(0.).distance(line.at(line.len())) < 0.01);
        unbroken(line, 0.6);
        for i in 0..(line.len() / 3.) as usize {
            let p = line.at(i as f32 * 3.);
            assert!(net.locate(p - Y * 1.5).is_some(), "no floor beside the light at {p}");
        }
    }
}

#[test]
fn the_way_from_the_rotunda_to_the_supper_goes_up_both_wells() {
    let net = net();
    let supper = Vec3::new(-2.35, 112., -3.);
    let route = net.route(Vec3::new(3., 0., 4.), supper).unwrap();
    let past = |p: Vec3| route.middle.near(p, 0., route.middle.len()).1 < 0.1;
    assert!(past(Vec3::new(0., 18., -33.)) && past(Vec3::new(0., 54., 33.)));
    // By the only stair to the crown.
    assert!(past(Vec3::new(-39., 78., 0.)) && past(Vec3::new(0., 102., -47.)));
    for side in &route.sides {
        assert!((side.len() - route.middle.len()).abs() < 0.01);
        assert!(side.at(side.len()).distance(supper) < 2.);
        // The outer side of a corner is longer than its middle, never by much.
        unbroken(side, 2.6);
    }
    // From the kitchen the pantry is reached without a well, down one stair.
    let near = net.route(Vec3::new(0., 0., 90.), Vec3::new(-100., -12., 116.)).unwrap();
    assert!(near.middle.len() < 160., "{}", near.middle.len());
    assert_eq!(net.locate(Vec3::new(0., 60., 90.)), None);
    // Whoever jumps on a stair has the lights on its rails all the same.
    let jump = net.route(Vec3::new(-14., 49.5, -119.), Vec3::new(-72., 36., -84.)).unwrap();
    let rails = net.route(Vec3::new(-14., 47.36, -119.), Vec3::new(-72., 36., -84.)).unwrap();
    assert!((jump.sides[0].at(0.).y - rails.sides[0].at(0.).y).abs() < 0.2);
    assert!(matches!(net.locate(Vec3::new(-34., 0., 0.)), Some(Where::Link(_))));
}

#[test]
fn the_guide_waits_for_who_dawdles_and_hurries_after_who_strays() {
    let net = net();
    let goal = Vec3::new(-72., 36., -84.);
    let mut guide = Guide::default();
    let mut feet = Vec3::new(0., 36., 0.);
    let go = |guide: &mut Guide, feet: Vec3, s: f32| {
        for _ in 0..(s * 30.) as i32 {
            guide.step(&net, Some(feet), Some(goal), 1. / 30.);
        }
    };
    go(&mut guide, feet, 20.);
    let waits = guide.lead_m();
    assert!((8. ..28.).contains(&waits), "{waits}");
    go(&mut guide, feet, 15.);
    assert!((guide.lead_m() - waits).abs() < 0.5, "they stay as long as the player does");
    // On along the bridge, then back again.
    for _ in 0..200 {
        feet.x -= 0.2;
        go(&mut guide, feet, 0.034);
    }
    assert!(guide.hurry == 0. && guide.lead_m() > 3.);
    for _ in 0..60 {
        feet.x += 0.2;
        go(&mut guide, feet, 0.034);
    }
    assert!(guide.hurry > 0.5);
    // There: all of them go round what one was sent to.
    go(&mut guide, goal + X * 6., 8.);
    assert!(guide.groups().step_by(8).all(|l| l.tail[0].distance(goal) < 2.5));
    // The errand is done.
    for _ in 0..60 {
        guide.step(&net, Some(feet), None, 1. / 30.);
    }
    assert_eq!(guide.glow, 0.);
}

#[test]
fn the_shader_of_their_soft_light_is_valid() {
    super::halo_look().check().unwrap();
}
