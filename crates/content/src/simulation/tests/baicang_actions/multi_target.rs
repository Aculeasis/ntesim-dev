use super::*;
use crate::simulation::tests::support::run_completed;

#[test]
fn baicang_multi_target_all_in_range_skill_and_burst() {
    let mut req = request();
    let mut target2 = req.targets[0].clone();
    target2.target_index = 1;
    req.targets.push(target2);

    // Test Skill across 2 targets: 1 hit each = 2 hits
    req.actions = vec![make_action(
        0,
        0,
        "GA_Cang_Skill",
        "GE_Player_Cang_Skill_Damage",
        0,
        6_000_000,
    )];
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 2);
    assert_eq!(report["hit_receipts"][0]["target_index"], 0);
    assert_eq!(report["hit_receipts"][1]["target_index"], 1);

    // Test Burst across 2 targets with horizon 1_000_000 (expansion hit only):
    // 1 expansion hit on target 0 + 1 expansion hit on target 1 = 2 hits
    let mut req_burst = request();
    let mut target2 = req_burst.targets[0].clone();
    target2.target_index = 1;
    req_burst.targets.push(target2);
    req_burst.actors[0].initial_energy = 120;
    req_burst.actors[0].energy_capacity = 120;
    req_burst.relative_duration_us = 1_000_000;
    req_burst.actions = vec![make_action(
        0,
        0,
        "GA_Cang_UltraSkill",
        "GE_Player_Cang_UltraSkill2_Damage",
        120,
        20_000_000,
    )];
    let report_burst = run_game_scenario(&req_burst, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_burst["hits_settled"], 2);

    req_burst.actors[0].talent_levels = None;
    req_burst.actors[0].purchased_skill_level = 8;
    let report_strict = run_game_scenario(&req_burst, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_strict["hits_settled"], 2);
}

#[test]
fn crit_overcap_counts_both_targets_but_excludes_fixed_domain_ticks() {
    let run = support::run_source(
        "options duration=20 strict=false crit=random;
        baicang char lvl=80/80 awakening=0 talent=1 start_energy=120;
        baicang add stats cr%=1.05;
        target hp=100000000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0;
        active baicang; baicang burst; wait(20);",
    );
    let report = run.report;
    assert!(report.execution_completed);
    let stats = report.crit_overcap[0];
    assert_eq!((stats.eligible_hits, stats.over_hits), (2, 2));
    assert!(report.hits_settled > 2);
    assert!((stats.over_damage as f64) < report.total_damage_dealt);
}
