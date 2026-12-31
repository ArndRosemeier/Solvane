//! Fast unit tests for habitat pocket `.glb` props, all 4 camp stages
//! (`bivouac`, `bandit_hide`, `waycamp`, `watch_post`), and Veridia's
//! Palette (`<= 64`) and GPU scatter (`<= 16`) budgets.

use solvane_base::flat;
use std::sync::Arc;

use engine::ground_paint::MAX_SCATTER_RULES;
use solvane_areas::recipes::MAX_SETS_WITH_CAVES;
use solvane_areas::Area;
use solvane_game::camps::{self, CampGrounds};
use solvane_game::encounters::{Camp, CampSite};
use solvane_game::habitat_pockets;
use solvane_game::land;

#[test]
fn all_habitat_and_camp_stage_glbs_are_staged_on_disk() {
    let game_root = solvane_base::repo::game();
    let missing = habitat_pockets::missing_files(&game_root);
    assert!(
        missing.is_empty(),
        "missing habitat/camp GLB props: {missing:?}"
    );
}

#[test]
fn all_four_camp_stages_build_valid_plans_with_spots_solids_and_trodden_rings() {
    let mk = |id: &str, site: CampSite| Camp {
        id: id.into(),
        name: id.into(),
        at: [100.0, 200.0],
        site: Some(site),
        y: None,
        patrol: None,
        mobs: vec![],
        sleeps: true,
        front: None,
        side: None,
        crew: None,
        haul: None,
        nest: None,
        captive: None,
        prey: Vec::new(),
        warns: None,
        active: Vec::new(),
        named: Vec::new(),
        watch: None,
        beat: None,
        lantern: false,
        starter: false,
        window: None,
        crosses: false,
        flies: vec![],
        poses_as: None,
        perches: Vec::new(),
        roam: Vec::new(),
    };
    let cases = [
        mk(
            "bivouac",
            CampSite::Bivouac {
                seed: 11,
                shelters: 2,
                totem: true,
                stones: 3,
                mark: Some(solvane_areas::life::ShelterMark::Vane([72, 132, 74])),
            },
        ),
        mk(
            "bandit_hide",
            CampSite::BanditHide {
                seed: 22,
                shelters: 2,
                yaw_deg: 45.0,
                faction: Some("red_briar_highwaymen".into()),
            },
        ),
        mk(
            "waycamp",
            CampSite::Waycamp {
                seed: 33,
                shelters: 2,
                yaw_deg: 90.0,
                faction: Some("valenport_yeomanry".into()),
            },
        ),
        mk(
            "watch_post_redjaw",
            CampSite::WatchPost {
                seed: 44,
                yaw_deg: 180.0,
                faction: Some("redjaw".into()),
                region: Some("oakhaven_the_pineward_march".into()),
            },
        ),
        mk(
            "watch_post_stone",
            CampSite::WatchPost {
                seed: 55,
                yaw_deg: 270.0,
                faction: Some("valenport_yeomanry".into()),
                region: Some("suncoast_downs".into()),
            },
        ),
    ];

    let ground = |x: f32, z: f32| (x * 0.01).sin() + (z * 0.01).cos();
    let plans = camps::plans(&cases, ground, |_, _| None);
    assert_eq!(plans.len(), cases.len());
    for (camp, plan) in cases.iter().zip(&plans) {
        let spots = camps::spots(plan);
        assert!(!spots.is_empty(), "{}: missing spots", camp.id);
        assert!(!plan.solids().is_empty(), "{}: missing solids", camp.id);
        for s in &spots {
            for post in plan.solids() {
                let d = flat::dist([s.at[0] as f64, s.at[2] as f64], post.foot);
                assert!(
                    d >= post.radius + land::BODY_RADIUS_M as f64,
                    "{}: {:?} inside a camp obstacle",
                    camp.id,
                    s.kind
                );
            }
        }
        assert!(
            !plan.trodden.is_empty(),
            "{}: missing trodden rings",
            camp.id
        );
        assert!(!plan.fires.is_empty(), "{}: missing fire/lamp", camp.id);
        let grounds = CampGrounds::new(std::slice::from_ref(plan));
        assert!(
            grounds.worn(camp.at[0], camp.at[1]) > 0.5,
            "{}: center should be worn",
            camp.id
        );
        assert!(grounds.clear(camp.at[0], camp.at[1]));
        if camp.id == "bandit_hide" {
            // Bandit hide keeps a tight clearing (~5.5 m) so surrounding woods stay lush.
            assert!(
                !grounds.clear(camp.at[0] + 6.0, camp.at[1]),
                "bandit_hide clearing must stay tight (< 6.0 m)"
            );
        }
    }
}

#[test]
#[ignore = "slow: 2310 ms here, over the 100 ms fast-test limit"]
fn veridia_palette_and_gpu_scatter_stay_within_engine_budgets() {
    let area = Arc::new(Area::load(&solvane_base::repo::data().join("areas"), "suncoast_patch").unwrap());
    let continent = land::continent(solvane_base::repo::data(), "veridia", Some(area.clone()), 16.0).unwrap();
    let pal = land::palette(&area, Some(&continent)).unwrap().unwrap();
    assert!(
        pal.sets.len() <= MAX_SETS_WITH_CAVES,
        "Palette grew to {} sets (limit {MAX_SETS_WITH_CAVES})",
        pal.sets.len()
    );
    let scatter = land::compile_gpu_scatter(&pal, &continent.recipes, &area).unwrap();
    println!(
        "veridia_budgets: palette_sets={}/{} gpu_scatter_rules={}/{}",
        pal.sets.len(),
        MAX_SETS_WITH_CAVES,
        scatter.len(),
        MAX_SCATTER_RULES
    );
    assert!(
        scatter.len() <= MAX_SCATTER_RULES,
        "GPU scatter grew to {} rules (limit {MAX_SCATTER_RULES})",
        scatter.len()
    );
}
