use super::*;

#[test]
fn zero_normal_skill_and_burst_use_native_talent_coefficients_and_resonance_bonus() {
    // Test Normal Attack (GA_Female046_Melee / GE_Player_Female046_Melee1_Damage)
    // Coeffs: Lv1 = 0.23, Lv8 = 0.394, Lv9 (A3 resonance) = 0.426
    // At 1000 ATK, 0 RES, 0.5 DEF:
    // Lv1: 1000 * 0.23 * 0.5 = 115 / 1
    // Lv8: 1000 * 0.394 * 0.5 = 197 / 1
    // Lv9: 1000 * 0.426 * 0.5 = 213 / 1
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 115, 1),
        (8, 0, 197, 1),
        (8, 1, 197, 1),
        (8, 3, 213, 1),
        (8, 4, 213, 1),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        let report = run_completed(&req);
        super::support::assert_single_basic_hit(&report, expected_num, expected_den);
    }

    // Test Skill (GA_Female046_Skill / GE_Player_Female046_Skill1_Damage)
    // Coeffs: Lv1 = 0.2, Lv8 = 0.343, Lv9 (A3 resonance) = 0.37
    // At 1000 ATK, 0 RES, 0.5 DEF:
    // Lv1: 1000 * 0.2 * 0.5 = 100 / 1
    // Lv8: 1000 * 0.343 * 0.5 = 343 / 2
    // Lv9: 1000 * 0.37 * 0.5 = 185 / 1
    // At A0, no A1 extra hit triggers:
    for (level, awakening, target_level, expected_num, expected_den) in [
        (1, 0, 80, 100, 1),
        (8, 0, 80, 343, 2),
        (8, 1, 81, 343, 2), // target > actor level: A1 does not fire
        (8, 3, 81, 185, 1), // resonance_3 (+1 lvl = 9), target > actor level: A1 does not fire
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.targets[0].level = target_level;
        req.actions = vec![make_action(
            0,
            0,
            "GA_Female046_Skill",
            "GE_Player_Female046_Skill1_Damage",
            0,
            6_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 4);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected_num, expected_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
        );
        assert_eq!(
            report["hit_receipts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec![
                "GE_Player_Female046_Skill1_Damage",
                "GE_Player_Female046_Skill2_Damage",
                "GE_Player_Female046_Skill3_Damage",
                "GE_Player_Female046_Skill4_Damage",
            ]
        );
    }

    {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(1);
        req.targets[0].level = 80;
        req.actions = vec![make_action(
            0,
            0,
            "GA_Female046_Skill",
            "GE_Player_Female046_Skill1_Damage",
            0,
            6_000_000,
        )];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(report["hits_settled"], 5);
        assert_eq!(report["hit_receipts"][0]["non_crit_damage"], json!("100/1"));
        // A1 hit ignores 75% DEF: 1080 / (1080 + 1080 * 0.25) = 1080 / 1350 = 4/5. 200% * 1000 * 4/5 = 1600.
        assert_eq!(
            report["hit_receipts"][4]["non_crit_damage"],
            json!("1600/1")
        );
    }

    // Test Ultimate/Burst (GA_Female046_UltraSkill / GE_Player_Female046_UltraSkill1_Damage)
    // Coeffs: Lv1 = 1.327, Lv8 = 2.274, Lv9 (A3 resonance) = 2.456
    // At 1000 ATK, 0 RES, 0.5 DEF and the 1.25 Anomaly Perception multiplier:
    for (level, awakening, expected_num, expected_den) in [
        (1, 0, 6635, 8),
        (8, 0, 5685, 4),
        (8, 1, 5685, 4),
        (8, 3, 1535, 1),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, level]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![make_action(
            0,
            0,
            "GA_Female046_UltraSkill",
            "GE_Player_Female046_UltraSkill1_Damage",
            100,
            20_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 7);
        assert_eq!(
            report["hit_receipts"][0]["non_crit_damage"],
            json!(format!("{}/{}", expected_num, expected_den))
        );
        assert_eq!(
            super::support::hit_metadata(&report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q"
        );
    }
}

