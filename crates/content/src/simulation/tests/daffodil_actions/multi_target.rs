use super::*;

#[test]
fn daffodil_multi_target_all_in_range_skill_and_burst() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);

    // Test Skill across 2 targets: 8 hits each = 16 hits
    req.actions = vec![make_action(
        0,
        0,
        "GA_Daffodill_Skill",
        "GE_Player_Daffodill_Skill1_Damage",
        0,
        16_000_000,
    )];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 16);
    let receipts = report["hit_receipts"].as_array().unwrap();
    for pair in receipts.as_chunks::<2>().0 {
        assert_eq!(pair[0]["target_index"], 0);
        assert_eq!(pair[1]["target_index"], 1);
        assert_eq!(pair[0]["time_us"], pair[1]["time_us"]);
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report, &pair[0])["packet"]["damage_effect_id"],
            crate::simulation::tests::support::hit_metadata(&report, &pair[1])["packet"]["damage_effect_id"]
        );
    }

    // Test Burst across 2 targets: 14 hits each = 28 hits
    let mut req_burst = request();
    let mut target2 = req_burst.targets[0].clone();
    target2.target_index = 1;
    req_burst.targets.push(target2);
    req_burst.actions = vec![make_action(
        0,
        0,
        "GA_Daffodill_UltraSkill",
        "GE_Player_Daffodill_UltraSkill1_Damage",
        120,
        20_000_000,
    )];
    let report_burst = run_game_scenario(&req_burst, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_burst["execution_completed"], true);
    assert_eq!(report_burst["hits_settled"], 28);
    let receipts_burst = report_burst["hit_receipts"].as_array().unwrap();
    for pair in receipts_burst.as_chunks::<2>().0 {
        assert_eq!(pair[0]["target_index"], 0);
        assert_eq!(pair[1]["target_index"], 1);
        assert_eq!(pair[0]["time_us"], pair[1]["time_us"]);
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(&report_burst, &pair[0])["packet"]["damage_effect_id"],
            crate::simulation::tests::support::hit_metadata(&report_burst, &pair[1])["packet"]["damage_effect_id"]
        );
    }
}

#[test]
fn daffodil_multi_target_strict_acceptance() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    req.actions = vec![make_action(
        0,
        0,
        "GA_Daffodill_Skill",
        "GE_Player_Daffodill_Skill1_Damage",
        0,
        16_000_000,
    )];

    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    assert_eq!(report["hits_settled"], 16);
}
