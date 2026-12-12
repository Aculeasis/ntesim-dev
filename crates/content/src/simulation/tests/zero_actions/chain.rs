use super::*;

#[test]
fn zero_normal_chain_damage_multiplicity_loop_and_resonance() {
    for (level, awakening, expected_hits, total_num, total_den) in [
        (
            1,
            0,
            vec![
                ("GE_Player_Female046_Melee1_Damage", 115, 1),
                ("GE_Player_Female046_Melee2_1_Damage", 112, 1),
                ("GE_Player_Female046_Melee2_Damage", 259, 2),
                ("GE_Player_Female046_Melee3_Damage", 379, 2),
                ("GE_Player_Female046_Melee4_Damage", 32, 1),
                ("GE_Player_Female046_Melee5_Damage", 385, 2),
                ("GE_Player_Female046_Melee6_Damage", 77, 1),
                ("GE_Player_Female046_Melee7_Damage", 997, 2),
                ("GE_Player_Female046_Melee8_Damage", 683, 2),
                ("GE_Player_Female046_Melee1_Damage", 115, 1),
            ],
            3605,
            2,
        ),
        (
            8,
            0,
            vec![
                ("GE_Player_Female046_Melee1_Damage", 197, 1),
                ("GE_Player_Female046_Melee2_1_Damage", 192, 1),
                ("GE_Player_Female046_Melee2_Damage", 222, 1),
                ("GE_Player_Female046_Melee3_Damage", 325, 1),
                ("GE_Player_Female046_Melee4_Damage", 55, 1),
                ("GE_Player_Female046_Melee5_Damage", 330, 1),
                ("GE_Player_Female046_Melee6_Damage", 132, 1),
                ("GE_Player_Female046_Melee7_Damage", 1709, 2),
                ("GE_Player_Female046_Melee8_Damage", 1171, 2),
                ("GE_Player_Female046_Melee1_Damage", 197, 1),
            ],
            3090,
            1,
        ),
        (
            8,
            3,
            vec![
                ("GE_Player_Female046_Melee1_Damage", 213, 1),
                ("GE_Player_Female046_Melee2_1_Damage", 415, 2),
                ("GE_Player_Female046_Melee2_Damage", 479, 2),
                ("GE_Player_Female046_Melee3_Damage", 351, 1),
                ("GE_Player_Female046_Melee4_Damage", 59, 1),
                ("GE_Player_Female046_Melee5_Damage", 713, 2),
                ("GE_Player_Female046_Melee6_Damage", 285, 2),
                ("GE_Player_Female046_Melee7_Damage", 1845, 2),
                ("GE_Player_Female046_Melee8_Damage", 632, 1),
                ("GE_Player_Female046_Melee1_Damage", 213, 1),
            ],
            6673,
            2,
        ),
    ] {
        let mut req = request();
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = (0..6)
            .map(|index| {
                make_action(
                    index * 300_000,
                    0,
                    "GA_Female046_Melee",
                    "GE_Player_Female046_Melee1_Damage",
                    0,
                    0,
                )
            })
            .collect();
        let report = run_completed(&req);
        assert_eq!(report["hits_settled"], 10);
        let receipts = report["hit_receipts"].as_array().unwrap();
        assert_eq!(receipts.len(), 10);
        for (i, (expected_packet, exp_num, exp_den)) in expected_hits.iter().enumerate() {
            assert_eq!(
                crate::simulation::tests::support::hit_metadata(&report, &receipts[i])["packet"]["damage_effect_id"],
                *expected_packet,
                "hit {i}"
            );
            assert_eq!(
                receipts[i]["non_crit_damage"],
                json!(format!("{}/{}", exp_num, exp_den)),
                "hit {i}"
            );
            assert_eq!(
                super::support::hit_metadata(&report, &receipts[i])["packet"]["native_damage_source_category"],
                "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A"
            );
        }
        let sum: ExactFraction = receipts
            .iter()
            .try_fold(ExactFraction::new(0, 1).unwrap(), |acc, r| {
                acc.add(
                    serde_json::from_value::<ExactFraction>(r["non_crit_damage"].clone())
                        .map_err(|err| err.to_string())?,
                )
            })
            .unwrap();
        assert_eq!(
            sum,
            ExactFraction::new(total_num as u128, total_den as u128).unwrap()
        );
    }
}

