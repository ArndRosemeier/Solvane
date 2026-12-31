use super::*;
use solvane_base::flat::dist;
use std::collections::BTreeMap;

/// The groups of the open land in the world: where each is.
fn groups(host: &Host) -> BTreeMap<String, [f32; 2]> {
    host.camps().iter().filter(|c| !c.id.is_empty()).map(|c| (c.id.clone(), c.at)).collect()
}

fn on_day(host: &mut Host, day: u64) {
    let noon = host.rules().world.world_s_at(day, 12.0);
    host.set_clock(noon);
}

#[test]
#[ignore = "slow: streams a whole host over four days, about 300 ms"]
fn a_third_of_the_wild_groups_moves_on_overnight_and_never_beside_a_player() {
    let (mut streamer, _) = test_streamer(24.0);
    let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
    host.join("Ava", [0.0, 0.0, 0.0], 0.0);
    on_day(&mut host, 0);
    streamer.sync(&mut host, usize::MAX).unwrap();
    host.tick();
    let first = groups(&host);
    let mut before = first.clone();
    let (mut kept, mut all) = (0, 0);
    for day in 1..=3 {
        on_day(&mut host, day);
        for _ in 0..3 {
            streamer.sync(&mut host, usize::MAX).unwrap();
        }
        let now = groups(&host);
        let far = host.rules().ai.holders.change_m;
        let near = |g: &BTreeMap<String, [f32; 2]>| g.iter().filter(|(_, at)| dist(**at, [0.0; 2]) < far).map(|(id, _)| id.clone()).collect::<Vec<_>>();
        assert_eq!(near(&now), near(&first), "day {day}: somebody moved in sight of a player");
        let away: Vec<_> = before.iter().filter(|(_, at)| dist(**at, [0.0; 2]) > far + 200.0).collect();
        all += away.len();
        kept += away.iter().filter(|(id, _)| now.contains_key(*id)).count();
        assert!(now.len().abs_diff(first.len()) * 5 <= first.len(), "day {day}: {} groups, not {}", now.len(), first.len());
        let at: Vec<_> = now.values().collect();
        assert!((1..at.len()).all(|i| at[..i].iter().all(|q| dist(**q, *at[i]) >= solvane_areas::life::rules::GROUP_GAP_M)));
        before = now;
    }
    let new = 1.0 - kept as f32 / all as f32;
    assert!((0.25..0.55).contains(&new), "{:.0}% of {all} new from day to day", new * 100.0);

    // Another host on the same day has the same groups out there, whenever it was made.
    let (mut other, _) = test_streamer(24.0);
    let mut late = Host::new(rules(), OpenGround, "Downs", vec![]);
    late.join("Ava", [0.0, 0.0, 0.0], 0.0);
    on_day(&mut late, 3);
    other.sync(&mut late, usize::MAX).unwrap();
    let far = |g: BTreeMap<String, [f32; 2]>| g.into_iter().filter(|(_, at)| dist(*at, [0.0; 2]) > 600.0).map(|(id, _)| id).collect::<Vec<_>>();
    assert_eq!(far(groups(&late)), far(before));
}