#[test]
fn zero_skill_train_matches_all_four_native_packets_and_resonance_projection() {
    for (level, awakening, target_level, expected) in [
        (
            1,
            0,
            80,
            vec![
                ("GE_Player_Female046_Skill1_Damage", 100, 1),
                ("GE_Player_Female046_Skill2_Damage", 100, 1),
                ("GE_Player_Female046_Skill3_Damage", 628, 1),
                ("GE_Player_Female046_Skill4_Damage", 672, 1),
            ],
        ),
        (
            8,
            0,
            80,
            vec![
                ("GE_Player_Female046_Skill1_Damage", 343, 2),
                ("GE_Player_Female046_Skill2_Damage", 343, 2),
                ("GE_Player_Female046_Skill3_Damage", 2153, 2),
                ("GE_Player_Female046_Skill4_Damage", 2303, 2),
            ],
        ),
        (
            8,
            3,
            81,
            vec![
                ("GE_Player_Female046_Skill1_Damage", 185, 1),
                ("GE_Player_Female046_Skill2_Damage", 185, 1),
                ("GE_Player_Female046_Skill3_Damage", 2325, 2),
                ("GE_Player_Female046_Skill4_Damage", 1244, 1),
            ],
        ),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, level, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.targets[0].level = target_level;
        req.actions = vec![make_action(
            0,
            0,
            "GA_Female046_Skill",
            "GE_Player_Female046_Skill1_Damage",
            0,
            6_000_000,
        )];
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 4);
        for (receipt, (packet, numerator, denominator)) in report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .zip(expected)
        {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, receipt)["packet"]["damage_effect_id"],
                packet
            );
            assert_eq!(
                receipt["non_crit_damage"],
                json!(format!("{}/{}", numerator, denominator))
            );
            assert_eq!(receipt["time_us"], 100);
            assert_eq!(
                super::support::hit_metadata(&report, receipt)["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_E"
            );
        }
    }
}

#[test]
fn zero_awakenings_use_selected_effects_and_keep_resonance_distinct() {
    let mut a2_only = request();
    a2_only.actors[0].awakening = ntesim_data::AwakeningSelection::selected([2]).unwrap();
    a2_only.actors[0].initial_energy = 0;
    a2_only.actions = vec![make_action(
        0,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        6_000_000,
    )];
    let a2_report = run_game_scenario(&a2_only, &ExecutionLimits::default()).unwrap();
    assert_eq!(a2_report["hits_settled"], 4);
    let a2_event = a2_report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["event_kind"] == "zero_a2_energy_grant")
        .unwrap();
    assert_eq!(a2_event["energy_change"]["gross"], 8);

    let mut a1_a6 = request();
    a1_a6.actors[0].awakening = ntesim_data::AwakeningSelection::selected([1, 6]).unwrap();
    a1_a6.actions = vec![make_action(
        0,
        0,
        "GA_Female046_Skill",
        "GE_Player_Female046_Skill1_Damage",
        0,
        6_000_000,
    )];
    let a1_a6_report = run_game_scenario(&a1_a6, &ExecutionLimits::default()).unwrap();
    assert_eq!(a1_a6_report["hits_settled"], 5);
    assert_eq!(
        crate::simulation::tests::support::json_hit_at(&a1_a6_report, 4)["packet"]["damage_effect_id"],
        "GE_Player_Female046_Skill_Kill_Damage_lv2"
    );
    assert_eq!(
        a1_a6_report["hit_receipts"][4]["non_crit_damage"],
        json!("2400/1")
    );

    a1_a6.actors[0].weapon_id = "weapon:fork_Worldrain".into();
    a1_a6.actors[0].weapon_tier = 1;
    a1_a6.actors[0].gear_procs = vec![GearProcConfig::WorldrainDamage {
        damage_bonus: Ratio {
            numerator: 3,
            denominator: 10,
        },
        cycle_intensity_bonus: Ratio {
            numerator: 36,
            denominator: 1,
        },
        duration_us: 15_000_000,
    }];
    let worldrain_report = run_game_scenario(&a1_a6, &ExecutionLimits::default()).unwrap();
    let worldrain_hits = worldrain_report["hit_receipts"].as_array().unwrap();
    assert_eq!(worldrain_hits[0]["non_crit_damage"], json!("130/1"));
    assert_eq!(worldrain_hits[4]["non_crit_damage"], json!("2400/1"));

    let make_burst = |effects: Vec<u8>| {
        let mut req = request();
        req.actors[0].talent_levels = Some([1, 1, 8]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::selected(effects).unwrap();
        req.actors[0].static_stats.crit_rate = Ratio::zero();
        req.actions = vec![make_action(
            0,
            0,
            "GA_Female046_UltraSkill",
            "GE_Player_Female046_UltraSkill1_Damage",
            100,
            20_000_000,
        )];
        req
    };
    let a3_without_resonance = make_burst(vec![3]);
    let a3_report = run_game_scenario(&a3_without_resonance, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        a3_report["hit_receipts"][0]["non_crit_damage"],
        json!("5685/4")
    );
    assert_eq!(a3_report["hit_receipts"][0]["crit_rate"], json!("1/2"));

    let resonance3_without_a3 = make_burst(vec![1, 2, 4]);
    let r3_report = run_game_scenario(&resonance3_without_a3, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        r3_report["hit_receipts"][0]["non_crit_damage"],
        json!("1842/1")
    );
    assert_eq!(r3_report["hit_receipts"][0]["crit_rate"], json!("0/1"));

    assert_eq!(
        crate::characters::zero::buff_duration(
            &ntesim_data::AwakeningSelection::selected([5]).unwrap(),
            "GA_Female046_QTE"
        ),
        Some(20_000_000)
    );
    assert_eq!(
        crate::characters::zero::buff_duration(
            &ntesim_data::AwakeningSelection::selected([1, 2, 4]).unwrap(),
            "GA_Female046_QTE"
        ),
        None
    );
}