#[test]
fn zero_normal_chain_reset_boundaries_and_noop_switch() {
    let mut req = request();
    req.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        make_action(
            2_000_001,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report["hits_settled"], 2);
    let receipts = report["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &receipts[0])["packet"]["damage_effect_id"],
        "GE_Player_Female046_Melee1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, &receipts[1])["packet"]["damage_effect_id"],
        "GE_Player_Female046_Melee1_Damage"
    );

    let mut req_cont = request();
    req_cont.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        make_action(
            2_000_000,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
    ];
    let report_cont = run_game_scenario(&req_cont, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_cont["hits_settled"], 3);
    let receipts_cont = report_cont["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_cont, &receipts_cont[0])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Melee1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_cont, &receipts_cont[1])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Melee2_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_cont, &receipts_cont[2])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Melee2_Damage"
    );

    let mut req_skill_reset = request();
    req_skill_reset.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        make_action(
            500_000,
            0,
            "GA_Female046_Skill",
            "GE_Player_Female046_Skill1_Damage",
            0,
            0,
        ),
        make_action(
            1_000_000,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
    ];
    let report_skill = run_game_scenario(&req_skill_reset, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_skill["hits_settled"], 6);
    let receipts_skill = report_skill["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[0])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Melee1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[1])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Skill1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[2])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Skill2_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[3])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Skill3_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[4])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Skill4_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_skill, &receipts_skill[5])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Melee1_Damage"
    );

    let mut req_noop = request();
    req_noop.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 100_000,
            target_actor_index: 0,
            cooldown_us: 0,
        },
        make_action(
            300_000,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
    ];
    let report_noop = run_game_scenario(&req_noop, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_noop["hits_settled"], 3);
    let receipts_noop = report_noop["hit_receipts"].as_array().unwrap();
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_noop, &receipts_noop[0])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Melee1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_noop, &receipts_noop[1])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Melee2_1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_noop, &receipts_noop[2])["packet"]
            ["damage_effect_id"],
        "GE_Player_Female046_Melee2_Damage"
    );

    let mut req_exit = request();
    let mut ally = req_exit.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req_exit.actors.push(ally);
    req_exit.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        GameActionCommand::SwitchActor {
            timestamp_us: 100_000,
            target_actor_index: 1,
            cooldown_us: 0,
        },
        GameActionCommand::SwitchActor {
            timestamp_us: 200_000,
            target_actor_index: 0,
            cooldown_us: 0,
        },
        make_action(
            800_000,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
    ];
    let report_exit = run_game_scenario(&req_exit, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_exit["execution_completed"], true);
    assert_eq!(report_exit["hits_settled"], 2);
    let receipts_exit: Vec<_> = report_exit["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(&report_exit, hit)["action"]["ability_id"] == "GA_Female046_Melee")
        .collect();
    assert_eq!(receipts_exit.len(), 2);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, receipts_exit[0])["packet"]["damage_effect_id"],
        "GE_Player_Female046_Melee1_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, receipts_exit[1])["packet"]["damage_effect_id"],
        "GE_Player_Female046_Melee1_Damage"
    );
}

#[test]
fn zero_normal_chain_strict_and_pending_final_stage() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors[0].purchased_skill_level = 1;
    let report = run_completed(&req);
    assert_eq!(report["hits_settled"], 1);

    let mut req_exit = request();
    let mut ally = req_exit.actors[0].clone();
    ally.character_id = "character:1019".into();
    ally.slot = 1;
    req_exit.actors.push(ally);
    req_exit.actions = vec![
        make_action(
            0,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        make_action(
            100_000,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
        make_action(
            200_000,
            0,
            "GA_Female046_Melee",
            "GE_Player_Female046_Melee1_Damage",
            0,
            0,
        ),
    ];
    req_exit.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 200_050,
        target_actor_index: 1,
        cooldown_us: 0,
    });
    req_exit.relative_duration_us = 200_150;
    let report_exit = run_game_scenario(&req_exit, &ExecutionLimits::default()).unwrap();
    assert_eq!(report_exit["execution_completed"], true);
    assert_eq!(report_exit["hits_settled"], 6);
    let receipts = report_exit["hit_receipts"].as_array().unwrap();
    for receipt in &receipts[3..6] {
        assert_eq!(receipt["actor_index"], 0);
    }
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts[3])["packet"]["damage_effect_id"],
        "GE_Player_Female046_Melee3_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts[4])["packet"]["damage_effect_id"],
        "GE_Player_Female046_Melee4_Damage"
    );
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report_exit, &receipts[5])["packet"]["damage_effect_id"],
        "GE_Player_Female046_Melee5_Damage"
    );
}
